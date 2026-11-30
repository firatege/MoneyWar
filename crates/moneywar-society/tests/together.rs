//! Bütün sistemler birlikte: nüfus, iş, refah, eğitim, zanaat, başka bölgede
//! çalışma ve göç. Sınırlar ölçümden önce yazıldı.

use moneywar_society::{
    CraftEconomy, Event, History, Job, MonthInput, Region, RegionFlow, Scenario, State, StepReport,
    Supply, run, step,
};
use proptest::prelude::*;

const STEPS: u32 = 500;
const MONTHS: [usize; 4] = [120, 240, 360, 500];
/// 100 yıl.
const LONG: u32 = 1_200;
const CENTER: Region = Region::Marmara;

fn together() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/together.json")).unwrap()
}

fn migration() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/migration.json")).unwrap()
}

fn play(s: &Scenario) -> History {
    run(s, STEPS).unwrap()
}

fn working_away(h: &History, month: usize) -> u64 {
    let state = &h.states()[month];
    Region::ALL
        .map(|r| state.labor(r).away_total())
        .iter()
        .sum()
}

fn moved(h: &History, months: std::ops::RangeInclusive<usize>) -> u64 {
    (h.reports()[months.start() - 1..*months.end()].iter())
        .flat_map(|r| &r.flows)
        .map(|f| f.departures)
        .sum()
}

/// Son 12 ayda başka bölgeye çalışmaya gidenler.
fn left_last_year(h: &History, month: usize) -> u64 {
    (h.reports()[month - 12..month].iter().flat_map(|r| &r.away))
        .map(|a| a.left.iter().sum::<u64>())
        .sum()
}

/// İki yol da sürmeli; göç hiçbir bölgeyi bozmamalı ya da boşaltmamalı.
/// Karşılaştırma, aynı senaryonun göçsüz hâliyledir.
fn check_limits(name: &str, s: &Scenario) {
    let mut closed = s.clone();
    closed.migration = None;
    let (with, without) = (play(s), play(&closed));
    for month in MONTHS {
        let away = working_away(&with, month);
        assert!(away >= 50, "{name}, ay {month}: dışarıda {away}");
        assert!(left_last_year(&with, month) > 0, "{name}, ay {month}");
    }
    let moves = |a: Region, b: Region| -> u64 {
        (with.reports().iter())
            .map(|r| r.migration[a.index()].moved_to[b.index()])
            .sum()
    };
    let pairs = || {
        Region::ALL
            .into_iter()
            .flat_map(|a| Region::ALL.map(|b| (a, b)))
    };
    let total: u64 = pairs().map(|(a, b)| moves(a, b)).sum();
    assert!(total >= 100, "{name}: {total} kişi taşındı");
    assert!(moved(&with, 401..=500) > 0, "{name}: göç durdu");
    assert!(
        !pairs().any(|(a, b)| moves(a, b) > 0 && moves(b, a) > 0),
        "{name}"
    );
    for month in 12..=STEPS as usize {
        for region in Region::ALL {
            let at = format!("{name}, ay {month} {}", region.name());
            let rate = |h: &History| h.states()[month].labor(region).unemployment_bps();
            let (a, b) = (rate(&with), rate(&without));
            assert!(a <= b + 300 && (200..=2_500).contains(&a), "{at}: {a} {b}");
            let people = |h: &History| h.states()[month].region(region).total();
            let (a, b) = (people(&with), people(&without));
            assert!(a * 100 >= b * 80, "{at}: {a} {b}");
        }
    }
}

#[test]
fn scenario_is_migration_with_craft_and_a_growing_center() {
    let (mut plain, base) = (together(), migration());
    let craft = Scenario::from_json(include_str!("../scenarios/craft.json")).unwrap();
    for (i, (ours, old)) in plain.regions.iter_mut().zip(&base.regions).enumerate() {
        let (example, economy) = (&craft.regions[i].economy, &mut ours.economy);
        assert_eq!(economy.craft.posts, example.craft.posts);
        assert_eq!(economy.craft.training_places, example.craft.training_places);
        // Zanaat ücretinin genel ücrete oranı örnekteki gibidir (yuvarlanmış).
        let scaled = |wage: u64| (wage * economy.wages[0] + 47) / example.wages[0];
        assert_eq!(economy.craft.wage, scaled(example.craft.wage));
        assert_eq!(
            economy.craft.apprentice_wage,
            scaled(example.craft.apprentice_wage)
        );
        let growth = if i == CENTER.index() { 75 } else { 0 };
        assert_eq!(economy.yearly_job_growth_bps, growth);
        assert_eq!(economy.yearly_supply_growth_bps, growth);
        // Zanaat işleri genel işlerin yerine geçer; toplam iş değişmez.
        economy.posts[0] += economy.craft.posts;
        economy.start_workers[0] += economy.craft.posts;
        economy.craft = CraftEconomy::default();
        economy.yearly_job_growth_bps = old.economy.yearly_job_growth_bps;
        economy.yearly_supply_growth_bps = old.economy.yearly_supply_growth_bps;
    }
    (plain.name, plain.description) = (base.name.clone(), base.description.clone());
    assert_eq!(plain, base);
}

#[test]
fn working_away_and_migration_both_last() {
    check_limits("hep birlikte", &together());
}

/// 100 yıl sonra da iki yol sürmeli.
#[test]
fn both_still_work_after_a_hundred_years() {
    let h = run(&together(), LONG).unwrap();
    for month in [800, LONG as usize] {
        let away = working_away(&h, month);
        assert!(
            away >= 50 && left_last_year(&h, month) > 0,
            "ay {month}: {away}"
        );
        assert!(moved(&h, month - 99..=month) > 0, "ay {month}");
    }
}

/// Merkez büyümezse başka bölgede çalışma söner. Tek fark büyümedir.
#[test]
fn working_away_fades_without_a_growing_center() {
    let mut s = together();
    let center = &mut s.regions[CENTER.index()].economy;
    (
        center.yearly_job_growth_bps,
        center.yearly_supply_growth_bps,
    ) = (0, 0);
    let away = working_away(&play(&s), STEPS as usize);
    assert!(away < 50, "{away}");
}

#[test]
fn craft_keeps_masters_with_everything_open() {
    let h = play(&together());
    for month in MONTHS {
        for region in Region::ALL {
            let masters = h.states()[month].labor(region).masters_in_workforce();
            assert!(masters >= 60, "ay {month} {}: {masters}", region.name());
        }
    }
}

#[test]
fn limits_hold_when_important_numbers_change_by_a_fifth() {
    type Change = (&'static str, fn(&mut Scenario, u32));
    let changes: [Change; 7] = [
        ("büyüme", |s, p| {
            let e = &mut s.regions[CENTER.index()].economy;
            e.yearly_job_growth_bps = e.yearly_job_growth_bps * p / 100;
            e.yearly_supply_growth_bps = e.yearly_supply_growth_bps * p / 100;
        }),
        ("göç eşiği", |s, p| {
            let r = s.migration.as_mut().unwrap();
            r.min_gap_bps = r.min_gap_bps * p / 100;
        }),
        ("göç hızı", |s, p| {
            let r = s.migration.as_mut().unwrap();
            r.speed_bps = r.speed_bps * p / 100;
        }),
        ("yol masrafı", |s, p| {
            let r = s.work_elsewhere.as_mut().unwrap();
            r.travel_cost = r.travel_cost * u64::from(p) / 100;
        }),
        ("en az kazanç", |s, p| {
            let r = s.work_elsewhere.as_mut().unwrap();
            r.min_gain = r.min_gain * u64::from(p) / 100;
        }),
        ("işe alım hızı", |s, p| {
            s.labor_rules.fill_bps = s.labor_rules.fill_bps * p / 100;
        }),
        ("iş bulma hızı", |s, p| {
            s.labor_rules.contact_bps = s.labor_rules.contact_bps * p / 100;
        }),
    ];
    for (name, change) in changes {
        for percent in [80, 120] {
            let mut s = together();
            change(&mut s, percent);
            assert_ne!(s, together(), "{name}");
            check_limits(&format!("{name} %{percent}"), &s);
        }
    }
}

const CRISIS_END: usize = 126;

/// Altı aylık kriz (121–126): gıda −%40, istenirse işler de −%30.
fn crisis(hit: Region, with_jobs: bool) -> Scenario {
    let mut event = Event::new("kriz", Some(hit), 121, 126);
    event.supplies_bps[Supply::Food as usize] = 6_000;
    if with_jobs {
        event.posts_bps = [7_000; 3];
        event.craft_posts_bps = 7_000;
    }
    let mut s = together();
    s.events = vec![event];
    s
}

/// Kriz bittikten 12 ay sonra refah, krizsiz hâline en fazla 3 puan uzak.
fn check_recovery(with_jobs: bool) {
    let control = play(&together());
    for hit in Region::ALL {
        let h = play(&crisis(hit, with_jobs));
        let score = |h: &History, m: usize| h.states()[m].wellbeing(hit);
        assert!(score(&h, CRISIS_END) + 100 < score(&control, CRISIS_END));
        let month = CRISIS_END + 12;
        let gap = score(&h, month).abs_diff(score(&control, month));
        assert!(gap <= 300, "{}: {gap}", hit.name());
    }
}

#[test]
fn every_region_recovers_from_a_food_crisis() {
    check_recovery(false);
}

#[test]
fn every_region_recovers_from_a_double_crisis() {
    check_recovery(true);
}

#[test]
fn a_double_crisis_does_not_spread() {
    let control = play(&together());
    for hit in Region::ALL {
        let h = play(&crisis(hit, true));
        for month in 121..=STEPS as usize {
            let score = |h: &History, r: Region| h.states()[month].wellbeing(r);
            for other in Region::ALL.into_iter().filter(|r| *r != hit) {
                let gap = score(&h, other).abs_diff(score(&control, other));
                assert!(gap <= 500, "ay {month} {}: {gap}", other.name());
            }
            let (a, b) = (h.states()[month].total(), control.states()[month].total());
            assert!(a.abs_diff(b) * 100 <= b * 2, "ay {month}: {a} {b}");
        }
    }
}

#[test]
fn swapping_two_regions_swaps_every_result() {
    let mut swapped = together();
    swapped.regions.swap(0, 6);
    let (a, b) = (play(&together()), play(&swapped));
    for (x, y) in a.reports().iter().zip(b.reports()) {
        for (i, j) in [(0, 6), (6, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5)] {
            assert_eq!(x.flows[i], y.flows[j], "ay {}", x.month);
            assert_eq!(x.labor[i], y.labor[j], "ay {}", x.month);
            assert_eq!(x.income[i], y.income[j], "ay {}", x.month);
            assert_eq!(x.wellbeing[i], y.wellbeing[j], "ay {}", x.month);
        }
    }
}

/// Ödenen her ücret ya eve ya geçime ya yola gider; yerel ücretler de tamdır.
fn check_money(
    state: &State,
    input: &MonthInput,
    report: &StepReport,
) -> Result<(), TestCaseError> {
    for (i, region) in Region::ALL.into_iter().enumerate() {
        let (labor, economy) = (state.labor(region), &input.regions[i].economy);
        let local: u64 = (Job::ALL.into_iter())
            .map(|job| labor.employed_in(job) * economy.wages[job as usize])
            .sum();
        let apprentices = labor.apprentices * economy.apprentice_wage;
        prop_assert_eq!(report.income[i].wages, local + apprentices);
        let earned: u64 = (Region::ALL.into_iter())
            .map(|host| {
                let wages = input.regions[host.index()].economy.wages;
                let jobs = labor.away_to(host);
                jobs.iter()
                    .zip(wages)
                    .map(|(n, wage)| n * wage)
                    .sum::<u64>()
            })
            .sum();
        let away = &report.away[i];
        prop_assert_eq!(away.sent + away.living + away.travel, earned);
        prop_assert_eq!(report.income[i].sent, away.sent);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Her ay her şey değişirken ülkede kimse kaybolmamalı, çoğalmamalı.
    #[test]
    fn people_balance_with_everything_open(
        months in proptest::collection::vec(
            (
                proptest::array::uniform7(0u64..3_000),
                proptest::array::uniform7(0u64..25_000),
                proptest::array::uniform7(20u64..300),
                any::<bool>(),
                any::<bool>(),
            ),
            120,
        ),
    ) {
        let s = together();
        let mut state = State::new(&s).unwrap();
        for (posts, supply, wages, away_open, migration_open) in months {
            let mut input = s.input(state.month() + 1);
            for (i, r) in input.regions.iter_mut().enumerate() {
                r.economy.posts = [posts[i], posts[i] / 2, posts[i] / 4, posts[i] / 10];
                r.economy.wages = [1, 2, 3, 2].map(|n| wages[i] * n);
                r.living.supplies = [supply[i]; 5];
            }
            input.work_elsewhere = input.work_elsewhere.filter(|_| away_open);
            input.migration = input.migration.filter(|_| migration_open);
            let (next, report) = step(&state, &input).unwrap();
            let sum = |f: fn(&RegionFlow) -> u64| -> u64 {
                report.flows.iter().map(f).sum()
            };
            prop_assert_eq!(sum(|f| f.arrivals), sum(|f| f.departures));
            prop_assert_eq!(next.total() + sum(RegionFlow::deaths), state.total() + sum(|f| f.births));
            for (i, region) in Region::ALL.into_iter().enumerate() {
                let labor = next.labor(region);
                prop_assert_eq!(labor.total(), next.region(region).adults_total());
                let guests = report.away[i].incoming;
                for (j, job) in Job::ALL.into_iter().enumerate() {
                    let used = labor.employed_in(job) + guests[j] + report.labor[i].vacancies[j];
                    prop_assert_eq!(used, input.regions[i].economy.posts[j]);
                }
            }
            check_money(&next, &input, &report)?;
            state = next;
        }
    }
}
