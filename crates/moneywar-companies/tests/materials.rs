//! Ham madde üretimi. Sınırlar ölçümden önce `docs/company-plan.md` dosyasına
//! yazıldı (27–31).

mod common;
use common::Shipped;

use common::{
    SETTLED, STEPS, check_books, check_never_stopped, check_stock, closed, equal, food, materials,
    play, raw, scenario, shared,
};
use moneywar_companies::{Decision, History};
use moneywar_society::{Event, Region, Scenario, Supply};

/// `ec59b37` ile `baseline`, 500. ay. Bütün bölgeler aynıdır.
const OLD_PEOPLE: u64 = 9_943;
const OLD_UNEMPLOYMENT: u64 = 805;
const OLD_PRICE: u64 = 1_163;

fn bad_harvest(harvest: u32, months: std::ops::RangeInclusive<u32>) -> Scenario {
    let mut event = Event::new("hasat", Some(Region::Ege), *months.start(), *months.end());
    event.supplies_bps[Supply::Food as usize] = harvest;
    Scenario {
        events: vec![event],
        ..scenario("baseline")
    }
}

fn all(h: &History, from: usize) -> impl Iterator<Item = (usize, Region)> {
    (from..=h.reports().len()).flat_map(|m| Region::ALL.map(|region| (m, region)))
}

/// 29. sınır.
#[test]
fn materials_never_hold_back_food_in_calm_games() {
    let games = ["baseline", "together"].map(|name| [(name, equal()), (name, closed())]);
    for (name, rules) in games.into_iter().flatten() {
        let h = play(&scenario(name), &rules, STEPS);
        check_books(&h);
        check_stock(name, &h, SETTLED);
        check_never_stopped(name, &h);
        for (month, region) in all(&h, 1) {
            let missing = materials(&h, month, region).missing;
            assert_eq!(missing, 0, "{name}, ay {month} {}", region.name());
        }
    }
}

/// 31. sınır.
#[test]
fn local_materials_barely_change_the_calm_economy() {
    let h = play(&scenario("baseline"), &closed(), STEPS);
    let society = h.last().society();
    for region in Region::ALL {
        assert!(food(&h, 1, region).price.abs_diff(1_163) <= 1);
        let people = society.region(region).total();
        assert!(people.abs_diff(OLD_PEOPLE) * 100 <= OLD_PEOPLE, "{people}");
        let rate = society.labor(region).unemployment_bps();
        assert!(rate.abs_diff(OLD_UNEMPLOYMENT) <= 100, "{rate}");
        let price = food(&h, STEPS as usize, region).price;
        assert!(price.abs_diff(OLD_PRICE) * 100 <= OLD_PRICE * 3, "{price}");
    }
}

/// Hasat yalnız ham maddeyi azaltır. Gıda elindeki ham maddeyle sürer.
#[test]
fn a_bad_harvest_hits_raw_materials_once() {
    let h = play(&bad_harvest(5_000, 13..=13), &closed(), 13);
    let calm = play(&scenario("baseline"), &closed(), 13);
    let ege = Region::Ege;
    assert!(raw(&h, 13, ege).produced * 100 <= raw(&calm, 13, ege).produced * 55);
    // Eski: gıda üretimi sakin oyundakiyle aynıydı. Yeni: kötü hasatta tarla az
    // el çalıştırır, bırakılan işçiler aynı ay gıda tesisinin boş işlerine geçer
    // ve üretim birkaç birim oynar; gıda yine elindeki ham maddeyle sürer.
    let (shock, calm_food) = (food(&h, 13, ege).produced, food(&calm, 13, ege).produced);
    assert!(
        shock.abs_diff(calm_food) * 100 <= calm_food,
        "{shock} {calm_food}"
    );
    assert_eq!(raw(&h, 13, ege).harvest_bps, 5_000);
    assert_eq!(food(&h, 13, ege).harvest_bps, 10_000);
}

/// Ham madde yokken gıda yapılmaz. Şirket bunu düşük verim sanıp iş açmaz,
/// siparişi de gerçek kullanıma göre azalmaz; hiç ham maddesi yoksa bekler.
#[test]
fn a_shortage_is_not_mistaken_for_low_yield_or_low_need() {
    let h = play(&bad_harvest(0, 61..=78), &closed(), STEPS);
    check_books(&h);
    let ege = Region::Ege;
    let short: Vec<usize> = (61..=100)
        .filter(|m| materials(&h, *m, ege).missing > 0)
        .collect();
    assert!(!short.is_empty());
    let mut has_reason = false;
    for month in short {
        let r = food(&h, month, ege);
        let materials = materials(&h, month, ege);
        assert_eq!(r.produced, materials.opening, "ay {month}");
        assert!(materials.ordered >= r.demand, "ay {month}");
        assert_eq!(
            h.worlds()[month].food_plant(ege).company.expected_yield_bps,
            10_000,
            "ay {month}"
        );
        assert!(r.jobs <= r.jobs_before, "ay {month}");
        // Hiç ham maddesi yoksa üretemez ve bekler (yalnız çekirdek kadro).
        has_reason |= matches!(r.decision, Decision::NoMaterials | Decision::Idle);
    }
    assert!(has_reason);
}

/// Toprak verimi ham madde maliyetini değiştirir; toplam iş değişmez.
#[test]
fn better_land_needs_fewer_workers_and_makes_cheaper_materials() {
    let mut land = common::land(&equal());
    land[Region::Ege.index()] = 12_500;
    let rules = closed().with_land("grain", land);
    let h = play(&scenario("baseline"), &rules, STEPS);
    check_books(&h);
    let (good, normal) = (Region::Ege, Region::Akdeniz);
    assert!(raw(&h, 1, good).jobs < raw(&h, 1, normal).jobs);
    for month in [1, STEPS as usize] {
        let cost = |region| raw(&h, month, region).unit_cost;
        assert_eq!((cost(good), cost(normal)), (336, 370));
    }
    let jobs = |region| {
        shared(&h, 1, region).other_posts + food(&h, 1, region).jobs + raw(&h, 1, region).jobs
    };
    assert_eq!(jobs(good), jobs(normal));
}
