//! Tam mal ağacı (1960–70'ler), yalnız veriyle: her zincir en temel ham
//! maddesine iner. Gönderilen ortak kurallar + 20 tür; yedi bölge, kaynaklar
//! bölgeden bölgeye düzensiz. Bkz. `docs/goods-chains-plan.md`, "Tam mal ağacı".
//!
//! - ham petrol → kimyasal → gübre, patlayıcı, plastik
//! - demir cevheri + kömür → çelik → alet
//! - tarla (tahıl), bahçe (meyve), pamuk tarlası: gübre + alet; kömür ve demir
//!   ocağı: patlayıcı; petrol kuyusu ve orman girdisiz
//! - tahıl + meyve → gıda (gıda arzı); kömür → ısınma yakıtı (ısınma arzı)
//! - sepet malları: çelik + plastik → ev eşyası; pamuk → kumaş → giysi;
//!   tomruk → kereste; kereste + çelik → mobilya

mod common;

use common::{play, scenario};
use moneywar_companies::{
    Company, CompanyReport, CompanyRules, History, Section, Simulation, render_html,
    trace::trace_game,
};
use moneywar_society::{Event, Region, Scenario, Supply};

const MONTHS: u32 = 120;
const SETTLED: usize = 24;

/// Türlerin yeri (veriyle aynı sıra).
const FOOD: usize = 0;
const GRAIN: usize = 1;
const FRUIT: usize = 2;
const FUEL: usize = 3;
const COAL: usize = 4;
const IRON: usize = 5;
const OIL: usize = 6;
const CHEMICAL: usize = 7;
const FERTILIZER: usize = 8;
const EXPLOSIVE: usize = 9;
const PLASTIC: usize = 10;
const STEEL: usize = 11;
const TOOLS: usize = 12;
const DURABLES: usize = 13;
const COTTON: usize = 14;
const CLOTH: usize = 15;
const CLOTHING: usize = 16;
const TIMBER: usize = 17;
const LUMBER: usize = 18;
const FURNITURE: usize = 19;
const TYPES: usize = 20;

/// Türün girdileri, mal numarasıyla (veriyle aynı sıra).
const INPUTS: [&[usize]; TYPES] = [
    &[GRAIN, FRUIT],
    &[FERTILIZER, TOOLS],
    &[FERTILIZER, TOOLS],
    &[COAL],
    &[EXPLOSIVE],
    &[EXPLOSIVE],
    &[],
    &[OIL],
    &[CHEMICAL],
    &[CHEMICAL],
    &[CHEMICAL],
    &[IRON, COAL],
    &[STEEL],
    &[STEEL, PLASTIC],
    &[FERTILIZER, TOOLS],
    &[COTTON],
    &[CLOTH],
    &[],
    &[TIMBER],
    &[LUMBER, STEEL],
];

/// Hanelere satılan mallar, pazar sırasıyla (tesis sırası).
const HOUSEHOLD: [usize; 5] = [FOOD, FUEL, DURABLES, CLOTHING, FURNITURE];
const BASKET: [usize; 3] = [DURABLES, CLOTHING, FURNITURE];

/// Mallar, türler ve bölgeler. Sayıların seçimi belgede ("Tam mal ağacı").
pub const TREE: &str = r#"{
  "goods": [
    { "id": "food", "name": "gıda", "trade": "local", "feeds": { "supply": "food" } },
    { "id": "grain", "name": "tahıl", "trade": { "freight": 15 } },
    { "id": "fruit", "name": "meyve", "trade": { "freight": 20 } },
    { "id": "heating_fuel", "name": "ısınma yakıtı", "trade": "local",
      "feeds": { "supply": "heating", "essentials_bps": 2600 } },
    { "id": "coal", "name": "kömür", "trade": { "freight": 40 } },
    { "id": "iron_ore", "name": "demir cevheri", "trade": { "freight": 40 } },
    { "id": "crude_oil", "name": "ham petrol", "trade": { "freight": 30 } },
    { "id": "chemicals", "name": "kimyasal", "trade": { "freight": 25 } },
    { "id": "fertilizer", "name": "gübre", "trade": { "freight": 20 } },
    { "id": "explosives", "name": "patlayıcı", "trade": { "freight": 25 } },
    { "id": "plastics", "name": "plastik", "trade": { "freight": 20 } },
    { "id": "steel", "name": "çelik", "trade": { "freight": 40 } },
    { "id": "tools", "name": "alet", "trade": { "freight": 30 } },
    { "id": "durables", "name": "ev eşyası", "trade": "local", "basket": { "share_bps": 1800 } },
    { "id": "cotton", "name": "pamuk", "trade": { "freight": 15 } },
    { "id": "cloth", "name": "kumaş", "trade": { "freight": 15 } },
    { "id": "clothing", "name": "giysi", "trade": "local", "basket": { "share_bps": 2500 } },
    { "id": "logs", "name": "tomruk", "trade": { "freight": 30 } },
    { "id": "lumber", "name": "kereste", "trade": { "freight": 20 } },
    { "id": "furniture", "name": "mobilya", "trade": "local", "basket": { "share_bps": 1200 } }
  ],
  "facilities": [
    { "id": "food_plant", "name": "gıda tesisi", "output": "food",
      "inputs": [ { "good": "grain", "amount_bps": 7000 }, { "good": "fruit", "amount_bps": 4000 } ],
      "output_per_worker": 28, "outside_cost": 250, "job": "general", "core_crew": 6,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "grain_farm", "name": "tarla", "output": "grain",
      "inputs": [ { "good": "fertilizer", "amount_bps": 1000 }, { "good": "tools", "amount_bps": 200 } ],
      "output_per_worker": 80, "outside_cost": 100, "job": "general", "core_crew": 0,
      "resource": "grain", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "orchard", "name": "meyve bahçesi", "output": "fruit",
      "inputs": [ { "good": "fertilizer", "amount_bps": 1000 }, { "good": "tools", "amount_bps": 200 } ],
      "output_per_worker": 50, "outside_cost": 100, "job": "general", "core_crew": 0,
      "resource": "fruit", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "fuel_plant", "name": "yakıt deposu", "output": "heating_fuel",
      "inputs": [ { "good": "coal", "amount_bps": 10000 } ],
      "output_per_worker": 150, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "coal_mine", "name": "kömür ocağı", "output": "coal",
      "inputs": [ { "good": "explosives", "amount_bps": 500 } ],
      "output_per_worker": 200, "outside_cost": 80, "job": "general", "core_crew": 2,
      "resource": "coal",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "iron_mine", "name": "demir ocağı", "output": "iron_ore",
      "inputs": [ { "good": "explosives", "amount_bps": 500 } ],
      "output_per_worker": 200, "outside_cost": 80, "job": "general", "core_crew": 2,
      "resource": "iron",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "oil_well", "name": "petrol kuyusu", "output": "crude_oil",
      "output_per_worker": 150, "outside_cost": 100, "job": "general", "core_crew": 2,
      "resource": "oil",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "chemical_plant", "name": "kimya tesisi", "output": "chemicals",
      "inputs": [ { "good": "crude_oil", "amount_bps": 12000 } ],
      "output_per_worker": 100, "outside_cost": 100, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "fertilizer_plant", "name": "gübre fabrikası", "output": "fertilizer",
      "inputs": [ { "good": "chemicals", "amount_bps": 10000 } ],
      "output_per_worker": 150, "outside_cost": 50, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "explosives_plant", "name": "patlayıcı fabrikası", "output": "explosives",
      "inputs": [ { "good": "chemicals", "amount_bps": 10000 } ],
      "output_per_worker": 50, "outside_cost": 100, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "plastics_plant", "name": "plastik fabrikası", "output": "plastics",
      "inputs": [ { "good": "chemicals", "amount_bps": 10000 } ],
      "output_per_worker": 80, "outside_cost": 80, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "steel_mill", "name": "çelik fabrikası", "output": "steel",
      "inputs": [ { "good": "iron_ore", "amount_bps": 15000 }, { "good": "coal", "amount_bps": 10000 } ],
      "output_per_worker": 60, "outside_cost": 200, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "tool_works", "name": "alet atölyesi", "output": "tools",
      "inputs": [ { "good": "steel", "amount_bps": 10000 } ],
      "output_per_worker": 30, "outside_cost": 200, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "durables_plant", "name": "ev eşyası fabrikası", "output": "durables",
      "inputs": [ { "good": "steel", "amount_bps": 1000 }, { "good": "plastics", "amount_bps": 1000 } ],
      "output_per_worker": 300, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "cotton_farm", "name": "pamuk tarlası", "output": "cotton",
      "inputs": [ { "good": "fertilizer", "amount_bps": 500 }, { "good": "tools", "amount_bps": 100 } ],
      "output_per_worker": 300, "outside_cost": 30, "job": "general", "core_crew": 0,
      "resource": "cotton", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "weaving_mill", "name": "dokuma fabrikası", "output": "cloth",
      "inputs": [ { "good": "cotton", "amount_bps": 10000 } ],
      "output_per_worker": 400, "outside_cost": 20, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "clothing_factory", "name": "konfeksiyon", "output": "clothing",
      "inputs": [ { "good": "cloth", "amount_bps": 10000 } ],
      "output_per_worker": 300, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "forestry", "name": "orman işletmesi", "output": "logs",
      "output_per_worker": 300, "outside_cost": 20, "job": "general", "core_crew": 2,
      "resource": "timber",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "sawmill", "name": "hızar", "output": "lumber",
      "inputs": [ { "good": "logs", "amount_bps": 12000 } ],
      "output_per_worker": 300, "outside_cost": 20, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "furniture_factory", "name": "mobilya fabrikası", "output": "furniture",
      "inputs": [ { "good": "lumber", "amount_bps": 5000 }, { "good": "steel", "amount_bps": 200 } ],
      "output_per_worker": 300, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } }
  ],
  "regions": {
    "marmara": { "grain": { "yield_bps": 9000 }, "fruit": { "yield_bps": 9000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 15000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 4000 } },
    "ege": { "grain": { "yield_bps": 11000 }, "fruit": { "yield_bps": 14000 },
      "coal": { "yield_bps": 25000 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 15000 }, "timber": { "yield_bps": 4000 } },
    "akdeniz": { "grain": { "yield_bps": 10000 }, "fruit": { "yield_bps": 13000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 15000 }, "timber": { "yield_bps": 18000 } },
    "ic_anadolu": { "grain": { "yield_bps": 13000 }, "fruit": { "yield_bps": 8000 },
      "coal": { "yield_bps": 10000 }, "iron": { "yield_bps": 20000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 4000 } },
    "karadeniz": { "grain": { "yield_bps": 8000 }, "fruit": { "yield_bps": 10000 },
      "coal": { "yield_bps": 25000 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 18000 } },
    "dogu_anadolu": { "grain": { "yield_bps": 9000 }, "fruit": { "yield_bps": 6000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 20000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 4000 } },
    "guneydogu_anadolu": { "grain": { "yield_bps": 12000 }, "fruit": { "yield_bps": 9000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 20000 },
      "cotton": { "yield_bps": 15000 }, "timber": { "yield_bps": 4000 } }
  }
}"#;

/// Gönderilen ortak kurallar; `goods`/`facilities`/`regions` ağaçtan.
fn rules() -> CompanyRules {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../scenarios/food.json")).unwrap();
    let tree: serde_json::Value = serde_json::from_str(TREE).unwrap();
    let mut json = shipped.as_object().unwrap().clone();
    for key in ["goods", "facilities", "regions"] {
        json.insert(key.to_owned(), tree[key].clone());
    }
    CompanyRules::from_json(&serde_json::Value::Object(json).to_string()).unwrap()
}

/// Bir tesisin malı ve kasası, ay başından ay sonuna (koddan bağımsız hesap).
fn check_company(a: &Company, b: &Company, r: &CompanyReport, at: &str) {
    assert_eq!(a.stock, r.opening_stock, "{at}");
    assert_eq!(
        a.stock + r.produced,
        r.sold + r.scrapped + b.stock,
        "{at}: mal"
    );
    assert_eq!(
        a.cash + r.sales + r.grant,
        r.wages + r.inputs + r.purchases + r.construction + r.payout + b.cash,
        "{at}: kasa"
    );
    assert_eq!(r.sales, r.sold * r.price, "{at}: satış");
}

/// Bir ayın bir bölgesi: her tesisin malı ve kasası tutar; her girdinin stoğu
/// (açılış + alım − kullanım = kapanış) tutar; pazarlar hanelere satılan beş
/// maldır. Bölgenin ürettiği, girdi olarak kullandığı ve hanelere sattığı döner.
fn check_region(history: &History, m: usize, region: Region) -> [[u64; TYPES]; 3] {
    let (report, i) = (&history.reports()[m], region.index());
    let (old, new) = (&history.worlds()[m], &history.worlds()[m + 1]);
    let at = format!("ay {} {}", m + 1, region.name());
    let facilities = &report.facilities[i];
    assert_eq!(facilities.len(), TYPES, "{at}");
    let pairs = old.facilities(region).iter().zip(new.facilities(region));
    for (t, ((a, b), r)) in pairs.zip(facilities).enumerate() {
        assert_eq!(
            (a.kind, b.kind, r.kind.index()),
            (r.kind, r.kind, t),
            "{at}"
        );
        check_company(&a.company, &b.company, &r.company, &at);
        assert_eq!(r.materials.len(), INPUTS[t].len(), "{at}");
        for ((m, before), after) in r.materials.iter().zip(&a.materials).zip(&b.materials) {
            assert_eq!((m.opening, m.closing), (before.stock, after.stock), "{at}");
            assert_eq!(
                m.opening + m.bought,
                m.used + m.scrapped + m.closing,
                "{at}: girdi"
            );
        }
    }
    let markets = &report.regions[i].markets;
    let goods: Vec<usize> = markets.iter().map(|m| m.good.index()).collect();
    assert_eq!(goods, HOUSEHOLD, "{at}");
    let made = std::array::from_fn(|t| facilities[t].company.produced);
    let used = std::array::from_fn(|good| {
        (facilities.iter())
            .flat_map(|f| f.materials.iter().zip(INPUTS[f.kind.index()]))
            .filter(|(_, g)| **g == good)
            .map(|(m, _)| m.used)
            .sum()
    });
    let sold = std::array::from_fn(|good| {
        (markets.iter().filter(|m| m.good.index() == good))
            .map(|m| m.sold)
            .sum()
    });
    [made, used, sold]
}

/// 24. aydan sonra bir pazarın en düşük karşılaması (ay başı stok / ihtiyaç).
fn lowest_coverage(history: &History, good: usize) -> u64 {
    (history.reports()[SETTLED..].iter())
        .flat_map(|r| r.regions.iter())
        .flat_map(|r| r.markets.iter().filter(|m| m.good.index() == good))
        .map(|m| {
            (m.available * 10_000)
                .checked_div(m.needed)
                .unwrap_or(10_000)
        })
        .min()
        .unwrap_or(0)
}

/// Bütün ağaç, baseline, 120 ay, yedi bölge: kodun aylık defter denetimi ve
/// testin bağımsız mal/kasa/girdi hesabı her ay her tesiste tutar; her mal
/// üretilir ve kullanılır (ara mallar girdi olarak, tüketim malları hanelere
/// satılarak); 24. aydan sonra gıda ve ısınma karşılaması %95'in altına inmez;
/// sepet malları (ev eşyası, giysi, mobilya) her bölgede alınır.
#[test]
fn the_whole_tree_runs_from_data_alone() {
    let history = play(&scenario("baseline"), &rules(), MONTHS);
    let start = &history.worlds()[0];
    for region in Region::ALL {
        let prices: Vec<u64> = start
            .facilities(region)
            .iter()
            .map(|p| p.company.price)
            .collect();
        let jobs: Vec<u64> = start
            .facilities(region)
            .iter()
            .map(|p| p.company.jobs)
            .collect();
        println!(
            "{}: fiyat {prices:?}\n  iş {jobs:?} = {}",
            region.name(),
            jobs.iter().sum::<u64>()
        );
    }
    let mut totals = [[0_u64; TYPES]; 3];
    let mut basket_regions = [[0_u64; Region::COUNT]; 3];
    for m in 0..history.reports().len() {
        for region in Region::ALL {
            let month = check_region(&history, m, region);
            for (total, values) in totals.iter_mut().zip(&month) {
                for (t, v) in total.iter_mut().zip(values) {
                    *t += v;
                }
            }
            for (b, good) in basket_regions.iter_mut().zip(BASKET) {
                b[region.index()] += month[2][good];
            }
        }
    }
    let [made, used, sold] = totals;
    println!("üretim {made:?}\nkullanım {used:?}\nhaneye satış {sold:?}");
    for t in 0..TYPES {
        assert!(made[t] > 0, "tür {t} üretmiyor");
        let consumed = if HOUSEHOLD.contains(&t) {
            sold[t]
        } else {
            used[t]
        };
        assert!(consumed > 0, "mal {t} kullanılmıyor");
    }
    for (good, regions) in BASKET.iter().zip(basket_regions) {
        assert!(
            regions.iter().all(|r| *r > 0),
            "sepet malı {good}: {regions:?}"
        );
    }
    let (food, heat) = (
        lowest_coverage(&history, FOOD),
        lowest_coverage(&history, FUEL),
    );
    println!("en düşük karşılama: gıda {food} bps, ısınma {heat} bps");
    assert!(food >= 9_500 && heat >= 9_500);
    let moved: Vec<usize> = (0..TYPES)
        .map(|good| {
            (history.reports().iter().flat_map(|r| &r.routes))
                .filter(|r| r.good.index() == good)
                .count()
        })
        .collect();
    println!("gönderi sayısı (mal başına) {moved:?}");
}

/// Kaynak tablosu: her kaynağın bulunduğu bölgeler (`docs/goods-chains-plan.md`
/// §4.6, "Kaynağı olmayan bölge"). Orman Doğu ve Güneydoğu'da yok; petrol yalnız
/// Marmara ve Güneydoğu'da; demir yalnız İç Anadolu ve Doğu'da; kömür yalnız Ege,
/// Karadeniz ve İç Anadolu'da; pamuk yalnız Ege, Akdeniz ve Güneydoğu'da.
const ABSENT: [(&str, usize, &[Region]); 5] = [
    (
        "timber",
        TIMBER,
        &[Region::DoguAnadolu, Region::GuneydoguAnadolu],
    ),
    (
        "oil",
        OIL,
        &[
            Region::Ege,
            Region::Akdeniz,
            Region::IcAnadolu,
            Region::Karadeniz,
            Region::DoguAnadolu,
        ],
    ),
    (
        "iron",
        IRON,
        &[
            Region::Marmara,
            Region::Ege,
            Region::Akdeniz,
            Region::Karadeniz,
            Region::GuneydoguAnadolu,
        ],
    ),
    (
        "coal",
        COAL,
        &[
            Region::Marmara,
            Region::Akdeniz,
            Region::DoguAnadolu,
            Region::GuneydoguAnadolu,
        ],
    ),
    (
        "cotton",
        COTTON,
        &[
            Region::Marmara,
            Region::IcAnadolu,
            Region::Karadeniz,
            Region::DoguAnadolu,
        ],
    ),
];

/// Ağaç, kaynakları `ABSENT`'teki bölgelerde yazılmamış olarak.
fn absent_rules() -> CompanyRules {
    let mut rules = rules();
    for (resource, _, regions) in ABSENT {
        for region in regions {
            let key = common::REGION_KEYS[region.index()];
            rules.regions.get_mut(key).unwrap().remove(resource);
        }
    }
    rules
}

/// Türün bölgede olup olmadığı.
fn is_absent(t: usize, region: Region) -> bool {
    ABSENT
        .iter()
        .any(|(_, kind, regions)| *kind == t && regions.contains(&region))
}

/// Kaynakları eksik ağaç, baseline, 120 ay, yedi bölge, firmalarla: oyun başlar;
/// kodun ve testin bütün defterleri her ay tutar; olmayan tür kapalı tesis olarak
/// durur (seviyesi, işi, üretimi, satışı, alımı ve defterinde firması yok); her
/// bölgede hanelere satılan her mal satılır; olmayan girdiyi kullanan tesis onu
/// dışarıdan, kıtlık alımı olarak alır ve onu yerel üreticiden alan bölgelerden
/// pahalıya alır (ülke dayanağı = en ucuz bölge + taşıma).
#[test]
fn the_tree_runs_with_absent_resources() {
    let history = play(&scenario("baseline"), &absent_rules(), MONTHS);
    let mut sold = [[0_u64; Region::COUNT]; TYPES];
    for m in 0..history.reports().len() {
        for region in Region::ALL {
            let month = check_region(&history, m, region);
            for t in HOUSEHOLD {
                sold[t][region.index()] += month[2][t];
            }
            check_absent(&history, m, region);
        }
    }
    for t in HOUSEHOLD {
        assert!(sold[t].iter().all(|s| *s > 0), "mal {t}: {:?}", sold[t]);
    }
    for (_, good, regions) in ABSENT {
        let (imported, local) = paid_costs(&history, good, regions);
        println!("mal {good}: dışarıdan {imported} kuruş/birim, yerel {local} kuruş/birim");
        assert!(imported > local, "mal {good}: {imported} ≤ {local}");
    }
    let (food, heat) = (
        lowest_coverage(&history, FOOD),
        lowest_coverage(&history, FUEL),
    );
    println!("en düşük karşılama: gıda {food} bps, ısınma {heat} bps");
    // Rapor sayfası kapalı tesisli bölgeleri de gösterir.
    let rules = absent_rules();
    let simulation = Simulation::new(&scenario("baseline"), &rules).unwrap();
    let section = Section {
        title: "kaynağı eksik ağaç",
        text: "",
        regions: Region::ALL.to_vec(),
        names: rules.names(),
        history: simulation.run(12).unwrap(),
        control: simulation.control(12).unwrap(),
    };
    let html = render_html(&[section]);
    assert!(Region::ALL.iter().all(|r| html.contains(r.name())));
    // İz de yazılır (kayıt biçimi aynı; kapalı tesis sıfır seviyeli satırdır).
    let trace = trace_game(&scenario("baseline"), &rules, 12, true).unwrap();
    assert!(trace.text().is_some_and(|text| text.contains("ledger 0 0")));
}

/// Başlangıçta olmayan bölgenin talebi ticaretin alacağı üreticiye yazılır
/// (`setup::export_demands`): Doğu ve Güneydoğu'nun tomruğu, varışı en ucuz olan
/// Akdeniz ve Karadeniz ormanlarına gider. Pahalı ormanlar (Marmara, Ege, İç
/// Anadolu) yalnız kendi keresteleri için kurulur: tomruk talebi = kereste talebi ×
/// 1,2 (yukarı yuvarlanır). Eskiden talep bütün ormanlara verim oranında
/// bölünüyordu; pahalı orman, ticaretin hiç almayacağı bir dış satış için
/// büyük kuruluyordu.
#[test]
fn an_absent_region_s_start_demand_goes_to_the_cheapest_forests() {
    let world = Simulation::new(&scenario("baseline"), &absent_rules())
        .unwrap()
        .run(0)
        .unwrap()
        .worlds()[0]
        .clone();
    let demand = |region: Region, t: usize| world.facilities(region)[t].company.expected_demand;
    let own = |region: Region| (demand(region, LUMBER) * 12_000).div_ceil(10_000);
    for region in [Region::Marmara, Region::Ege, Region::IcAnadolu] {
        assert_eq!(demand(region, TIMBER), own(region), "{}", region.name());
    }
    for region in [Region::Akdeniz, Region::Karadeniz] {
        assert!(demand(region, TIMBER) > own(region), "{}", region.name());
    }
}

/// Olmayan türün tesisi kapalıdır ve kapalı kalır; onu kullanan tesis bütün
/// alımını dışarıdan yapar (ucuz alım değil, kıtlık alımı).
fn check_absent(history: &History, m: usize, region: Region) {
    let (report, i) = (&history.reports()[m], region.index());
    let world = &history.worlds()[m + 1];
    let at = format!("ay {} {}", m + 1, region.name());
    for (t, f) in report.facilities[i].iter().enumerate() {
        let (plant, ledger) = (&world.facilities(region)[t], &world.ledgers(region)[t]);
        if is_absent(t, region) {
            let r = &f.company;
            assert_eq!(plant.company.capacity, 0, "{at} tür {t}");
            assert_eq!(
                (r.jobs, r.produced, r.sold, r.purchases),
                (0, 0, 0, 0),
                "{at}"
            );
            assert_eq!((ledger.total(), ledger.holders().count()), (0, 0), "{at}");
        }
        for (m, good) in f.materials.iter().zip(INPUTS[t]) {
            if is_absent(*good, region) {
                assert_eq!((m.imported, m.cheap), (m.bought, 0), "{at} tür {t}");
            }
        }
    }
}

/// `good` girdisinin 24. aydan sonra birim başına ödenen ortalaması, kuruş:
/// `(üreticisi olmayan bölgelerde, üreticisi olan bölgelerde)`. Bedel taşıma
/// dahil girdi kaydının maliyetidir (`cost`), alınan birimle ağırlıklı.
fn paid_costs(history: &History, good: usize, absent: &[Region]) -> (u64, u64) {
    let mut sums = [(0_u128, 0_u128); 2];
    for report in &history.reports()[SETTLED..] {
        for region in Region::ALL {
            let side = usize::from(!absent.contains(&region));
            for f in &report.facilities[region.index()] {
                for (m, g) in f.materials.iter().zip(INPUTS[f.kind.index()]) {
                    if *g == good && m.bought > 0 {
                        sums[side].0 += u128::from(m.cost) * u128::from(m.bought);
                        sums[side].1 += u128::from(m.bought);
                    }
                }
            }
        }
    }
    let average = |(paid, units): (u128, u128)| u64::try_from(paid / units.max(1)).unwrap();
    (average(sums[0]), average(sums[1]))
}

/// `months` ay sonra, bölge başına, tesis kimliğiyle sıralı değerler: fiyat,
/// kapasite, iş, kasa, stok ve girdi maliyetleri.
type Start = Vec<Vec<(String, [u64; 5], Vec<u64>)>>;

fn start_by_id(rules: &CompanyRules, months: u32) -> Start {
    let history = play(&scenario("baseline"), rules, months);
    let world = history.last();
    Region::ALL
        .iter()
        .map(|region| {
            let mut plants: Vec<_> = (world.facilities(*region).iter())
                .map(|p| {
                    let c = &p.company;
                    let id = rules.facilities[p.kind.index()].id.clone();
                    let costs = p.materials.iter().map(|m| m.cost).collect();
                    (id, [c.price, c.capacity, c.jobs, c.cash, c.stock], costs)
                })
                .collect();
            plants.sort();
            plants
        })
        .collect()
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(6))]

    /// Türlerin sırası sonucu değiştirmez: kaynağı eksik ağaçta ihracat
    /// talebi, ülke dayanağı, kapalı tesisler, başlangıç ve 12. ayın sonundaki
    /// değerler tesisin kimliğiyle aynıdır (girdi sırası türün kendi sırasıdır).
    #[test]
    fn the_game_does_not_depend_on_the_type_order(
        order in proptest::strategy::Strategy::prop_shuffle(
            proptest::strategy::Just((0..TYPES).collect::<Vec<usize>>())
        )
    ) {
        let rules = absent_rules();
        let shuffled = CompanyRules {
            facilities: order.iter().map(|at| rules.facilities[*at].clone()).collect(),
            ..rules.clone()
        };
        for months in [0, 12] {
            proptest::prop_assert_eq!(start_by_id(&shuffled, months), start_by_id(&rules, months));
        }
    }
}

/// Ege'de 13–90. ay hiç hasat yok, sonra normal: tarlalar bekler, girdilerini
/// satan gübre ve alet tesisleri alıcısız kalıp kapanır; hasat dönünce
/// girdisini yeniden kuramayan pamuk tarlası durur, kapanır ve yeniden kurulur
/// (eskiden tetik 61–120. ay %20 hasattı: tarla kuruyup kapanıyordu; girdi
/// sınırıyla kötü hasat tarlayı artık kapatmıyor). Yapımı süren (iş yeri
/// olmayan) tesis girdi almaz: açılış kasası ilk maaşlara kalır. Eskiden yapım
/// sırasında açılış kasasının tamamı gübre ve alete gidiyor, tesis açıldığı ay
/// maaş ödeyemeyip kapanıyor ve her 8 ayda bir yeniden kuruluyordu (her
/// seferinde kuranın parası).
#[test]
fn a_plant_without_places_buys_no_inputs() {
    let mut event = Event::new("hasatsız", Some(Region::Ege), 13, 90);
    event.supplies_bps[Supply::Food as usize] = 0;
    let s = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let history = play(&s, &rules(), 180);
    let mut refounds = 0;
    for (m, report) in history.reports().iter().enumerate() {
        refounds += report.refounds.len();
        for region in Region::ALL {
            let i = region.index();
            let plants = history.worlds()[m].facilities(region).iter();
            for (k, plant) in plants.enumerate() {
                if plant.company.capacity > 0 {
                    continue;
                }
                let bought: u64 = (report.facilities[i][k].materials.iter())
                    .map(|x| x.bought)
                    .sum();
                assert_eq!(bought, 0, "ay {} {} tür {k}", m + 1, region.name());
            }
        }
    }
    assert!(refounds > 0, "Ege'de bir tesis yeniden kurulmalı");
    assert!(refounds <= 4, "yeniden kuruluş döngüsü: {refounds}");
}

/// Ölçülen ağır durum (2026-12 s10): Ege'de 13–72. ay hasat %10. Eskiden
/// tarlalar düşük verimi kapatmak için bütün kadrosunu tutup kasasını eritiyor,
/// gıda tesisi parasını kâr payına verip girdisiz kalıyordu; Ege'de 11 tesis
/// zincirleme kapanıyordu (gübre 44, pamuk 47, meyve 55, tahıl 64, gıda 67, …).
/// Girdi sınırıyla tarla ancak ürünü toplayacak kadar, gıda tesisi ancak girdisinin
/// yettiği kadar çalışır; kısıtta kâr payı yeniden başlama yedeğini aşmaz. Ege'de
/// 120. aya kadar hiçbir tesis kapanmaz, gıda tesisi hiç durmaz ve hasat
/// dönünce talebini yeniden karşılar.
#[test]
fn a_long_bad_harvest_closes_no_chain() {
    let mut event = Event::new("kötü hasat", Some(Region::Ege), 13, 72);
    event.supplies_bps[Supply::Food as usize] = 1_000;
    let s = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let history = play(&s, &rules(), MONTHS);
    let ege = Region::Ege.index();
    for m in 1..=MONTHS as usize {
        let plants = history.worlds()[m].facilities(Region::Ege).iter();
        for (k, plant) in plants.enumerate() {
            assert!(plant.company.capacity > 0, "ay {m} tür {k} kapandı");
        }
        let food = &history.reports()[m - 1].facilities[ege][FOOD].company;
        assert!(food.staff > 0, "ay {m}: gıda tesisi durdu");
        if m >= 84 {
            let at = (food.sold * 100, food.demand * 95);
            assert!(at.0 >= at.1, "ay {m}: gıda {} / {}", food.sold, food.demand);
        }
    }
}
