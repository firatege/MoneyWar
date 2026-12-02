//! Bağlantı, adalet, rastgele girdiler ve geçersiz kurallar.

mod common;

use common::{
    check_books, closed, equal, food, plants, play, raw, rules, scenario, shared, with_plants,
};
use moneywar_companies::{
    CompanyError, CompanyReport, Decision, FoodRules, RawRules, Simulation, TradeRules, in_kurus,
};
use moneywar_society::{Event, Job, Region, Scenario, Supply, run};
use proptest::prelude::*;

#[test]
fn company_jobs_replace_general_jobs_and_prices_start_unchanged() {
    for name in ["baseline", "together"] {
        let s = scenario(name);
        let world = Simulation::new(&s, &equal()).unwrap().start();
        let h = play(&s, &equal(), 1);
        for region in Region::ALL {
            let mut food_jobs = 0;
            for (plant, r) in world.plants(region).iter().zip(plants(&h, 1, region)) {
                let (c, r) = (&plant.company, &r.company);
                assert!(c.jobs > 0 && c.staff <= c.jobs, "{name}");
                // İlk kadro kararı beklediği için iş sayısı ilk ay değişmez.
                assert_eq!(r.jobs, c.jobs, "{name}");
                assert_eq!(r.opening_stock, c.stock, "{name}");
                food_jobs += r.jobs;
            }
            let economy = &s.input(1).regions[region.index()].economy;
            let total = economy.posts[Job::General as usize];
            let (other, all) = (raw(&h, 1, region), shared(&h, 1, region));
            assert!(other.jobs > 0 && other.staff <= other.jobs, "{name}");
            assert_eq!(other.jobs, world.raw_company(region).jobs, "{name}");
            let jobs = food_jobs + other.jobs + all.other_posts;
            assert!(jobs.abs_diff(total) <= 2, "{name}");
            assert_eq!(all.essentials, economy.essentials_cost * 100, "{name}");
            assert_eq!(all.basket, economy.basket * 100, "{name}");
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

/// Ticaretli hâli `trade.rs`'dedir; orada komşular da yer değiştirir.
#[test]
fn same_input_gives_the_same_result_and_names_do_not_matter() {
    let s = scenario("together");
    let mut swapped = s.clone();
    swapped.regions.swap(0, 5);
    let first = play(&s, &closed(), 240);
    let again = play(&s, &closed(), 240);
    let other = play(&swapped, &closed(), 240);
    assert_eq!(first, again);
    for (a, b) in first.worlds().iter().zip(other.worlds()) {
        for (i, region) in Region::ALL.into_iter().enumerate() {
            let j = match i {
                0 => 5,
                5 => 0,
                _ => i,
            };
            let other = Region::ALL[j];
            assert_eq!(a.plants(region), b.plants(other));
            assert_eq!(a.raw_company(region), b.raw_company(other));
            assert_eq!(a.shop(region), b.shop(other));
        }
    }
}

#[test]
fn an_empty_region_does_not_break_the_company() {
    let mut s = scenario("baseline");
    let empty = &mut s.regions[0];
    (empty.children, empty.adults, empty.elderly) = (0, 0, 0);
    empty.economy.start_workers = [0; 6];
    let h = play(&s, &equal(), 60);
    check_books(&h);
    assert_eq!(h.last().plants(Region::Marmara)[0].company.jobs, 0);
    assert_eq!(h.last().raw_company(Region::Marmara).jobs, 0);
    assert!((1..=60).all(|m| food(&h, m, Region::Marmara).injection == 0));
}

/// Ticaret yokken uzun süre hiç hasat olmazsa şirket, hasat dönünce el
/// değiştirir; para kaydı yine tutar.
#[test]
fn a_company_without_harvest_gets_a_recorded_new_owner() {
    let mut event = Event::new("hasat yok", Some(Region::Ege), 13, 72);
    event.supplies_bps[Supply::Food as usize] = 0;
    let s = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let h = play(&s, &closed(), 240);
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
    let h = play(&scenario("growing"), &equal(), 500);
    let region = Region::Ege;
    let capacity = |m: usize| h.worlds()[m].plants(region)[0].company.capacity;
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
        ..equal()
    };
    let h = play(&scenario("aging"), &fixed_wage, 1_200);
    assert_eq!(food(&h, 12, Region::Ege).decision, Decision::Steady);
    let mut shown = 0;
    for month in 1..=1_200 {
        for plant in plants(&h, month, Region::Ege) {
            let r = &plant.company;
            let limit = r.jobs * u64::from(fixed_wage.min_fill_bps) / 10_000;
            let is_short = r.staff < limit;
            assert!(!is_short || r.decision != Decision::Steady, "ay {month}");
            assert!(is_short || r.decision != Decision::NoWorkers, "ay {month}");
            shown += usize::from(r.decision == Decision::NoWorkers);
        }
    }
    assert!(shown > 0);
}

/// Boş iş yerleri küçük adımlarla kapanır; her adımdan sonra yeniden beklenir.
#[test]
fn unused_places_close_once_a_year() {
    let oversized = FoodRules {
        start_use_bps: 4_000,
        ..equal()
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
    let h = play(&s, &equal(), 24);
    let inputs = |region| {
        let (a, b) = (food(&h, 24, region), raw(&h, 24, region));
        (a.inputs / a.produced, b.inputs / b.produced, b.unit_cost)
    };
    assert_eq!(inputs(Region::Akdeniz), (328, 200, 370));
    assert_eq!(inputs(Region::Ege), (393, 240, 410));
}

fn trade(rules: &mut FoodRules) -> &mut TradeRules {
    rules.trade.as_mut().unwrap()
}

/// Tesislerin toplam boyu başlangıç parasını ve stokunu katlayamaz.
#[test]
fn plants_start_at_most_one_and_a_half_times_the_old_size() {
    let start = |sizes: &[u32]| {
        let plants: Vec<_> = sizes.iter().map(|size| (*size, 1_000, 10_000)).collect();
        let rules = with_plants(equal(), &plants);
        Simulation::new(&scenario("baseline"), &rules).map(|_| ())
    };
    assert!(start(&[5_000, 5_000, 2_500]).is_ok());
    assert!(start(&[10_000, 5_000]).is_ok());
    for sizes in [&[10_000, 5_001][..], &[10_000; 7]] {
        let error = start(sizes).unwrap_err();
        assert!(matches!(error, CompanyError::InvalidRules(_)), "{error}");
    }
}

#[test]
fn bad_rules_are_rejected() {
    fn firms(rules: &mut FoodRules) -> &mut moneywar_companies::FirmRules {
        rules.firms.as_mut().unwrap()
    }
    type Change = fn(&mut FoodRules);
    let changes: [Change; 47] = [
        |r| firms(r).input_bps[3] = 4_999,
        |r| firms(r).input_bps[6] = 20_001,
        |r| r.market.plants.clear(),
        |r| {
            r.market.plants = vec![r.market.plants[0]; 8];
            r.market.plants.iter_mut().for_each(|p| p.size_bps = 1_000);
        },
        |r| r.market.plants[0].size_bps = 0,
        |r| {
            r.market.plants.truncate(1);
            r.market.plants[0].size_bps = 10_001;
        },
        |r| r.market.plants.iter_mut().for_each(|p| p.customers_bps = 0),
        |r| r.market.plants[0].input_bps = u32::MAX,
        |r| r.market.choose_bps = 0,
        |r| r.market.short_bps = 9_801,
        |r| r.market.price_power = 33,
        |r| trade(r).neighbors.push((Region::Ege, Region::Ege)),
        |r| trade(r).freight = u64::MAX,
        |r| trade(r).gap_use_bps = u32::MAX,
        |r| trade(r).max_cheap_bps = 10_001,
        |r| trade(r).reserve_bps = u32::MAX,
        |r| r.raw.output_per_worker = 0,
        |r| r.raw.input_cost = u64::MAX,
        |r| r.raw.spare_bps = u32::MAX,
        |r| r.raw.speed_bps = 0,
        |r| r.land_bps[3] = 0,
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
        |r| firms(r).shift = Some(0),
        |r| firms(r).shift = Some(7),
        // Eski başlangıç tam 7 firma ister; firmasız firma kuralı olmaz.
        |r| firms(r).input_bps.truncate(5),
        |r| firms(r).input_bps.clear(),
        |r| firms(r).start_fund = u64::MAX,
        |r| {
            r.firms = rules().firms;
            firms(r).entry = None;
        },
        |r| {
            r.firms = rules().firms;
            firms(r).purchase.as_mut().unwrap().price_bps = 0;
        },
        |r| {
            r.firms = rules().firms;
            firms(r).purchase.as_mut().unwrap().price_bps = 30_001;
        },
        |r| firms(r).keep_bps = 10_001,
        |r| firms(r).cap_months = 121,
        |r| firms(r).cap_payout_months = 0,
        |r| {
            r.firms = rules().firms;
            firms(r).entry.as_mut().unwrap().sale_months = 121;
        },
    ];
    let bad = changes.map(|change| {
        let mut rules = equal();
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
    // Toprakla birlikte işçi başına üretim sıfıra yuvarlanıyor; dosya okunurken
    // reddedilir.
    let json = include_str!("../scenarios/food.json");
    let poor = json.replacen("\"output_per_worker\": 56", "\"output_per_worker\": 1", 1);
    let poor = poor.replacen("[10000,", "[9999,", 1);
    assert!(poor.contains("\"output_per_worker\": 1,") && poor.contains("[9999,"));
    assert!(FoodRules::from_json(&poor).is_err());
}

#[test]
fn impossible_starts_are_rejected() {
    let s = scenario("baseline");
    let few_jobs = FoodRules {
        output_per_worker: 1,
        ..equal()
    };
    let dear_food = FoodRules {
        input_cost: 5_000,
        ..equal()
    };
    for rules in [few_jobs, dear_food] {
        let result = Simulation::new(&s, &rules);
        assert!(matches!(result, Err(CompanyError::InvalidStart { .. })));
    }
    let mut free = scenario("baseline");
    free.regions[0].economy.wages[0] = 0;
    assert!(Simulation::new(&free, &equal()).is_ok());
}

/// Kâr payı ve yapım, yedeği şirketin ödediği maaşa göre korur.
#[test]
fn the_reserve_covers_the_higher_pay() {
    let rules = FoodRules {
        reserve_months: 12,
        start_cash_months: 12,
        extra_payout_months: 1,
        ..equal()
    };
    let h = play(&scenario("aging"), &rules, 500);
    let paid = |r: &CompanyReport| r.premium_bps > 1_000 && r.payout > 0;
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
    let simulation = Simulation::new(&scenario("baseline"), &equal()).unwrap();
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
        raw in (30u64..90, 0u64..300, 0u32..=20_000, 1u32..=10_000),
        land in prop::array::uniform7(6_000u32..=15_000),
        trade in prop::option::of((0u64..100, 0u32..60_000, 0u32..=10_000, 0u32..20_000)),
        input in 0u64..500,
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
            raw: RawRules {
                output_per_worker: raw.0,
                input_cost: raw.1,
                spare_bps: raw.2,
                speed_bps: raw.3,
            },
            land_bps: land,
            trade: trade.map(|(freight, gap_use_bps, max_cheap_bps, reserve_bps)| TradeRules {
                freight,
                gap_use_bps,
                max_cheap_bps,
                reserve_bps,
                ..equal().trade.unwrap()
            }),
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
            ..equal()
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
