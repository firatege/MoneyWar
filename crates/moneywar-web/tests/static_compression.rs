//! Statik sayfalar sıkıştırılmış gider, WebSocket el sıkışması bozulmaz.
//!
//! Canlıdaki `/sirketler/` raporu ~1,9 MB'tı ve sıkıştırmasız gidiyordu.

use std::path::PathBuf;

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

/// Canlıdaki `/ws` gibi: el sıkışmayı `actix_ws` yapar.
async fn ws(req: HttpRequest, body: web::Payload) -> actix_web::Result<HttpResponse> {
    let (response, _session, _stream) = actix_ws::handle(&req, body)?;
    Ok(response)
}

macro_rules! app {
    ($dir:expr) => {
        test::init_service(
            App::new()
                .wrap(compress())
                .route("/ws", web::get().to(ws))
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
