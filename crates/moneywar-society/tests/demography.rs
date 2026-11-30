//! Nüfus çekirdeği: korunum, yaşlanma, tekrarlanabilirlik ve denge sınırları.

use moneywar_society::{MAX_STEPS, Region, Scenario, SocietyError, State, run, step};
use proptest::prelude::*;

const STEPS: u32 = 500;

fn load(json: &str) -> Scenario {
    Scenario::from_json(json).expect("senaryo geçerli olmalı")
}

fn baseline() -> Scenario {
    load(include_str!("../scenarios/baseline.json"))
}

fn growing() -> Scenario {
    load(include_str!("../scenarios/growing.json"))
}

fn aging() -> Scenario {
    load(include_str!("../scenarios/aging.json"))
}

/// Bütün bölgelerde aynı nüfus ve oranlar.
/// Oranlar: yaşam boyu doğum, çocuk, yetişkin ve yaşlı ölümü.
fn uniform(children: u64, adults: u64, elderly: u64, rates: [u32; 4]) -> Scenario {
    let mut s = baseline();
    s.population_effects = false;
    for region in Region::ALL {
        let r = &mut s.regions[region.index()];
        r.children = children;
        r.adults = adults;
        r.elderly = elderly;
        r.rates.lifetime_births_bps = rates[0];
        r.rates.child_death_bps = rates[1];
        r.rates.adult_death_bps = rates[2];
        r.rates.elderly_death_bps = rates[3];
        // Bu testler yalnız nüfusa bakar; iş tablosu boş başlar.
        r.economy.start_workers = [0; 6];
    }
    s
}

/// Verilen senaryoları sırayla, her birini belirtilen ay kadar oynatır.
fn play(phases: &[(&Scenario, u32)]) -> (State, Vec<moneywar_society::RegionFlow>) {
    let mut state = State::new(phases[0].0).unwrap();
    let mut flows = Vec::new();
    for (scenario, months) in phases {
        for _ in 0..*months {
            let (next, report) = step(&state, &scenario.input(state.month() + 1)).unwrap();
            flows.push(report.flows[0].clone());
            state = next;
        }
    }
    (state, flows)
}

#[test]
fn there_are_seven_regions_in_a_fixed_order() {
    let names: Vec<&str> = Region::ALL.iter().map(|r| r.name()).collect();
    assert_eq!(
        names,
        [
            "Marmara",
            "Ege",
            "Akdeniz",
            "İç Anadolu",
            "Karadeniz",
            "Doğu Anadolu",
            "Güneydoğu Anadolu",
        ]
    );
}

#[test]
fn every_region_starts_with_the_scenario_population() {
    let state = State::new(&baseline()).unwrap();
    for region in Region::ALL {
        assert_eq!(state.region(region).total(), 10_000, "{}", region.name());
    }
}

#[test]
fn flows_are_spread_over_the_months_without_yearly_jumps() {
    let h = run(&baseline(), 120).unwrap();
    let spread = |f: fn(&moneywar_society::RegionFlow) -> u64| {
        let v: Vec<u64> = h.reports().iter().map(|r| f(&r.flows[0])).collect();
        v.iter().max().unwrap() - v.iter().min().unwrap()
    };
    assert!(spread(|f| f.births) <= 2);
    assert!(spread(|f| f.came_of_age) <= 3);
    assert!(spread(|f| f.retired) <= 3);
    assert!(spread(moneywar_society::RegionFlow::deaths) <= 3);
}

#[test]
fn children_reach_working_age_after_fifteen_years() {
    // Ölüm ve doğum yok: 15 yılda bütün çocuklar, ay ay, yetişkin olur.
    let s = uniform(1_500, 0, 0, [0, 0, 0, 0]);
    let (end, flows) = play(&[(&s, 15 * 12)]);
    let people = end.region(Region::Marmara);
    assert_eq!((people.children_total(), people.adults_total()), (0, 1_500));
    assert!(flows.iter().all(|f| (8..=9).contains(&f.came_of_age)));
}

#[test]
fn babies_turn_fifteen_in_their_sixteenth_year() {
    let births = uniform(0, 10_000, 0, [20_000, 0, 0, 0]);
    let none = uniform(0, 10_000, 0, [0, 0, 0, 0]);
    let (_, flows) = play(&[(&births, 12), (&none, 180)]);
    let born: u64 = flows[..12].iter().map(|f| f.births).sum();
    let grown: Vec<u64> = flows.iter().map(|f| f.came_of_age).collect();
    assert!(born > 0);
    // Yıl içine yayılan doğumların ortalaması 6. ay, girişlerinki 186. ay.
    assert!(grown[..180].iter().all(|n| *n == 0));
    assert_eq!(grown[180..192].iter().sum::<u64>(), born);
    assert!(grown[180..192].iter().all(|n| *n > 0));
}

#[test]
fn nobody_retires_before_sixty_five() {
    // En büyük çocuk ilk yıl 15 olur; 65'e ancak 51. yılda gelir.
    let s = uniform(1_500, 0, 0, [0, 0, 0, 0]);
    let (end, flows) = play(&[(&s, 65 * 12)]);
    assert!(flows[..600].iter().all(|f| f.retired == 0));
    assert!(flows[600].retired > 0);
    let people = end.region(Region::Marmara);
    assert_eq!((people.adults_total(), people.elderly), (0, 1_500));
}

#[test]
fn newborns_have_children_of_their_own_within_a_season() {
    // 1. yıl doğumlar olur. Sonra doğum durur ve ilk yetişkinlerin hepsi ölür;
    // yeniden açıldığında yalnız o bebekler (18 yaşından sonra) doğurabilir.
    let on = uniform(0, 1_000, 0, [20_000, 0, 0, 0]);
    let off = uniform(0, 1_000, 0, [0, 0, 10_000, 0]);
    let (_, flows) = play(&[(&on, 12), (&off, 168), (&on, STEPS - 180)]);
    assert!(flows[..12].iter().any(|f| f.births > 0));
    assert!(flows[12..216].iter().all(|f| f.births == 0));
    assert!(flows[216..].iter().any(|f| f.births > 0));
}

#[test]
fn lifetime_births_match_the_scenario() {
    // Her yaşta 100 kişi, ölüm yok, kişi başına 1 doğum → yılda 100 doğum.
    let mut s = uniform(1_500, 5_000, 0, [10_000, 0, 0, 0]);
    s.regions[0].adult_ages.oldest_weight = s.regions[0].adult_ages.youngest_weight;
    let (_, flows) = play(&[(&s, 10 * 12)]);
    let births: u64 = flows.iter().map(|f| f.births).sum();
    assert!((999..=1_001).contains(&births), "{births}");
}

#[test]
fn fractional_deaths_are_carried_instead_of_lost() {
    // 100 yaşlı × yılda %1 = ayda 0,083 → ilk yıl tam 1 ölüm.
    let s = uniform(0, 0, 100, [0, 0, 0, 100]);
    let (_, flows) = play(&[(&s, 12)]);
    assert_eq!(flows.iter().map(|f| f.elderly_deaths).sum::<u64>(), 1);
}

#[test]
fn adult_deaths_do_not_come_in_waves() {
    let s = uniform(0, 5_900, 0, [0, 0, 30, 0]);
    let (_, flows) = play(&[(&s, 120)]);
    // Ayda ~1,5 ölüm; yuvarlama yüzünden birikip dalga olmamalı.
    assert!(flows.iter().all(|f| (1..=2).contains(&f.adult_deaths)));
}

#[test]
fn same_scenario_gives_byte_identical_history() {
    let a = serde_json::to_vec(&run(&growing(), STEPS).unwrap()).unwrap();
    let b = serde_json::to_vec(&run(&growing(), STEPS).unwrap()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn swapping_two_regions_only_swaps_their_results() {
    let mut s = uniform(2_000, 6_000, 2_000, [10_500, 10, 30, 600]);
    s.regions[0].adults = 9_000;
    s.regions[0].economy.posts = [900, 2_000, 10];
    s.regions[0].rates.lifetime_births_bps = 14_000;
    s.regions[0].adult_ages.youngest_weight = 150;
    let mut swapped = s.clone();
    swapped.regions.swap(0, 4);

    let (a, b) = (run(&s, STEPS).unwrap(), run(&swapped, STEPS).unwrap());
    assert_eq!(
        a.last().region(Region::ALL[0]),
        b.last().region(Region::ALL[4])
    );
    assert_eq!(
        a.last().region(Region::ALL[4]),
        b.last().region(Region::ALL[0])
    );
    assert_eq!(
        a.last().region(Region::ALL[2]),
        b.last().region(Region::ALL[2])
    );
}

#[test]
fn balanced_population_stays_within_ten_percent_every_month() {
    let h = run(&baseline(), STEPS).unwrap();
    for (month, state) in h.states().iter().enumerate() {
        for region in Region::ALL {
            let n = state.region(region).total();
            assert!(
                (9_000..=11_000).contains(&n),
                "ay {month} {}: {n}",
                region.name()
            );
        }
    }
}

#[test]
fn growing_population_grows_in_every_region() {
    let h = run(&growing(), STEPS).unwrap();
    for region in Region::ALL {
        let (a, b) = (
            h.first().region(region).total(),
            h.last().region(region).total(),
        );
        // 500 ayda %30–50 arası: yalnız yönü değil, büyüklüğü de kontrol eder.
        assert!(
            b * 10 >= a * 13 && b * 10 <= a * 15,
            "{}: {a} → {b}",
            region.name()
        );
    }
}

#[test]
fn elderly_share_rises_in_the_aging_scenario() {
    let h = run(&aging(), STEPS).unwrap();
    for region in Region::ALL {
        let (a, b) = (h.first().region(region), h.last().region(region));
        // Yaşlı payı en az 2 puan artmalı.
        let share = |p: &moneywar_society::People| p.elderly * 1_000 / p.total();
        assert!(
            share(b) >= share(a) + 20,
            "{}: binde {} → {}",
            region.name(),
            share(a),
            share(b)
        );
    }
}

#[test]
fn invalid_scenarios_are_rejected() {
    let mut s = baseline();
    s.regions[0].rates.adult_death_bps = 10_001;
    assert!(matches!(
        State::new(&s),
        Err(SocietyError::RateOutOfRange { .. })
    ));

    let mut s = baseline();
    s.regions[3].adults = u64::MAX;
    assert!(matches!(
        State::new(&s),
        Err(SocietyError::PopulationTooLarge { .. })
    ));

    assert!(matches!(
        Scenario::from_json("{ bozuk"),
        Err(SocietyError::InvalidJson(_))
    ));
}

#[test]
fn unknown_missing_and_duplicate_regions_are_rejected() {
    let json = include_str!("../scenarios/baseline.json");
    let unknown_field = json.replacen("\"name\"", "\"bilinmeyen\": 1, \"name\"", 1);
    assert!(Scenario::from_json(&unknown_field).is_err());

    let duplicate = json.replacen("\"ege\"", "\"marmara\"", 1);
    assert!(Scenario::from_json(&duplicate).is_err());

    let unknown_region = json.replacen("\"ege\"", "\"atlantis\"", 1);
    assert!(Scenario::from_json(&unknown_region).is_err());
}

#[test]
fn invalid_age_profiles_and_birth_rates_are_rejected() {
    let mut s = baseline();
    s.regions[0].adult_ages.youngest_weight = 0;
    s.regions[0].adult_ages.oldest_weight = 0;
    assert!(matches!(
        State::new(&s),
        Err(SocietyError::InvalidAgeProfile { .. })
    ));

    let mut s = baseline();
    s.regions[0].rates.lifetime_births_bps = 100_001;
    assert!(matches!(
        State::new(&s),
        Err(SocietyError::RateOutOfRange { .. })
    ));
}

#[test]
fn too_many_steps_are_rejected_before_running() {
    assert!(matches!(
        run(&baseline(), MAX_STEPS + 1),
        Err(SocietyError::TooManySteps { max: MAX_STEPS })
    ));
}

#[test]
fn population_cap_also_applies_while_running() {
    // Başlangıç geçerli; sınır ancak doğumlarla aşılır.
    let s = uniform(0, 999_000_000, 0, [100_000, 0, 0, 0]);
    assert!(s.validate().is_ok());
    assert!(matches!(
        run(&s, 12),
        Err(SocietyError::PopulationTooLarge { .. })
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn people_are_conserved_for_any_valid_input(
        children in 0u64..50_000,
        adults in 0u64..50_000,
        elderly in 0u64..50_000,
        births in 0u32..=100_000,
        deaths in proptest::array::uniform3(0u32..=10_000),
    ) {
        let s = uniform(children, adults, elderly, [births, deaths[0], deaths[1], deaths[2]]);
        let mut state = State::new(&s).unwrap();
        for _ in 0..120 {
            let (next, report) = step(&state, &s.input(state.month() + 1)).unwrap();
            for region in Region::ALL {
                let (a, b) = (state.region(region), next.region(region));
                let f = &report.flows[region.index()];
                prop_assert_eq!(b.total() + f.deaths(), a.total() + f.births);
                prop_assert_eq!(
                    b.elderly + f.elderly_deaths, a.elderly + f.retired);
                prop_assert_eq!(
                    b.adults_total() + f.adult_deaths + f.retired,
                    a.adults_total() + f.came_of_age);
            }
            state = next;
        }
    }
}
