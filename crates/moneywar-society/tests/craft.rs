//! Zanaat: çırak → usta. Ustalar ihtiyaç kadar yeni çırak yetiştirir.

use moneywar_society::{
    CraftEconomy, Event, HiringLimit, History, IncomeReport, Job, Labor, LaborReport, Region,
    Scenario, SocietyError, State, run, step,
};
use proptest::prelude::*;

const REGION: Region = Region::Ege;
const CRAFT: usize = Job::Craft as usize;
const YEARS_20: u32 = 240;
const POSTS: u64 = 100;
const PLACES: u64 = 20;

fn baseline() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap()
}

/// Dengeli senaryo + zanaat; nüfus etkileri kapalı, zanaat işi sabit.
fn with_craft(posts: u64, training_places: u64) -> Scenario {
    let mut s = baseline();
    s.population_effects = false;
    for r in &mut s.regions {
        r.economy.yearly_job_growth_bps = 0;
        r.economy.craft = CraftEconomy {
            posts,
            wage: 120,
            apprentice_wage: 60,
            training_places,
        };
    }
    s
}

fn play(s: &Scenario) -> History {
    run(s, YEARS_20).unwrap()
}

fn labor(h: &History, month: usize) -> &Labor {
    h.states()[month].labor(REGION)
}

fn report(h: &History, month: usize) -> &LaborReport {
    &h.reports()[month - 1].labor[REGION.index()]
}

fn income(h: &History, month: usize) -> &IncomeReport {
    &h.reports()[month - 1].income[REGION.index()]
}

fn total_income(h: &History, month: usize) -> u64 {
    income(h, month).wages + income(h, month).support
}

fn working_masters(h: &History, month: usize) -> u64 {
    labor(h, month).employed_in(Job::Craft)
}

#[test]
fn training_without_craft_posts_changes_nothing() {
    let (with, without) = (play(&with_craft(0, PLACES)), play(&with_craft(0, 0)));
    assert_eq!(with.states(), without.states());
    for (a, b) in with.reports().iter().zip(without.reports()) {
        assert_eq!((&a.labor, &a.income), (&b.labor, &b.income));
    }
    assert_eq!(labor(&with, 240).masters(), 0);
    assert_eq!(labor(&with, 240).apprentices, 0);
}

#[test]
fn no_masters_and_no_centre_means_no_apprentices() {
    let h = play(&with_craft(POSTS, 0));
    for month in 1..=240 {
        assert_eq!(labor(&h, month).masters() + labor(&h, month).apprentices, 0);
        let report = report(&h, month);
        assert_eq!(report.vacancies[CRAFT], POSTS);
        assert_eq!(report.limits[CRAFT], HiringLimit::NoQualifiedSeekers);
    }
}

#[test]
fn masters_appear_gradually_and_train_others() {
    let h = play(&with_craft(POSTS, PLACES));
    assert_eq!(labor(&h, 1).masters(), 0);
    let masters = |m| labor(&h, m).masters();
    assert!(masters(12) <= 10, "{}", masters(12));
    assert!(masters(12) < masters(60) && masters(60) < masters(120));
    assert!(working_masters(&h, 240) >= 60);
    // Merkezin tek başına yetiştirebileceğinden fazla çırak olmalı.
    let most = (1..=240).map(|m| labor(&h, m).apprentices).max();
    assert!(most > Some(PLACES), "{most:?}");
}

/// Genel işler Temel eğitimlilerin hepsini alırsa zanaat yıllar içinde söner.
#[test]
fn craft_does_not_fade_over_the_decades() {
    let craft = Scenario::from_json(include_str!("../scenarios/craft.json")).unwrap();
    let h = run(&craft, 500).unwrap();
    for month in 240..=500 {
        let now = working_masters(&h, month);
        assert!(now >= 60, "ay {month}: {now}");
    }
}

#[test]
fn training_stops_when_there_are_enough_masters() {
    let h = play(&with_craft(POSTS, 1_000));
    for month in 1..=240 {
        let now = labor(&h, month);
        assert!(
            now.masters_in_workforce() + now.apprentices <= POSTS,
            "ay {month}: {now:?}"
        );
    }
}

/// Adil karşılaştırma: zanaat işleri ikisinde de var, yalnız çıraklık farklı.
#[test]
fn training_for_open_craft_posts_raises_income() {
    let (with, without) = (
        play(&with_craft(POSTS, PLACES)),
        play(&with_craft(POSTS, 0)),
    );
    let at = |m| (total_income(&with, m), total_income(&without, m));
    let (a, b) = at(12);
    assert!(a.abs_diff(b) * 10_000 <= b * 50, "{a} {b}");
    let (a, b) = at(240);
    assert!(a * 100 >= b * 101, "{a} {b}");
    assert!(income(&with, 240).protected_bps >= income(&without, 240).protected_bps);
}

/// Ustalar Temel eğitimlidir: usta olmak tek başına işgücünü büyütmemeli.
#[test]
fn becoming_a_master_does_not_create_workers() {
    let (with, without) = (
        play(&with_craft(POSTS, PLACES)),
        play(&with_craft(POSTS, 0)),
    );
    for month in 0..=240 {
        let (a, b) = (labor(&with, month), labor(&without, month));
        assert_eq!(a.total(), b.total());
        assert!(a.workforce().abs_diff(b.workforce()) <= 10, "ay {month}");
    }
}

#[test]
fn craft_recovers_after_all_its_posts_close() {
    let mut s = with_craft(POSTS, PLACES);
    let mut event = Event::new("zanaat krizi", Some(REGION), 121, 144);
    event.craft_posts_bps = 0;
    s.events = vec![event];
    let h = play(&s);
    assert!(report(&h, 121).layoffs[CRAFT] > 0);
    let after = labor(&h, 121);
    // Ustalık kaybolmaz; ustalar işsiz kalır ya da genel işlere geçer.
    assert!(after.masters() > 0 && working_masters(&h, 121) == 0);
    for month in 121..=144 {
        assert_eq!(working_masters(&h, month), 0);
        assert_eq!(report(&h, month).apprentices_started, 0);
    }
    assert!(labor(&h, 144).overqualified() > 0);
    assert!(working_masters(&h, 240) >= 60);
}

#[test]
fn craft_lives_only_where_it_is_open() {
    let mut s = with_craft(0, 0);
    s.regions[0].economy.craft = with_craft(POSTS, PLACES).regions[0].economy.craft.clone();
    // 0 = Marmara, 4 = Karadeniz.
    let mut swapped = s.clone();
    swapped.regions.swap(0, 4);
    let (a, b) = (play(&s), play(&swapped));
    for (x, y) in a.reports().iter().zip(b.reports()) {
        assert_eq!((&x.labor[0], &x.income[0]), (&y.labor[4], &y.income[4]));
        assert_eq!((&x.labor[4], &x.income[4]), (&y.labor[0], &y.income[0]));
    }
    assert!(a.last().labor(Region::Marmara).masters() > 0);
    assert_eq!(a.last().labor(Region::Karadeniz).masters(), 0);
}

#[test]
fn craft_scenario_is_the_baseline_plus_craft() {
    let craft = Scenario::from_json(include_str!("../scenarios/craft.json")).unwrap();
    let mut plain = craft.clone();
    for r in &mut plain.regions {
        assert!(r.economy.craft.posts > 0);
        r.economy.craft = CraftEconomy::default();
    }
    assert_eq!(plain.regions, baseline().regions);
    assert_eq!(plain.labor_rules, baseline().labor_rules);
    let h = run(&craft, 500).unwrap();
    for month in 12..=500 {
        let now = labor(&h, month).unemployment_bps();
        assert!((300..=1_200).contains(&now), "ay {month}: {now}");
    }
}

#[test]
fn invalid_craft_inputs_are_rejected() {
    let broken: [fn(&mut CraftEconomy); 4] = [
        |c| c.posts = u64::MAX,
        |c| c.training_places = u64::MAX,
        |c| c.wage = u64::MAX,
        |c| c.apprentice_wage = u64::MAX,
    ];
    for (i, change) in broken.iter().enumerate() {
        let mut s = with_craft(POSTS, PLACES);
        change(&mut s.regions[0].economy.craft);
        assert!(
            matches!(State::new(&s), Err(SocietyError::InvalidEconomy { .. })),
            "bozuk girdi {i}"
        );
    }
    let mut event = Event::new("çok büyük", None, 1, 2);
    event.craft_posts_bps = 20_001;
    let mut s = with_craft(POSTS, PLACES);
    s.events = vec![event];
    assert!(matches!(
        s.validate(),
        Err(SocietyError::InvalidEvent { .. })
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn craft_always_balances(
        posts in 0u64..2_000,
        places in 0u64..500,
        cut_bps in 0u32..=20_000,
        rates in proptest::array::uniform4(0u32..=5_000),
        deaths in 0u32..=2_000,
    ) {
        let mut s = with_craft(posts, places);
        s.labor_rules.separation_bps = rates[0];
        s.labor_rules.fill_bps = rates[1];
        s.labor_rules.contact_bps = rates[2];
        s.labor_rules.participation_speed_bps = rates[3];
        for r in &mut s.regions {
            r.rates.adult_death_bps = deaths;
        }
        let mut event = Event::new("değişim", None, 20, 40);
        event.craft_posts_bps = cut_bps;
        s.events = vec![event];
        let mut state = State::new(&s).unwrap();
        for _ in 0..60 {
            let input = s.input(state.month() + 1);
            let posts = input.regions[REGION.index()].economy.posts;
            let (next, result) = step(&state, &input).unwrap();
            let (old, new) = (state.labor(REGION), next.labor(REGION));
            let flow = &result.labor[REGION.index()];
            prop_assert_eq!(new.total(), next.region(REGION).adults_total());
            for job in Job::ALL {
                let filled = new.employed_in(job);
                prop_assert_eq!(filled + flow.vacancies[job as usize], posts[job as usize]);
            }
            let hires: u64 = flow.hires.iter().sum();
            let layoffs: u64 = flow.layoffs.iter().sum();
            prop_assert_eq!(
                new.employed() + flow.worker_deaths + flow.worker_retirements
                    + flow.turnover + layoffs + flow.apprentices_finished,
                old.employed() + hires + flow.apprentices_started);
            // Çırak alındıysa hem yer hem usta ihtiyacı vardı.
            if flow.apprentices_started > 0 {
                // Çıraklık işe alımdan önce: bu ay işe girenler sayılmaz.
                let places = 2 * old.employed_in(Job::Craft) + places;
                prop_assert!(new.apprentices <= places);
                prop_assert!(
                    new.masters_in_workforce() + new.apprentices <= posts[CRAFT]);
            }
            let income = &result.income[REGION.index()];
            prop_assert_eq!(
                income.groups.iter().map(|g| g.people).sum::<u64>(),
                next.region(REGION).total());
            prop_assert_eq!(
                income.groups.iter().map(|g| g.income).sum::<u64>(),
                income.wages + income.support);
            state = next;
        }
    }
}
