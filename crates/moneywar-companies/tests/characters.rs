//! Firma karakterleri (`firms.characters`; `docs/company-rivals-plan.md`, "Firma
//! karakterleri"), ülke senaryosunda. Anahtar yokken oyun aynıdır (iz kaydı
//! `company-trace check` ile ayrıca sınanır); bugünkü kuralın karakteri de oyunu
//! değiştirmez.

mod common;

use common::{play, scenario};
use moneywar_companies::{CharacterRules, CompanyRules, FirmRules, History};

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../scenarios/country.json")).unwrap()
}

/// Ölçülen beş karakter, firma sırasıyla.
const FIVE: &str = r#"[
  {"name": "atılgan", "payback_months": 144, "bad_payback_months": 180,
   "reserve_bps": 0, "goal": "gain", "prefer": {"deal": "build"}},
  {"name": "temkinli", "payback_months": 64, "bad_payback_months": 80,
   "reserve_bps": 5000, "goal": "payback", "prefer": {"deal": "buy"}},
  {"name": "tarım-gıda uzmanı", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 2500, "goal": "payback",
   "prefer": {"facilities": ["grain_farm", "orchard", "cotton_farm", "food_plant"]}},
  {"name": "Marmaralı", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 2500, "goal": "payback", "prefer": {"regions": ["marmara"]}},
  {"name": "genelci", "payback_months": 96, "bad_payback_months": 120,
   "reserve_bps": 0, "goal": "payback"}
]"#;

fn with(characters: Vec<CharacterRules>) -> CompanyRules {
    let rules = country();
    let firms = (rules.firms.clone()).map(|f| FirmRules {
        characters: Some(characters),
        ..f
    });
    CompanyRules { firms, ..rules }
}

fn five() -> Vec<CharacterRules> {
    serde_json::from_str(FIVE).unwrap()
}

fn text(h: &History) -> String {
    serde_json::to_string(h.reports()).unwrap()
}

/// Bugünkü ortak kuralın karakteri (96 / 120 ay, yedeksiz, en kısa geri ödeme,
/// tercihsiz) her firmada: oyun karaktersiz oyunla bit bit aynı.
#[test]
fn the_plain_character_changes_nothing() {
    let plain: CharacterRules = serde_json::from_str(
        r#"{"name": "bugünkü", "payback_months": 96, "bad_payback_months": 120,
            "reserve_bps": 0, "goal": "payback"}"#,
    )
    .unwrap();
    let s = scenario("together");
    let today = play(&s, &country(), 120);
    assert_eq!(text(&today), text(&play(&s, &with(vec![plain; 5]), 120)));
}

/// Beş karakterle 500 ay: her ayın denetimi (para, mal, işlemlerin karar
/// kodundan bağımsız yeniden kuruluşu; karakterin sınırı ve yedeği dahil) geçer;
/// aynı kural aynı oyunu verir; her işin geri ödemesi işi yapan firmanın kendi
/// sınırının içindedir; karakterler oyunu değiştirir.
#[test]
fn five_characters_play_500_months_within_their_limits() {
    let rules = with(five());
    let limits: Vec<u32> = five().iter().map(|c| c.payback_months).collect();
    let s = scenario("baseline");
    let game = play(&s, &rules, 500);
    assert_eq!(text(&game), text(&play(&s, &rules, 500)));
    let mut deals = [0usize; 5];
    for r in game.reports() {
        for p in &r.purchases {
            assert!(p.payback <= limits[p.firm], "{p:?}");
            deals[p.firm] += 1;
        }
        for b in &r.builds {
            assert!(b.payback <= limits[b.firm], "{b:?}");
            deals[b.firm] += 1;
        }
    }
    assert!(deals.iter().all(|n| *n > 0), "{deals:?}");
    assert_ne!(text(&game), text(&play(&s, &country(), 500)));
}
