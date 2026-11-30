//! Göç: aileler daha iyi bir hayat için kalıcı olarak taşınır.

use moneywar_society::{
    Event, History, MigrationRules, MonthInput, Region, Scenario, SocietyError, State, StepReport,
    Supply, run, step,
};
use proptest::prelude::*;

const YEARS_20: usize = 240;
const STEPS: u32 = 500;
const HOME: Region = Region::GuneydoguAnadolu;
const HOST: Region = Region::Marmara;

fn migration() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/migration.json")).unwrap()
}

fn away() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/away.json")).unwrap()
}

fn play(s: &Scenario) -> History {
    run(s, STEPS).unwrap()
}

fn unemployment(h: &History, month: usize, region: Region) -> u64 {
    h.states()[month].labor(region).unemployment_bps()
}

fn moved(h: &History, months: std::ops::RangeInclusive<usize>) -> u64 {
    months
        .flat_map(|m| &h.reports()[m - 1].flows)
        .map(|f| f.departures)
        .sum()
}

#[test]
fn migration_scenario_is_away_plus_the_rule() {
    let mut plain = migration();
    assert!(plain.migration.take().is_some());
    let base = away();
    assert_eq!(plain.regions, base.regions);
    assert_eq!(plain.labor_rules, base.labor_rules);
    assert_eq!(plain.work_elsewhere, base.work_elsewhere);
    assert_eq!(plain.events, base.events);
    assert_eq!(plain.population_effects, base.population_effects);
    assert_eq!(moved(&play(&base), 1..=STEPS as usize), 0);
}

#[test]
fn families_leave_the_worst_region_and_help_those_who_stay() {
    let (with, without) = (play(&migration()), play(&away()));
    let (a, b) = (
        unemployment(&with, YEARS_20, HOME),
        unemployment(&without, YEARS_20, HOME),
    );
    assert!(a + 100 <= b, "{a} {b}");
    let sum = |f: fn(&moneywar_society::MigrationReport) -> u64| -> u64 {
        (with.reports().iter())
            .map(|r| f(&r.migration[HOME.index()]))
            .sum()
    };
    assert!(sum(|m| m.seekers) > 0 && sum(|m| m.children) > 0 && sum(|m| m.inactive) > 0);
}

/// Göç bir bölgeyi iyileştirirken başka bölgeyi bozmamalı ya da boşaltmamalı.
#[test]
fn no_region_is_flooded_or_emptied() {
    let (with, without) = (play(&migration()), play(&away()));
    for month in 12..=STEPS as usize {
        for region in Region::ALL {
            let (a, b) = (
                unemployment(&with, month, region),
                unemployment(&without, month, region),
            );
            assert!(a <= b + 300, "ay {month} {}: {a} {b}", region.name());
            let people = |h: &History| h.states()[month].region(region).total();
            let (a, b) = (people(&with), people(&without));
            assert!(a * 100 >= b * 80, "ay {month} {}: {a} {b}", region.name());
        }
    }
}

#[test]
fn migration_slows_down_and_never_reverses() {
    let h = play(&migration());
    let (first, last) = (moved(&h, 1..=60), moved(&h, 441..=500));
    assert!(first > 0 && last < first, "{first} {last}");
    for from in Region::ALL {
        for to in Region::ALL {
            let went = |a: Region, b: Region| {
                (h.reports().iter()).any(|r| r.migration[a.index()].moved_to[b.index()] > 0)
            };
            assert!(
                !(went(from, to) && went(to, from)),
                "{} ↔ {}",
                from.name(),
                to.name()
            );
        }
    }
}

#[test]
fn identical_regions_do_not_exchange_people() {
    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    s.migration = migration().migration;
    assert!(s.migration.is_some());
    assert_eq!(moved(&play(&s), 1..=STEPS as usize), 0);
}

/// Para eksiği puana girmemeli: gelir zaten ücret ve sepetle sayılıyor.
#[test]
fn money_shortage_is_not_counted_twice() {
    let mut cheap = migration();
    cheap.population_effects = false;
    let mut costly = cheap.clone();
    let economy = &mut costly.regions[HOME.index()].economy;
    // Sepet aynı; yalnız temel ihtiyaçların payı ve para eksiği büyür.
    economy.essentials_cost = economy.basket;
    let (a, b) = (play(&cheap), play(&costly));
    let essentials = |h: &History| h.reports()[0].income[HOME.index()].essentials_bps;
    assert!(essentials(&b) < essentials(&a));
    for (x, y) in a.reports().iter().zip(b.reports()) {
        assert_eq!(x.migration, y.migration);
    }
}

/// Todaro sorunu: yeni iş, gelenler yüzünden işsizliği artırmamalı.
#[test]
fn new_jobs_do_not_raise_unemployment_where_they_open() {
    let base = migration();
    let mut more = base.clone();
    more.regions[HOST.index()].economy.posts[0] += 200;
    let (with, without) = (play(&more), play(&base));
    for month in [60, 120, YEARS_20, STEPS as usize] {
        let (a, b) = (
            unemployment(&with, month, HOST),
            unemployment(&without, month, HOST),
        );
        assert!(a <= b + 50, "ay {month}: {a} {b}");
    }
}

#[test]
fn a_short_shock_does_not_start_a_flight() {
    let mut event = Event::new("kısa kriz", Some(HOST), 121, 122);
    event.wages_bps = 5_000;
    let mut s = migration();
    s.events = vec![event];
    let h = play(&s);
    let left = |m: usize| h.reports()[m - 1].flows[HOST.index()].departures;
    assert_eq!((121..=140).map(left).sum::<u64>(), 0);
}

/// Bütün bölgeler aynı, başka bölgede çalışma ve nüfus etkileri kapalı.
fn same_regions() -> Scenario {
    let mut s = migration();
    s.work_elsewhere = None;
    s.population_effects = false;
    let base = s.regions[0].clone();
    s.regions = Region::ALL.map(|_| base.clone());
    s
}

/// Eşik yüzdedir: yüksek gelirli meslekler de %15'ten az fark için taşınmaz.
#[test]
fn the_threshold_is_relative_to_income() {
    let mut s = same_regions();
    // Ücret ve destek %10 fazla; eşik %15.
    let host = &mut s.regions[HOST.index()].economy;
    host.wages = host.wages.map(|w| w * 11 / 10);
    host.support.unemployed = host.support.unemployed * 11 / 10;
    assert_eq!(moved(&play(&s), 1..=12), 0);
}

#[test]
fn a_lasting_supply_shortage_makes_people_leave() {
    let mut s = same_regions();
    assert_eq!(moved(&play(&s), 1..=60), 0);
    s.regions[HOME.index()].living.supplies[Supply::Food as usize] /= 2;
    let h = play(&s);
    let left: u64 = (h.reports()[..60].iter())
        .map(|r| r.flows[HOME.index()].departures)
        .sum();
    assert!(left > 0 && left == moved(&h, 1..=60));
}

/// Beklenen gelire işsizlerin desteği de girer.
#[test]
fn unemployment_support_is_part_of_expected_income() {
    let mut s = same_regions();
    s.regions[HOST.index()].economy.support.unemployed *= 30;
    let h = play(&s);
    let came: u64 = (h.reports()[..60].iter())
        .map(|r| r.flows[HOST.index()].arrivals)
        .sum();
    assert!(came > 0);
}

/// Ücret ne kadar yüksek olsa da iş bulmanın daha zor olduğu yere gidilmez.
#[test]
fn high_wages_do_not_draw_people_to_higher_unemployment() {
    let mut s = same_regions();
    s.regions[HOST.index()].economy.wages = s.regions[0].economy.wages.map(|w| w * 2);
    assert!(moved(&play(&s), 1..=60) > 0);
    let host = &mut s.regions[HOST.index()].economy;
    host.posts = host.posts.map(|p| p * 85 / 100);
    host.start_workers = host.start_workers.map(|w| w * 80 / 100);
    let h = play(&s);
    for month in 1..=60 {
        assert!(unemployment(&h, month, HOST) > unemployment(&h, month, HOME));
    }
    assert_eq!(moved(&h, 1..=60), 0);
}

/// İş bulma kolaylığı son aylara birlikte bakılarak ölçülür: tek iyi ay
/// yetmez, ama kalıcı iyileşme göçü başlatır.
#[test]
fn jobs_must_stay_easier_to_find_before_people_move() {
    let mut s = same_regions();
    let host = &mut s.regions[HOST.index()].economy;
    host.wages = host.wages.map(|w| w * 2);
    host.posts = host.posts.map(|p| p * 110 / 100);
    host.start_workers = host.start_workers.map(|w| w * 80 / 100);
    let h = play(&s);
    let better = (1..=60)
        .find(|month| unemployment(&h, *month, HOST) < unemployment(&h, *month, HOME))
        .unwrap();
    assert!(better > 1, "ay {better}");
    assert_eq!(moved(&h, 1..=better + 1), 0, "ay {better}");
    assert!(moved(&h, better + 2..=better + 24) > 0, "ay {better}");
}

/// Herkes kendi yeterliğindeki işsizliğe bakar: Temel eğitimlilere iş az diye
/// diğerleri, kendilerine iş bol olan yere gitmekten vazgeçmez.
#[test]
fn people_look_at_unemployment_for_their_own_qualification() {
    let mut s = same_regions();
    let host = &mut s.regions[HOST.index()].economy;
    host.wages = host.wages.map(|w| w * 2);
    host.posts[0] = host.posts[0] * 60 / 100;
    host.start_workers[0] = host.start_workers[0] * 60 / 100;
    host.posts[1] = host.posts[1] * 120 / 100;
    host.posts[2] = host.posts[2] * 120 / 100;
    let h = play(&s);
    for month in 1..=60 {
        assert!(unemployment(&h, month, HOST) > unemployment(&h, month, HOME));
    }
    assert!(moved(&h, 1..=60) > 0);
}

/// Ayda bir kişiden az taşınırsa kesirler birikip sonunda kişi olur.
#[test]
fn slow_migration_is_not_lost_to_rounding() {
    let mut s = same_regions();
    s.migration.as_mut().unwrap().speed_bps = 20;
    let host = &mut s.regions[HOST.index()].economy;
    host.wages = host.wages.map(|w| w * 13 / 10);
    let h = play(&s);
    let first = |m: usize| h.reports()[m - 1].flows[HOST.index()].arrivals;
    assert_eq!(first(1), 0);
    assert!((1..=60).map(first).sum::<u64>() > 0);
}

#[test]
fn nobody_moves_into_a_region_without_free_housing() {
    let mut s = migration();
    for r in &mut s.regions {
        r.living.supplies[Supply::Housing as usize] = 0;
    }
    assert_eq!(moved(&play(&s), 1..=STEPS as usize), 0);
}

#[test]
fn swapping_two_regions_swaps_their_migration() {
    let original = migration();
    let mut swapped = original.clone();
    swapped.regions.swap(0, 6);
    let (a, b) = (play(&original), play(&swapped));
    assert!(moved(&a, 1..=YEARS_20) > 0);
    for (x, y) in a.reports().iter().zip(b.reports()).take(YEARS_20) {
        for (i, j) in [(0, 6), (6, 0), (2, 2), (5, 5)] {
            assert_eq!(x.flows[i], y.flows[j], "ay {}", x.month);
        }
    }
}

#[test]
fn invalid_rules_are_rejected() {
    let broken: [fn(&mut MigrationRules); 4] = [
        |r| r.min_gap_bps = 0,
        |r| r.min_gap_bps = 10_001,
        |r| r.speed_bps = 10_001,
        |r| r.max_share_bps = 10_001,
    ];
    for (i, change) in broken.iter().enumerate() {
        let mut s = migration();
        change(s.migration.as_mut().unwrap());
        assert!(
            matches!(State::new(&s), Err(SocietyError::InvalidMigrationRules)),
            "bozuk girdi {i}"
        );
    }
}

fn check_region(
    (old, new): (&State, &State),
    input: &MonthInput,
    report: &StepReport,
    region: Region,
) -> Result<(), TestCaseError> {
    let i = region.index();
    let (flow, went) = (&report.flows[i], &report.migration[i]);
    let arrived: u64 = report.migration.iter().map(|m| m.moved_to[i]).sum();
    prop_assert_eq!(flow.opening, old.region(region).total());
    prop_assert_eq!(flow.closing, new.region(region).total());
    prop_assert_eq!(
        flow.closing + flow.deaths() + flow.departures,
        flow.opening + flow.births + flow.arrivals
    );
    prop_assert_eq!(flow.arrivals, arrived);
    prop_assert_eq!(flow.departures, went.moved_to.iter().sum::<u64>());
    prop_assert_eq!(
        flow.departures,
        went.seekers + went.inactive + went.children
    );
    prop_assert_eq!(went.moved_to[i], 0);
    prop_assert!(went.seekers <= old.labor(region).unemployed_total());
    prop_assert_eq!(new.labor(region).total(), new.region(region).adults_total());
    let share = u64::from(input.migration.as_ref().unwrap().max_share_bps);
    for moved in [flow.arrivals, flow.departures] {
        prop_assert!(moved * 10_000 <= flow.opening * share);
    }
    if arrived > 0 {
        let visitors: u64 = Region::ALL
            .iter()
            .flat_map(|home| old.labor(*home).away_to(region))
            .sum();
        let present = flow.opening + visitors - old.labor(region).away_total() + arrived;
        let housing = input.regions[i].living.supplies[Supply::Housing as usize];
        prop_assert!(present <= housing);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn people_always_balance(
        posts in proptest::array::uniform7(0u64..4_000),
        adults in proptest::array::uniform7(1u64..8_000),
        children in proptest::array::uniform7(0u64..8_000),
        housing in proptest::array::uniform7(0u64..30_000),
        min_gap_bps in 1u32..=3_000,
        speed_bps in 0u32..=10_000,
        max_share_bps in 0u32..=10_000,
    ) {
        let mut s = migration();
        s.migration = Some(MigrationRules { min_gap_bps, speed_bps, max_share_bps });
        for (i, r) in s.regions.iter_mut().enumerate() {
            (r.adults, r.children) = (adults[i], children[i]);
            r.economy.start_workers = [0; 6];
            r.economy.posts = [posts[i], posts[i] / 2, posts[i] / 4];
            r.living.supplies[Supply::Housing as usize] = housing[i];
        }
        let mut state = State::new(&s).unwrap();
        for _ in 0..40 {
            let input = s.input(state.month() + 1);
            let (next, report) = step(&state, &input).unwrap();
            for region in Region::ALL {
                check_region((&state, &next), &input, &report, region)?;
            }
            state = next;
        }
    }
}
