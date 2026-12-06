//! Canlı süreçteki kayıt: eksik oyunları kaydeder, yarım kalanları ve eski
//! sürümleri siler.
//!
//! Aynı dosyaya iki süreç (yayın sırasında eski ve yeni pod) yazmasın diye
//! kayıt bir kilit alır: yan dosyada açık tutulan `BEGIN EXCLUSIVE` işlemi.
//! Kilidi işletim sistemi tutar; süreç ölünce kendiliğinden bırakılır. Kilit
//! alındığında `running` kalmış her oyun ölü bir sürecindir ve silinir.

use std::{ffi::OsString, path::Path, path::PathBuf, time::Duration};

use moneywar_companies::Simulation;
use rusqlite::{Connection, ErrorCode};

use crate::{
    GameInfo, Log, LogError, Recorded, RuleSet,
    keep::{Wanted, done_worlds, removals},
    read, record_game_with,
};

/// Canlıda kaydedilecek oyunlar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePlan {
    /// `country` ya da `food`.
    pub rules_set: String,
    /// Kural takımının ilk kaç oyunu.
    pub games: usize,
    pub months: u32,
    /// Bu sürüm dışında saklanacak en yeni sürüm sayısı.
    pub keep_other_versions: usize,
}

impl Default for LivePlan {
    fn default() -> Self {
        Self {
            rules_set: "country".to_owned(),
            games: 3,
            months: 500,
            keep_other_versions: 2,
        }
    }
}

/// Bir bakım ve kayıt turunun sonucu.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveOutcome {
    /// Silinen oyunlar (yarım, istenmeyen, eski sürüm).
    pub removed: usize,
    /// Zaten kayıtlı olduğu için atlanan oyunlar.
    pub kept: usize,
    pub recorded: Vec<Recorded>,
}

/// Kaydın kilit dosyası: veritabanının yanında `<ad>.recorder-lock`.
pub fn lock_path(db: &Path) -> PathBuf {
    let mut name = OsString::from(db.as_os_str());
    name.push(".recorder-lock");
    PathBuf::from(name)
}

/// Süreçler arası kayıt kilidi; düşünce bırakılır.
#[derive(Debug)]
pub struct RecorderLock {
    _conn: Connection,
}

fn is_busy(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
    )
}

impl RecorderLock {
    /// Kilidi beklemeden almayı dener; başkası tutuyorsa `None`.
    pub fn try_acquire(path: &Path) -> Result<Option<Self>, LogError> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::ZERO)?;
        let taken = conn
            .execute_batch("CREATE TABLE IF NOT EXISTS recorder_lock (held INTEGER)")
            .and_then(|()| conn.execute_batch("BEGIN EXCLUSIVE"));
        match taken {
            Ok(()) => Ok(Some(Self { _conn: conn })),
            Err(error) if is_busy(&error) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

/// Planın istediği oyunlar ve kural takımı.
fn wanted(plan: &LivePlan) -> Result<(RuleSet, Wanted), LogError> {
    let set = RuleSet::named(&plan.rules_set)?;
    if plan.games == 0 || plan.games > set.games.len() {
        return Err(LogError::Invalid(format!(
            "oyun sayısı 1–{} olmalı",
            set.games.len()
        )));
    }
    let wanted = Wanted {
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        rules_set: set.name.to_owned(),
        rules_hash: set.hash(),
        months: i64::from(plan.months),
        worlds: (set.games.iter().take(plan.games))
            .map(|g| g.name.clone())
            .collect(),
    };
    Ok((set, wanted))
}

/// Bakım ve eksik oyunların kaydı. Çağıran kilidi (`RecorderLock`) tutmalı.
/// `after_month` her kaydedilen aydan sonra çağrılır.
pub fn record_missing(
    log: &mut Log,
    plan: &LivePlan,
    started_at: &str,
    after_month: &mut dyn FnMut(),
) -> Result<LiveOutcome, LogError> {
    let (set, wanted) = wanted(plan)?;
    let mut outcome = LiveOutcome::default();
    for game in removals(&read::games(&log.conn)?, &wanted, plan.keep_other_versions) {
        log.remove_game(game)?;
        outcome.removed += 1;
    }
    let done = done_worlds(&read::games(&log.conn)?, &wanted);
    outcome.kept = done.len();
    let missing =
        (set.games.iter().enumerate().take(plan.games)).filter(|(_, g)| !done.contains(&g.name));
    for (at, game) in missing {
        let simulation = Simulation::new(&game.scenario, &set.seeded(at))?;
        let info = GameInfo::new(&set, game, (&simulation, plan.months), started_at);
        outcome
            .recorded
            .push(record_game_with(log, &simulation, &info, after_month)?);
    }
    log.checkpoint()?;
    Ok(outcome)
}
