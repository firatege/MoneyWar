//! Toplumu ve şirketleri birlikte ilerletir: 1 adım = 1 ay.

use moneywar_society::{
    History as SocietyHistory, Job, MAX_STEPS, Region, Scenario, SocietyError, State, StepReport,
    run, step,
};
use serde::Serialize;

use crate::{
    Build, CompanyError, CompanyRules, Firm, FirmReport, FirmRules, History, Kind, MonthReport,
    Plant, Purchase, Route, TradeRules, books,
    choose::{self, Decided, Site},
    company::Local,
    firm::{self, Owners, Reports},
    growth,
    holdings::Holdings,
    kinds::Types,
    math::add,
    month::{self, Closing, Midmonth, Office, Opening},
    purchase::{self, Book, Books},
    report::Ties,
    setup::{Rulebook, Setup, connect, in_kurus, start_local},
    staff::Workers,
    trade::{self, Freights},
};

const GENERAL: usize = Job::General as usize;

/// Toplum ve şirketlerin ay sonundaki durumu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct World {
    society: State,
    pub(crate) locals: [Local; Region::COUNT],
    firms: Vec<Firm>,
    /// Bölge başına, tesis sırasıyla (gıda tesisleri, sonra ham madde tesisi)
    /// sahiplik defteri.
    pub(crate) owners: Owners,
}

impl World {
    pub fn society(&self) -> &State {
        &self.society
    }

    /// Firmalar; numarası listedeki sırasıdır.
    pub fn firms(&self) -> &[Firm] {
        &self.firms
    }

    /// Bölgenin bütün tesisleri, tesis sırasıyla (tür numarasıyla artan).
    pub fn facilities(&self, region: Region) -> &[Plant] {
        &self.locals[region.index()].facilities
    }

    /// Bölgenin `kind` türünden tesisi; yoksa `None`.
    pub fn facility(&self, region: Region, kind: Kind) -> Option<&Plant> {
        self.locals[region.index()].of(kind)
    }

    /// Bölgenin bütün tesislerinin sahiplik defterleri, tesis sırasıyla.
    pub fn ledgers(&self, region: Region) -> &[Holdings] {
        &self.owners[region.index()]
    }

    /// Bölgenin `kind` türünden tesisinin sahiplik defteri; yoksa `None`.
    pub fn ledger(&self, region: Region, kind: Kind) -> Option<&Holdings> {
        let at = self.locals[region.index()].position(kind)?;
        self.owners[region.index()].get(at)
    }

    /// Maaş hesabı: hanelere ödenen − bütün işverenlerin borcu.
    pub fn pay_balance(&self, region: Region) -> i64 {
        self.locals[region.index()].pay_balance
    }
}

/// Firma hesabından sonra: bölgeler, firmalar, kayıtları ve tesis sahipleri.
type Settled = ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>, Owners);

/// Firmaların işlerinden sonra: bölgeler, firmalar, kayıtları, sahipler ve işler.
type Dealt = (Settled, Vec<Purchase>, Vec<Build>, Ties);

/// Ay sonundaki bölgeler, kayıtları ve aralarındaki gönderiler.
type Closed = ([Local; Region::COUNT], [Closing; Region::COUNT], Vec<Route>);

/// Kuralları ve senaryosu doğrulanmış simülasyon.
#[derive(Debug, Clone)]
pub struct Simulation {
    /// Kuruş cinsinden; `calm` aynı senaryonun olaysız hâli.
    scenario: Scenario,
    calm: Scenario,
    rules: [Rulebook; Region::COUNT],
    types: Types,
    trade: Option<TradeRules>,
    firms: Option<FirmRules>,
    /// Mal başına (malı üreten türün numarasıyla) taşıma ücretleri; yerel malda
    /// ve ticaret kapalıyken hiçbir yol yoktur.
    freights: Vec<Freights>,
    setups: [Setup; Region::COUNT],
    start: World,
}

impl Simulation {
    /// Kuralları ve senaryoyu doğrular, ilk şirketleri kurar.
    pub fn new(scenario: &Scenario, rules: &CompanyRules) -> Result<Self, CompanyError> {
        rules.validate()?;
        let trade = rules.trade.clone();
        let firm_rules = rules.firms.clone();
        let firms = firm_rules.as_ref().map_or_else(Vec::new, |firms| {
            let start = Firm {
                fund: firms.start_fund,
            };
            vec![start; firms.input_bps.len()]
        });
        let types = Types::new(rules)?;
        let freights = (types.all())
            .map(|t| match (&trade, t.freight) {
                (Some(trade), Some(freight)) => trade::freights(trade, freight),
                _ => Ok(Freights::default()),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let rules = try_regions(|region| Rulebook::new(rules, &types, region))?;
        let scenario = in_kurus(scenario);
        scenario.validate()?;
        let calm = scenario.without_events();
        let society = State::new(&scenario)?;
        // Şirketler pazarlarını tanıyarak başlar: herkesin parası yetseydi diye
        // kurulsalardı ilk yıllarda küçülür, işler kalıcı olarak azalırdı.
        let (_, first) = step(&society, &calm.input(1))?;
        let started = try_regions(|region| {
            let i = region.index();
            start_local(&scenario, &society, region, &first, (&rules[i], &types))
        })?;
        let setups = started.each_ref().map(|(setup, ..)| setup.clone());
        let rules = started.each_ref().map(|(.., book)| book.clone());
        let locals = started.map(|(_, local, _)| local);
        let owners = firm::first_owners(&locals)?;
        let locals = firm::refresh(locals, &owners, firm_rules.as_ref())?;
        firm::check_owned(&locals, &owners, firm_rules.as_ref(), &types)?;
        Ok(Self {
            calm,
            scenario,
            rules,
            types,
            trade,
            firms: firm_rules,
            freights,
            setups,
            start: World {
                society,
                locals,
                firms,
                owners,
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
            let cost = |kind| self.setups[i].outside_cost(&input.regions[i], &self.rules[i], kind);
            (self.types.all())
                .map(|t| cost(t.kind))
                .collect::<Result<Vec<_>, _>>()
        })?;
        let input = connect(&input, &openings)?;
        let (society, report) = step(&world.society, &input)?;

        let workers = try_regions(|region| count_workers(world, &society, &report, region))?;
        let middles = try_regions(|region| {
            let i = region.index();
            let office = self.office(region, month);
            office.serve_households(&openings[i], &workers[i], &report)
        })?;
        let (locals, closings, routes) = self.close(&openings, middles, &world.owners, month)?;
        for region in Region::ALL {
            let i = region.index();
            let payroll = books::Payroll {
                general: workers[i].total,
                other_wage: other_wages[i],
                economy: &input.regions[i].economy,
                labor: society.labor(region),
            };
            let pair = (&world.locals[i], &locals[i]);
            books::check(region, pair, &closings[i], (&report, &payroll), &self.types)?;
        }
        let olds = world.locals.each_ref();
        let trade = (self.freights.as_slice(), &self.types);
        books::check_trade(&olds, &closings, &routes, trade, month)?;
        let reports: firm::Reports = closings.each_ref().map(|c| c.facilities.clone());
        let materials = closings.each_ref().map(|c| c.materials.clone());
        // Biten yapımlar ve kaldırılan seviyeler, firma hesabından önce deftere işlenir.
        let resized = firm::resized(&world.owners, (&reports, &locals))?;
        let (settled, reports) = self.settle((&world.firms, &resized), locals, reports, month)?;
        let kinds = firm::kinds(&settled.0);
        firm::check_ledgers((&world.owners, &settled.3), (&reports, &settled.0), month)?;
        // İş yeri değeri bölgede tektir (gıda ve ham madde tesisinde aynı).
        let sites = std::array::from_fn(|i| Site {
            local: &settled.0[i],
            outside_costs: outside[i].clone(),
            place_value: (reports[i].iter().map(|c| c.place_value))
                .max()
                .unwrap_or(0),
        });
        let ((locals, firms, firm_reports, owners), purchases, builds, ties) =
            self.deal(&settled, &sites, month)?;
        let locals = firm::refresh(locals, &owners, self.firms.as_ref())?;
        firm::check_owned(&locals, &owners, self.firms.as_ref(), &self.types)?;
        let facilities = firm::join_reports(reports, materials, &kinds)?;
        let report = MonthReport {
            society: report,
            facilities,
            firms: firm_reports,
            purchases,
            builds,
            ties,
            regions: closings.map(|c| c.region),
            routes,
        };
        let next = World {
            society,
            locals,
            firms,
            owners,
        };
        Ok((next, report))
    }

    /// Firmaların ayı: kâr payları, dönen yapım paraları ve kurtarılan tesisler.
    /// `before`, geçen ayın firmaları ve bu ayın boyuna uymuş defterlerdir;
    /// `reports`, bütün tesislerin (gıda ve ham madde) kayıtlarıdır.
    fn settle(
        &self,
        (funds, before): (&[Firm], &Owners),
        locals: [Local; Region::COUNT],
        reports: Reports,
        month: u32,
    ) -> Result<(Settled, Reports), CompanyError> {
        let pays = firm::pays(&reports, &firm::kinds(&locals))?;
        let owners = firm::after_takeovers(before, &pays)?;
        let (firms, firm_reports, unpaid) = match &self.firms {
            Some(rules) => firm::settle(funds, &owners, &pays, rules)?,
            None => (
                Vec::new(),
                Vec::new(),
                pays.each_ref().map(|r| vec![0; r.len()]),
            ),
        };
        let rules = self.firms.as_ref();
        firm::check(
            funds,
            &owners,
            (&pays, &unpaid),
            &firm_reports,
            rules,
            month,
        )?;
        let (locals, reports) = firm::retain(locals, reports, &unpaid)?;
        Ok(((locals, firms, firm_reports, owners), reports))
    }

    /// Firmaların bu ayki satın alma ve kurdurma kararları; kural yoksa hiçbir
    /// şey değişmez. Her karar, karar kodundan bağımsız olarak yeniden kurulur.
    fn deal(
        &self,
        (locals, firms, reports, owners): &Settled,
        sites: &[Site; Region::COUNT],
        month: u32,
    ) -> Result<Dealt, CompanyError> {
        let food = &self.rules[0].common;
        let rules = self.firms.as_ref();
        let (Some(firm_rules), Some(deals)) = (rules, rules.and_then(|r| r.deals.as_ref())) else {
            let settled = (
                locals.clone(),
                firms.clone(),
                reports.clone(),
                owners.clone(),
            );
            return Ok((settled, Vec::new(), Vec::new(), Ties::default()));
        };
        let books = self.books(locals)?;
        let kinds = firm::kinds(locals);
        let step = food.capacity_step_bps;
        let purchases = match &firm_rules.purchase {
            Some(buying) => {
                let rules = (firm_rules, deals, buying);
                purchase::offers((firms, owners), (sites, &books), rules, (step, month))?
            }
            None => Vec::new(),
        };
        let building = (firm_rules, deals, food.build_months);
        let builds = growth::offers((firms, owners), sites, building)?;
        let neighbors = self.trade.as_ref().map_or(&[][..], |t| &t.neighbors);
        let offered = (&purchases[..], &builds[..]);
        let draw = (firm_rules.tie_seed, month);
        let decided = choose::decide((firms, reports), (owners, &kinds), offered, neighbors, draw)?;
        let Decided {
            firms: funds,
            reports: books_after,
            bought,
            builds: built,
            ties,
        } = decided;
        let deals_of = (bought.as_slice(), built.as_slice());
        choose::check((firms, &funds), (reports, &books_after), deals_of, month)?;
        let after = purchase::apply(owners, &bought)?;
        if let Some(buying) = &firm_rules.purchase {
            let rules = ((firm_rules, deals, buying), step);
            purchase::check(
                (owners, &after),
                (sites, &books),
                (firms, &bought),
                rules,
                month,
            )?;
        } else if !bought.is_empty() {
            return Err(CompanyError::Inconsistent("satın alma kuralı yok"));
        }
        let given = growth::grants(owners, &built);
        let locals = firm::give(locals.clone(), &given)?;
        let placed = locals
            .each_ref()
            .map(|l| l.facilities().map(|p| p.company.grant).collect());
        growth::check(
            owners,
            (sites, &placed),
            (firms, &built),
            (building, step),
            month,
        )?;
        Ok(((locals, funds, books_after, after), bought, built, ties))
    }

    /// Defter değerinin birim değerleri, tesis sırasıyla; hesap kontrolüyle aynı
    /// bölge sabitleri. Ham madde tesisinin malı ham maddedir, elinde ham madde
    /// stoğu yoktur.
    fn books(&self, locals: &[Local; Region::COUNT]) -> Result<Books, CompanyError> {
        try_regions(|region| {
            let setup = &self.setups[region.index()];
            (locals[region.index()].facilities())
                .map(|plant| {
                    let values = setup.values(plant.kind)?;
                    // Girdi başına, malın değeriyle; girdisiz türde boş.
                    let materials = (self.types.get(plant.kind)?.inputs.iter())
                        .map(|input| setup.material_value(input.good))
                        .collect::<Result<_, _>>()?;
                    Ok(Book {
                        stock: values.stock,
                        materials,
                        place: values.place,
                    })
                })
                .collect()
        })
    }

    /// Mal zinciri boyunca ticaret (`month::trade`; her mal ay başındaki fiyat
    /// ve stoklarla, aynı anda), sonra bütün tesislerin ay sonu.
    fn close(
        &self,
        openings: &[Opening; Region::COUNT],
        middles: [Midmonth; Region::COUNT],
        owners: &Owners,
        month: u32,
    ) -> Result<Closed, CompanyError> {
        let offices = Region::ALL.map(|region| self.office(region, month));
        let trade = (self.freights.as_slice(), self.trade.as_ref());
        let (middles, traded) = month::trade(&offices, openings, middles, trade)?;
        let mut middles = middles.into_iter();
        let closed = try_regions(|region| {
            let i = region.index();
            let middle = (middles.next()).ok_or(CompanyError::Inconsistent("bölge eksik"))?;
            offices[i].close(&openings[i], middle, &traded.deals[i], &owners[i])
        })?;
        let locals = closed.each_ref().map(|(local, _)| local.clone());
        Ok((locals, closed.map(|(_, closing)| closing), traded.routes))
    }

    fn office(&self, region: Region, month: u32) -> Office<'_> {
        Office {
            region,
            types: &self.types,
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

    /// Ayın kaydı tek tesis listesidir: her bölgede dünyanın tesisleri, aynı
    /// sırayla ve türleriyle; pazar yalnız haneye satan malındır; dış satış ve
    /// firmanın seviyeleri tür başınadır.
    #[test]
    fn the_month_report_lists_every_facility_by_kind() {
        let json = include_str!("../../moneywar-society/scenarios/together.json");
        let rules = CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        let scenario = Scenario::from_json(json).unwrap();
        let history = Simulation::new(&scenario, &rules).unwrap().run(60).unwrap();
        let (mut sent, mut raw_held) = (0, false);
        for (m, report) in history.reports().iter().enumerate() {
            let world = &history.worlds()[m + 1];
            for region in Region::ALL {
                let i = region.index();
                let kinds: Vec<Kind> = report.facilities[i].iter().map(|f| f.kind).collect();
                let held: Vec<Kind> = world.facilities(region).iter().map(|p| p.kind).collect();
                assert_eq!((kinds.clone(), held), (vec![Kind::FOOD, Kind::RAW], kinds));
                let goods: Vec<Kind> = report.regions[i].markets.iter().map(|m| m.good).collect();
                assert_eq!(goods, vec![Kind::FOOD]);
                let exported = &report.regions[i].exported;
                assert_eq!((exported.len(), exported[0]), (2, 0));
                sent += exported[1];
            }
            for firm in &report.firms {
                assert_eq!(firm.type_levels.len(), 2);
                assert_eq!(firm.levels, firm.type_levels.iter().sum::<u32>());
                raw_held |= firm.type_levels[1] > 0;
            }
        }
        let routes: u64 = (history.reports().iter())
            .flat_map(|r| &r.routes)
            .map(|r| r.units)
            .sum();
        assert!(raw_held && sent > 0);
        assert_eq!(sent, routes);
    }

    /// Geçiş kesri bir sonraki ayda kullanılır; küçük bölgede de geçen olur.
    #[test]
    fn the_rest_of_a_move_is_kept_for_next_month() {
        let json = include_str!("../../moneywar-society/scenarios/aging.json");
        let rules = CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        let scenario = Scenario::from_json(json).unwrap();
        let history = Simulation::new(&scenario, &rules)
            .unwrap()
            .run(300)
            .unwrap();
        let carries: Vec<u64> = (history.worlds().iter())
            .map(|w| w.facilities(Region::Ege)[0].company.move_carry)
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
        let rules = CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        let history = Simulation::new(&scenario, &rules).unwrap().run(30).unwrap();

        let worlds = history.worlds();
        let streaks = |month: usize| {
            worlds[month].facilities(Region::Ege)[0]
                .company
                .streaks
                .loss
        };
        let mut longest = 0;
        for (i, report) in history.reports().iter().enumerate() {
            let is_loss = report.facilities[Region::Ege.index()][0].company.profit < 0;
            let expected = if is_loss { streaks(i) + 1 } else { 0 };
            assert_eq!(streaks(i + 1), expected, "ay {}", i + 1);
            longest = longest.max(expected);
        }
        assert!(longest >= 3);
        assert_eq!(streaks(30), 0);
    }
}
