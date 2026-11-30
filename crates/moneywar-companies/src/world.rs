//! Toplumu ve şirketleri birlikte ilerletir: 1 adım = 1 ay.

use moneywar_society::{
    History as SocietyHistory, Job, MAX_STEPS, Need, Region, Scenario, SocietyError, State,
    StepReport, run, step,
};
use serde::Serialize;

use crate::{
    Company, CompanyError, FoodRules, History, Materials, MonthReport, Route, TradeRules, books,
    company::Local,
    market,
    math::add,
    month::{Closing, Midmonth, Office, Opening, stall},
    setup::{Rulebook, Setup, connect, in_kurus, start_local},
    staff::Workers,
    trade::{self, Freights},
};

const GENERAL: usize = Job::General as usize;

/// Toplum ve şirketlerin ay sonundaki durumu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct World {
    society: State,
    locals: [Local; Region::COUNT],
}

impl World {
    pub fn society(&self) -> &State {
        &self.society
    }

    /// Gıda şirketi.
    pub fn company(&self, region: Region) -> &Company {
        &self.locals[region.index()].food
    }

    pub fn raw_company(&self, region: Region) -> &Company {
        &self.locals[region.index()].raw
    }

    /// Gıda şirketinin elindeki ham madde.
    pub fn materials(&self, region: Region) -> &Materials {
        &self.locals[region.index()].materials
    }

    /// Maaş hesabı: hanelere ödenen − bütün işverenlerin borcu.
    pub fn pay_balance(&self, region: Region) -> i64 {
        self.locals[region.index()].pay_balance
    }
}

/// Ay sonundaki bölgeler, kayıtları ve aralarındaki gönderiler.
type Closed = ([Local; Region::COUNT], [Closing; Region::COUNT], Vec<Route>);

/// Kuralları ve senaryosu doğrulanmış simülasyon.
#[derive(Debug, Clone)]
pub struct Simulation {
    /// Kuruş cinsinden; `calm` aynı senaryonun olaysız hâli.
    scenario: Scenario,
    calm: Scenario,
    rules: [Rulebook; Region::COUNT],
    trade: Option<TradeRules>,
    freights: Freights,
    setups: [Setup; Region::COUNT],
    start: World,
}

impl Simulation {
    /// Kuralları ve senaryoyu doğrular, ilk şirketleri kurar.
    pub fn new(scenario: &Scenario, rules: &FoodRules) -> Result<Self, CompanyError> {
        rules.validate()?;
        let trade = rules.trade.clone();
        let freights = match &trade {
            Some(trade) => trade::freights(trade)?,
            None => Freights::default(),
        };
        let rules = try_regions(|region| Rulebook::new(rules, region))?;
        let scenario = in_kurus(scenario);
        scenario.validate()?;
        let calm = scenario.without_events();
        let society = State::new(&scenario)?;
        // Şirketler pazarlarını tanıyarak başlar: herkesin parası yetseydi diye
        // kurulsalardı ilk yıllarda küçülür, işler kalıcı olarak azalırdı.
        let (_, first) = step(&society, &calm.input(1))?;
        let started = try_regions(|region| {
            let i = region.index();
            let needed = first.wellbeing[i].needs[Need::Food as usize].needed;
            let demand = market::demand(needed, first.income[i].essentials_bps)?;
            start_local(&scenario, &society, region, demand, &rules[i])
        })?;
        let setups = started.each_ref().map(|(setup, _)| setup.clone());
        let locals = started.map(|(_, local)| local);
        Ok(Self {
            calm,
            scenario,
            rules,
            trade,
            freights,
            setups,
            start: World { society, locals },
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
        let openings = try_regions(|region| {
            let i = region.index();
            let (locals, guests) = general_workers(&world.society, region);
            let inputs = (&input.regions[i], &calm.regions[i]);
            let general = add(locals, guests)?;
            self.office(region, month)
                .open(&world.locals[i], inputs, general)
        })?;
        // Hesaplar, şirketin kaydından değil senaryonun maaşından kontrol edilir.
        let other_wages = input.regions.each_ref().map(|r| r.economy.wages[GENERAL]);
        let input = connect(&input, &openings)?;
        let (society, report) = step(&world.society, &input)?;

        let workers = try_regions(|region| count_workers(world, &society, &report, region))?;
        let middles = try_regions(|region| {
            let i = region.index();
            let office = self.office(region, month);
            office.make_food(&openings[i], &workers[i], &report)
        })?;
        let (locals, closings, routes) = self.close(&openings, middles, month)?;
        for region in Region::ALL {
            let i = region.index();
            let payroll = books::Payroll {
                general: workers[i].total,
                other_wage: other_wages[i],
                economy: &input.regions[i].economy,
                labor: society.labor(region),
            };
            let pair = (&world.locals[i], &locals[i]);
            books::check(region, pair, &closings[i], &report, &payroll)?;
        }
        let sellers = world.locals.each_ref().map(|local| &local.raw);
        books::check_trade(&sellers, &closings, &routes, &self.freights, month)?;
        let report = MonthReport {
            society: report,
            food: closings.each_ref().map(|c| c.food.clone()),
            raw: closings.each_ref().map(|c| c.raw.clone()),
            regions: closings.map(|c| c.region),
            routes,
        };
        Ok((World { society, locals }, report))
    }

    /// Bütün siparişler aynı anda, ay başındaki fiyat ve stoklarla karşılanır.
    fn close(
        &self,
        openings: &[Opening; Region::COUNT],
        middles: [Midmonth; Region::COUNT],
        month: u32,
    ) -> Result<Closed, CompanyError> {
        let stalls = std::array::from_fn(|i| stall(&openings[i], &middles[i]));
        let (deals, routes) = trade::settle(&stalls, &self.freights, self.trade.as_ref())?;
        let mut middles = middles.into_iter();
        let closed = try_regions(|region| {
            let i = region.index();
            let middle = (middles.next()).ok_or(CompanyError::Inconsistent("bölge eksik"))?;
            let office = self.office(region, month);
            office.close(&openings[i], middle, &deals[i])
        })?;
        let locals = closed.each_ref().map(|(local, _)| local.clone());
        Ok((locals, closed.map(|(_, closing)| closing), routes))
    }

    fn office(&self, region: Region, month: u32) -> Office<'_> {
        Office {
            region,
            setup: &self.setups[region.index()],
            rules: &self.rules[region.index()],
            month,
        }
    }
}

fn count_workers(
    world: &World,
    society: &State,
    report: &StepReport,
    region: Region,
) -> Result<Workers, CompanyError> {
    let local = &world.locals[region.index()];
    let before = general_workers(&world.society, region);
    let after = general_workers(society, region);
    Workers::new(
        [local.food.staff, local.raw.staff],
        (before.0, after.0),
        (before.1, after.1),
        report.labor[region.index()].hires[GENERAL],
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
