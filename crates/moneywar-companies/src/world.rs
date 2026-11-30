//! Toplumu ve şirketleri birlikte ilerletir: 1 adım = 1 ay.

use moneywar_society::{
    History as SocietyHistory, Job, MAX_STEPS, MonthInput, Need, Region, Scenario, SocietyError,
    State, StepReport, run, step,
};
use serde::Serialize;

use crate::{
    Company, CompanyError, Decision, FoodReport, FoodRules, History, MonthReport, PayDecision,
    Project, books,
    company::Streaks,
    finance, market,
    math::{add, mul, share},
    pay,
    plan::{self, Plan, count},
    setup::{Conditions, Setup, connect, in_kurus, start_company},
    staff::{Pull, Staffing, Workers, assign, other_workers},
};

const GENERAL: usize = Job::General as usize;

/// Toplum ve şirketlerin ay sonundaki durumu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct World {
    society: State,
    companies: [Company; Region::COUNT],
}

impl World {
    pub fn society(&self) -> &State {
        &self.society
    }

    pub fn company(&self, region: Region) -> &Company {
        &self.companies[region.index()]
    }
}

/// Kuralları ve senaryosu doğrulanmış simülasyon.
#[derive(Debug, Clone)]
pub struct Simulation {
    /// Kuruş cinsinden; `calm` aynı senaryonun olaysız hâli.
    scenario: Scenario,
    calm: Scenario,
    rules: FoodRules,
    setups: [Setup; Region::COUNT],
    start: World,
}

/// Bir şirketin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
struct Opening {
    /// El değiştirdiyse yeni sahibin parasıyla birlikte.
    company: Company,
    jobs_before: u64,
    injection: u64,
    now: Conditions,
    plan: Plan,
    pay_decision: PayDecision,
}

impl Simulation {
    /// Kuralları ve senaryoyu doğrular, ilk şirketleri kurar.
    pub fn new(scenario: &Scenario, rules: &FoodRules) -> Result<Self, CompanyError> {
        rules.validate()?;
        let scenario = in_kurus(scenario);
        scenario.validate()?;
        let calm = scenario.without_events();
        let society = State::new(&scenario)?;
        // Şirketler pazarlarını tanıyarak başlar: herkesin parası yetseydi diye
        // kurulsalardı ilk yıllarda küçülür, işler kalıcı olarak azalırdı.
        let (_, first) = step(&society, &calm.input(1))?;
        let started = try_regions(|region| {
            let needed = first.wellbeing[region.index()].needs[Need::Food as usize].needed;
            let affordable = first.income[region.index()].essentials_bps;
            let demand = market::demand(needed, affordable)?;
            start_company(&scenario, &society, region, demand, rules)
        })?;
        let setups = started.each_ref().map(|(setup, _)| setup.clone());
        let companies = started.map(|(_, company)| company);
        Ok(Self {
            calm,
            scenario,
            rules: rules.clone(),
            setups,
            start: World { society, companies },
        })
    }

    /// İlk aydan önceki dünya.
    pub fn start(&self) -> World {
        self.start.clone()
    }

    /// Aynı toplumun, gıdası senaryodan gelen şirketsiz hâli.
    pub fn control(&self, months: u32) -> Result<SocietyHistory, CompanyError> {
        Ok(run(&self.scenario, months)?)
    }

    /// Baştan en fazla [`MAX_STEPS`] ay oynatır ve bütün geçmişi tutar.
    pub fn run(&self, months: u32) -> Result<History, CompanyError> {
        if months > MAX_STEPS {
            return Err(SocietyError::TooManySteps { max: MAX_STEPS }.into());
        }
        let mut worlds = vec![self.start()];
        let mut reports = Vec::new();
        for _ in 0..months {
            let (next, report) = self.step(&worlds[worlds.len() - 1])?;
            worlds.push(next);
            reports.push(report);
        }
        Ok(History { worlds, reports })
    }

    /// Bir ay ilerletir. Girdi değişmez.
    ///
    /// # Errors
    ///
    /// Toplum adımı başarısız olursa, bir sayı sınırı aşılırsa ya da
    /// hesaplar tam tutmazsa hata döner.
    pub fn step(&self, world: &World) -> Result<(World, MonthReport), CompanyError> {
        let month = world
            .society
            .month()
            .checked_add(1)
            .ok_or(SocietyError::MonthOverflow)?;
        let (input, calm) = (self.scenario.input(month), self.calm.input(month));
        let openings =
            try_regions(|region| self.open_month(world, region, (&input, &calm), month))?;
        let conditions = openings.each_ref().map(|o| o.now);
        let jobs = openings.each_ref().map(|o| o.plan.jobs);
        // Hesaplar, şirketin kaydından değil senaryonun maaşından kontrol edilir.
        let other_wages = input.regions.each_ref().map(|r| r.economy.wages[GENERAL]);
        let input = connect(&input, &conditions, &jobs, &world.companies)?;
        let (society, report) = step(&world.society, &input)?;

        let results = try_regions(|region| {
            let i = region.index();
            let workers = count_workers(world, &society, &report, region)?;
            let old = &world.companies[i];
            let (company, food) =
                self.close_month(region, &openings[i], &workers, &report, month)?;
            let payroll = books::Payroll {
                general: workers.total,
                other_wage: other_wages[i],
                economy: &input.regions[i].economy,
                labor: society.labor(region),
            };
            books::check(region, old, &company, &food, &report, &payroll)?;
            Ok((company, food))
        })?;
        let food = results.each_ref().map(|(_, food)| food.clone());
        let companies = results.map(|(company, _)| company);
        let report = MonthReport {
            society: report,
            food,
        };
        Ok((World { society, companies }, report))
    }

    /// Maaş → el değiştirme → kadro planı. `inputs`, bu ayın girdisi ve aynı
    /// ayın olaysız hâlidir.
    fn open_month(
        &self,
        world: &World,
        region: Region,
        inputs: (&MonthInput, &MonthInput),
        month: u32,
    ) -> Result<Opening, CompanyError> {
        let i = region.index();
        let (old, rules) = (&world.companies[i], &self.rules);
        let (input, calm) = (&inputs.0.regions[i], &inputs.1.regions[i]);
        let now = self.setups[i].conditions(input, calm, old.price, rules)?;
        let (company, pay_decision) = pay::review(old, &now, rules, month)?;
        let (locals, guests) = general_workers(&world.society, region);
        let other_staff = other_workers(add(locals, guests)?, old.staff)?;
        let now = pay::set_wages(now, &company, other_staff)?;
        let (company, injection) = plan::take_over(&company, &now, rules, month)?;
        let plan = plan::plan(&company, &now, rules)?;
        Ok(Opening {
            company,
            jobs_before: old.jobs,
            injection,
            now,
            plan,
            pay_decision,
        })
    }

    /// Satış → maaş → üretim → yatırım ve kâr payı → fiyat ve beklentiler.
    fn close_month(
        &self,
        region: Region,
        opening: &Opening,
        workers: &Workers,
        society: &StepReport,
        month: u32,
    ) -> Result<(Company, FoodReport), CompanyError> {
        let (rules, setup) = (&self.rules, &self.setups[region.index()]);
        let Opening {
            company, now, plan, ..
        } = opening;
        let trade = trade(region, opening, workers, society, month, rules)?;
        let costs = add(trade.wages, trade.inputs)?;
        let stocks = (company.stock, trade.stock);
        let profit = finance::profit(trade.sale.money, costs, stocks, setup.stock_value)?;

        let updated = record(company, plan, &trade, profit, rules)?;
        let spending = spend(&updated, &trade, profit, now, setup, month, rules)?;
        let outlook = market::learn(&updated, now, trade.sale.demand, rules)?;
        let left = company.stock - trade.sale.sold;
        let price = market::next_price(company.price, &outlook, left, month, rules)?;
        let next = Company {
            price,
            expected_demand: outlook.demand,
            expected_yield_bps: outlook.yield_bps,
            expected_fill_bps: outlook.fill_bps,
            ..spending.company
        };
        let report = FoodReport {
            construction: spending.construction,
            payout: spending.payout,
            closed_places: spending.closed_places,
            next_price: price,
            unit_cost: outlook.unit_cost,
            closing_cash: next.cash,
            profit,
            decision: explain(plan.decision, trade.staffing.staff, plan.jobs, rules)?,
            pay_balance: next.pay_balance,
            ..describe(opening, &trade, setup, workers)
        };
        Ok((next, report))
    }
}

/// Satıştan üretime kadar olan kısım.
#[derive(Debug)]
struct Trade {
    needed: u64,
    sale: market::Sale,
    staffing: Staffing,
    pay_balance: i64,
    wages: u64,
    inputs: u64,
    produced: u64,
    /// Üretimden sonraki stok ve kasa.
    stock: u64,
    cash: u64,
}

fn trade(
    region: Region,
    opening: &Opening,
    workers: &Workers,
    society: &StepReport,
    month: u32,
    rules: &FoodRules,
) -> Result<Trade, CompanyError> {
    let i = region.index();
    let Opening {
        company, now, plan, ..
    } = opening;
    let needed = society.wellbeing[i].needs[Need::Food as usize].needed;
    let sale = market::sell(company, needed, society.income[i].essentials_bps)?;
    let pull = Pull {
        premium_bps: pay::paid_premium(now)?,
        move_bps: rules.move_bps,
        carry: company.move_carry,
    };
    let staffing = assign(workers, plan.jobs, now.other_posts, &pull, month)?;
    let staff = staffing.staff;
    let wages = mul(staff, now.wage)?;
    let other_staff = other_workers(workers.total, staff)?;
    let pay_balance = pay::close_balance(company.pay_balance, now, staff, other_staff)?;
    // İş sayısı kasaya göre sınırlı olduğu için maaş her zaman ödenir.
    let cash = add(company.cash, sale.money)?
        .checked_sub(wages)
        .ok_or(CompanyError::Inconsistent("kasa maaşa yetmiyor"))?;
    let left = company.stock - sale.sold;
    // Girdiden önce gelecek ayın maaşı ayrılır; yoksa kasa boşalınca kadro
    // bir anda dağılır ve yeniden kurulması yıllar sürer.
    let spare = cash.saturating_sub(mul(plan.jobs, now.wage)?);
    let produced = market::produce(company, now, staff, left, spare, rules)?;
    let inputs = mul(produced, now.input_cost)?;
    Ok(Trade {
        needed,
        sale,
        staffing,
        pay_balance,
        wages,
        inputs,
        produced,
        stock: add(left, produced)?,
        cash: cash - inputs,
    })
}

#[derive(Debug)]
struct Spending {
    company: Company,
    construction: u64,
    payout: u64,
    closed_places: u64,
}

/// Önce iş yerleri, sonra sahiplerin payı.
fn spend(
    company: &Company,
    trade: &Trade,
    profit: i64,
    now: &Conditions,
    setup: &Setup,
    month: u32,
    rules: &FoodRules,
) -> Result<Spending, CompanyError> {
    let payroll = mul(company.jobs, now.wage)?;
    let reserve = Company::reserve(company.jobs, now.wage, rules)?;
    let built = build(company)?;
    let value = setup.place_value;
    let started = finance::expansion(&built, trade.cash, reserve, value, month, rules)?;
    let construction = started.map_or(0, |(_, cost)| cost);
    let closed_places = finance::closing_places(&built, built.jobs, rules)?;
    let cash = trade.cash - construction;
    let payout = finance::payout(cash, reserve, payroll, profit, rules)?;
    // Küçülmeden sonra yeniden beklenir; yoksa her ay iş yeri kapanırdı.
    let streaks = Streaks {
        idle: if closed_places > 0 {
            0
        } else {
            built.streaks.idle
        },
        ..built.streaks
    };
    Ok(Spending {
        company: Company {
            cash: cash - payout,
            capacity: built.capacity - closed_places,
            project: started.map(|(project, _)| project).or(built.project),
            streaks,
            ..built
        },
        construction,
        payout,
        closed_places,
    })
}

/// Yapım bir ay ilerler; bitince iş yerleri açılır.
fn build(company: &Company) -> Result<Company, CompanyError> {
    let Some(project) = company.project else {
        return Ok(company.clone());
    };
    let (capacity, project) = match project.months_left {
        0 | 1 => (add(company.capacity, project.places)?, None),
        months => {
            let rest = Project {
                months_left: months - 1,
                ..project
            };
            (company.capacity, Some(rest))
        }
    };
    Ok(Company {
        capacity,
        project,
        ..company.clone()
    })
}

fn count_workers(
    world: &World,
    society: &State,
    report: &StepReport,
    region: Region,
) -> Result<Workers, CompanyError> {
    let i = region.index();
    let before = general_workers(&world.society, region);
    let after = general_workers(society, region);
    Workers::new(
        world.companies[i].staff,
        (before.0, after.0),
        (before.1, after.1),
        report.labor[i].hires[GENERAL],
    )
}

/// Bölgenin kendi genel işçileri ve başka bölgelerden gelenler.
fn general_workers(society: &State, region: Region) -> (u64, u64) {
    let guests = (Region::ALL.iter())
        .map(|home| society.labor(*home).away_to(region)[GENERAL])
        .sum();
    (society.labor(region).employed_in(Job::General), guests)
}

/// Bölgeleri sabit sırada işler; ilk hatada durur.
fn try_regions<T>(
    mut make: impl FnMut(Region) -> Result<T, CompanyError>,
) -> Result<[T; Region::COUNT], CompanyError> {
    let items = (Region::ALL.into_iter())
        .map(&mut make)
        .collect::<Result<Vec<T>, _>>()?;
    (items.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı yanlış"))
}

/// Ayın işçileri, stoku, kârı ve sayaçları; kasa ve iş yerleri sonra değişir.
fn record(
    company: &Company,
    plan: &Plan,
    trade: &Trade,
    profit: i64,
    rules: &FoodRules,
) -> Result<Company, CompanyError> {
    let streaks = plan::capacity_streaks(company, plan.needed, &plan.streaks, rules)?;
    let profits = std::array::from_fn(|i| match i {
        0 => profit,
        _ => company.profits[i - 1],
    });
    Ok(Company {
        jobs: plan.jobs,
        staff: trade.staffing.staff,
        pay_balance: trade.pay_balance,
        move_carry: trade.staffing.carry,
        stock: trade.stock,
        profits,
        streaks: Streaks {
            loss: count(profit < 0, streaks.loss),
            ..streaks
        },
        ..company.clone()
    })
}

/// Karar işe alımdan önce verilir; işler dolmadıysa nedeni sonradan anlaşılır.
fn explain(
    decision: Decision,
    staff: u64,
    jobs: u64,
    rules: &FoodRules,
) -> Result<Decision, CompanyError> {
    let is_short = staff < share(jobs, rules.min_fill_bps)?;
    Ok(match decision {
        Decision::Steady if is_short => Decision::NoWorkers,
        _ => decision,
    })
}

/// Ayın satış ve üretim kaydı; ödemeler ve yeni fiyat sonradan eklenir.
fn describe(opening: &Opening, trade: &Trade, setup: &Setup, workers: &Workers) -> FoodReport {
    let Opening {
        company, now, plan, ..
    } = opening;
    FoodReport {
        decision: plan.decision,
        jobs_before: opening.jobs_before,
        jobs: plan.jobs,
        staff: trade.staffing.staff,
        needed_jobs: plan.needed,
        other_posts: now.other_posts,
        other_staff: workers.total - trade.staffing.staff,
        moved: trade.staffing.moved,
        needed: trade.needed,
        demand: trade.sale.demand,
        sold: trade.sale.sold,
        opening_stock: company.stock,
        produced: trade.produced,
        harvest_bps: now.harvest_bps,
        wage: now.wage,
        other_wage: now.other_wage,
        average_wage: now.average_wage,
        premium_bps: company.premium_bps,
        pay_decision: opening.pay_decision,
        pay_balance: trade.pay_balance,
        price: company.price,
        next_price: company.price,
        unit_cost: 0,
        basket: now.basket,
        essentials: now.essentials,
        sales: trade.sale.money,
        injection: opening.injection,
        wages: trade.wages,
        inputs: trade.inputs,
        construction: 0,
        payout: 0,
        closing_cash: trade.cash,
        profit: 0,
        stock_value: setup.stock_value,
        place_value: setup.place_value,
        closed_places: 0,
    }
}

#[cfg(test)]
mod tests {
    use moneywar_society::Event;

    use super::*;

    /// Geçiş kesri bir sonraki ayda kullanılır; küçük bölgede de geçen olur.
    #[test]
    fn the_rest_of_a_move_is_kept_for_next_month() {
        let json = include_str!("../../moneywar-society/scenarios/aging.json");
        let rules = FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        let scenario = Scenario::from_json(json).unwrap();
        let history = Simulation::new(&scenario, &rules)
            .unwrap()
            .run(300)
            .unwrap();
        let carries: Vec<u64> = (history.worlds().iter())
            .map(|w| w.company(Region::Ege).move_carry)
            .collect();
        assert!(carries.iter().any(|carry| *carry > 0));
        assert!(carries.iter().all(|carry| *carry < 100_000_000));
    }

    /// Zarar eden aylar sayılır, kârlı ay sayacı sıfırlar.
    #[test]
    fn loss_months_are_counted_until_a_profit() {
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
        let mut event = Event::new("fiyat", Some(Region::Ege), 13, 60);
        event.prices_bps = 20_000;
        let scenario = Scenario {
            events: vec![event],
            ..Scenario::from_json(json).unwrap()
        };
        let rules = FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        let history = Simulation::new(&scenario, &rules).unwrap().run(30).unwrap();

        let worlds = history.worlds();
        let streaks = |month: usize| worlds[month].company(Region::Ege).streaks.loss;
        let mut longest = 0;
        for (i, report) in history.reports().iter().enumerate() {
            let is_loss = report.food[Region::Ege.index()].profit < 0;
            let expected = if is_loss { streaks(i) + 1 } else { 0 };
            assert_eq!(streaks(i + 1), expected, "ay {}", i + 1);
            longest = longest.max(expected);
        }
        assert!(longest >= 3);
        assert_eq!(streaks(30), 0);
    }
}
