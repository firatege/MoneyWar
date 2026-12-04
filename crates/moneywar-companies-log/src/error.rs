//! Kaydın hataları.

use moneywar_companies::CompanyError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LogError {
    #[error("veritabanı: {0}")]
    Sql(#[from] rusqlite::Error),

    #[error("oyun: {0}")]
    Game(#[from] CompanyError),

    #[error("veritabanının şema sürümü {found}, bu program {expected} bekliyor")]
    Schema { found: i64, expected: i64 },

    #[error("sayı veritabanının tam sayısına sığmıyor")]
    Overflow,

    #[error("{0}")]
    Invalid(String),
}
