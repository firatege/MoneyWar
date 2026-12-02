//! Otomatik şirketler: toplum simülasyonunun üstünde çalışır.
//!
//! Her bölgede bir ham madde şirketi, bir ya da daha çok gıda tesisi gerçek
//! işçiler çalıştırır, stok tutar, satar, maaş öder; kâr ettikçe büyür, zarar
//! ettikçe küçülür. Aynı bölgedeki tesisler müşteri için yarışır.
//!
//! - **Deterministik:** rastgelelik yok, yalnız tam sayı aritmetiği var.
//! - **Hesaplı:** mal, para, değer ve işçi her ay tam tutmazsa adım hata döner.
//! - **Kuruş:** bu crate'te bütün para 100 katıdır ([`in_kurus`]).
//!
//! Tasarım: `docs/company-plan.md`.

mod books;
mod chart;
mod company;
mod entry;
mod error;
mod exit;
mod finance;
mod firm;
mod html;
mod market;
mod math;
mod month;
mod pay;
mod plan;
mod purchase;
mod report;
mod rules;
mod sale;
mod setup;
mod shop;
mod staff;
mod trade;
mod world;

pub use company::{Company, Grant, Materials, Plant, Project};
pub use entry::{Entry, EntryReport, EntryRules};
pub use error::CompanyError;
pub use exit::Closed;
pub use firm::{Firm, FirmReport};
pub use html::{Section, render_html};
pub use pay::PayDecision;
pub use plan::Decision;
pub use purchase::{Purchase, PurchaseRules};
pub use report::{
    CompanyReport, History, MarketReport, MaterialsReport, MonthReport, PlantReport, RegionReport,
};
pub use rules::{FirmRules, FoodRules, MarketRules, PlantRules, RawRules, TradeRules};
pub use sale::Vacancy;
pub use setup::in_kurus;
pub use trade::{Route, RouteKind, TradeReason};
pub use world::{Simulation, World};
