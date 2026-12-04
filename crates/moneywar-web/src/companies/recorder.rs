//! Arka plan kaydı: kendi iş parçacığında (actix işçileri ve tokio dışında),
//! bir kez, işlemciyi paylaşarak.
//!
//! Her ay yazıldıktan sonra o ayın süresinin `PACE` katı uyunur: kayıt bir
//! çekirdeğin en çok `1 / (PACE + 1)`'ini kullanır. Pod'un işlemci sınırı
//! bütün süreç için geçerli olduğundan (cgroup), canlı oyunun tick'i aç kalmaz.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use moneywar_companies_log::{
    Log,
    live::{LivePlan, RecorderLock, lock_path, record_missing},
};

use super::{RecorderStatus, set_status};

/// Ay başına iş süresinin kaç katı uyunur.
const PACE: u32 = 3;
/// Kilit başkasındayken yeniden deneme aralığı.
const LOCK_RETRY: Duration = Duration::from_secs(10);
/// Durumun kaç ayda bir güncelleneceği.
const STATUS_EVERY: u64 = 25;

/// Kaydediciyi başlatır; başlatılamazsa hata log'lanır, site çalışmaya devam
/// eder.
pub fn spawn_recorder(db: PathBuf, plan: LivePlan, status: Arc<Mutex<RecorderStatus>>) {
    let started = thread::Builder::new()
        .name("company-log".to_owned())
        .spawn(move || run(&db, &plan, &status));
    if let Err(error) = started {
        tracing::error!(%error, "oyun kaydı iş parçacığı başlatılamadı");
    }
}

fn run(db: &Path, plan: &LivePlan, status: &Mutex<RecorderStatus>) {
    match record(db, plan, status) {
        Ok(()) => set_status(status, RecorderStatus::Ready),
        Err(error) => {
            tracing::error!(db = %db.display(), %error, "oyun kaydı yapılamadı; site çalışmaya devam ediyor");
            set_status(status, RecorderStatus::Failed);
        }
    }
}

fn record(db: &Path, plan: &LivePlan, status: &Mutex<RecorderStatus>) -> anyhow::Result<()> {
    if let Some(dir) = db.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let lock = wait_for_lock(&lock_path(db))?;
    let mut log = Log::open(db)?;
    let started_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default();
    let mut months = 0_u64;
    let mut last = Instant::now();
    let mut after_month = || {
        thread::sleep(last.elapsed() * PACE);
        months += 1;
        if months % STATUS_EVERY == 1 {
            set_status(status, RecorderStatus::Recording { months });
        }
        last = Instant::now();
    };
    let clock = Instant::now();
    let outcome = record_missing(&mut log, plan, &started_at, &mut after_month)?;
    let events: u64 = outcome.recorded.iter().map(|r| r.events).sum();
    tracing::info!(
        db = %db.display(),
        removed = outcome.removed,
        kept = outcome.kept,
        recorded = outcome.recorded.len(),
        events,
        seconds = clock.elapsed().as_secs(),
        "oyun kaydı hazır"
    );
    drop(lock);
    Ok(())
}

/// Kilidi alana dek bekler (yayında eski pod kaydediyor olabilir).
fn wait_for_lock(path: &Path) -> anyhow::Result<RecorderLock> {
    let mut told = false;
    loop {
        if let Some(lock) = RecorderLock::try_acquire(path)? {
            return Ok(lock);
        }
        if !told {
            tracing::info!("oyun kaydı başka bir süreçte sürüyor; bekleniyor");
            told = true;
        }
        thread::sleep(LOCK_RETRY);
    }
}
