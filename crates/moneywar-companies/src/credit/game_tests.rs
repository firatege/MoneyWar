//! Kredinin oyundaki yolu: beş karakter ve krediyle ülke oyunu. Borçlanan
//! firmanın geliri kesilince (aynı dünyayla, firmalara kâr payı bırakmayan
//! kurallarla sürer) taksitler ödenmez, firma batar, seviyeleri satılır, alacak
//! açık artırmadan karşılanır, bekleme sonunda yuvasına yeni firma kurulur.

use moneywar_society::Scenario;

use super::{CreditRules, DefaultCause};
use crate::{CompanyRules, EventKind, FirmRules, MonthReport, Simulation, World, events};

const CREDIT: CreditRules = CreditRules {
    rate_bps: 875,
    term_months: 96,
    coverage_bps: 15_000,
    income_months: 12,
    missed_months: 3,
    pause_months: 12,
};

const FIVE: &str = r#"[
  {"name": "atılgan", "payback_months": 144, "bad_payback_months": 180,
   "reserve_bps": 0, "goal": "gain", "prefer": {"deal": "build"}, "coverage_bps": 10000},
  {"name": "temkinli", "payback_months": 64, "bad_payback_months": 80,
   "reserve_bps": 5000, "goal": "payback", "prefer": {"deal": "buy"}, "coverage_bps": 20000},
  {"name": "tarım-gıda uzmanı", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 2500, "goal": "payback",
   "prefer": {"facilities": ["grain_farm", "orchard", "cotton_farm", "food_plant"]}},
  {"name": "Marmaralı", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 2500, "goal": "payback", "prefer": {"regions": ["marmara"]}},
  {"name": "genelci", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 0, "goal": "payback"}
]"#;

fn scenario() -> Scenario {
    Scenario::from_json(include_str!(
        "../../../moneywar-society/scenarios/baseline.json"
    ))
    .unwrap()
}

/// Ülke kuralları, beş karakter ve kredi; `keep_bps` firmanın kâr payından
/// kasasında kalan.
fn rules(keep_bps: u32) -> CompanyRules {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/country.json")).unwrap();
    let firms = rules.firms.clone().map(|f| FirmRules {
        characters: Some(serde_json::from_str(FIVE).unwrap()),
        credit: Some(CREDIT),
        keep_bps,
        ..f
    });
    CompanyRules { firms, ..rules }
}

fn play(sim: &Simulation, world: World, months: u32) -> (World, Vec<MonthReport>) {
    let mut world = world;
    let mut reports = Vec::new();
    for _ in 0..months {
        let (next, report) = sim.step(&world).unwrap();
        world = next;
        reports.push(report);
    }
    (world, reports)
}

/// 500 ay: her ayın denetimi geçer; aynı kural aynı oyunu verir; birikimli
/// verilen − ödenen anapara − batışta alacak = kalan; borç alan firma var.
#[test]
fn a_credit_game_keeps_its_books_for_500_months() {
    let sim = Simulation::new(&scenario(), &rules(7_500)).unwrap();
    let (end, reports) = play(&sim, sim.start(), 500);
    let (again, twice) = play(&sim, sim.start(), 500);
    assert_eq!(
        serde_json::to_string(&reports).unwrap(),
        serde_json::to_string(&twice).unwrap()
    );
    assert_eq!(end, again);
    let total = |of: fn(&crate::FirmCredit) -> u64| -> u128 {
        (reports.iter().flat_map(|r| &r.firms))
            .map(|f| u128::from(of(&f.credit)))
            .sum()
    };
    let lent = total(|c| c.borrowed);
    let left: u128 = (reports[499].firms.iter())
        .map(|f| u128::from(f.credit.outstanding))
        .sum();
    assert!(lent > 0);
    assert_eq!(lent, total(|c| c.principal) + total(|c| c.claim) + left);
    assert_eq!(end.credit.lent, u64::try_from(lent).unwrap());
    let into: u128 = reports
        .iter()
        .map(|r| u128::from(r.state.firm_income))
        .sum();
    let paid_in = total(|c| c.principal) + total(|c| c.interest) + total(|c| c.seized);
    assert_eq!(into, paid_in + total(|c| c.recovered));
}

/// Geliri kesilen borçlu firma: taksitler üst üste ödenmez, üçüncüde batar,
/// aynı ay seviyeleri satılır ve alacak önce tesis borcundan sonra açık
/// artırmadan karşılanır; 12 ay sonra yuvasına yeni firma kurulur.
#[test]
fn a_borrower_whose_income_stops_defaults_and_is_replaced() {
    let sim = Simulation::new(&scenario(), &rules(7_500)).unwrap();
    let (world, reports) = play(&sim, sim.start(), 120);
    let borrower = (0..5)
        .max_by_key(|f| (reports[119].firms[*f].credit.outstanding, *f))
        .unwrap();
    assert!(reports[119].firms[borrower].credit.outstanding > 0);
    let dry = Simulation::new(&scenario(), &rules(0)).unwrap();
    let (_, after) = play(&dry, world, 40);
    let fell = (after.iter())
        .position(|r| r.firms[borrower].credit.defaulted.is_some())
        .expect("borçlu firma batmadı");
    let r = &after[fell];
    let f = &r.firms[borrower];
    assert!(f.failure.bankrupt);
    assert!(matches!(
        f.credit.defaulted,
        Some(DefaultCause::Missed | DefaultCause::Insolvent)
    ));
    assert!(f.credit.claim > 0);
    assert_eq!(
        f.credit.claim,
        f.credit.seized + f.credit.recovered + f.credit.written_off
    );
    assert!(!f.failure.lots.is_empty(), "seviyeleri satılmadı");
    assert!(
        f.credit.recovered > 0,
        "açık artırmadan alacağa para gelmedi"
    );
    let kinds: Vec<EventKind> = events(after.get(fell.wrapping_sub(1)), r)
        .unwrap()
        .iter()
        .map(|e| e.kind)
        .collect();
    assert!(kinds.contains(&EventKind::FirmDefault));
    let missed = (after[..fell].iter())
        .filter(|r| r.firms[borrower].credit.missed > 0)
        .count();
    if f.credit.defaulted == Some(DefaultCause::Missed) {
        assert!(missed >= 2);
    }
    assert_eq!(
        after[fell + 1].firms[borrower].credit,
        crate::FirmCredit::default()
    );
    let founded = (after.iter()).position(|r| r.firms[borrower].failure.founded > 0);
    assert!(
        founded.is_some_and(|m| m >= fell + 12),
        "{founded:?} {fell}"
    );
}
