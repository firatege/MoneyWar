//! Göç: aileler daha iyi bir hayat için kalıcı olarak taşınır.
//!
//! Puan = beklenen gelir / sepet × fiziksel karşılama. Beklenen gelire işsizler
//! de girer, bu yüzden ücret ve iş bulma şansı tek sayıdır. Para eksiği yalnız
//! burada sayılır; fiziksel karşılama yalnız arz eksiğine bakar.
//!
//! Puanı ne kadar yüksek olursa olsun, kendi yeterliğinde işsizliğin daha
//! yüksek olduğu yere kimse taşınmaz.
//!
//! Taşınma ay başında, herkes için aynı anda hesaplanır. Ertelenen doğumlar
//! gibi bölgeye ait kayıtlar taşınmaz.

use serde::{Deserialize, Serialize};

use crate::{
    MonthInput, Region, SocietyError, State, Supply,
    away::incoming,
    income::ratio_bps,
    input::EconomyInput,
    labor::{Labor, QUALIFICATIONS, WORKER_CELLS},
    math::{BPS, cut_point, split, take_rate},
    needs::{Access, NEEDS, Need},
    region::RegionOrder,
    state::{CHILD_AGES, MAX_REGION_POPULATION, RegionState, shift_in},
    step::MONTHS_PER_YEAR,
};

const REGIONS: usize = Region::COUNT;
const WINDOW: usize = MONTHS_PER_YEAR as usize;

/// Taşınan yetişkinler 15–44 yaşındadır.
const MOVING_AGES: usize = 30;

/// Çok yüksek gelir farkları hesapları taşırmasın (10 sepet).
const MAX_SCORE: u32 = 10 * BPS;

/// `speed_bps × fark`, ikisi de baz puan.
const RATE_SCALE: u32 = BPS * BPS;

// Kesim noktası numaraları; yeterlik başına olanlar dörder numara kullanır.
const DESTINATIONS: u64 = 80;
const QUOTA: u64 = 90;
const ROOM: u64 = 91;
const ACCEPTED: u64 = 92;
const DEPENDENTS: u64 = 93;
const CHILDREN: u64 = 94;
const AGES: u64 = 95;

/// Göç kuralları; verilmezse kapalıdır. Sayılar oyun değeridir.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationRules {
    /// Puan, evdekinden yüzde kaç fazla olmalı? Bunu aşmazsa kimse taşınmaz.
    /// Yüzde olduğu için yüksek kazançlı meslekler küçük farkla taşınmaz.
    pub min_gap_bps: u32,
    /// Fark eşiği %100 aşınca işsizlerin ayda ne kadarı taşınır.
    pub speed_bps: u32,
    /// Ayda nüfusun en çok ne kadarı gidebilir; gelenler için de aynıdır.
    pub max_share_bps: u32,
}

impl MigrationRules {
    pub(crate) fn validate(&self) -> Result<(), SocietyError> {
        let is_valid =
            (1..=BPS).contains(&self.min_gap_bps) && self.speed_bps.max(self.max_share_bps) <= BPS;
        if is_valid {
            Ok(())
        } else {
            Err(SocietyError::InvalidMigrationRules)
        }
    }
}

/// Bir bölgeden bu ay taşınanlar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct MigrationReport {
    /// Aileleriyle birlikte, gittikleri bölgeye göre.
    pub moved_to: [u64; REGIONS],
    /// Taşınmayı başlatan işsizler.
    pub seekers: u64,
    /// Onlarla giden, iş aramayan yetişkinler.
    pub inactive: u64,
    pub children: u64,
}

/// Bölgenin son 12 aylık puanları (ilk eleman geçen ay) ve taşınma kesirleri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Prospects {
    recent: [[u32; QUALIFICATIONS]; WINDOW],
    /// Aynı ayların işsizlik oranları, baz puan.
    jobless: [[u32; QUALIFICATIONS]; WINDOW],
    carry: [u32; QUALIFICATIONS],
}

impl Prospects {
    pub(crate) fn start(labor: &Labor, economy: &EconomyInput, access: &[Access; NEEDS]) -> Self {
        Self {
            recent: [scores(labor, economy, access); WINDOW],
            jobless: [jobless(labor); WINDOW],
            carry: [0; QUALIFICATIONS],
        }
    }

    /// Bu ayın puanlarını ekler, en eski ayı siler.
    pub(crate) fn record(
        &self,
        labor: &Labor,
        economy: &EconomyInput,
        access: &[Access; NEEDS],
    ) -> Self {
        Self {
            recent: shift_in(&self.recent, scores(labor, economy, access)),
            jobless: shift_in(&self.jobless, jobless(labor)),
            carry: self.carry,
        }
    }

    /// Son 12 ayda iş bulmak burada, verilen yerdekinden daha mı zordu?
    fn is_harder_than(&self, other: &Self, skill: usize) -> bool {
        let sum = |p: &Self| p.jobless.iter().map(|month| month[skill]).sum::<u32>();
        sum(self) > sum(other)
    }

    fn average(&self, skill: usize) -> u32 {
        // En çok 12 × MAX_SCORE; u32'ye sığar.
        self.recent.iter().map(|month| month[skill]).sum::<u32>() / MONTHS_PER_YEAR
    }
}

/// Her yeterliğin yerel işsizliği; kimse yoksa bütün yeterliklerinki.
fn jobless(labor: &Labor) -> [u32; QUALIFICATIONS] {
    let local: [(u64, u64); QUALIFICATIONS] = std::array::from_fn(|q| {
        let seekers = labor.unemployed[q];
        let cells = labor.workers.iter().zip(WORKER_CELLS);
        let working = cells.filter(|(_, (skill, _))| *skill == q);
        (
            seekers,
            seekers + working.map(|(count, _)| count).sum::<u64>(),
        )
    });
    let everyone = local
        .iter()
        .fold((0, 0), |sum, part| (sum.0 + part.0, sum.1 + part.1));
    local.map(|part| {
        let (seekers, people) = if part.1 == 0 { everyone } else { part };
        let rate = (seekers * u64::from(BPS)).checked_div(people).unwrap_or(0);
        u32::try_from(rate).unwrap_or(BPS)
    })
}

/// Her yeterliğin puanı. Bölgede o yeterlikten kimse yoksa bütün yerel
/// işgücünün ortalaması kullanılır.
fn scores(
    labor: &Labor,
    economy: &EconomyInput,
    access: &[Access; NEEDS],
) -> [u32; QUALIFICATIONS] {
    let local: [(u64, u64); QUALIFICATIONS] = std::array::from_fn(|q| {
        let seekers = labor.unemployed[q];
        let start = (seekers, seekers * economy.support.unemployed);
        labor
            .workers
            .iter()
            .zip(WORKER_CELLS)
            .filter(|(_, (skill, _))| *skill == q)
            .fold(start, |(people, income), (count, (_, job))| {
                (people + count, income + count * economy.wages[job])
            })
    });
    let everyone = local
        .iter()
        .fold((0, 0), |sum, part| (sum.0 + part.0, sum.1 + part.1));
    let physical = u128::from(physical_coverage(access));
    local.map(|part| {
        let (people, income) = if part.0 == 0 { everyone } else { part };
        if people == 0 {
            return 0;
        }
        let need = u128::from(people) * u128::from(economy.basket);
        let score = ratio_bps(u128::from(income) * physical, need * u128::from(BPS));
        u32::try_from(score).map_or(MAX_SCORE, |s| s.min(MAX_SCORE))
    })
}

/// Fiziksel ihtiyaçların, refahtaki temel ağırlıklarıyla karşılanma oranı.
fn physical_coverage(access: &[Access; NEEDS]) -> u32 {
    const PHYSICAL: [Need; 5] = [
        Need::Food,
        Need::Housing,
        Need::Heating,
        Need::Care,
        Need::Learning,
    ];
    let weights: u32 = PHYSICAL.iter().map(|need| need.base_weight()).sum();
    let missing: u32 = PHYSICAL
        .iter()
        .map(|need| need.base_weight() * access[*need as usize].supply_gap)
        .sum();
    BPS - missing / weights
}

/// İşsizler, gittikleri bölgeye ve yeterliklerine göre.
type Seekers = [[u64; QUALIFICATIONS]; REGIONS];

/// Ay başındaki durumun, taşınmayı sınırlayan özeti.
#[derive(Debug, Clone, Copy)]
struct Limits {
    /// Taşınan her işsizle birlikte, kendisi dahil en çok kaç kişi gider
    /// (yukarı yuvarlanır).
    family: u64,
    /// Bu ay en fazla kaç işsiz gitmeye başlayabilir.
    seekers: u64,
    /// Bu ay en fazla kaç kişi gelebilir.
    room: u64,
}

/// Aynı iki bölge arasında birlikte taşınan insanlar.
#[derive(Debug)]
struct Group {
    seekers: [u64; QUALIFICATIONS],
    inactive: [u64; QUALIFICATIONS],
    /// Sonuncusu bu yıl 15 olacaklar.
    children: [u64; CHILD_AGES + 1],
    adults: [u64; MOVING_AGES],
}

impl Group {
    fn total(&self) -> u64 {
        self.children.iter().chain(&self.adults).sum()
    }
}

/// Bütün bölgeler aynı ay başı durumuna göre karar verir; girdi değişmez.
pub(crate) fn migrate(
    state: &State,
    input: &MonthInput,
    order: &RegionOrder,
    month: u32,
) -> (State, [MigrationReport; REGIONS]) {
    let Some(rules) = &input.migration else {
        return (state.clone(), Default::default());
    };
    let limits = limits(state, input, rules);
    let wishes: [(Seekers, [u32; QUALIFICATIONS]); REGIONS] =
        std::array::from_fn(|home| wish(state, home, &limits, rules, order, month));
    let applied = std::array::from_fn(|home| wishes[home].0);
    let accepted = accept(&applied, &limits, order, month);

    let mut next = state.clone();
    for (region, (_, carry)) in next.regions.iter_mut().zip(&wishes) {
        region.prospects.carry = *carry;
    }
    let reports = std::array::from_fn(|home| {
        let groups = depart(&state.regions[home], &accepted[home], order, month);
        let moving = groups.iter().enumerate().filter(|(_, g)| g.total() > 0);
        for (host, group) in moving {
            next.regions[home] = change(&next.regions[home], group, |have, n| have - n);
            next.regions[host] = change(&next.regions[host], group, |have, n| have + n);
        }
        MigrationReport {
            moved_to: std::array::from_fn(|host| groups[host].total()),
            seekers: groups.iter().flat_map(|g| g.seekers).sum(),
            inactive: groups.iter().flat_map(|g| g.inactive).sum(),
            children: groups.iter().flat_map(|g| g.children).sum(),
        }
    });
    (next, reports)
}

fn limits(state: &State, input: &MonthInput, rules: &MigrationRules) -> [Limits; REGIONS] {
    let labors = std::array::from_fn(|i| state.regions[i].labor.clone());
    std::array::from_fn(|i| {
        let RegionState { people, labor, .. } = &state.regions[i];
        let visitors: u64 = incoming(&labors, i).iter().sum();
        let here = people.total() + visitors - labor.away_total();
        let housing = input.regions[i].living.supplies[Supply::Housing as usize];
        let (share, _) = take_rate(people.total(), rules.max_share_bps, BPS, 0);
        let family = 1 + dependents(state, i).div_ceil(labor.workforce().max(1));
        // Giden yetişkinler 15–44 yaşındakilerden fazla olamaz.
        let young: u64 = people.adults[..MOVING_AGES].iter().sum();
        Limits {
            family,
            seekers: share.min(young) / family,
            room: share
                .min(housing.saturating_sub(here))
                .min(MAX_REGION_POPULATION.saturating_sub(people.total())),
        }
    })
}

/// İşgücündekilerle birlikte gidebilecek çocuklar ve iş aramayanlar.
fn dependents(state: &State, region: usize) -> u64 {
    let RegionState { people, labor, .. } = &state.regions[region];
    people.children_total() + labor.inactive.iter().sum::<u64>()
}

/// Puan yüzde kaç artar? Evdeki puan çok düşükse sonuç sınırlanır.
fn gain_bps(here: u32, there: u32) -> u32 {
    let gain = ratio_bps(
        u128::from(there.saturating_sub(here)),
        u128::from(here.max(1)),
    );
    u32::try_from(gain).map_or(MAX_SCORE, |g| g.min(MAX_SCORE))
}

/// Bir bölgeden gitmek isteyenler ve sonraki aya taşınan kesirler.
fn wish(
    state: &State,
    home: usize,
    limits: &[Limits; REGIONS],
    rules: &MigrationRules,
    order: &RegionOrder,
    month: u32,
) -> (Seekers, [u32; QUALIFICATIONS]) {
    let RegionState {
        labor, prospects, ..
    } = &state.regions[home];
    let excess: [[u32; REGIONS]; QUALIFICATIONS] = std::array::from_fn(|q| {
        let here = prospects.average(q);
        std::array::from_fn(|host| {
            let target = &state.regions[host].prospects;
            if limits[host].room == 0 || target.is_harder_than(prospects, q) {
                return 0;
            }
            gain_bps(here, target.average(q)).saturating_sub(rules.min_gap_bps)
        })
    });
    let ready: [(u64, u32); QUALIFICATIONS] = std::array::from_fn(|q| {
        let best = excess[q].iter().max().copied().unwrap_or(0).min(BPS);
        let rate = rules.speed_bps * best;
        take_rate(labor.unemployed[q], rate, RATE_SCALE, prospects.carry[q])
    });
    // Fark kapanınca oran sıfırdır; kalan kesir tek başına kimseyi taşımaz.
    let wanting: [u64; QUALIFICATIONS] = std::array::from_fn(|q| ready[q].0);
    let count = limits[home].seekers.min(wanting.iter().sum());
    let leaving = split(count, &wanting, cut_point(month, QUOTA));
    let by_skill: [[u64; REGIONS]; QUALIFICATIONS] = std::array::from_fn(|q| {
        let weights = std::array::from_fn(|host| limits[host].room * u64::from(excess[q][host]));
        order.split(
            leaving[q],
            &weights,
            cut_point(month, DESTINATIONS + q as u64),
        )
    });
    let seekers = std::array::from_fn(|host| std::array::from_fn(|q| by_skill[q][host]));
    (seekers, ready.map(|(_, rest)| rest))
}

/// Yer yetmezse gelenler, ailelerinin büyüklüğüne göre orantılı azaltılır.
fn accept(
    applied: &[Seekers; REGIONS],
    limits: &[Limits; REGIONS],
    order: &RegionOrder,
    month: u32,
) -> [Seekers; REGIONS] {
    let allowed: [[u64; REGIONS]; REGIONS] = std::array::from_fn(|host| {
        let people = std::array::from_fn(|home| {
            applied[home][host].iter().sum::<u64>() * limits[home].family
        });
        let count = limits[host].room.min(people.iter().sum());
        let parts = order.split(count, &people, cut_point(month, ROOM));
        std::array::from_fn(|home| parts[home] / limits[home].family)
    });
    std::array::from_fn(|home| {
        std::array::from_fn(|host| {
            let cut = cut_point(month, ACCEPTED);
            split(allowed[host][home], &applied[home][host], cut)
        })
    })
}

/// Kabul edilen işsizlere ailelerini ekler; kişileri yaş ve yeterliğe böler.
fn depart(
    region: &RegionState,
    accepted: &Seekers,
    order: &RegionOrder,
    month: u32,
) -> [Group; REGIONS] {
    let RegionState { people, labor, .. } = region;
    let seekers: [u64; REGIONS] = accepted.map(|skills| skills.iter().sum());
    let pool = [people.children_total(), labor.inactive.iter().sum()];
    let family = family_members(seekers.iter().sum(), &pool, labor.workforce(), month);
    let cut = cut_point(month, DEPENDENTS);
    let dependents = order.split(family.iter().sum(), &seekers, cut);
    let children = order.split(family[0], &dependents, cut_point(month, CHILDREN));

    let mut child_ages: [u64; CHILD_AGES + 1] =
        std::array::from_fn(|i| people.children.get(i).copied().unwrap_or(people.turning_15));
    let mut adult_ages: [u64; MOVING_AGES] = std::array::from_fn(|i| people.adults[i]);
    let mut inactive = labor.inactive;
    let cut = cut_point(month, AGES);
    let mut groups: [Group; REGIONS] = std::array::from_fn(|host| Group {
        seekers: accepted[host],
        inactive: [0; QUALIFICATIONS],
        children: [0; CHILD_AGES + 1],
        adults: [0; MOVING_AGES],
    });
    for host in order.indices() {
        let others = dependents[host] - children[host];
        groups[host].children = draw(&mut child_ages, children[host], cut);
        groups[host].inactive = draw(&mut inactive, others, cut);
        groups[host].adults = draw(&mut adult_ages, seekers[host] + others, cut);
    }
    groups
}

/// İşgücüne düşen paylarıyla giden çocuklar ve iş aramayanlar. Kesim noktası
/// aydan aya değiştiği için küçük göçlerde de aileler geride kalmaz.
fn family_members(seekers: u64, pool: &[u64; 2], workforce: u64, month: u32) -> [u64; 2] {
    let total: u64 = pool.iter().sum();
    if seekers == 0 || total == 0 {
        return [0; 2];
    }
    let cut = cut_point(month, DEPENDENTS);
    let workforce = u128::from(workforce);
    let offset = (workforce * u128::from(cut)) >> 64;
    let count = (u128::from(seekers) * u128::from(total) + offset) / workforce;
    // İşsizler işgücünün parçasıdır; sonuç `total` değerini aşamaz.
    let count = u64::try_from(count).map_or(total, |c| c.min(total));
    split(count, pool, cut_point(month, CHILDREN))
}

/// `count` kişiyi gruplardan büyüklüklerine göre alır.
fn draw<const N: usize>(left: &mut [u64; N], count: u64, cut: u64) -> [u64; N] {
    let taken = split(count, left, cut);
    *left = std::array::from_fn(|i| left[i] - taken[i]);
    taken
}

/// Grubu bölgeye ekler ya da bölgeden çıkarır.
fn change(region: &RegionState, group: &Group, apply: fn(u64, u64) -> u64) -> RegionState {
    let mut next = region.clone();
    for (i, count) in group.children.iter().enumerate() {
        let age = next
            .people
            .children
            .get_mut(i)
            .unwrap_or(&mut next.people.turning_15);
        *age = apply(*age, *count);
    }
    for (age, count) in next.people.adults.iter_mut().zip(group.adults) {
        *age = apply(*age, count);
    }
    for q in 0..QUALIFICATIONS {
        let labor = &mut next.labor;
        labor.unemployed[q] = apply(labor.unemployed[q], group.seekers[q]);
        labor.inactive[q] = apply(labor.inactive[q], group.inactive[q]);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scenario;

    fn start() -> (Scenario, State) {
        let json = include_str!("../scenarios/migration.json");
        let s = Scenario::from_json(json).unwrap();
        let state = State::new(&s).unwrap();
        (s, state)
    }

    #[test]
    fn a_missing_skill_uses_the_average_of_local_workers() {
        let (s, _) = start();
        let economy = &s.input(1).regions[0].economy;
        let labor = Labor {
            workers: [100, 0, 0, 0, 0, 0, 0, 0],
            ..Labor::default()
        };
        let access = [Access::default(); NEEDS];
        let [basic, others @ ..] = scores(&labor, economy, &access);
        assert!(basic > 0 && others.iter().all(|score| *score == basic));
        assert_eq!(scores(&Labor::default(), economy, &access), [0; 4]);
    }

    /// Konutu burada olanlar kullanır: gelenler sayılır, gidenler sayılmaz.
    #[test]
    fn room_counts_the_people_who_are_present() {
        let (s, mut state) = start();
        let mut input = s.input(1);
        let mut rules = s.migration.clone().unwrap();
        rules.max_share_bps = BPS;
        for (home, host, count) in [(0, 1, 30), (1, 0, 70)] {
            let labor = &mut state.regions[home].labor;
            labor.workers[0] -= count;
            labor.away[host][0] += count;
        }
        let people = state.regions[0].people.total();
        input.regions[0].living.supplies[Supply::Housing as usize] = people + 100;
        assert_eq!(limits(&state, &input, &rules)[0].room, 100 + 30 - 70);
    }

    #[test]
    fn arrivals_cannot_exceed_the_population_limit() {
        let (s, mut state) = start();
        let mut input = s.input(1);
        let mut rules = s.migration.clone().unwrap();
        rules.max_share_bps = BPS;
        let people = &mut state.regions[0].people;
        people.elderly += MAX_REGION_POPULATION - 10 - people.total();
        input.regions[0].living.supplies[Supply::Housing as usize] = 2 * MAX_REGION_POPULATION;
        assert_eq!(limits(&state, &input, &rules)[0].room, 10);
    }
}
