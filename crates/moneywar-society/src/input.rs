//! Bir ayın dış girdileri: oranlar, işler, ücretler ve fiyatlar.
//!
//! Simülasyon iş ya da para üretmez; hepsini buradan alır. Bugün bunları
//! senaryo sağlar, ileride oyuncuların şirketleri sağlayabilir.

use serde::Deserialize;

use crate::{
    AwayRules, MigrationRules, Region, SocietyError,
    education::MAX_EDUCATION_BPS,
    labor::JOBS,
    math::BPS,
    needs::Living,
    scenario::Rates,
    state::{EDUCATIONS, MAX_REGION_POPULATION},
};

/// Para birimi başına üst sınır; gelir toplamlarının taşmamasını sağlar.
pub(crate) const MAX_MONEY: u64 = 1_000_000;

/// İş piyasasının hızı; aylık baz puan.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaborRules {
    /// Çalışanların normal işten ayrılma oranı.
    pub separation_bps: u32,
    /// Boş işlerin bir ayda en fazla ne kadarı dolar.
    pub fill_bps: u32,
    /// İşsizlerin bir ayda en fazla ne kadarı iş bulabilir.
    pub contact_bps: u32,
    /// İş aramaya başlama ya da bırakma hızı.
    pub participation_speed_bps: u32,
}

/// Kişi başına aylık destek. Dış kaynaktır: simülasyonda kimseden alınmaz.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Support {
    pub unemployed: u64,
    pub inactive: u64,
    pub child: u64,
    pub elderly: u64,
}

/// Bir bölgenin o ayki ekonomi girdileri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EconomyInput {
    /// Genel, teknik, uzmanlık ve zanaat işleri.
    pub posts: [u64; JOBS],
    pub wages: [u64; JOBS],
    pub apprentice_wage: u64,
    /// Eğitim merkezinin çırak yeri.
    pub training_places: u64,
    /// Kişi başına aylık sepet ve onun temel ihtiyaç (gıda, konut, ısınma) kısmı.
    pub basket: u64,
    pub essentials_cost: u64,
    pub support: Support,
    /// Eğitim yatırımı (10.000 = normal); eğitim seviyesinin hedefini belirler.
    pub education_investment_bps: u32,
    /// Eğitim seviyesi %100 iken yeni yetişkinlerin eğitimi (temel, lise,
    /// yükseköğretim).
    pub entrant_education_bps: [u32; EDUCATIONS],
    /// Eğitime göre hedef işgücüne katılım.
    pub participation_bps: [u32; EDUCATIONS],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionInput {
    pub rates: Rates,
    pub economy: EconomyInput,
    pub living: Living,
}

/// [`crate::step`] için bir ayın bütün girdileri; bölgeler sabit sıradadır.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthInput {
    /// Yaşam koşulları doğum ve ölümleri etkilesin mi? Karşılaştırma için.
    pub population_effects: bool,
    pub labor_rules: LaborRules,
    /// Yoksa kimse başka bölgede çalışmaz; çalışanlar da evine döner.
    pub work_elsewhere: Option<AwayRules>,
    /// Yoksa kimse kalıcı olarak taşınmaz.
    pub migration: Option<MigrationRules>,
    pub regions: [RegionInput; Region::COUNT],
}

impl MonthInput {
    pub fn validate(&self) -> Result<(), SocietyError> {
        self.labor_rules.validate()?;
        if let Some(rules) = &self.work_elsewhere {
            rules.validate()?;
        }
        if let Some(rules) = &self.migration {
            rules.validate()?;
        }
        for region in Region::ALL {
            let input = &self.regions[region.index()];
            input.rates.validate(region.name())?;
            input.economy.validate(region.name())?;
            input.living.validate(region.name())?;
        }
        Ok(())
    }
}

impl LaborRules {
    fn validate(&self) -> Result<(), SocietyError> {
        let rates = [
            self.separation_bps,
            self.fill_bps,
            self.contact_bps,
            self.participation_speed_bps,
        ];
        // Ayrılma + iş bulma %100'ü aşarsa işsizlik her ay ileri geri sıçrar.
        let is_stable = u64::from(self.separation_bps) + u64::from(self.contact_bps) <= 10_000;
        if rates.iter().any(|r| *r > BPS) || !is_stable {
            return Err(SocietyError::InvalidLaborRules);
        }
        Ok(())
    }
}

impl EconomyInput {
    fn validate(&self, region: &'static str) -> Result<(), SocietyError> {
        let error = |reason| Err(SocietyError::InvalidEconomy { region, reason });
        let money = [
            self.apprentice_wage,
            self.basket,
            self.essentials_cost,
            self.support.unemployed,
            self.support.inactive,
            self.support.child,
            self.support.elderly,
        ];
        if money.iter().chain(&self.wages).any(|m| *m > MAX_MONEY) {
            return error("para değerleri çok büyük");
        }
        if self.essentials_cost > self.basket {
            return error("temel ihtiyaçlar sepetten pahalı olamaz");
        }
        if self.posts.iter().any(|p| *p > MAX_REGION_POPULATION) {
            return error("iş sayısı çok büyük");
        }
        if self.training_places > MAX_REGION_POPULATION {
            return error("eğitim merkezi yeri çok büyük");
        }
        if self.participation_bps.iter().any(|p| *p > BPS) {
            return error("katılım %100'ü aşamaz");
        }
        if self.education_investment_bps > MAX_EDUCATION_BPS {
            return error("eğitim yatırımı en fazla iki katına çıkabilir");
        }
        if !is_full_share(&self.entrant_education_bps) {
            return error("yeni yetişkinlerin eğitim payları %100 etmeli");
        }
        Ok(())
    }
}

/// Paylar tam olarak %100 ediyor mu?
pub(crate) fn is_full_share(shares: &[u32]) -> bool {
    shares.iter().map(|s| u64::from(*s)).sum::<u64>() == u64::from(BPS)
}
