//! Dış ticaret (`docs/foreign-trade-plan.md`): tam mal ağacı + beş dış pazar
//! (`common/foreign.json`). Kodun aylık defter denetimi her ay çalışır; burada
//! testin kendi hesabı: hazine yalnız gümrükle büyür, ödenen girdi bedeli
//! gönderilerin toplamıdır, derinlik aşılmaz, kasa tutar; pazar listesi boşsa
//! oyun dış ticaretsiz oyunla aynıdır; pazarların sırası sonucu değiştirmez;
//! ülkede hiç olmayan mal yurt dışından gelir.

mod common;

use std::collections::BTreeMap;

use common::{play, scenario};
use moneywar_companies::{
    CompanyRules, Direction, ForeignRules, History, Simulation, trace::trace_game,
};
use moneywar_society::Region;

const MONTHS: u32 = 60;
const TREE: &str = include_str!("common/tree.json");
const MARKETS: &str = include_str!("common/foreign.json");

/// Gönderilen ortak kurallar; `goods`/`facilities`/`regions` ağaçtan.
fn tree() -> CompanyRules {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../scenarios/food.json")).unwrap();
    let tree: serde_json::Value = serde_json::from_str(TREE).unwrap();
    let mut json = shipped.as_object().unwrap().clone();
    for key in ["goods", "facilities", "regions"] {
        json.insert(key.to_owned(), tree[key].clone());
    }
    CompanyRules::from_json(&serde_json::Value::Object(json).to_string()).unwrap()
}

fn markets() -> ForeignRules {
    serde_json::from_str(MARKETS).unwrap()
}

fn with_foreign(rules: CompanyRules, foreign: ForeignRules) -> CompanyRules {
    CompanyRules {
        foreign: Some(foreign),
        ..rules
    }
}

fn wide(value: u64) -> u128 {
    u128::from(value)
}

/// Bir ayın kendi hesabı: hazine, gümrük, tesislerin yurt dışı alımları,
/// bölgelerin yurt dışı satışı, derinlik ve tesislerin kasası.
fn check_month(history: &History, m: usize) {
    let report = &history.reports()[m];
    let (old, new) = (&history.worlds()[m], &history.worlds()[m + 1]);
    let at = format!("ay {}", m + 1);
    let foreign = report.foreign.as_ref().expect("dış ticaret kaydı");
    let tariffs: u128 = foreign
        .routes
        .iter()
        .map(|r| wide(r.units) * wide(r.tariff))
        .sum();
    assert_eq!(
        wide(foreign.import_tariffs) + wide(foreign.export_tariffs),
        tariffs,
        "{at}"
    );
    assert_eq!(
        wide(old.treasury()) + tariffs,
        wide(new.treasury()),
        "{at}: hazine"
    );
    assert_eq!(foreign.treasury, new.treasury(), "{at}");
    for q in &foreign.quotes {
        let sent: u64 = (foreign.routes.iter())
            .filter(|r| r.partner == q.partner && r.good == q.good && r.direction == q.direction)
            .map(|r| r.units)
            .sum();
        assert!(sent <= q.depth, "{at}: derinlik {sent} > {}", q.depth);
    }
    for region in Region::ALL {
        let i = region.index();
        let mine = |d: Direction| {
            foreign
                .routes
                .iter()
                .filter(move |r| r.region == region && r.direction == d)
        };
        let paid: u128 = mine(Direction::Import)
            .map(|r| {
                wide(r.units)
                    * (wide(r.price)
                        + wide(r.sea_freight)
                        + wide(r.inland_freight)
                        + wide(r.tariff))
            })
            .sum();
        let units: u128 = mine(Direction::Import).map(|r| wide(r.units)).sum();
        let materials = report.facilities[i].iter().flat_map(|f| &f.materials);
        let (recorded, bought) = materials.fold((0, 0), |(p, u), m| {
            let cost = wide(m.abroad_cost) + wide(m.abroad_freight) + wide(m.tariff);
            (p + cost, u + wide(m.abroad))
        });
        assert_eq!(
            (recorded, bought),
            (paid, units),
            "{at} {}: ithalat",
            region.name()
        );
        let exported = &report.regions[i].exported_abroad;
        for (good, units) in exported.iter().enumerate() {
            let sent: u64 = mine(Direction::Export)
                .filter(|r| r.good.index() == good)
                .map(|r| r.units)
                .sum();
            assert_eq!(*units, sent, "{at} {}: ihracat", region.name());
        }
        for ((before, after), plant) in (old.facilities(region).iter())
            .zip(new.facilities(region))
            .zip(&report.facilities[i])
        {
            let (was, now, r) = (&before.company, &after.company, &plant.company);
            assert_eq!(
                was.stock + r.produced,
                r.sold + r.scrapped + now.stock,
                "{at}: mal"
            );
            assert_eq!(
                was.cash + r.sales + r.grant,
                r.wages + r.inputs + r.purchases + r.construction + r.payout + now.cash,
                "{at}: kasa"
            );
        }
    }
}

/// Beş pazarlı ağaç, baseline, 60 ay: kodun ve testin bütün hesapları her ay
/// tutar; ithalat da ihracat da olur.
#[test]
fn foreign_trade_keeps_every_book() {
    let history = play(
        &scenario("baseline"),
        &with_foreign(tree(), markets()),
        MONTHS,
    );
    for m in 0..history.reports().len() {
        check_month(&history, m);
    }
    let total = |d: Direction| -> u64 {
        (history.reports().iter())
            .flat_map(|r| r.foreign.as_ref().map(|f| f.value(d).0).into_iter())
            .map(|u| u64::try_from(u).unwrap())
            .sum()
    };
    let (imports, exports) = (total(Direction::Import), total(Direction::Export));
    println!(
        "ithalat {imports} birim, ihracat {exports} birim, hazine {}",
        history.last().treasury()
    );
    assert!(imports > 0 && exports > 0);
}

/// Pazarsız dış ticaret oyunu değiştirmez: iz bayt bayt aynıdır.
#[test]
fn an_empty_market_list_is_the_same_game() {
    let empty = ForeignRules {
        markets: Vec::new(),
        ..markets()
    };
    let hash = |rules: &CompanyRules| {
        trace_game(&scenario("baseline"), rules, 24, false)
            .unwrap()
            .hash()
    };
    assert_eq!(hash(&tree()), hash(&with_foreign(tree(), empty)));
}

/// Pazarların veri sırası sonucu değiştirmez: dünyalar aynı, gönderiler pazar
/// kimliğiyle aynı.
#[test]
fn the_market_order_does_not_change_the_game() {
    let forward = markets();
    let reversed = ForeignRules {
        markets: forward.markets.iter().rev().cloned().collect(),
        ..forward.clone()
    };
    let run = |foreign: ForeignRules| {
        let ids: Vec<String> = foreign.markets.iter().map(|m| m.id.clone()).collect();
        let history = play(&scenario("baseline"), &with_foreign(tree(), foreign), 36);
        let worlds: Vec<String> = (history.worlds().iter())
            .map(|w| serde_json::to_string(w).unwrap())
            .collect();
        let routes: Vec<BTreeMap<String, u64>> = (history.reports().iter())
            .map(|r| {
                let mut sent = BTreeMap::new();
                for route in &r.foreign.as_ref().unwrap().routes {
                    let key = format!("{} {route:?}", ids[route.partner])
                        .replace(&format!("partner: {}", route.partner), "");
                    *sent.entry(key).or_insert(0) += route.units;
                }
                sent
            })
            .collect();
        (worlds, routes)
    };
    let a = run(forward);
    assert!(a.1.iter().any(|m| !m.is_empty()));
    assert!(a == run(reversed));
}

/// Ham petrol hiçbir bölgede yok: dış pazarı olmadan oyun kurulmaz; varken
/// petrol kuyuları kapalıdır, kimya tesisi petrolünü yurt dışından alır ve
/// kimyasal üretilir.
#[test]
fn a_good_missing_in_the_whole_country_is_imported() {
    const OIL: usize = 6;
    const CHEMICAL: usize = 7;
    let mut rules = tree();
    for key in common::REGION_KEYS {
        rules.regions.get_mut(key).unwrap().remove("oil");
    }
    assert!(Simulation::new(&scenario("baseline"), &rules).is_err());
    let history = play(
        &scenario("baseline"),
        &with_foreign(rules, markets()),
        MONTHS,
    );
    let mut made = 0;
    for m in 0..history.reports().len() {
        check_month(&history, m);
        let report = &history.reports()[m];
        for region in Region::ALL {
            let world = &history.worlds()[m + 1];
            assert_eq!(world.facilities(region)[OIL].company.capacity, 0);
            let plant = &report.facilities[region.index()][CHEMICAL];
            let oil = &plant.materials[0];
            assert_eq!(oil.abroad, oil.bought, "ay {} {}", m + 1, region.name());
            made += plant.company.produced;
        }
    }
    println!("kimyasal {made}");
    assert!(made > 0);
}
