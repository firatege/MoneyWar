//! Simülasyon hataları.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SocietyError {
    #[error("senaryo okunamadı: {0}")]
    InvalidJson(#[from] serde_json::Error),

    #[error("{region}: yetişkin yaş ağırlıkları 0–1000 olmalı ve ikisi birden 0 olamaz")]
    InvalidAgeProfile { region: &'static str },

    #[error("{region}: {rate} oranı 0–{max} arasında olmalı, gelen: {value}")]
    RateOutOfRange {
        region: &'static str,
        rate: &'static str,
        value: u32,
        max: u32,
    },

    #[error("{region}: nüfus sınırı aşıldı (en fazla {max})")]
    PopulationTooLarge { region: &'static str, max: u64 },

    #[error("iş piyasası oranları %0–100 olmalı; ayrılma ve iş bulma toplamı %100'ü aşamaz")]
    InvalidLaborRules,

    #[error("başka bölgede çalışma kuralları geçersiz")]
    InvalidAwayRules,

    #[error("göç kuralları geçersiz")]
    InvalidMigrationRules,

    #[error("{region}: {reason}")]
    InvalidEconomy {
        region: &'static str,
        reason: &'static str,
    },

    #[error("geçersiz olay: {name}")]
    InvalidEvent { name: String },

    #[error("en fazla {max} ay oynatılabilir")]
    TooManySteps { max: u32 },

    #[error("ay sayacı doldu")]
    MonthOverflow,

    #[error("{region}: nüfus hesabı tutmuyor (beklenen {expected}, bulunan {actual})")]
    ConservationBroken {
        region: &'static str,
        expected: u64,
        actual: u64,
    },
}
