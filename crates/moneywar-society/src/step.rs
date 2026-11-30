//! Simülasyonu ilerletir: 1 adım = 1 ay.

use crate::{
    AwayReport, EconomyInput, IncomeReport, JOBS, Labor, LaborReport, Living, MigrationReport,
    MonthInput, Need, People, Region, RegionInput, Scenario, SocietyError, State, Supply,
    WellbeingReport, away,
    demography::advance_month,
    education::{entrant_mix, next_level},
    effects::Pressure,
    income,
    labor::{self, Begun, Finished, LaborCarry},
    migration::migrate,
    needs,
    region::RegionOrder,
    report::{History, RegionFlow, StepReport},
    state::{Carry, MAX_REGION_POPULATION, RegionState},
    wellbeing::wanted_extra,
};

pub const MONTHS_PER_YEAR: u32 = 12;

/// [`run`] için üst sınır (500 yıl): geçmişin tamamı bellekte tutulur.
pub const MAX_STEPS: u32 = 6_000;

/// Bir ay ilerletir. Girdiler değişmez.
///
/// # Errors
///
/// Girdi geçersizse, nüfus sınırı aşılırsa ya da hesap kişi kişi
/// tutmazsa hata döner.
pub fn step(state: &State, input: &MonthInput) -> Result<(State, StepReport), SocietyError> {
    input.validate()?;
    let month = state
        .month
        .checked_add(1)
        .ok_or(SocietyError::MonthOverflow)?;

    let (state, migration) = &migrate(state, input, &region_order(state, month), month);
    let populations: [Population; Region::COUNT] = std::array::from_fn(|i| {
        let moved = Moved::new(migration, i);
        grow_population(&state.regions[i], &input.regions[i], input, &moved, month)
    });
    let economies: [EconomyInput; Region::COUNT] = std::array::from_fn(|i| {
        with_entrants(
            &input.regions[i].economy,
            state.regions[i].education_level_bps,
        )
    });
    let jobs = advance_jobs(state, &populations, &economies, input, month);
    let results: [RegionMonth; Region::COUNT] = std::array::from_fn(|i| {
        let old = &state.regions[i];
        live(
            old,
            &populations[i],
            &jobs[i],
            &economies[i],
            &input.regions[i].living,
            month,
        )
    });
    for region in Region::ALL {
        let i = region.index();
        check(region, &populations[i].flow)?;
        check_labor(region, &results[i].state)?;
    }

    let report = StepReport {
        month,
        flows: std::array::from_fn(|i| populations[i].flow.clone()),
        labor: std::array::from_fn(|i| jobs[i].report.clone()),
        away: std::array::from_fn(|i| jobs[i].away.clone()),
        migration: migration.clone(),
        income: std::array::from_fn(|i| results[i].income.clone()),
        wellbeing: std::array::from_fn(|i| results[i].wellbeing.clone()),
    };
    let regions = results.map(|result| result.state);
    Ok((State { month, regions }, report))
}

/// Bir bölgeye ay başında taşınanlar ve ayrılanlar.
#[derive(Debug)]
struct Moved {
    arrivals: u64,
    departures: u64,
}

impl Moved {
    fn new(migration: &[MigrationReport; Region::COUNT], region: usize) -> Self {
        Self {
            arrivals: migration.iter().map(|m| m.moved_to[region]).sum(),
            departures: migration[region].moved_to.iter().sum(),
        }
    }
}

/// Bir bölgenin ay sonundaki nüfusu.
#[derive(Debug)]
struct Population {
    people: People,
    carry: Carry,
    flow: RegionFlow,
}

/// Bir bölgenin ay sonundaki işleri.
#[derive(Debug)]
struct Jobs {
    labor: Labor,
    carry: LaborCarry,
    report: LaborReport,
    away: AwayReport,
}

/// Bir bölgenin gelir, ihtiyaç ve refah sonucu.
#[derive(Debug)]
struct RegionMonth {
    state: RegionState,
    income: IncomeReport,
    wellbeing: WellbeingReport,
}

/// Nüfus, önceki ayların koşullarından etkilenir. `old`, taşınmadan sonraki
/// durumdur; açılış taşınmadan önceki nüfustur.
fn grow_population(
    old: &RegionState,
    input: &RegionInput,
    shared: &MonthInput,
    moved: &Moved,
    month: u32,
) -> Population {
    let pressure = if shared.population_effects {
        old.conditions.pressure()
    } else {
        Pressure::default()
    };
    let (people, carry, flow) =
        advance_month(&old.people, &old.carry, &input.rates, &pressure, month);
    Population {
        people,
        carry,
        flow: RegionFlow {
            opening: flow.opening + moved.departures - moved.arrivals,
            arrivals: moved.arrivals,
            departures: moved.departures,
            ..flow
        },
    }
}

/// Her adım bütün bölgeler için birlikte yapılır; bölge sırası öncelik vermez.
fn advance_jobs(
    state: &State,
    populations: &[Population; Region::COUNT],
    economies: &[EconomyInput; Region::COUNT],
    input: &MonthInput,
    month: u32,
) -> [Jobs; Region::COUNT] {
    let mobility = input.work_elsewhere.as_ref();
    let order = region_order(state, month);
    let begun: [Begun; Region::COUNT] = std::array::from_fn(|i| {
        let (old, flow) = (&state.regions[i], &populations[i].flow);
        let (labor, carry, rules) = (&old.labor, &old.labor_carry, &input.labor_rules);
        labor::begin(labor, carry, flow, &economies[i], rules, &order, month)
    });
    let after_turnover = std::array::from_fn(|i| begun[i].labor.clone());
    let (back, returned) = away::send_home(&after_turnover, economies, mobility, &order, month);
    let guests: [[u64; JOBS]; Region::COUNT] = std::array::from_fn(|i| away::incoming(&back, i));
    let local = hire_locally(&begun, &back, &guests, economies, input, month);
    let (labors, left) = send_away(
        &local,
        populations,
        &guests,
        economies,
        input,
        &order,
        month,
    );
    std::array::from_fn(|i| {
        let incoming = away::incoming(&labors, i);
        Jobs {
            labor: labors[i].clone(),
            carry: local[i].carry.clone(),
            report: local[i]
                .report
                .with_guests(&economies[i].posts, &guests[i], &incoming),
            away: AwayReport {
                left: left[i],
                returned_turnover: begun[i].away_turnover,
                returned_unprofitable: returned[i][0],
                returned_cuts: returned[i][1],
                incoming,
                ..away::pay(&labors[i], economies, mobility)
            },
        }
    })
}

/// Diğer bölgelerden gelenlerin tuttuğu işler yerel halka açılmaz.
fn hire_locally(
    begun: &[Begun; Region::COUNT],
    labors: &[Labor; Region::COUNT],
    guests: &[[u64; JOBS]; Region::COUNT],
    economies: &[EconomyInput; Region::COUNT],
    input: &MonthInput,
    month: u32,
) -> [Finished; Region::COUNT] {
    let fill_bps = input.labor_rules.fill_bps;
    std::array::from_fn(|i| {
        let economy = EconomyInput {
            posts: std::array::from_fn(|j| economies[i].posts[j] - guests[i][j]),
            ..economies[i].clone()
        };
        labor::finish(&begun[i], &labors[i], &economy, fill_bps, month)
    })
}

/// Yerel işe alımdan kalan işleri, konut olduğu kadar diğer bölgelere açar.
fn send_away(
    local: &[Finished; Region::COUNT],
    populations: &[Population; Region::COUNT],
    guests: &[[u64; JOBS]; Region::COUNT],
    economies: &[EconomyInput; Region::COUNT],
    input: &MonthInput,
    order: &RegionOrder,
    month: u32,
) -> ([Labor; Region::COUNT], away::Left) {
    let hired = std::array::from_fn(|i| local[i].labor.clone());
    let Some(rules) = &input.work_elsewhere else {
        return (hired, away::Left::default());
    };
    let housing = std::array::from_fn(|i| {
        let visitors: u64 = guests[i].iter().sum();
        let here = populations[i].people.total() + visitors - hired[i].away_total();
        input.regions[i].living.supplies[Supply::Housing as usize].saturating_sub(here)
    });
    let openings = std::array::from_fn(|i| local[i].opening);
    away::match_away(hired, &openings, housing, economies, rules, order, month)
}

/// Durumları farklı olan bölgeler yer değiştirse de sıraları aynı kalır.
fn region_order(state: &State, month: u32) -> RegionOrder {
    let key = |i: usize| {
        let RegionState { people, labor, .. } = &state.regions[i];
        (people.total(), labor.workforce(), labor.unemployed_total())
    };
    RegionOrder::new(key, month)
}

/// Sıra: gelir → ihtiyaçlar ve refah → eğitim seviyesi. Yeni yetişkinler önceki
/// ayın seviyesini kullanır; bu ayın koşulları geçmişe en son eklenir.
fn live(
    old: &RegionState,
    population: &Population,
    jobs: &Jobs,
    economy: &EconomyInput,
    living: &Living,
    month: u32,
) -> RegionMonth {
    let (people, labor) = (&population.people, &jobs.labor);
    let incoming = jobs.away.incoming.iter().sum();
    let income = income::calculate(people, labor, economy, jobs.away.sent);
    let access = needs::measure(people, labor, &income, living, &old.participation, incoming);
    let wanted = wanted_extra(people, &income, living);
    let (wellbeing, wellbeing_report) = old.wellbeing.advance(&access, &wanted, month);
    RegionMonth {
        state: RegionState {
            people: people.clone(),
            carry: population.carry.clone(),
            labor: labor.clone(),
            labor_carry: jobs.carry.clone(),
            participation: old.participation,
            education_level_bps: next_level(
                old.education_level_bps,
                economy.education_investment_bps,
                access[Need::Learning as usize].supply_gap,
            ),
            wellbeing,
            conditions: old.conditions.record(&access),
            prospects: old.prospects.record(labor, economy, &access),
        },
        income,
        wellbeing: wellbeing_report,
    }
}

/// Ekonomi girdileri; yeni yetişkinlerin eğitimi seviyeye göre ayarlanır.
fn with_entrants(economy: &EconomyInput, level: u32) -> EconomyInput {
    EconomyInput {
        entrant_education_bps: entrant_mix(&economy.entrant_education_bps, level),
        ..economy.clone()
    }
}

/// Senaryoyu baştan en fazla [`MAX_STEPS`] ay oynatır.
pub fn run(scenario: &Scenario, steps: u32) -> Result<History, SocietyError> {
    if steps > MAX_STEPS {
        return Err(SocietyError::TooManySteps { max: MAX_STEPS });
    }
    // Olaylar ve büyüme değerleri aylar sonra sınırdan çıkarabilir; hata,
    // simülasyonun ortasında değil en başta verilsin.
    let mut states = vec![State::new(scenario)?];
    (1..=steps).try_for_each(|month| scenario.input(month).validate())?;
    let mut reports = Vec::new();
    for month in 1..=steps {
        let (next, report) = step(&states[states.len() - 1], &scenario.input(month))?;
        states.push(next);
        reports.push(report);
    }
    Ok(History { states, reports })
}

/// Açılış + doğum + gelen − ölüm − giden = kapanış olmalı ve sınır aşılmamalı.
fn check(region: Region, flow: &RegionFlow) -> Result<(), SocietyError> {
    let added = flow.opening + flow.births + flow.arrivals;
    let removed = flow.deaths() + flow.departures;
    let expected = added.saturating_sub(removed);
    if flow.closing + removed != added {
        return Err(SocietyError::ConservationBroken {
            region: region.name(),
            expected,
            actual: flow.closing,
        });
    }
    if flow.closing > MAX_REGION_POPULATION {
        return Err(SocietyError::PopulationTooLarge {
            region: region.name(),
            max: MAX_REGION_POPULATION,
        });
    }
    Ok(())
}

/// İş tablosundaki yetişkinler nüfustaki yetişkinlerle aynı olmalı.
fn check_labor(region: Region, state: &RegionState) -> Result<(), SocietyError> {
    let (expected, actual) = (state.people.adults_total(), state.labor.total());
    if expected == actual {
        return Ok(());
    }
    Err(SocietyError::ConservationBroken {
        region: region.name(),
        expected,
        actual,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_rejects_lost_or_invented_people() {
        let flow = |closing, adult_deaths| RegionFlow {
            opening: 100,
            births: 5,
            adult_deaths,
            closing,
            ..RegionFlow::default()
        };
        assert!(check(Region::Ege, &flow(102, 3)).is_ok());
        for broken in [flow(101, 3), flow(103, 3), flow(0, 200)] {
            assert!(matches!(
                check(Region::Ege, &broken),
                Err(SocietyError::ConservationBroken { region: "Ege", .. })
            ));
        }
    }

    #[test]
    fn month_counter_does_not_wrap_or_freeze() {
        let s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
        let state = State {
            month: u32::MAX,
            ..State::new(&s).unwrap()
        };
        assert!(matches!(
            step(&state, &s.input(1)),
            Err(SocietyError::MonthOverflow)
        ));
    }
}
