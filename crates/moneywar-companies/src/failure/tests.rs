use moneywar_society::Region;

use super::loss::{self, Books};
use super::*;
use crate::{CompanyRules, Firm, Holdings, company::Local, firm::Owners};

const N: usize = Region::COUNT;

/// Gıda senaryosunun ilk ayı; bütün tesislerin kârı sıfır, yalnız Marmara'nın ilk
/// tesisi `profit` kadar (kasası 1.000).
fn month(profit: i64) -> ([Local; N], Reports) {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
    let scenario = moneywar_society::Scenario::from_json(include_str!(
        "../../../moneywar-society/scenarios/baseline.json"
    ))
    .unwrap();
    let sim = crate::Simulation::new(&scenario, &rules).unwrap();
    let (next, report) = sim.step(&sim.start()).unwrap();
    let mut reports: Reports = report
        .facilities
        .map(|r| r.into_iter().map(|f| f.company).collect());
    for r in reports.iter_mut().flatten() {
        r.profit = 0;
    }
    let mut locals = next.locals;
    locals[0].facilities[0].company.cash = 1_000;
    reports[0][0].profit = profit;
    reports[0][0].closing_cash = 1_000;
    (locals, reports)
}

/// 40 seviye; ilk tesiste `held` defteri, diğerleri bağımsız.
fn owners(locals: &[Local; N], held: Holdings) -> Owners {
    let mut owners: Owners = locals.each_ref().map(|l| {
        l.facilities()
            .map(|_| Holdings::independent(40).unwrap())
            .collect()
    });
    owners[0][0] = held;
    owners
}

fn firms(funds: &[u64]) -> (Vec<Firm>, Vec<FirmReport>) {
    let report = |fund: u64| FirmReport {
        opening: fund,
        levels: 0,
        type_levels: vec![],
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
        failure: FirmFailure::default(),
        credit: crate::FirmCredit::default(),
    };
    (
        funds.iter().map(|fund| Firm { fund: *fund }).collect(),
        funds.iter().map(|fund| report(*fund)).collect(),
    )
}

/// Paylaşımı yapar ve bağımsız denetimini geçtiğini sınar.
fn shared(before: &Books, owners: &Owners, terms: loss::Terms<'_>) -> Books {
    let after = loss::share(before.clone(), owners, terms).unwrap();
    loss::check((before, &after), owners, terms, 1).unwrap();
    after
}

/// 1.000 kuruşluk zarar: 30 seviyeli firma 750 öder; bağımsızların 250'lik payını
/// tesis kendi kasasından yer (dışarıdan para gelmez). Kurcalanmış kayıt
/// denetimden geçmez.
#[test]
fn a_loss_is_shared_by_levels() {
    let (locals, reports) = month(-1_000);
    let held = Holdings::independent(40).unwrap().transfer(0, 30).unwrap();
    let owners = owners(&locals, held);
    let (funds, books) = firms(&[10_000]);
    let before = (locals, reports, funds, books);
    let terms = (&[false][..], 0, false);
    let after = shared(&before, &owners, terms);
    let entry = after.1[0][0].losses;
    assert_eq!((entry.firms, entry.public, entry.unpaid), (750, 0, 0));
    assert_eq!(after.0[0].facilities[0].company.cash, 1_750);
    assert_eq!(after.1[0][0].closing_cash, 1_750);
    assert_eq!((after.2[0].fund, after.3[0].failure.loss), (9_250, 750));
    let others = after.1.iter().flatten().skip(1);
    assert!(others.clone().all(|r| r.losses.is_empty()));
    let mut forged = after.clone();
    forged.0[0].facilities[0].company.cash += 250;
    forged.1[0][0].closing_cash += 250;
    assert!(loss::check((&before, &forged), &owners, terms, 1).is_err());
    let mut forged = after;
    forged.2[0].fund += 1;
    forged.3[0].closing += 1;
    assert!(loss::check((&before, &forged), &owners, terms, 1).is_err());
}

/// Kâr eden ya da kapanmış tesisin zararı paylaşılmaz; hiçbir şey değişmez.
#[test]
fn profit_or_closed_plant_shares_nothing() {
    let held = Holdings::independent(40).unwrap().transfer(0, 30).unwrap();
    let (locals, reports) = month(1_000);
    let owners = owners(&locals, held);
    let before = (locals, reports, firms(&[10_000]).0, firms(&[10_000]).1);
    let terms = (&[false][..], 0, true);
    assert_eq!(shared(&before, &owners, terms), before);
    let (mut locals, reports) = month(-1_000);
    locals[0].facilities[0].company.capacity = 0;
    let before = (locals, reports, firms(&[10_000]).0, firms(&[10_000]).1);
    assert_eq!(shared(&before, &owners, terms), before);
}

/// Kasası yetmeyen firma bütün kasasını öder. İflas kuralı yokken kalan silinir
/// ve firma yaşar; iflas kuralında batar, borcu tesis başına yazılır.
#[test]
fn a_firm_short_of_money_pays_all_it_has() {
    let (locals, reports) = month(-1_000);
    let held = Holdings::independent(40).unwrap().transfer(0, 30).unwrap();
    let owners = owners(&locals, held);
    let (funds, books) = firms(&[300]);
    let before = (locals, reports, funds, books);
    let after = shared(&before, &owners, (&[false][..], 0, false));
    let f = &after.3[0].failure;
    assert_eq!(
        (f.loss, f.debt, f.bankrupt, f.debts.len()),
        (300, 450, false, 0)
    );
    assert_eq!(after.1[0][0].losses.unpaid, 450);
    assert_eq!(after.0[0].facilities[0].company.cash, 1_000 + 300);
    let after = shared(&before, &owners, (&[false][..], 0, true));
    let f = &after.3[0].failure;
    assert!(f.bankrupt);
    let debt = Debt {
        region: 0,
        plant: 0,
        amount: 450,
    };
    assert_eq!(
        (f.loss, f.debts.clone(), after.2[0].fund),
        (300, vec![debt], 0)
    );
}

/// Yetmeyen kasa alacaklı tesislere borç oranında, aşağı yuvarlanarak dağılır;
/// batan firmanın artan kuruşu sahiplerine gider (tasfiye).
#[test]
fn a_short_fund_is_split_by_debt_and_the_rest_is_liquidated() {
    let (mut locals, mut reports) = month(-1_000);
    let held = Holdings::independent(40).unwrap().transfer(0, 40).unwrap();
    let mut owners = owners(&locals, held.clone());
    owners[1][0] = held;
    reports[1][0].profit = -2_000;
    locals[1].facilities[0].company.cash = 0;
    let (funds, books) = firms(&[1_001]);
    let before = (locals, reports, funds, books);
    let after = shared(&before, &owners, (&[false][..], 0, true));
    let (a, b) = (after.1[0][0].losses.firms, after.1[1][0].losses.firms);
    assert_eq!((a, b), (333, 667));
    let f = &after.3[0].failure;
    assert_eq!((f.loss, f.liquidated, f.debt), (1_000, 1, 2_000));
    assert_eq!((after.3[0].to_owner, after.2[0].fund), (1, 0));
}

/// Kamu payı hazinenin serbest parasından ödenir; yetmezse oranında, hiç yoksa
/// tesis taşır (bağımsızların payını da).
#[test]
fn the_state_pays_its_share_from_free_money() {
    let (locals, reports) = month(-1_000);
    let held = Holdings::independent(30).unwrap().grown_public(10).unwrap();
    let owners = owners(&locals, held);
    let (funds, books) = firms(&[0]);
    let before = (locals, reports, funds, books);
    let public = |free| shared(&before, &owners, (&[false][..], free, true)).1[0][0].losses;
    assert_eq!(public(5_000).public, 250);
    assert_eq!(public(100).public, 100);
    assert_eq!(public(0).public, 0);
    let none = shared(&before, &owners, (&[false][..], 0, true));
    assert_eq!(none.0[0].facilities[0].company.cash, 1_000);
}

/// Hazinenin serbest parası: bütçe tavanı ve kasada kalacak düşülerek.
#[test]
fn free_treasury_never_meets_the_budget() {
    assert_eq!(free_treasury(1_000, (100, 500)), 900);
    assert_eq!(free_treasury(1_000, (800, 500)), 500);
    assert_eq!(free_treasury(400, (100, 500)), 400);
    assert_eq!(free_treasury(0, (0, 0)), 0);
}

/// Kayıtta boş zarar ve iflas yazılmaz (anahtarsız oyunun kaydı aynı kalır).
#[test]
fn empty_records_are_not_written() {
    let json = serde_json::to_value(FirmFailure::default()).unwrap();
    assert_eq!(json, serde_json::json!({}));
    let (_, reports) = month(0);
    let json = serde_json::to_value(&reports[0][0]).unwrap();
    assert!(json.get("losses").is_none());
}
