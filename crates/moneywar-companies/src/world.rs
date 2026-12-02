//! Toplumu ve şirketleri birlikte ilerletir: 1 adım = 1 ay.

use moneywar_society::{
    History as SocietyHistory, Job, MAX_STEPS, Need, Region, Scenario, SocietyError, State,
    StepReport, run, step,
};
use serde::Serialize;

use crate::{
    Company, CompanyError, Entry, EntryReport, Firm, FirmReport, FirmRules, FoodRules, History,
    MonthReport, Plant, PlantReport, Route, TradeRules, books,
    company::Local,
    entry::{self, Decided, Site},
    exit,
    firm::{self, Owners},
    market,
    math::add,
    month::{Closing, Midmonth, Office, Opening, stall},
    purchase::{self, Book, Sides},
    sale::{self, Vacancy},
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
    firms: Vec<Firm>,
    /// Bölge başına, tesis sırasıyla sahibi olan firma.
    owners: Owners,
    /// Yapımı süren yeni tesisler.
    entries: Vec<Entry>,
    /// Kapanan tesislerin satılık iş yerleri; bölge başına en çok bir havuz.
    for_sale: Vec<Vacancy>,
}

impl World {
    pub fn society(&self) -> &State {
        &self.society
    }

    /// Firmalar; numarası listedeki sırasıdır.
    pub fn firms(&self) -> &[Firm] {
        &self.firms
    }

    /// Bölgedeki tesislerin sahibi olan firmalar; `None`, bağımsız sahip.
    pub fn owners(&self, region: Region) -> &[Option<usize>] {
        &self.owners[region.index()]
    }

    /// Firmaların başka bölgelerde yapımı süren tesisleri.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Kapanan tesislerin hâlâ satılık iş yerleri.
    pub fn for_sale(&self) -> &[Vacancy] {
        &self.for_sale
    }

    /// Gıda tesisleri.
    pub fn plants(&self, region: Region) -> &[Plant] {
        &self.locals[region.index()].plants
    }

    pub fn raw_company(&self, region: Region) -> &Company {
        &self.locals[region.index()].raw
    }

    /// Dükkânda kalan gıda.
    pub fn shop(&self, region: Region) -> u64 {
        self.locals[region.index()].shop
    }

    /// Fiyat hesabı: hanelerin ödediği − tesislere ödenen.
    pub fn price_balance(&self, region: Region) -> i64 {
        self.locals[region.index()].price_balance
    }

    /// Maaş hesabı: hanelere ödenen − bütün işverenlerin borcu.
    pub fn pay_balance(&self, region: Region) -> i64 {
        self.locals[region.index()].pay_balance
    }
}

/// Firma hesabından sonra: bölgeler, firmalar, kayıtları ve tesis sahipleri.
type Settled = ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>, Owners);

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
    firms: Option<FirmRules>,
    freights: Freights,
    setups: [Setup; Region::COUNT],
    start: World,
}

impl Simulation {
    /// Kuralları ve senaryoyu doğrular, ilk şirketleri kurar.
    pub fn new(scenario: &Scenario, rules: &FoodRules) -> Result<Self, CompanyError> {
        rules.validate()?;
        let trade = rules.trade.clone();
        let firm_rules = rules.firms.clone();
        let owners = firm::first_owners(firm_rules.as_ref(), rules.market.plants.len());
        let firms = firm_rules.as_ref().map_or_else(Vec::new, |firms| {
            let start = Firm {
                fund: firms.start_fund,
            };
            vec![start; firms.input_bps.len()]
        });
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
        let locals = firm::mark_owned(locals, &owners, firm_rules.as_ref())?;
        Ok(Self {
            calm,
            scenario,
            rules,
            trade,
            firms: firm_rules,
            freights,
            setups,
            start: World {
                society,
                locals,
                firms,
                owners,
                entries: Vec::new(),
                for_sale: Vec::new(),
            },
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
        let outside = try_regions(|region| {
            let i = region.index();
            self.setups[i].outside_cost(&input.regions[i], &self.rules[i])
        })?;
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
        let plants = closings.each_ref().map(|c| c.plants.clone());
        let settled = self.settle(world, locals, &plants, month)?;
        let ((locals, firms, firm_reports, owners), closed) = self.shut(settled, &plants, month)?;
        let pools = sale::after_closures(&world.for_sale, &closed, self.sale_months());
        let (waiting, opened) = entry::advance(&world.entries);
        let (locals, owners) = entry::open(locals, &owners, &opened)?;
        let sites = std::array::from_fn(|i| Site {
            local: &locals[i],
            demand: closings[i].region.market.demand,
            wage: (plants[i].iter().map(|p| p.company.wage))
                .max()
                .unwrap_or(other_wages[i]),
            outside_cost: outside[i],
            place_value: (plants[i].iter().map(|p| p.company.place_value))
                .max()
                .unwrap_or(0),
            idle: society.labor(Region::ALL[i]).unemployed_total(),
            sale: sale::in_region(&pools, i),
        });
        let funds = firms.clone();
        let entered = self.enter(&waiting, (firms, firm_reports), &owners, &sites, month)?;
        let sides = Sides {
            locals: &locals,
            owners: &owners,
        };
        let handed = self.buy(sides, (&funds, &waiting), &entered, &sites, month)?;
        let (locals, owners) = handed.unwrap_or((locals, owners));
        let for_sale = sale::after_entries(&pools, &entered.started)?;
        let entries = EntryReport {
            started: entered.started.clone(),
            opened,
            ties: entered.ties,
            to_outside: entered.to_outside,
        };
        let building = waiting.into_iter().chain(entered.started).collect();
        let firms = entered.firms;
        let report = MonthReport {
            society: report,
            plants,
            entries,
            purchases: entered.bought,
            closed,
            firms: entered.reports,
            raw: closings.each_ref().map(|c| c.raw.clone()),
            regions: closings.map(|c| c.region),
            routes,
        };
        let next = World {
            society,
            locals,
            firms,
            owners,
            entries: building,
            for_sale,
        };
        Ok((next, report))
    }

    /// Batan tesisleri kapatır; firmanın kapanan tesisinin kasası firmasına döner.
    fn shut(
        &self,
        (locals, firms, reports, owners): Settled,
        plants: &[Vec<PlantReport>; Region::COUNT],
        month: u32,
    ) -> Result<(Settled, Vec<exit::Closed>), CompanyError> {
        let foods = self.rules.each_ref().map(|r| &r.food);
        let paid = plants
            .each_ref()
            .map(|all| all.iter().map(|p| p.company.wage).collect());
        let (locals, owners, closed) = exit::close(locals, &owners, &paid, &foods)?;
        let (funds, books) = exit::credit(&firms, &reports, &closed)?;
        exit::check((&firms, &funds), &books, &closed, month)?;
        Ok(((locals, funds, books, owners), closed))
    }

    /// Kapanan tesisin yerlerinin satılık kaldığı ay; giriş kuralı yoksa sıfır.
    fn sale_months(&self) -> u32 {
        (self.firms.as_ref())
            .and_then(|firms| firms.entry.as_ref())
            .map_or(0, |entry| entry.sale_months)
    }

    /// Firmaların ayı: kâr payları, büyüme payları ve el değiştiren tesisler.
    fn settle(
        &self,
        world: &World,
        locals: [Local; Region::COUNT],
        plants: &[Vec<PlantReport>; Region::COUNT],
        month: u32,
    ) -> Result<Settled, CompanyError> {
        let requests = try_regions(|region| {
            let (local, rules) = (&locals[region.index()], &self.rules[region.index()].food);
            firm::requests(local, &plants[region.index()], month, rules)
        })?;
        let pays = firm::pays(plants, &requests)?;
        let owners = firm::after_takeovers(&world.owners, &pays)?;
        firm::check_owned(&locals, &owners)?;
        let (firms, firm_reports, grants) = match &self.firms {
            Some(rules) => firm::settle(&world.firms, (&world.owners, &owners), &pays, rules)?,
            None => (
                Vec::new(),
                Vec::new(),
                requests.each_ref().map(|r| vec![None; r.len()]),
            ),
        };
        let locals = firm::give(locals, &grants)?;
        let given = locals
            .each_ref()
            .map(|l| l.plants.iter().map(|p| p.company.grant).collect());
        let sides = (&world.owners, &owners);
        let rules = self.firms.as_ref();
        firm::check(
            &world.firms,
            sides,
            (&pays, &given),
            &firm_reports,
            rules,
            month,
        )?;
        Ok((locals, firms, firm_reports, owners))
    }

    /// Firmaların bu ayki giriş kararları; giriş kuralı yoksa hiçbir şey değişmez.
    fn enter(
        &self,
        building: &[Entry],
        (firms, reports): (Vec<Firm>, Vec<FirmReport>),
        owners: &Owners,
        sites: &[Site; Region::COUNT],
        month: u32,
    ) -> Result<Decided, CompanyError> {
        let rules = self.firms.as_ref();
        let (Some(firm_rules), Some(rules)) = (rules, rules.and_then(|r| r.entry.as_ref())) else {
            return Ok(Decided {
                firms,
                reports,
                started: Vec::new(),
                bought: Vec::new(),
                ties: 0,
                to_outside: 0,
            });
        };
        let purchases = match &firm_rules.purchase {
            Some(buying) => purchase::offers(
                (&firms, building),
                owners,
                (sites, &self.books()),
                (firm_rules, rules, buying),
                month,
            )?,
            None => Vec::new(),
        };
        let neighbors = self.trade.as_ref().map_or(&[][..], |t| &t.neighbors);
        let foods = self.rules.each_ref().map(|r| &r.food);
        let decided = entry::decide(
            (&firms, &reports),
            owners,
            (building, &purchases),
            sites,
            (&foods, firm_rules, rules),
            neighbors,
        )?;
        let chosen = (
            building,
            decided.started.as_slice(),
            decided.bought.as_slice(),
        );
        let funds = (firms.as_slice(), decided.firms.as_slice());
        entry::check(
            funds,
            (&decided.reports, decided.to_outside),
            owners,
            chosen,
            (sites, rules),
            month,
        )?;
        Ok(decided)
    }

    /// Satın alınan tesisler alıcılarına geçer; satın alma yoksa `None`. Devir,
    /// karar kodundan bağımsız olarak yeniden kurulur (`purchase::check`).
    fn buy(
        &self,
        before: Sides,
        (funds, building): (&[Firm], &[Entry]),
        decided: &Decided,
        sites: &[Site; Region::COUNT],
        month: u32,
    ) -> Result<Option<([Local; Region::COUNT], Owners)>, CompanyError> {
        let bought = decided.bought.as_slice();
        let firms = self.firms.as_ref();
        let entry = firms.and_then(|f| f.entry.as_ref());
        let buying = firms.and_then(|f| f.purchase.as_ref());
        let (Some(firms), Some(entry), Some(buying)) = (firms, entry, buying) else {
            return if bought.is_empty() {
                Ok(None)
            } else {
                Err(CompanyError::Inconsistent("satın alma kuralı yok"))
            };
        };
        if bought.is_empty() {
            return Ok(None);
        }
        let (locals, owners) =
            purchase::apply(before.locals.clone(), before.owners, bought, firms)?;
        let after = Sides {
            locals: &locals,
            owners: &owners,
        };
        purchase::check(
            (before, after),
            (funds, building, &decided.started),
            bought,
            (sites, &self.books()),
            ((firms, entry, buying), month),
        )?;
        Ok(Some((locals, owners)))
    }

    /// Defter değerinin birim değerleri; hesap kontrolüyle aynı bölge sabitleri.
    fn books(&self) -> [Book; Region::COUNT] {
        self.setups.each_ref().map(|setup| Book {
            stock: setup.food.stock,
            material: setup.material_value,
            place: setup.food.place,
        })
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
        &local.staff(),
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
pub(crate) fn try_regions<T>(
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
            .map(|w| w.plants(Region::Ege)[0].company.move_carry)
            .collect();
        assert!(carries.iter().any(|carry| *carry > 0));
        assert!(carries.iter().all(|carry| *carry < 100_000_000));
    }

    /// Dünyayı ilerletir; `is_stopped` olan aylarda ilk tesisin ham maddesi
    /// maliyetine geri verilir, yani üretemez.
    fn play_with_stop(
        months: u32,
        change: impl Fn(&mut FoodRules),
        is_stopped: impl Fn(u32) -> bool,
    ) -> Vec<(World, MonthReport)> {
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
        let plant = crate::PlantRules {
            size_bps: 5_000,
            customers_bps: 5_000,
            input_bps: 10_000,
        };
        let mut rules = FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        rules.market.plants = vec![plant; 2];
        // Bu testler iki tesisli, eşit firmalı dünyayı ölçer.
        if let Some(firms) = rules.firms.as_mut() {
            (firms.shift, firms.start_fund) = (Some(1), 0);
            firms.input_bps = vec![10_000; 7];
            (firms.entry, firms.purchase) = (None, None);
        }
        (rules.core_crew, rules.closes_broke) = (0, false);
        change(&mut rules);
        let game = Simulation::new(&Scenario::from_json(json).unwrap(), &rules).unwrap();
        let mut world = game.start();
        (1..=months)
            .map(|month| {
                let plant = &mut world.locals[Region::Ege.index()].plants[0];
                if is_stopped(month) {
                    plant.company.cash += plant.materials.stock * plant.materials.cost;
                    plant.materials.stock = 0;
                }
                let (next, report) = game.step(&world).unwrap();
                world = next;
                (world.clone(), report)
            })
            .collect()
    }

    /// D0: bağımsız sahibin devraldığı tesis firmasından çıkar; firma diğer
    /// tesisiyle sürer, kasası her ay `kalan − fazlası` kadar değişir.
    #[test]
    fn a_taken_over_plant_leaves_its_firm() {
        let history = play_with_stop(126, |_| (), |month| (61..=66).contains(&month));
        let i = Region::Ege.index();
        let taken = (1..)
            .zip(&history)
            .find(|(_, (_, report))| report.plants[i][0].company.injection > 0)
            .map(|(month, _)| month)
            .expect("duran tesis el değiştirir");
        let firm = history[0].0.owners(Region::Ege)[0].unwrap();
        for (month, (world, report)) in (1..).zip(&history) {
            let owner = world.owners(Region::Ege)[0];
            assert_eq!(owner.is_none(), month >= taken, "ay {month}");
            let plants = if month >= taken { 1 } else { 2 };
            assert_eq!(report.firms[firm].plants, plants, "ay {month}");
        }
        let funds = history.iter().map(|(world, _)| world.firms()[firm].fund);
        let changes = funds.clone().zip(funds.skip(1)).zip(&history[1..]);
        for ((a, b), (_, report)) in changes {
            let f = &report.firms[firm];
            assert_eq!(a + f.kept, b + f.excess);
        }
        assert!(history[history.len() - 1].0.firms()[firm].fund > 0);
    }

    /// Sınır 46: duran tesisin müşterileri diğerine geçer. Diğeri stoğu yettikçe
    /// satar; üretim dönünce müşterilerin payı 60 ay içinde %40–60'a döner.
    #[test]
    fn customers_come_back_after_a_plant_stops_for_six_months() {
        const STOP: std::ops::RangeInclusive<u32> = 61..=66;
        let history = play_with_stop(126, |_| (), |month| STOP.contains(&month));
        let i = Region::Ege.index();
        let share = |month: usize| {
            let plants = &history[month - 1].1.plants[i];
            plants[0].points * 100 / (plants[0].points + plants[1].points)
        };
        let mut sold_out = 0;
        for (month, (_, report)) in (1..).zip(&history) {
            let (market, plants) = (&report.regions[i].market, &report.plants[i]);
            if STOP.contains(&month) {
                assert_eq!(plants[0].company.produced, 0, "ay {month}");
            }
            if market.sold < market.demand {
                sold_out += 1;
                let other = &plants[1].company;
                assert_eq!(other.sold, other.opening_stock, "ay {month}");
            }
            let balance = market.balance.unsigned_abs();
            assert!(balance * 20 <= market.paid, "ay {month}: {balance}");
        }
        // Duran tesis toparlanırken batabilir; ama aynı tesis iki kez batmaz.
        for plant in 0..2 {
            let reports = history.iter().map(|(_, r)| &r.plants[i][plant].company);
            assert!(reports.filter(|c| c.injection > 0).count() <= 1, "{plant}");
        }
        let lowest = (61..=126).map(share).min().unwrap();
        assert!(sold_out > 0 && lowest < 35, "{sold_out} {lowest}");
        assert!((40..=60).contains(&share(126)), "{}", share(126));
    }

    /// Sınır 48: ayarlar yarıya inse de iki katına çıksa da duran tesis müşteri
    /// kaybeder, sonra geri kazanır. Stok bitince geçiş gerçekten işe yarar.
    #[test]
    fn customers_leave_and_return_for_all_market_settings() {
        type Change = fn(&mut FoodRules);
        let shares = |change: Change| {
            let history = play_with_stop(126, change, |month| (61..=66).contains(&month));
            let share = |month: usize| {
                let plants = &history[month - 1].1.plants[Region::Ege.index()];
                plants[0].points / ((plants[0].points + plants[1].points) / 10_000)
            };
            let lowest = (61..=126).map(share).min().unwrap();
            assert!(lowest < 5_000 && share(126) > lowest, "{lowest}");
            lowest
        };
        shares(|r| r.market.choose_bps = 100);
        shares(|r| r.market.choose_bps = 400);
        shares(|r| r.market.price_power = 4);
        shares(|r| r.market.price_power = 16);
        let (slow, fast) = (
            shares(|r| r.market.short_bps = 500),
            shares(|r| r.market.short_bps = 2_000),
        );
        assert!(fast < slow, "{fast} {slow}");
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
        let streaks = |month: usize| worlds[month].plants(Region::Ege)[0].company.streaks.loss;
        let mut longest = 0;
        for (i, report) in history.reports().iter().enumerate() {
            let is_loss = report.plants[Region::Ege.index()][0].company.profit < 0;
            let expected = if is_loss { streaks(i) + 1 } else { 0 };
            assert_eq!(streaks(i + 1), expected, "ay {}", i + 1);
            longest = longest.max(expected);
        }
        assert!(longest >= 3);
        assert_eq!(streaks(30), 0);
    }
}
