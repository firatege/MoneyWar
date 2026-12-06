//! Firmaların zararı ve batması (`firms.failure`; `docs/company-rivals-plan.md`,
//! "Firmalar zarar eder ve batar"), ülke senaryosunda. Anahtar gönderilen kurallarda
//! yoksa oyun aynıdır (iz kaydı `company-trace check` ile ayrıca sınanır).

mod common;

use common::{play, scenario};
use moneywar_companies::{
    BankruptcyRules, CompanyRules, FailureRules, FirmReport, FirmRules, History, MonthReport,
};

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../scenarios/country.json")).unwrap()
}

/// Ülke kuralları, zarar paylaşımıyla (ve verilirse iflasla).
fn with_failure(bankruptcy: Option<BankruptcyRules>) -> CompanyRules {
    let rules = country();
    let firms = rules.firms.clone().map(|firms| FirmRules {
        failure: Some(FailureRules { bankruptcy }),
        ..firms
    });
    CompanyRules { firms, ..rules }
}

/// Firma kasasının ayı tutar: `açılış + kalan pay + dönen + kuruluş = çağrı + zarar
/// payı + açık artırma alımı + kurdurma + satın alma + fazla + tasfiye + kapanış`;
/// bir ayın kapanışı sonrakinin açılışıdır.
fn check_firm_books(h: &History) {
    let wide = u128::from;
    let mut last: Option<&[FirmReport]> = None;
    for (m, report) in h.reports().iter().enumerate() {
        for (id, f) in report.firms.iter().enumerate() {
            let x = &f.failure;
            let into = wide(f.opening) + wide(f.kept) + wide(f.returned) + wide(x.founded);
            let out = wide(f.called)
                + wide(x.loss)
                + wide(x.lots_bought)
                + wide(f.invested)
                + wide(f.bought)
                + wide(f.excess)
                + wide(x.liquidated)
                + wide(f.closing);
            assert_eq!(into, out, "ay {} firma {id}", m + 1);
            if let Some(before) = last {
                assert_eq!(before[id].closing, f.opening, "ay {} firma {id}", m + 1);
            }
        }
        last = Some(&report.firms);
    }
}

/// Ayın zarar paylaşımında firmaların ödediği, tesislere girenle; ödenmeyen,
/// firmaların borcuyla aynıdır.
fn check_month(report: &MonthReport) {
    let plants = report
        .facilities
        .iter()
        .flatten()
        .map(|f| &f.company.losses);
    let into: u64 = plants.clone().map(|l| l.firms).sum();
    let unpaid: u64 = plants.map(|l| l.unpaid).sum();
    let paid: u64 = report.firms.iter().map(|f| f.failure.loss).sum();
    let debt: u64 = report.firms.iter().map(|f| f.failure.debt).sum();
    assert_eq!((into, unpaid), (paid, debt));
}

/// Zarar paylaşımı açıkken firmalar zarar payı öder; hesaplar her ay tutar; iflas
/// kuralı yokken kimse batmaz. (`baseline`'da 500 ayda firma seviyesi olan tesis hiç
/// zarar etmiyor; `together`'da ediyor.)
#[test]
fn firms_pay_their_share_of_losses() {
    let h = play(&scenario("together"), &with_failure(None), 500);
    let paid: u64 = (h.reports().iter().flat_map(|r| &r.firms))
        .map(|f| f.failure.loss)
        .sum();
    assert!(paid > 0, "hiç zarar payı ödenmedi");
    let outside: u64 = (h.reports().iter())
        .flat_map(|r| r.facilities.iter().flatten())
        .map(|f| f.company.losses.outside)
        .sum();
    assert!(outside > 0, "bağımsızlar hiç ödemedi");
    for report in h.reports() {
        check_month(report);
        assert!(report.firms.iter().all(|f| !f.failure.bankrupt));
    }
    check_firm_books(&h);
}

/// Anahtar yoksa hiçbir zarar ve iflas kaydı yoktur.
#[test]
fn without_the_key_nothing_is_recorded() {
    let rules = country();
    let firms = rules.firms.clone().map(|firms| FirmRules {
        failure: None,
        ..firms
    });
    let h = play(&scenario("baseline"), &CompanyRules { firms, ..rules }, 60);
    for report in h.reports() {
        assert!(report.firms.iter().all(|f| f.failure.is_empty()));
        let plants = report.facilities.iter().flatten();
        assert!(plants.clone().all(|f| f.company.losses.is_empty()));
        assert_eq!(report.state.firm_outlay, 0);
    }
}

/// İflas kuralı açıkken 500 aylık ülke oyunu, her ayın bağımsız denetimlerinden
/// geçer; hesaplar tutar; yeni firma yalnız batmış yuvaya kurulur; aynı oyun aynı
/// oynanır.
#[test]
fn a_long_game_with_bankruptcy_keeps_its_books() {
    let rules = with_failure(Some(BankruptcyRules {
        floor_bps: 10_000,
        found_wait_months: 12,
    }));
    let h = play(&scenario("baseline"), &rules, 500);
    check_firm_books(&h);
    let mut fell = vec![false; h.reports()[0].firms.len()];
    for report in h.reports() {
        check_month(report);
        for (id, f) in report.firms.iter().enumerate() {
            assert!(f.failure.founded == 0 || fell[id], "batmadan kuruldu");
            if f.failure.founded > 0 {
                fell[id] = false;
            }
            fell[id] |= f.failure.bankrupt;
        }
    }
    let again = play(&scenario("baseline"), &rules, 120);
    assert_eq!(&h.reports()[..120], again.reports());
}
