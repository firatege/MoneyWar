//! Sahip geliri ve fazlayı harcayan bütçe (`docs/company-rivals-plan.md`,
//! "Para oyunda kalsın").
//!
//! - Anahtar yokken oyun aynıdır (`spend_surplus: false` yazmak yazmamakla
//!   aynıdır).
//! - Sahip geliri: oyundan çıkan kâr payı, vergiden sonra, hanelere döner;
//!   ilk ay ödenmez (gelecek ay maaşa eklenir), para yoktan çıkmaz.
//! - Fazlayı harcayan bütçe: yıllık tavan hazinenin kasada kalacak paranın
//!   üstündeki bütün kısmıdır; alım kuralı ister.

mod common;

use common::scenario;
use moneywar_companies::{CompanyRules, History, MonthReport, Simulation};
use serde_json::{Value, json};

const COUNTRY: &str = include_str!("../scenarios/country.json");

/// Kontrol: sahibin kararından önceki ülke (sahip geliri yok, firma kasası
/// sınırı 12 aylık gider). Ülke dosyası iki anahtarı da açık taşır; kontrol
/// onları bir kopyadan kaldırarak kurulur.
fn control(v: &mut Value) {
    v["state"].as_object_mut().unwrap().remove("owner_income");
    v["firms"]["cap_months"] = json!(12);
}

/// Kontrol üstüne `edit`.
fn rules(edit: impl Fn(&mut Value)) -> Result<CompanyRules, moneywar_companies::CompanyError> {
    let mut value: Value = serde_json::from_str(COUNTRY).unwrap();
    control(&mut value);
    edit(&mut value);
    CompanyRules::from_json(&value.to_string())
}

fn play(rules: &CompanyRules, months: u32) -> History {
    Simulation::new(&scenario("together"), rules)
        .unwrap()
        .run(months)
        .unwrap()
}

fn owner_key(v: &mut Value) {
    v["state"]["owner_income"] = json!({});
}

fn purchases(v: &mut Value) {
    v["state"]["purchases"] = json!({ "delivery": "unemployed", "goods": [
        { "good": "food", "share_bps": 3000 },
        { "good": "clothing", "share_bps": 2000 },
        { "good": "steel", "share_bps": 2000 },
        { "good": "tools", "share_bps": 1500 },
        { "good": "explosives", "share_bps": 1500 }
    ] });
}

fn surplus(v: &mut Value) {
    purchases(v);
    v["state"]["budget"]["spend_surplus"] = json!(true);
}

fn json_of(value: &impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap()
}

fn bonus(r: &MonthReport) -> u64 {
    r.regions.iter().map(|x| x.wage_bonus).sum()
}

/// `false` yazmak anahtarı yazmamakla aynı oyundur.
#[test]
fn an_explicit_false_changes_nothing() {
    let base = play(&rules(|_| {}).unwrap(), 24);
    let off = rules(|v| v["state"]["budget"]["spend_surplus"] = json!(false)).unwrap();
    let same = play(&off, 24);
    for (p, q) in base.reports().iter().zip(same.reports()) {
        assert_eq!(json_of(p), json_of(q));
    }
}

/// Sahip geliri: ilk ay her şey aynı; sonra hanelere giden maaş payı büyür.
/// Her ay gelir = dışarı giden − vergi; bütün oyunda dağıtılan + kalan = gelir.
#[test]
fn outgoing_profit_returns_to_the_households() {
    const MONTHS: u32 = 36;
    let base = play(&rules(|_| {}).unwrap(), MONTHS);
    let with = play(&rules(owner_key).unwrap(), MONTHS);
    let (b, w) = (base.reports(), with.reports());
    assert_eq!(json_of(&b[0].society), json_of(&w[0].society));
    assert_eq!(json_of(&b[0].facilities), json_of(&w[0].facilities));
    assert!(b.iter().all(|r| r.state.owner_income.is_none()));
    let (mut income, mut given) = (0_u128, 0_u128);
    for r in w {
        let o = r.state.owner_income.unwrap();
        let out = r.state.independents_out + r.state.owners_out;
        assert_eq!(o.income, out - r.state.dividend_tax);
        let owners: u64 = r.state.schools.iter().map(|s| s.owners).sum();
        assert_eq!(owners, o.given);
        income += u128::from(o.income);
        given += u128::from(o.given);
    }
    let left = w.last().unwrap().state.owner_income.unwrap().closing;
    assert_eq!(given + u128::from(left), income);
    assert!(income > 0);
    let more = (1..w.len())
        .filter(|&m| bonus(&w[m]) > bonus(&b[m]))
        .count();
    assert_eq!(
        more,
        w.len() - 1,
        "ikinci aydan sonra her ay maaş payı büyük"
    );
    let extra = |h: &[MonthReport]| -> u64 {
        h.iter()
            .flat_map(|r| &r.regions)
            .map(|x| x.extra_budget)
            .sum()
    };
    assert!(extra(w) > extra(b), "ek tüketim bütçesi büyür");
}

/// Fazlayı harcayan bütçe: her yıl başında aylık tavan (hazine − kasa) ÷ 12;
/// devlet alımı onu harcar; kural alım ister.
#[test]
fn the_surplus_budget_spends_above_the_reserve() {
    const MONTHS: u32 = 48;
    let plain = play(&rules(purchases).unwrap(), MONTHS);
    let spent = play(&rules(surplus).unwrap(), MONTHS);
    for at in [13_usize, 25, 37] {
        let s = &spent.reports()[at - 1].state;
        assert_eq!(s.allowance, s.opening.saturating_sub(s.reserve) / 12);
    }
    let bought = |h: &History| -> u64 {
        (h.reports().iter())
            .filter_map(|r| r.state.buying.as_ref()?.spent())
            .sum()
    };
    assert!(bought(&spent) > bought(&plain));
    let last = |h: &History| h.reports().last().unwrap().state.closing;
    assert!(last(&spent) < last(&plain));
    let without = rules(|v| v["state"]["budget"]["spend_surplus"] = json!(true));
    assert!(without.is_err(), "fazlayı harcamak devlet alımı ister");
}

/// Ülke dosyasında iki anahtar açık: her ay sahip geliri raporlanır ve
/// hanelere dağıtılır; firma kasası sınırı başlangıç parasıdır.
#[test]
fn the_country_returns_owner_income() {
    let value: Value = serde_json::from_str(COUNTRY).unwrap();
    assert_eq!(value["state"]["owner_income"], json!({}));
    assert_eq!(value["firms"]["cap_months"], json!(0));
    let live = play(&CompanyRules::from_json(COUNTRY).unwrap(), 36);
    let given: u64 = (live.reports().iter())
        .map(|r| r.state.owner_income.unwrap().given)
        .sum();
    assert!(given > 0);
}
