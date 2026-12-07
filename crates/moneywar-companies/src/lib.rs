//! Otomatik şirketler: toplum simülasyonunun üstünde çalışır.
//!
//! Her bölgede bir ham madde tesisi ve bir gıda tesisi gerçek işçiler
//! çalıştırır, stok tutar, satar, maaş öder; kâr ettikçe büyür, zarar ettikçe
//! küçülür. İki tesisin de seviyeleri bağımsız sahiplerin ya da firmaların olur.
//!
//! - **Deterministik:** rastgelelik yok, yalnız tam sayı aritmetiği var.
//! - **Hesaplı:** mal, para, değer ve işçi her ay tam tutmazsa adım hata döner.
//! - **Kuruş:** bu crate'te bütün para 100 katıdır ([`in_kurus`]).
//!
//! Tasarım: `docs/company-plan.md`.

mod books;
mod capital;
mod catalog;
mod character;
mod chart;
mod choose;
mod company;
mod construction;
mod credit;
mod error;
pub mod events;
mod extra;
mod failure;
mod finance;
mod firm;
mod foreign;
mod found;
mod growth;
mod holdings;
mod html;
mod inputs;
mod kinds;
mod luck;
mod map;
mod market;
mod math;
mod month;
mod moves;
mod pay;
mod plan;
mod pricing;
mod purchase;
mod report;
mod rules;
mod setup;
mod skills;
mod staff;
mod stake;
mod state;
pub mod trace;
mod trade;
mod venture;
mod world;

pub use catalog::Names;
pub use character::{CharacterRules, DealKind, Goal, Prefer};
pub use choose::DealRules;
pub use company::{Company, Founding, Grant, Materials, Plant, Project};
pub use credit::{CreditRules, DefaultCause, FirmCredit};
pub use error::CompanyError;
pub use events::{Actor, Event, EventKind, events};
pub use extra::HouseholdDemandRules;
pub use failure::{BankruptcyRules, Buyer, Debt, FailureRules, FirmFailure, LossReport, Lot};
pub use firm::{Firm, FirmReport};
pub use foreign::{
    Cycle, ForeignRules, MarketRules, MoveRules, OfficeRules, QuoteRules, Shock, Tariff,
    TariffRules,
};
pub use found::Refound;
pub use growth::Build;
pub use holdings::Holdings;
pub use html::{Section, render_html};
pub use kinds::Kind;
pub use kinds::{Feed, JobKind};
pub use luck::{
    ForeignSpell, HarvestLuck, HarvestSpell, LuckReport, LuckRules, ShockRules, Spell, StartLuck,
};
pub use map::{
    FacilitySummary, Flow, KindName, MapData, OwnerSummary, RegionInfo, RegionSummary,
    SNAPSHOT_MONTHS, map_data, render_map_page, snapshot_months, summaries,
};
pub use moves::Move;
pub use pay::PayDecision;
pub use plan::Decision;
pub use pricing::{MarketPriceRules, PriceReport, WageResponseRules};
pub use purchase::{Purchase, PurchaseRules};
pub use report::{
    CompanyReport, FacilityReport, ForeignReport, GateReport, History, MarketReport,
    MaterialsReport, MonthReport, QuoteReport, RegionReport, Ties,
};
pub use rules::{
    CompanyRules, FacilityRules, FeedRules, FirmRules, GoodRules, GoodTrade, InputRules, Local,
    OrderRules, ResourceRules, Shipping, StartRules, TradeRules,
};
pub use setup::in_kurus;
pub use state::{
    Bounds, BuyForm, BuyGood, BuyLine, BuyingReport, Contract, Delivery, EducationDemand,
    EducationReport, ExportSupport, GoodBudget, LevelReport, Outcome, OwnerIncome, OwnerReport,
    PremiumReport, PublicBuild, PublicPlant, PublicPlants, PublicReport, Purchases, StateReport,
    StateRules, TariffPolicy, TariffReview, TaxRules, Tenders,
};
pub use trade::{Direction, ForeignRoute, Route, RouteKind, TradeReason};
pub use venture::{
    Arrear, ArrearReport, Cancelled, Cause, Cohort, ForecastRules, Removal, Venture, VentureReport,
    VentureRules,
};
pub use world::{Simulation, World};
