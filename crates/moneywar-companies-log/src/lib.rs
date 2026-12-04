//! Şirket oyununun olay kaydı: oyunları oynatır, her ayın olaylarını
//! (`moneywar_companies::events`) ve tesislerin aylık durumunu `SQLite`'a yazar,
//! okur.
//!
//! - Simülasyon crate'i veritabanından habersizdir; olaylar saf bir fonksiyonla
//!   kayıtlardan türetilir, yazıcı buradadır.
//! - Bütün sorgular parametrelidir. Bir ay tek işlemdir (transaction).
//! - Oyun deterministik olduğundan veritabanı gerçeğin kaynağı değil, dizindir:
//!   aynı sürüm, kural ve senaryo aynı satırları üretir.
//!
//! Tasarım: `docs/live-and-logging-plan.md`, 4. bölüm.

mod error;
mod facility;
pub mod read;
mod record;
mod schema;
mod write;

pub use error::LogError;
pub use facility::{FacilityMonth, facility_months};
pub use record::{GameInfo, Recorded, RuleSet, record_game};
pub use schema::SCHEMA_VERSION;
pub use write::Log;
