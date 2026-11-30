//! Refah: ihtiyaç eksikleri → hedef puan → yumuşatılmış puan.
//!
//! Öncelikler toplumun yapısına göre yavaşça değişir ve yalnız bir ihtiyaç
//! eksikken etkilidir. Ağırlıklar yeniden ölçeklenmez; böylece bir ihtiyacın
//! önceliği artınca başka bir eksik gizlenmez.

use serde::Serialize;

use crate::{
    income::{IncomeReport, ratio_bps},
    math::BPS,
    needs::{Access, Gap, Living, NEEDS, Need, missing},
    state::People,
    step::MONTHS_PER_YEAR,
};

/// Ek ağırlık en fazla temelin dörtte biridir.
const MAX_EXTRA_DIVISOR: u32 = 4;
/// Ek ağırlık yılda en fazla temelin yirmide biri (%5) kadar değişir.
const YEARLY_EXTRA_DIVISOR: u32 = 20;
/// Ek kayıp bu eksikten sonra başlar.
const SEVERE_FROM: u32 = 2_000;
/// Puan her ay farkın dörtte biri kadar, bu sınırlar içinde değişir.
const SMOOTHING: i32 = 4;
const MAX_FALL: i32 = -300;
const MAX_RISE: i32 = 200;
/// Bir aylık tolerans bu kadar eksiksiz aydan sonra yenilenir.
const GRACE_RENEWAL: u32 = 12;
/// Bu kadar eksik "eksik ay" sayılmaz; nüfusu da etkilemez.
pub(crate) const TOLERANCE: u32 = 500;

/// Refahın aydan aya taşınan durumu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct WellbeingState {
    pub score: u32,
    extra: [u32; NEEDS],
    /// Bu yılın aylık ek ağırlıklarının toplamı (× 10.000).
    extra_sums: [u64; NEEDS],
    /// Art arda kaç aydır arz tam? (gıda ve ısınma için kullanılır)
    normal_months: [u32; NEEDS],
    shortage_months: [u32; NEEDS],
}

/// Bir ihtiyacın o ayki durumu ve refaha etkisi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NeedReport {
    /// Arz ve ihtiyaç (kişi ya da yer); kalan gelirde ikisi de sıfırdır.
    pub supplied: u64,
    pub needed: u64,
    /// Gerçek karşılama; bir aylık tolerans bunu değiştirmez.
    pub coverage_bps: u32,
    pub gap: Gap,
    /// Toplumun önceliği: temel ağırlık + yavaş değişen ek ağırlık.
    pub weight: u32,
    pub base_loss: u32,
    /// Ek ağırlığın yol açtığı kayıp.
    pub priority_loss: u32,
    /// %20'yi aşan eksiğin ek kaybı.
    pub severe_loss: u32,
    /// Bu ay tolerans kullanıldı mı ve ne kadar kaybı önledi?
    pub grace: bool,
    pub grace_saved: u32,
    /// Eksik art arda kaç aydır %5'in üzerinde?
    pub shortage_months: u32,
}

impl NeedReport {
    /// Şu anki aciliyet: refah hedefinden götürdüğü toplam puan.
    pub fn loss(&self) -> u32 {
        self.base_loss + self.priority_loss + self.severe_loss
    }
}

/// Bir bölgenin o ayki refahı.
/// `target = 10.000 − kayıplar + uncounted_loss` ve `after = before + change`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WellbeingReport {
    /// [`Need::ALL`] sırasında.
    pub needs: [NeedReport; NEEDS],
    pub target: u32,
    /// Hedef sıfırın altına inemediği için sayılmayan kayıp.
    pub uncounted_loss: u32,
    pub before: u32,
    pub change: i32,
    pub after: u32,
}

#[derive(Debug, Clone, Copy)]
struct Loss {
    base: u32,
    priority: u32,
    severe: u32,
}

impl Loss {
    fn new(need: Need, access: &Access, extra: u32) -> Self {
        let deficit = access.deficit();
        // Yoksulluğun gıdaya verdiği ek ağırlık yalnız fiziksel eksikte geçerli.
        let boosted = if need == Need::Food {
            access.supply_gap
        } else {
            deficit
        };
        Self {
            base: need.base_weight() * deficit / BPS,
            priority: extra * boosted / BPS,
            severe: severe_max(need) * deficit.saturating_sub(SEVERE_FROM) / (BPS - SEVERE_FROM),
        }
    }

    fn total(self) -> u32 {
        self.base + self.priority + self.severe
    }
}

const fn severe_max(need: Need) -> u32 {
    match need {
        Need::Food => 5_000,
        Need::Housing | Need::Care => 1_500,
        Need::Heating => 500,
        Need::Work | Need::Income | Need::Learning => 0,
    }
}

const fn has_grace(need: Need) -> bool {
    matches!(need, Need::Food | Need::Heating)
}

/// Toplumun yapısından gelen ek ağırlıklar (× 10.000, üst sınır uygulanmadan).
pub(crate) fn wanted_extra(
    people: &People,
    income: &IncomeReport,
    living: &Living,
) -> [u64; NEEDS] {
    let share = |count: u64| match people.total() {
        0 => 0,
        total => ratio_bps(u128::from(count), u128::from(total)),
    };
    let rural = u64::from(BPS - living.urban_bps);
    Need::ALL.map(|need| match need {
        Need::Food => u64::from(missing(income.protected_bps)) * 3_000,
        Need::Housing => u64::from(living.urban_bps) * 375,
        Need::Work => share(people.adults_total()) * 500,
        Need::Income => 0,
        Need::Care => share(people.elderly) * 500 + rural * 250,
        Need::Learning => share(people.children_total()) * 1_000,
        Need::Heating => u64::from(living.cold_bps) * 125,
    })
}

/// Ek ağırlığın hedefi: `months` aylık ortalama, üst sınırla.
fn capped_extra(need: Need, sum: u64, months: u32) -> u32 {
    let max = need.base_weight() / MAX_EXTRA_DIVISOR;
    let mean = sum / (u64::from(BPS) * u64::from(months));
    u32::try_from(mean).map_or(max, |extra| extra.min(max))
}

impl WellbeingState {
    /// Puan, başlangıç koşullarının hedefinden başlar.
    pub(crate) fn start(access: &[Access; NEEDS], wanted: &[u64; NEEDS]) -> Self {
        let extra = Need::ALL.map(|need| capped_extra(need, wanted[need as usize], 1));
        let losses: u32 = Need::ALL
            .iter()
            .map(|n| Loss::new(*n, &access[*n as usize], extra[*n as usize]).total())
            .sum();
        Self {
            score: BPS.saturating_sub(losses),
            extra,
            extra_sums: [0; NEEDS],
            normal_months: [GRACE_RENEWAL; NEEDS],
            shortage_months: [0; NEEDS],
        }
    }

    /// Bir ay ilerletir; girdiyi değiştirmez.
    pub(crate) fn advance(
        &self,
        access: &[Access; NEEDS],
        wanted: &[u64; NEEDS],
        month: u32,
    ) -> (Self, WellbeingReport) {
        let needs = Need::ALL.map(|need| self.report_need(need, &access[need as usize]));
        let losses: u32 = needs.iter().map(NeedReport::loss).sum();
        let target = BPS.saturating_sub(losses);
        let (after, change) = smooth(self.score, target);

        let sums = std::array::from_fn(|i| self.extra_sums[i] + wanted[i]);
        let is_year_end = month.is_multiple_of(MONTHS_PER_YEAR);
        let next = Self {
            score: after,
            extra: if is_year_end {
                Need::ALL.map(|need| self.yearly_extra(need, sums[need as usize]))
            } else {
                self.extra
            },
            extra_sums: if is_year_end { [0; NEEDS] } else { sums },
            normal_months: std::array::from_fn(|i| {
                next_normal_months(self.normal_months[i], &access[i])
            }),
            shortage_months: std::array::from_fn(|i| needs[i].shortage_months),
        };
        let report = WellbeingReport {
            needs,
            target,
            uncounted_loss: losses.saturating_sub(BPS),
            before: self.score,
            change,
            after,
        };
        (next, report)
    }

    fn report_need(&self, need: Need, access: &Access) -> NeedReport {
        let i = need as usize;
        // Tolerans evdeki stok gibidir: arz eksiğini örter, parasızlığı örtmez.
        // Para eksiği arz eksiği kadar ya da daha büyükse hiç uygulanmaz.
        let grace = has_grace(need)
            && access.supply_gap > access.money_gap
            && self.normal_months[i] >= GRACE_RENEWAL;
        let counted = Access {
            supply_gap: if grace { 0 } else { access.supply_gap },
            ..*access
        };
        let loss = Loss::new(need, &counted, self.extra[i]);
        let full_loss = Loss::new(need, access, self.extra[i]);
        NeedReport {
            supplied: access.supplied,
            needed: access.needed,
            coverage_bps: BPS - access.deficit(),
            gap: access.gap(),
            weight: need.base_weight() + self.extra[i],
            base_loss: loss.base,
            priority_loss: loss.priority,
            severe_loss: loss.severe,
            grace,
            grace_saved: full_loss.total() - loss.total(),
            shortage_months: if access.deficit() > TOLERANCE {
                self.shortage_months[i].saturating_add(1)
            } else {
                0
            },
        }
    }

    fn yearly_extra(&self, need: Need, sum: u64) -> u32 {
        let now = self.extra[need as usize];
        let step = need.base_weight() / YEARLY_EXTRA_DIVISOR;
        capped_extra(need, sum, MONTHS_PER_YEAR).clamp(now.saturating_sub(step), now + step)
    }
}

/// Arz tamsa sayaç artar, değilse sıfırlanır. Tek istisna: asıl sorun
/// parasızlıksa tolerans uygulanmaz, bu yüzden hazır tolerans harcanmaz.
fn next_normal_months(normal_months: u32, access: &Access) -> u32 {
    let is_unspent = normal_months >= GRACE_RENEWAL && access.supply_gap <= access.money_gap;
    if access.supply_gap == 0 {
        normal_months.saturating_add(1)
    } else if is_unspent {
        normal_months
    } else {
        0
    }
}

/// Yeni puan ve değişim. Küçük farklarda da en az 1 baz puan ilerler.
fn smooth(score: u32, target: u32) -> (u32, i32) {
    let gap = target.cast_signed() - score.cast_signed();
    let change = match gap / SMOOTHING {
        0 => gap.signum(),
        step => step.clamp(MAX_FALL, MAX_RISE),
    };
    (score.saturating_add_signed(change), change)
}
