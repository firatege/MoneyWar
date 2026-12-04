//! `MoneyWar` web platformu — actix backend.
//!
//! Sonsuz sezon loop'u arka planda her `TICK_SECONDS` saniyede bir tick
//! ilerletir; her tick snapshot'ı broadcast kanalına yollar. İzleyiciler
//! `WS /ws` ile canlı snapshot alır, `GET /api/snapshot` ile anlık durumu,
//! `GET /api/series` ile fiyat zaman serisini çeker.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use actix_files::Files;
use actix_web::middleware::DefaultHeaders;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, web};
use futures_util::StreamExt;
use serde::Deserialize;
use tokio::sync::{RwLock, broadcast};

use moneywar_domain::{FactoryId, PlayerId};
use moneywar_web::archive::SeasonArchive;
use moneywar_web::companies::{self, CompanyLog};
use moneywar_web::debuglog::{LogSink, format_tick_block};
use moneywar_web::driver::SimDriver;
use moneywar_web::{DEFAULT_SEED, DIFFICULTY, SEASON_TICKS, TICK_SECONDS, dto};

/// WS broadcast kanal kapasitesi — yavaş izleyici taşarsa eski mesaj düşer.
const BROADCAST_CAPACITY: usize = 64;

/// Content-Security-Policy. Frontend kendi script/CSS'ini aynı origin'den
/// servis eder; stiller React inline `style` attribute'ları + Google Fonts
/// kullandığı için `style-src` `unsafe-inline` ister. WS aynı origin → `self`.
const CSP: &str = "default-src 'self'; \
script-src 'self'; \
style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; \
font-src 'self' https://fonts.gstatic.com; \
img-src 'self' data:; \
connect-src 'self'; \
frame-ancestors 'none'; \
base-uri 'self'; \
object-src 'none'";

/// Tüm yanıtlara eklenen statik güvenlik header'ları. HSTS yalnızca HTTPS
/// üzerinde anlam taşır; düz HTTP'de tarayıcılar yok sayar (prod gateway TLS).
fn security_headers() -> DefaultHeaders {
    DefaultHeaders::new()
        .add(("Content-Security-Policy", CSP))
        .add(("X-Content-Type-Options", "nosniff"))
        .add(("X-Frame-Options", "DENY"))
        .add(("Referrer-Policy", "strict-origin-when-cross-origin"))
        .add((
            "Permissions-Policy",
            "camera=(), microphone=(), geolocation=()",
        ))
        .add((
            "Strict-Transport-Security",
            "max-age=31536000; includeSubDomains",
        ))
        // index.html ve API yanıtları HER yüklemede doğrulanmalı.
        // Cache-Control yokken tarayıcılar sezgisel önbellekleme uygulayıp
        // sayfayı sunucuya hiç sormadan diskten veriyordu: yeni sürüm çıksa
        // bile ziyaretçi eski JS paketiyle kalıyordu (v0.6.1'de yaşandı).
        // ETag zaten var, doğrulama 304 ile ucuz. Hash'li asset'ler bunu
        // /assets scope'unda immutable ile geçersiz kılar.
        .add(("Cache-Control", "no-cache, must-revalidate"))
}

/// Paylaşılan uygulama durumu.
struct AppState {
    /// Sürücü — arka plan loop yazar, endpoint'ler okur.
    driver: Arc<RwLock<SimDriver>>,
    /// Her tick serileştirilmiş snapshot yayını.
    tx: broadcast::Sender<Arc<str>>,
    /// Tick-by-tick ekonomi debug log'u (ring buffer + opsiyonel dosya).
    log: Arc<LogSink>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let base_seed = std::env::var("MONEYWAR_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(DEFAULT_SEED);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);

    let driver = Arc::new(RwLock::new(SimDriver::new(
        base_seed,
        SEASON_TICKS,
        u32::try_from(TICK_SECONDS).unwrap_or(2),
        DIFFICULTY,
    )));
    let (tx, _rx) = broadcast::channel::<Arc<str>>(BROADCAST_CAPACITY);

    // Debug log: MONEYWAR_LOG env > /app/debug/economy.log (dizin varsa) > sadece bellek.
    let log_file: Option<PathBuf> = std::env::var("MONEYWAR_LOG")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            if std::path::Path::new("/app/debug").is_dir() {
                Some(PathBuf::from("/app/debug/economy.log"))
            } else {
                None
            }
        });
    let log = Arc::new(LogSink::new(log_file));

    // Sezon arşivi: MONEYWAR_ARCHIVE env > /app/debug/seasons (volume varsa).
    // Ham tick log'u sezonda ~48 MB; denetim özeti ~10 KB — saklanabilir olan bu.
    let archive = std::env::var("MONEYWAR_ARCHIVE")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            std::path::Path::new("/app/debug")
                .is_dir()
                .then(|| PathBuf::from("/app/debug/seasons"))
        })
        .and_then(SeasonArchive::new);
    if let Some(a) = archive.as_ref() {
        tracing::info!(dir = %a.dir().display(), "sezon arşivi açık");
    }

    spawn_tick_loop(driver.clone(), tx.clone(), log.clone(), archive);

    // Şirket oyununun kaydı: COMPANY_LOG_DB > kalıcı disk > kapalı. Kayıt
    // arka planda, kendi iş parçacığında; açılışı bekletmez.
    let company_log = web::Data::new(CompanyLog::new(companies::db_path_from_env()));
    if let Some(db) = company_log.db() {
        tracing::info!(db = %db.display(), "şirket oyunu kaydı açık");
        companies::spawn_recorder(
            db.to_path_buf(),
            moneywar_companies_log::live::LivePlan::default(),
            company_log.status_handle(),
        );
    } else {
        tracing::info!("şirket oyunu kaydı kapalı (COMPANY_LOG_DB yok, kalıcı disk yok)");
    }

    let app_state = web::Data::new(AppState { driver, tx, log });

    // Frontend dist dizini: STATIC_DIR env > /app/web/dist (Docker) > web/dist (dev)
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| {
        if std::path::Path::new("/app/web/dist").is_dir() {
            "/app/web/dist".into()
        } else {
            "web/dist".into()
        }
    });
    let static_dir_exists = std::path::Path::new(&static_dir).is_dir();
    tracing::info!(
        port,
        base_seed,
        static_dir,
        static_dir_exists,
        "moneywar-web başlıyor"
    );

    HttpServer::new(move || {
        let mut app = App::new()
            .wrap(security_headers())
            .app_data(app_state.clone())
            .app_data(company_log.clone())
            .configure(companies::configure)
            .route("/api/snapshot", web::get().to(get_snapshot))
            .route("/api/series", web::get().to(get_series))
            .route("/api/log", web::get().to(get_log))
            .route("/api/seasons", web::get().to(get_seasons))
            .route("/api/audit", web::get().to(get_audit))
            .route("/api/city/{slug}", web::get().to(get_city))
            .route("/api/bucket/{city}/{product}", web::get().to(get_bucket))
            .route("/api/history", web::get().to(get_history))
            .route("/api/firm/{id}", web::get().to(get_firm))
            .route("/api/factory/{id}", web::get().to(get_factory))
            .route("/api/relations", web::get().to(get_relations))
            .route("/api/reset", web::post().to(post_reset))
            .route("/ws", web::get().to(ws_handler));

        if static_dir_exists {
            // İçerik-hash'li asset'ler (assets/index-<hash>.js) sonsuza dek
            // önbelleklenebilir: içerik değişirse dosya adı da değişir.
            // Scope içteki middleware olduğu için başlığı önce o koyar;
            // app seviyesindeki `no-cache` varsayılanı üstüne yazmaz
            // (DefaultHeaders yalnız eksik başlığı ekler).
            app = app.service(
                web::scope("/assets")
                    .wrap(
                        DefaultHeaders::new()
                            .add(("Cache-Control", "public, max-age=31536000, immutable")),
                    )
                    .service(Files::new("", format!("{static_dir}/assets"))),
            );
            app = app.service(Files::new("/", static_dir.clone()).index_file("index.html"));
        }
        app
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}

/// Arka plan sezon loop'u — her `TICK_SECONDS` bir tick ilerletir, yayınlar
/// ve debug log'a yazar.
fn spawn_tick_loop(
    driver: Arc<RwLock<SimDriver>>,
    tx: broadcast::Sender<Arc<str>>,
    log: Arc<LogSink>,
    archive: Option<SeasonArchive>,
) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(TICK_SECONDS));
        loop {
            interval.tick().await;
            let (json, block, finished) = {
                let mut d = driver.write().await;
                let finished = d.step();
                let block = format_tick_block(&d.state, &d.last_report, d.season);
                (serde_json::to_string(&d.snapshot()), block, finished)
            };
            // Sezon kapandıysa denetimini arşivle (kilit dışında — IO tick'i
            // bekletmesin).
            if let (Some(done), Some(a)) = (finished, archive.as_ref()) {
                a.write(&done);
            }
            log.push_block(&block);
            match json {
                Ok(s) => {
                    // Alıcı yoksa hata önemsiz (kimse izlemiyor).
                    let _ = tx.send(Arc::from(s.as_str()));
                }
                Err(e) => tracing::error!(error = %e, "snapshot serileştirme hatası"),
            }
        }
    });
}

async fn get_snapshot(state: web::Data<AppState>) -> impl Responder {
    let snapshot = state.driver.read().await.snapshot();
    HttpResponse::Ok().json(snapshot)
}

/// Son 20 sezonu özet olarak döndürür (en yeni önce).
async fn get_seasons(state: web::Data<AppState>) -> impl Responder {
    let d = state.driver.read().await;
    let mut history = d.season_history.clone();
    history.reverse();
    HttpResponse::Ok().json(history)
}

/// Bu sezonun **canlı** denge denetimi — rol adaleti, arz/talep, üretim
/// marjı, para arzı, ürün defteri.
///
/// Ham olay akışı (`/api/log`) "ne oldu" sorusuna cevap verir ama sezonda
/// 48 MB tutar ve "bir sorun var mı" sorusunu cevaplamaz. Bu endpoint aynı
/// soruyu birkaç KB'de cevaplar: sorun varsa hangi rolde, hangi üründe,
/// hangi kanalda olduğunu gösteren toplulaştırılmış tablolar.
async fn get_audit(state: web::Data<AppState>) -> impl Responder {
    let d = state.driver.read().await;
    HttpResponse::Ok().json(serde_json::json!({
        "season": d.season,
        "tick": d.state.current_tick.value(),
        "season_ticks": d.season_ticks,
        "report": d.audit_report(),
    }))
}

/// Şehir detay sayfası — fabrikalar, sahipler, stok, kim kimle iş yapıyor.
///
/// Snapshot'ta değil çünkü her tick yayınlanan pakete her şehrin envanteri
/// ve işlem defteri girseydi yayın birkaç yüz KB'ye çıkardı. Bu veri
/// tıklanınca, tek şehir için hesaplanır.
async fn get_city(state: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let Some(city) = moneywar_web::dto::parse_city(&path) else {
        return HttpResponse::NotFound().json(serde_json::json!({ "error": "bilinmeyen şehir" }));
    };
    let d = state.driver.read().await;
    HttpResponse::Ok().json(moneywar_web::detail::city_detail(&d.state, &d.ledger, city))
}

/// Izgara hücresi detayı — bir ürünün tüm şehirlerdeki fiyat karnesi.
async fn get_bucket(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> impl Responder {
    let (city_slug, product_slug) = path.into_inner();
    let (Some(city), Some(product)) = (
        moneywar_web::dto::parse_city(&city_slug),
        moneywar_web::dto::parse_product(&product_slug),
    ) else {
        return HttpResponse::NotFound()
            .json(serde_json::json!({ "error": "bilinmeyen şehir/ürün" }));
    };
    let d = state.driver.read().await;
    HttpResponse::Ok().json(moneywar_web::detail::bucket_detail(&d.state, city, product))
}

/// Tüm kovaların fiyat geçmişi — tek istekte.
///
/// Izgaradaki sparkline'lar tarayıcıda birikiyordu: sayfayı açtığın tick'ten
/// itibaren dolduğu için "sezon boyunca ne oldu" görünmüyordu. Sunucu geçmişi
/// zaten tutuyor (`state.price_history`); bu endpoint bağlanan istemcinin onu
/// bir kerede alıp grafiği **sezon başından** çizmesini sağlar.
///
/// 60 kova × yüzlerce tick ağır olacağı için nokta sayısı seyreltilir.
async fn get_history(state: web::Data<AppState>) -> impl Responder {
    let d = state.driver.read().await;
    HttpResponse::Ok().json(moneywar_web::dto::build_all_history(&d.state))
}

/// Firma detay sayfası — fabrikalar, envanter, son işlemler, güven ilişkileri.
async fn get_firm(state: web::Data<AppState>, path: web::Path<u64>) -> impl Responder {
    let d = state.driver.read().await;
    match moneywar_web::detail::firm_detail(&d.state, &d.ledger, PlayerId::new(*path)) {
        Some(detail) => HttpResponse::Ok().json(detail),
        None => HttpResponse::NotFound().json(serde_json::json!({ "error": "firma yok" })),
    }
}

/// Fabrika detay sayfası — kadro, girdi durumu, marj, üretim geçmişi.
async fn get_factory(state: web::Data<AppState>, path: web::Path<u64>) -> impl Responder {
    let d = state.driver.read().await;
    match moneywar_web::detail::factory_detail(&d.state, &d.ledger, FactoryId::new(*path)) {
        Some(detail) => HttpResponse::Ok().json(detail),
        None => HttpResponse::NotFound().json(serde_json::json!({ "error": "fabrika yok" })),
    }
}

/// İlişki ağı — kim kiminle çalışıyor, kim kime düşman.
///
/// Motorda ilişki iki yönlü işliyor (olay kin doğurur, güven teklifi
/// yükseltir) ama arayüzde görünmüyordu; akışta "KİN" satırı geçip
/// kayboluyordu. Bu endpoint ağın tamamını tek resimde verir.
async fn get_relations(state: web::Data<AppState>) -> impl Responder {
    let d = state.driver.read().await;
    HttpResponse::Ok().json(moneywar_web::detail::relations_graph(&d.state, &d.ledger))
}

/// Mevcut sezonu sıfırlar — tick 0'dan başlar, önceki skor geçmişe eklenir.
async fn post_reset(state: web::Data<AppState>) -> impl Responder {
    {
        let mut d = state.driver.write().await;
        d.reset_season();
    }
    // Sıfırlanmış snapshot'ı broadcast et.
    if let Ok(json) = serde_json::to_string(&state.driver.read().await.snapshot()) {
        let _ = state.tx.send(Arc::from(json.as_str()));
    }
    HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
struct SeriesQuery {
    city: String,
    product: String,
}

async fn get_series(state: web::Data<AppState>, q: web::Query<SeriesQuery>) -> impl Responder {
    let (Some(city), Some(product)) = (dto::parse_city(&q.city), dto::parse_product(&q.product))
    else {
        return HttpResponse::BadRequest().body("geçersiz city/product");
    };
    let series = dto::build_series(&state.driver.read().await.state, city, product);
    HttpResponse::Ok().json(series)
}

#[derive(Debug, Deserialize)]
struct LogQuery {
    /// Son kaç satır (varsayılan 2000, 0 → tümü).
    tail: Option<usize>,
}

/// Tick-by-tick ekonomi debug log'unu düz metin döndürür (sim formatı).
async fn get_log(state: web::Data<AppState>, q: web::Query<LogQuery>) -> impl Responder {
    let n = q.tail.unwrap_or(2000);
    HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .body(state.log.tail(n))
}

/// WS upgrade — bağlanan izleyiciye önce mevcut snapshot, sonra her tick yayını.
async fn ws_handler(
    req: HttpRequest,
    body: web::Payload,
    state: web::Data<AppState>,
) -> Result<HttpResponse, actix_web::Error> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, body)?;

    let mut rx = state.tx.subscribe();
    let initial = serde_json::to_string(&state.driver.read().await.snapshot()).ok();

    actix_web::rt::spawn(async move {
        // İlk yükleme: anlık snapshot.
        if let Some(s) = initial
            && session.text(s).await.is_err()
        {
            return;
        }

        loop {
            tokio::select! {
                // Sunucudan yayın → istemciye ilet.
                msg = rx.recv() => match msg {
                    Ok(payload) => {
                        if session.text(payload.as_ref()).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                },
                // İstemciden mesaj → ping/close yönet.
                client = msg_stream.next() => match client {
                    Some(Ok(actix_ws::Message::Ping(bytes))) => {
                        if session.pong(&bytes).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(actix_ws::Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                },
            }
        }

        let _ = session.close(None).await;
    });

    Ok(response)
}
