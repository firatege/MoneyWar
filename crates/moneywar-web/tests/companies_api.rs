//! `/api/companies/*`: kısa bir kayıt üzerinde parametre denetimi, sınırlar,
//! boş/yok veritabanı ve hata gövdeleri.

use std::path::{Path, PathBuf};

use actix_web::{App, http::StatusCode, test, web};
use moneywar_companies_log::{
    Log,
    live::{LivePlan, record_missing},
};
use moneywar_web::companies::{CompanyLog, configure};
use serde_json::Value;

const MONTHS: u32 = 12;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("companies-api-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Bir oyunluk kısa kayıt.
fn recorded(name: &str) -> PathBuf {
    let db = temp_dir(name).join("games.db");
    let plan = LivePlan {
        games: 1,
        months: MONTHS,
        ..LivePlan::default()
    };
    let mut log = Log::open(&db).unwrap();
    record_missing(&mut log, &plan, "1", &mut || {}).unwrap();
    db
}

async fn get(db: Option<&Path>, uri: &str) -> (StatusCode, Value) {
    let state = web::Data::new(CompanyLog::new(db.map(Path::to_path_buf)));
    let app = test::init_service(App::new().app_data(state).configure(configure)).await;
    let response = test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
    let status = response.status();
    let body = test::read_body(response).await;
    let text = String::from_utf8_lossy(&body).to_string();
    assert!(!text.contains("SELECT") && !text.contains("/tmp"), "{text}");
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

fn error(body: &Value) -> &str {
    body["error"].as_str().unwrap_or_default()
}

#[actix_web::test]
async fn disabled_and_missing_databases() {
    let (status, body) = get(None, "/api/companies/games").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["recorder"]["state"], "disabled");
    assert_eq!(body["games"], serde_json::json!([]));
    let (status, _) = get(None, "/api/companies/events?game=1").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    let missing = temp_dir("missing").join("games.db");
    let (status, body) = get(Some(&missing), "/api/companies/games").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["recorder"]["state"], "waiting");
    assert_eq!(body["games"], serde_json::json!([]));
    let (status, body) = get(Some(&missing), "/api/companies/summary?game=1").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(!error(&body).is_empty());
    assert!(!missing.exists(), "okuma dosya kurmamalı");
}

#[actix_web::test]
async fn games_and_summary() {
    let db = recorded("summary");
    let (status, body) = get(Some(&db), "/api/companies/games").await;
    assert_eq!(status, StatusCode::OK);
    let game = &body["games"][0];
    assert_eq!(game["status"], "done");
    assert_eq!(game["months"], MONTHS);
    assert_eq!(game["app_version"], env!("CARGO_PKG_VERSION"));

    let (status, body) = get(Some(&db), "/api/companies/summary?game=1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["regions"].as_array().unwrap().len(), 7);
    assert!(!body["kinds"].as_array().unwrap().is_empty());
    assert!(!body["event_kinds"].as_array().unwrap().is_empty());

    for (uri, want) in [
        ("/api/companies/summary?game=99", StatusCode::NOT_FOUND),
        ("/api/companies/summary", StatusCode::BAD_REQUEST),
        ("/api/companies/summary?game=abc", StatusCode::BAD_REQUEST),
        ("/api/companies/summary?game=0", StatusCode::BAD_REQUEST),
        (
            "/api/companies/summary?game=1%20OR%201=1",
            StatusCode::BAD_REQUEST,
        ),
        ("/api/companies/summary?game=%ZZ", StatusCode::BAD_REQUEST),
    ] {
        let (status, body) = get(Some(&db), uri).await;
        assert_eq!(status, want, "{uri}");
        assert!(!error(&body).is_empty(), "{uri}: JSON hata gövdesi");
    }
    std::fs::remove_dir_all(db.parent().unwrap()).unwrap();
}

#[actix_web::test]
async fn events_are_paged_filtered_and_bounded() {
    let db = recorded("events");
    let (status, all) = get(Some(&db), "/api/companies/events?game=1").await;
    assert_eq!(status, StatusCode::OK);
    let total = all["total"].as_i64().unwrap();
    assert!(
        total > 100,
        "kısa oyunda da 100'den çok olay olmalı: {total}"
    );
    assert_eq!(all["events"].as_array().unwrap().len(), 100);
    assert_eq!(all["limit"], 100);

    let (_, page) = get(Some(&db), "/api/companies/events?game=1&limit=5&offset=10").await;
    assert_eq!(
        page["events"].as_array().unwrap()[..],
        all["events"].as_array().unwrap()[10..15]
    );
    let (status, _) = get(Some(&db), "/api/companies/events?game=1&limit=500").await;
    assert_eq!(status, StatusCode::OK);

    let (_, shipments) = get(
        Some(&db),
        "/api/companies/events?game=1&kind=trade.shipment&from=2&to=5&limit=500",
    )
    .await;
    let rows = shipments["events"].as_array().unwrap();
    assert!(
        rows.iter()
            .all(|e| e["kind"] == "trade.shipment"
                && (2..=5).contains(&e["month"].as_i64().unwrap()))
    );

    let (_, region) = get(Some(&db), "/api/companies/events?game=1&region=0&limit=500").await;
    let name = region["events"][0]["region"].as_str().unwrap().to_owned();
    let (_, by_name) = get(
        Some(&db),
        &format!(
            "/api/companies/events?game=1&region={}&limit=500",
            urlencode(&name)
        ),
    )
    .await;
    assert_eq!(by_name["total"], region["total"]);

    let (status, state) = get(Some(&db), "/api/companies/events?game=1&actor=state").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        state["events"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["actor"] == "state")
    );

    for uri in [
        "/api/companies/events?game=1&limit=501",
        "/api/companies/events?game=1&limit=-1",
        "/api/companies/events?game=1&offset=1000001",
        "/api/companies/events?game=1&kind=nope",
        "/api/companies/events?game=1&kind=x'%20OR%20'1'='1",
        "/api/companies/events?game=1&region=99",
        "/api/companies/events?game=1&actor=firm:x",
        "/api/companies/events?game=1&type=no-such-kind",
        "/api/companies/events?game=1&type=99999",
        "/api/companies/events?game=1&from=9&to=3",
        "/api/companies/events?game=1&from=100001",
    ] {
        let (status, body) = get(Some(&db), uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert!(!error(&body).is_empty(), "{uri}");
    }
    let long = format!("/api/companies/events?game=1&region={}", "a".repeat(65));
    assert_eq!(get(Some(&db), &long).await.0, StatusCode::BAD_REQUEST);
    std::fs::remove_dir_all(db.parent().unwrap()).unwrap();
}

#[actix_web::test]
async fn facility_history() {
    let db = recorded("facility");
    let (_, summary) = get(Some(&db), "/api/companies/summary?game=1").await;
    let facility = summary["kinds"][0]["facility"].as_str().unwrap().to_owned();
    let mut found = None;
    for region in 0..7 {
        let uri = format!(
            "/api/companies/facility?game=1&region={region}&type={}",
            urlencode(&facility)
        );
        let (status, body) = get(Some(&db), &uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        if !body["rows"].as_array().unwrap().is_empty() {
            found = Some((region, body));
            break;
        }
    }
    let (region, body) = found.expect("bir bölgede bu tesis olmalı");
    assert_eq!(body["rows"].as_array().unwrap().len(), MONTHS as usize);

    let uri = format!(
        "/api/companies/facility?game=1&region={region}&type={}&from=3&to=5",
        urlencode(&facility)
    );
    let (_, ranged) = get(Some(&db), &uri).await;
    let months: Vec<i64> = (ranged["rows"].as_array().unwrap().iter())
        .map(|r| r["month"].as_i64().unwrap())
        .collect();
    assert_eq!(months, vec![3, 4, 5]);

    for uri in [
        "/api/companies/facility?game=1&region=0",
        "/api/companies/facility?game=1&type=1",
        "/api/companies/facility?region=0&type=1",
    ] {
        assert_eq!(
            get(Some(&db), uri).await.0,
            StatusCode::BAD_REQUEST,
            "{uri}"
        );
    }
    std::fs::remove_dir_all(db.parent().unwrap()).unwrap();
}

/// Yüzde kodlama (test için yeterli: harf, rakam ve `-._~` dışındaki her bayt).
fn urlencode(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
