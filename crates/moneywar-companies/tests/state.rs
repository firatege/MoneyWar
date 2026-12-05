//! Devlet (`docs/state-plan.md`): kâr payı vergisi.
//!
//! - Vergi yalnız oyundan çıkan paradan alınır: aynı oyun vergili ve vergisiz,
//!   hazine ve dışarı giden tutar dışında bayt bayt aynıdır.
//! - Hazine her ay: sonu = başı + gümrük + vergi − harcama; hiç eksiye düşmez.

mod common;

use common::{play, scenario};
use moneywar_companies::{
    CompanyRules, EventKind, History, Kind, Outcome, events, trace::trace_game,
};
use serde_json::{Value, json};

const COUNTRY: &str = include_str!("../scenarios/country.json");

/// Ham petrolün türü (tür numarası 6); `Kind`'ın kurucusu crate'e kapalı.
fn oil(history: &History) -> Kind {
    history.reports()[0].facilities[0][6].kind
}

/// Ülke kuralları, `state` anahtarı verilen değerle (ya da hiç yok).
fn country(state: Option<Value>) -> CompanyRules {
    let mut json: Value = serde_json::from_str(COUNTRY).unwrap();
    let object = json.as_object_mut().unwrap();
    object.remove("state");
    if let Some(state) = state {
        object.insert("state".to_owned(), state);
    }
    CompanyRules::from_json(&json.to_string()).unwrap()
}

/// Bir değerin JSON'u, verilen yollar silinmiş olarak.
fn without(value: &impl serde::Serialize, paths: &[&[&str]]) -> Value {
    let mut json = serde_json::to_value(value).unwrap();
    for path in paths {
        let (last, parents) = path.split_last().unwrap();
        let mut at = &mut json;
        for key in parents {
            at = &mut at[*key];
        }
        if let Some(object) = at.as_object_mut() {
            object.remove(*last);
        }
    }
    json
}

/// Vergi bütün izi değiştirmez: tesisler, firmalar, toplum, fiyatlar ve dış
/// ticaret aynıdır; yalnız hazine (`treasury` satırı) büyür ve kaydın hazine ve
/// vergi alanları değişir. Hazinenin farkı vergilerin toplamıdır.
#[test]
fn the_dividend_tax_changes_only_the_treasury() {
    const MONTHS: u32 = 120;
    for name in ["baseline", "together"] {
        let world = scenario(name);
        for firms in [true, false] {
            let pick = |rules: CompanyRules| {
                if firms {
                    rules
                } else {
                    common::firm_less(rules)
                }
            };
            let plain = pick(country(None));
            let taxed = pick(country(Some(json!({ "taxes": { "dividend_bps": 1000 } }))));
            let before = trace_game(&world, &plain, MONTHS, true).unwrap();
            let after = trace_game(&world, &taxed, MONTHS, true).unwrap();
            let (before, after) = (before.text().unwrap(), after.text().unwrap());
            let keep = |line: &&str| !line.starts_with("treasury ");
            assert!(
                before.lines().filter(keep).eq(after.lines().filter(keep)),
                "{name}"
            );
            assert_ne!(before, after, "{name}: vergi hazineye girmedi");
            let (x, y) = (play(&world, &plain, MONTHS), play(&world, &taxed, MONTHS));
            let moved: &[&[&str]] = &[
                &["state", "dividend_tax"],
                &["state", "opening"],
                &["state", "closing"],
                &["foreign", "treasury"],
            ];
            for (p, q) in x.reports().iter().zip(y.reports()) {
                assert_eq!(without(p, moved), without(q, moved));
            }
            for (p, q) in x.worlds().iter().zip(y.worlds()) {
                assert_eq!(without(p, &[&["treasury"]]), without(q, &[&["treasury"]]));
            }
            let taxes: u64 = y.reports().iter().map(|r| r.state.dividend_tax).sum();
            assert!(taxes > 0);
            assert_eq!(y.last().treasury(), x.last().treasury() + taxes);
        }
    }
}

/// Hazinenin her ayı: başı önceki ayın sonu; sonu = başı + gümrük + vergi;
/// vergi dışarı giden iki akışın %10'u (aşağı yuvarlanmış); harcama yok.
#[test]
fn the_treasury_books_hold_every_month() {
    let rules = country(Some(json!({ "taxes": { "dividend_bps": 1000 } })));
    let history = play(&scenario("together"), &rules, 120);
    let mut opening = 0;
    for (m, r) in history.reports().iter().enumerate() {
        let s = &r.state;
        let customs = r
            .foreign
            .as_ref()
            .map_or(0, |f| f.import_tariffs + f.export_tariffs);
        assert_eq!(s.opening, opening, "ay {}", m + 1);
        assert_eq!(s.import_tariffs + s.export_tariffs, customs);
        assert_eq!(s.dividend_tax, s.independents_out / 10 + s.owners_out / 10);
        assert_eq!(
            (s.spending, s.closing),
            (0, s.opening + customs + s.dividend_tax)
        );
        assert_eq!(history.worlds()[m + 1].treasury(), s.closing);
        assert_eq!(r.foreign.as_ref().map(|f| f.treasury), Some(s.closing));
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
    let taxed: Vec<_> = (history.reports().iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::DividendTax)
        .collect();
    assert!(!taxed.is_empty());
}

/// Kural yokken gümrük hiç değişmez; sinyaller yalnız sayılır (`DryRun`).
#[test]
fn without_a_policy_tariffs_never_change() {
    let history = play(&scenario("baseline"), &country(None), 60);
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
