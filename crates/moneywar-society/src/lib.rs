//! Toplum simülasyonu — 7 bölge, ayda bir adım.
//!
//! Bağımsız bir çekirdek: mevcut ekonomiye, web'e ya da bir grafik motoruna
//! bağlı değildir. Girdi bir [`Scenario`], çıktı bir [`History`]'dir.
//!
//! - **Deterministik:** rastgelelik yok, yalnız tam sayı aritmetiği var.
//! - **Korunumlu:** her değişim [`RegionFlow`]'da nedeniyle kayıtlıdır;
//!   hesap kişi kişi tutmazsa adım hata döner.
//! - **Kimlikten bağımsız:** bölge adı hiçbir formüle girmez.
//!
//! Tasarım: `docs/society-plan.md`. Bu sürüm sekiz aşamadır: nüfus,
//! iş ve gelir, ihtiyaçlar ve refah, basit eğitim,
//! zanaat, başka bölgede çalışma, göç ve hepsinin
//! birlikte sınanması (`tests/together.rs`).

mod away;
mod chart;
mod craft;
mod demography;
mod education;
mod effects;
mod error;
mod event;
mod format;
mod hiring;
mod html;
mod html_crisis;
mod html_life;
mod income;
mod input;
mod labor;
mod math;
mod migration;
mod needs;
mod region;
mod report;
mod scenario;
mod state;
mod step;
mod wellbeing;

pub use away::{AwayReport, AwayRules};
pub use craft::CraftEconomy;
pub use error::SocietyError;
pub use event::Event;
pub use html::render_html;
pub use income::{INCOME_GROUP_NAMES, INCOME_GROUPS, IncomeGroup, IncomeReport};
pub use input::{EconomyInput, LaborRules, MonthInput, RegionInput, Support};
pub use labor::{HiringLimit, JOBS, Job, Labor, LaborReport, QUALIFICATIONS, SCHOOL_JOBS};
pub use migration::{MigrationReport, MigrationRules};
pub use needs::{Gap, Living, NEEDS, Need, SUPPLIES, Supply};
pub use region::Region;
pub use report::{Comparison, History, RegionFlow, StepReport};
pub use scenario::{AgeProfile, BIRTH_AGE_WEIGHTS, Rates, RegionEconomy, RegionScenario, Scenario};
pub use state::{ADULT_AGES, CHILD_AGES, EDUCATIONS, MAX_REGION_POPULATION, People, State};
pub use step::{MAX_STEPS, MONTHS_PER_YEAR, run, step};
pub use wellbeing::{NeedReport, WellbeingReport};
