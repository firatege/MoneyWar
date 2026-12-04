//! Kanonik izin hızlı alt kümesi: 10 hazır senaryo, gönderilen kurallar, 120 ay.
//! Tam denetim (100 geçmiş × 500 ay) ağır iştir:
//! `nice -n 19 cargo run --release -j 6 -p moneywar-companies --bin company-trace -- check`.

use moneywar_companies::{
    CompanyRules,
    trace::{Game, SCENARIOS, country_games, country_rule_sets, games, rule_sets, trace_game},
};
use serde_json::Value;

const RECORD: &str = include_str!("../worlds/trace.json");
const COUNTRY_RECORD: &str = include_str!("../worlds/trace-country.json");

#[test]
fn the_quick_trace_matches_the_record() {
    let [shipped, _] = rule_sets().unwrap();
    check_quick(RECORD, &games().unwrap(), &shipped);
}

/// Ülke senaryosunun hızlı alt kümesi (`worlds/trace-country.json`): 10 senaryo,
/// firmalı, 120 ay.
#[test]
fn the_quick_country_trace_matches_the_record() {
    let [country, _] = country_rule_sets().unwrap();
    check_quick(COUNTRY_RECORD, &country_games().unwrap(), &country);
}

fn check_quick(record: &str, games: &[Game], shipped: &CompanyRules) {
    let record: Value = serde_json::from_str(record).unwrap();
    let months = u32::try_from(record["quick_months"].as_u64().unwrap()).unwrap();
    let quick = record["quick"].as_array().unwrap();
    assert_eq!(quick.len(), SCENARIOS.len());
    let differ: Vec<String> = (games.iter().zip(quick))
        .filter_map(|(game, expected)| {
            assert_eq!(expected["name"], game.name.as_str());
            let hash = trace_game(&game.scenario, shipped, months, false)
                .unwrap()
                .hash();
            let found = format!("{hash:016x}");
            (expected["firms"] != found.as_str()).then(|| format!("{} {found}", game.name))
        })
        .collect();
    assert!(differ.is_empty(), "iz değişti: {differ:?}");
}

/// İz kararlıdır ve metniyle karması tutarlıdır: metni yeniden karmak aynı sayıyı verir.
#[test]
fn the_trace_text_hashes_to_the_trace_hash() {
    let games = games().unwrap();
    let [shipped, _] = rule_sets().unwrap();
    let a = trace_game(&games[2].scenario, &shipped, 13, true).unwrap();
    let b = trace_game(&games[2].scenario, &shipped, 13, false).unwrap();
    let text = a.text().unwrap();
    let again = moneywar_companies::trace::fnv1a(0xcbf2_9ce4_8422_2325, text.as_bytes());
    assert_eq!((a.hash(), b.hash()), (again, again));
    assert_eq!(text.lines().filter(|l| l.starts_with("month ")).count(), 14);
}

/// FNV-1a 64'ün bilinen değerleri.
#[test]
fn fnv1a_matches_the_reference_values() {
    use moneywar_companies::trace::fnv1a;
    let offset = 0xcbf2_9ce4_8422_2325;
    assert_eq!(fnv1a(offset, b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(offset, b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a(offset, b"foobar"), 0x8594_4171_f739_67e8);
}
