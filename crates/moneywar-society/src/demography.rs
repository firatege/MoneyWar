//! Aylık nüfus hesabı: ölüm → 15 ve 65 yaşına geçiş → doğum.
//!
//! Aynı gruptan çıkışlar art arda yapılır, bu yüzden bir kişi aynı ay hem
//! ölüp hem emekli olamaz. Kuşaklar yıl sonunda bir yaş büyür.

use crate::{
    effects::Pressure,
    math::{BPS, YEARLY, cut_point, split, take_rate},
    report::RegionFlow,
    scenario::{BIRTH_AGE_WEIGHTS, Rates},
    state::{ADULT_AGES, CHILD_AGES, Carry, People, Postponed, shift_in},
    step::MONTHS_PER_YEAR,
};

/// Bölüştürmelerin kesim noktası numaraları.
const CHILD_DEATHS: u64 = 1;
const ADULT_DEATHS: u64 = 2;
const LOST_BIRTHS: u64 = 6;

/// Gıda ve gelir yüzünden azalan doğumların ertelenen payı (ölçülmüş değil).
const POSTPONED_BPS: u32 = 5_000;
/// Azalma %5'in altına inince her ay kalanın 1/24'ü geri döner.
const RECOVERY_BELOW: u32 = 500;
const RECOVERY_MONTHS: u32 = 24;
/// Geri dönenler temel doğumların onda birini aşamaz.
const MAX_RECOVERY_DIVISOR: u64 = 10;

/// Doğum hesabının paydası: ağırlık × yaşam boyu doğum × 12 ay.
const BIRTH_SCALE: u32 = BPS * YEARLY;

/// Bir bölgeyi `month` sonuna ilerletir; girdiyi değiştirmez.
pub(crate) fn advance_month(
    old: &People,
    carry: &Carry,
    rates: &Rates,
    pressure: &Pressure,
    month: u32,
) -> (People, Carry, RegionFlow) {
    let [child, adult, elderly] = all_deaths(old, carry, rates, pressure.death_rise);
    let totals = [child.total(), adult.total(), elderly.total()];
    let alive = remove_deaths(old, totals, month);

    let (moved, came_of_age, retired) = cross_age_limits(&alive, month);
    let (base_births, birth_carry) = births(&moved, rates.lifetime_births_bps, carry.births);
    let adjusted = adjust_births(base_births, pressure, &carry.postponed, month);
    let people = finish_month(&moved, adjusted.births, month);

    let flow = RegionFlow {
        opening: old.total(),
        births: adjusted.births,
        base_births,
        lost_births: adjusted.lost,
        recovered_births: adjusted.recovered,
        child_deaths: totals[0],
        adult_deaths: totals[1],
        elderly_deaths: totals[2],
        extra_deaths: [child.extra, adult.extra, elderly.extra],
        retired,
        came_of_age,
        closing: people.total(),
        ..RegionFlow::default()
    };
    let carry = Carry {
        births: birth_carry,
        child_deaths: child.carry,
        adult_deaths: adult.carry,
        elderly_deaths: elderly.carry,
        postponed: adjusted.postponed,
    };
    (people, carry, flow)
}

struct Deaths {
    base: u64,
    extra: u64,
    carry: [u32; 2],
}

impl Deaths {
    fn total(&self) -> u64 {
        self.base + self.extra
    }
}

/// Çocuk, yetişkin ve 65+ ölümleri; koşulların etkisi yetişkinlerde yarıdır.
fn all_deaths(people: &People, carry: &Carry, rates: &Rates, rise: u32) -> [Deaths; 3] {
    [
        deaths(
            people.children_total(),
            rates.child_death_bps,
            rise,
            carry.child_deaths,
        ),
        deaths(
            people.adults_total(),
            rates.adult_death_bps,
            rise / 2,
            carry.adult_deaths,
        ),
        deaths(
            people.elderly,
            rates.elderly_death_bps,
            rise,
            carry.elderly_deaths,
        ),
    ]
}

/// Temel ölümler ve koşulların eklediği ölümler; toplam grubu aşamaz.
fn deaths(count: u64, rate_bps: u32, rise_bps: u32, carry: [u32; 2]) -> Deaths {
    let (base, base_carry) = take_rate(count, rate_bps, YEARLY, carry[0]);
    let (extra, extra_carry) = take_rate(base, rise_bps, BPS, carry[1]);
    Deaths {
        base,
        extra: extra.min(count - base),
        carry: [base_carry, extra_carry],
    }
}

struct AdjustedBirths {
    births: u64,
    lost: [u64; 3],
    recovered: u64,
    postponed: Postponed,
}

/// Koşullar doğumları azaltır; gıda ve gelir yüzünden azalanların yarısı
/// ertelenir ve koşullar düzelince yavaşça geri döner. Anne-babanın
/// yaşlanması hesaba katılmaz.
fn adjust_births(base: u64, pressure: &Pressure, old: &Postponed, month: u32) -> AdjustedBirths {
    let cut: u32 = pressure.birth_cuts.iter().sum();
    let (lost, lost_carry) = take_rate(base, cut, BPS, old.lost_carry);
    // Kesinti yoksa kayıp da sıfırdır: kesirler tek başına tam kişi etmez.
    let weights = pressure.birth_cuts;
    let parts = split(lost, &weights.map(u64::from), cut_point(month, LOST_BIRTHS));
    let (added, added_carry) = take_rate(parts[0] + parts[2], POSTPONED_BPS, BPS, old.added_carry);

    let (recovered, recovered_carry) = if cut < RECOVERY_BELOW {
        let (ready, rest) = take_rate(old.count, 1, RECOVERY_MONTHS, old.recovered_carry);
        (ready.min(base / MAX_RECOVERY_DIVISOR), rest)
    } else {
        (0, old.recovered_carry)
    };
    AdjustedBirths {
        births: base - lost + recovered,
        lost: parts,
        recovered,
        postponed: Postponed {
            count: old.count + added - recovered,
            lost_carry,
            added_carry,
            recovered_carry,
        },
    }
}

/// Ölümleri her grubun yaşlarına, o yaştaki kişi sayısına göre dağıtır.
fn remove_deaths(people: &People, deaths: [u64; 3], month: u32) -> People {
    let [child_deaths, adult_deaths, elderly_deaths] = deaths;
    let children: [u64; CHILD_AGES + 1] = with_last(&people.children, people.turning_15);
    let adults: [u64; ADULT_AGES + 1] = with_last(&people.adults, people.turning_65);
    let child = split(child_deaths, &children, cut_point(month, CHILD_DEATHS));
    let adult = split(adult_deaths, &adults, cut_point(month, ADULT_DEATHS));
    People {
        children: std::array::from_fn(|i| people.children[i] - child[i]),
        turning_15: people.turning_15 - child[CHILD_AGES],
        adults: std::array::from_fn(|i| people.adults[i] - adult[i]),
        turning_65: people.turning_65 - adult[ADULT_AGES],
        elderly: people.elderly - elderly_deaths,
    }
}

fn with_last<const N: usize, const M: usize>(ages: &[u64; N], last: u64) -> [u64; M] {
    std::array::from_fn(|i| ages.get(i).copied().unwrap_or(last))
}

/// Bekleme gruplarını yılın kalan aylarına eşit yayar; son ay hepsi geçer.
fn cross_age_limits(people: &People, month: u32) -> (People, u64, u64) {
    let months_left = u64::from(MONTHS_PER_YEAR - (month - 1) % MONTHS_PER_YEAR);
    let came_of_age = people.turning_15 / months_left;
    let retired = people.turning_65 / months_left;
    let next = People {
        children: people.children,
        turning_15: people.turning_15 - came_of_age,
        adults: std::array::from_fn(|i| people.adults[i] + if i == 0 { came_of_age } else { 0 }),
        turning_65: people.turning_65 - retired,
        elderly: people.elderly + retired,
    };
    (next, came_of_age, retired)
}

/// Doğurabilecek yaştakilere göre doğum. `lifetime_bps` en fazla 10 çocuktur.
fn births(people: &People, lifetime_bps: u32, carry: u32) -> (u64, u32) {
    let weighted: u128 = people
        .adults
        .iter()
        .zip(BIRTH_AGE_WEIGHTS)
        .map(|(count, weight)| u128::from(*count) * u128::from(weight))
        .sum();
    let scaled = weighted * u128::from(lifetime_bps) + u128::from(carry);
    let base = u128::from(BIRTH_SCALE);
    // Nüfus sınırı (10⁹) ve oran sınırı sayesinde sonuç u64'e her zaman sığar.
    let count = u64::try_from(scaled / base).unwrap_or(u64::MAX);
    (count, u32::try_from(scaled % base).unwrap_or(0))
}

fn finish_month(people: &People, births: u64, month: u32) -> People {
    let children: [u64; CHILD_AGES] =
        std::array::from_fn(|i| people.children[i] + if i == 0 { births } else { 0 });
    if !month.is_multiple_of(MONTHS_PER_YEAR) {
        return People {
            children,
            ..people.clone()
        };
    }
    // Yılın son ayında iki bekleme grubu da boşalmış olur.
    People {
        turning_15: people.turning_15 + children[CHILD_AGES - 1],
        children: shift_in(&children, 0),
        turning_65: people.turning_65 + people.adults[ADULT_AGES - 1],
        adults: shift_in(&people.adults, 0),
        elderly: people.elderly,
    }
}
