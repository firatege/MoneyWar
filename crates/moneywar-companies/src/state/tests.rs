use super::*;
use crate::state::budget::{Need as Pupils, allocate, students};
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
    let budget = serde_json::json!({ "spend_bps": 5000, "reserve_bps": 10000 });
    let education = serde_json::json!({ "step_bps": 1000, "max_bps": 10000, "cost_wage_bps": 500 });
    assert!(rules_with(serde_json::json!({ "budget": budget, "education": education })).is_ok());
    assert!(rules_with(serde_json::json!({ "budget": budget })).is_ok());
    bad(serde_json::json!({ "education": education }));
    let mut b = budget.clone();
    b["spend_bps"] = 10_001.into();
    bad(serde_json::json!({ "budget": b }));
    for (key, value) in [
        ("step_bps", 0),
        ("max_bps", 10_001),
        ("cost_wage_bps", 10_001),
    ] {
        let mut e = education.clone();
        e[key] = value.into();
        bad(serde_json::json!({ "budget": budget, "education": e }));
    }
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
    assert!(
        crate::books::check_state(
            &good,
            (&plants, &[]),
            (1_000, &[(0, 0, 0); N]),
            (&[], &[], 1)
        )
        .is_ok()
    );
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
        assert!(
            crate::books::check_state(
                &report,
                (&plants, &[]),
                (1_000, &[(0, 0, 0); N]),
                (&[], &[], 1)
            )
            .is_err()
        );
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

fn budget() -> BudgetRules {
    BudgetRules {
        spend_bps: 5_000,
        reserve_bps: 10_000,
        spend_surplus: false,
    }
}

/// İlk yıl harcama yok; 13. ayda bütçe geçen yılın gelirinin yarısı, ayda
/// 12'de biri; hazine bir yıllık gelirin altına harcanmaz.
#[test]
fn the_budget_is_half_of_last_years_income_and_keeps_a_years_income() {
    let earned = (1..=12).try_fold(Purse::default(), |p, m| {
        p.roll(Some(budget()), 0, m)?.earn(1_200)
    });
    let earned = earned.unwrap();
    assert_eq!((earned.allowance, earned.this_year), (0, 14_400));
    let year = earned.roll(Some(budget()), 100_000, 13).unwrap();
    assert_eq!(
        (year.allowance, year.reserve, year.last_year, year.this_year),
        (600, 14_400, 14_400, 0)
    );
    // Ay ortası değişmez; tavan hazineyi kasanın altına indirmez.
    assert_eq!(year.roll(Some(budget()), 0, 14).unwrap(), year);
    assert_eq!(year.cap(100_000), 600);
    assert_eq!(year.cap(14_700), 300);
    assert_eq!(year.cap(14_000), 0);
    // Hazine yetmezse yıllık bütçe hazine − kasa kadar.
    let poor = earned.roll(Some(budget()), 18_000, 13).unwrap();
    assert_eq!(poor.allowance, 300);
    assert_eq!(earned.roll(None, 100_000, 13).unwrap().allowance, 0);
}

fn pupils(students: u64, level_bps: u32) -> Pupils {
    Pupils {
        students,
        wage: 10_000,
        level_bps,
    }
}

fn education() -> EducationRules {
    EducationRules {
        step_bps: 1_000,
        max_bps: 3_000,
        cost_wage_bps: 500,
    }
}

/// Bedel öğrenciyle orantılı (1.000 öğrenci × 10.000 maaş × %5 × %10 = 50.000);
/// her adım eğitimi en geri bölgeye; toplam tavanı aşmaz, kalite sınırı aşılmaz.
#[test]
fn quality_goes_to_the_least_educated_region_within_the_allowance() {
    let mut needs = [pupils(1_000, 10_000); N];
    needs[5] = pupils(1_000, 9_000);
    needs[6] = pupils(2_000, 9_500);
    let one = allocate(&education(), 50_000, &needs, (7, 13)).unwrap();
    assert_eq!(one[5].quality_bps, 1_000);
    assert_eq!(one[5].spent, 50_000);
    assert_eq!(one.iter().map(|s| s.spent).sum::<u64>(), 50_000);
    // Doğu bir adım sonra Güneydoğu'yla eşit değil (9.000 + 1.000 > 9.500):
    // ikinci adım Güneydoğu'ya, bedeli iki kat.
    let two = allocate(&education(), 150_000, &needs, (7, 13)).unwrap();
    assert_eq!((two[5].quality_bps, two[6].quality_bps), (1_000, 1_000));
    assert_eq!(two[6].spent, 100_000);
    let all = allocate(&education(), u64::MAX, &needs, (7, 13)).unwrap();
    assert!(all.iter().all(|s| s.quality_bps == 3_000));
    assert_eq!(all[0].students, 1_000);
    let none = allocate(&education(), 49_999, &needs, (7, 13)).unwrap();
    assert!(none.iter().all(|s| s.spent == 0 && s.quality_bps == 0));
    // Öğrencisiz bölgeye para gitmez; parası yetmeyen adım atlanır.
    needs[5] = pupils(0, 0);
    let skip = allocate(&education(), 50_000, &needs, (7, 13)).unwrap();
    assert_eq!((skip[5].spent, skip[6].spent), (0, 0));
    assert_eq!(skip.iter().filter(|s| s.spent == 50_000).count(), 1);
}

/// Eşit bölgeler arasında kura: kazanan ne hep ilk ne hep son bölge; aynı
/// tohum ve ayla hep aynı.
#[test]
fn equal_regions_are_drawn_by_a_seeded_lot() {
    let needs = [pupils(1_000, 10_000); N];
    let winner = |seed, month| {
        let one = allocate(&education(), 50_000, &needs, (seed, month)).unwrap();
        one.iter().position(|s| s.spent > 0).unwrap()
    };
    let winners: std::collections::BTreeSet<usize> =
        (1..=60).map(|month| winner(47, month)).collect();
    assert!(winners.len() >= 4, "{winners:?}");
    assert_eq!(winner(47, 13), winner(47, 13));
    assert!((1..=60).any(|m| winner(47, m) != winner(48, m)));
}

/// Öğrenci: 7–14 yaş ve bu yıl 15'ine girenler.
#[test]
fn students_are_the_school_age_children() {
    let people = moneywar_society::People {
        children: std::array::from_fn(|age| 10 + u64::try_from(age).unwrap()),
        turning_15: 5,
        adults: [0; moneywar_society::ADULT_AGES],
        turning_65: 0,
        elderly: 0,
    };
    let school: u64 = (7..15_u64).map(|age| 10 + age).sum();
    assert_eq!(students(&people), school + 5);
}

/// Kalite toplumun eğitim yatırımına eklenir, en çok iki kat; kalitesiz bölge
/// aynı kalır.
#[test]
fn quality_is_added_to_the_education_investment() {
    let json = include_str!("../../../moneywar-society/scenarios/baseline.json");
    let input = moneywar_society::Scenario::from_json(json)
        .unwrap()
        .input(1);
    let mut schools = [SchoolReport::default(); N];
    schools[0].quality_bps = 2_500;
    schools[1].quality_bps = 20_000;
    let out = educate(input.clone(), &schools);
    let investment =
        |i: &moneywar_society::MonthInput, r: usize| i.regions[r].economy.education_investment_bps;
    assert_eq!(investment(&out, 0), investment(&input, 0) + 2_500);
    assert_eq!(investment(&out, 1), 20_000);
    assert_eq!(out.regions[2], input.regions[2]);
}

/// Eğitim harcaması defteri: toplam bölgelerin toplamı, her bölgenin bedeli
/// hanelerine verilen, tavan aşılmaz, kasa korunur.
#[test]
fn the_spending_books_catch_every_wrong_line() {
    let plants: [Vec<CompanyReport>; N] = std::array::from_fn(|_| Vec::new());
    let mut schools = [SchoolReport::default(); N];
    schools[3].spent = 40;
    schools[3].owed = 40;
    let good = StateReport {
        opening: 1_000,
        spending: 40,
        closing: 960,
        allowance: 50,
        reserve: 900,
        schools,
        ..StateReport::default()
    };
    let mut paid = [(0, 0, 0); N];
    paid[3] = (40, 0, 0);
    let check = |r: &StateReport, paid: &[(u64, u64, u64); N]| {
        crate::books::check_state(r, (&plants, &[]), (0, paid), (&[], &[], 1)).is_ok()
    };
    assert!(check(&good, &paid));
    let mut elsewhere = [(0, 0, 0); N];
    elsewhere[4] = (40, 0, 0);
    assert!(!check(&good, &elsewhere));
    // Ödenmemiş para: başı + bedel − ödenen (pay × işçi).
    let mut settled = good.clone();
    settled.schools[3] = SchoolReport {
        carried: 7,
        paid: 45,
        owed: 2,
        ..schools[3]
    };
    let mut paid_out = paid;
    paid_out[3] = (40, 3, 15);
    assert!(check(&settled, &paid_out));
    paid_out[3] = (40, 3, 14);
    assert!(!check(&settled, &paid_out));
    let mut wrong_owed = settled.clone();
    wrong_owed.schools[3].owed = 3;
    paid_out[3] = (40, 3, 15);
    assert!(!check(&wrong_owed, &paid_out));
    let over = StateReport {
        allowance: 39,
        ..good.clone()
    };
    let below = StateReport {
        reserve: 961,
        ..good.clone()
    };
    let unbooked = StateReport {
        spending: 30,
        closing: 970,
        ..good.clone()
    };
    for wrong in [over, below, unbooked] {
        assert!(!check(&wrong, &paid));
    }
}

/// İhracat primi kuralı: bütçe ve dış ticaret ister, oran en çok %100.
#[test]
fn the_export_support_needs_a_budget_and_foreign_trade() {
    let budget = serde_json::json!({ "spend_bps": 5000, "reserve_bps": 10000 });
    let support = serde_json::json!({ "max_bps": 500 });
    let state = serde_json::json!({ "budget": budget, "export_support": support });
    assert!(rules_with(state.clone()).is_ok());
    assert!(rules_with(serde_json::json!({ "export_support": support })).is_err());
    let mut wide = state.clone();
    wide["export_support"]["max_bps"] = 10_001.into();
    assert!(rules_with(wide).is_err());
    let mut extra = state.clone();
    extra["export_support"]["min_bps"] = 1.into();
    assert!(rules_with(extra).is_err());
    let mut json: serde_json::Value =
        serde_json::from_str(include_str!("../../scenarios/food.json")).unwrap();
    json["state"] = state;
    assert!(CompanyRules::from_json(&json.to_string()).is_err());
}

fn candidate(at: u16, need: u64) -> Candidate {
    Candidate {
        good: Kind::at(at),
        is_exported: true,
        was_short: false,
        is_discounted: false,
        need,
    }
}

/// Eğitimden kalan para, uygun mallara geçen ayın isteğiyle orantılı bölünür
/// (aşağı yuvarlanmış, toplam kalanı aşmaz). Geçen ay kıt olan ya da ithalat
/// gümrüğü kıtlık indirimiyle başlangıcın altında olan mal pay almaz; dış
/// pazarın almadığı malda prim yoktur.
#[test]
fn the_premium_budget_follows_last_months_need() {
    let support = ExportSupport { max_bps: 500 };
    let list = [
        candidate(1, 300),
        candidate(2, 100),
        Candidate {
            was_short: true,
            ..candidate(3, 600)
        },
        Candidate {
            is_discounted: true,
            ..candidate(4, 500)
        },
        Candidate {
            is_exported: false,
            ..candidate(5, 900)
        },
    ];
    let out = premium::budgets(support, 1_000, &list).unwrap();
    let budgets: Vec<Option<u64>> = out.iter().map(|p| p.map(|p| p.budget)).collect();
    assert_eq!(budgets, [Some(750), Some(250), Some(0), Some(0), None]);
    assert!(out.iter().flatten().all(|p| p.rate_bps == 500));
    let thirds = [candidate(1, 1), candidate(2, 1), candidate(3, 1)];
    let out = premium::budgets(support, 10, &thirds).unwrap();
    let sum: u64 = out.iter().flatten().map(|p| p.budget).sum();
    assert_eq!(sum, 9);
    let idle = premium::budgets(support, 1_000, &[candidate(1, 0)]).unwrap();
    assert_eq!(idle[0].map(|p| p.budget), Some(0));
}

fn premium_route(units: u64, premium: u64) -> crate::ForeignRoute {
    crate::ForeignRoute {
        partner: 0,
        good: Kind::at(17),
        gateway: Region::Marmara,
        region: Region::Marmara,
        plant: None,
        direction: crate::Direction::Export,
        kind: None,
        units,
        price: 400,
        market_price: 430,
        sea_freight: 20,
        inland_freight: 0,
        tariff: 0,
        premium,
    }
}

/// İhracat primi defteri: malın primi primli gönderilerin toplamı, bütçesinin
/// içinde; harcama eğitim + prim; kaydı olmayan primli gönderi yakalanır.
#[test]
fn the_premium_books_catch_every_wrong_line() {
    let plants: [Vec<CompanyReport>; N] = std::array::from_fn(|_| Vec::new());
    let routes = [premium_route(10, 20), premium_route(5, 0)];
    let good = StateReport {
        opening: 1_000,
        spending: 200,
        closing: 800,
        allowance: 250,
        reserve: 500,
        premiums: vec![PremiumReport {
            good: Kind::at(17),
            need: 300,
            budget: 200,
            units: 10,
            paid: 200,
        }],
        ..StateReport::default()
    };
    let check = |r: &StateReport, routes: &[crate::ForeignRoute]| {
        let homes = [(0, 0, 0); N];
        crate::books::check_state(r, (&plants, &[]), (0, &homes), (routes, &[], 1)).is_ok()
    };
    assert!(check(&good, &routes));
    let mut over = good.clone();
    over.premiums[0].budget = 199;
    let mut miscounted = good.clone();
    miscounted.premiums[0].units = 11;
    let unspent = StateReport {
        spending: 0,
        closing: 1_000,
        ..good.clone()
    };
    for wrong in [over, miscounted, unspent] {
        assert!(!check(&wrong, &routes));
    }
    let unrecorded = StateReport {
        premiums: Vec::new(),
        spending: 0,
        closing: 1_000,
        ..good.clone()
    };
    assert!(!check(&unrecorded, &routes));
    assert!(check(&unrecorded, &[premium_route(5, 0)]));
}
