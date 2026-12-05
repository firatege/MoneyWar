//! Devlet (`docs/state-plan.md`), ölçüm aşaması: hazinenin gelir satırları,
//! oyundan dışarı giden kâr payı, okul açığı ve gümrük sinyallerinin kuru sayımı.
//! Kural yoktur; gümrük hiç değişmez.

mod common;

use common::{play, scenario};
use moneywar_companies::{CompanyRules, History, Kind, Outcome};

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../scenarios/country.json")).unwrap()
}

/// Ham petrolün türü (tür numarası 6); `Kind`'ın kurucusu crate'e kapalı.
fn oil(history: &History) -> Kind {
    history.reports()[0].facilities[0][6].kind
}

/// Kural yokken gümrük hiç değişmez; sinyaller yalnız sayılır (`DryRun`).
#[test]
fn without_a_policy_tariffs_never_change() {
    let history = play(&scenario("baseline"), &country(), 60);
    let good = oil(&history);
    let start = history.worlds()[0].import_tariff(good);
    assert!(start.is_some());
    assert!(
        history
            .worlds()
            .iter()
            .all(|w| w.import_tariff(good) == start)
    );
    let reviews: Vec<_> = history
        .reports()
        .iter()
        .flat_map(|r| &r.state.reviews)
        .collect();
    assert!(!reviews.is_empty());
    assert!(
        reviews
            .iter()
            .all(|v| v.outcome == Outcome::DryRun && v.before == v.after)
    );
}

/// Hazinenin her ayı: başı önceki ayın sonu, sonu = başı + gümrük; vergi ve
/// harcama yok. Dışarı giden kâr payları tesis ve firma kayıtlarından.
#[test]
fn the_treasury_is_the_customs_and_the_outflow_is_measured() {
    let history = play(&scenario("together"), &country(), 120);
    let mut opening = 0;
    for (m, r) in history.reports().iter().enumerate() {
        let s = &r.state;
        let customs = r
            .foreign
            .as_ref()
            .map_or(0, |f| f.import_tariffs + f.export_tariffs);
        assert_eq!(s.opening, opening, "ay {}", m + 1);
        assert_eq!((s.dividend_tax, s.spending), (0, 0));
        assert_eq!(s.closing, s.opening + customs);
        assert_eq!(history.worlds()[m + 1].treasury(), s.closing);
        let paid: u64 = r
            .facilities
            .iter()
            .flatten()
            .map(|f| f.company.payout)
            .sum();
        let taken: u64 = r.firms.iter().map(|f| f.payouts).sum();
        let owners: u64 = r.firms.iter().map(|f| f.to_owner).sum();
        assert_eq!((s.independents_out, s.owners_out), (paid - taken, owners));
        opening = s.closing;
    }
    let out: u64 = history
        .reports()
        .iter()
        .map(|r| r.state.independents_out)
        .sum();
    assert!(out > 0);
}
