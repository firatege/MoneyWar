use super::*;
use crate::state::tariff::{Lane, Seen, Step, Watch, is_beaten, is_undercut, review};

const OIL: Kind = Kind::at(6);

fn policy() -> TariffPolicy {
    TariffPolicy {
        max_bps: 5_000,
        ..rules::DRY_RUN
    }
}

fn lane() -> Lane {
    Lane {
        good: OIL,
        low: 0,
        high: 5_000,
        start: 1_000,
    }
}

/// Ege'nin alıcıları malın `abroad`'unu yurt dışından, `inland`'ini başka
/// bölgelerden alıyor; yurt dışı varışı Ege'nin açık üreticisinden ucuz.
fn ege(abroad: u64, inland: u64) -> Seen {
    let mut seen = Seen {
        demand: 1_000,
        undercut: 1 << 1,
        ..Seen::default()
    };
    seen.bought[1] = 1_000;
    seen.abroad[1] = abroad;
    seen.inland[1] = inland;
    seen
}

fn beaten() -> Seen {
    ege(500, 100)
}

/// Talebin %10'u karşılanmıyor.
fn scarce() -> Seen {
    Seen {
        demand: 1_000,
        unmet: 100,
        ..Seen::default()
    }
}

fn watch(window: Seen, last: Option<Step>, run: u32) -> Watch {
    Watch {
        window,
        last,
        run,
        signal: None,
    }
}

/// Son yenilme sinyali `signal` ayında yanmış dönem.
fn signalled(window: Seen, last: Option<Step>, signal: u32) -> Watch {
    Watch {
        signal: Some(signal),
        ..watch(window, last, 1)
    }
}

fn decide(current: u32, w: &Watch, month: u32) -> (u32, Outcome) {
    let (after, _, record) = review(&policy(), (lane(), true), (current, w), month);
    assert_eq!((record.before, record.after), (current, after));
    (after, record.outcome)
}

#[test]
fn a_producer_beaten_by_imports_raises_the_tariff_one_step() {
    assert_eq!(
        decide(1_000, &watch(beaten(), None, 0), 6),
        (1_500, Outcome::Raised)
    );
    assert_eq!(
        decide(4_800, &watch(beaten(), None, 0), 6),
        (5_000, Outcome::Raised)
    );
    assert_eq!(
        decide(5_000, &watch(beaten(), None, 0), 6),
        (5_000, Outcome::AtBound)
    );
}

#[test]
fn a_shortage_lowers_the_tariff_one_step_down_to_the_floor() {
    assert_eq!(
        decide(1_000, &watch(scarce(), None, 0), 6),
        (500, Outcome::Lowered)
    );
    assert_eq!(
        decide(300, &watch(scarce(), None, 0), 6),
        (0, Outcome::Lowered)
    );
    assert_eq!(
        decide(0, &watch(scarce(), None, 0), 6),
        (0, Outcome::AtBound)
    );
}

/// Plan sırası: ithalata yenilen yerli kıtlıktan önce gelir.
#[test]
fn protection_comes_before_the_shortage() {
    let both = Seen {
        unmet: 100,
        ..beaten()
    };
    assert_eq!(
        decide(1_000, &watch(both, None, 0), 6),
        (1_500, Outcome::Raised)
    );
}

/// Varış üreticiden ucuz ama bölgenin alıcılarının aldığının %10'undan azı yurt
/// dışından: ithalat henüz pay almıyor, koruma yok.
#[test]
fn a_small_import_share_is_not_a_beating() {
    let small = ege(99, 0);
    let (after, _, record) = review(
        &policy(),
        (lane(), true),
        (2_000, &watch(small, None, 0)),
        6,
    );
    assert!(!record.is_beaten);
    assert_eq!((after, record.outcome), (1_500, Outcome::Drifted));
    let enough = ege(100, 0);
    assert!(
        review(
            &policy(),
            (lane(), true),
            (2_000, &watch(enough, None, 0)),
            6
        )
        .2
        .is_beaten
    );
}

/// Bölgenin alıcıları yurt içi rakipten yurt dışından aldığından çok alıyor:
/// üreticiyi rakip yeniyor, gümrük yükselmez (Doğu–Güneydoğu petrolü: yurt
/// dışından 309, Güneydoğu'dan 1.368).
#[test]
fn a_producer_beaten_by_a_domestic_rival_is_not_protected() {
    let rival = ege(300, 700);
    let (after, _, record) = review(
        &policy(),
        (lane(), true),
        (1_000, &watch(rival, None, 0)),
        6,
    );
    assert!(!record.is_beaten);
    assert_eq!((after, record.outcome), (1_000, Outcome::AtStart));
    let even = ege(500, 500);
    assert!(
        !review(&policy(), (lane(), true), (1_000, &watch(even, None, 0)), 6)
            .2
            .is_beaten
    );
}

/// Yurt dışı varışı üreticiden ucuz değilse ya da ucuz olan başka bölgeyse
/// yenilmiyor.
#[test]
fn only_a_producer_undercut_by_imports_counts() {
    let not_undercut = Seen {
        undercut: 0,
        ..beaten()
    };
    assert!(
        !review(
            &policy(),
            (lane(), true),
            (1_000, &watch(not_undercut, None, 0)),
            6
        )
        .2
        .is_beaten
    );
    let elsewhere = Seen {
        undercut: 1 << 2,
        ..beaten()
    };
    assert!(
        !review(
            &policy(),
            (lane(), true),
            (1_000, &watch(elsewhere, None, 0)),
            6
        )
        .2
        .is_beaten
    );
}

#[test]
fn without_signals_the_tariff_drifts_back_to_its_start() {
    let quiet = Seen::default();
    assert_eq!(
        decide(2_800, &watch(quiet, None, 0), 6),
        (2_300, Outcome::Drifted)
    );
    assert_eq!(
        decide(1_200, &watch(quiet, None, 0), 6),
        (1_000, Outcome::Drifted)
    );
    assert_eq!(
        decide(800, &watch(quiet, None, 0), 6),
        (1_000, Outcome::Drifted)
    );
    assert_eq!(
        decide(1_000, &watch(quiet, None, 0), 6),
        (1_000, Outcome::AtStart)
    );
}

/// Yön değiştiren adım son adımdan 12 ay sonra atılabilir.
#[test]
fn a_change_of_direction_waits_twelve_months() {
    let up = Some(Step {
        month: 30,
        up: true,
    });
    assert_eq!(
        decide(1_500, &watch(scarce(), up, 1), 36),
        (1_500, Outcome::Waiting)
    );
    assert_eq!(
        decide(1_500, &watch(Seen::default(), up, 1), 36),
        (1_500, Outcome::Waiting)
    );
    assert_eq!(
        decide(1_500, &watch(scarce(), up, 1), 42),
        (1_000, Outcome::Lowered)
    );
    let (_, next, _) = review(
        &policy(),
        (lane(), true),
        (1_500, &watch(scarce(), up, 3)),
        42,
    );
    assert_eq!(
        (next.last, next.run),
        (
            Some(Step {
                month: 42,
                up: false
            }),
            1
        )
    );
}

/// Aynı yöne en çok dört adım; sayaç her adımda artar.
#[test]
fn at_most_four_steps_in_a_row_the_same_way() {
    let up = |run| watch(beaten(), Some(Step { month: 6, up: true }), run);
    assert_eq!(decide(2_500, &up(3), 12), (3_000, Outcome::Raised));
    assert_eq!(decide(3_000, &up(4), 12), (3_000, Outcome::RunLimit));
    let (_, next, _) = review(&policy(), (lane(), true), (2_500, &up(3)), 12);
    assert_eq!(next.run, 4);
}

/// Kural kapalıyken sinyaller sayılır, oran ve geçmiş değişmez; dönem her
/// incelemede sıfırlanır.
#[test]
fn a_dry_run_counts_signals_but_changes_nothing() {
    let w = watch(beaten(), None, 0);
    let (after, next, record) = review(&policy(), (lane(), false), (1_000, &w), 6);
    assert_eq!((after, record.outcome), (1_000, Outcome::DryRun));
    assert!(record.is_beaten && !record.is_scarce);
    assert_eq!(record.beaten_regions, vec![1]);
    assert_eq!(record.import_share_bps, 5_000);
    assert_eq!(record.unmet_bps, 0);
    assert_eq!(next, Watch::default());
}

#[test]
fn the_beating_needs_every_condition() {
    assert!(is_beaten(true, (200, 0, 1_000), 2_000));
    assert!(is_beaten(true, (600, 400, 1_000), 2_000));
    assert!(!is_beaten(false, (600, 400, 1_000), 2_000));
    assert!(!is_beaten(true, (400, 400, 1_000), 2_000));
    assert!(!is_beaten(true, (199, 0, 1_000), 2_000));
    assert!(!is_beaten(true, (0, 0, 0), 0));
    // Erken sinyal: üreticinin küçülmesi beklenmez, yalnız fiyat karşılaştırılır.
    assert!(is_undercut(300, Some(299)));
    assert!(!is_undercut(300, Some(300)));
    assert!(!is_undercut(300, None));
}

#[test]
fn the_tax_is_taken_from_each_outgoing_flow_rounded_down() {
    assert_eq!(tax((1_999, 0), 1_000).unwrap(), 199);
    assert_eq!(tax((1_999, 1_999), 1_000).unwrap(), 398);
    assert_eq!(tax((1_999, 1_999), 0).unwrap(), 0);
}

fn rules_with(state: serde_json::Value) -> Result<CompanyRules, CompanyError> {
    let mut json: serde_json::Value =
        serde_json::from_str(include_str!("../../scenarios/country.json")).unwrap();
    json["state"] = state;
    CompanyRules::from_json(&json.to_string())
}

fn plan_policy() -> serde_json::Value {
    serde_json::json!({
        "review_months": 6, "step_bps": 500, "min_bps": 0, "max_bps": 5000,
        "scarce_bps": 500, "import_share_bps": 1000, "wait_months": 12, "max_run": 4,
        "hold_months": 60
    })
}

#[test]
fn state_rules_are_read_and_checked() {
    let ok =
        serde_json::json!({ "taxes": { "dividend_bps": 1000 }, "tariff_policy": plan_policy() });
    assert!(rules_with(ok).is_ok());
    assert!(rules_with(serde_json::json!({})).is_ok());
    let bad = |state| assert!(rules_with(state).is_err());
    bad(serde_json::json!({ "taxes": { "dividend_bps": 10_001 } }));
    bad(serde_json::json!({ "taxes": { "dividend_bps": 1000, "extra": 1 } }));
    bad(serde_json::json!({ "budget": {} }));
    let mut p = plan_policy();
    p["review_months"] = 0.into();
    bad(serde_json::json!({ "tariff_policy": p }));
    let mut p = plan_policy();
    p["min_bps"] = 6000.into();
    bad(serde_json::json!({ "tariff_policy": p }));
    let mut p = plan_policy();
    p["hold_months"] = 601.into();
    bad(serde_json::json!({ "tariff_policy": p }));
    let mut p = plan_policy();
    p.as_object_mut().unwrap().remove("hold_months");
    bad(serde_json::json!({ "tariff_policy": p }));
    // Başlangıç gümrüğü (çelik %30) malın sınırının dışında.
    let mut p = plan_policy();
    p["goods"] = serde_json::json!({ "steel": { "min_bps": 0, "max_bps": 2000 } });
    bad(serde_json::json!({ "tariff_policy": p }));
    let mut p = plan_policy();
    p["goods"] = serde_json::json!({ "steel": { "min_bps": 0, "max_bps": 6000 } });
    bad(serde_json::json!({ "tariff_policy": p }));
    let mut p = plan_policy();
    p["goods"] = serde_json::json!({ "gold": { "min_bps": 0, "max_bps": 1000 } });
    bad(serde_json::json!({ "tariff_policy": p }));
}

#[test]
fn the_tariff_policy_needs_foreign_trade() {
    let mut json: serde_json::Value =
        serde_json::from_str(include_str!("../../scenarios/food.json")).unwrap();
    json["state"] = serde_json::json!({ "tariff_policy": plan_policy() });
    assert!(CompanyRules::from_json(&json.to_string()).is_err());
    json["state"] = serde_json::json!({ "taxes": { "dividend_bps": 1000 } });
    assert!(CompanyRules::from_json(&json.to_string()).is_ok());
}

/// Hazine defteri: her satır ayrı ayrı bozulunca denetim yakalar.
#[test]
fn the_state_books_catch_every_wrong_line() {
    let plants: [Vec<CompanyReport>; N] = std::array::from_fn(|_| Vec::new());
    let good = StateReport {
        opening: 1_000,
        import_tariffs: 50,
        export_tariffs: 7,
        closing: 1_057,
        ..StateReport::default()
    };
    assert!(crate::books::check_state(&good, (&plants, &[]), 1_000, 1).is_ok());
    let wrong = [
        StateReport {
            closing: 1_058,
            ..good.clone()
        },
        StateReport {
            dividend_tax: 1,
            closing: 1_058,
            ..good.clone()
        },
        StateReport {
            independents_out: 10,
            ..good.clone()
        },
        StateReport {
            spending: 2_000,
            closing: 0,
            ..good.clone()
        },
    ];
    for report in wrong {
        assert!(crate::books::check_state(&report, (&plants, &[]), 1_000, 1).is_err());
    }
}

/// Koruma kapanınca hemen inmez: son yenilme sinyalinden 60 ay geçmeden, sinyal
/// olmasa da gümrük tutulur; süre dolunca başlangıca doğru iner.
#[test]
fn protection_is_held_after_the_last_signal() {
    let up = Some(Step {
        month: 30,
        up: true,
    });
    for month in [36, 60, 89] {
        assert_eq!(
            decide(2_000, &signalled(Seen::default(), up, 30), month),
            (2_000, Outcome::Holding),
            "ay {month}"
        );
    }
    assert_eq!(
        decide(2_000, &signalled(Seen::default(), up, 30), 90),
        (1_500, Outcome::Drifted)
    );
    // Tutma yalnız başlangıcın üstünde: altındaysa başlangıca çıkar.
    assert_eq!(
        decide(500, &signalled(Seen::default(), None, 30), 36),
        (1_000, Outcome::Drifted)
    );
}

/// Tutma kıtlığı engellemez: ülke kıtsa (yön değişimi beklemesinden sonra)
/// gümrük iner.
#[test]
fn a_shortage_still_lowers_a_held_tariff() {
    let up = Some(Step {
        month: 30,
        up: true,
    });
    assert_eq!(
        decide(2_000, &signalled(scarce(), up, 30), 36),
        (2_000, Outcome::Waiting)
    );
    assert_eq!(
        decide(2_000, &signalled(scarce(), up, 30), 42),
        (1_500, Outcome::Lowered)
    );
}

/// Sinyal, gümrük yükselemese de (bekleme, sınır, art arda sınırı) kaydedilir;
/// tutma süresi her yeni sinyalle baştan başlar. Kural kapalıyken kaydedilmez.
#[test]
fn every_signal_restarts_the_hold() {
    let at_bound = watch(beaten(), None, 0);
    let (after, next, record) = review(&policy(), (lane(), true), (5_000, &at_bound), 48);
    assert_eq!((after, record.outcome), (5_000, Outcome::AtBound));
    assert_eq!(next.signal, Some(48));
    let down = Some(Step {
        month: 42,
        up: false,
    });
    let waiting = signalled(beaten(), down, 6);
    let (_, next, record) = review(&policy(), (lane(), true), (1_500, &waiting), 48);
    assert_eq!((record.outcome, next.signal), (Outcome::Waiting, Some(48)));
    let (_, next, _) = review(&policy(), (lane(), false), (1_000, &at_bound), 48);
    assert_eq!(next.signal, None);
    let quiet = signalled(Seen::default(), None, 6);
    let (_, next, _) = review(&policy(), (lane(), true), (1_500, &quiet), 48);
    assert_eq!(next.signal, Some(6));
}
