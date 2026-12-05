use super::*;
use crate::{CompanyRules, Simulation, firm::facility_reports, state::SchoolReport};

const COUNTRY: &str = include_str!("../../../scenarios/country.json");

/// Ülkenin ilk ayının tesis kayıtları (gerçek kâr payları).
fn plants() -> [Vec<CompanyReport>; N] {
    let json = include_str!("../../../../moneywar-society/scenarios/baseline.json");
    let scenario = moneywar_society::Scenario::from_json(json).unwrap();
    let rules = CompanyRules::from_json(COUNTRY).unwrap();
    let sim = Simulation::new(&scenario, &rules).unwrap();
    let (_, report) = sim.step(&sim.start()).unwrap();
    facility_reports(&report.facilities)
}

/// Bölgenin payı, özel kâr payıyla orantılı ve aşağı yuvarlanmış; artan kuruş
/// hesapta kalır, para yoktan çıkmaz.
#[test]
fn owner_money_follows_the_private_payouts_and_nothing_is_created() {
    let plants = plants();
    let w = weights(&plants).unwrap();
    let all: u64 = w.iter().sum();
    assert!(all > 0, "ilk ayda kâr payı ödenir");
    let (report, shares) = share(7, 1_000_003, &plants).unwrap();
    for (s, w) in shares.iter().zip(w) {
        let expected = u128::from(1_000_010_u64) * u128::from(w) / u128::from(all);
        assert_eq!(u128::from(*s), expected);
    }
    assert_eq!(report.given, shares.iter().sum::<u64>());
    assert_eq!(report.given + report.closing, 7 + 1_000_003);
    assert!(report.closing < 7, "yalnız yuvarlama kalır");
}

/// Kâr payı ödenmeyen ayda hiçbir bölgeye yazılmaz, hepsi hesapta kalır.
#[test]
fn without_payouts_the_money_waits() {
    let empty: [Vec<CompanyReport>; N] = std::array::from_fn(|_| Vec::new());
    let (report, shares) = share(50, 25, &empty).unwrap();
    assert_eq!(shares, [0; N]);
    assert_eq!((report.given, report.closing), (0, 75));
}

/// Defter: payı kurcalanmış bölge, gelirin dışarı gidenden farklı olması ve
/// kuralsız kayıtta bölgeye yazılan para yakalanır.
#[test]
fn the_books_catch_a_wrong_owner_share() {
    let plants = plants();
    let (report, shares) = share(0, 9_000, &plants).unwrap();
    let schools: [SchoolReport; N] = std::array::from_fn(|i| SchoolReport {
        owners: shares[i],
        owed: i64::try_from(shares[i]).unwrap(),
        ..SchoolReport::default()
    });
    let paid: u64 = plants.iter().flatten().map(|c| c.payout).sum();
    let good = crate::StateReport {
        independents_out: paid,
        dividend_tax: paid - 9_000,
        opening: 0,
        closing: paid - 9_000,
        schools,
        owner_income: Some(report),
        ..crate::StateReport::default()
    };
    let check = |r: &crate::StateReport| crate::books::check_owner_income(r, &plants);
    assert!(check(&good), "doğru kayıt");
    let mut moved = good.clone();
    let a = shares.iter().position(|s| *s > 1).unwrap();
    let b = (a + 1) % N;
    moved.schools[a].owners -= 1;
    moved.schools[b].owners += 1;
    assert!(!check(&moved));
    let mut richer = good.clone();
    richer.owner_income = Some(OwnerReport {
        income: 9_001,
        ..report
    });
    assert!(!check(&richer));
    let mut ruleless = good;
    ruleless.owner_income = None;
    assert!(!check(&ruleless));
}
