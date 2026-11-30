//! Senaryodaki geçici değişimler (krizler ve iyileşmeler).

use serde::Deserialize;

use crate::{
    Region, SocietyError,
    input::{EconomyInput, RegionInput},
    labor::SCHOOL_JOBS,
    math::BPS,
    needs::{Living, SUPPLIES},
};

/// Bir değer en fazla iki katına çıkabilir.
const MAX_EVENT_BPS: u32 = 2 * BPS;

const fn unchanged() -> u32 {
    BPS
}

const fn unchanged_posts() -> [u32; SCHOOL_JOBS] {
    [BPS; SCHOOL_JOBS]
}

const fn unchanged_supplies() -> [u32; SUPPLIES] {
    [BPS; SUPPLIES]
}

/// Belirli aylarda girdileri çarpar (10.000 = değişmez).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub name: String,
    /// Boşsa bütün bölgeler.
    pub region: Option<Region>,
    /// İlk ve son ay; ikisi de dahil.
    pub from_month: u32,
    pub to_month: u32,
    /// Bitince normale kaç ayda, düz bir çizgiyle dönülür (0 = hemen).
    #[serde(default)]
    pub recovery_months: u32,
    /// Genel, teknik ve uzmanlık işleri.
    #[serde(default = "unchanged_posts")]
    pub posts_bps: [u32; SCHOOL_JOBS],
    /// Zanaat işleri.
    #[serde(default = "unchanged")]
    pub craft_posts_bps: u32,
    #[serde(default = "unchanged")]
    pub wages_bps: u32,
    /// Sepeti ve temel ihtiyaçları birlikte değiştirir.
    #[serde(default = "unchanged")]
    pub prices_bps: u32,
    /// Eğitim yatırımı; eğitim seviyesi onu yavaşça izler.
    #[serde(default = "unchanged")]
    pub education_bps: u32,
    /// Sıra [`crate::Supply`] ile aynı.
    #[serde(default = "unchanged_supplies")]
    pub supplies_bps: [u32; SUPPLIES],
}

impl Event {
    /// Henüz hiçbir şeyi değiştirmeyen olay; alanlar sonra ayarlanır.
    pub fn new(
        name: impl Into<String>,
        region: Option<Region>,
        from_month: u32,
        to_month: u32,
    ) -> Self {
        Self {
            name: name.into(),
            region,
            from_month,
            to_month,
            recovery_months: 0,
            posts_bps: unchanged_posts(),
            craft_posts_bps: BPS,
            wages_bps: BPS,
            prices_bps: BPS,
            education_bps: BPS,
            supplies_bps: unchanged_supplies(),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), SocietyError> {
        let is_ordered = 1 <= self.from_month && self.from_month <= self.to_month;
        let values = [
            self.craft_posts_bps,
            self.wages_bps,
            self.prices_bps,
            self.education_bps,
        ];
        let is_small = values
            .iter()
            .chain(&self.posts_bps)
            .chain(&self.supplies_bps)
            .all(|v| *v <= MAX_EVENT_BPS);
        if is_ordered && is_small {
            return Ok(());
        }
        Err(SocietyError::InvalidEvent {
            name: self.name.clone(),
        })
    }

    pub(crate) fn applies_to(&self, region: Region) -> bool {
        self.region.is_none_or(|r| r == region)
    }

    /// Olayı bir bölgenin o ayki girdilerine uygular.
    pub(crate) fn apply(&self, input: &RegionInput, month: u32) -> RegionInput {
        let (economy, living) = (&input.economy, &input.living);
        let scaled = |value, bps| scale(value, self.strength(bps, month));
        let supplies = std::array::from_fn(|i| scaled(living.supplies[i], self.supplies_bps[i]));
        let investment = scaled(
            u64::from(economy.education_investment_bps),
            self.education_bps,
        );
        let economy = EconomyInput {
            posts: std::array::from_fn(|i| {
                let bps = self.posts_bps.get(i).copied();
                scaled(economy.posts[i], bps.unwrap_or(self.craft_posts_bps))
            }),
            wages: economy.wages.map(|w| scaled(w, self.wages_bps)),
            apprentice_wage: scaled(economy.apprentice_wage, self.wages_bps),
            basket: scaled(economy.basket, self.prices_bps),
            essentials_cost: scaled(economy.essentials_cost, self.prices_bps),
            // Sığmayan değer doğrulamada reddedilir.
            education_investment_bps: u32::try_from(investment).unwrap_or(u32::MAX),
            ..economy.clone()
        };
        RegionInput {
            rates: input.rates.clone(),
            economy,
            living: Living {
                supplies,
                ..living.clone()
            },
        }
    }

    /// Çarpanın o aydaki değeri; olaydan sonra düz bir çizgiyle %100'e döner.
    fn strength(&self, bps: u32, month: u32) -> u32 {
        if month < self.from_month {
            return BPS;
        }
        let Some(after) = month.checked_sub(self.to_month).filter(|m| *m > 0) else {
            return bps;
        };
        if after > self.recovery_months {
            return BPS;
        }
        let steps = u64::from(self.recovery_months) + 1;
        let done = u64::from(after);
        let mixed = (u64::from(bps) * (steps - done) + u64::from(BPS) * done) / steps;
        u32::try_from(mixed).unwrap_or(BPS)
    }
}

fn scale(value: u64, bps: u32) -> u64 {
    let scaled = u128::from(value) * u128::from(bps) / u128::from(BPS);
    u64::try_from(scaled).unwrap_or(u64::MAX)
}
