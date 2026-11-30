//! Eğitim seviyesi: yavaş değişir ve yalnız yeni yetişkinleri etkiler.

use moneywar_society::{
    Event, History, IncomeReport, Region, Scenario, SocietyError, State, Supply, run, step,
};

const REGION: Region = Region::Ege;
const YEARS_20: u32 = 240;

fn baseline() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap()
}

fn education_event(bps: u32) -> Event {
    let mut event = Event::new("eğitim yatırımı", None, 1, YEARS_20);
    event.education_bps = bps;
    event
}

fn jobs_event() -> Event {
    let mut event = Event::new("yeni işler", None, 1, YEARS_20);
    event.posts_bps = [10_000, 12_000, 15_000];
    event
}

/// Aynı nüfusla dört durum: hiçbiri, yalnız eğitim, yalnız iş, ikisi.
struct Cases {
    neither: History,
    education: History,
    jobs: History,
    both: History,
}

impl Cases {
    fn new(mut scenario: Scenario) -> Self {
        scenario.population_effects = false;
        let play = |events: Vec<Event>| {
            let scenario = Scenario {
                events,
                ..scenario.clone()
            };
            run(&scenario, YEARS_20).unwrap()
        };
        let cases = Self {
            neither: play(vec![]),
            education: play(vec![education_event(15_000)]),
            jobs: play(vec![jobs_event()]),
            both: play(vec![education_event(15_000), jobs_event()]),
        };
        for month in 0..=YEARS_20 as usize {
            let people = cases.neither.states()[month].region(REGION);
            for other in [&cases.education, &cases.jobs, &cases.both] {
                assert_eq!(other.states()[month].region(REGION), people);
            }
        }
        cases
    }
}

/// Katılım eğitime göre değişmez; fark yalnız işe alımdan gelir.
fn equal_participation() -> Scenario {
    let mut s = baseline();
    for r in &mut s.regions {
        r.economy.participation_bps = [6_260; 3];
        r.economy.start_workers = [1_715, 0, 1_030, 0, 80, 590];
    }
    s
}

fn income(h: &History, month: usize) -> &IncomeReport {
    &h.reports()[month - 1].income[REGION.index()]
}

fn total_income(h: &History, month: usize) -> u64 {
    let income = income(h, month);
    income.wages + income.support
}

/// `a`, `b`'den en fazla `bps` kadar farklı mı?
fn is_within(a: u64, b: u64, bps: u64) -> bool {
    a.abs_diff(b) * 10_000 <= b * bps
}

/// Lise ve yükseköğretim mezunu yetişkinler.
fn educated(h: &History, month: usize) -> u64 {
    let labor = h.states()[month].labor(REGION);
    labor.inactive[1..].iter().sum::<u64>()
        + labor.unemployed[1..].iter().sum::<u64>()
        + labor.workers[1..].iter().sum::<u64>()
}

/// İşsiz ya da eğitiminin altında çalışan eğitimliler.
fn unused(h: &History, month: usize) -> u64 {
    let labor = h.states()[month].labor(REGION);
    labor.unemployed[1..].iter().sum::<u64>() + labor.overqualified()
}

fn levels(h: &History) -> Vec<u32> {
    let level = |s: &State| s.education_level(REGION);
    h.states().iter().map(level).collect()
}

#[test]
fn neutral_education_never_moves() {
    for json in [
        include_str!("../scenarios/baseline.json"),
        include_str!("../scenarios/growing.json"),
        include_str!("../scenarios/aging.json"),
        include_str!("../scenarios/crisis.json"),
        include_str!("../scenarios/price_crisis.json"),
    ] {
        let history = run(&Scenario::from_json(json).unwrap(), 500).unwrap();
        for state in history.states() {
            for region in Region::ALL {
                assert_eq!(state.education_level(region), 10_000);
            }
        }
    }
}

#[test]
fn investment_reaches_adults_gradually() {
    let cases = Cases::new(equal_participation());
    let level = levels(&cases.education);
    assert_eq!(
        [0, 1, 12, 60, 120, 240].map(|m| level[m]),
        [10_000, 10_042, 10_504, 12_520, 15_000, 15_000]
    );
    // Seviye bir sonraki ayın yeni yetişkinlerine uygulanır.
    assert_eq!(
        cases.education.states()[1].labor(REGION),
        cases.neither.states()[1].labor(REGION)
    );
    let extra = |m| educated(&cases.education, m) - educated(&cases.neither, m);
    assert!(extra(12) <= 10, "{}", extra(12));
    assert!(extra(12) < extra(60) && extra(60) < extra(120) && extra(120) < extra(240));
    assert!(extra(240) >= 300, "{}", extra(240));
}

#[test]
fn education_with_jobs_raises_income() {
    let cases = Cases::new(equal_participation());
    let at = |m| (total_income(&cases.both, m), total_income(&cases.jobs, m));
    let (both, jobs) = at(12);
    assert!(is_within(both, jobs, 50), "{both} {jobs}");
    let (both, jobs) = at(240);
    assert!(both * 100 >= jobs * 101, "{both} {jobs}");
    let protected = |h| income(h, 240).protected_bps;
    assert!(protected(&cases.both) + 50 >= protected(&cases.jobs));
}

#[test]
fn education_without_jobs_adds_unused_skills() {
    let cases = Cases::new(equal_participation());
    let (with, without) = (&cases.education, &cases.neither);
    assert!(is_within(
        total_income(with, 240),
        total_income(without, 240),
        100
    ));
    let (a, b) = (income(with, 240), income(without, 240));
    assert!(is_within(a.wages, b.wages, 100));
    assert!(a.protected_bps.abs_diff(b.protected_bps) <= 100);
    let (a, b) = (unused(with, 240), unused(without, 240));
    assert!(a >= b + 150, "{a} {b}");
}

/// Bugünkü katılım oranlarında eğitim, iş olmadan da işgücünü büyütür.
/// Ortalama gelir bunu gizler; korunan gelir ve işsizlik gösterir.
#[test]
fn original_participation_is_not_hidden() {
    let cases = Cases::new(baseline());
    for (name, h) in [
        ("hiçbiri", &cases.neither),
        ("eğitim", &cases.education),
        ("iş", &cases.jobs),
        ("ikisi", &cases.both),
    ] {
        let (labor, money) = (h.last().labor(REGION), income(h, 240));
        println!(
            "{name}: işgücü {} işsiz {} destek {} korunan {}",
            labor.workforce(),
            labor.unemployed_total(),
            money.support,
            money.protected_bps
        );
    }
    assert!(total_income(&cases.both, 240) > total_income(&cases.jobs, 240));
    let (with, without) = (&cases.education, &cases.neither);
    assert!(is_within(
        total_income(with, 240),
        total_income(without, 240),
        100
    ));
    let (a, b) = (income(with, 240), income(without, 240));
    assert!(is_within(a.wages, b.wages, 100));
    assert!(a.protected_bps + 200 >= b.protected_bps);
    assert!(with.last().labor(REGION).workforce() > without.last().labor(REGION).workforce());
}

#[test]
fn school_shortage_lowers_education_slowly() {
    let mut s = baseline();
    s.population_effects = false;
    let mut event = Event::new("okul eksiği", Some(REGION), 1, 60);
    event.supplies_bps[Supply::Learning as usize] = 5_000;
    s.events = vec![event];
    let history = run(&s, YEARS_20).unwrap();
    let level = levels(&history);
    assert_eq!(level[1], 9_958);
    assert!(level.windows(2).all(|w| w[0].abs_diff(w[1]) <= 42));
    assert!(level[60] < level[12] && level[12] < level[1]);
    assert_eq!(level[240], 10_000);
    // Olay olmayan bölge etkilenmez.
    let other = |s: &State| s.education_level(Region::Marmara) == 10_000;
    assert!(history.states().iter().all(other));
}

#[test]
fn cutting_investment_lowers_education() {
    let mut s = baseline();
    s.events = vec![education_event(5_000)];
    let level = levels(&run(&s, YEARS_20).unwrap());
    assert_eq!([1, 120, 240].map(|m| level[m]), [9_958, 5_000, 5_000]);
}

#[test]
fn too_much_investment_is_rejected() {
    let mut s = baseline();
    s.events = vec![education_event(20_001)];
    assert!(matches!(
        s.validate(),
        Err(SocietyError::InvalidEvent { .. })
    ));
    // Tek başına geçerli iki olay birlikte sınırı aşabilir.
    s.events = vec![education_event(20_000), education_event(10_001)];
    assert!(matches!(
        run(&s, 1),
        Err(SocietyError::InvalidEconomy { .. })
    ));
    let mut input = baseline().input(1);
    input.regions[0].economy.education_investment_bps = 20_001;
    assert!(step(&State::new(&baseline()).unwrap(), &input).is_err());
}
