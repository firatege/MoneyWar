//! Girişimin oyundaki yolu: beş karakterle ülke oyunu, girişim kuralı açık.
//! Her ayın bağımsız denetimleri (para, defter, yaş sırası, zarar, girişim)
//! adımın içinde koşar; adım hata vermeden bitiyorsa her ay para tutmuştur.

use moneywar_society::Scenario;

use super::VentureRules;
use crate::{CompanyRules, FirmRules, MonthReport, Move, Simulation, World, moves::Script};

pub(super) const FIVE: &str = r#"[
  {"name": "atılgan", "payback_months": 144, "bad_payback_months": 180,
   "reserve_bps": 0, "goal": "gain", "prefer": {"deal": "build"}, "coverage_bps": 10000},
  {"name": "temkinli", "payback_months": 64, "bad_payback_months": 80,
   "reserve_bps": 5000, "goal": "payback", "prefer": {"deal": "buy"}, "coverage_bps": 20000},
  {"name": "tarım-gıda uzmanı", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 2500, "goal": "payback",
   "prefer": {"facilities": ["grain_farm", "orchard", "cotton_farm", "food_plant"]}},
  {"name": "Marmaralı", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 2500, "goal": "payback", "prefer": {"regions": ["marmara"]}},
  {"name": "genelci", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 0, "goal": "payback"}
]"#;

/// Testlerin girişim kuralı: atılgan rakipleri görmez ve açığın tamamını
/// kurar; temkinli hepsini hemen görür, yarısını kurar; öbürleri 3 ay gecikmeyle.
pub(super) const VENTURES: &str = r#"{
  "build_months": 12, "missed_months": 3,
  "common": {"trend_bps": 5000, "share_bps": 7500, "see_months": 3},
  "careful": {"trend_bps": 0, "share_bps": 5000, "see_months": 0},
  "careful_payback_months": 64,
  "characters": {
    "atılgan": {"trend_bps": 10000, "share_bps": 10000},
    "temkinli": {"trend_bps": 0, "share_bps": 5000, "see_months": 0}
  }
}"#;

pub(super) fn scenario(name: &str) -> Scenario {
    let json = match name {
        "together" => include_str!("../../../moneywar-society/scenarios/together.json"),
        _ => include_str!("../../../moneywar-society/scenarios/baseline.json"),
    };
    Scenario::from_json(json).unwrap()
}

/// Ülke kuralları, beş karakter, girişim kuralı (`ventures` yoksa kapalı).
pub(super) fn rules(ventures: Option<&str>) -> CompanyRules {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/country.json")).unwrap();
    let firms = rules.firms.clone().map(|f| FirmRules {
        characters: Some(serde_json::from_str(FIVE).unwrap()),
        ..f
    });
    let ventures: Option<VentureRules> = ventures.map(|v| serde_json::from_str(v).unwrap());
    CompanyRules {
        firms,
        ventures,
        ..rules
    }
}

pub(super) fn play(sim: &Simulation, months: u32) -> (Vec<World>, Vec<MonthReport>) {
    let mut world = sim.start();
    let mut worlds = Vec::new();
    let mut reports = Vec::new();
    for _ in 0..months {
        let (next, report) = sim.step(&world).unwrap();
        worlds.push(next.clone());
        world = next;
        reports.push(report);
    }
    (worlds, reports)
}

/// 500 ay, iki senaryo: her ayın denetimleri geçer; aynı kural aynı oyunu
/// verir; girişim yapılır ve biter; firmalar tesisin istediği adıma para vermez
/// (`Build` hamlesi yok); süren girişimler kayıtta.
#[test]
fn a_venture_game_keeps_its_books_for_500_months() {
    for name in ["baseline", "together"] {
        let sim = Simulation::new(&scenario(name), &rules(Some(VENTURES))).unwrap();
        let (worlds, reports) = play(&sim, 500);
        let (again, twice) = play(&sim, 500);
        assert_eq!(
            worlds.last(),
            again.last(),
            "{name}: aynı kural, aynı dünya"
        );
        assert_eq!(
            serde_json::to_string(&reports).unwrap(),
            serde_json::to_string(&twice).unwrap()
        );
        let all = |of: fn(&MonthReport) -> usize| reports.iter().map(of).sum::<usize>();
        assert!(
            all(|r| r.ventures.committed.len()) > 0,
            "{name}: girişim yok"
        );
        assert!(
            all(|r| r.ventures.completed.len()) > 0,
            "{name}: biten girişim yok"
        );
        let builds = (reports.iter().flat_map(|r| &r.moves))
            .filter(|m| matches!(m, Move::Build { .. }))
            .count();
        assert_eq!(builds, 0, "{name}: kurdurma hamlesi kalmamalı");
        let running = |r: &MonthReport| r.ventures.running.len();
        assert!(reports.iter().any(|r| running(r) > 0));
    }
}

/// Kaydedilmiş hamleler (girişimler dahil) aynı kapıdan geçince aynı dünya.
#[test]
fn replaying_recorded_ventures_gives_the_same_world() {
    let sim = Simulation::new(&scenario("baseline"), &rules(Some(VENTURES))).unwrap();
    let (worlds, reports) = play(&sim, 240);
    let script: Vec<Vec<Move>> = reports.iter().map(|r| r.moves.clone()).collect();
    let ventures = (script.iter().flatten())
        .filter(|m| matches!(m, Move::Venture(_)))
        .count();
    assert!(ventures > 0, "kayıtta girişim yok");
    let again = sim.clone().replaying(Script::new(script.clone()));
    let (replayed, re_reports) = play(&again, 240);
    assert_eq!(worlds, replayed, "aynı hamleler, aynı dünya");
    let moves: Vec<Vec<Move>> = re_reports.iter().map(|r| r.moves.clone()).collect();
    assert_eq!(script, moves);
}

/// Kural yokken (anahtar yok) girişim kitabı boş kalır ve kayıtta görünmez.
#[test]
fn without_the_key_nothing_is_ventured() {
    let sim = Simulation::new(&scenario("baseline"), &rules(None)).unwrap();
    let (worlds, reports) = play(&sim, 60);
    assert!(reports.iter().all(|r| r.ventures.is_empty()));
    assert!(worlds.iter().all(|w| w.ventures == super::Book::default()));
    let json = serde_json::to_string(&reports[59]).unwrap();
    assert!(!json.contains("\"ventures\""));
}
