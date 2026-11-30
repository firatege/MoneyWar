//! Yedi ihtiyaç: ne kadarı karşılanıyor, eksik neden kaynaklanıyor?
//!
//! Gıda, konut ve ısınmaya erişim, arz ile paranın yettiği oranın
//! **küçüğüdür**. Çarpılmazlar; bu, gerçek eksiği olduğundan az gösterebilir.

use serde::{Deserialize, Serialize};

use crate::{
    SocietyError,
    income::{IncomeReport, ratio_bps},
    labor::Labor,
    math::BPS,
    state::{EDUCATIONS, MAX_REGION_POPULATION, People},
};

pub const NEEDS: usize = 7;
pub const SUPPLIES: usize = 5;

/// 65 yaş üstündeki bir kişi, diğerlerinin bu kadar katı bakım ister.
const ELDERLY_CARE: u64 = 3;

/// Yıl başında en az 6 yaşında olan ilk kuşağın indeksi.
const FIRST_SCHOOL_AGE: usize = 7;

/// Arzın üst sınırı; en yüksek bakım ihtiyacından büyüktür.
pub(crate) const MAX_SUPPLY: u64 = 10 * MAX_REGION_POPULATION;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Food,
    Housing,
    Work,
    Income,
    Care,
    Learning,
    Heating,
}

impl Need {
    pub const ALL: [Self; NEEDS] = [
        Self::Food,
        Self::Housing,
        Self::Work,
        Self::Income,
        Self::Care,
        Self::Learning,
        Self::Heating,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Food => "Gıda",
            Self::Housing => "Konut",
            Self::Work => "İş",
            Self::Income => "Kalan gelir",
            Self::Care => "Sağlık ve yaşlı bakımı",
            Self::Learning => "Okul",
            Self::Heating => "Isınma",
        }
    }

    /// Refahtaki temel ağırlık, baz puan (toplam 10.000).
    pub const fn base_weight(self) -> u32 {
        match self {
            Self::Food => 3_000,
            Self::Housing | Self::Work | Self::Income => 1_500,
            Self::Care | Self::Learning => 1_000,
            Self::Heating => 500,
        }
    }
}

/// Dışarıdan gelen fiziksel arzlar; `supplies` dizilerinin sırası.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Supply {
    Food,
    Housing,
    Heating,
    Care,
    Learning,
}

/// Bir bölgenin o ayki arzı ve yaşam koşulları.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Living {
    /// Gıda, konut, ısınma, bakım ve okul yeri; sıra [`Supply`] ile aynı.
    pub supplies: [u64; SUPPLIES],
    /// Kentte yaşayanların payı; kalanı kırsaldır.
    pub urban_bps: u32,
    /// Soğukluk: kişi başına ısınma ihtiyacı.
    pub cold_bps: u32,
}

impl Living {
    pub(crate) fn validate(&self, region: &'static str) -> Result<(), SocietyError> {
        let error = |reason| Err(SocietyError::InvalidEconomy { region, reason });
        if self.supplies.iter().any(|s| *s > MAX_SUPPLY) {
            return error("arz çok büyük");
        }
        if self.urban_bps > BPS || self.cold_bps > BPS {
            return error("kent payı ve soğukluk %100'ü aşamaz");
        }
        Ok(())
    }
}

/// Eksiğin kaynağı, baz puan. Üçünün toplamı tam olarak eksiktir.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Gap {
    /// Yalnız yer, ürün ya da iş eksikliği.
    pub supply: u32,
    /// Yalnız para eksikliği.
    pub money: u32,
    /// İkisinin de eksik olduğu kısım.
    pub both: u32,
}

/// Bir ihtiyacın o ayki ölçümü.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Access {
    /// Arz ve ihtiyaç (kişi ya da yer); para ölçülerinde sıfırdır.
    pub supplied: u64,
    pub needed: u64,
    pub supply_gap: u32,
    pub money_gap: u32,
}

impl Access {
    pub fn deficit(&self) -> u32 {
        self.supply_gap.max(self.money_gap)
    }

    pub fn gap(&self) -> Gap {
        let both = self.supply_gap.min(self.money_gap);
        Gap {
            supply: self.supply_gap - both,
            money: self.money_gap - both,
            both,
        }
    }

    fn physical(supplied: u64, needed: u64, money_bps: u64) -> Self {
        Self {
            supplied,
            needed,
            supply_gap: missing(ratio_bps(u128::from(supplied), u128::from(needed))),
            money_gap: missing(money_bps),
        }
    }
}

/// Karşılama %100'den ne kadar eksik? Fazlası sayılmaz.
pub(crate) fn missing(coverage_bps: u64) -> u32 {
    let full = u64::from(BPS);
    u32::try_from(full - coverage_bps.min(full)).unwrap_or(BPS)
}

/// Bütün ihtiyaçlar, [`Need::ALL`] sırasında. `incoming`, başka bölgeden gelip
/// burada çalışanlardır; gıda, konut, ısınma ve bakım **burada olanlara** göre
/// ölçülür.
///
/// `participation` başlangıçtaki hedeftir: hedef sonradan düşse de işgücünden
/// çıkmak iş karşılamasını artırmaz.
pub(crate) fn measure(
    people: &People,
    labor: &Labor,
    income: &IncomeReport,
    living: &Living,
    participation: &[u32; EDUCATIONS],
    incoming: u64,
) -> [Access; NEEDS] {
    let supply = |kind: Supply| living.supplies[kind as usize];
    let full = u64::from(BPS);
    let here = |count: u64| count + incoming - labor.away_total();
    let total = here(people.total());
    let heating = u128::from(total) * u128::from(living.cold_bps);
    let heating = u64::try_from(heating.div_ceil(u128::from(BPS))).unwrap_or(u64::MAX);
    let care =
        people.children_total() + here(people.adults_total()) + ELDERLY_CARE * people.elderly;
    let pupils = people.children[FIRST_SCHOOL_AGE..].iter().sum::<u64>() + people.turning_15;
    let workforce = labor.workforce().max(labor.target_workforce(participation));
    let money = income.essentials_bps;
    Need::ALL.map(|need| match need {
        Need::Food => Access::physical(supply(Supply::Food), total, money),
        Need::Housing => Access::physical(supply(Supply::Housing), total, money),
        Need::Heating => Access::physical(supply(Supply::Heating), heating, money),
        Need::Care => Access::physical(supply(Supply::Care), care, full),
        Need::Learning => Access::physical(supply(Supply::Learning), pupils, full),
        Need::Work => Access::physical(labor.employed(), workforce, full),
        Need::Income => Access {
            money_gap: missing(income.remaining_bps),
            ..Access::default()
        },
    })
}
