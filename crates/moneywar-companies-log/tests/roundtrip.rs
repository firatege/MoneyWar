//! Yazıcı ve okuyucu: kısa bir ülke oyunu geçici bir veritabanına yazılır, geri
//! okunur ve saf olay listesiyle karşılaştırılır.

use std::path::PathBuf;

use moneywar_companies::{Event, Simulation, events};
use moneywar_companies_log::{
    GameInfo, Log, LogError, RuleSet, SCHEMA_VERSION, facility_months,
    read::{self, EventFilter, EventRow},
    record_game,
};
use rusqlite::Connection;

const MONTHS: u32 = 36;
const STARTED: &str = "2026-12-04T00:00:00Z";

/// Test başına boş bir geçici dosya yolu.
fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("company-log-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("games.db")
}

fn cleanup(db: &std::path::Path) {
    std::fs::remove_dir_all(db.parent().unwrap()).unwrap();
}

fn record(db: &std::path::Path, game: usize) -> (RuleSet, i64) {
    let set = RuleSet::named("country").unwrap();
    let simulation = Simulation::new(&set.games[game].scenario, &set.rules).unwrap();
    let info = GameInfo::new(&set, &set.games[game], (&simulation, MONTHS), STARTED);
    let mut log = Log::open(db).unwrap();
    let done = record_game(&mut log, &simulation, &info).unwrap();
    (set, done.game)
}

/// Saf liste: ay başına olaylar ve tesis satırları.
fn pure(set: &RuleSet, game: usize) -> (Vec<Vec<Event>>, usize) {
    let simulation = Simulation::new(&set.games[game].scenario, &set.rules).unwrap();
    let history = simulation.run(MONTHS).unwrap();
    let reports = history.reports();
    let list = (0..reports.len())
        .map(|i| events(i.checked_sub(1).map(|p| &reports[p]), &reports[i]).unwrap())
        .collect();
    let rows = (reports.iter().zip(&history.worlds()[1..]))
        .map(|(r, w)| facility_months(w, r).unwrap().len())
        .sum();
    (list, rows)
}

fn all_rows(conn: &Connection, table: &str, order: &str) -> Vec<String> {
    let sql = format!("SELECT * FROM {table} ORDER BY {order}");
    let mut query = conn.prepare(&sql).unwrap();
    let columns = query.column_count();
    query
        .query_map([], |row| {
            let cells: Vec<String> = (0..columns)
                .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                .collect();
            Ok(cells.join("|"))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_recorded_game_reads_back_as_its_events() {
    let db = temp_db("roundtrip");
    let (set, game) = record(&db, 2);
    let (list, rows) = pure(&set, 2);
    let log = Log::open(&db).unwrap();
    let conn = log.connection();

    let flat: Vec<&Event> = list.iter().flatten().collect();
    let filter = EventFilter {
        game: Some(game),
        ..EventFilter::default()
    };
    let read = read::events(conn, &filter).unwrap();
    assert_eq!(read.len(), flat.len());
    assert!(!flat.is_empty());
    for (row, event) in read.iter().zip(&flat) {
        assert_same(row, event);
    }
    let games = read::games(conn).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].status, "done");
    assert_eq!(usize::try_from(games[0].events).unwrap(), flat.len());
    assert_eq!(usize::try_from(games[0].facility_rows).unwrap(), rows);

    // Süzgeçler: tür, ay aralığı, bölge, yapan.
    let shipments = EventFilter {
        kind: Some("trade.shipment".to_owned()),
        months: Some((10, 20)),
        ..filter.clone()
    };
    let want = (flat.iter())
        .filter(|e| e.kind.code() == "trade.shipment" && (10..=20).contains(&e.month))
        .count();
    assert_eq!(read::events(conn, &shipments).unwrap().len(), want);
    assert_eq!(
        usize::try_from(read::count_events(conn, &shipments).unwrap()).unwrap(),
        want
    );
    let state = EventFilter {
        actor: Some(("state".to_owned(), None)),
        ..filter.clone()
    };
    let want = flat.iter().filter(|e| e.actor.code() == "state").count();
    assert_eq!(read::events(conn, &state).unwrap().len(), want);
    let ege = EventFilter {
        region: Some(1),
        limit: Some(5),
        ..filter
    };
    let few = read::events(conn, &ege).unwrap();
    assert!(few.len() <= 5 && few.iter().all(|r| r.region == Some(1)));
    drop(log);
    cleanup(&db);
}

fn assert_same(row: &EventRow, event: &Event) {
    let number = |v: Option<usize>| v.map(|v| i64::try_from(v).unwrap());
    assert_eq!(row.month, i64::from(event.month));
    assert_eq!(row.kind, event.kind.code());
    assert_eq!(row.actor, event.actor.code());
    assert_eq!(row.actor_id, number(event.actor.id()));
    assert_eq!(row.region, number(event.region));
    assert_eq!(row.other_region, number(event.other_region));
    assert_eq!(row.reason.as_deref(), event.reason);
    assert_eq!(row.previous.as_deref(), event.previous);
    assert_eq!(
        (
            row.amount, row.units, row.price, row.extra, row.before, row.after
        ),
        (
            event.amount,
            event.units,
            event.price,
            event.extra,
            event.before,
            event.after
        )
    );
    assert_eq!(row.facility.is_some(), event.facility.is_some());
    assert_eq!(row.good.is_some(), event.good.is_some());
}

#[test]
fn the_same_game_writes_the_same_rows() {
    let (a, b) = (temp_db("same-a"), temp_db("same-b"));
    record(&a, 0);
    record(&b, 0);
    let (a_log, b_log) = (Log::open(&a).unwrap(), Log::open(&b).unwrap());
    for (table, order) in [
        ("games", "game_id"),
        ("kinds", "game_id, kind"),
        ("markets", "game_id, partner"),
        ("events", "game_id, month, seq"),
        ("facility_months", "game_id, region, facility, month"),
    ] {
        let rows = all_rows(a_log.connection(), table, order);
        assert!(!rows.is_empty(), "{table} boş");
        assert_eq!(rows, all_rows(b_log.connection(), table, order), "{table}");
    }
    drop((a_log, b_log));
    cleanup(&a);
    cleanup(&b);
}

#[test]
fn the_facility_history_has_one_row_per_month() {
    let db = temp_db("facility");
    let (_, game) = record(&db, 9);
    let log = Log::open(&db).unwrap();
    let conn = log.connection();
    let kind = read::find_kind(conn, game, "gıda tesisi").unwrap().unwrap();
    assert_eq!(kind, 0);
    assert_eq!(read::find_kind(conn, game, "tahıl").unwrap(), Some(1));
    let rows = read::facility_history(conn, game, (1, kind), None).unwrap();
    assert_eq!(rows.len(), usize::try_from(MONTHS).unwrap());
    assert!(rows.windows(2).all(|w| w[1].month == w[0].month + 1));
    assert!(rows.iter().all(|r| r.levels >= r.independent));
    assert!(
        read::find_kind(conn, game, "yok böyle tür")
            .unwrap()
            .is_none()
    );
    drop(log);
    cleanup(&db);
}

/// Şema tekrar açılışta bozulmaz; başka sürümün dosyası reddedilir.
#[test]
fn the_schema_is_idempotent_and_versioned() {
    let db = temp_db("schema");
    drop(Log::open(&db).unwrap());
    let log = Log::open(&db).unwrap();
    let mode: String = (log.connection())
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    log.connection()
        .execute(
            "UPDATE schema_version SET version = ?1",
            [SCHEMA_VERSION + 1],
        )
        .unwrap();
    drop(log);
    assert!(matches!(Log::open(&db), Err(LogError::Schema { .. })));
    cleanup(&db);
}
