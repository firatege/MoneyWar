//! Yaşam koşullarının doğum ve ölümlere gecikmeli etkisi.
//!
//! Tam karşılamanın etkisi yoktur ve bolluk doğumları artırmaz. Doğumlar 9 ay
//! önce biten 12 aylık, ölümler geçen ay biten 12 aylık ortalamaya bakar.
//! Ölüm etkisi bilerek yavaştır; gerçek kıtlık daha hızlı öldürebilir.

use crate::{
    income::ratio_bps,
    math::{BPS, MIDDLE, split},
    needs::{Access, NEEDS, Need, missing},
    state::shift_in,
    step::MONTHS_PER_YEAR,
    wellbeing::TOLERANCE,
};

const WINDOW: usize = MONTHS_PER_YEAR as usize;
/// Doğum penceresinden sonra geçen, pencereye girmeyen ay sayısı.
const BIRTH_DELAY: usize = 8;
const RECENT: usize = BIRTH_DELAY + WINDOW;
const INCOME_MONTHS: usize = 60;

const FOOD_BIRTH_BPS: u32 = 4_000;
const HOUSING_BIRTH_BPS: u32 = 1_500;
const INCOME_BIRTH_BPS: u32 = 1_000;
const MAX_INCOME_CUT: u32 = 500;
const MAX_BIRTH_CUT: u32 = 2_000;
const FOOD_DEATH_BPS: u32 = 5_000;
const CARE_DEATH_BPS: u32 = 2_500;
const MAX_DEATH_RISE: u32 = 2_500;

/// Bir ayın eksikleri, baz puan; %5'lik tolerans düşülmüştür.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Shortage {
    food: u32,
    housing: u32,
    care: u32,
    /// Kalan gelir karşılamasının son 60 ayın ortalamasına göre düşüşü.
    income: u32,
}

/// Bölgenin geçmiş koşulları; ilk eleman geçen aydır. Başta etkisizdir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Conditions {
    recent: [Shortage; RECENT],
    income_coverage: [u32; INCOME_MONTHS],
}

/// Bu ayki doğum ve ölümlere etki, baz puan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Pressure {
    /// Gıda, konut ve gelir yüzünden doğum azalması.
    pub birth_cuts: [u32; 3],
    /// Çocuk ve 65+ ölümlerindeki artış; 15–64'te yarısı uygulanır.
    pub death_rise: u32,
}

impl Conditions {
    pub(crate) fn start(access: &[Access; NEEDS]) -> Self {
        Self {
            recent: [Shortage::default(); RECENT],
            income_coverage: [coverage(access, Need::Income); INCOME_MONTHS],
        }
    }

    /// Bu ayı geçmişe ekler, en eski ayı siler.
    pub(crate) fn record(&self, access: &[Access; NEEDS]) -> Self {
        let shortage = |need: Need| access[need as usize].deficit().saturating_sub(TOLERANCE);
        let now = coverage(access, Need::Income);
        let usual: u32 = self.income_coverage.iter().sum();
        // Payda `usual / 60`; bölme hatası olmasın diye pay 60 ile çarpılır.
        let kept = ratio_bps(u128::from(now) * INCOME_MONTHS as u128, u128::from(usual));
        let latest = Shortage {
            food: shortage(Need::Food),
            housing: shortage(Need::Housing),
            care: shortage(Need::Care),
            income: missing(kept).saturating_sub(TOLERANCE),
        };
        Self {
            recent: shift_in(&self.recent, latest),
            income_coverage: shift_in(&self.income_coverage, now),
        }
    }

    pub(crate) fn pressure(&self) -> Pressure {
        let before_birth = &self.recent[BIRTH_DELAY..];
        let cuts = [
            effect(before_birth, |s| s.food, FOOD_BIRTH_BPS),
            effect(before_birth, |s| s.housing, HOUSING_BIRTH_BPS),
            effect(before_birth, |s| s.income, INCOME_BIRTH_BPS).min(MAX_INCOME_CUT),
        ];
        let total = cuts.iter().sum::<u32>().min(MAX_BIRTH_CUT);
        let parts = split(u64::from(total), &cuts.map(u64::from), MIDDLE);
        let last_year = &self.recent[..WINDOW];
        let deaths = effect(last_year, |s| s.food, FOOD_DEATH_BPS)
            + effect(last_year, |s| s.care, CARE_DEATH_BPS);
        Pressure {
            // Parçalar en fazla %20 olduğundan dönüşüm her zaman sığar.
            birth_cuts: parts.map(|part| u32::try_from(part).unwrap_or(MAX_BIRTH_CUT)),
            death_rise: deaths.min(MAX_DEATH_RISE),
        }
    }
}

fn coverage(access: &[Access; NEEDS], need: Need) -> u32 {
    BPS - access[need as usize].deficit()
}

/// Penceredeki ortalama eksik × etki gücü.
fn effect(window: &[Shortage], value: fn(&Shortage) -> u32, strength: u32) -> u32 {
    let sum: u64 = window.iter().map(|s| u64::from(value(s))).sum();
    let scale = u64::from(BPS) * WINDOW as u64;
    u32::try_from(sum * u64::from(strength) / scale).unwrap_or(BPS)
}
