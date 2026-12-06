//! Kaydedilmiş hamlelerin yeniden oynatılması: bir oyunun kayıttaki hamleleri
//! (`MonthReport::moves`) emir olarak aynı kapıdan geçince aynı dünya çıkar.

use moneywar_society::Scenario;

use super::*;
use crate::{CompanyRules, Simulation};

const COUNTRY: &str = include_str!("../../scenarios/country.json");
const BASELINE: &str = include_str!("../../../moneywar-society/scenarios/baseline.json");
const TOGETHER: &str = include_str!("../../../moneywar-society/scenarios/together.json");
const MONTHS: u32 = 120;

fn replays(scenario: &str) {
    let scenario = Scenario::from_json(scenario).unwrap();
    let rules = CompanyRules::from_json(COUNTRY).unwrap();
    let simulation = Simulation::new(&scenario, &rules).unwrap();
    let played = simulation.run(MONTHS).unwrap();
    let script: Vec<Vec<Move>> = (played.reports().iter()).map(|r| r.moves.clone()).collect();
    let deals = (script.iter().flatten())
        .filter(|m| m.as_deal().is_some())
        .count();
    assert!(deals > 0, "oyunda hiç kapı hamlesi yok");
    let firms = played.first().firms().len();
    for (month, moves) in script.iter().enumerate() {
        let per_firm = (0..firms).all(|f| {
            (moves.iter())
                .filter(|m| m.firm() == f)
                .any(|m| m.as_deal().is_some() || matches!(m, Move::Hold { .. }))
        });
        assert!(per_firm, "{}. ay: her firmanın işi ya da Hold'u", month + 1);
    }
    let again = (simulation.replaying(Script::new(script.clone())))
        .run(MONTHS)
        .unwrap();
    assert_eq!(played.worlds(), again.worlds(), "aynı hamleler, aynı dünya");
    let replayed: Vec<Vec<Move>> = (again.reports().iter()).map(|r| r.moves.clone()).collect();
    assert_eq!(script, replayed, "yeniden oynatılan ayın kaydı aynı");
}

#[test]
fn replaying_the_recorded_moves_gives_the_same_country_baseline() {
    replays(BASELINE);
}

#[test]
fn replaying_the_recorded_moves_gives_the_same_country_together() {
    replays(TOGETHER);
}
