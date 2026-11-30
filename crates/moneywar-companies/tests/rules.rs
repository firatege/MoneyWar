//! Bağlantı, adalet, rastgele girdiler ve geçersiz kurallar.

mod common;

use common::{check_books, food, play, rules, scenario};
use moneywar_companies::{CompanyError, Decision, FoodReport, FoodRules, Simulation, in_kurus};
use moneywar_society::{Event, Job, Region, Scenario, Supply, run};
use proptest::prelude::*;

#[test]
fn company_jobs_replace_general_jobs_and_prices_start_unchanged() {
    for name in ["baseline", "together"] {
        let s = scenario(name);
        let world = Simulation::new(&s, &rules()).unwrap().start();
        let h = play(&s, &rules(), 1);
        for region in Region::ALL {
            let (c, r) = (world.company(region), food(&h, 1, region));
            let economy = &s.input(1).regions[region.index()].economy;
            let total = economy.posts[Job::General as usize];
            assert!(c.jobs > 0 && c.staff <= c.jobs, "{name}");
            // İlk kadro kararı beklediği için iş sayısı ilk ay değişmez.
            assert_eq!(r.jobs, c.jobs, "{name}");
            assert!((r.jobs + r.other_posts).abs_diff(total) <= 1, "{name}");
            assert_eq!(r.essentials, economy.essentials_cost * 100, "{name}");
            assert_eq!(r.basket, economy.basket * 100, "{name}");
            assert_eq!(r.opening_stock, c.stock, "{name}");
        }
    }
}

/// Paranın 100 katıyla tutulması toplumu değiştirmez.
#[test]
fn kurus_does_not_change_society() {
    for name in ["baseline", "together"] {
        let s = scenario(name);
        let (a, b) = (run(&s, 120).unwrap(), run(&in_kurus(&s), 120).unwrap());
        assert_eq!(a.states(), b.states(), "{name}");
    }
}

#[test]
fn same_input_gives_the_same_result_and_names_do_not_matter() {
    let s = scenario("together");
    let mut swapped = s.clone();
    swapped.regions.swap(0, 5);
    let first = play(&s, &rules(), 240);
    let again = play(&s, &rules(), 240);
    let other = play(&swapped, &rules(), 240);
    assert_eq!(first, again);
    for (a, b) in first.worlds().iter().zip(other.worlds()) {
        for (i, region) in Region::ALL.into_iter().enumerate() {
            let j = match i {
                0 => 5,
                5 => 0,
                _ => i,
            };
            assert_eq!(a.company(region), b.company(Region::ALL[j]));
        }
    }
}

#[test]
fn an_empty_region_does_not_break_the_company() {
    let mut s = scenario("baseline");
    let empty = &mut s.regions[0];
    (empty.children, empty.adults, empty.elderly) = (0, 0, 0);
    empty.economy.start_workers = [0; 6];
    let h = play(&s, &rules(), 60);
    check_books(&h);
    assert_eq!(h.last().company(Region::Marmara).jobs, 0);
    assert!((1..=60).all(|m| food(&h, m, Region::Marmara).injection == 0));
}

/// Uzun süre hiç hasat olmazsa şirket el değiştirir; para kaydı yine tutar.
#[test]
fn a_company_without_harvest_gets_a_recorded_new_owner() {
    let mut event = Event::new("hasat yok", Some(Region::Ege), 13, 72);
    event.supplies_bps[Supply::Food as usize] = 0;
    let s = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let h = play(&s, &rules(), 240);
    check_books(&h);
    let months: Vec<usize> = (1..=240)
        .filter(|m| food(&h, *m, Region::Ege).injection > 0)
        .collect();
    assert!(!months.is_empty());
    assert!(months.windows(2).all(|w| w[1] - w[0] >= 12), "{months:?}");
    assert!((1..=240).all(|m| food(&h, m, Region::Akdeniz).injection == 0));
}

/// Bedel baştan ödenir, iş yerleri yapım bitince açılır; biri bitmeden ve
/// yeni talep 6 ay sürmeden diğeri başlamaz.
#[test]
fn new_places_take_time() {
    let h = play(&scenario("growing"), &rules(), 500);
    let region = Region::Ege;
    let capacity = |m: usize| h.worlds()[m].company(region).capacity;
    let starts: Vec<usize> = (1..=490)
        .filter(|m| food(&h, *m, region).construction > 0)
        .collect();
    assert!(starts.len() >= 3, "{starts:?}");
    for start in &starts {
        assert_eq!(capacity(start + 5), capacity(*start));
        assert!(capacity(start + 6) > capacity(*start));
    }
    assert!(starts.windows(2).all(|w| w[1] - w[0] >= 6), "{starts:?}");
}

/// İşleri dolmayan şirket "kadro yeterli" demez.
#[test]
fn a_worker_shortage_is_shown() {
    let fixed_wage = FoodRules {
        max_premium_bps: 0,
        ..rules()
    };
    let h = play(&scenario("aging"), &fixed_wage, 1_200);
    let decision = |month| food(&h, month, Region::Ege).decision;
    assert_eq!(decision(12), Decision::Steady);
    assert_eq!(decision(1_200), Decision::NoWorkers);
}

/// Boş iş yerleri küçük adımlarla kapanır; her adımdan sonra yeniden beklenir.
#[test]
fn unused_places_close_once_a_year() {
    let oversized = FoodRules {
        start_use_bps: 4_000,
        ..rules()
    };
    let h = play(&scenario("baseline"), &oversized, 60);
    check_books(&h);
    let closings: Vec<usize> = (1..=60)
        .filter(|m| food(&h, *m, Region::Ege).closed_places > 0)
        .collect();
    assert_eq!(closings, [12, 24, 36, 48, 60]);
}

#[test]
fn price_events_raise_input_costs() {
    let mut event = Event::new("fiyat", Some(Region::Ege), 13, 24);
    event.prices_bps = 12_000;
    let s = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let h = play(&s, &rules(), 24);
    let cost = |region| {
        let r = food(&h, 24, region);
        (r.inputs / r.produced, r.unit_cost)
    };
    assert_eq!(cost(Region::Akdeniz), (730, 1_070));
    assert_eq!(cost(Region::Ege), (876, 1_216));
}

#[test]
fn bad_rules_are_rejected() {
    type Change = fn(&mut FoodRules);
    let changes: [Change; 14] = [
        |r| r.output_per_worker = 0,
        |r| r.min_margin_bps = 2_000,
        |r| r.learning_bps = 10_001,
        |r| r.learning_bps = 0,
        |r| r.price_months = 0,
        |r| r.start_use_bps = 0,
        |r| r.pay_low_fill_bps = 9_001,
        |r| r.pay_fall_months = 13,
        |r| r.max_premium_bps = 10_001,
        |r| r.move_bps = 10_001,
        |r| r.pay_step_bps = 0,
        |r| r.payout_bps = 10_001,
        |r| r.input_cost = u64::MAX,
        |r| r.reserve_months = u32::MAX,
    ];
    let bad = changes.map(|change| {
        let mut rules = rules();
        change(&mut rules);
        rules
    });
    for rules in bad {
        let result = Simulation::new(&scenario("baseline"), &rules);
        assert!(
            matches!(result, Err(CompanyError::InvalidRules(_))),
            "{rules:?}"
        );
    }
    assert!(FoodRules::from_json("{}").is_err());
}

#[test]
fn impossible_starts_are_rejected() {
    let s = scenario("baseline");
    let few_jobs = FoodRules {
        output_per_worker: 1,
        ..rules()
    };
    let dear_food = FoodRules {
        input_cost: 5_000,
        ..rules()
    };
    for rules in [few_jobs, dear_food] {
        let result = Simulation::new(&s, &rules);
        assert!(matches!(result, Err(CompanyError::InvalidStart { .. })));
    }
    let mut free = scenario("baseline");
    free.regions[0].economy.wages[0] = 0;
    assert!(Simulation::new(&free, &rules()).is_ok());
}

/// Kâr payı ve yapım, yedeği şirketin ödediği maaşa göre korur.
#[test]
fn the_reserve_covers_the_higher_pay() {
    let rules = FoodRules {
        reserve_months: 12,
        start_cash_months: 12,
        extra_payout_months: 1,
        ..rules()
    };
    let h = play(&scenario("aging"), &rules, 500);
    let paid = |r: &FoodReport| r.premium_bps > 1_000 && r.payout > 0;
    let months: Vec<_> = (1..=500)
        .map(|m| food(&h, m, Region::Ege))
        .filter(|r| paid(r))
        .collect();
    assert!(!months.is_empty());
    for r in months {
        assert!(r.closing_cash >= 12 * r.jobs * r.wage);
    }
}

#[test]
fn too_many_months_are_rejected() {
    let simulation = Simulation::new(&scenario("baseline"), &rules()).unwrap();
    assert!(simulation.run(6_001).is_err());
}

prop_compose! {
    fn any_event()(
        region in prop::option::of(0..Region::COUNT),
        from in 1u32..60,
        length in 0u32..40,
        recovery in 0u32..12,
        posts in 0u32..20_000,
        wages in 0u32..=20_000,
        prices in 0u32..=20_000,
        harvest in 0u32..=20_000,
    ) -> Event {
        let region = region.map(|i| Region::ALL[i]);
        let mut event = Event::new("rastgele", region, from, from + length);
        event.recovery_months = recovery;
        event.posts_bps = [posts; 3];
        event.wages_bps = wages;
        event.prices_bps = prices;
        event.supplies_bps[Supply::Food as usize] = harvest;
        event
    }
}

prop_compose! {
    fn any_rules()(
        output in 15u64..60,
        input in 0u64..900,
        speeds in prop::array::uniform4(1u32..=10_000),
        payout in 0u32..=10_000,
        months in prop::array::uniform5(1u32..14),
        reserve in 0u32..6,
        extra in 0u32..14,
        pay_step in 1u32..=10_000,
        max_premium in 0u32..=10_000,
        move_bps in 0u32..=10_000,
        pay_fill in (1u32..=10_000, 1u32..=10_000),
        pay_months in (1u32..6, 1u32..6, 0u32..6),
    ) -> FoodRules {
        FoodRules {
            output_per_worker: output,
            input_cost: input,
            learning_bps: speeds[0],
            stock_speed_bps: speeds[1],
            staff_step_bps: speeds[2],
            capacity_step_bps: speeds[3],
            payout_bps: payout,
            price_months: months[0],
            hire_months: months[1],
            cut_months: months[2],
            busy_months: months[3],
            build_months: months[4],
            reserve_months: reserve,
            start_cash_months: reserve,
            extra_payout_months: extra,
            pay_step_bps: pay_step,
            max_premium_bps: max_premium,
            move_bps,
            pay_low_fill_bps: pay_fill.0.min(pay_fill.1),
            pay_high_fill_bps: pay_fill.0.max(pay_fill.1),
            pay_rise_months: pay_months.0,
            pay_fall_months: pay_months.1,
            pay_fall_wait: pay_months.1 + pay_months.2,
            ..rules()
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn books_balance_for_random_events_and_rules(
        events in prop::collection::vec(any_event(), 0..4),
        rules in any_rules(),
        is_mixed in any::<bool>(),
    ) {
        let name = if is_mixed { "together" } else { "baseline" };
        let s = Scenario { events, ..scenario(name) };
        check_books(&play(&s, &rules, 90));
    }
}
