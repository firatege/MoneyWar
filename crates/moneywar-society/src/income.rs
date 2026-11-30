//! Hane geliri: ortalamanın gizlediği yoksulluğu gruplarla gösterir.
//!
//! Gruplar gerçek hane değildir. Çocuklar ve iş aramayanlar, çalışanlara ve
//! işsizlere sayılarına göre paylaştırılır; grup içi eşitsizlik görünmez.

use serde::Serialize;

use crate::{
    input::EconomyInput,
    labor::{JOBS, Job, Labor},
    math::{BPS, MIDDLE, split},
    state::People,
};

/// Dört iş grubu, işsizler, emekliler ve başka bölgede çalışanların aileleri.
pub const INCOME_GROUPS: usize = JOBS + 3;
const JOBLESS: usize = JOBS;
const PENSIONERS: usize = JOBS + 1;
const AWAY_FAMILIES: usize = JOBS + 2;
/// Bakmakla yükümlü olunanların paylaştırıldığı gruplar; sonuncusu
/// başka bölgede çalışanlar.
const UNITS: usize = JOBS + 2;
const AWAY_UNIT: usize = JOBS + 1;

/// Çıraklar, zanaat işindeki ustalarla aynı gruptadır. Genel işteki ve işsiz
/// ustalar kendi gruplarında sayılır.
pub const INCOME_GROUP_NAMES: [&str; INCOME_GROUPS] = [
    "Genel iş çalışanları",
    "Teknik iş çalışanları",
    "Uzmanlar",
    "Zanaat çalışanları ve çıraklar",
    "İşsizler",
    "65 yaş ve üstü",
    "Başka bölgede çalışanların aileleri",
];

/// Bakmakla yükümlü olduklarıyla birlikte bir gelir grubu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct IncomeGroup {
    pub people: u64,
    pub income: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IncomeReport {
    pub groups: [IncomeGroup; INCOME_GROUPS],
    /// Yerel ücretler.
    pub wages: u64,
    /// Başka bölgede çalışanların eve gönderdiği para.
    pub sent: u64,
    /// Dış kaynaklı destek ödemeleri.
    pub support: u64,
    /// Toplam gelir / toplam sepet; %100'ü aşabilir, yoksulluğu gizler.
    pub average_bps: u64,
    /// Bir grubun fazlası başka grubun açığını kapatmadan karşılanan sepet.
    pub protected_bps: u64,
    /// Paranın temel ihtiyaçlara yetme oranı.
    pub essentials_bps: u64,
    /// Temel ihtiyaçlardan sonra kalan paranın sepetin kalanına yetme oranı.
    pub remaining_bps: u64,
    /// Geliri sepetine yetmeyen gruplardaki kişiler.
    pub people_below_basket: u64,
}

impl IncomeGroup {
    /// Gelirin, kişi başına `cost` tutarındaki ihtiyacı karşılama oranı.
    pub fn coverage_bps(&self, cost: u64) -> u64 {
        ratio_bps(u128::from(self.income), self.need(cost))
    }

    fn need(&self, cost: u64) -> u128 {
        u128::from(self.people) * u128::from(cost)
    }
}

/// `part / whole`; ihtiyaç yoksa %100.
pub(crate) fn ratio_bps(part: u128, whole: u128) -> u64 {
    (part * u128::from(BPS))
        .checked_div(whole)
        .map_or(u64::from(BPS), |v| u64::try_from(v).unwrap_or(u64::MAX))
}

/// `sent`, başka bölgede çalışanların eve gönderdiği paradır. Onlar evde
/// olmadığı için yalnız aileleri sayılır; geçimleri gittikleri yerdedir.
pub(crate) fn calculate(
    people: &People,
    labor: &Labor,
    economy: &EconomyInput,
    sent: u64,
) -> IncomeReport {
    let support = &economy.support;
    let units: [u64; UNITS] = std::array::from_fn(|i| match Job::ALL.get(i) {
        Some(Job::Craft) => labor.employed_in(Job::Craft) + labor.apprentices,
        Some(job) => labor.employed_in(*job),
        None if i == AWAY_UNIT => labor.away_total(),
        None => labor.unemployed_total(),
    });
    let earned: [u64; JOBS] = Job::ALL.map(|job| {
        let wages = labor.employed_in(job) * economy.wages[job as usize];
        match job {
            Job::Craft => wages + labor.apprentices * economy.apprentice_wage,
            _ => wages,
        }
    });
    let children = share(people.children_total(), &units);
    let inactive = share(labor.inactive.iter().sum(), &units);

    let groups: [IncomeGroup; INCOME_GROUPS] = std::array::from_fn(|i| {
        if i == PENSIONERS {
            return IncomeGroup {
                people: people.elderly,
                income: people.elderly * support.elderly,
            };
        }
        if i == AWAY_FAMILIES {
            return IncomeGroup {
                people: children[AWAY_UNIT] + inactive[AWAY_UNIT],
                income: sent
                    + children[AWAY_UNIT] * support.child
                    + inactive[AWAY_UNIT] * support.inactive,
            };
        }
        let pay = earned
            .get(i)
            .copied()
            .unwrap_or(units[i] * support.unemployed);
        IncomeGroup {
            people: units[i] + children[i] + inactive[i],
            income: pay + children[i] * support.child + inactive[i] * support.inactive,
        }
    });
    summarize(groups, earned.iter().sum(), sent, economy)
}

/// Bağımlıları birimlere paylaştırır; hiç birim yoksa işsiz grubuna yazar.
fn share(count: u64, units: &[u64; UNITS]) -> [u64; UNITS] {
    if units.iter().all(|u| *u == 0) {
        return std::array::from_fn(|i| if i == JOBLESS { count } else { 0 });
    }
    split(count, units, MIDDLE)
}

/// `min(gelir, sepet)`, temel ve kalan kısma tam bölünür; bu yüzden aynı
/// para eksiği iki ihtiyaçta birden sayılmaz.
fn summarize(
    groups: [IncomeGroup; INCOME_GROUPS],
    wages: u64,
    sent: u64,
    economy: &EconomyInput,
) -> IncomeReport {
    let (basket, essentials) = (economy.basket, economy.essentials_cost);
    let sum = |value: &dyn Fn(&IncomeGroup) -> u128| groups.iter().map(value).sum::<u128>();
    let total: u64 = groups.iter().map(|g| g.income).sum();
    let need = sum(&|g| g.need(basket));
    let essential_need = sum(&|g| g.need(essentials));
    let covered = sum(&|g| u128::from(g.income).min(g.need(basket)));
    let essential = sum(&|g| u128::from(g.income).min(g.need(essentials)));
    IncomeReport {
        groups,
        wages,
        sent,
        support: total - wages - sent,
        average_bps: ratio_bps(u128::from(total), need),
        protected_bps: ratio_bps(covered, need),
        essentials_bps: ratio_bps(essential, essential_need),
        remaining_bps: ratio_bps(covered - essential, need - essential_need),
        people_below_basket: groups
            .iter()
            .filter(|g| u128::from(g.income) < g.need(basket))
            .map(|g| g.people)
            .sum(),
    }
}
