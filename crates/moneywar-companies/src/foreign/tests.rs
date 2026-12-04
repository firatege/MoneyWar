//! Dış pazarların fiyat hareketi, teklifleri ve doğrulaması.

use super::*;

fn shipped() -> CompanyRules {
    CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap()
}

/// Gönderilen kurallar + bir pazar: Avrupa tahıl satar (Marmara 2, Ege 3 adım).
fn foreign_json() -> serde_json::Value {
    serde_json::json!({
        "gateways": ["marmara", "ege"],
        "office": { "import_margin_bps": 500, "export_margin_bps": 500,
                    "gap_use_bps": 20000, "max_export_bps": 5000 },
        "tariffs": { "default": { "import_bps": 1000, "export_bps": 0 } },
        "markets": [ { "id": "europe", "name": "Avrupa",
                       "steps": { "marmara": 2, "ege": 3 },
                       "sells": { "grain": { "price_bps": 9000, "depth_bps": 2000 } } } ]
    })
}

fn with(change: impl FnOnce(&mut serde_json::Value)) -> CompanyRules {
    let mut json = foreign_json();
    change(&mut json);
    CompanyRules {
        foreign: Some(serde_json::from_value(json).unwrap()),
        ..shipped()
    }
}

fn rejected(change: impl FnOnce(&mut serde_json::Value)) -> bool {
    matches!(with(change).validate(), Err(CompanyError::InvalidRules(_)))
}

#[test]
fn the_example_is_valid() {
    with(|_| {}).validate().unwrap();
    // Pazarsız dış ticaret de geçerlidir (oyun dış ticaretsizdir).
    with(|j| j["markets"] = serde_json::json!([]))
        .validate()
        .unwrap();
}

#[test]
fn foreign_trade_needs_inter_region_trade() {
    let rules = CompanyRules {
        trade: None,
        ..with(|_| {})
    };
    assert!(matches!(
        rules.validate(),
        Err(CompanyError::InvalidRules(_))
    ));
}

#[test]
fn gateways_are_known_unique_and_present() {
    assert!(rejected(|j| j["gateways"] = serde_json::json!([])));
    assert!(rejected(
        |j| j["gateways"] = serde_json::json!(["marmara", "atlantis"])
    ));
    assert!(rejected(
        |j| j["gateways"] = serde_json::json!(["marmara", "marmara", "ege"])
    ));
}

#[test]
fn market_steps_are_gateways_and_in_range() {
    let steps =
        |v: serde_json::Value| move |j: &mut serde_json::Value| j["markets"][0]["steps"] = v;
    assert!(rejected(steps(serde_json::json!({}))));
    assert!(rejected(steps(serde_json::json!({ "akdeniz": 2 }))));
    assert!(rejected(steps(serde_json::json!({ "marmara": 0 }))));
    assert!(rejected(steps(serde_json::json!({ "marmara": 21 }))));
}

#[test]
fn market_goods_are_traded_and_on_one_side() {
    let m =
        |f: fn(&mut serde_json::Value)| move |j: &mut serde_json::Value| f(&mut j["markets"][0]);
    assert!(rejected(m(
        |m| m["sells"] = serde_json::json!({ "food": { "price_bps": 1, "depth_bps": 1 } })
    )));
    assert!(rejected(m(
        |m| m["sells"] = serde_json::json!({ "salt": { "price_bps": 1, "depth_bps": 1 } })
    )));
    assert!(rejected(m(|m| m["buys"] = m["sells"].clone())));
    assert!(rejected(m(|m| m["sells"] = serde_json::json!({}))));
}

#[test]
fn quote_numbers_are_in_range() {
    let quote = |price: u32, depth: u32| {
        move |j: &mut serde_json::Value| {
            j["markets"][0]["sells"]["grain"] =
                serde_json::json!({ "price_bps": price, "depth_bps": depth });
        }
    };
    assert!(rejected(quote(0, 100)));
    assert!(rejected(quote(100_001, 100)));
    assert!(rejected(quote(100, 100_001)));
    assert!(!rejected(quote(100_000, 0)));
}

#[test]
fn moves_are_in_range_and_shocks_do_not_overlap() {
    let moves =
        |v: serde_json::Value| move |j: &mut serde_json::Value| j["markets"][0]["moves"] = v;
    assert!(rejected(moves(
        serde_json::json!({ "trend_yearly_bps": 5001 })
    )));
    assert!(rejected(moves(
        serde_json::json!({ "cycle": { "amplitude_bps": 10000, "period_months": 24 } })
    )));
    assert!(rejected(moves(
        serde_json::json!({ "cycle": { "amplitude_bps": 100, "period_months": 11 } })
    )));
    assert!(rejected(moves(
        serde_json::json!({ "shocks": [ { "from": 10, "to": 9, "bps": 100 } ] })
    )));
    assert!(rejected(moves(
        serde_json::json!({ "shocks": [ { "from": 1, "to": 9, "bps": 0 } ] })
    )));
    assert!(rejected(moves(serde_json::json!({ "shocks": [
        { "from": 1, "to": 9, "bps": 100 }, { "from": 9, "to": 12, "bps": 100 } ] }))));
    assert!(!rejected(moves(
        serde_json::json!({ "trend_yearly_bps": -5000,
        "cycle": { "amplitude_bps": 9999, "period_months": 600 },
        "shocks": [ { "from": 1, "to": 9, "bps": 100 }, { "from": 10, "to": 12, "bps": 100 } ] })
    )));
}

#[test]
fn tariffs_and_office_are_in_range() {
    assert!(rejected(
        |j| j["tariffs"]["default"]["import_bps"] = 100_001.into()
    ));
    assert!(rejected(
        |j| j["tariffs"]["goods"] =
            serde_json::json!({ "food": { "import_bps": 1, "export_bps": 0 } })
    ));
    assert!(rejected(|j| j["office"]["import_margin_bps"] = 5_001.into()));
    assert!(rejected(|j| j["office"]["export_margin_bps"] = 5_001.into()));
    assert!(rejected(|j| j["office"]["gap_use_bps"] = 1_000_001.into()));
    assert!(rejected(|j| j["office"]["max_export_bps"] = 10_001.into()));
}

#[test]
fn market_ids_are_unique() {
    assert!(rejected(|j| {
        let first = j["markets"][0].clone();
        j["markets"].as_array_mut().unwrap().push(first);
    }));
}

#[test]
fn unknown_fields_are_rejected() {
    let mut json = foreign_json();
    json["office"]["bonus"] = 1.into();
    assert!(serde_json::from_value::<ForeignRules>(json).is_err());
}

fn no_phase(_: u32) -> u32 {
    0
}

#[test]
fn a_fixed_price_does_not_move() {
    let moves = MoveRules::default();
    assert!((1..600).all(|m| movement(&moves, m, no_phase) == 10_000));
}

/// Eğilim 12 ayda bir basamakla bileşiktir.
#[test]
fn a_trend_compounds_every_twelve_months() {
    let moves = MoveRules {
        trend_yearly_bps: 1_000,
        ..MoveRules::default()
    };
    assert_eq!(movement(&moves, 11, no_phase), 10_000);
    assert_eq!(movement(&moves, 12, no_phase), 11_000);
    assert_eq!(movement(&moves, 23, no_phase), 11_000);
    assert_eq!(movement(&moves, 24, no_phase), 12_100);
    let falling = MoveRules {
        trend_yearly_bps: -5_000,
        ..MoveRules::default()
    };
    // Kırpılır: en az %1.
    assert_eq!(movement(&falling, 600, no_phase), 100);
}

/// Üçgen dalga: evre 0'da −genlik, yarıda +genlik; tamsayı ve simetrik.
#[test]
fn a_cycle_is_a_triangle_wave() {
    let moves = MoveRules {
        cycle: Some(Cycle {
            amplitude_bps: 800,
            period_months: 84,
        }),
        ..MoveRules::default()
    };
    let at = |m| movement(&moves, m, no_phase);
    assert_eq!((at(0), at(42), at(84)), (9_200, 10_800, 9_200));
    assert_eq!((at(21), at(63)), (10_000, 10_000));
    let shifted = |m| movement(&moves, m, |_| 42);
    assert_eq!(shifted(0), 10_800);
}

#[test]
fn a_shock_multiplies_only_its_months() {
    let moves = MoveRules {
        shocks: vec![Shock {
            from: 157,
            to: 160,
            bps: 30_000,
        }],
        ..MoveRules::default()
    };
    let at = |m| movement(&moves, m, no_phase);
    assert_eq!(
        (at(156), at(157), at(160), at(161)),
        (10_000, 30_000, 30_000, 10_000)
    );
    let huge = MoveRules {
        shocks: vec![Shock {
            from: 1,
            to: 2,
            bps: 100_000,
        }],
        trend_yearly_bps: 5_000,
        ..MoveRules::default()
    };
    assert_eq!(movement(&huge, 1, no_phase), 100_000);
}

fn compiled(rules: &CompanyRules, reference: u64, usage: u64) -> Foreign {
    let n = rules.facilities.len();
    Foreign::new(
        rules,
        (vec![Some(reference); n], vec![usage; n]),
        vec![Some(15); n],
    )
    .unwrap()
    .unwrap()
}

/// Kapıdaki fiyat dayanak × pay × kapı bölgesinin sepet endeksidir; dış taşıma
/// adım × malın bir adım ücretidir; derinlik başlangıç kullanımının payıdır.
#[test]
fn a_quote_prices_each_gate_by_its_own_index() {
    let rules = with(|_| {});
    let foreign = compiled(&rules, 1_000, 5_000);
    let mut index = [(100, 100); N];
    index[1] = (120, 100);
    let quotes = foreign.quotes(Kind::RAW, 7, &index).unwrap();
    assert_eq!(quotes.len(), 1);
    let q = &quotes[0];
    assert_eq!((q.partner, q.side, q.depth), (0, Side::Sells, 1_000));
    let gates: Vec<(usize, u64, u64)> =
        q.gates.iter().map(|g| (g.region, g.price, g.sea)).collect();
    assert_eq!(gates, [(0, 900, 30), (1, 1_080, 45)]);
    assert!(foreign.quotes(Kind::FOOD, 7, &index).unwrap().is_empty());
}

/// Başlangıç varışı: en ucuz kapı, gümrük dahil, + bir adım taşıma.
#[test]
fn the_start_landing_is_the_cheapest_gate_with_tariff_and_a_step() {
    let foreign = compiled(&with(|_| {}), 1_000, 5_000);
    // 900 + 30 = 930; %10 gümrük 93; + 15.
    assert_eq!(foreign.start_landed(Kind::RAW).unwrap(), Some(1_038));
    assert_eq!(foreign.start_landed(Kind::FOOD).unwrap(), None);
}

#[test]
fn an_empty_market_list_has_no_foreign_trade() {
    let rules = with(|j| j["markets"] = serde_json::json!([]));
    assert!(
        Foreign::new(&rules, (vec![], vec![]), vec![])
            .unwrap()
            .is_none()
    );
}

/// Aynı tohum aynı evreyi verir.
#[test]
fn the_cycle_phase_comes_from_the_seed() {
    let rules = with(|j| {
        j["markets"][0]["moves"] =
            serde_json::json!({ "cycle": { "amplitude_bps": 800, "period_months": 84 } });
    });
    let a = compiled(&rules, 1_000, 5_000);
    let b = compiled(&rules, 1_000, 5_000);
    let index = [(1, 1); N];
    let prices = |f: &Foreign| -> Vec<u64> {
        (1..90)
            .map(|m| f.quotes(Kind::RAW, m, &index).unwrap()[0].gates[0].price)
            .collect()
    };
    assert_eq!(prices(&a), prices(&b));
    assert!(prices(&a).iter().any(|p| *p != prices(&a)[0]));
}
