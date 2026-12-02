//! Firmalar ve yatırım kasası (D0); payın dörtte üçü kasada kalır. Sınırlar koddan önce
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
            assert_eq!(x.plants(region), y.plants(region));
            assert_eq!(x.raw_company(region), y.raw_company(region));
            assert_eq!(x.shop(region), y.shop(region));
        }
    }
}

/// D0 kabulü (1): firmalar oyunu değiştirmez.
#[test]
fn firms_do_not_change_the_game() {
    for name in ["baseline", "together", "crisis"] {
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
            assert_eq!(firm.opening + firm.kept, firm.excess + firm.closing);
            kept += firm.kept;
        }
    }
    let funds: u64 = history.last().firms().iter().map(|f| f.fund).sum();
    let excess: u64 = (history.reports().iter())
        .flat_map(|r| &r.firms)
        .map(|f| f.excess)
        .sum();
    assert!(kept > 0);
    assert_eq!(funds + excess, kept);
}
