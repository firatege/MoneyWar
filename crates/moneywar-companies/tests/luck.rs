//! Tohum ve şans (`luck`; `docs/company-rivals-plan.md`, "Tohum ve şans"), ülke
//! senaryosunda. Anahtar yokken oyun aynıdır (iz kaydı `company-trace check`
//! ile ayrıca sınanır).

mod common;

use common::{play, scenario};
use moneywar_companies::{
    CompanyRules, EventKind, HarvestLuck, History, Kind, LuckRules, ShockRules, StartLuck, events,
};

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../scenarios/country.json")).unwrap()
}

fn shocks(bad_bps: u32, good_bps: u32, size: (u32, u32), months: (u32, u32)) -> ShockRules {
    ShockRules {
        period_months: 12,
        bad_bps,
        good_bps,
        min_bps: size.0,
        max_bps: size.1,
        min_months: months.0,
        max_months: months.1,
    }
}

/// Ülke kuralları, tohum `seed` ve bütün şansla (ölçülen değerler).
fn lucky(seed: u64) -> CompanyRules {
    let luck = LuckRules {
        start: Some(StartLuck {
            yield_bps: 2_000,
            size_bps: 2_000,
        }),
        harvest: Some(HarvestLuck {
            facilities: vec!["grain_farm".into(), "orchard".into(), "cotton_farm".into()],
            shocks: shocks(1_500, 1_500, (1_000, 3_000), (12, 12)),
        }),
        foreign: Some(shocks(1_000, 1_000, (2_000, 4_000), (6, 12))),
    };
    CompanyRules {
        luck: Some(luck),
        ..country()
    }
    .with_seed(seed)
}

fn text(h: &History) -> String {
    serde_json::to_string(h.reports()).unwrap()
}

/// Aynı tohum aynı oyunu, farklı tohum farklı oyunu verir; başlangıç da farklıdır.
#[test]
fn the_seed_decides_the_game() {
    let s = scenario("baseline");
    let a = play(&s, &lucky(5), 120);
    assert_eq!(text(&a), text(&play(&s, &lucky(5), 120)));
    let b = play(&s, &lucky(6), 120);
    assert_ne!(text(&a), text(&b));
    assert_ne!(a.worlds()[0], b.worlds()[0]);
}

/// Boş şans kuralı oyunu değiştirmez; tohum vermek bugünkü tohumla aynıdır.
#[test]
fn empty_luck_changes_nothing() {
    let s = scenario("together");
    let plain = play(&s, &country(), 60);
    let empty = CompanyRules {
        luck: Some(LuckRules {
            start: None,
            harvest: None,
            foreign: None,
        }),
        ..country()
    };
    assert_eq!(text(&plain), text(&play(&s, &empty, 60)));
    assert_eq!(text(&plain), text(&play(&s, &country().with_seed(47), 60)));
    assert!(plain.reports().iter().all(|r| r.luck.is_empty()));
}

/// Şanslı 500 aylık oyun her ayın denetimlerinden geçer (para ve mal tutar);
/// süren şoklar kayıtta, başlayanlar olay olarak görünür; kuraklık, bereketli yıl
/// ve dış şokun üçü de olur; şok çarpanları sınırda.
#[test]
fn a_lucky_game_keeps_its_books_and_logs_its_shocks() {
    let h = play(&scenario("baseline"), &lucky(11), 500);
    let mut seen = [0usize; 3];
    let mut prev = None;
    for r in h.reports() {
        let month = r.society.month;
        for e in events(prev, r).unwrap() {
            let at = [
                EventKind::Drought,
                EventKind::Bumper,
                EventKind::ForeignShock,
            ];
            if let Some(k) = at.iter().position(|k| *k == e.kind) {
                seen[k] += 1;
                assert_eq!(e.actor.code(), "world");
            }
        }
        for s in &r.luck.harvests {
            assert!(s.spell.from <= month && month <= s.spell.to);
            assert!((7_000..=13_000).contains(&s.spell.bps) && s.spell.bps != 10_000);
        }
        for s in &r.luck.foreign {
            assert!(s.spell.from <= month && month <= s.spell.to);
            assert!((6_000..=14_000).contains(&s.spell.bps) && s.spell.bps != 10_000);
        }
        prev = Some(r);
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// Kuraklık geçici bir kıtlıktır (`harvest_hold`): kötü hasadın tuttuğu satış
/// beklenen talebi düşürmez, hasat dönünce üretim de döner. Tohum 4'te bütün şansla
/// (kural yokken gıda bir bölgede 135 ay üst üste ihtiyacın %95'inin altındaydı)
/// hiçbir bölgede gıda stoğu, yerleşmeden sonra, bir kuraklık yılı ve bir yıl
/// toparlanmadan (24 ay) uzun süre ihtiyacın %95'inin altında kalmaz.
#[test]
fn a_drought_does_not_starve_a_region_for_good() {
    const LONGEST: u32 = 24;
    let rules = CompanyRules {
        harvest_hold: true,
        ..lucky(4)
    };
    let h = play(&scenario("baseline"), &rules, 500);
    let mut runs = [0_u32; 7];
    let mut droughts = 0;
    for r in h.reports().iter().skip(24) {
        droughts += r
            .luck
            .harvests
            .iter()
            .filter(|s| s.spell.bps < 10_000)
            .count();
        for (run, region) in runs.iter_mut().zip(&r.regions) {
            let food = region.markets.iter().find(|m| m.good == Kind::FOOD);
            let is_short = food.is_some_and(|f| f.available * 10_000 < f.needed * 9_500);
            *run = if is_short { *run + 1 } else { 0 };
            let month = r.society.month;
            assert!(
                *run <= LONGEST,
                "ay {month}: gıda {run} aydır %95'in altında"
            );
        }
    }
    assert!(droughts > 0, "oyunda kuraklık yok");
}
