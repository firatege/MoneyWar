use super::{
    Account, CreditRules, DefaultCause, FirmCredit, Ledger, Loan, first_installment, interest_of,
    line,
    month::{Payer, allot, book, lend, lines, pay_one},
};
use crate::{CompanyRules, Firm, FirmFailure, FirmReport, FirmRules};

fn rules() -> CreditRules {
    CreditRules {
        rate_bps: 875,
        term_months: 96,
        coverage_bps: 15_000,
        income_months: 12,
        missed_months: 3,
        pause_months: 12,
    }
}

fn report(closing: u64, kept: u64) -> FirmReport {
    FirmReport {
        opening: closing,
        levels: 0,
        type_levels: Vec::new(),
        payouts: kept,
        kept,
        costs: 0,
        returned: 0,
        invested: 0,
        projects: 0,
        bought: 0,
        excess: 0,
        called: 0,
        to_owner: 0,
        closing,
        failure: FirmFailure::default(),
        credit: FirmCredit::default(),
    }
}

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../../scenarios/country.json")).unwrap()
}

/// Faiz kalan borç üzerinden: 1.000.000 kuruş, %8,75, 96 ay → ⌈1e6 × 875 × 97 /
/// 240.000⌉ = 353.646.
#[test]
fn interest_is_on_the_falling_balance() {
    assert_eq!(interest_of(1_000_000, &rules()).unwrap(), 353_646);
    assert_eq!(interest_of(0, &rules()).unwrap(), 0);
}

/// Taksitler tam ödenince kredi vadesinde kuruşu kuruşuna `P + I` öder; taksit
/// hiç artmaz.
#[test]
fn a_loan_is_repaid_exactly_in_its_term() {
    for principal in [1, 95, 96, 97, 1_234_567, 98_765_432_101] {
        let mut loan = Loan::new(5, principal, &rules()).unwrap();
        let owed = principal + loan.interest;
        let (mut paid, mut months, mut last) = (0, 0, u64::MAX);
        while !loan.is_paid() {
            let (p, i) = loan.installment();
            assert!(p + i <= last, "taksit arttı");
            last = p + i;
            paid += p + i;
            months += 1;
            loan = loan.after(p, i).unwrap();
        }
        assert_eq!(paid, owed);
        assert!(months <= 96);
    }
}

/// Vadesi geçen kredi kalanın hepsini ister.
#[test]
fn an_overdue_loan_asks_for_everything() {
    let loan = Loan {
        month: 1,
        principal: 500,
        interest: 70,
        months: 0,
    };
    assert_eq!(loan.installment(), (500, 70));
    let last = Loan { months: 1, ..loan };
    assert_eq!(last.installment(), (500, 70));
}

/// Sınır, karşılama kuralının izin verdiği en büyük anaparadır.
#[test]
fn the_line_is_the_largest_covered_principal() {
    let r = rules();
    for (income, payments, coverage) in [
        (100_000, 0, 15_000),
        (100_000, 30_000, 10_000),
        (7, 0, 20_000),
    ] {
        let p = line(income, payments, coverage, &r).unwrap();
        let fits = |p: u64| {
            u128::from(payments + first_installment(p, &r).unwrap()) * u128::from(coverage)
                <= u128::from(income) * 10_000
        };
        assert!(fits(p));
        assert!(!fits(p + 1));
    }
    // Taksitler geliri aşıyorsa hiç.
    assert_eq!(line(100_000, 70_000, 15_000, &r).unwrap(), 0);
}

/// Kasa yetmezse önce en eski kredi, kredide önce faiz ödenir; ödenmeyen kalır.
#[test]
fn a_short_payment_goes_to_the_oldest_loan_interest_first() {
    let old = Loan {
        month: 3,
        principal: 960,
        interest: 96,
        months: 96,
    };
    let new = Loan {
        month: 7,
        principal: 9_600,
        interest: 960,
        months: 96,
    };
    let (left, principal, interest) = allot(&[new, old], 12).unwrap();
    assert_eq!((principal, interest), (10, 2));
    assert_eq!(
        left[0],
        Loan {
            principal: 950,
            interest: 95,
            months: 95,
            ..old
        }
    );
    assert_eq!(
        left[1],
        Loan {
            interest: 959,
            months: 95,
            ..new
        }
    );
}

fn account(loans: Vec<Loan>, missed: u32) -> Account {
    Account {
        loans,
        income: vec![1_000; 12],
        missed,
    }
}

fn payer<'a>(book: &'a FirmReport, account: &'a Account, assets: u64) -> Payer<'a> {
    Payer {
        book,
        account,
        assets,
        dead: false,
    }
}

/// Üçüncü eksik taksitte firma batar: kasası devlete, alacak kalan anapara.
#[test]
fn three_short_payments_in_a_row_bankrupt_the_firm() {
    let loan = Loan {
        month: 1,
        principal: 9_600,
        interest: 960,
        months: 96,
    };
    let book = report(50, 10);
    let (after, acc) = pay_one(&payer(&book, &account(vec![loan], 1), u64::MAX), &rules()).unwrap();
    assert_eq!((after.credit.missed, after.credit.defaulted), (2, None));
    assert_eq!(after.credit.principal + after.credit.interest, 50);
    assert_eq!(after.closing, 0);
    let book = report(30, 10);
    let (after, acc) = pay_one(&payer(&book, &acc, u64::MAX), &rules()).unwrap();
    assert_eq!(after.credit.defaulted, Some(DefaultCause::Missed));
    assert!(after.failure.bankrupt);
    assert!(acc.loans.is_empty());
    // 9.600 − 40 (ilk ay) − 20 (ikinci ay, 10 faizden sonra).
    assert_eq!(after.credit.claim, 9_540);
    assert_eq!((after.credit.seized, after.closing), (0, 0));
}

/// Tam ödenen ay gecikmeyi sıfırlar; borç varlığı aşarsa firma batar.
#[test]
fn a_full_payment_clears_arrears_and_debt_above_assets_bankrupts() {
    let loan = Loan {
        month: 1,
        principal: 9_600,
        interest: 960,
        months: 96,
    };
    let book = report(1_000, 10);
    let (after, _) = pay_one(&payer(&book, &account(vec![loan], 2), u64::MAX), &rules()).unwrap();
    assert_eq!((after.credit.missed, after.closing), (0, 890));
    let (after, _) = pay_one(&payer(&book, &account(vec![loan], 0), 9_000), &rules()).unwrap();
    assert_eq!(after.credit.defaulted, Some(DefaultCause::Insolvent));
    assert_eq!((after.credit.seized, after.failure.liquidated), (890, 0));
    let (after, _) = pay_one(&payer(&book, &account(vec![loan], 0), 9_500), &rules()).unwrap();
    assert_eq!(after.credit.defaulted, None);
}

/// Sınırlar: gecikmeli, batmış ve ölü firma almaz; iflastan sonra 12 ay kimse
/// almaz; toplam hazineyi aşarsa orantılı küçülür.
#[test]
fn lines_respect_arrears_pauses_and_the_treasury() {
    let all = country();
    let r = rules();
    let books = vec![report(0, 0), report(0, 0), report(0, 0)];
    let ledger = Ledger {
        accounts: vec![
            account(Vec::new(), 0),
            account(Vec::new(), 1),
            account(Vec::new(), 0),
        ],
        ..Ledger::default()
    };
    let dead = [false, false, true];
    let free = lines((&ledger, &books, &dead), (&all, &r), (u64::MAX, 50)).unwrap();
    assert!(free[0] > 0);
    assert_eq!(&free[1..], &[0, 0]);
    let tight = lines((&ledger, &books, &dead), (&all, &r), (free[0] / 2, 50)).unwrap();
    assert_eq!(tight[0], free[0] / 2);
    let paused = Ledger {
        last_default: Some(40),
        ..ledger.clone()
    };
    let none = lines((&paused, &books, &dead), (&all, &r), (u64::MAX, 51)).unwrap();
    assert_eq!(none, vec![0, 0, 0]);
    let later = lines((&paused, &books, &dead), (&all, &r), (u64::MAX, 52)).unwrap();
    assert_eq!(later, free);
}

fn firm_rules(reserve_bps: u32) -> FirmRules {
    let firms = country().firms.unwrap();
    let mut plain: crate::CharacterRules = serde_json::from_str(
        r#"{"name": "x", "payback_months": 96, "bad_payback_months": 120,
            "reserve_bps": 0, "goal": "payback"}"#,
    )
    .unwrap();
    plain.reserve_bps = reserve_bps;
    FirmRules {
        characters: Some(vec![plain; 5]),
        ..firms
    }
}

/// İşlerde kasa `max(kasa, yedek) + sınır`; sonra borç yalnız kendi harcanabilir
/// parasını (kasa − yedek) aşan harcamadır, kasa kendi harcadığı kadar azalır.
#[test]
fn only_spending_beyond_own_money_is_borrowed() {
    let rules = firm_rules(10_000);
    let reserve = rules.reserve(0);
    let r = self::rules();
    let fund = reserve + 1_000;
    let firms = vec![Firm { fund }; 5];
    let books = vec![report(fund, 0); 5];
    let lines_given = [5_000, 0, 0, 0, 0];
    let (lent, lent_books) = lend((&firms, &books), &lines_given, &rules).unwrap();
    assert_eq!(lent[0].fund, fund + 5_000);
    assert_eq!(lent_books[0].closing, fund + 5_000);
    let spend = |s: u64| {
        let ends: Vec<FirmReport> = (lent_books.iter().enumerate())
            .map(|(f, b)| FirmReport {
                closing: if f == 0 { b.closing - s } else { b.closing },
                ..b.clone()
            })
            .collect();
        let ledger = Ledger {
            accounts: vec![Account::default(); 5],
            ..Ledger::default()
        };
        book((ledger, &firms), (&lines_given, ends), (&rules, &r), 9).unwrap()
    };
    let (ledger, after, books_after) = spend(600);
    assert_eq!(
        (after[0].fund, books_after[0].credit.borrowed),
        (fund - 600, 0)
    );
    assert!(ledger.accounts[0].loans.is_empty());
    let (ledger, after, books_after) = spend(4_000);
    assert_eq!(
        (after[0].fund, books_after[0].credit.borrowed),
        (reserve, 3_000)
    );
    assert_eq!(ledger.accounts[0].loans[0].principal, 3_000);
    assert_eq!(ledger.lent, 3_000);
    assert_eq!(books_after[0].credit.outstanding, 3_000);
    // Kasa yedeğin altındayken borç yalnız harcama kadar; yedek doldurulmaz.
    let poor = vec![Firm { fund: 10 }; 5];
    let (lent, lent_books) = lend((&poor, &vec![report(10, 0); 5]), &lines_given, &rules).unwrap();
    assert_eq!(lent[0].fund, reserve + 5_000);
    let ends: Vec<FirmReport> = lent_books
        .iter()
        .map(|b| FirmReport {
            closing: b.closing - 2_000 * u64::from(b.closing > 10),
            ..b.clone()
        })
        .collect();
    let ledger = Ledger {
        accounts: vec![Account::default(); 5],
        ..Ledger::default()
    };
    let (_, after, books_after) =
        book((ledger, &poor), (&lines_given, ends), (&rules, &r), 9).unwrap();
    assert_eq!((after[0].fund, books_after[0].credit.borrowed), (10, 2_000));
}

/// Denetim, sınırı aşan borcu ve tutmayan kasayı yakalar.
#[test]
fn the_check_catches_broken_books() {
    let r = rules();
    let was = Ledger {
        accounts: vec![Account::default()],
        ..Ledger::default()
    };
    let mut now = was.clone();
    now.accounts[0].income = vec![0];
    let fine = report(100, 0);
    let ok = super::check::check(
        (&was, &now),
        (&[100], std::slice::from_ref(&fine)),
        (&r, &[15_000]),
        (0, 3),
    );
    assert!(ok.is_ok());
    let free_money = FirmReport {
        closing: 101,
        ..fine.clone()
    };
    let bad = super::check::check(
        (&was, &now),
        (&[100], &[free_money]),
        (&r, &[15_000]),
        (0, 3),
    );
    assert!(bad.is_err());
    let unbacked = FirmReport {
        credit: FirmCredit {
            line: 10,
            borrowed: 10,
            ..FirmCredit::default()
        },
        closing: 110,
        ..fine
    };
    let bad = super::check::check((&was, &now), (&[100], &[unbacked]), (&r, &[15_000]), (5, 3));
    assert!(bad.is_err());
}

/// Kredi iflas kuralı ister; karşılama 1–10×.
#[test]
fn credit_needs_bankruptcy_and_sane_numbers() {
    let mut all = country();
    let good = rules();
    all.firms.as_mut().unwrap().credit = Some(good);
    assert!(super::validate(&all).is_ok());
    all.firms.as_mut().unwrap().credit = Some(CreditRules {
        coverage_bps: 0,
        ..good
    });
    assert!(super::validate(&all).is_err());
    all.firms.as_mut().unwrap().credit = Some(CreditRules {
        term_months: 0,
        ..good
    });
    assert!(super::validate(&all).is_err());
    all.firms.as_mut().unwrap().credit = Some(good);
    all.firms.as_mut().unwrap().failure = None;
    assert!(super::validate(&all).is_err());
}
