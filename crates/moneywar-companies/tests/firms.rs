//! Firmalar, yatırım kasası (D0) ve firma parasıyla büyüme (D1). Sınırlar
//! koddan önce `docs/company-rivals-plan.md` dosyasına yazıldı. Sınırlar koddan önce
//! `docs/company-rivals-plan.md` dosyasına yazıldı.

mod common;

use common::{play, rules, scenario};
use moneywar_companies::{FoodRules, History};
use moneywar_society::Region;

const MONTHS: u32 = 300;

fn without_firms() -> FoodRules {
    FoodRules {
        firms: None,
        ..rules()
    }
}

/// Tesisin kimden para beklediği işareti dışında her şey.
fn without_owner(plants: &[moneywar_companies::Plant]) -> serde_json::Value {
    let mut value = serde_json::to_value(plants).unwrap();
    for plant in value.as_array_mut().unwrap() {
        plant["company"].as_object_mut().unwrap().remove("by_firm");
    }
    value
}

/// Firma hesabı dışındaki her şey.
fn same_game(a: &History, b: &History) {
    for (month, (x, y)) in a.reports().iter().zip(b.reports()).enumerate() {
        assert_eq!(x.society, y.society, "ay {}", month + 1);
        assert_eq!(x.plants, y.plants, "ay {}", month + 1);
        assert_eq!(x.raw, y.raw, "ay {}", month + 1);
        assert_eq!(x.regions, y.regions, "ay {}", month + 1);
        assert_eq!(x.routes, y.routes, "ay {}", month + 1);
    }
    for (x, y) in a.worlds().iter().zip(b.worlds()) {
        assert_eq!(x.society(), y.society());
        for region in Region::ALL {
            assert_eq!(
                without_owner(x.plants(region)),
                without_owner(y.plants(region))
            );
            assert_eq!(x.raw_company(region), y.raw_company(region));
            assert_eq!(x.shop(region), y.shop(region));
        }
    }
}

/// Büyümeyen dünyada firmalar oyunu değiştirmez (D0 kabulü 1, D1'den sonra).
#[test]
fn firms_do_not_change_a_world_without_growth() {
    for name in ["baseline", "craft", "crisis"] {
        let s = scenario(name);
        same_game(
            &play(&s, &rules(), MONTHS),
            &play(&s, &without_firms(), MONTHS),
        );
    }
}

/// D0 kabulü (2): kâr payının dörtte üçü kalır, kasa her ay tutar.
#[test]
fn most_of_every_payout_stays_with_the_firm() {
    let history = play(&scenario("baseline"), &rules(), MONTHS);
    assert!(
        play(&scenario("baseline"), &without_firms(), 1)
            .last()
            .firms()
            .is_empty()
    );
    let mut kept = 0;
    for report in history.reports() {
        let plants: u64 = (report.plants.iter().flatten())
            .map(|p| p.company.payout)
            .sum();
        let firms: u64 = report.firms.iter().map(|f| f.payouts).sum();
        assert_eq!(plants, firms, "bütün tesisler firmalarındır");
        for firm in &report.firms {
            assert_eq!(firm.plants, 2);
            let three_quarters = firm.payouts * 3 / 4;
            assert!(firm.kept <= three_quarters && three_quarters <= firm.kept + 2);
            assert_eq!(
                firm.opening + firm.kept + firm.returned,
                firm.invested + firm.excess + firm.closing
            );
            kept += firm.kept;
        }
    }
    let funds: u64 = history.last().firms().iter().map(|f| f.fund).sum();
    let spent: u64 = (history.reports().iter())
        .flat_map(|r| &r.firms)
        .map(|f| f.excess + f.invested)
        .sum();
    let returned: u64 = (history.reports().iter())
        .flat_map(|r| &r.firms)
        .map(|f| f.returned)
        .sum();
    assert!(kept > 0);
    assert_eq!(funds + spent, kept + returned);
}

/// D1: firmanın tesisi yalnız firma parasıyla, firmanın verdiği kadar yapar.
#[test]
fn firm_plants_build_only_with_firm_money() {
    let history = play(&scenario("growing"), &rules(), 500);
    let (mut grants, mut invested, mut projects) = (0, 0, 0);
    for (world, report) in history.worlds().iter().zip(history.reports()) {
        for region in Region::ALL {
            let owners = world.owners(region);
            for (owner, plant) in owners.iter().zip(&report.plants[region.index()]) {
                let c = &plant.company;
                if owner.is_some() {
                    assert!(c.construction == 0 || c.grant > 0, "parasız yapım");
                }
                grants += c.grant + c.returned;
                projects += u32::from(c.grant > 0);
            }
        }
        invested += report.firms.iter().map(|f| f.invested).sum::<u64>();
    }
    // Son ayın onayı gelecek aya kalır.
    let pending: u64 = (history.reports().last().unwrap().firms.iter())
        .map(|f| f.invested)
        .sum();
    assert_eq!(grants, invested - pending);
    assert!(projects > 20, "yapım {projects}");
}

/// D1 kabulü (b): büyüme eski kuralla ±%5 içinde sürer.
#[test]
fn growth_keeps_up_with_the_old_rule() {
    let capacity = |rules: &FoodRules| {
        let history = play(&scenario("growing"), rules, 500);
        (Region::ALL.iter())
            .flat_map(|r| history.last().plants(*r))
            .map(|p| p.company.capacity)
            .sum::<u64>()
    };
    let (new, old) = (capacity(&rules()), capacity(&without_firms()));
    assert!(
        new * 100 >= old * 95 && new * 100 <= old * 105,
        "{new} {old}"
    );
}
