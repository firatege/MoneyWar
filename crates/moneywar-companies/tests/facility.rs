//! Bölge başına tek gıda tesisi: seviyeli tesise geçişin 1. ve 3. adımı
//! (`docs/company-rivals-plan.md`, "Seviyeli tek tesis"). Gönderilen kurallar
//! firmasız ve her bölgede bütün talebe yeten tek tesisle oynanır; tesis tam
//! seviyelerle büyür ve küçülür. Ekonominin güvenceleri `tests/economy.rs` ile aynı sınırlarla
//! denetlenir; tek tesiste tutmayan güvence gevşetilmez, ölçülen sayıyla
//! `ignore` edilir.

mod common;
use common::Shipped;

use common::guarantees::{check_calm, check_prices, check_society};
use common::{
    ALL_SCENARIOS, SETTLED, STEPS, check_books, check_never_stopped, check_stock, play, rules,
    scenario,
};
use moneywar_companies::CompanyRules;
use moneywar_society::Region;

const SCENARIOS: [&str; 2] = ["baseline", "together"];

/// Gönderilen kurallar (bölge başına tek tesis), firmasız.
fn one() -> CompanyRules {
    CompanyRules {
        firms: None,
        ..rules()
    }
}

#[test]
fn one_facility_keeps_the_books_in_every_scenario() {
    for name in ALL_SCENARIOS {
        let h = play(&scenario(name), &one(), STEPS);
        check_books(&h);
        let counts = h
            .worlds()
            .iter()
            .flat_map(|w| Region::ALL.map(|r| w.food_plants(r).len()));
        assert!(counts.into_iter().all(|n| n == 1), "{name}: tek tesis");
    }
}

#[test]
fn one_facility_keeps_food_available_without_new_owners() {
    for name in SCENARIOS {
        let h = play(&scenario(name), &one(), STEPS);
        check_stock(name, &h, SETTLED);
        check_never_stopped(name, &h);
    }
}

#[test]
fn one_facility_leaves_society_no_worse_than_supplied_food() {
    for name in SCENARIOS {
        check_society(name, &scenario(name), &one());
    }
}

#[test]
fn one_facility_keeps_prices_near_cost_and_moving_slowly() {
    for name in ["baseline", "together", "aging"] {
        check_prices(name, &play(&scenario(name), &one(), STEPS));
    }
}

#[test]
fn one_facility_staffs_calmly_and_waves_do_not_grow() {
    for name in SCENARIOS {
        check_calm(name, &play(&scenario(name), &one(), STEPS));
    }
}

/// Üçüncü adım: başlangıçta ~40 seviye; büyüme bir adımlık tam seviye
/// (`max(1, ⌊L × 500 / 10.000⌋)`), küçülme en çok bir adım. Defter her ay tesisin
/// seviye sayısını izler (`check_books`). Küçülen tek tesis yaşlanan dünyadadır ve
/// maaş indirimini geri alma kuralıyla (E) küçülmesi 596. aya düşer (öncesinde
/// 493. ay); bu yüzden `aging` 600 ay oynanır.
#[test]
fn one_facility_grows_and_shrinks_in_whole_levels() {
    let (mut grown, mut shrunk) = (0, 0);
    for name in ALL_SCENARIOS {
        let months = if name == "aging" { STEPS + 100 } else { STEPS };
        let h = play(&scenario(name), &one(), months);
        for region in Region::ALL {
            let start = h.first().food_plant(region).company.levels().unwrap();
            assert!(
                (37..=43).contains(&start),
                "{name} {}: {start}",
                region.name()
            );
        }
        for (old, new) in h.worlds().iter().zip(&h.worlds()[1..]) {
            for region in Region::ALL {
                let (a, b) = (
                    &old.food_plant(region).company,
                    &new.food_plant(region).company,
                );
                let (before, after) = (a.levels().unwrap(), b.levels().unwrap());
                let step = (before * 500 / 10_000).max(1);
                assert_eq!(a.level_places, b.level_places, "{name}: seviye boyu sabit");
                assert_eq!(
                    u64::from(new.food_ledgers(region)[0].total()),
                    after,
                    "{name}"
                );
                if after > before {
                    assert_eq!(after - before, step, "{name}: büyüme adımı");
                    grown += 1;
                } else if after < before {
                    assert!(before - after <= step, "{name}: küçülme adımı");
                    shrunk += 1;
                }
            }
        }
    }
    assert!(grown > 0 && shrunk > 0, "büyüme {grown}, küçülme {shrunk}");
}

/// Ham madde tesisi de seviyelidir: başlangıçta ~40 seviye (seviye boyu
/// başlangıç kapasitesinin %2,5'i), büyüme bir tam seviye adımı, küçülme en çok
/// bir adım; defteri her ay seviye sayısını izler ve başta bütünüyle bağımsızdır.
#[test]
fn the_raw_facility_grows_and_shrinks_in_whole_levels() {
    let (mut grown, mut shrunk) = (0, 0);
    for name in ALL_SCENARIOS {
        let h = play(&scenario(name), &one(), STEPS);
        for region in Region::ALL {
            let start = h.first().raw_plant(region).company.levels().unwrap();
            assert!(
                (37..=43).contains(&start),
                "{name} {}: {start}",
                region.name()
            );
            assert!(h.first().raw_ledger(region).is_independent());
        }
        for (old, new) in h.worlds().iter().zip(&h.worlds()[1..]) {
            for region in Region::ALL {
                let (a, b) = (
                    &old.raw_plant(region).company,
                    &new.raw_plant(region).company,
                );
                let (before, after) = (a.levels().unwrap(), b.levels().unwrap());
                let step = (before * 500 / 10_000).max(1);
                assert_eq!(a.level_places, b.level_places, "{name}: seviye boyu sabit");
                assert_eq!(u64::from(new.raw_ledger(region).total()), after, "{name}");
                if after > before {
                    assert_eq!(after - before, step, "{name}: büyüme adımı");
                    grown += 1;
                } else if after < before {
                    assert!(before - after <= step, "{name}: küçülme adımı");
                    shrunk += 1;
                }
            }
        }
    }
    assert!(grown > 0 && shrunk > 0, "büyüme {grown}, küçülme {shrunk}");
}
