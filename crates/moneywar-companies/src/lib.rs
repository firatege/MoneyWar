//! Otomatik şirketler: toplum simülasyonunun üstünde çalışır.
//!
//! Her bölgede bir ham madde ve bir gıda şirketi gerçek işçiler çalıştırır,
//! stok tutar, satar, maaş öder, kâr ettikçe büyür, zarar ettikçe küçülür.
//!
//! - **Deterministik:** rastgelelik yok, yalnız tam sayı aritmetiği var.
//! - **Hesaplı:** mal, para, değer ve işçi her ay tam tutmazsa adım hata döner.
//! - **Kuruş:** bu crate'te bütün para 100 katıdır ([`in_kurus`]).
//!
//! Tasarım: `docs/company-plan.md`.

mod books;
mod chart;
mod company;
mod error;
mod finance;
mod html;
mod market;
mod math;
mod month;
mod pay;
mod plan;
mod report;
mod rules;
mod setup;
mod staff;
mod trade;
mod world;

pub use company::{Company, Materials, Project};
pub use error::CompanyError;
pub use html::{Section, render_html};
pub use pay::PayDecision;
pub use plan::Decision;
pub use report::{CompanyReport, History, MaterialsReport, MonthReport, RegionReport};
pub use rules::{FoodRules, RawRules, TradeRules};
pub use setup::in_kurus;
pub use trade::{Route, RouteKind, TradeReason};
pub use world::{Simulation, World};
