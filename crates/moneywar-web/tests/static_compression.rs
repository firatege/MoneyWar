//! Statik sayfalar sıkıştırılmış gider, WebSocket el sıkışması bozulmaz.
//!
//! Canlıdaki `/sirketler/` raporu ~1,9 MB'tı ve sıkıştırmasız gidiyordu.
//! İmajda `.br`/`.gz` kardeşi olan dosyalar hazır baytlarıyla verilir; testte
//! kardeşler bilerek sahte baytlardır: yanıt onlarla birebir aynıysa dosya
//! diskten geldi ve ikinci kez sıkıştırılmadı demektir.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use actix_web::http::{StatusCode, header};
use actix_web::{App, HttpRequest, HttpResponse, test, web};
use moneywar_web::serve::{compress, configure_static};

/// Raporu taklit eden büyük, tekrarlı bir HTML (~360 KB).
fn big_page() -> String {
    let row = "<tr><td>Şirket</td><td class=\"num\">1.234.567</td><td>İstanbul</td></tr>\n";
    format!("<!doctype html><table>{}</table>", row.repeat(4_000))
}

fn static_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("static-gz-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sirketler")).unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(dir.join("index.html"), "<!doctype html><div id=root></div>").unwrap();
    std::fs::write(dir.join("sirketler/index.html"), big_page()).unwrap();
    std::fs::write(
        dir.join("assets/index-abc.js"),
        "console.info(1);\n".repeat(5_000),
    )
    .unwrap();
    dir
}

/// `harita.html`'in hazır kardeşleri (sahte baytlar, gerçek sıkıştırma değil).
const MAP_BR: &[u8] = b"\x8bBROTLI-PRECOMPRESSED-harita";
const MAP_GZ: &[u8] = b"\x1f\x8bGZIP-PRECOMPRESSED-harita";

/// `sirketler/harita.html` + `.br` + `.gz` ve `assets/app-abc.js` + `.br` yazar.
fn with_siblings(dir: &Path) {
    std::fs::write(dir.join("sirketler/harita.html"), big_page()).unwrap();
    std::fs::write(dir.join("sirketler/harita.html.br"), MAP_BR).unwrap();
    std::fs::write(dir.join("sirketler/harita.html.gz"), MAP_GZ).unwrap();
    std::fs::write(dir.join("sirketler/index.html.br"), MAP_BR).unwrap();
    std::fs::write(
        dir.join("assets/app-abc.js"),
        "console.info(2);\n".repeat(5_000),
    )
    .unwrap();
    std::fs::write(dir.join("assets/app-abc.js.br"), MAP_BR).unwrap();
}

/// Canlıdaki `/ws` gibi: el sıkışmayı `actix_ws` yapar.
async fn ws(req: HttpRequest, body: web::Payload) -> actix_web::Result<HttpResponse> {
    let (response, _session, _stream) = actix_ws::handle(&req, body)?;
    Ok(response)
}

/// Canlıdaki API gibi büyük, dinamik JSON.
async fn api_big() -> HttpResponse {
    let rows: Vec<_> = (0..4_000)
        .map(|i| serde_json::json!({"id": i, "name": "Şirket", "cash": 1_234_567}))
        .collect();
    HttpResponse::Ok().json(rows)
}

macro_rules! app {
    ($dir:expr) => {
        test::init_service(
            App::new()
                .wrap(compress())
                .route("/ws", web::get().to(ws))
                .route("/api/big", web::get().to(api_big))
                .configure(configure_static($dir)),
        )
        .await
    };
}

#[actix_web::test]
async fn company_page_is_gzipped_when_client_accepts_it() {
    let dir = static_dir("gzip");
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);
    let original = big_page().len();

    let req = test::TestRequest::get()
        .uri("/sirketler/")
        .insert_header((header::ACCEPT_ENCODING, "gzip"))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers().get(header::CONTENT_ENCODING).unwrap(), "gzip");
    let body = test::read_body(res).await;
    assert_eq!(&body[..2], &[0x1f, 0x8b], "gzip sihirli baytları");
    assert!(body.len() * 10 < original, "{} / {original}", body.len());
}

#[actix_web::test]
async fn brotli_is_preferred_and_assets_keep_their_cache_header() {
    let dir = static_dir("br");
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let req = test::TestRequest::get()
        .uri("/assets/index-abc.js")
        .insert_header((header::ACCEPT_ENCODING, "gzip, br"))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers().get(header::CONTENT_ENCODING).unwrap(), "br");
    assert_eq!(
        res.headers().get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=31536000, immutable"
    );
}

#[actix_web::test]
async fn page_is_plain_without_accept_encoding() {
    let dir = static_dir("plain");
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let req = test::TestRequest::get().uri("/sirketler/").to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().get(header::CONTENT_ENCODING).is_none());
    let body = test::read_body(res).await;
    assert_eq!(body.len(), big_page().len());
}

#[actix_web::test]
async fn websocket_handshake_is_not_compressed() {
    let dir = static_dir("ws");
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let req = test::TestRequest::get()
        .uri("/ws")
        .insert_header((header::UPGRADE, "websocket"))
        .insert_header((header::CONNECTION, "Upgrade"))
        .insert_header((header::SEC_WEBSOCKET_VERSION, "13"))
        .insert_header((header::SEC_WEBSOCKET_KEY, "dGhlIHNhbXBsZSBub25jZQ=="))
        .insert_header((header::ACCEPT_ENCODING, "gzip, br"))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::SWITCHING_PROTOCOLS);
    assert!(res.headers().get(header::CONTENT_ENCODING).is_none());
    assert_eq!(
        res.headers().get(header::SEC_WEBSOCKET_ACCEPT).unwrap(),
        "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
    );
}

/// GET atar; (durum, başlıklar, gövde) döner.
macro_rules! get {
    ($app:expr, $uri:expr, $accept:expr) => {{
        let mut req = test::TestRequest::get().uri($uri);
        if let Some(accept) = $accept {
            req = req.insert_header((header::ACCEPT_ENCODING, accept));
        }
        let res = test::call_service($app, req.to_request()).await;
        let status = res.status();
        let headers = res.headers().clone();
        let body = test::read_body(res).await.to_vec();
        (status, headers, body)
    }};
}

fn vary_has_accept_encoding(headers: &actix_web::http::header::HeaderMap) -> bool {
    headers.get_all(header::VARY).any(|v| {
        v.to_str()
            .unwrap()
            .to_ascii_lowercase()
            .contains("accept-encoding")
    })
}

#[actix_web::test]
async fn precompressed_brotli_is_served_byte_for_byte() {
    let dir = static_dir("pre-br");
    with_siblings(&dir);
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let (_, plain_headers, _) = get!(&app, "/sirketler/harita.html", None::<&str>);
    let (status, headers, body) = get!(&app, "/sirketler/harita.html", Some("gzip, br"));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "br");
    assert_eq!(
        body, MAP_BR,
        "hazır dosya olduğu gibi, ikinci kez sıkıştırılmadan"
    );
    assert_eq!(
        headers.get(header::CONTENT_TYPE),
        plain_headers.get(header::CONTENT_TYPE)
    );
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("text/html"),
        "{headers:?}"
    );
    assert!(vary_has_accept_encoding(&headers), "{headers:?}");
    assert_eq!(
        headers.get(header::CACHE_CONTROL),
        None,
        "sayfa: app varsayılanı geçerli"
    );
}

#[actix_web::test]
async fn precompressed_gzip_is_served_when_brotli_not_accepted() {
    let dir = static_dir("pre-gz");
    with_siblings(&dir);
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let (status, headers, body) = get!(&app, "/sirketler/harita.html", Some("gzip"));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
    assert_eq!(body, MAP_GZ);
    assert!(vary_has_accept_encoding(&headers));
}

#[actix_web::test]
async fn directory_index_uses_precompressed_sibling() {
    let dir = static_dir("pre-index");
    with_siblings(&dir);
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let (status, headers, body) = get!(&app, "/sirketler/", Some("br"));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "br");
    assert_eq!(body, MAP_BR);
}

#[actix_web::test]
async fn plain_file_without_accept_encoding_even_if_siblings_exist() {
    let dir = static_dir("pre-plain");
    with_siblings(&dir);
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let (status, headers, body) = get!(&app, "/sirketler/harita.html", None::<&str>);
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::CONTENT_ENCODING).is_none());
    assert_eq!(body, big_page().into_bytes());

    let (_, headers, body) = get!(&app, "/sirketler/harita.html", Some("identity"));
    assert!(headers.get(header::CONTENT_ENCODING).is_none());
    assert_eq!(body, big_page().into_bytes());
}

#[actix_web::test]
async fn precompressed_asset_keeps_immutable_cache_header() {
    let dir = static_dir("pre-asset");
    with_siblings(&dir);
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let (status, headers, body) = get!(&app, "/assets/app-abc.js", Some("br"));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "br");
    assert_eq!(body, MAP_BR);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("javascript"),
        "{headers:?}"
    );
    assert_eq!(
        headers.get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=31536000, immutable"
    );
}

#[actix_web::test]
async fn stale_sibling_is_never_served() {
    let dir = static_dir("pre-stale");
    with_siblings(&dir);
    let old = SystemTime::now() - Duration::from_secs(3_600);
    std::fs::File::options()
        .write(true)
        .open(dir.join("sirketler/harita.html.br"))
        .unwrap()
        .set_modified(old)
        .unwrap();
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    // Bayat `.br` atlanır, taze `.gz` verilir.
    let (_, headers, body) = get!(&app, "/sirketler/harita.html", Some("br, gzip"));
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
    assert_eq!(body, MAP_GZ);
    // Yalnız br kabul eden istemci: bayat kardeş yerine anında sıkıştırma.
    let (_, headers, body) = get!(&app, "/sirketler/harita.html", Some("br"));
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "br");
    assert_ne!(body, MAP_BR);
}

#[actix_web::test]
async fn api_json_is_still_compressed_on_the_fly() {
    let dir = static_dir("api");
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let (status, headers, body) = get!(&app, "/api/big", Some("gzip"));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
    assert_eq!(&body[..2], &[0x1f, 0x8b]);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("application/json")
    );
}

#[actix_web::test]
async fn range_request_skips_precompressed_sibling() {
    let dir = static_dir("pre-range");
    with_siblings(&dir);
    let dir_str = dir.to_str().unwrap().to_owned();
    let app = app!(&dir_str);

    let req = test::TestRequest::get()
        .uri("/sirketler/harita.html")
        .insert_header((header::ACCEPT_ENCODING, "br"))
        .insert_header((header::RANGE, "bytes=0-9"))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::PARTIAL_CONTENT);
    let body = test::read_body(res).await;
    assert_eq!(&body[..], &big_page().as_bytes()[..10]);
}
