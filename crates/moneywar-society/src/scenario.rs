//! Senaryo: simülasyonun dışarıdan aldığı her şey.
//!
//! Sayılar oyun dengesi içindir, gerçek istatistik değildir.

use serde::Deserialize;

use crate::{
    AwayRules, CraftEconomy, Event, MigrationRules, Region, SocietyError,
    input::{EconomyInput, LaborRules, MonthInput, RegionInput, Support, is_full_share},
    labor::{Job, Labor, SCHOOL_JOBS, START_CELLS},
    math::{BPS, MIDDLE, YEARLY, split},
    needs::{Living, MAX_SUPPLY},
    state::{ADULT_AGES, EDUCATIONS, MAX_REGION_POPULATION},
};

/// Nüfus oranları, baz puan (10.000 = %100). Ölüm oranları yıllıktır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rates {
    /// 15 yaşına gelen bir kişinin, 65'e kadar yaşarsa, beklenen çocuk
    /// sayısı (10.000 = 1 çocuk). Yaşlara [`BIRTH_AGE_WEIGHTS`] ile dağılır.
    pub lifetime_births_bps: u32,
    pub child_death_bps: u32,
    pub adult_death_bps: u32,
    pub elderly_death_bps: u32,
}

/// Başlangıçtaki yetişkinlerin yaşlara dağılımı: en genç ve en yaşlı yaşın
/// ağırlığı verilir, aradaki yaşlar düz bir çizgiyle dolar.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgeProfile {
    pub youngest_weight: u32,
    pub oldest_weight: u32,
}

/// Yaşam boyu doğumun 15–64 yaşlarına dağılımı (toplam 10.000). 18'de
/// başlar, 28'de en yükseğe çıkar, 44'te biter. Oyun değeridir.
pub const BIRTH_AGE_WEIGHTS: [u64; ADULT_AGES] = [
    0, 0, 0, 65, 130, 195, 260, 325, 390, 455, 520, 585, 649, 714, 672, 630, 588, 546, 504, 462,
    420, 378, 336, 294, 252, 210, 168, 126, 84, 42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0,
];

/// Kişi başına en fazla 10 çocuk.
const MAX_LIFETIME_BIRTHS_BPS: u32 = 100_000;
const MAX_AGE_WEIGHT: u32 = 1_000;

/// Bir bölgenin başlangıç nüfusu ve oranları.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionScenario {
    /// 0–14 yaş; yaşlara eşit dağıtılır.
    pub children: u64,
    /// 15–64 yaş.
    pub adults: u64,
    /// 65 yaş ve üstü.
    pub elderly: u64,
    pub adult_ages: AgeProfile,
    pub economy: RegionEconomy,
    /// İlk ayın arzı ve yaşam koşulları; arz kendi hızıyla büyür.
    pub living: Living,
    pub rates: Rates,
}

/// Bir bölgenin ekonomisi: başlangıç tablosu ve olaysız aylık değerler.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionEconomy {
    /// İş sayısının yıllık artışı; başlangıç değerine göre, bileşik değil.
    /// Nüfusa kendiliğinden uymaz: öyle olsaydı iş açığı hiç görünmezdi.
    pub yearly_job_growth_bps: u32,
    /// Arzın yıllık artışı; aynı biçimde hesaplanır.
    pub yearly_supply_growth_bps: u32,
    /// Genel, teknik ve uzmanlık işleri.
    pub posts: [u64; SCHOOL_JOBS],
    pub wages: [u64; SCHOOL_JOBS],
    #[serde(default)]
    pub craft: CraftEconomy,
    pub basket: u64,
    pub essentials_cost: u64,
    pub support: Support,
    /// Başlangıçta çalışanlar; [`crate::Labor::workers`] ile aynı sırada,
    /// ustalar hariç.
    pub start_workers: [u64; START_CELLS],
    pub adult_education_bps: [u32; EDUCATIONS],
    /// Eğitim seviyesi %100 iken yeni yetişkinlerin eğitimi.
    pub entrant_education_bps: [u32; EDUCATIONS],
    pub participation_bps: [u32; EDUCATIONS],
}

/// Doğrulanabilir senaryo. Bölgeler [`Region::ALL`] sırasındadır.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    /// Yaşam koşulları doğum ve ölümleri etkilesin mi?
    pub population_effects: bool,
    pub labor_rules: LaborRules,
    /// Başka bölgede çalışma; yoksa kapalı.
    pub work_elsewhere: Option<AwayRules>,
    /// Kalıcı göç; yoksa kapalı.
    pub migration: Option<MigrationRules>,
    pub events: Vec<Event>,
    pub regions: [RegionScenario; Region::COUNT],
}

/// JSON biçimi. Alanlar tek tek yazılı olduğu için eksik, bilinmeyen ve
/// tekrar eden bölgeler okurken reddedilir.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScenario {
    name: String,
    description: String,
    population_effects: bool,
    labor_rules: LaborRules,
    #[serde(default)]
    work_elsewhere: Option<AwayRules>,
    #[serde(default)]
    migration: Option<MigrationRules>,
    events: Vec<Event>,
    regions: RawRegions,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRegions {
    marmara: RegionScenario,
    ege: RegionScenario,
    akdeniz: RegionScenario,
    ic_anadolu: RegionScenario,
    karadeniz: RegionScenario,
    dogu_anadolu: RegionScenario,
    guneydogu_anadolu: RegionScenario,
}

impl Scenario {
    /// JSON'dan okur ve doğrular.
    pub fn from_json(json: &str) -> Result<Self, SocietyError> {
        let raw: RawScenario = serde_json::from_str(json)?;
        let r = raw.regions;
        let scenario = Self {
            name: raw.name,
            description: raw.description,
            population_effects: raw.population_effects,
            labor_rules: raw.labor_rules,
            work_elsewhere: raw.work_elsewhere,
            migration: raw.migration,
            events: raw.events,
            regions: [
                r.marmara,
                r.ege,
                r.akdeniz,
                r.ic_anadolu,
                r.karadeniz,
                r.dogu_anadolu,
                r.guneydogu_anadolu,
            ],
        };
        scenario.validate()?;
        Ok(scenario)
    }

    pub fn region(&self, region: Region) -> &RegionScenario {
        &self.regions[region.index()]
    }

    /// Aynı senaryonun olaysız hâli: krizlerin karşılaştırma eşi.
    #[must_use]
    pub fn without_events(&self) -> Self {
        Self {
            events: Vec::new(),
            ..self.clone()
        }
    }

    /// Verilen ayın girdileri: yıllık büyüme, ardından olaylar sırayla.
    pub fn input(&self, month: u32) -> MonthInput {
        MonthInput {
            population_effects: self.population_effects,
            labor_rules: self.labor_rules.clone(),
            work_elsewhere: self.work_elsewhere.clone(),
            migration: self.migration.clone(),
            regions: Region::ALL.map(|region| {
                let scenario = self.region(region);
                let base = RegionInput {
                    rates: scenario.rates.clone(),
                    economy: scenario.economy.input(month),
                    living: Living {
                        supplies: scenario.living.supplies.map(|supply| {
                            grow(
                                supply,
                                scenario.economy.yearly_supply_growth_bps,
                                month,
                                MAX_SUPPLY,
                            )
                        }),
                        ..scenario.living.clone()
                    },
                };
                self.events
                    .iter()
                    .filter(|event| event.applies_to(region))
                    .fold(base, |input, event| event.apply(&input, month))
            }),
        }
    }

    /// Oranlar, başlangıç nüfusu ve işler, olaylar ve ilk ayın girdileri
    /// geçerli olmalı.
    ///
    /// Girdiler zamanla değişebildiği ve nüfus büyüyebildiği için
    /// [`crate::step`] her ayı yeniden kontrol eder.
    pub fn validate(&self) -> Result<(), SocietyError> {
        for region in Region::ALL {
            self.region(region).validate(region.name())?;
        }
        for event in &self.events {
            event.validate()?;
        }
        self.input(0).validate()
    }
}

impl RegionEconomy {
    fn input(&self, month: u32) -> EconomyInput {
        let [general, technical, professional] = self.posts;
        let [general_wage, technical_wage, professional_wage] = self.wages;
        EconomyInput {
            posts: [general, technical, professional, self.craft.posts].map(|posts| {
                grow(
                    posts,
                    self.yearly_job_growth_bps,
                    month,
                    MAX_REGION_POPULATION,
                )
            }),
            wages: [
                general_wage,
                technical_wage,
                professional_wage,
                self.craft.wage,
            ],
            apprentice_wage: self.craft.apprentice_wage,
            training_places: self.craft.training_places,
            basket: self.basket,
            essentials_cost: self.essentials_cost,
            support: self.support.clone(),
            education_investment_bps: BPS,
            entrant_education_bps: self.entrant_education_bps,
            participation_bps: self.participation_bps,
        }
    }
}

/// Düz çizgili büyüme. `max` büyümeyi durdurur; geçersiz bir başlangıç
/// değerini küçültüp doğrulamadan gizlemez.
fn grow(value: u64, yearly_bps: u32, month: u32, max: u64) -> u64 {
    let scale = u128::from(YEARLY);
    let growth = u128::from(yearly_bps) * u128::from(month);
    let grown = u128::from(value) * (scale + growth) / scale;
    u64::try_from(grown).unwrap_or(u64::MAX).min(value.max(max))
}

impl Rates {
    pub(crate) fn validate(&self, region: &'static str) -> Result<(), SocietyError> {
        let rates = [
            (
                "yaşam boyu doğum",
                self.lifetime_births_bps,
                MAX_LIFETIME_BIRTHS_BPS,
            ),
            ("çocuk ölüm", self.child_death_bps, BPS),
            ("yetişkin ölüm", self.adult_death_bps, BPS),
            ("yaşlı ölüm", self.elderly_death_bps, BPS),
        ];
        match rates.into_iter().find(|(_, value, max)| value > max) {
            Some((rate, value, max)) => Err(SocietyError::RateOutOfRange {
                region,
                rate,
                value,
                max,
            }),
            None => Ok(()),
        }
    }
}

impl RegionScenario {
    fn validate(&self, region: &'static str) -> Result<(), SocietyError> {
        let ages = [
            self.adult_ages.youngest_weight,
            self.adult_ages.oldest_weight,
        ];
        if ages == [0, 0] || ages.iter().any(|w| *w > MAX_AGE_WEIGHT) {
            return Err(SocietyError::InvalidAgeProfile { region });
        }
        let total = u128::from(self.children) + u128::from(self.adults) + u128::from(self.elderly);
        if total > u128::from(MAX_REGION_POPULATION) {
            return Err(SocietyError::PopulationTooLarge {
                region,
                max: MAX_REGION_POPULATION,
            });
        }
        self.starting_labor(region).map(|_| ())
    }

    /// Başlangıçtaki iş tablosu.
    pub(crate) fn starting_labor(&self, region: &'static str) -> Result<Labor, SocietyError> {
        let error = |reason| SocietyError::InvalidEconomy { region, reason };
        let economy = &self.economy;
        if !is_full_share(&economy.adult_education_bps) {
            return Err(error("yetişkinlerin eğitim payları %100 etmeli"));
        }
        if economy.participation_bps.iter().any(|p| *p > BPS) {
            return Err(error("katılım %100'ü aşamaz"));
        }
        let shares = economy.adult_education_bps.map(u64::from);
        let labor = Labor::start(
            split(self.adults, &shares, MIDDLE),
            economy.start_workers,
            &economy.participation_bps,
        )
        .ok_or_else(|| error("başlangıçta çalışanlar işgücünden fazla"))?;
        if Job::ALL
            .iter()
            .zip(economy.posts)
            .any(|(job, posts)| labor.employed_in(*job) > posts)
        {
            return Err(error("başlangıçta çalışanlar iş sayısından fazla"));
        }
        Ok(labor)
    }
}
