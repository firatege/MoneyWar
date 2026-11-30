//! Adım kayıtları: ne kadar değişti ve neden.

use serde::Serialize;

use crate::{
    AwayReport, IncomeReport, LaborReport, MigrationReport, Region, Scenario, SocietyError, State,
    WellbeingReport, run,
};

/// Bir bölgenin bir aydaki nüfus değişimi. Her alan ayrı bir nedendir ve
/// hesap yapılırken yazılır; ekran bu kaydı gösterir, sonradan tahmin etmez.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct RegionFlow {
    pub opening: u64,
    /// `base_births − lost_births + recovered_births`.
    pub births: u64,
    pub base_births: u64,
    /// Gıda, konut ve gelir eksikliği yüzünden azalan doğumlar.
    pub lost_births: [u64; 3],
    /// Daha önce ertelenip bu ay geri dönen doğumlar.
    pub recovered_births: u64,
    /// Ölümler, aşağıdaki ek ölümleri de içerir.
    pub child_deaths: u64,
    pub adult_deaths: u64,
    pub elderly_deaths: u64,
    /// Gıda ve bakım eksikliğinin eklediği ölümler (çocuk, yetişkin, 65+).
    pub extra_deaths: [u64; 3],
    /// Çalışma çağından yaşlı grubuna geçenler (bölge toplamını değiştirmez).
    pub retired: u64,
    /// 15 yaşına gelenler (bölge toplamını değiştirmez).
    pub came_of_age: u64,
    /// Ay başında başka bölgelerden kalıcı olarak taşınanlar ve gidenler.
    pub arrivals: u64,
    pub departures: u64,
    pub closing: u64,
}

impl RegionFlow {
    pub fn deaths(&self) -> u64 {
        self.child_deaths + self.adult_deaths + self.elderly_deaths
    }
}

/// Bir ayın kaydı. Diziler [`Region::ALL`] sırasındadır.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepReport {
    pub month: u32,
    pub flows: [RegionFlow; Region::COUNT],
    pub labor: [LaborReport; Region::COUNT],
    pub away: [AwayReport; Region::COUNT],
    /// Evinden taşınanlar, ayrıldıkları bölgeye göre.
    pub migration: [MigrationReport; Region::COUNT],
    pub income: [IncomeReport; Region::COUNT],
    pub wellbeing: [WellbeingReport; Region::COUNT],
}

/// Bir senaryonun bütün geçmişi. `states[0]` başlangıçtır; `reports[i]`,
/// `states[i]`'den `states[i + 1]`'e geçişi anlatır. Alanlar dışarıya kapalı
/// olduğu için yalnız [`crate::run`] üretir ve bu kural bozulamaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct History {
    pub(crate) states: Vec<State>,
    pub(crate) reports: Vec<StepReport>,
}

impl History {
    pub fn states(&self) -> &[State] {
        &self.states
    }

    pub fn reports(&self) -> &[StepReport] {
        &self.reports
    }

    /// Başlangıç durumu. [`crate::run`] her zaman en az bir durum üretir.
    pub fn first(&self) -> &State {
        &self.states[0]
    }

    /// Son durum.
    pub fn last(&self) -> &State {
        &self.states[self.states.len() - 1]
    }
}

/// Bir krizin, aynı senaryonun olaysız eşiyle karşılaştırması. Aradaki tek
/// fark olaylardır; bu yüzden sonuç farkı krizden gelir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub(crate) scenario: Scenario,
    pub(crate) shock: History,
    pub(crate) control: History,
}

impl Comparison {
    pub fn run(scenario: &Scenario, steps: u32) -> Result<Self, SocietyError> {
        Ok(Self {
            scenario: scenario.clone(),
            shock: run(scenario, steps)?,
            control: run(&scenario.without_events(), steps)?,
        })
    }

    pub fn shock(&self) -> &History {
        &self.shock
    }

    pub fn control(&self) -> &History {
        &self.control
    }
}
