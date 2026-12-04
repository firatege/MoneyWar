//! Modülerlik: yeni bir zincir yalnız veriyle tanımlanır. Gönderilen gıda
//! zincirine kömür ocağı (ham, bölgenin kömür kaynağıyla) ve kömürden yakıt
//! yapan tesis eklenir; yakıt hiçbir toplum arzını beslemez.

mod common;

use common::scenario;
use moneywar_companies::{Company, CompanyReport, CompanyRules, History, Kind, Simulation};
use moneywar_society::Region;

const MONTHS: u32 = 120;

/// Gönderilen kurallar, `goods`/`facilities`/`regions` bölümleri dört türle.
fn rules() -> CompanyRules {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../scenarios/food.json")).unwrap();
    let chain: serde_json::Value = serde_json::from_str(CHAIN).unwrap();
    let mut json = shipped.as_object().unwrap().clone();
    for key in ["goods", "facilities", "regions"] {
        json.insert(key.to_owned(), chain[key].clone());
    }
    CompanyRules::from_json(&serde_json::Value::Object(json).to_string()).unwrap()
}

const CHAIN: &str = r#"{
  "goods": [
    { "id": "bread", "name": "ekmek", "trade": "local", "feeds": { "supply": "food" } },
    { "id": "flour", "name": "un", "trade": { "freight": 20 } },
    { "id": "grain", "name": "tahıl", "trade": { "freight": 15 } },
    { "id": "salt", "name": "tuz", "trade": { "freight": 10 } },
    { "id": "coal", "name": "kömür", "trade": { "freight": 40 } },
    { "id": "fuel", "name": "yakıt", "trade": "local" }
  ],
  "facilities": [
    { "id": "bakery", "name": "fırın", "output": "bread",
      "inputs": [ { "good": "flour", "amount_bps": 8000 }, { "good": "salt", "amount_bps": 500 } ],
      "output_per_worker": 40, "outside_cost": 150, "job": "general", "core_crew": 4,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "mill", "name": "değirmen", "output": "flour",
      "inputs": [ { "good": "grain", "amount_bps": 12500 } ],
      "output_per_worker": 120, "outside_cost": 40, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "farm", "name": "tarla", "output": "grain",
      "output_per_worker": 56, "outside_cost": 200, "job": "general", "core_crew": 0,
      "resource": "grain", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "salt_works", "name": "tuzla", "output": "salt",
      "output_per_worker": 300, "outside_cost": 20, "job": "general", "core_crew": 1,
      "resource": "salt",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "coal_mine", "name": "kömür ocağı", "output": "coal",
      "output_per_worker": 40, "outside_cost": 150, "job": "general", "core_crew": 2,
      "resource": "coal",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "fuel_plant", "name": "yakıt tesisi", "output": "fuel",
      "inputs": [ { "good": "coal", "amount_bps": 15000 } ],
      "output_per_worker": 30, "outside_cost": 100, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } }
  ],
  "regions": {
    "marmara":           { "grain": { "yield_bps": 9000 },  "salt": { "yield_bps": 6000 },  "coal": { "yield_bps": 6000 } },
    "ege":               { "grain": { "yield_bps": 11000 }, "salt": { "yield_bps": 12000 }, "coal": { "yield_bps": 8000 } },
    "akdeniz":           { "grain": { "yield_bps": 12000 }, "salt": { "yield_bps": 10000 }, "coal": { "yield_bps": 7000 } },
    "ic_anadolu":        { "grain": { "yield_bps": 10000 }, "salt": { "yield_bps": 15000 }, "coal": { "yield_bps": 9000 } },
    "karadeniz":         { "grain": { "yield_bps": 10500 }, "salt": { "yield_bps": 5000 },  "coal": { "yield_bps": 15000 } },
    "dogu_anadolu":      { "grain": { "yield_bps": 8000 },  "salt": { "yield_bps": 7000 },  "coal": { "yield_bps": 11000 } },
    "guneydogu_anadolu": { "grain": { "yield_bps": 11500 }, "salt": { "yield_bps": 9000 },  "coal": { "yield_bps": 5000 } }
  }
}"#;

/// Bir tesisin malı ve kasası, ay başından ay sonuna.
fn check_company(a: &Company, b: &Company, r: &CompanyReport, at: &str) {
    assert_eq!(a.stock, r.opening_stock, "{at}");
    assert_eq!(
        a.stock + r.produced,
        r.sold + r.scrapped + b.stock,
        "{at}: mal"
    );
    assert_eq!(
        a.cash + r.sales + r.grant + r.founding,
        r.wages + r.inputs + r.purchases + r.construction + r.payout + b.cash,
        "{at}: kasa"
    );
    assert_eq!(r.sales, r.sold * r.price, "{at}: satış");
}

/// Türlerin yeri: fırın, değirmen, tarla, tuzla, kömür ocağı, yakıt tesisi.
const BAKERY: usize = 0;
const MILL: usize = 1;
const FARM: usize = 2;
const SALT: usize = 3;
const COAL: usize = 4;
const FUEL: usize = 5;
const TYPES: usize = 6;

/// Bir ayın bir bölgesi: her tesisin malı ve kasası tutar; dış satış mal
/// başına yolların toplamıdır, yerel mal taşınmaz; hanelere yalnız ekmek ve
/// (alıcısız) yakıt pazarı vardır. Bölgenin ürettiği ve kullandığı döner.
fn check_region(history: &History, m: usize, region: Region) -> ([u64; TYPES], [u64; TYPES]) {
    let (report, i) = (&history.reports()[m], region.index());
    let (old, new) = (&history.worlds()[m], &history.worlds()[m + 1]);
    let at = format!("ay {} {}", m + 1, region.name());
    let facilities = &report.facilities[i];
    assert_eq!(facilities.len(), TYPES, "{at}");
    let pairs = old.facilities(region).iter().zip(new.facilities(region));
    for ((a, b), r) in pairs.zip(facilities) {
        assert_eq!((a.kind, b.kind), (r.kind, r.kind), "{at}");
        check_company(&a.company, &b.company, &r.company, &at);
    }
    let routes = |good: usize| -> u64 {
        (report.routes.iter())
            .filter(|r| r.from == region && r.good.index() == good)
            .map(|r| r.units)
            .sum()
    };
    let exported = &report.regions[i].exported;
    assert_eq!(
        exported,
        &(0..TYPES).map(routes).collect::<Vec<_>>(),
        "{at}"
    );
    assert_eq!((exported[BAKERY], exported[FUEL]), (0, 0), "{at}");
    let markets = &report.regions[i].markets;
    let goods: Vec<usize> = markets.iter().map(|m| m.good.index()).collect();
    assert_eq!(goods, vec![BAKERY, FUEL], "{at}");
    assert_eq!(markets[1].demand, 0, "{at}: yakıtın hane alıcısı yok");
    let made = std::array::from_fn(|t| facilities[t].company.produced);
    let used = std::array::from_fn(|t| {
        (facilities
            .iter()
            .flat_map(|f| f.materials.iter().zip(inputs(f.kind))))
        .filter(|(_, good)| *good == t)
        .map(|(m, _)| m.used)
        .sum()
    });
    (made, used)
}

/// Türün girdileri, mal numarasıyla (veriyle aynı sıra).
fn inputs(kind: Kind) -> Vec<usize> {
    match kind.index() {
        BAKERY => vec![MILL, SALT],
        MILL => vec![FARM],
        FUEL => vec![COAL],
        _ => Vec::new(),
    }
}

/// 120 ay, yedi bölge: kodun kendi defter denetimi (her ay) geçer ve bağımsız
/// mal/kasa hesabı tutar. Ekmek zinciri (tahıl → un, tuz → ekmek) çalışır ve
/// ham maddeler bölgeler arasında taşınır; yakıt hiçbir arzı beslemediği için
/// talebi yoktur, kömür zinciri boş kalır (2. aşamada `Supply::Heating`).
#[test]
fn a_new_chain_runs_from_data_alone() {
    let simulation = Simulation::new(&scenario("together"), &rules()).unwrap();
    let history = simulation.run(MONTHS).unwrap();
    let (mut made, mut used) = ([0_u64; TYPES], [0_u64; TYPES]);
    for m in 0..history.reports().len() {
        for region in Region::ALL {
            let (a, b) = check_region(&history, m, region);
            for t in 0..TYPES {
                made[t] += a[t];
                used[t] += b[t];
            }
        }
    }
    let moved = |good: usize| {
        (history.reports().iter().flat_map(|r| &r.routes))
            .filter(|r| r.good.index() == good)
            .count()
    };
    let routes = [MILL, FARM, SALT, COAL].map(moved);
    println!("üretim {made:?}, kullanım {used:?}, gönderi (un, tahıl, tuz, kömür) {routes:?}");
    assert!(
        [BAKERY, MILL, FARM, SALT]
            .iter()
            .all(|t| made[*t] > 0 && (*t == BAKERY || used[*t] > 0))
    );
    assert_eq!((made[FUEL], used[COAL]), (0, 0));
}
