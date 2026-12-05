//! Devlet alımı (`docs/state-plan.md` §6.11): pazardan alım ve ihale.
//!
//! - Anahtar yokken oyun aynıdır; kural varken para gelmeden (ilk yıl tavan
//!   sıfır) de tesisler, firmalar ve toplum aynıdır.
//! - Devlet yalnız teslim edilenin bedelini öder, bedel tavanın içindedir; her
//!   alım satırı satan bölgenin kaydında aynı satırdır, istenenden çok değildir.
//! - İhale yılda bir yapılır; sözleşmeler 12 ay aynı satıcıdan sürer.

mod common;

use common::scenario;
use moneywar_companies::{
    BuyForm, CompanyRules, EventKind, History, Section, Simulation, events, render_html,
};
use moneywar_society::Region;
use serde_json::{Value, json};

const COUNTRY: &str = include_str!("../scenarios/country.json");

fn goods() -> Value {
    json!([
        { "good": "food", "share_bps": 3000 },
        { "good": "clothing", "share_bps": 2000 },
        { "good": "steel", "share_bps": 2000 },
        { "good": "tools", "share_bps": 1500 },
        { "good": "explosives", "share_bps": 1500 }
    ])
}

/// Ülke kuralları, eğitimsiz (tavanın hepsi alıma), `key` alımıyla.
fn country(key: Option<(&str, Value)>) -> CompanyRules {
    CompanyRules::from_json(&state_json(key, |_| {}).to_string()).unwrap()
}

fn state_json(key: Option<(&str, Value)>, edit: impl Fn(&mut Value)) -> Value {
    let mut json: Value = serde_json::from_str(COUNTRY).unwrap();
    let state = json["state"].as_object_mut().unwrap();
    state.remove("education");
    if let Some((name, value)) = key {
        state.insert(name.to_owned(), value);
    }
    edit(&mut json);
    json
}

fn market() -> (&'static str, Value) {
    let value = json!({ "delivery": "unemployed", "goods": goods() });
    ("purchases", value)
}

fn tender() -> (&'static str, Value) {
    let value =
        json!({ "delivery": { "region": "dogu_anadolu" }, "bid_bps": 5000, "goods": goods() });
    ("tenders", value)
}

fn play(rules: &CompanyRules, months: u32) -> History {
    Simulation::new(&scenario("together"), rules)
        .unwrap()
        .run(months)
        .unwrap()
}

fn json_of(value: &impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap()
}

/// Para gelmeden (ilk yıl) alım kuralı hiçbir şeyi değiştirmez: tesisler,
/// firmalar, bölgeler ve toplum kuralsız oyunla aynı.
#[test]
fn a_rule_without_money_changes_nothing() {
    const MONTHS: u32 = 12;
    let base = play(&country(None), MONTHS);
    for key in [market(), tender()] {
        let history = play(&country(Some(key)), MONTHS);
        for (p, q) in base.reports().iter().zip(history.reports()) {
            assert_eq!(json_of(&p.facilities), json_of(&q.facilities));
            assert_eq!(json_of(&p.firms), json_of(&q.firms));
            assert_eq!(json_of(&p.regions), json_of(&q.regions));
            assert_eq!(json_of(&p.society), json_of(&q.society));
            assert_eq!(q.state.spending, p.state.spending);
            assert!(q.state.buying.as_ref().unwrap().lines.is_empty());
        }
        assert!(base.reports().iter().all(|r| r.state.buying.is_none()));
    }
}

/// Bir ayın alımı: her yurt içi satır satan bölgenin kaydında aynıdır; bedel
/// teslim edilenin fiyat + taşımasıdır, ayın parasının ve tavanın içinde.
fn check_month(r: &moneywar_companies::MonthReport) -> u128 {
    let b = r.state.buying.as_ref().unwrap();
    assert!(b.money <= r.state.allowance);
    let spent = b.spent().unwrap();
    assert!(spent <= b.money && r.state.spending >= spent);
    for line in &b.lines {
        assert!(line.units <= line.wanted);
        let Some(region) = line.region else {
            continue;
        };
        let sales = &r.regions[region].state_sales;
        assert!(
            sales.contains(line),
            "ay {} bölge {region}",
            r.society.month
        );
    }
    let sold: usize = r.regions.iter().map(|x| x.state_sales.len()).sum();
    assert_eq!(sold, b.lines.iter().filter(|l| l.region.is_some()).count());
    u128::from(spent)
}

/// Pazardan alım: para gelince devlet alır; olaylar teslimi ve bedeli taşır;
/// rapor sayfasında alım tablosu var.
#[test]
fn the_state_buys_from_the_market() {
    const MONTHS: u32 = 48;
    let rules = country(Some(market()));
    let sim = Simulation::new(&scenario("together"), &rules).unwrap();
    let history = sim.run(MONTHS).unwrap();
    let mut spent = 0;
    for r in history.reports() {
        assert_eq!(r.state.buying.as_ref().unwrap().form, BuyForm::Market);
        spent += check_month(r);
    }
    assert!(spent > 0, "devlet hiçbir şey almadı");
    let paid: i64 = (history.reports().iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::StateBuy)
        .map(|e| e.amount.unwrap())
        .sum();
    assert_eq!(u128::try_from(paid).unwrap(), spent);
    let section = Section {
        title: "ülke",
        text: "",
        regions: Region::ALL.to_vec(),
        names: rules.names(),
        control: sim.control(MONTHS).unwrap(),
        history,
    };
    assert!(render_html(&[section]).contains("Devlet alımı, bütün oyun"));
}

/// İhale: yalnız bütçe yılının ilk ayında; yıl boyunca satırlar aynı satıcı,
/// aynı fiyat; teslim yeri sabit bölge.
#[test]
fn a_tender_holds_for_a_year() {
    const MONTHS: u32 = 48;
    let history = play(&country(Some(tender())), MONTHS);
    let reports = history.reports();
    for r in reports {
        check_month(r);
        let b = r.state.buying.as_ref().unwrap();
        assert_eq!(b.delivery, Region::DoguAnadolu.index());
        let month = r.society.month;
        let is_new_year = month > 1 && (month - 1) % 12 == 0;
        assert_eq!(
            !b.tendered.is_empty(),
            is_new_year && b.money > 0,
            "ay {month}"
        );
    }
    for year in [13_usize, 25, 37] {
        let first = reports[year - 1].state.buying.as_ref().unwrap();
        let key = |b: &moneywar_companies::BuyingReport| -> Vec<_> {
            b.lines
                .iter()
                .map(|l| (l.good, l.region, l.price, l.freight))
                .collect()
        };
        for r in reports.iter().skip(year).take(11) {
            assert_eq!(key(first), key(r.state.buying.as_ref().unwrap()));
        }
    }
    let tenders = (reports.iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::StateTender)
        .count();
    let contracts: usize = reports
        .iter()
        .map(|r| r.state.buying.as_ref().unwrap().tendered.len())
        .sum();
    assert_eq!(tenders, contracts);
    assert!(contracts > 0);
}

/// Kurallar: iki biçim birden, bütçesiz alım, bilinmeyen mal, payı aşan
/// toplam, sıfır pay ve aynı mal iki kez reddedilir.
#[test]
fn wrong_buying_rules_are_refused() {
    let both = state_json(Some(market()), |j| j["state"]["tenders"] = tender().1);
    let unbudgeted = state_json(Some(market()), |j| {
        j["state"].as_object_mut().unwrap().remove("budget");
    });
    let goods = |list: Value| {
        state_json(Some(market()), move |j| {
            j["state"]["purchases"]["goods"] = list.clone();
        })
    };
    let cases = [
        both,
        unbudgeted,
        goods(json!([{ "good": "gold", "share_bps": 100 }])),
        goods(
            json!([{ "good": "food", "share_bps": 6000 }, { "good": "steel", "share_bps": 5000 }]),
        ),
        goods(json!([{ "good": "food", "share_bps": 0 }])),
        goods(json!([{ "good": "food", "share_bps": 10 }, { "good": "food", "share_bps": 10 }])),
        goods(json!([])),
        state_json(Some(tender()), |j| {
            j["state"]["tenders"]["bid_bps"] = json!(0);
        }),
    ];
    for (i, case) in cases.iter().enumerate() {
        assert!(
            CompanyRules::from_json(&case.to_string()).is_err(),
            "durum {i}"
        );
    }
    assert!(CompanyRules::from_json(&state_json(Some(market()), |_| {}).to_string()).is_ok());
}
