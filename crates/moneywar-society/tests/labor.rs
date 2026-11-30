//! Yerel işler ve gelir. Her şok, şoksuz eşiyle karşılaştırılır.

use moneywar_society::{
    Event, HiringLimit, History, Job, Region, Scenario, State, Supply, run, step,
};
use proptest::prelude::*;

const GENERAL: usize = Job::General as usize;
const TECHNICAL: usize = Job::Technical as usize;

fn baseline() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap()
}

fn growing() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/growing.json")).unwrap()
}

/// Doğum, ölüm, yeni yetişkin ve katılım değişimi yok; emeklilik sürer.
fn still() -> Scenario {
    let mut s = baseline();
    for r in &mut s.regions {
        r.children = 0;
        r.rates.lifetime_births_bps = 0;
        r.rates.child_death_bps = 0;
        r.rates.adult_death_bps = 0;
        r.rates.elderly_death_bps = 0;
    }
    s.labor_rules.participation_speed_bps = 0;
    s
}

fn with_event(mut s: Scenario, event: Event) -> Scenario {
    s.events = vec![event];
    s
}

fn employed(h: &History, month: usize, region: Region) -> u64 {
    h.states()[month].labor(region).employed()
}

fn unemployment_bps(h: &History, month: usize, region: Region) -> u64 {
    h.states()[month].labor(region).unemployment_bps()
}

#[test]
fn starting_labor_matches_adults_and_posts() {
    let s = baseline();
    let state = State::new(&s).unwrap();
    for region in Region::ALL {
        let labor = state.labor(region);
        assert_eq!(labor.total(), state.region(region).adults_total());
        let posts = s.input(0).regions[region.index()].economy.posts;
        for job in Job::ALL {
            assert!(labor.employed_in(job) <= posts[job as usize]);
        }
    }
}

#[test]
fn baseline_unemployment_stays_moderate_without_yearly_swings() {
    let h = run(&baseline(), 500).unwrap();
    for month in 12..=500 {
        let now = unemployment_bps(&h, month, Region::Ege);
        assert!((300..=1_200).contains(&now), "ay {month}: {now}");
    }
    // İşler çalışma çağındaki nüfusla birlikte artmalı: 41 yılda kayma küçük.
    let all: Vec<u64> = (12..=500)
        .map(|m| unemployment_bps(&h, m, Region::Ege))
        .collect();
    let drift = all.iter().max().unwrap() - all.iter().min().unwrap();
    assert!(drift <= 150, "{drift}");
    for year in 5..41 {
        let months: Vec<u64> = (year * 12..year * 12 + 12)
            .map(|m| unemployment_bps(&h, m, Region::Ege))
            .collect();
        let swing = months.iter().max().unwrap() - months.iter().min().unwrap();
        assert!(swing <= 100, "yıl {year}: {swing}");
    }
}

#[test]
fn job_shock_hits_one_region_and_recovers_gradually() {
    // Nüfus etkileri kapalı: yalnız iş piyasası ölçülür.
    let mut base = baseline();
    base.population_effects = false;
    let control = run(&base, 72).unwrap();
    let mut event = Event::new("iş krizi", Some(Region::Karadeniz), 13, 24);
    event.posts_bps = [7_000, 10_000, 10_000];
    let shock = run(&with_event(base, event), 72).unwrap();

    let first = &shock.reports()[12].labor[Region::Karadeniz.index()];
    let before = shock.states()[12].labor(Region::Karadeniz);
    assert!(
        first.layoffs[GENERAL] > 0,
        "iş azalınca hemen işten çıkarma olur"
    );
    assert!(
        shock.states()[13]
            .labor(Region::Karadeniz)
            .employed_in(Job::General)
            <= first.posts[GENERAL]
    );
    assert!(first.layoffs[GENERAL] < before.employed_in(Job::General) - first.posts[GENERAL]);

    let gap = |m| {
        employed(&control, m, Region::Karadeniz).saturating_sub(employed(
            &shock,
            m,
            Region::Karadeniz,
        ))
    };
    assert!(gap(13) > 300, "{}", gap(13));
    assert!(
        gap(25) > 100,
        "işler dönünce işe alım bir ayda bitmez: {}",
        gap(25)
    );
    assert!(gap(48) * 100 <= employed(&control, 48, Region::Karadeniz));

    for month in 0..=72 {
        assert_eq!(
            control.states()[month].labor(Region::Ege),
            shock.states()[month].labor(Region::Ege)
        );
        // Nüfus etkileri kapalıyken iş koşulları nüfusu etkilemez.
        assert_eq!(
            control.states()[month].region(Region::Karadeniz),
            shock.states()[month].region(Region::Karadeniz)
        );
    }
}

#[test]
fn new_jobs_do_not_erase_unemployment_in_one_month() {
    let mut s = still();
    for r in &mut s.regions {
        r.economy.posts[GENERAL] += 800;
    }
    let h = run(&s, 12).unwrap();
    let (start, first, last) = (
        unemployment_bps(&h, 0, Region::Ege),
        unemployment_bps(&h, 1, Region::Ege),
        unemployment_bps(&h, 12, Region::Ege),
    );
    assert!(first < start && first + 200 > start, "{start} → {first}");
    assert!(last < first && last > 0, "{first} → {last}");
}

#[test]
fn unqualified_seekers_cannot_fill_technical_jobs() {
    let mut s = still();
    for r in &mut s.regions {
        r.economy.adult_education_bps = [10_000, 0, 0];
        r.economy.entrant_education_bps = [10_000, 0, 0];
        r.economy.start_workers = [1_500, 0, 0, 0, 0, 0];
        r.economy.posts = [1_500, 200, 0];
    }
    let h = run(&s, 6).unwrap();
    for report in h.reports() {
        let labor = &report.labor[0];
        assert_eq!(labor.hires[TECHNICAL], 0);
        assert_eq!(labor.vacancies[TECHNICAL], 200);
        assert_eq!(labor.limits[TECHNICAL], HiringLimit::NoQualifiedSeekers);
    }

    for r in &mut s.regions {
        r.economy.adult_education_bps = [8_000, 2_000, 0];
    }
    let h = run(&s, 6).unwrap();
    assert!(h.reports().iter().any(|r| r.labor[0].hires[TECHNICAL] > 0));
}

#[test]
fn people_who_lose_their_job_wait_until_next_month() {
    // Başta hiç işsiz yok: ilk ay işten ayrılanlar aynı ay işe alınamaz.
    let mut s = still();
    for r in &mut s.regions {
        r.economy.adult_education_bps = [10_000, 0, 0];
        r.economy.entrant_education_bps = [10_000, 0, 0];
        r.economy.participation_bps = [10_000, 0, 0];
        r.economy.start_workers = [r.adults, 0, 0, 0, 0, 0];
        r.economy.posts = [r.adults, 0, 0];
    }
    let h = run(&s, 2).unwrap();
    assert!(h.reports()[0].labor[0].turnover > 0);
    assert_eq!(h.reports()[0].labor[0].hires, [0; 4]);
    assert!(h.reports()[1].labor[0].hires[GENERAL] > 0);
}

#[test]
fn laid_off_people_are_not_rehired_the_same_month() {
    // Temel eğitimliler aranıyor: başka işsiz de var, boş genel iş yok.
    let mut s = still();
    s.labor_rules.separation_bps = 0;
    (s.labor_rules.fill_bps, s.labor_rules.contact_bps) = (10_000, 10_000);
    for r in &mut s.regions {
        r.economy.adult_education_bps = [0, 10_000, 0];
        r.economy.entrant_education_bps = [0, 10_000, 0];
        r.economy.participation_bps = [0, 1_000, 0];
        r.economy.start_workers = [0, 500, 0, 0, 0, 0];
        // Genel işler kapanır, teknik işler aynı ay açılır.
        r.economy.posts = [500, 1_000, 0];
    }
    let mut event = Event::new("geçiş", None, 1, 12);
    event.posts_bps = [0, 10_000, 10_000];
    let h = run(&with_event(s, event), 2).unwrap();
    let first = &h.reports()[0].labor[0];
    assert_eq!(first.worker_deaths, 0);
    assert_eq!(first.layoffs[GENERAL], 500 - first.worker_retirements);
    // Başta 590 kişilik işgücünün 90'ı işsizdi; ilk ay yalnız onlar alınabilir.
    assert!(first.hires[TECHNICAL] > 0 && first.hires[TECHNICAL] <= 90);
    assert!(h.reports()[1].labor[0].hires[TECHNICAL] > 400);
}

#[test]
fn hiring_reports_what_limited_it() {
    let limit = |posts: u64, fill: u32, contact: u32| {
        let mut s = still();
        s.labor_rules.separation_bps = 0;
        (s.labor_rules.fill_bps, s.labor_rules.contact_bps) = (fill, contact);
        for r in &mut s.regions {
            r.economy.posts[GENERAL] = posts;
        }
        run(&s, 1).unwrap().reports()[0].labor[0].limits[GENERAL]
    };
    assert_eq!(limit(1_775, 10_000, 10_000), HiringLimit::Full);
    assert_eq!(limit(1_900, 1_000, 10_000), HiringLimit::FillSpeed);
    assert_eq!(limit(5_000, 10_000, 1_000), HiringLimit::SearchSpeed);
}

#[test]
fn slow_hiring_keeps_its_fractions() {
    // 3 boş işin ayda %10'u: ilk üç ay kimse, dördüncü ay bir kişi alınır.
    let mut s = still();
    s.labor_rules.separation_bps = 0;
    (s.labor_rules.fill_bps, s.labor_rules.contact_bps) = (1_000, 8_000);
    for r in &mut s.regions {
        r.economy.adult_education_bps = [10_000, 0, 0];
        r.economy.entrant_education_bps = [10_000, 0, 0];
        r.economy.start_workers = [0; 6];
        r.economy.posts = [3, 0, 0];
    }
    let h = run(&s, 4).unwrap();
    let hires: Vec<u64> = h
        .reports()
        .iter()
        .map(|r| r.labor[0].hires[GENERAL])
        .collect();
    assert_eq!(hires, [0, 0, 0, 1]);
}

#[test]
fn inputs_that_break_later_are_rejected_before_the_run() {
    let mut s = baseline();
    for r in &mut s.regions {
        r.economy.wages = [600_000; 3];
    }
    let mut event = Event::new("ücret patlaması", None, 3, 4);
    event.wages_bps = 20_000;
    let s = with_event(s, event);
    assert!(run(&s, 2).is_ok());
    assert!(run(&s, 3).is_err());
}

#[test]
fn wage_cut_lowers_income_but_not_employment() {
    let control = run(&still(), 12).unwrap();
    let mut event = Event::new("ücret düşüşü", None, 3, 12);
    event.wages_bps = 8_000;
    let cut = run(&with_event(still(), event), 12).unwrap();
    for (month, (a, b)) in control.reports().iter().zip(cut.reports()).enumerate() {
        assert_eq!(a.labor, b.labor);
        let (a, b) = (&a.income[0], &b.income[0]);
        if month < 2 {
            assert_eq!(a, b);
        } else {
            assert!(b.groups[GENERAL].income < a.groups[GENERAL].income);
            assert!(b.average_bps < a.average_bps);
            assert!(b.protected_bps <= a.protected_bps);
        }
    }
}

#[test]
fn dearer_basket_lowers_coverage_and_recovers_at_once() {
    let control = run(&still(), 12).unwrap();
    let mut event = Event::new("pahalılık", None, 3, 6);
    event.prices_bps = 12_500;
    let dear = run(&with_event(still(), event), 12).unwrap();
    for (month, (a, b)) in control.reports().iter().zip(dear.reports()).enumerate() {
        assert_eq!(a.labor, b.labor);
        if (2..6).contains(&month) {
            assert!(b.income[0].average_bps < a.income[0].average_bps);
            assert!(b.income[0].protected_bps < a.income[0].protected_bps);
        } else {
            assert_eq!(a.income, b.income);
        }
    }
}

#[test]
fn average_income_does_not_hide_the_jobless() {
    let h = run(&baseline(), 1).unwrap();
    let income = &h.reports()[0].income[0];
    assert!(income.average_bps > 10_000);
    assert!(income.protected_bps < 10_000);
    assert!(income.people_below_basket > 0);
    let people: u64 = income.groups.iter().map(|g| g.people).sum();
    assert_eq!(people, h.last().region(Region::Marmara).total());
}

#[test]
fn losing_jobs_never_raises_protected_income() {
    let control = run(&still(), 24).unwrap();
    for cut in [9_500, 8_000, 5_000, 0] {
        let mut event = Event::new("iş kaybı", None, 1, 24);
        event.posts_bps = [cut; 3];
        let shock = run(&with_event(still(), event), 24).unwrap();
        for (a, b) in control.reports().iter().zip(shock.reports()) {
            assert!(b.income[0].protected_bps <= a.income[0].protected_bps);
        }
    }
}

/// İş sayısı sabit; yalnız doğum (ve istenirse çocuk ölümü) değişir.
fn flat_jobs(births: u32, child_death_bps: Option<u32>) -> History {
    let mut s = growing();
    s.population_effects = false;
    for r in &mut s.regions {
        r.economy.yearly_job_growth_bps = 0;
        r.economy.yearly_supply_growth_bps = 0;
        // Okul hep yetsin: burada yalnız doğumun işlere etkisi ölçülür.
        r.living.supplies[Supply::Learning as usize] = 100_000;
        r.rates.lifetime_births_bps = births;
        r.rates.child_death_bps = child_death_bps.unwrap_or(r.rates.child_death_bps);
    }
    run(&s, 492).unwrap()
}

#[test]
fn more_births_without_jobs_raise_unemployment_only_after_fifteen_years() {
    // Çocuk ölümü kapalı: ölümlerin yaşlara yuvarlanarak bölünmesi karışmasın.
    let (few, many) = (flat_jobs(10_500, Some(0)), flat_jobs(20_000, Some(0)));
    for month in 0..=180 {
        assert_eq!(
            few.states()[month].labor(Region::Ege),
            many.states()[month].labor(Region::Ege),
            "ay {month}"
        );
    }
    let (a, b) = (
        unemployment_bps(&few, 492, Region::Ege),
        unemployment_bps(&many, 492, Region::Ege),
    );
    assert!(b > a + 500, "{a} → {b}");
}

#[test]
fn child_death_rounding_barely_moves_the_adult_count() {
    let (few, many) = (flat_jobs(10_500, None), flat_jobs(20_000, None));
    for month in 0..=180 {
        let adults = |h: &History| h.states()[month].labor(Region::Ege).total();
        let gap = adults(&few).abs_diff(adults(&many));
        assert!(gap <= 5, "ay {month}: {gap}");
    }
}

#[test]
fn growing_scenario_adds_jobs_with_its_population() {
    let h = run(&growing(), 500).unwrap();
    for month in 12..=500 {
        let now = unemployment_bps(&h, month, Region::Ege);
        assert!((200..=1_800).contains(&now), "ay {month}: {now}");
    }
}

#[test]
fn events_apply_only_in_their_months_and_fade_out_linearly() {
    let mut event = Event::new("kriz", Some(Region::Ege), 3, 4);
    event.posts_bps = [5_000, 10_000, 10_000];
    event.recovery_months = 1;
    let mut s = with_event(baseline(), event);
    for r in &mut s.regions {
        r.economy.posts[GENERAL] = 2_000;
    }
    let posts = |m, r: Region| s.input(m).regions[r.index()].economy.posts[GENERAL];
    let seen: Vec<u64> = (2..=6).map(|m| posts(m, Region::Ege)).collect();
    assert_eq!(seen, [2_000, 1_000, 1_000, 1_500, 2_000]);
    assert_eq!(posts(3, Region::Marmara), 2_000);
}

#[test]
fn invalid_labor_inputs_are_rejected() {
    let broken: [fn(&mut Scenario); 8] = [
        |s| s.labor_rules.contact_bps = 9_900,
        |s| s.labor_rules.fill_bps = 10_001,
        |s| s.regions[0].economy.adult_education_bps = [5_000, 3_000, 1_000],
        |s| s.regions[0].economy.entrant_education_bps = [0, 0, 0],
        |s| s.regions[0].economy.start_workers[0] = 1_000_000,
        |s| s.regions[0].economy.posts[0] = 0,
        |s| s.regions[0].economy.essentials_cost = 41,
        |s| s.events = vec![Event::new("ters", None, 5, 4)],
    ];
    for (i, change) in broken.iter().enumerate() {
        let mut s = baseline();
        change(&mut s);
        assert!(State::new(&s).is_err(), "bozuk girdi {i}");
    }
}

#[test]
fn swapping_two_regions_swaps_their_labor_results() {
    let mut s = baseline();
    s.regions[0].economy.posts[GENERAL] = 1_900;
    let mut swapped = s.clone();
    swapped.regions.swap(0, 4);
    let (a, b) = (run(&s, 120).unwrap(), run(&swapped, 120).unwrap());
    for (x, y) in a.reports().iter().zip(b.reports()) {
        assert_eq!((&x.labor[0], &x.income[0]), (&y.labor[4], &y.income[4]));
        assert_eq!((&x.labor[4], &x.income[4]), (&y.labor[0], &y.income[0]));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn labor_always_balances(
        adults in 0u64..20_000,
        children in 0u64..5_000,
        posts in proptest::array::uniform3(0u64..8_000),
        rates in proptest::array::uniform4(0u32..=5_000),
        participation in proptest::array::uniform3(0u32..=10_000),
        deaths in 0u32..=10_000,
        basket in 0u64..200,
    ) {
        let mut s = baseline();
        s.labor_rules.separation_bps = rates[0];
        s.labor_rules.fill_bps = rates[1];
        s.labor_rules.contact_bps = rates[2];
        s.labor_rules.participation_speed_bps = rates[3];
        for r in &mut s.regions {
            (r.adults, r.children) = (adults, children);
            r.rates.adult_death_bps = deaths;
            r.economy.start_workers = [0; 6];
            r.economy.posts = posts;
            r.economy.participation_bps = participation;
            (r.economy.basket, r.economy.essentials_cost) = (basket, basket / 2);
        }
        let mut state = State::new(&s).unwrap();
        for _ in 0..60 {
            let input = s.input(state.month() + 1);
            let posts = input.regions[Region::Ege.index()].economy.posts;
            let (next, report) = step(&state, &input).unwrap();
            let (old, new) = (state.labor(Region::Ege), next.labor(Region::Ege));
            let flow = &report.labor[Region::Ege.index()];
            let people = next.region(Region::Ege);
            prop_assert_eq!(new.total(), people.adults_total());
            let hires: u64 = flow.hires.iter().sum();
            let layoffs: u64 = flow.layoffs.iter().sum();
            prop_assert_eq!(
                new.employed() + flow.worker_deaths + flow.worker_retirements
                    + flow.turnover + layoffs,
                old.employed() + hires);
            for job in Job::ALL {
                let filled = new.employed_in(job);
                prop_assert_eq!(filled + flow.vacancies[job as usize], posts[job as usize]);
            }
            let income = &report.income[Region::Ege.index()];
            prop_assert_eq!(
                income.groups.iter().map(|g| g.people).sum::<u64>(), people.total());
            prop_assert_eq!(
                income.groups.iter().map(|g| g.income).sum::<u64>(),
                income.wages + income.support);
            prop_assert!(income.protected_bps <= 10_000);
            state = next;
        }
    }
}
