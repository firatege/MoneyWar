//! Şirket oyununun kaydı canlı süreçte: arka planda kayıt (`recorder`) ve salt
//! okunur uç noktalar (`api`).
//!
//! Veritabanı yolu `COMPANY_LOG_DB` ortam değişkeninden; yoksa kalıcı disk
//! (`/app/archive`) takılıysa `/app/archive/companies/games.db`, değilse kayıt
//! kapalı. `COMPANY_LOG_DB=off` kaydı kapatır. Tasarım:
//! `docs/live-and-logging-plan.md`, 8. bölüm.

mod api;
mod recorder;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tokio::sync::Semaphore;

pub use api::configure;
pub use recorder::spawn_recorder;

/// Ortam değişkeni: veritabanı dosyasının yolu ya da `off`.
pub const DB_ENV: &str = "COMPANY_LOG_DB";
/// Kalıcı diskin bağlandığı dizin (canlı pod).
const PERSISTENT_DIR: &str = "/app/archive";
/// Aynı anda en çok kaç okuma sorgusu (pod 500m işlemciyle sınırlı).
const READ_PERMITS: usize = 4;

/// Veritabanı yolu: ortam değişkeni > kalıcı disk > kapalı.
pub fn db_path_from_env() -> Option<PathBuf> {
    match std::env::var(DB_ENV) {
        Ok(value) if value.trim().is_empty() || value.trim() == "off" => None,
        Ok(value) => Some(PathBuf::from(value.trim())),
        Err(_) => Path::new(PERSISTENT_DIR)
            .is_dir()
            .then(|| Path::new(PERSISTENT_DIR).join("companies").join("games.db")),
    }
}

/// Kaydedicinin durumu (`GET /api/companies/games` içinde görünür).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum RecorderStatus {
    /// Bu sunucuda kayıt kapalı.
    Disabled,
    /// Başlamadı ya da başka süreç kaydediyor (yayın sırasında eski pod).
    Waiting,
    /// Kaydediyor; bu turda yazılan ay sayısı.
    Recording { months: u64 },
    /// Kayıt tamam.
    Ready,
    /// Kayıt yapılamadı (ayrıntı sunucu log'unda).
    Failed,
}

/// Uç noktaların ve kaydedicinin paylaştığı durum.
#[derive(Debug)]
pub struct CompanyLog {
    db: Option<PathBuf>,
    status: Arc<Mutex<RecorderStatus>>,
    permits: Semaphore,
}

impl CompanyLog {
    /// `db` yoksa uç noktalar "kapalı" döner.
    pub fn new(db: Option<PathBuf>) -> Self {
        let status = if db.is_some() {
            RecorderStatus::Waiting
        } else {
            RecorderStatus::Disabled
        };
        Self {
            db,
            status: Arc::new(Mutex::new(status)),
            permits: Semaphore::new(READ_PERMITS),
        }
    }

    pub fn db(&self) -> Option<&Path> {
        self.db.as_deref()
    }

    /// Kaydedicinin yazdığı ortak durum.
    pub fn status_handle(&self) -> Arc<Mutex<RecorderStatus>> {
        Arc::clone(&self.status)
    }

    pub fn status(&self) -> RecorderStatus {
        read_status(&self.status)
    }
}

/// Zehirlenmiş kilitte de son yazılan durum okunur.
fn read_status(status: &Mutex<RecorderStatus>) -> RecorderStatus {
    *status
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn set_status(status: &Mutex<RecorderStatus>, value: RecorderStatus) {
    *status
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = value;
}
