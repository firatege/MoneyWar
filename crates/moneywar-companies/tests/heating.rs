//! İkinci aşama: kömür → ısınma yakıtı → toplumun ısınma arzı, yalnız veriyle.
//! Gönderilen gıda zincirinin (gıda tesisi, tarla) yanına kömür ocağı (bölgenin
//! kömür kaynağı) ve kömürden ısınma yakıtı yapan tesis eklenir; yakıt
//! `Supply::Heating`'i besler, payı temel ihtiyaçtan veriyle gelir.

mod common;

use common::{play, scenario};
use moneywar_companies::{Company, CompanyReport, CompanyRules, History, Kind};
use moneywar_society::{Need, Region, Scenario};

const MONTHS: u32 = 120;
const FOOD: usize = 0;
const FARM: usize = 1;
const FUEL: usize = 2;
const COAL: usize = 3;
const TYPES: usize = 4;

/// Gönderilen kurallar; `goods`/`facilities`/`regions` gıda + ısınma zinciriyle.
/// `share`, yakıtın bir biriminin temel ihtiyaçtaki payı (bps, tam soğukta).
fn rules(share: u32) -> CompanyRules {
    rules_with(share, None)
}

/// `rules` gibi; `coal` verilirse bölge sırasıyla kömür verimi (bps) onunla
/// değişir, tahıl verimi aynı kalır.
fn rules_with(share: u32, coal: Option<[u32; Region::COUNT]>) -> CompanyRules {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../scenarios/food.json")).unwrap();
    let chain = CHAIN.replace("SHARE", &share.to_string());
    let mut chain: serde_json::Value = serde_json::from_str(&chain).unwrap();
    if let Some(coal) = coal {
        let regions = chain["regions"].as_object_mut().unwrap();
        for (key, bps) in REGION_KEYS.iter().zip(coal) {
            regions[*key]["coal"]["yield_bps"] = bps.into();
        }
    }
    let mut json = shipped.as_object().unwrap().clone();
    for key in ["goods", "facilities", "regions"] {
        json.insert(key.to_owned(), chain[key].clone());
    }
    CompanyRules::from_json(&serde_json::Value::Object(json).to_string()).unwrap()
}

/// Verideki bölge anahtarları, bölge sırasıyla.
const REGION_KEYS: [&str; Region::COUNT] = [
    "marmara",
    "ege",
    "akdeniz",
    "ic_anadolu",
    "karadeniz",
    "dogu_anadolu",
    "guneydogu_anadolu",
];

const CHAIN: &str = r#"{
  "goods": [
    { "id": "food", "name": "gıda", "trade": "local", "feeds": { "supply": "food" } },
    { "id": "grain", "name": "tahıl", "trade": { "freight": 15 } },
    { "id": "heating_fuel", "name": "ısınma yakıtı", "trade": "local",
      "feeds": { "supply": "heating", "essentials_bps": SHARE } },
    { "id": "coal", "name": "kömür", "trade": { "freight": 40 } }
  ],
  "facilities": [
    { "id": "food_plant", "name": "gıda tesisi", "output": "food",
      "inputs": [ { "good": "grain", "amount_bps": 10000 } ],
      "output_per_worker": 28, "outside_cost": 328, "job": "general", "core_crew": 6,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "farm", "name": "tarla", "output": "grain",
      "output_per_worker": 56, "outside_cost": 200, "job": "general", "core_crew": 0,
      "resource": "grain", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "fuel_plant", "name": "yakıt deposu", "output": "heating_fuel",
      "inputs": [ { "good": "coal", "amount_bps": 10000 } ],
      "output_per_worker": 150, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "coal_mine", "name": "kömür ocağı", "output": "coal",
      "output_per_worker": 120, "outside_cost": 100, "job": "general", "core_crew": 2,
      "resource": "coal",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } }
  ],
  "regions": {
    "marmara":           { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 6000 } },
    "ege":               { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 8000 } },
    "akdeniz":           { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 7000 } },
    "ic_anadolu":        { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 9000 } },
    "karadeniz":         { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 15000 } },
    "dogu_anadolu":      { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 11000 } },
    "guneydogu_anadolu": { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 5000 } }
  }
}"#;

/// Gıda dışı temel ihtiyacın (baseline 24 − ~11,6 TL) dörtte biri tam soğukta
/// ısınmaya: 2.500 bps (plan 6.3.2'nin örneği; bkz. `goods-chains-plan.md`).
const SHARE: u32 = 2_500;

/// Bir tesisin malı ve kasası, ay başından ay sonuna.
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

/// Bir ayın bir bölgesi: her tesisin malı ve kasası tutar; hanelere gıda ve
/// yakıt satılır; toplumun ısınma arzı yakıtın ay başı stoğudur ve ısınma
/// ihtiyacı ⌈burada olan × soğukluk⌉'tur (gıda ihtiyacı burada olandır).
fn check_month(history: &History, m: usize, region: Region, cold: u32) {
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
    let markets = &report.regions[i].markets;
    let goods: Vec<usize> = markets.iter().map(|m| m.good.index()).collect();
    assert_eq!(goods, vec![FOOD, FUEL], "{at}");
    let (food, fuel) = (&markets[0], &markets[1]);
    let needs = &report.society.wellbeing[i].needs;
    let heating = &needs[Need::Heating as usize];
    assert_eq!(heating.supplied, fuel.available, "{at}: arz yakıttan");
    assert_eq!(heating.needed, fuel.needed, "{at}");
    let expected = (u128::from(food.needed) * u128::from(cold)).div_ceil(10_000);
    assert_eq!(u128::from(fuel.needed), expected, "{at}: soğukluk");
    let eb = u128::from(report.society.income[i].essentials_bps);
    let demand = u128::from(fuel.needed) * eb / 10_000;
    assert_eq!(
        u128::from(fuel.demand),
        demand,
        "{at}: talep paranın yettiği"
    );
}

fn colds(s: &Scenario) -> [u32; Region::COUNT] {
    Region::ALL.map(|r| s.region(r).living.cold_bps)
}

/// Bir türün oyun boyunca toplamı.
fn total(history: &History, kind: usize, value: fn(&CompanyReport) -> u64) -> u64 {
    (history.reports().iter())
        .flat_map(|r| r.facilities.iter().map(move |f| value(&f[kind].company)))
        .sum()
}

/// 24. aydan sonra bir pazarın en düşük karşılaması (ay başı stok / ihtiyaç).
fn lowest_coverage(history: &History, good: usize) -> u64 {
    (history.reports()[24..].iter())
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

/// 24. aydan sonra gıdanın ortalama fiyatı.
fn food_price(history: &History) -> u64 {
    let prices: Vec<u64> = (history.reports()[24..].iter())
        .flat_map(|r| r.regions.iter().map(|r| r.markets[0].price))
        .collect();
    prices.iter().sum::<u64>() / prices.len() as u64
}

/// "away" senaryosu (soğukluk 4.500/3.000/2.000/7.000/5.000/9.000/4.000), 120
/// ay: kodun aylık defter denetimi ve testin bağımsız mal/kasa hesabı tutar;
/// yakıt üretilip satılır, kömür kullanılır ve taşınır; toplumun ısınma arzı
/// yakıttandır; ihtiyaç ve talep her bölgenin soğukluğunu izler (soğuk bölge
/// kişi başı daha çok alır); gıda bozulmaz.
#[test]
fn heating_runs_from_data_alone() {
    let s = scenario("away");
    let history = play(&s, &rules(SHARE), MONTHS);
    let cold = colds(&s);
    for m in 0..history.reports().len() {
        for region in Region::ALL {
            check_month(&history, m, region, cold[region.index()]);
        }
    }
    let made = total(&history, FUEL, |r| r.produced);
    let sold = total(&history, FUEL, |r| r.sold);
    let coal = total(&history, COAL, |r| r.produced);
    let moved = (history.reports().iter().flat_map(|r| &r.routes))
        .filter(|r| r.good == Kind::RAW || r.good.index() == COAL)
        .count();
    println!("yakıt üretim {made}, satış {sold}; kömür {coal}; gönderi {moved}");
    assert!(made > 0 && sold > 0 && coal > 0);
    assert!(total(&history, FARM, |r| r.produced) > 0);
    // Kişi başı satış, 24. aydan sonra: soğukluk sırasıyla artar.
    let per_person = Region::ALL.map(|region| {
        let i = region.index();
        let (fuel, people): (u64, u64) = (history.reports()[24..].iter())
            .map(|r| (r.regions[i].markets[1].sold, r.regions[i].markets[0].needed))
            .fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
        fuel * 10_000 / people
    });
    println!("soğukluk {cold:?}, kişi başı yakıt (bps) {per_person:?}");
    let mut order: Vec<usize> = (0..Region::COUNT).collect();
    order.sort_by_key(|i| cold[*i]);
    assert!(
        order
            .windows(2)
            .all(|w| per_person[w[0]] < per_person[w[1]]),
        "soğuk bölge kişi başı daha çok yakıt alır"
    );
    let (heat, food) = (
        lowest_coverage(&history, FUEL),
        lowest_coverage(&history, FOOD),
    );
    println!("en düşük karşılama: yakıt {heat} bps, gıda {food} bps");
    assert!(heat >= 9_500 && food >= 9_500);
}

/// Aynı senaryoda gıda sonuçları ısınma zinciri eklenince bozulmaz: en düşük
/// gıda stoğu ≥ %95 kalır, ortalama gıda fiyatı yalnız gıdalı oyundan en çok
/// %2 farklıdır (temel ihtiyaç bedeli yakıtla değişir, gıda zinciri aynıdır).
#[test]
fn food_is_not_broken_by_heating() {
    for name in ["baseline", "away"] {
        let s = scenario(name);
        let with = play(&s, &rules(SHARE), MONTHS);
        let without = play(&s, &common::rules(), MONTHS);
        let (a, b) = (food_price(&with), food_price(&without));
        let (low_a, low_b) = (
            lowest_coverage(&with, FOOD),
            lowest_coverage(&without, FOOD),
        );
        println!("{name}: gıda fiyatı {a} / {b}, en düşük gıda stoğu {low_a} / {low_b}");
        assert!(a.abs_diff(b) * 50 <= b, "{name}: gıda fiyatı");
        assert!(low_a >= 9_500, "{name}: gıda stoğu");
    }
}

/// Kömürü düzensiz dağılmış ülke (toplam 70.000 bps): Marmara 1.500 (en
/// yoksul), Karadeniz 25.000 (en zengin). Baseline'da bütün bölgelerin temel
/// ihtiyacı ve soğukluğu aynıdır; fark yalnız kömürdür.
const UNEVEN_COAL: [u32; Region::COUNT] = [1_500, 15_000, 5_000, 10_000, 25_000, 5_000, 8_500];

/// Kalibrasyon girdiyi ülkedeki en ucuz başlangıç fiyatı + taşıma ile fiyatlar:
/// kömürü kıt bölgede (verim 1.500) oyun başlar; 120 ayda en yoksul bölgede
/// yakıtın ortalama fiyatı en zengininkinden düşük değildir; hesaplar her ay
/// tutar.
#[test]
fn a_coal_poor_region_starts_and_pays_no_less_for_fuel() {
    let s = scenario("baseline");
    let history = play(&s, &rules_with(SHARE, Some(UNEVEN_COAL)), MONTHS);
    let cold = colds(&s);
    for m in 0..history.reports().len() {
        for region in Region::ALL {
            check_month(&history, m, region, cold[region.index()]);
        }
    }
    let fuel_price = |region: Region| {
        let prices: Vec<u64> = (history.reports().iter())
            .map(|r| r.regions[region.index()].markets[1].price)
            .collect();
        prices.iter().sum::<u64>() / prices.len() as u64
    };
    let (poor, rich) = (fuel_price(Region::Marmara), fuel_price(Region::Karadeniz));
    println!("ortalama yakıt fiyatı: en yoksul {poor}, en zengin {rich}");
    assert!(
        poor >= rich,
        "kömürü kıt bölgede yakıt daha ucuz: {poor} < {rich}"
    );
}
