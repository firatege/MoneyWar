//! Kamu tesisleri (`docs/state-plan.md` §3.3 ve §6.9, aşama 5).
//!
//! - Kural yokken ya da yatırım yapmazken oyun, devletin kaydı dışında aynıdır.
//! - Devlet havuzdan, kasada kalacak paranın altına inmeden, en çok 60 ayda bir
//!   ve aynı anda en çok 3 tesiste yatırım yapar; yeni seviyeler kamunundur.
//! - Kamu kâr payı hazineye girer; olaylar kaydedilir.

mod common;

use common::{play, scenario};
use moneywar_companies::{CompanyRules, EventKind, History, events};
use moneywar_society::Region;
use serde_json::{Value, json};

const COUNTRY: &str = include_str!("../scenarios/country.json");

fn rule(max: u32) -> Value {
    json!({ "max": max, "every_months": 60, "scarce_months": 12,
            "sell_after_profit_months": 24, "sell_every_months": 12 })
}

/// Ülke kuralları, kamu tesisi kuralı verilen değerle (ya da hiç yok).
fn country(public: Option<Value>) -> CompanyRules {
    let mut json: Value = serde_json::from_str(COUNTRY).unwrap();
    let state = json["state"].as_object_mut().unwrap();
    state.remove("public_plants");
    if let Some(public) = public {
        state.insert("public_plants".to_owned(), public);
    }
    CompanyRules::from_json(&json.to_string()).unwrap()
}

/// Ayın kaydı, devletin kamu tesisi kaydı çıkarılmış.
fn without_public(history: &History) -> Vec<Value> {
    (history.reports().iter())
        .map(|r| {
            let mut v = serde_json::to_value(r).unwrap();
            v["state"].as_object_mut().unwrap().remove("public");
            v
        })
        .collect()
}

#[test]
fn an_unused_rule_changes_nothing_but_the_state_record() {
    let s = scenario("baseline");
    let absent = play(&s, &country(None), 120);
    let idle = play(&s, &country(Some(rule(0))), 120);
    assert_eq!(without_public(&absent), without_public(&idle));
    assert!(absent.reports().iter().all(|r| r.state.public.is_none()));
    let built = idle
        .reports()
        .iter()
        .filter_map(|r| r.state.public.as_ref());
    assert!(built.clone().count() == 120 && built.clone().all(|p| p.build.is_none()));
}

/// Aynı kurallar maliyet-artı fiyatla (pazar fiyatı ve ücret tepkisi yok).
fn cost_plus(rules: CompanyRules) -> CompanyRules {
    CompanyRules {
        market_price: None,
        wage_response: None,
        ..rules
    }
}

/// Maliyet-artı fiyatta devlet 150 ayda en az iki kez kurar: aralık kuralı da
/// sınanır.
#[test]
fn the_state_builds_from_the_pool_and_owns_the_new_levels() {
    let rules = cost_plus(country(Some(rule(3))));
    check_public_builds(&play(&scenario("baseline"), &rules, 150), 2);
}

/// Pazar fiyatında aynı güvenceler; ölçülen oyunda devlet 150 ayda bir kez
/// kuruyor (12. ay, Güneydoğu petrolü), aralık kuralı burada sınanmaz.
#[test]
fn the_state_builds_under_market_price_and_owns_the_new_levels() {
    let rules = country(Some(rule(3)));
    assert!(rules.market_price.is_some(), "pazar fiyatı kapalı");
    check_public_builds(&play(&scenario("baseline"), &rules, 150), 1);
}

/// Her kamu yatırımı havuzdan, kasada kalacak paranın altına inmeden yapılır,
/// en az 60 ay arayla; yapım bitince seviyeler kamunundur; aynı anda en çok 3
/// kamu tesisi; kamu kâr payı hazineye girer, olaylar kaydedilir.
fn check_public_builds(history: &History, min_builds: usize) {
    let (reports, worlds) = (history.reports(), history.worlds());
    let builds: Vec<_> = (reports.iter().enumerate())
        .filter_map(|(m, r)| r.state.public.as_ref()?.build.map(|b| (m, b)))
        .collect();
    assert!(builds.len() >= min_builds, "{builds:?}");
    for pair in builds.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= 60, "{builds:?}");
    }
    for (m, b) in &builds {
        let r = &reports[*m];
        let plant = &r.facilities[b.region][b.plant].company;
        assert!(r.state.closing >= r.state.reserve);
        assert_eq!(b.cost, b.places * plant.place_value);
        // Gelecek ay para yapıma gider (bedel aynı ayın iş yeri değeriyle).
        let next = &reports[m + 1].facilities[b.region][b.plant].company;
        assert_eq!(next.public_grant + next.public_returned, b.cost);
        let opened = (reports[m + 1..].iter())
            .map(|r| &r.facilities[b.region][b.plant].company)
            .position(|c| c.opened_public)
            .map(|at| m + 1 + at);
        let at = opened.expect("kamu yapımı bitmeli");
        let region = Region::ALL[b.region];
        let (before, after) = (
            &worlds[at].ledgers(region)[b.plant],
            &worlds[at + 1].ledgers(region)[b.plant],
        );
        assert!(after.public_levels() > before.public_levels());
    }
    for w in worlds {
        let public = Region::ALL
            .iter()
            .flat_map(|r| w.ledgers(*r))
            .filter(|h| h.public_levels() > 0)
            .count();
        assert!(public <= 3);
    }
    let paid: u64 = (reports.iter().flat_map(|r| r.facilities.iter().flatten()))
        .map(|f| f.company.public_payout)
        .sum();
    let income: u64 = (reports.iter().filter_map(|r| r.state.public.as_ref()))
        .map(|p| p.income)
        .sum();
    assert!(paid > 0 && paid == income);
    let kinds: Vec<EventKind> = (reports.iter().enumerate())
        .flat_map(|(m, r)| events(m.checked_sub(1).map(|p| &reports[p]), r).unwrap())
        .map(|e| e.kind)
        .collect();
    assert!(kinds.contains(&EventKind::StateBuild) && kinds.contains(&EventKind::PlantIncome));
}
