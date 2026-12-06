use super::*;
use crate::{Holdings, pricing::MarketPriceRules};

const MARKET: MarketPriceRules = MarketPriceRules {
    price_follow_bps: 2_500,
    market_low_bps: 2_500,
    market_high_bps: 17_500,
};

fn rules(market: bool) -> CompanyRules {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
    CompanyRules {
        market_price: market.then_some(MARKET),
        ..rules
    }
}

/// Gıda senaryosunun ilk ayı: bölgeler, kayıtlar ve firmasız defterler.
fn month() -> ([Local; N], Reports) {
    let sim = crate::Simulation::new(
        &moneywar_society::Scenario::from_json(include_str!(
            "../../../moneywar-society/scenarios/baseline.json"
        ))
        .unwrap(),
        &rules(false),
    )
    .unwrap();
    let (next, report) = sim.step(&sim.start()).unwrap();
    let reports = report
        .facilities
        .map(|r| r.into_iter().map(|f| f.company).collect());
    (next.locals, reports)
}

/// Kasası 1.000 kuruşa inmiş, kasa sınırında, zarar etmeyen ve fiyatı maliyetini
/// karşılayan tesis (Marmara'nın ilk tesisi).
fn stuck() -> ([Local; N], Reports) {
    let (mut locals, mut reports) = month();
    let (plant, report) = (&mut locals[0].facilities[0].company, &mut reports[0][0]);
    plant.cash = 1_000;
    *report = CompanyReport {
        decision: Decision::CashLimit,
        profit: 0,
        unit_cost: 500,
        next_price: 500,
        needed_jobs: 10,
        wage: 9_000,
        closing_cash: 1_000,
        ..report.clone()
    };
    (locals, reports)
}

/// 40 seviye: 30'u firma 0'ın, 10'u bağımsız; diğer tesisler bağımsız.
fn owners(locals: &[Local; N]) -> Owners {
    let mut owners: Owners = locals.each_ref().map(|l| {
        l.facilities()
            .map(|_| Holdings::independent(40).unwrap())
            .collect()
    });
    owners[0][0] = Holdings::independent(40).unwrap().transfer(0, 30).unwrap();
    owners
}

fn firm(fund: u64) -> (Vec<Firm>, Vec<FirmReport>) {
    let report = FirmReport {
        opening: fund,
        levels: 30,
        type_levels: vec![30],
        payouts: 0,
        kept: 0,
        costs: 0,
        returned: 0,
        invested: 0,
        projects: 0,
        bought: 0,
        excess: 0,
        called: 0,
        to_owner: 0,
        closing: fund,
        failure: crate::FirmFailure::default(),
        credit: crate::FirmCredit::default(),
    };
    (vec![Firm { fund }], vec![report])
}

/// Çağrı: talebin istediği işlerin `start_cash_months` (3) aylık maaşının
/// kasadan eksiği; kural yoksa, zararda ya da fiyat maliyetin altındaysa hiç.
#[test]
fn a_stuck_plant_calls_for_its_opening_cash() {
    let (locals, reports) = stuck();
    let at = |rules: &CompanyRules, report: &CompanyReport| {
        call(&locals[0].facilities[0].company, report, rules).unwrap()
    };
    let r = &reports[0][0];
    assert_eq!(at(&rules(true), r), 10 * 9_000 * 3 - 1_000);
    assert_eq!(at(&rules(false), r), 0);
    let losing = CompanyReport {
        profit: -1,
        ..r.clone()
    };
    assert_eq!(at(&rules(true), &losing), 0);
    let cheap = CompanyReport {
        next_price: 499,
        ..r.clone()
    };
    assert_eq!(at(&rules(true), &cheap), 0);
    let steady = CompanyReport {
        decision: Decision::Steady,
        ..r.clone()
    };
    assert_eq!(at(&rules(true), &steady), 0);
}

/// Firma payını kasası yetiyorsa öder; bağımsız pay dışarıdan gelir. Kasası
/// yetmeyen firma hiç ödemez. Hesap denetimi geçer; kurcalanmış kayıt geçmez.
#[test]
fn owners_answer_by_their_levels() {
    let (locals, reports) = stuck();
    let owners = owners(&locals);
    let rules = rules(true);
    let calls = calls(&locals, &reports, &rules).unwrap();
    let want = 269_000;
    assert_eq!(calls[0][0], want);
    assert_eq!(calls.iter().flatten().filter(|c| **c > 0).count(), 1);
    let run = |fund| {
        let (firms, books) = firm(fund);
        let (new_firms, new_books, answers) =
            answer((firms.clone(), books.clone()), &owners, &calls).unwrap();
        let (new_locals, new_reports) = apply(locals.clone(), reports.clone(), &answers).unwrap();
        let before = (&locals, &reports, firms.as_slice(), books.as_slice());
        let after = (
            &new_locals,
            &new_reports,
            new_firms.as_slice(),
            new_books.as_slice(),
        );
        assert!(check((before, after), &owners, &rules, 1).is_ok());
        let mut forged = new_reports.clone();
        forged[0][0].capital += 1;
        let after = (
            &new_locals,
            &forged,
            new_firms.as_slice(),
            new_books.as_slice(),
        );
        assert!(check((before, after), &owners, &rules, 1).is_err());
        (
            answers[0][0],
            new_books[0].called,
            new_locals[0].facilities[0].company.cash,
        )
    };
    let firm_part = want * 30 / 40;
    let outside = want - firm_part;
    assert_eq!(
        run(firm_part),
        (
            Answer {
                firms: firm_part,
                outside
            },
            firm_part,
            1_000 + want
        )
    );
    assert_eq!(
        run(firm_part - 1),
        (Answer { firms: 0, outside }, 0, 1_000 + outside)
    );
}

/// Kural yokken (ya da hiç çağrı yokken) hiçbir şey değişmez.
#[test]
fn without_calls_nothing_changes() {
    let (locals, reports) = stuck();
    let owners = owners(&locals);
    let calls = calls(&locals, &reports, &rules(false)).unwrap();
    let (firms, books) = firm(1_000_000);
    let (new_firms, new_books, answers) =
        answer((firms.clone(), books.clone()), &owners, &calls).unwrap();
    assert_eq!((new_firms, new_books), (firms, books));
    let (new_locals, new_reports) = apply(locals.clone(), reports.clone(), &answers).unwrap();
    assert_eq!((new_locals, new_reports), (locals, reports));
}
