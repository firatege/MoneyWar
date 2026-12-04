//! Canlı kayıt: kilit, tekrar başlatmada yeniden kayıt olmaması, yarım kalan
//! oyunun temizlenmesi, eski sürümlerin budanması ve salt okunur okuma.

use std::path::{Path, PathBuf};

use moneywar_companies::Simulation;
use moneywar_companies_log::{
    GameInfo, Log, RuleSet,
    live::{LivePlan, RecorderLock, lock_path, record_missing},
    read::{self, EventFilter},
};

const MONTHS: u32 = 12;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("company-live-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("games.db")
}

fn cleanup(db: &Path) {
    std::fs::remove_dir_all(db.parent().unwrap()).unwrap();
}

fn plan(games: usize) -> LivePlan {
    LivePlan {
        rules_set: "country".to_owned(),
        games,
        months: MONTHS,
        keep_other_versions: 2,
    }
}

/// Başka sürümden, bitmiş sahte bir oyun (satırları yok, yalnız `games`).
fn fake_game(log: &mut Log, version: &str, done: bool) -> i64 {
    let set = RuleSet::named("country").unwrap();
    let game = &set.games[0];
    let simulation = Simulation::new(&game.scenario, &set.rules).unwrap();
    let mut info = GameInfo::new(&set, game, (&simulation, MONTHS), "0");
    version.clone_into(&mut info.app_version);
    let id = log.start_game(&info).unwrap();
    if done {
        log.finish_game(id, true, 0).unwrap();
    }
    id
}

#[test]
fn the_lock_is_exclusive_until_dropped() {
    let db = temp_db("lock");
    let path = lock_path(&db);
    assert!(path.to_string_lossy().ends_with("games.db.recorder-lock"));
    let first = RecorderLock::try_acquire(&path).unwrap();
    assert!(first.is_some());
    assert!(RecorderLock::try_acquire(&path).unwrap().is_none());
    drop(first);
    assert!(RecorderLock::try_acquire(&path).unwrap().is_some());
    cleanup(&db);
}

#[test]
fn a_second_start_records_nothing_new() {
    let db = temp_db("idempotent");
    let mut months = 0;
    let mut log = Log::open(&db).unwrap();
    let first = record_missing(&mut log, &plan(2), "1", &mut || months += 1).unwrap();
    assert_eq!(first.recorded.len(), 2);
    assert_eq!((first.removed, first.kept), (0, 0));
    assert_eq!(months, 2 * MONTHS);
    drop(log);

    let mut log = Log::open(&db).unwrap();
    let second = record_missing(&mut log, &plan(2), "2", &mut || {}).unwrap();
    assert!(second.recorded.is_empty());
    assert_eq!((second.removed, second.kept), (0, 2));
    let games = read::games(log.connection()).unwrap();
    assert_eq!(games.len(), 2);
    assert!(
        games
            .iter()
            .all(|g| g.status == "done" && g.started_at == "1")
    );
    cleanup(&db);
}

#[test]
fn an_interrupted_game_is_removed_and_recorded_again() {
    let db = temp_db("interrupted");
    let mut log = Log::open(&db).unwrap();
    record_missing(&mut log, &plan(1), "1", &mut || {}).unwrap();
    let current = env!("CARGO_PKG_VERSION");
    fake_game(&mut log, current, false);

    let outcome = record_missing(&mut log, &plan(2), "2", &mut || {}).unwrap();
    assert_eq!((outcome.removed, outcome.kept), (1, 1));
    assert_eq!(outcome.recorded.len(), 1);
    let games = read::games(log.connection()).unwrap();
    // Numara yeniden kullanılabilir (SQLite: en büyük numara + 1); durum belirleyici.
    assert!(
        games.iter().all(|g| g.status == "done"),
        "yarım oyun kalmamalı"
    );
    assert_eq!(games.len(), 2);
    let kinds = |game: i64| -> i64 {
        (log.connection())
            .query_row(
                "SELECT COUNT(*) FROM kinds WHERE game_id = ?1",
                [game],
                |r| r.get(0),
            )
            .unwrap()
    };
    // Silinen oyunun tür satırları kalmadı: tablo iki oyunun satırları kadar.
    let all: i64 = (log.connection())
        .query_row("SELECT COUNT(*) FROM kinds", [], |r| r.get(0))
        .unwrap();
    assert_eq!(all, kinds(games[0].game) + kinds(games[1].game));
    assert_eq!(kinds(games[0].game), kinds(games[1].game));
    cleanup(&db);
}

#[test]
fn old_versions_are_pruned() {
    let db = temp_db("prune");
    let mut log = Log::open(&db).unwrap();
    for version in ["0.1.0", "0.2.0", "0.3.0", "0.4.0"] {
        fake_game(&mut log, version, true);
    }
    let outcome = record_missing(&mut log, &plan(1), "1", &mut || {}).unwrap();
    assert_eq!(outcome.removed, 2);
    let mut versions: Vec<String> = (read::games(log.connection()).unwrap().into_iter())
        .map(|g| g.app_version)
        .collect();
    versions.sort();
    let current = env!("CARGO_PKG_VERSION").to_owned();
    let mut want = vec!["0.3.0".to_owned(), "0.4.0".to_owned(), current];
    want.sort();
    assert_eq!(versions, want);
    cleanup(&db);
}

#[test]
fn the_read_only_connection_reads_pages_and_cannot_write() {
    let db = temp_db("readonly");
    assert!(
        read::open_read_only(&db).is_err(),
        "yok olan dosya kurulmamalı"
    );
    assert!(!db.exists());
    let mut log = Log::open(&db).unwrap();
    record_missing(&mut log, &plan(1), "1", &mut || {}).unwrap();

    let conn = read::open_read_only(&db).unwrap();
    assert!(conn.execute("DELETE FROM games", []).is_err());
    let game = read::games(&conn).unwrap()[0].game;
    assert!(read::game(&conn, game).unwrap().is_some());
    assert!(read::game(&conn, game + 100).unwrap().is_none());
    assert!(!read::kinds(&conn, game).unwrap().is_empty());
    assert!(!read::firms(&conn, game).unwrap().is_empty());

    let all = EventFilter {
        game: Some(game),
        ..EventFilter::default()
    };
    let every = read::events(&conn, &all).unwrap();
    let page = EventFilter {
        limit: Some(5),
        offset: Some(3),
        ..all.clone()
    };
    assert_eq!(read::events(&conn, &page).unwrap(), every[3..8].to_vec());

    let kind = read::kinds(&conn, game).unwrap()[0].number;
    let region = (0..7)
        .find(|r| {
            !read::facility_history(&conn, game, (*r, kind), None)
                .unwrap()
                .is_empty()
        })
        .unwrap();
    let rows = read::facility_history(&conn, game, (region, kind), Some((3, 5))).unwrap();
    assert_eq!(
        rows.iter().map(|r| r.month).collect::<Vec<_>>(),
        vec![3, 4, 5]
    );
    cleanup(&db);
}
