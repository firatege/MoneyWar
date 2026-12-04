//! Salt okunur uç noktalar: `/api/companies/{games,summary,events,facility}`.
//!
//! - Her istek kendi salt okunur bağlantısını açar (`query_only`); `SQLite` işi
//!   `web::block` içinde, aynı anda en çok `READ_PERMITS` sorgu.
//! - Bütün değerler `params` ile sınırlanır ve sorgulara parametre olarak
//!   bağlanır. Hata iletileri yol ya da SQL içermez; ayrıntı sunucu log'unda.
//! - Yanıtlar uygulamanın geri kalanı gibi düz JSON; hata `{"error": "..."}`.

use std::path::PathBuf;
use std::time::Duration;

use actix_web::{HttpResponse, error::QueryPayloadError, http::StatusCode, web};
use moneywar_companies_log::{
    Connection, LogError, params,
    read::{self, EventFilter, EventRow, FacilityRow, GameRow},
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::CompanyLog;

/// Olay sayfasının varsayılan ve en büyük boyu.
const DEFAULT_LIMIT: u32 = 100;
const MAX_LIMIT: u32 = 500;
/// Sayfalamada atlanabilecek en çok satır (bir oyunda ~200 bin olay var).
const MAX_OFFSET: u32 = 1_000_000;
/// Okuma sırası için en uzun bekleme.
const PERMIT_WAIT: Duration = Duration::from_secs(5);

/// Uç noktaları `/api/companies` altına kaydeder. Bozuk sorgu metni de JSON
/// hatası döner (yalnız bu kapsamda).
pub fn configure(cfg: &mut web::ServiceConfig) {
    let query = web::QueryConfig::default().error_handler(|_: QueryPayloadError, _| {
        ApiError::BadRequest("geçersiz sorgu".to_owned()).into()
    });
    cfg.service(
        web::scope("/api/companies")
            .app_data(query)
            .route("/games", web::get().to(games))
            .route("/summary", web::get().to(summary))
            .route("/events", web::get().to(events))
            .route("/facility", web::get().to(facility)),
    );
}

/// Sorgu metninin bütün alanları; hepsi metin, ayrıştırma `params` ile.
#[derive(Debug, Default, Deserialize)]
struct Query {
    game: Option<String>,
    kind: Option<String>,
    region: Option<String>,
    actor: Option<String>,
    #[serde(rename = "type")]
    facility: Option<String>,
    from: Option<String>,
    to: Option<String>,
    limit: Option<String>,
    offset: Option<String>,
}

#[derive(Debug)]
enum ApiError {
    BadRequest(String),
    NotFound(&'static str),
    /// Veritabanı henüz yok (kayıt ilk kez sürüyor).
    NotReady,
    Disabled,
    Busy,
    Internal,
}

impl From<LogError> for ApiError {
    fn from(error: LogError) -> Self {
        match error {
            LogError::Invalid(message) => Self::BadRequest(message),
            other => {
                tracing::error!(error = %other, "oyun kaydı okunamadı");
                Self::Internal
            }
        }
    }
}

impl ApiError {
    fn response(&self) -> HttpResponse {
        let (status, message) = match self {
            Self::BadRequest(m) => (StatusCode::BAD_REQUEST, m.as_str()),
            Self::NotFound(m) => (StatusCode::NOT_FOUND, *m),
            Self::NotReady => (
                StatusCode::SERVICE_UNAVAILABLE,
                "oyun kaydı henüz hazır değil",
            ),
            Self::Disabled => (
                StatusCode::SERVICE_UNAVAILABLE,
                "oyun kaydı bu sunucuda kapalı",
            ),
            Self::Busy => (
                StatusCode::SERVICE_UNAVAILABLE,
                "sunucu meşgul, biraz sonra dene",
            ),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "oyun kaydı okunamadı"),
        };
        HttpResponse::build(status).json(json!({ "error": message }))
    }
}

impl From<ApiError> for actix_web::Error {
    fn from(error: ApiError) -> Self {
        actix_web::error::InternalError::from_response("geçersiz sorgu", error.response()).into()
    }
}

/// Salt okunur bağlantıda `work`'ü engelleyici iş havuzunda çalıştırır.
async fn with_db<F>(state: &CompanyLog, work: F) -> Result<Value, ApiError>
where
    F: FnOnce(&Connection) -> Result<Value, ApiError> + Send + 'static,
{
    let db: PathBuf = state.db().ok_or(ApiError::Disabled)?.to_path_buf();
    let permit = tokio::time::timeout(PERMIT_WAIT, state.permits.acquire())
        .await
        .map_err(|_| ApiError::Busy)?
        .map_err(|_| ApiError::Busy)?;
    let result = web::block(move || {
        if !db.is_file() {
            return Err(ApiError::NotReady);
        }
        let conn = read::open_read_only(&db)?;
        work(&conn)
    })
    .await;
    drop(permit);
    result.map_err(|error| {
        tracing::error!(%error, "oyun kaydı işi çalıştırılamadı");
        ApiError::Internal
    })?
}

fn reply(result: Result<Value, ApiError>) -> HttpResponse {
    match result {
        Ok(body) => HttpResponse::Ok().json(body),
        Err(error) => error.response(),
    }
}

fn opt(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str)
}

/// Oyunun numarası ve satırı; yoksa 404.
fn game_of(conn: &Connection, q: &Query) -> Result<GameRow, ApiError> {
    let text = q
        .game
        .as_deref()
        .ok_or_else(|| ApiError::BadRequest("game gerekli".to_owned()))?;
    let id = params::game(text)?;
    read::game(conn, id)?.ok_or(ApiError::NotFound("oyun yok"))
}

/// `type`: tesis/mal adı ya da tür numarası, bu oyunda.
fn facility_of(conn: &Connection, game: i64, value: &str) -> Result<i64, ApiError> {
    let name = params::text(value, "type")?;
    let number = read::find_kind(conn, game, &name)?;
    let known = read::kinds(conn, game)?;
    number
        .filter(|n| known.iter().any(|k| k.number == *n))
        .ok_or_else(|| ApiError::BadRequest("bilinmeyen tesis türü".to_owned()))
}

fn game_json(g: &GameRow) -> Value {
    json!({
        "game": g.game, "app_version": g.app_version, "rules_set": g.rules_set,
        "world": g.world, "months": g.months, "status": g.status, "events": g.events,
        "facility_rows": g.facility_rows, "started_at": g.started_at,
    })
}

/// `GET /api/companies/games`: kaydedicinin durumu ve oyunlar.
async fn games(state: web::Data<CompanyLog>) -> HttpResponse {
    let recorder = state.status();
    let result = with_db(&state, |conn| {
        let list: Vec<Value> = read::games(conn)?.iter().map(game_json).collect();
        Ok(json!({ "games": list }))
    })
    .await;
    let list = match result {
        Ok(body) => body["games"].clone(),
        Err(ApiError::NotReady | ApiError::Disabled) => json!([]),
        Err(error) => return error.response(),
    };
    HttpResponse::Ok().json(json!({ "recorder": recorder, "games": list }))
}

/// `GET /api/companies/summary?game=`: oyun, adlar ve tür başına olay sayısı.
async fn summary(state: web::Data<CompanyLog>, q: web::Query<Query>) -> HttpResponse {
    let q = q.into_inner();
    reply(
        with_db(&state, move |conn| {
            let g = game_of(conn, &q)?;
            let kinds: Vec<Value> = (read::kinds(conn, g.game)?.iter())
                .map(|k| json!({ "number": k.number, "facility": k.facility, "good": k.good }))
                .collect();
            let counts: Vec<Value> = (read::kind_counts(conn, Some(g.game))?.into_iter())
                .map(|(kind, count)| json!({ "kind": kind, "count": count }))
                .collect();
            Ok(json!({
                "game": game_json(&g),
                "regions": params::region_names(),
                "kinds": kinds,
                "markets": read::markets(conn, g.game)?,
                "firms": read::firms(conn, g.game)?,
                "event_kinds": counts,
            }))
        })
        .await,
    )
}

fn event_filter(conn: &Connection, game: i64, q: &Query) -> Result<EventFilter, ApiError> {
    Ok(EventFilter {
        game: Some(game),
        months: params::month_range(opt(q.from.as_ref()), opt(q.to.as_ref()))?,
        kind: q.kind.as_deref().map(params::event_kind).transpose()?,
        region: q.region.as_deref().map(params::region).transpose()?,
        actor: q.actor.as_deref().map(params::actor).transpose()?,
        facility: q
            .facility
            .as_deref()
            .map(|t| facility_of(conn, game, t))
            .transpose()?,
        limit: Some(params::bounded(
            opt(q.limit.as_ref()),
            "limit",
            DEFAULT_LIMIT,
            MAX_LIMIT,
        )?),
        offset: Some(params::bounded(
            opt(q.offset.as_ref()),
            "offset",
            0,
            MAX_OFFSET,
        )?),
    })
}

fn region_json(index: Option<i64>) -> Value {
    index
        .and_then(params::region_name)
        .map_or(Value::Null, Value::from)
}

fn event_json(e: &EventRow) -> Value {
    json!({
        "month": e.month, "seq": e.seq, "kind": e.kind, "actor": e.actor,
        "actor_id": e.actor_id, "region": region_json(e.region),
        "other_region": region_json(e.other_region), "facility": e.facility, "good": e.good,
        "partner": e.partner, "reason": e.reason, "previous": e.previous, "amount": e.amount,
        "units": e.units, "price": e.price, "extra": e.extra, "before": e.before,
        "after": e.after,
    })
}

/// `GET /api/companies/events?game=&kind=&region=&actor=&type=&from=&to=&limit=&offset=`
async fn events(state: web::Data<CompanyLog>, q: web::Query<Query>) -> HttpResponse {
    let q = q.into_inner();
    reply(
        with_db(&state, move |conn| {
            let g = game_of(conn, &q)?;
            let filter = event_filter(conn, g.game, &q)?;
            let rows: Vec<Value> = read::events(conn, &filter)?
                .iter()
                .map(event_json)
                .collect();
            Ok(json!({
                "game": g.game,
                "total": read::count_events(conn, &filter)?,
                "limit": filter.limit,
                "offset": filter.offset,
                "events": rows,
            }))
        })
        .await,
    )
}

fn facility_json(r: &FacilityRow) -> Value {
    json!({
        "month": r.month, "levels": r.levels, "independent": r.independent,
        "places": r.places, "jobs": r.jobs, "staff": r.staff, "wage": r.wage,
        "premium_bps": r.premium_bps, "price": r.price, "stock": r.stock,
        "produced": r.produced, "sold": r.sold, "sales": r.sales, "profit": r.profit,
        "payout": r.payout, "cash": r.cash, "decision": r.decision,
        "pay_decision": r.pay_decision,
    })
}

/// `GET /api/companies/facility?game=&region=&type=&from=&to=`: tesisin
/// aylık geçmişi.
async fn facility(state: web::Data<CompanyLog>, q: web::Query<Query>) -> HttpResponse {
    let q = q.into_inner();
    reply(
        with_db(&state, move |conn| {
            let g = game_of(conn, &q)?;
            let need = |v: &Option<String>, name: &str| {
                v.clone()
                    .ok_or_else(|| ApiError::BadRequest(format!("{name} gerekli")))
            };
            let region = params::region(&need(&q.region, "region")?)?;
            let kind = facility_of(conn, g.game, &need(&q.facility, "type")?)?;
            let months = params::month_range(opt(q.from.as_ref()), opt(q.to.as_ref()))?;
            let rows: Vec<Value> = (read::facility_history(conn, g.game, (region, kind), months)?)
                .iter()
                .map(facility_json)
                .collect();
            Ok(json!({
                "game": g.game,
                "region": region_json(Some(region)),
                "type": kind,
                "rows": rows,
            }))
        })
        .await,
    )
}
