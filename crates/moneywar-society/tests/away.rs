//! Başka bölgede çalışma: ev aynı kalır, kişi başka bölgede çalışıp para yollar.

use moneywar_society::{
    AwayReport, AwayRules, CraftEconomy, Event, History, IncomeReport, Job, Labor, LaborReport,
    MonthInput, People, Region, Scenario, SocietyError, State, StepReport, Supply, run, step,
};
use proptest::prelude::*;

const YEARS_20: usize = 240;
/// Farklı Bölgeler senaryosunda işsizliğin en yüksek olduğu bölge.
const HOME: Region = Region::GuneydoguAnadolu;
/// Aynı senaryoda boş işin en çok olduğu bölge.
const HOST: Region = Region::Marmara;

fn away() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/away.json")).unwrap()
}

fn mixed() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/mixed.json")).unwrap()
}

fn rules(s: &mut Scenario) -> &mut AwayRules {
    s.work_elsewhere.as_mut().unwrap()
}

fn play(s: &Scenario) -> History {
    run(s, 240).unwrap()
}

fn away_from(h: &History, month: usize, region: Region) -> u64 {
    h.states()[month].labor(region).away_total()
}

fn all_away(h: &History, month: usize) -> u64 {
    Region::ALL.iter().map(|r| away_from(h, month, *r)).sum()
}

fn unemployment(h: &History, month: usize, region: Region) -> u64 {
    h.states()[month].labor(region).unemployment_bps()
}

fn national_unemployed(h: &History, month: usize) -> u64 {
    let state = &h.states()[month];
    Region::ALL
        .iter()
        .map(|r| state.labor(*r).unemployed_total())
        .sum()
}

fn with_event(change: impl Fn(&mut Event)) -> History {
    let mut event = Event::new("kriz", Some(HOST), 121, 144);
    change(&mut event);
    let mut s = away();
    s.events = vec![event];
    play(&s)
}

#[test]
fn away_scenario_is_mixed_plus_the_rule() {
    let mut plain = away();
    assert!(plain.work_elsewhere.take().is_some());
    assert_eq!(plain.regions, mixed().regions);
    assert_eq!(plain.labor_rules, mixed().labor_rules);
    assert_eq!(plain.events, mixed().events);
    assert_eq!(plain.population_effects, mixed().population_effects);
    let h = play(&mixed());
    assert!((0..=YEARS_20).all(|m| all_away(&h, m) == 0));
}

#[test]
fn people_leave_where_jobs_are_short_and_help_their_home() {
    let (with, without) = (play(&away()), play(&mixed()));
    assert!(away_from(&with, YEARS_20, HOME) > 0);
    let (a, b) = (
        unemployment(&with, YEARS_20, HOME),
        unemployment(&without, YEARS_20, HOME),
    );
    assert!(a + 100 <= b, "{a} {b}");
    assert!(national_unemployed(&with, YEARS_20) < national_unemployed(&without, YEARS_20));
    let protected = |h: &History| h.reports()[YEARS_20 - 1].income[HOME.index()].protected_bps;
    assert!(protected(&with) >= protected(&without) + 50);
}

/// Yerel halk önceliklidir; yine de gelenler boş işleri azaltır.
#[test]
fn host_unemployment_rises_only_a_little() {
    let (with, without) = (run(&away(), 500).unwrap(), run(&mixed(), 500).unwrap());
    for month in 12..=500 {
        for region in Region::ALL {
            let (a, b) = (
                unemployment(&with, month, region),
                unemployment(&without, month, region),
            );
            assert!(a <= b + 300, "ay {month} {}: {a} {b}", region.name());
        }
    }
}

#[test]
fn home_population_does_not_change() {
    let (mut a, mut b) = (away(), mixed());
    (a.population_effects, b.population_effects) = (false, false);
    let (a, b) = (play(&a), play(&b));
    for (x, y) in a.states().iter().zip(b.states()) {
        for region in Region::ALL {
            assert_eq!(x.region(region), y.region(region));
            assert_eq!(x.labor(region).total(), y.labor(region).total());
        }
    }
}

/// Başka bölgede çalışmak tek başına işgücünü büyütmemeli.
#[test]
fn working_elsewhere_does_not_create_workers() {
    let (mut a, mut b) = (away(), mixed());
    (a.population_effects, b.population_effects) = (false, false);
    let (a, b) = (play(&a), play(&b));
    for month in 0..=YEARS_20 {
        let workforce = |h: &History| h.states()[month].labor(HOME).workforce();
        assert!(workforce(&a).abs_diff(workforce(&b)) <= 10, "ay {month}");
    }
}

#[test]
fn identical_regions_do_not_swap_workers() {
    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    s.work_elsewhere = away().work_elsewhere;
    assert!(s.work_elsewhere.is_some());
    let h = play(&s);
    for month in 1..=YEARS_20 {
        for region in Region::ALL {
            let workforce = h.states()[month].labor(region).workforce();
            let gone = away_from(&h, month, region);
            assert!(gone * 100 <= workforce, "ay {month}: {gone}/{workforce}");
        }
    }
}

#[test]
fn closed_jobs_send_people_home_and_not_back_the_same_month() {
    let h = with_event(|e| (e.posts_bps, e.craft_posts_bps) = ([0; 3], 0));
    let incoming = |m: usize| h.reports()[m - 1].away[HOST.index()].incoming;
    assert!(incoming(120).iter().sum::<u64>() > 0);
    for month in 121..=144 {
        assert_eq!(incoming(month), [0; 4]);
        let to_host: u64 = (h.reports()[month - 1].away.iter())
            .map(|a| a.left[HOST.index()])
            .sum();
        assert_eq!(to_host, 0);
    }
    let returned: u64 = (h.reports()[120].away.iter())
        .map(|a| a.returned_cuts)
        .sum();
    assert!(returned > 0);
}

#[test]
fn people_return_when_it_no_longer_pays() {
    let h = with_event(|e| e.wages_bps = 4_000);
    let before = h.reports()[119].away[HOST.index()].incoming;
    assert!(before[Job::General as usize] > 0);
    assert_eq!(
        h.reports()[120].away[HOST.index()].incoming[Job::General as usize],
        0
    );
    let returned: u64 = (h.reports()[120].away.iter())
        .map(|a| a.returned_unprofitable)
        .sum();
    assert!(returned > 0);
}

#[test]
fn nobody_goes_when_travel_costs_too_much() {
    let mut s = away();
    rules(&mut s).travel_cost = 10_000;
    let h = play(&s);
    assert!((0..=YEARS_20).all(|m| all_away(&h, m) == 0));
}

/// Başta hiç işsiz yok; işini kaybeden, bol iş olsa da gelecek ay gidebilir.
#[test]
fn people_who_lose_their_job_leave_next_month() {
    let mut s = away();
    s.labor_rules.participation_speed_bps = 0;
    (s.labor_rules.fill_bps, s.labor_rules.contact_bps) = (10_000, 5_000);
    for r in &mut s.regions {
        r.economy.adult_education_bps = [10_000, 0, 0];
        r.economy.participation_bps = [10_000; 3];
        r.economy.start_workers = [r.adults, 0, 0, 0, 0, 0];
        r.economy.posts = [r.adults, 0, 0];
    }
    s.regions[HOST.index()].economy.posts = [100_000, 0, 0];
    let mut event = Event::new("işler kapandı", Some(HOME), 1, 12);
    event.posts_bps = [5_000; 3];
    s.events = vec![event];
    let h = run(&s, 2).unwrap();
    let home = HOME.index();
    assert!(h.reports()[0].labor[home].layoffs[0] > 0);
    assert_eq!(h.reports()[0].away[home].left, [0; 7]);
    assert!(h.reports()[1].away[home].left[HOST.index()] > 0);
}

/// 60 ay sonra değişen girdilerle bir ay daha oynatır.
fn after_change(change: impl Fn(&mut MonthInput)) -> (State, State, StepReport) {
    let s = away();
    let old = run(&s, 60).unwrap().last().clone();
    let mut input = s.input(61);
    change(&mut input);
    let (next, report) = step(&old, &input).unwrap();
    (old, next, report)
}

#[test]
fn everyone_returns_when_the_rule_is_switched_off() {
    let (old, next, report) = after_change(|input| input.work_elsewhere = None);
    let gone: u64 = Region::ALL.iter().map(|r| old.labor(*r).away_total()).sum();
    assert!(gone > 0);
    for region in Region::ALL {
        assert_eq!(next.labor(region).away_total(), 0);
        let went = &report.away[region.index()];
        assert_eq!((went.sent, went.incoming), (0, [0; 4]));
    }
    let unprofitable: u64 = report.away.iter().map(|a| a.returned_unprofitable).sum();
    assert!(unprofitable > 0);
}

/// Sınır düşünce çalışanlar kalır, yalnız yeni gidiş durur.
#[test]
fn lower_limits_stop_new_departures_only() {
    let no_share = |input: &mut MonthInput| {
        input.work_elsewhere.as_mut().unwrap().max_share_bps = 0;
    };
    let no_housing = |input: &mut MonthInput| {
        for region in &mut input.regions {
            region.living.supplies[Supply::Housing as usize] = 0;
        }
    };
    let changes: [&dyn Fn(&mut MonthInput); 2] = [&no_share, &no_housing];
    for change in changes {
        let (_, next, report) = after_change(change);
        assert!(report.away.iter().all(|a| a.left == [0; 7]));
        assert!(Region::ALL.iter().any(|r| next.labor(*r).away_total() > 0));
    }
}

/// Kişiler bölünmediği için eşitlik yaklaşıktır; bölge adı hesaba girmez.
#[test]
fn swapping_two_regions_swaps_their_flows() {
    let original = away();
    let mut swapped = original.clone();
    swapped.regions.swap(0, 6);
    let (a, b) = (play(&original), play(&swapped));
    for month in [12, 60, 120, 240] {
        for (x, y) in [(0, 6), (6, 0), (2, 2), (5, 5)] {
            let (x, y) = (
                away_from(&a, month, Region::ALL[x]),
                away_from(&b, month, Region::ALL[y]),
            );
            assert!(
                x.abs_diff(y) * 100 <= x.max(y) * 5 + 200,
                "ay {month}: {x} {y}"
            );
        }
    }
}

/// Aynı durumdaki bölgeler aynı fırsatı bulmalı; liste sırası öncelik vermez.
#[test]
fn identical_senders_send_the_same_number_of_people() {
    let mut s = away();
    for i in [2, 4, 5] {
        s.regions[i] = s.regions[HOME.index()].clone();
    }
    let h = run(&s, 500).unwrap();
    let sum = |i: usize| -> u64 { (12..=500).map(|m| away_from(&h, m, Region::ALL[i])).sum() };
    let all = [2, 4, 5, 6].map(sum);
    let (low, high) = (all.iter().min().unwrap(), all.iter().max().unwrap());
    assert!(*low > 0 && (high - low) * 100 <= high * 5, "{all:?}");
}

#[test]
fn invalid_rules_are_rejected() {
    let broken: [fn(&mut AwayRules); 3] = [
        |r| r.travel_cost = u64::MAX,
        |r| r.min_gain = u64::MAX,
        |r| r.max_share_bps = 10_001,
    ];
    for (i, change) in broken.iter().enumerate() {
        let mut s = away();
        change(rules(&mut s));
        assert!(
            matches!(State::new(&s), Err(SocietyError::InvalidAwayRules)),
            "bozuk girdi {i}"
        );
    }
}

/// Gelir, evde olanların toplamıyla ve gönderilen parayla tutmalı.
fn check_income(
    people: &People,
    labor: &Labor,
    went: &AwayReport,
    income: &IncomeReport,
) -> Result<(), TestCaseError> {
    prop_assert_eq!(income.sent, went.sent);
    prop_assert_eq!(
        income.groups.iter().map(|g| g.people).sum::<u64>() + labor.away_total(),
        people.total()
    );
    prop_assert_eq!(
        income.groups.iter().map(|g| g.income).sum::<u64>(),
        income.wages + income.support + income.sent
    );
    Ok(())
}

/// İşe giren ve işten çıkan herkes kayıtlı bir nedenle hareket etmeli.
fn check_flow(
    old: &Labor,
    labor: &Labor,
    flow: &LaborReport,
    went: &AwayReport,
) -> Result<(), TestCaseError> {
    let hires: u64 = flow.hires.iter().sum();
    let layoffs: u64 = flow.layoffs.iter().sum();
    let left: u64 = went.left.iter().sum();
    prop_assert_eq!(
        labor.employed()
            + flow.worker_deaths
            + flow.worker_retirements
            + flow.turnover
            + layoffs
            + flow.apprentices_finished
            + went.returned(),
        old.employed() + hires + flow.apprentices_started + left
    );
    // Kaba sınır; asıl kural `people_who_lose_their_job_leave_next_month` testinde.
    let placed = hires + flow.apprentices_started + left;
    prop_assert!(placed <= old.unemployed_total() + flow.started_searching);
    Ok(())
}

/// Bir bölgede kişi, iş, konut ve para tutmalı; gelenlerin ücretini döndürür.
fn check_region(
    (old, new): (&State, &State),
    input: &MonthInput,
    report: &StepReport,
    region: Region,
) -> Result<u64, TestCaseError> {
    let mut paid = 0;
    let max_share_bps = input.work_elsewhere.as_ref().unwrap().max_share_bps;
    let old = old.labor(region);
    let (next, i) = (new, region.index());
    let (labor, flow) = (next.labor(region), &report.labor[i]);
    let people = next.region(region);
    let (economy, living) = (&input.regions[i].economy, &input.regions[i].living);
    let went = &report.away[i];
    prop_assert_eq!(labor.total(), people.adults_total());
    prop_assert_eq!(labor.away_to(region), [0; 4]);
    for job in Job::ALL {
        let j = job as usize;
        let incoming: u64 = Region::ALL
            .iter()
            .map(|home| next.labor(*home).away_to(region)[j])
            .sum();
        prop_assert_eq!(went.incoming[j], incoming);
        prop_assert_eq!(
            labor.employed_in(job) + incoming + flow.vacancies[j],
            economy.posts[j]
        );
        paid += incoming * economy.wages[j];
    }
    check_flow(old, labor, flow, went)?;
    let left: u64 = went.left.iter().sum();
    if left > 0 {
        prop_assert!(labor.away_total() * 10_000 <= labor.workforce() * u64::from(max_share_bps));
    }
    let arrived: u64 = report.away.iter().map(|a| a.left[i]).sum();
    if arrived > 0 {
        let present = people.total() - labor.away_total() + went.incoming.iter().sum::<u64>();
        prop_assert!(present <= living.supplies[Supply::Housing as usize]);
    }
    check_income(people, labor, went, &report.income[i])?;
    Ok(paid)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn people_jobs_and_money_always_balance(
        posts in proptest::array::uniform7(0u64..4_000),
        craft in 0u64..300,
        travel_cost in 0u64..60,
        max_share_bps in 0u32..=10_000,
        rates in proptest::array::uniform3(0u32..=5_000),
        cut_bps in 0u32..=20_000,
        wage_bps in 0u32..=20_000,
    ) {
        let mut s = away();
        *rules(&mut s) = AwayRules { travel_cost, min_gain: 0, max_share_bps };
        s.labor_rules.separation_bps = rates[0];
        s.labor_rules.fill_bps = rates[1];
        s.labor_rules.contact_bps = rates[2];
        for (r, posts) in s.regions.iter_mut().zip(posts) {
            r.economy.start_workers = [0; 6];
            r.economy.posts = [posts, posts / 2, posts / 4];
            r.economy.craft = CraftEconomy {
                posts: craft, wage: 120, apprentice_wage: 60, training_places: 20,
            };
        }
        let mut event = Event::new("değişim", Some(HOST), 20, 30);
        (event.posts_bps, event.wages_bps) = ([cut_bps; 3], wage_bps);
        s.events = vec![event];
        let mut state = State::new(&s).unwrap();
        for _ in 0..40 {
            let input = s.input(state.month() + 1);
            let (next, report) = step(&state, &input).unwrap();
            let mut paid = 0;
            for region in Region::ALL {
                paid += check_region((&state, &next), &input, &report, region)?;
            }
            let split: u64 = report.away.iter().map(|a| a.sent + a.living + a.travel).sum();
            prop_assert_eq!(paid, split);
            state = next;
        }
    }
}
