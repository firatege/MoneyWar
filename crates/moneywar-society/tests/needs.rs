//! İhtiyaçlar, refah ve nüfus etkileri. Her şok, şoksuz eşiyle karşılaştırılır.

use moneywar_society::{
    Event, History, MonthInput, Need, Region, Scenario, State, Supply, WellbeingReport, run, step,
};
use proptest::prelude::*;

const SHOCKED: Region = Region::Karadeniz;

fn baseline() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap()
}

fn crisis() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/crisis.json")).unwrap()
}

/// Her ihtiyacın tamamen karşılandığı senaryo: bol arz, yüksek destek.
fn full_coverage() -> Scenario {
    let mut s = baseline();
    for r in &mut s.regions {
        r.living.supplies = [100_000; 5];
        r.economy.support.unemployed = 200;
        r.economy.support.elderly = 200;
    }
    s
}

fn supply_event(supply: Supply, bps: u32, from: u32, to: u32) -> Event {
    let mut event = Event::new("arz krizi", Some(SHOCKED), from, to);
    event.supplies_bps[supply as usize] = bps;
    event
}

fn with(mut s: Scenario, events: Vec<Event>) -> Scenario {
    s.events = events;
    s
}

fn wellbeing(h: &History, month: usize, region: Region) -> &WellbeingReport {
    &h.reports()[month - 1].wellbeing[region.index()]
}

fn births(h: &History, region: Region) -> u64 {
    h.reports()
        .iter()
        .map(|r| r.flows[region.index()].births)
        .sum()
}

fn deaths(h: &History, region: Region) -> u64 {
    h.reports()
        .iter()
        .map(|r| r.flows[region.index()].deaths())
        .sum()
}

#[test]
fn full_coverage_matches_the_run_without_population_effects() {
    let on = full_coverage();
    let mut off = on.clone();
    off.population_effects = false;
    let (a, b) = (run(&on, 500).unwrap(), run(&off, 500).unwrap());
    for (x, y) in a.reports().iter().zip(b.reports()) {
        assert_eq!(x.flows, y.flows);
    }
    assert_eq!(a.last().region(Region::Ege), b.last().region(Region::Ege));
}

#[test]
fn abundance_gives_no_birth_bonus() {
    let normal = full_coverage();
    let mut rich = normal.clone();
    for r in &mut rich.regions {
        r.living.supplies = [1_000_000; 5];
        r.economy.wages = [900, 900, 900];
    }
    let (a, b) = (run(&normal, 300).unwrap(), run(&rich, 300).unwrap());
    assert_eq!(births(&a, Region::Ege), births(&b, Region::Ege));
}

#[test]
fn baseline_stays_stable_with_population_effects() {
    let on = run(&baseline(), 500).unwrap();
    let mut s = baseline();
    s.population_effects = false;
    let off = run(&s, 500).unwrap();
    let (a, b) = (on.last().total(), off.last().total());
    assert!(a.abs_diff(b) * 100 <= b, "{a} / {b}");

    let scores: Vec<u32> = (60..=500)
        .map(|m| wellbeing(&on, m, Region::Ege).after)
        .collect();
    let range = scores.iter().max().unwrap() - scores.iter().min().unwrap();
    assert!(range <= 500, "{range}");
}

#[test]
fn food_shock_has_grace_then_hurts_and_recovers() {
    let control = run(&baseline(), 500).unwrap();
    let shock = supply_event(Supply::Food, 6_000, 25, 30);
    let h = run(&with(baseline(), vec![shock]), 500).unwrap();
    let food = |m| &wellbeing(&h, m, SHOCKED).needs[Need::Food as usize];

    assert!(food(25).grace);
    assert_eq!(
        food(25).loss(),
        wellbeing(&control, 25, SHOCKED).needs[Need::Food as usize].loss()
    );
    assert!(!food(26).grace && food(26).severe_loss > 0);
    let gap = |m| {
        i64::from(wellbeing(&control, m, SHOCKED).after)
            - i64::from(wellbeing(&h, m, SHOCKED).after)
    };
    assert!(gap(30) >= 500, "{}", gap(30));
    assert!(gap(42) <= 300, "{}", gap(42));

    // Etki gerçekten oluşur ama sınırda kalır.
    let flows = |f: fn(&moneywar_society::RegionFlow) -> u64| -> u64 {
        h.reports()
            .iter()
            .map(|r| f(&r.flows[SHOCKED.index()]))
            .sum()
    };
    assert!(flows(|f| f.lost_births.iter().sum()) > 0);
    assert!(flows(|f| f.extra_deaths.iter().sum()) > 0);
    assert!(deaths(&h, SHOCKED) > 0);
    let (a, b) = (
        control.last().region(SHOCKED).total(),
        h.last().region(SHOCKED).total(),
    );
    assert!(a.abs_diff(b) * 50 <= a, "{a} / {b}");

    for region in Region::ALL.into_iter().filter(|r| *r != SHOCKED) {
        assert_eq!(control.last().region(region), h.last().region(region));
        assert_eq!(wellbeing(&control, 40, region), wellbeing(&h, 40, region));
    }
}

#[test]
fn births_react_nine_months_later_and_deaths_the_next_month() {
    let shock = supply_event(Supply::Food, 0, 13, 24);
    let mut s = with(baseline(), vec![shock]);
    for r in &mut s.regions {
        // Büyük nüfus, aylık yuvarlamayı önemsiz kılar.
        r.children *= 100;
        r.adults *= 100;
        r.elderly *= 100;
        r.living.supplies = r.living.supplies.map(|v| v * 100);
        r.economy.posts = r.economy.posts.map(|v| v * 100);
        r.economy.start_workers = r.economy.start_workers.map(|v| v * 100);
    }
    let h = run(&s, 30).unwrap();
    let flow = |m: usize| &h.reports()[m - 1].flows[SHOCKED.index()];
    let lost = |m| flow(m).lost_births.iter().sum::<u64>();
    let extra = |m| flow(m).extra_deaths.iter().sum::<u64>();
    assert_eq!((extra(13), lost(21)), (0, 0));
    assert!(extra(14) > 0);
    assert!(lost(22) > 0);
}

#[test]
fn postponed_births_return_but_never_more_than_were_postponed() {
    let shock = supply_event(Supply::Food, 3_000, 13, 30);
    let h = run(&with(baseline(), vec![shock]), 240).unwrap();
    let (mut lost, mut returned) = (0, 0);
    for report in h.reports() {
        let f = &report.flows[SHOCKED.index()];
        lost += f.lost_births[0] + f.lost_births[2];
        returned += f.recovered_births;
        assert!(returned * 2 <= lost);
        assert!(f.births * 10 <= f.base_births * 11);
        let cut: u64 = f.lost_births.iter().sum();
        assert_eq!(f.births + cut, f.base_births + f.recovered_births);
    }
    assert!(returned > 0);
}

#[test]
fn permanent_shortages_hurt_more_when_deeper_and_stay_bounded() {
    let run_at = |bps| {
        let shock = supply_event(Supply::Food, bps, 1, 500);
        run(&with(baseline(), vec![shock]), 500).unwrap()
    };
    let (full, small, big) = (run_at(10_000), run_at(9_000), run_at(8_000));
    let people = |h: &History| h.last().region(SHOCKED).total();
    assert!(people(&full) > people(&small) && people(&small) > people(&big));
    assert!(people(&big) * 2 > people(&full));
    let score = |h: &History| wellbeing(h, 60, SHOCKED).after;
    assert!(score(&full) > score(&small) && score(&small) > score(&big));
}

#[test]
fn repeated_short_shortages_cannot_dodge_the_grace_rule() {
    let shocks = (0..20)
        .map(|i| supply_event(Supply::Food, 0, 13 + i * 3, 13 + i * 3))
        .collect();
    let h = run(&with(baseline(), shocks), 80).unwrap();
    let graces = (1..=80)
        .filter(|m| wellbeing(&h, *m, SHOCKED).needs[Need::Food as usize].grace)
        .count();
    assert_eq!(graces, 1);
}

#[test]
fn grace_returns_after_exactly_twelve_normal_months() {
    let grace_at = |second: u32| {
        let shocks = vec![
            supply_event(Supply::Food, 5_000, 13, 13),
            supply_event(Supply::Food, 5_000, second, second),
        ];
        let h = run(&with(baseline(), shocks), second).unwrap();
        wellbeing(&h, second as usize, SHOCKED).needs[Need::Food as usize].grace
    };
    assert!(!grace_at(25), "yalnız 11 normal ay geçti");
    assert!(grace_at(26), "12 normal ay geçti");
}

#[test]
fn grace_is_not_spent_when_money_is_the_bigger_problem() {
    let mut dear = supply_event(Supply::Food, 9_800, 13, 13);
    dear.prices_bps = 20_000;
    let shortage = supply_event(Supply::Food, 6_000, 14, 15);
    let h = run(&with(baseline(), vec![dear, shortage]), 15).unwrap();
    let food = |m| &wellbeing(&h, m, SHOCKED).needs[Need::Food as usize];
    assert!(food(13).gap.both > 0 && food(13).gap.supply == 0);
    assert!(food(14).grace && food(14).grace_saved > 0);
    assert!(!food(15).grace);
}

#[test]
fn supply_events_include_their_last_month_and_recover_in_steps() {
    let mut event = supply_event(Supply::Food, 5_000, 3, 4);
    event.recovery_months = 1;
    let s = with(baseline(), vec![event]);
    let food: Vec<u64> = (2..=6)
        .map(|m| s.input(m).regions[SHOCKED.index()].living.supplies[0])
        .collect();
    assert_eq!(food, [10_000, 5_000, 5_000, 7_500, 10_000]);
}

#[test]
fn money_and_supply_gaps_are_separated_and_not_multiplied() {
    let mut event = supply_event(Supply::Food, 5_000, 1, 1);
    event.prices_bps = 15_000;
    let h = run(&with(baseline(), vec![event]), 1).unwrap();
    for need in &wellbeing(&h, 1, SHOCKED).needs {
        assert_eq!(
            need.gap.supply + need.gap.money + need.gap.both,
            10_000 - need.coverage_bps
        );
    }
    let food = &wellbeing(&h, 1, SHOCKED).needs[Need::Food as usize];
    let housing = &wellbeing(&h, 1, SHOCKED).needs[Need::Housing as usize];
    assert!((4_990..=5_010).contains(&food.coverage_bps));
    assert!(food.gap.both > 0 && food.gap.supply > 0);
    assert!(housing.gap.money > 0 && housing.gap.supply == 0);
}

#[test]
fn causes_explain_the_target_and_the_change_exactly() {
    let h = run(&crisis(), 120).unwrap();
    let mut previous = h.first().wellbeing(SHOCKED);
    for month in 1..=120 {
        let w = wellbeing(&h, month, SHOCKED);
        let losses: u32 = w.needs.iter().map(moneywar_society::NeedReport::loss).sum();
        assert_eq!(w.target + losses, 10_000 + w.uncounted_loss);
        assert_eq!(w.before, previous);
        assert_eq!(
            i64::from(w.after),
            i64::from(w.before) + i64::from(w.change)
        );
        assert!((-300..=200).contains(&w.change));
        previous = w.after;
    }
}

#[test]
fn leaving_the_workforce_does_not_look_like_an_improvement() {
    let base = baseline();
    let start = State::new(&base).unwrap();
    let normal: MonthInput = base.input(1);
    let mut lower = normal.clone();
    for r in &mut lower.regions {
        r.economy.participation_bps = [0; 3];
    }
    let work = |input: &MonthInput| {
        let mut state: State = start.clone();
        let mut coverage = 0_u32;
        for _ in 0..24 {
            let (next, report) = step(&state, input).unwrap();
            coverage = report.wellbeing[0].needs[Need::Work as usize].coverage_bps;
            state = next;
        }
        coverage
    };
    assert!(work(&lower) <= work(&normal));
}

#[test]
fn priorities_differ_by_community_and_change_slowly() {
    let mut s = baseline();
    s.regions[0].living.urban_bps = 10_000;
    s.regions[4].living.urban_bps = 0;
    let h = run(&s, 60).unwrap();
    let weight = |m: usize, r: usize, n: Need| h.reports()[m].wellbeing[r].needs[n as usize].weight;
    assert!(weight(0, 0, Need::Housing) > weight(0, 4, Need::Housing));
    assert!(weight(0, 4, Need::Care) > weight(0, 0, Need::Care));

    let aging = Scenario::from_json(include_str!("../scenarios/aging.json")).unwrap();
    let h = run(&aging, 500).unwrap();
    let care = |m: usize| h.reports()[m].wellbeing[0].needs[Need::Care as usize].weight;
    assert!(care(499) > care(0));
    for pair in h.reports().windows(2) {
        for need in Need::ALL {
            let [a, b] = [&pair[0], &pair[1]].map(|r| r.wellbeing[0].needs[need as usize].weight);
            assert!(a.abs_diff(b) * 20 <= need.base_weight());
            assert!(b * 4 <= need.base_weight() * 5);
            assert!(a == b || pair[1].month % 12 == 1);
        }
    }
}

#[test]
fn age_mix_barely_moves_the_work_priority() {
    // Yetişkin sayısı ve iş açığı aynı, yalnız toplumun yaşı değişir.
    let priority = |children: u64, elderly: u64| {
        let mut s = baseline();
        for r in &mut s.regions {
            (r.children, r.elderly) = (children, elderly);
        }
        let report = run(&s, 1).unwrap();
        let w = wellbeing(&report, 1, Region::Ege);
        let work = &w.needs[Need::Work as usize];
        work.priority_loss
    };
    let (young, old) = (priority(2_600, 1_500), priority(1_600, 2_500));
    assert!(young.abs_diff(old) <= 25, "{young} / {old}");
}

#[test]
fn crisis_is_the_baseline_plus_two_events() {
    let (crisis, base) = (crisis(), baseline());
    assert_eq!(crisis.events.len(), 2);
    assert_eq!(crisis.regions, base.regions);
    assert_eq!(crisis.labor_rules, base.labor_rules);

    let control = run(&crisis.without_events(), 120).unwrap();
    let shock = run(&crisis, 120).unwrap();
    let gap = |m| {
        i64::from(wellbeing(&control, m, SHOCKED).after)
            - i64::from(wellbeing(&shock, m, SHOCKED).after)
    };
    assert_eq!(gap(60), 0);
    assert!(gap(66) > 500, "{}", gap(66));
    assert!(gap(96) < 100, "{}", gap(96));
}

#[test]
fn price_crisis_lowers_income_without_counting_it_as_a_supply_shortage() {
    let price = Scenario::from_json(include_str!("../scenarios/price_crisis.json")).unwrap();
    assert_eq!(price.without_events().regions, baseline().regions);
    assert_eq!(price.labor_rules, baseline().labor_rules);
    let shock = run(&price, 240).unwrap();
    let control = run(&price.without_events(), 240).unwrap();
    assert!(wellbeing(&shock, 72, SHOCKED).after < wellbeing(&control, 72, SHOCKED).after);
    for month in 61..=72 {
        let w = wellbeing(&shock, month, SHOCKED);
        assert!(w.needs.iter().all(|need| !need.grace));
        assert_eq!(w.needs[Need::Food as usize].gap.supply, 0);
        assert_eq!(
            shock.states()[month].labor(SHOCKED),
            control.states()[month].labor(SHOCKED)
        );
    }
    // Para eksiği gıda ve konut üzerinden doğumu ayrıca azaltmaz.
    let lost = |cause: usize| -> u64 {
        let flows = shock.reports().iter().map(|r| &r.flows[SHOCKED.index()]);
        flows.map(|f| f.lost_births[cause]).sum()
    };
    assert_eq!((lost(0), lost(1)), (0, 0));
    assert!(lost(2) > 0);
}

#[test]
fn job_crisis_loop_does_not_spiral() {
    let mut event = Event::new("uzun iş krizi", Some(SHOCKED), 13, 500);
    event.posts_bps = [7_000, 7_000, 7_000];
    let control = run(&baseline(), 500).unwrap();
    let h = run(&with(baseline(), vec![event]), 500).unwrap();
    let total = |h: &History| h.last().region(SHOCKED).total();
    assert!(total(&h) < total(&control), "{}", total(&h));
    assert!(total(&h) * 10 > total(&control) * 8);
}

#[test]
fn grace_does_not_hide_poverty() {
    let mut s = baseline();
    for r in &mut s.regions {
        r.living.supplies[Supply::Food as usize] = 3_702;
        r.living.supplies[Supply::Heating as usize] = 1_849;
        r.economy.wages = [1; 3];
    }
    let history = run(&s, 24).unwrap();
    let mut checked = 0;
    for month in 1..=24 {
        for need in [Need::Food, Need::Heating] {
            let report = &wellbeing(&history, month, SHOCKED).needs[need as usize];
            let gap = &report.gap;
            if gap.supply + gap.both > 0 && gap.money >= gap.supply {
                assert!(!report.grace, "{need:?}, ay {month}");
                assert_eq!(report.grace_saved, 0);
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn invalid_living_inputs_are_rejected() {
    let broken: [fn(&mut Scenario); 4] = [
        |s| s.regions[0].living.urban_bps = 10_001,
        |s| s.regions[0].living.cold_bps = 10_001,
        |s| s.regions[0].living.supplies[0] = u64::MAX,
        |s| s.events = vec![supply_event(Supply::Food, 20_001, 1, 2)],
    ];
    for (i, change) in broken.iter().enumerate() {
        let mut s = baseline();
        change(&mut s);
        assert!(State::new(&s).is_err(), "bozuk girdi {i}");
    }
}

#[test]
fn swapping_two_regions_swaps_their_wellbeing() {
    let mut s = baseline();
    s.regions[0].living.supplies[Supply::Food as usize] = 8_000;
    let mut swapped = s.clone();
    swapped.regions.swap(0, 4);
    let (a, b) = (run(&s, 120).unwrap(), run(&swapped, 120).unwrap());
    for (x, y) in a.reports().iter().zip(b.reports()) {
        assert_eq!(
            (&x.flows[0], &x.wellbeing[0]),
            (&y.flows[4], &y.wellbeing[4])
        );
        assert_eq!(
            (&x.flows[4], &x.wellbeing[4]),
            (&y.flows[0], &y.wellbeing[0])
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn less_supply_never_raises_the_target(
        supplies in proptest::array::uniform5(0u64..15_000),
        cut in 0usize..5,
        keep_bps in 0u64..10_000,
        wage in 0u64..200,
    ) {
        let mut s = baseline();
        for r in &mut s.regions {
            r.living.supplies = supplies;
            r.economy.wages = [wage; 3];
        }
        let state = State::new(&s).unwrap();
        let input = s.input(1);
        let mut less = input.clone();
        for r in &mut less.regions {
            r.living.supplies[cut] = r.living.supplies[cut] * keep_bps / 10_000;
        }
        let mut poorer = input.clone();
        for r in &mut poorer.regions {
            r.economy.wages = r.economy.wages.map(|w| w * keep_bps / 10_000);
        }
        let mut dearer = input.clone();
        for r in &mut dearer.regions {
            r.economy.basket *= 2;
            r.economy.essentials_cost *= 2;
        }
        // İlk ay yardım payı (grace) karışmasın diye ikinci ay karşılaştırılır.
        let second = |input: &MonthInput| {
            let (next, _) = step(&state, input).unwrap();
            step(&next, input).unwrap().1.wellbeing[0].target
        };
        prop_assert!(second(&less) <= second(&input));
        prop_assert!(second(&poorer) <= second(&input));
        prop_assert!(second(&dearer) <= second(&input));
    }
}
