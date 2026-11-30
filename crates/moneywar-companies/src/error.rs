//! Şirket simülasyonunun hataları.

use moneywar_society::SocietyError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CompanyError {
    #[error(transparent)]
    Society(#[from] SocietyError),

    #[error("kurallar okunamadı: {0}")]
    InvalidJson(#[from] serde_json::Error),

    #[error("geçersiz kural: {0}")]
    InvalidRules(&'static str),

    #[error("{region}: {reason}")]
    InvalidStart {
        region: &'static str,
        reason: &'static str,
    },

    /// Buraya düşmek bir kod hatasıdır; geçerli girdiyle olmamalıdır.
    #[error("tutarsız durum: {0}")]
    Inconsistent(&'static str),

    #[error("hesap sayı sınırını aştı")]
    Overflow,

    #[error("{region}, ay {month}: {book} hesabı tutmuyor")]
    BooksBroken {
        region: &'static str,
        month: u32,
        book: &'static str,
    },
}
