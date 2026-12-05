//! Toplumu ve şirketleri birlikte ilerletir: 1 adım = 1 ay.

use moneywar_society::{
    History as SocietyHistory, Job, MAX_STEPS, MonthInput, Region, Scenario, SocietyError, State,
    StepReport, run, step,
};
use serde::Serialize;

use crate::{
    Build, CompanyError, CompanyReport, CompanyRules, Direction, Firm, FirmReport, FirmRules,
    ForeignReport, ForeignRoute, GateReport, History, Kind, MonthReport, Plant, PriceReport,
    Purchase, QuoteReport, ResourceRules, Route, TradeRules, books, capital,
    choose::{self, Decided, Site},
    company::Local,
    firm::{self, Owners, Reports},
    foreign::{Foreign, Offer, Quote, Side},
    found, growth,
    holdings::Holdings,
    kinds::Types,
    math::add,
    month::{self, Closing, Midmonth, Office, Opening},
    pricing,
    purchase::{self, Book, Books, Selling},
    report::{RegionReport, Ties},
    rules::REGION_KEYS,
    setup::{
        Rulebook, Setup, connect, country_prices, export_demands, in_kurus, start_demands,
        start_extra_of, start_local, start_prices,
    },
    skills::SkillMarket,
    staff::Workers,
    stake::Shortfall,
    state::{self, Candidate, Government, Orders, Policy, Schools, Seen, Seller, StateReport},
    trade::{self, Freights, Premium},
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
    /// Devletin hazinesi: gümrük ve kâr payı vergisiyle birikir.
    #[serde(skip_serializing_if = "is_zero")]
    pub(crate) treasury: u64,
    /// Güncel ithalat gümrükleri ve gümrük incelemesinin süren dönemi.
    #[serde(skip)]
    pub(crate) policy: Policy,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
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

    /// Devletin hazinesi (kuruş): birikmiş gümrük ve vergi.
    pub fn treasury(&self) -> u64 {
        self.treasury
    }

    /// `good` malının bu ayki ithalat gümrüğü (bps); dış ticaret yoksa `None`.
    pub fn import_tariff(&self, good: Kind) -> Option<u32> {
        self.policy.tariffs.get(good.index()).copied()
    }
}

/// Firma hesabından sonra: bölgeler, firmalar, kayıtları ve tesis sahipleri.
type Settled = ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>, Owners);

/// Firmaların işlerinden sonra: bölgeler, firmalar, kayıtları, sahipler ve işler
/// (büyüme kurdurmaları ve kapalı tesis kuruluşları ayrı).
type Dealt = (Settled, Vec<Purchase>, (Vec<Build>, Vec<Build>), Ties);

/// Ayın sonu, kamu tesisi hesabı için: bölgeler, defterler, kayıtlar; satılık
/// tesisler ve satın almalar.
type Ended<'a> = (
    (&'a [Local; Region::COUNT], &'a Owners, &'a Reports),
    (Vec<(usize, usize)>, &'a [Purchase]),
);

/// Ay sonundaki bölgeler, kayıtları, aralarındaki ve dış gönderiler.
type Closed = (
    [Local; Region::COUNT],
    [Closing; Region::COUNT],
    (
        (Vec<Route>, Vec<ForeignRoute>, Vec<(Kind, u64)>),
        Vec<PriceReport>,
    ),
);

/// Sermaye çağrısından sonra: bölgeler, firmalar, firma kayıtları ve tesis kayıtları.
type CalledCapital = (
    ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>),
    Reports,
);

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
    /// Dış ticaret; kural ya da pazar yoksa `None`.
    foreign: Option<Foreign>,
    /// Devletin kuralları (vergi, gümrük).
    government: Government,
    start: World,
}

impl Simulation {
    /// Kuralları ve senaryoyu doğrular, ilk şirketleri kurar.
    pub fn new(scenario: &Scenario, rules: &CompanyRules) -> Result<Self, CompanyError> {
        rules.validate()?;
        let source = rules;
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
        // Kalibrasyonun ülke dayanağı: her bölgenin başlangıç fiyatları önce.
        // Bölgede olmayan girdi ülke dayanağıyla fiyatlanır; dayanak da fiyatlardan
        // çıktığı için turlar dayanak değişmeyene kadar sürer (en çok tür sayısı
        // kadar: her tur zincirde en az bir katman ilerler).
        let steps: Vec<Option<u64>> = (types.all())
            .map(|t| trade.as_ref().and(t.freight))
            .collect();
        // Üreticiler önce verim oranında boyutlanır; başlangıç fiyatları bilinince
        // olmayan bölgenin talebi ticaretin alacağı (varışı en ucuz) üreticiye
        // yazılır ve fiyatlar yeniden kurulur. Bütün türler her yerdeyse ikisi de
        // sıfırdır, ikinci tur yapılmaz.
        // Ülkede hiç olmayan malın dayanağı dış pazardaki en ucuz varıştır.
        let foreign = foreign_setup(source, (&scenario, &society, &first), &types, &steps)?;
        let landed = (types.all())
            .map(|t| {
                foreign
                    .as_ref()
                    .map_or(Ok(None), |f| f.start_landed(t.kind))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let start = |exports: &[Vec<u64>; Region::COUNT]| {
            settle_refs(
                &scenario,
                &society,
                &first,
                (&rules, &types),
                (exports, &steps, &landed),
            )
        };
        let extra = start_extra_of(&scenario, &rules[0]);
        let first_exports = export_demands(&types, (&first, extra), None)?;
        let (first_refs, prices) = start(&first_exports)?;
        let exports = export_demands(&types, (&first, extra), Some((&prices, &freights)))?;
        let basic_exports = match extra {
            Some(_) => export_demands(&types, (&first, None), Some((&prices, &freights)))?,
            None => exports.clone(),
        };
        let refs = if exports == first_exports {
            first_refs
        } else {
            start(&exports)?.0
        };
        let started = try_regions(|region| {
            let i = region.index();
            start_local(
                &scenario,
                &society,
                region,
                &first,
                (&rules[i], &types),
                (&refs, (&exports[i], &basic_exports[i])),
            )
        })?;
        let setups = started.each_ref().map(|(setup, ..)| setup.clone());
        let rules = started.each_ref().map(|(.., book)| book.clone());
        let locals = started.map(|(_, local, _)| local);
        let owners = firm::first_owners(&locals)?;
        let locals = firm::refresh(locals, &owners, firm_rules.as_ref())?;
        firm::check_owned(&locals, &owners, firm_rules.as_ref(), &types)?;
        let government = Government::new(source, foreign.as_ref())?;
        let policy = government.start();
        Ok(Self {
            calm,
            scenario,
            rules,
            types,
            trade,
            firms: firm_rules,
            freights,
            setups,
            foreign,
            government,
            start: World {
                society,
                locals,
                firms,
                owners,
                treasury: 0,
                policy,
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
        let month = (world.society.month().checked_add(1)).ok_or(SocietyError::MonthOverflow)?;
        let (input, calm) = (self.scenario.input(month), self.calm.input(month));
        // Hesaplar, şirketin kaydından değil senaryonun maaşından kontrol edilir.
        let other_wages = input.regions.each_ref().map(|r| r.economy.wages[GENERAL]);
        let (schools, quotes, orders, backed) = self.plan(world, (&input, &other_wages), month)?;
        let dues = schools.dues()?;
        let openings = try_regions(|region| {
            let i = region.index();
            let (locals, guests) = general_workers(&world.society, region);
            let inputs = (&input.regions[i], &calm.regions[i]);
            let general = add(locals, guests)?;
            self.office(region, month)
                .open(&world.locals[i], inputs, (general, dues[i]))
        })?;
        let outside = try_regions(|region| {
            let i = region.index();
            let cost = |kind| self.setups[i].outside_cost(&input.regions[i], &self.rules[i], kind);
            (self.types.all())
                .map(|t| cost(t.kind))
                .collect::<Result<Vec<_>, _>>()
        })?;
        let input = state::educate(connect(&input, &openings)?, &schools.reports);
        let input = state::open_schools(input, &schools.reports);
        let (society, report) = step(&world.society, &input)?;
        let workers = try_regions(|region| count_workers(world, &society, &report, region))?;
        let skilled = Region::ALL.map(|region| SkillMarket::new(&society, &input, region));
        let staff = (&workers, &skilled);
        let middles = self.serve(&openings, staff, (&report, orders.as_ref()), month)?;
        let offers = self.offers(&quotes, (&world.policy.tariffs, &backed.1), month);
        let trading = (&world.owners, (offers.as_slice(), orders.as_ref()));
        let (locals, closings, ((routes, foreign, needs), prices)) =
            self.close(&openings, middles, trading, month)?;
        let paid = (&workers, &other_wages, &input);
        self.check_books(world, (&locals, &closings), (&society, &report), paid)?;
        crate::skills::check_all(&closings, &skilled)?;
        let olds = world.locals.each_ref();
        let (landed, (seen, short)) = self.watch((&olds, &closings), &offers)?;
        let priced = (quotes.as_slice(), world.policy.tariffs.as_slice());
        let abroad = self.check_abroad((&olds, &closings), (&routes, foreign), priced, world)?;
        let reports: firm::Reports = closings.each_ref().map(|c| c.facilities.clone());
        let materials = closings.each_ref().map(|c| c.materials.clone());
        // Biten yapımlar ve kaldırılan seviyeler, firma hesabından önce deftere işlenir.
        let resized = firm::resized(&world.owners, (&reports, &locals))?;
        let paying = firm::paying_ledgers(&world.owners, &resized, &reports)?;
        let (settled, reports) =
            self.settle((&world.firms, &paying, &resized), locals, reports, month)?;
        let kinds = firm::kinds(&settled.0);
        firm::check_ledgers((&world.owners, &settled.3), (&reports, &settled.0), month)?;
        let sites =
            std::array::from_fn(|i| site(&settled.0[i], &outside[i], &reports[i], &closings[i]));
        let areas = std::array::from_fn(|i| found::Area {
            local: &settled.0[i],
            reports: &reports[i],
            rules: &self.rules[i],
            wage: other_wages[i],
            place_value: sites[i].place_value,
            outside_costs: &sites[i].outside_costs,
        });
        let seens = found::seens(&areas, &self.types, (&self.freights, &landed))?;
        let prospects = found::prospects(&areas, &seens, &self.types)?;
        let selling = self.government.selling(&world.policy, &world.owners, month);
        let ((locals, firms, firm_reports, owners), purchases, (builds, taken), ties) =
            self.deal(&settled, (&sites, &prospects, &selling), month)?;
        let (locals, refounds) =
            self.refound(locals, (&prospects, &seens), (&taken, &settled.1), month)?;
        let locals = self.refresh(locals, &owners)?;
        let now = (
            (&locals, &owners, &reports),
            (selling, purchases.as_slice()),
        );
        let public = self.public_month(world, (&society, abroad.as_ref()), now, &sites)?;
        let books = (&report, &reports, firm_reports.as_slice());
        let spent = (&schools, &closings.each_ref().map(homes));
        let exports = (abroad.as_ref(), (&backed, needs.as_slice(), short));
        let public = (public, bought(orders, &closings)?);
        let (state, policy) = self.govern(world, books, exports, (&seen, spent, month), public)?;
        let locals = state::public::give(locals, state.public.as_ref().and_then(|p| p.build))?;
        let facilities = firm::join_reports(reports, materials, &kinds)?;
        let foreign = abroad.map(|a| a.with_treasury(state.closing));
        let report = MonthReport {
            society: report,
            facilities,
            firms: firm_reports,
            purchases,
            builds,
            refounds,
            ties,
            regions: closings.map(|c| c.region),
            routes,
            prices,
            foreign,
            state,
        };
        let next = World {
            society,
            locals,
            firms,
            owners,
            treasury: report.state.closing,
            policy,
        };
        Ok((next, report))
    }

    /// Bölgelerin hanelere satışı, maaşı ve üretimi (`Office::serve_households`):
    /// genel işçiler ve nitelikli iş pazarı toplum adımından sonra.
    fn serve(
        &self,
        openings: &[Opening; Region::COUNT],
        (workers, skilled): (&[Workers; Region::COUNT], &[SkillMarket; Region::COUNT]),
        sold: (&StepReport, Option<&Orders>),
        month: u32,
    ) -> Result<[Midmonth; Region::COUNT], CompanyError> {
        try_regions(|region| {
            let i = region.index();
            let staff = (&workers[i], &skilled[i]);
            (self.office(region, month)).serve_households(&openings[i], staff, sold)
        })
    }

    /// Tesislerin dış girdi bedelleri ay sonu defterlerine uyar; defter ve
    /// kapasite denetlenir (`firm::check_owned`).
    fn refresh(
        &self,
        locals: [Local; Region::COUNT],
        owners: &Owners,
    ) -> Result<[Local; Region::COUNT], CompanyError> {
        let locals = firm::refresh(locals, owners, self.firms.as_ref())?;
        firm::check_owned(&locals, owners, self.firms.as_ref(), &self.types)?;
        Ok(locals)
    }

    /// Ayın kamu tesisi hesabına girenler: kural varsa yatırım taraması
    /// (`state::public::scan`), satış listesi, satın almalar ve ay sonu durumu.
    fn public_month<'a>(
        &'a self,
        world: &'a World,
        (society, abroad): (&State, Option<&ForeignReport>),
        ((locals, owners, reports), (selling, purchases)): Ended<'a>,
        sites: &[Site; Region::COUNT],
    ) -> Result<state::public::PublicMonth<'a>, CompanyError> {
        let month = society.month();
        let rules = self.government.public();
        let scan = match rules {
            Some(rules) => {
                let signals = self.signals(society, abroad, world.firms().len());
                let at = (&world.policy.public, (locals, owners));
                let draw = (self.government.seed(), month);
                Some(state::public::scan(
                    (rules, at.0),
                    at.1,
                    sites,
                    &signals,
                    draw,
                )?)
            }
            None => None,
        };
        Ok(state::public::PublicMonth {
            rules,
            book: &world.policy.public,
            scan,
            selling,
            purchases,
            owners,
            locals,
            reports,
            month,
        })
    }

    /// Kamu yatırımı taramasının dış sayıları: mal başına ithalat, bölgelerin
    /// işsizi, firmalar ve kurdurma kuralları.
    fn signals(
        &self,
        society: &State,
        abroad: Option<&ForeignReport>,
        firms: usize,
    ) -> state::public::Signals<'_> {
        let mut imported = vec![0; self.types.len()];
        let routes = abroad.map_or(&[][..], |a| a.routes.as_slice());
        for r in routes.iter().filter(|r| r.direction == Direction::Import) {
            if let Some(slot) = imported.get_mut(r.good.index()) {
                *slot = r.units.saturating_add(*slot);
            }
        }
        let food = &self.rules[0].common;
        let building =
            (self.firms.as_ref()).and_then(|f| f.deals.as_ref().map(|d| (f, d, food.build_months)));
        state::public::Signals {
            imported,
            unemployed: Region::ALL.map(|r| society.labor(r).unemployed_total()),
            firms,
            building,
            step_bps: food.capacity_step_bps,
        }
    }

    /// Firmaların ayı: kâr payları ve dönen yapım paraları. `paying`, kâr
    /// paylarının bölündüğü defterler (`firm::paying_ledgers`), `owners` bu ayın
    /// boyuna uymuş defterlerdir; `reports`, bütün tesislerin kayıtlarıdır.
    fn settle(
        &self,
        (funds, paying, owners): (&[Firm], &Owners, &Owners),
        locals: [Local; Region::COUNT],
        reports: Reports,
        month: u32,
    ) -> Result<(Settled, Reports), CompanyError> {
        let pays = firm::pays(&reports, &firm::kinds(&locals))?;
        let (firms, firm_reports, unpaid) = match &self.firms {
            Some(rules) => firm::settle(funds, paying, &pays, rules)?,
            None => (
                Vec::new(),
                Vec::new(),
                pays.each_ref().map(|r| vec![0; r.len()]),
            ),
        };
        let rules = self.firms.as_ref();
        firm::check(funds, paying, (&pays, &unpaid), &firm_reports, rules, month)?;
        let before = reports.clone();
        let (locals, reports) = firm::retain(locals, reports, &unpaid)?;
        let reports = state::public::with_payouts(reports, (paying, &before))?;
        if !state::public::are_payouts_right(paying, (&before, &reports)) {
            return Err(CompanyError::BooksBroken {
                region: "devlet",
                month,
                book: "kamu kâr payı",
            });
        }
        let ((locals, firms, firm_reports), reports) =
            self.call_capital((locals, firms, firm_reports), reports, paying, month)?;
        Ok(((locals, firms, firm_reports, owners.clone()), reports))
    }

    /// Sermaye çağrısı (`capital`): kasası bitmiş ama fiyatı maliyetini
    /// karşılayan tesise sahipleri para koyar; kural yoksa hiçbir şey değişmez.
    fn call_capital(
        &self,
        (locals, firms, books): ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>),
        reports: Reports,
        paying: &Owners,
        month: u32,
    ) -> Result<CalledCapital, CompanyError> {
        let common = &self.rules[0].common;
        if common.market_price.is_none() {
            return Ok(((locals, firms, books), reports));
        }
        let calls = capital::calls(&locals, &reports, common)?;
        let (new_firms, new_books, answers) =
            capital::answer((firms.clone(), books.clone()), paying, &calls)?;
        let (new_locals, new_reports) = capital::apply(locals.clone(), reports.clone(), &answers)?;
        let before = (&locals, &reports, firms.as_slice(), books.as_slice());
        let after = (
            &new_locals,
            &new_reports,
            new_firms.as_slice(),
            new_books.as_slice(),
        );
        capital::check((before, after), paying, common, month)?;
        Ok(((new_locals, new_firms, new_books), new_reports))
    }

    /// Firmaların bu ayki satın alma ve kurdurma kararları; kural yoksa hiçbir
    /// şey değişmez. Her karar, karar kodundan bağımsız olarak yeniden kurulur.
    /// Kapalı tesislerin bekleme sayaçları ve yeniden kuruluşları (`found`),
    /// karar kodundan bağımsız denetimiyle. `firms`, ayın kararlarından önceki
    /// firma kasalarıdır.
    fn refound(
        &self,
        locals: [Local; Region::COUNT],
        (prospects, seens): (&found::Prospects, &found::Seens),
        (taken, firms): (&[Build], &[Firm]),
        month: u32,
    ) -> Result<([Local; Region::COUNT], Vec<found::Refound>), CompanyError> {
        let wait = self.rules[0].common.found_wait_months;
        let efficiency = self.firms.as_ref().map_or(&[][..], |f| &f.input_bps[..]);
        let dealt = locals.clone();
        let (locals, refounds) = found::settle(locals, prospects, taken, (efficiency, wait))?;
        found::check(
            (&dealt, &locals),
            (seens, &self.types, &self.rules),
            (firms, &refounds),
            (self.firms.as_ref(), wait),
            month,
        )?;
        Ok((locals, refounds))
    }

    fn deal(
        &self,
        (locals, firms, reports, owners): &Settled,
        (sites, prospects, selling): (&[Site; Region::COUNT], &found::Prospects, &Selling),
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
            return Ok((
                settled,
                Vec::new(),
                (Vec::new(), Vec::new()),
                Ties::default(),
            ));
        };
        let books = self.books(locals)?;
        let kinds = firm::kinds(locals);
        let step = food.capacity_step_bps;
        let purchases = match &firm_rules.purchase {
            Some(buying) => {
                let rules = (firm_rules, deals, buying);
                purchase::offers(
                    (firms, owners, selling),
                    (sites, &books),
                    rules,
                    (step, month),
                )?
            }
            None => Vec::new(),
        };
        let building = (firm_rules, deals, food.build_months);
        let builds = growth::offers((firms, owners), sites, building)?;
        let founds = found::offers(firms, (prospects, locals), building)?;
        let builds = [builds, founds].concat();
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
        let is_founding = |b: &Build| {
            prospects[b.region]
                .get(b.plant)
                .is_some_and(Option::is_some)
        };
        let (taken, built): (Vec<Build>, Vec<Build>) = built.into_iter().partition(is_founding);
        let after = purchase::apply(owners, &bought)?;
        if let Some(buying) = &firm_rules.purchase {
            let rules = ((firm_rules, deals, buying), step);
            purchase::check(
                (owners, &after, selling),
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
        Ok((
            (locals, funds, books_after, after),
            bought,
            (built, taken),
            ties,
        ))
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
        (owners, offers): (&Owners, (&[Option<Offer<'_>>], Option<&Orders>)),
        month: u32,
    ) -> Result<Closed, CompanyError> {
        let offices = Region::ALL.map(|region| self.office(region, month));
        let trade = (self.freights.as_slice(), self.trade.as_ref());
        let (middles, traded) = month::trade(&offices, openings, middles, trade, offers)?;
        let mut middles = middles.into_iter();
        let closed = try_regions(|region| {
            let i = region.index();
            let middle = (middles.next()).ok_or(CompanyError::Inconsistent("bölge eksik"))?;
            offices[i].close(&openings[i], middle, &traded.deals[i], &owners[i])
        })?;
        let locals = closed.each_ref().map(|(local, _)| local.clone());
        let closings = closed.map(|(_, closing)| closing);
        let opening = openings.each_ref().map(|o| {
            (o.desks.iter())
                .map(|p| (p.desk.company.stock, p.desk.company.expected_demand))
                .collect()
        });
        let trade = (&traded.deals, &traded.routes[..], &traded.foreign[..]);
        let common = &self.rules[0].common;
        let (locals, closings, prices) =
            pricing::settle((locals, closings), &opening, trade, common)?;
        let sent = (traded.routes, traded.foreign, traded.premium_needs);
        Ok((locals, closings, (sent, prices)))
    }

    /// Ayın teklifleri, mal başına (tür numarasıyla); dış ticaret yoksa boş.
    /// Fiyat endeksi kapı bölgesinin sepetidir (senaryonun bu ayı ÷ başlangıç).
    fn quotes(&self, month: u32, input: &MonthInput) -> Result<Vec<Vec<Quote>>, CompanyError> {
        let Some(foreign) = &self.foreign else {
            return Ok(Vec::new());
        };
        let index =
            std::array::from_fn(|i| (input.regions[i].economy.basket, self.setups[i].basket()));
        (self.types.all())
            .map(|t| foreign.quotes(t.kind, month, &index))
            .collect()
    }

    /// Ayın devlet harcama planı, sırasıyla: eğitim, alım siparişi (eğitimden
    /// kalanla), ihracat primi (alıma ayrılandan kalanla); ve dış fiyatlar.
    fn plan(
        &self,
        world: &World,
        (input, wages): (&MonthInput, &[u64; Region::COUNT]),
        month: u32,
    ) -> Result<Plan, CompanyError> {
        let treasury = (&world.policy, world.treasury);
        let schools = (self.government).schools(treasury, &world.society, wages, month)?;
        let quotes = self.quotes(month, input)?;
        let rest = schools.rest(world.treasury)?;
        let orders = self.orders(world, (rest, month), (&quotes, &world.policy.tariffs))?;
        let committed = orders.as_ref().map_or(Ok(0), Orders::committed)?;
        let backed = (self.government).premiums(&world.policy, rest.saturating_sub(committed))?;
        Ok((schools, quotes, orders, backed))
    }

    /// Ay başı devlet alımı siparişi (`state::Buying::orders`); kural yoksa
    /// `None`. `rest`, eğitimden kalan aylık tavandır. Satıcılar ay başındaki açık
    /// yerli tesislerdir (teslim yerine yolu olan); yurt dışı varış gümrüksüzdür
    /// (devlet kendine gümrük ödemez).
    fn orders(
        &self,
        world: &World,
        (rest, month): (u64, u32),
        (quotes, tariffs): (&[Vec<Quote>], &[u32]),
    ) -> Result<Option<Orders>, CompanyError> {
        let Some(buying) = self.government.buying() else {
            return Ok(None);
        };
        let is_new_year = month > 1 && (month - 1).is_multiple_of(12);
        let unemployed = Region::ALL.map(|r| world.society.labor(r).unemployed_total());
        let draw = (self.government.seed(), month, is_new_year);
        let delivery = buying.delivery(&world.policy.buy, &unemployed, draw);
        let sellers: Vec<Vec<Seller>> = (buying.goods())
            .map(|good| self.sellers(world, good, delivery))
            .collect();
        let abroad: Vec<Option<u64>> = if buying.imports() {
            let offers = self.offers(quotes, (tariffs, &[]), month);
            (buying.goods())
                .map(|good| {
                    let offer = offers.get(good.index()).and_then(Option::as_ref);
                    let paths = self.freights.get(good.index());
                    match (offer, paths) {
                        (Some(o), Some(p)) => Ok(trade::untaxed(good, o, p)?[delivery]),
                        _ => Ok(None),
                    }
                })
                .collect::<Result<_, CompanyError>>()?
        } else {
            Vec::new()
        };
        let money = (rest, delivery);
        let orders = buying.orders(&world.policy.buy, money, (&sellers, &abroad), draw)?;
        Ok(Some(orders))
    }

    /// `good` malının ay başındaki açık yerli satıcıları: teslim yerine yolu
    /// olan (yerel malda yalnız teslim yerinin kendisi).
    fn sellers(&self, world: &World, good: Kind, delivery: usize) -> Vec<Seller> {
        (Region::ALL.iter())
            .filter_map(|region| {
                let r = region.index();
                let plant = world.locals[r].of(good)?;
                let freight = if r == delivery {
                    0
                } else {
                    self.freights.get(good.index())?[r][delivery]?
                };
                (plant.company.capacity > 0).then_some(Seller {
                    region: r,
                    price: plant.company.price,
                    freight,
                    expected: plant.company.expected_demand,
                })
            })
            .collect()
    }

    /// Mal başına bu ayın dış ticareti (`trade::settle`'e).
    /// `tariffs`, mal başına bu ayın ithalat gümrüğüdür (dünyada tutulur).
    fn offers<'a>(
        &'a self,
        quotes: &'a [Vec<Quote>],
        (tariffs, premiums): (&[u32], &[Option<Premium>]),
        month: u32,
    ) -> Vec<Option<Offer<'a>>> {
        let Some(foreign) = &self.foreign else {
            return Vec::new();
        };
        (self.types.all())
            .map(|t| {
                let quotes = quotes.get(t.kind.index())?;
                Some(Offer {
                    quotes,
                    tariff: current(foreign, tariffs, t.kind),
                    office: foreign.office,
                    draw: (foreign.seed, month),
                    premium: premiums.get(t.kind.index()).copied().flatten(),
                })
            })
            .collect()
    }

    /// Mal başına bu ayın yurt dışı varışı (`trade::landed`); kapalı tesislerin
    /// gördükleri (`found::seens`) ve gümrük gözlemi bundan.
    fn landed(
        &self,
        offers: &[Option<Offer<'_>>],
    ) -> Result<Vec<[Option<u64>; Region::COUNT]>, CompanyError> {
        (offers.iter().zip(&self.freights).zip(self.types.all()))
            .map(|((offer, paths), t)| match offer {
                Some(offer) => trade::landed(t.kind, offer, paths),
                None => Ok([None; Region::COUNT]),
            })
            .collect()
    }

    /// Tesislerin ve bölgelerin ayın hesabı (`books::check`).
    fn check_books(
        &self,
        world: &World,
        (locals, closings): (&[Local; Region::COUNT], &[Closing; Region::COUNT]),
        (society, report): (&State, &StepReport),
        (workers, wages, input): (
            &[Workers; Region::COUNT],
            &[u64; Region::COUNT],
            &MonthInput,
        ),
    ) -> Result<(), CompanyError> {
        for region in Region::ALL {
            let i = region.index();
            let payroll = books::Payroll {
                general: workers[i].total,
                other_wage: wages[i],
                economy: &input.regions[i].economy,
                labor: society.labor(region),
            };
            let pair = (&world.locals[i], &locals[i]);
            let rules = (&self.types, self.rules[i].extra.as_ref());
            books::check(region, pair, &closings[i], (report, &payroll), rules)?;
        }
        Ok(())
    }

    /// İncelenen her malın bu ayki gözlemi (`state::observe`).
    fn observe(
        &self,
        (olds, closings): (&[&Local; Region::COUNT], &[Closing; Region::COUNT]),
        landed: &[[Option<u64>; Region::COUNT]],
    ) -> Result<Vec<Seen>, CompanyError> {
        let month = state::Month {
            olds,
            closings,
            landed,
        };
        (self.government.watched())
            .map(|good| state::observe(&month, good))
            .collect()
    }

    /// Ayın dış varış fiyatları, incelenen malların gözlemi ve ihraç edilebilen
    /// malların kıtlığı.
    fn watch(
        &self,
        month: (&[&Local; Region::COUNT], &[Closing; Region::COUNT]),
        offers: &[Option<Offer<'_>>],
    ) -> Result<Watched, CompanyError> {
        let landed = self.landed(offers)?;
        let seen = self.observe(month, &landed)?;
        let short = self.shortages(month, &landed)?;
        Ok((landed, (seen, short)))
    }

    /// İhraç edilebilen her malın (prim kuralı varsa) bu ayki kıtlığı, tür
    /// numarasıyla: ülkede karşılanmayan talep var mı? Kural yoksa boş.
    fn shortages(
        &self,
        (olds, closings): (&[&Local; Region::COUNT], &[Closing; Region::COUNT]),
        landed: &[[Option<u64>; Region::COUNT]],
    ) -> Result<Vec<bool>, CompanyError> {
        let month = state::Month {
            olds,
            closings,
            landed,
        };
        let goods: Vec<Kind> = self.government.exported().collect();
        if goods.is_empty() {
            return Ok(Vec::new());
        }
        let mut short = vec![false; self.types.len()];
        for good in goods {
            if let Some(slot) = short.get_mut(good.index()) {
                *slot = state::observe(&month, good)?.unmet > 0;
            }
        }
        Ok(short)
    }

    /// Devletin ayı: dışarı giden kâr payı ve vergisi, eğitim harcaması, hazine,
    /// gümrük incelemesi, hesabı (`books::check_state`). `paid`, bölgelerin
    /// kayıtlarından devletin bu ay verdiği, ortalama maaştaki devlet payı ve
    /// maaş alan genel işçiler (`homes`).
    fn govern(
        &self,
        world: &World,
        (society, plants, firms): (&StepReport, &Reports, &[FirmReport]),
        (abroad, (backed, needs, short)): (Option<&ForeignReport>, Exports<'_>),
        (seen, (schools, paid), month): (&[Seen], (&Schools, &[Home; Region::COUNT]), u32),
        (public, bought): (state::public::PublicMonth<'_>, Bought),
    ) -> Result<(StateReport, Policy), CompanyError> {
        let out = state::outgoing(plants, firms)?;
        let dividend_tax = state::tax(out, self.government.tax_bps())?;
        let (import_tariffs, export_tariffs) =
            abroad.map_or((0, 0), |a| (a.import_tariffs, a.export_tariffs));
        let flows = state::public::flows(plants, public.purchases)?;
        let tariffs = add(import_tariffs, export_tariffs)?;
        let income = add(add(add(tariffs, dividend_tax)?, flows.0)?, flows.1)?;
        let routes = abroad.map_or(&[][..], |a| a.routes.as_slice());
        let premiums = state::premium_reports((&backed.0, &backed.1), routes)?;
        let paid_premiums = (premiums.iter()).try_fold(0, |sum, p| add(sum, p.paid))?;
        let buys = (bought.as_ref()).map_or(Some(0), |(b, _)| b.spent());
        let buys = buys.ok_or(CompanyError::Overflow)?;
        let spending = add(add(schools.spending()?, paid_premiums)?, buys)?;
        let pool = (add(add(world.treasury, income)?, flows.2)?.checked_sub(spending))
            .ok_or(CompanyError::Inconsistent("hazine eksiye düşer"))?;
        let (allowance, reserve) = schools.limits();
        let purchases = public.purchases;
        let (public, book) = state::public::settle(public, (pool, reserve), flows);
        let built = public.as_ref().and_then(|p| p.build).map_or(0, |b| b.cost);
        let closing =
            (pool.checked_sub(built)).ok_or(CompanyError::Inconsistent("kamu yatırımı"))?;
        let (policy, reviews) = self.government.next(&world.policy, seen, month)?;
        let policy = policy.with_public(book);
        let (buying, buy_book) = bought.unzip();
        let policy = match buy_book {
            Some(buy) => policy.with_buy(buy),
            None => policy,
        };
        let policy = if backed.0.is_empty() {
            policy
        } else {
            let mut need = vec![0; self.types.len()];
            for (good, amount) in needs {
                if let Some(slot) = need.get_mut(good.index()) {
                    *slot = *amount;
                }
            }
            policy.with_premium(need, short)
        };
        let given = (paid.iter().map(|h| h.1.checked_mul(h.2)))
            .collect::<Option<Vec<u64>>>()
            .and_then(|v| <[u64; Region::COUNT]>::try_from(v).ok())
            .ok_or(CompanyError::Overflow)?;
        let settled = schools.settle(&given)?;
        let report = StateReport {
            opening: world.treasury,
            import_tariffs,
            export_tariffs,
            dividend_tax,
            spending,
            closing,
            allowance,
            reserve,
            has_budget: self.government.has_budget(),
            independents_out: out.0,
            owners_out: out.1,
            school_gaps: state::school_gaps(society),
            schools: settled,
            education: schools.education(),
            reviews,
            premiums,
            public,
            buying,
        };
        let tax_bps = self.government.tax_bps();
        let deals = (routes, purchases, month);
        books::check_state(&report, (plants, firms), (tax_bps, paid), deals)?;
        Ok((report, schools.close(policy, (income, society), &settled)?))
    }

    /// Bölgeler arası ticaretin (`books::check_trade`) ve dış ticaretin hesabı
    /// (`books::check_foreign`), dış ticaretin ayın kaydı; dış ticaret yoksa
    /// gönderi de olmamalı.
    fn check_abroad(
        &self,
        (olds, closings): (&[&Local; Region::COUNT], &[Closing; Region::COUNT]),
        (routes, foreign): (&[Route], Vec<ForeignRoute>),
        (quotes, tariffs): (&[Vec<Quote>], &[u32]),
        world: &World,
    ) -> Result<Option<ForeignReport>, CompanyError> {
        let month = world.society.month() + 1;
        let trade_books = (self.freights.as_slice(), &self.types);
        books::check_trade(olds, closings, routes, trade_books, month)?;
        let (Some(rules), Some(trade)) = (&self.foreign, &self.trade) else {
            if foreign.is_empty() {
                return Ok(None);
            }
            return Err(CompanyError::Inconsistent("dış ticaret kuralı yok"));
        };
        let tariff = |direction| {
            (foreign.iter().filter(|r| r.direction == direction)).try_fold(0, |sum, r| {
                add(sum, r.tariffs().ok_or(CompanyError::Overflow)?)
            })
        };
        let (import_tariffs, export_tariffs) =
            (tariff(Direction::Import)?, tariff(Direction::Export)?);
        let treasury = add(add(world.treasury, import_tariffs)?, export_tariffs)?;
        let current: Vec<_> = (self.types.all())
            .map(|t| current(rules, tariffs, t.kind))
            .collect();
        let outside = books::Outside {
            foreign: rules,
            tariffs: &current,
            quotes,
            treasury: (world.treasury, treasury),
            reserve_bps: trade.reserve_bps,
            premium_bps: self.government.premium_bps(),
        };
        let pair = (self.freights.as_slice(), &self.types);
        books::check_foreign((olds, closings), (routes, &foreign), pair, &outside, month)?;
        Ok(Some(ForeignReport {
            routes: foreign,
            import_tariffs,
            export_tariffs,
            treasury,
            quotes: quote_reports(quotes),
        }))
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

/// Ayın ihracat primi: adaylar ve bütçeler (`Government::premiums`), mal
/// başına bütçeden önceki prim isteği ve mal başına kıtlık (tür numarasıyla).
/// Ayın dış varış fiyatları, gözlemler ve kıtlıklar (`watch`).
type Watched = (Vec<[Option<u64>; Region::COUNT]>, (Vec<Seen>, Vec<bool>));

type Exports<'a> = (
    &'a (Vec<Candidate>, Vec<Option<Premium>>),
    &'a [(Kind, u64)],
    Vec<bool>,
);

/// Ayın harcama planı: eğitim, dış fiyatlar, alım siparişi, primler.
type Plan = (
    Schools,
    Vec<Vec<Quote>>,
    Option<Orders>,
    (Vec<Candidate>, Vec<Option<Premium>>),
);

/// Ayın devlet alımı: teslimler bölgelerin satışlarından (`Orders::settle`)
/// ve gelecek ayın defteri. Kural yoksa hiçbir bölge devlete satmamış olmalı.
type Bought = Option<(state::BuyingReport, state::BuyBook)>;

fn bought(
    orders: Option<Orders>,
    closings: &[Closing; Region::COUNT],
) -> Result<Bought, CompanyError> {
    let sales = closings.each_ref().map(|c| c.region.state_sales.as_slice());
    match orders {
        Some(orders) => Ok(Some((orders.settle(&sales)?, orders.book))),
        None if sales.iter().all(|s| s.is_empty()) => Ok(None),
        None => Err(CompanyError::Inconsistent("devlet alımı: kuralsız satış")),
    }
}

/// Bölgenin devlet payı kaydı: devletin bu ay verdiği, ortalama maaştaki
/// devlet payı ve maaş alan genel işçiler (şirketlerin kadrosu + diğerleri).
type Home = (u64, u64, u64);

fn homes(closing: &Closing) -> Home {
    let r = &closing.region;
    let staff =
        (closing.facilities.iter()).fold(r.other_staff, |sum, c| sum.saturating_add(c.staff));
    (r.state_pay, r.wage_bonus, staff)
}

/// Tür numarasıyla fiyatlar (olmayanı `None`).
type Prices = [Option<u64>];

/// Bölgelerin başlangıç fiyatları (bölge sırasıyla, tür numarasıyla).
type StartPrices = [Vec<Option<u64>>; Region::COUNT];

/// Ülke dayanağının turları: her bölgenin başlangıç fiyatları, onlardan ülke
/// dayanağı; dayanak değişmeyene kadar (en çok tür sayısı kadar tur: her tur
/// zincirde en az bir katman ilerler). Ülkede hiç fiyatı olmayan malın dayanağı
/// `landed`'dir (dış pazardaki en ucuz başlangıç varışı; yoksa `None`). Dönen:
/// dayanak ve son turun fiyatları.
fn settle_refs(
    scenario: &Scenario,
    society: &State,
    first: &StepReport,
    (rules, types): (&[Rulebook; Region::COUNT], &Types),
    (exports, steps, landed): (&[Vec<u64>; Region::COUNT], &[Option<u64>], &Prices),
) -> Result<(Vec<Option<u64>>, StartPrices), CompanyError> {
    let mut refs = vec![None; types.len()];
    for _ in 0..=types.len() {
        let prices = try_regions(|region| {
            let i = region.index();
            let country = (refs.as_slice(), exports[i].as_slice());
            start_prices(
                scenario,
                society,
                region,
                first,
                (&rules[i], types),
                country,
            )
        })?;
        let next: Vec<Option<u64>> = (country_prices(&prices, steps)?.into_iter().enumerate())
            .map(|(k, price)| price.or_else(|| landed.get(k).copied().flatten()))
            .collect();
        if next == refs {
            return Ok((refs, prices));
        }
        refs = next;
    }
    Err(CompanyError::Inconsistent("ülke dayanağı oturmadı"))
}

/// Malın bu ayki gümrüğü: ithalat oranı dünyadan (otomatik gümrük), ihracat
/// oranı veriden.
fn current(foreign: &Foreign, tariffs: &[u32], good: Kind) -> crate::Tariff {
    let data = foreign.tariff(good);
    crate::Tariff {
        import_bps: tariffs
            .get(good.index())
            .copied()
            .unwrap_or(data.import_bps),
        ..data
    }
}

/// Ayın tekliflerinin kaydı, mal sırasıyla.
fn quote_reports(quotes: &[Vec<Quote>]) -> Vec<QuoteReport> {
    (quotes.iter().enumerate())
        .flat_map(|(good, list)| list.iter().map(move |q| (good, q)))
        .filter_map(|(good, q)| {
            Some(QuoteReport {
                partner: q.partner,
                good: Kind::new(good).ok()?,
                direction: match q.side {
                    Side::Sells => Direction::Import,
                    Side::Buys => Direction::Export,
                },
                depth: q.depth,
                gates: (q.gates.iter())
                    .map(|g| GateReport {
                        gateway: g.region,
                        price: g.price,
                        sea_freight: g.sea,
                    })
                    .collect(),
            })
        })
        .collect()
}

/// Dış ticaret: kurallar, malların dayanağı ve ülkedeki başlangıç kullanımı,
/// ikisi de her kaynağın her bölgede normal verimle (10.000) olduğu ağaçtan
/// (`foreign-trade-plan.md` §2.2). Dayanak, başlangıç fiyatlarının bölgeler
/// arasındaki en ucuzudur: kaynağı kıt ülke ithal malı yanlışlıkla ucuz görmez,
/// ülkede olmayan malın da dayanağı olur. Kullanım, bölgelerin başlangıç
/// talebinin toplamıdır (bu ağaçta her tür her yerdedir, bölgeler arası
/// başlangıç talebi yoktur): derinlik kurallardan çıkar, gerçek ülkenin
/// fiyatlarına bağlı değildir (o fiyatlar da dış varışa bağlıdır).
fn foreign_setup(
    rules: &CompanyRules,
    (scenario, society, first): (&Scenario, &State, &StepReport),
    types: &Types,
    steps: &[Option<u64>],
) -> Result<Option<Foreign>, CompanyError> {
    if rules.foreign.as_ref().is_none_or(|f| f.markets.is_empty()) {
        return Ok(None);
    }
    let normal = normal_rules(rules);
    let normal_types = Types::new(&normal)?;
    let books = try_regions(|region| Rulebook::new(&normal, &normal_types, region))?;
    let none = export_demands(&normal_types, (first, None), None)?;
    let pair = (&books, &normal_types);
    let (_, prices) = settle_refs(scenario, society, first, pair, (&none, steps, &[]))?;
    let refs = (0..types.len())
        .map(|k| {
            prices
                .iter()
                .filter_map(|p| p.get(k).copied().flatten())
                .min()
        })
        .collect();
    let mut usage = vec![0; types.len()];
    for region in Region::ALL {
        let demands = start_demands(&normal_types, first, (region, None), &none[region.index()])?;
        for (total, demand) in usage.iter_mut().zip(demands) {
            *total = add(*total, demand)?;
        }
    }
    let freights = types.all().map(|t| t.freight).collect();
    Foreign::new(rules, (refs, usage), freights)
}

/// Aynı kurallar, dış ticaretsiz ve her kaynak her bölgede normal verimle.
fn normal_rules(rules: &CompanyRules) -> CompanyRules {
    let resources: Vec<String> = (rules.facilities.iter())
        .filter_map(|f| f.resource.clone())
        .collect();
    let regions = (REGION_KEYS.iter())
        .map(|key| {
            let all = (resources.iter())
                .map(|r| (r.clone(), ResourceRules { yield_bps: 10_000 }))
                .collect();
            ((*key).to_owned(), all)
        })
        .collect();
    CompanyRules {
        regions,
        foreign: None,
        ..rules.clone()
    }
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

/// Bölgenin firma kararlarının baktığı ay sonu durumu. İş yeri değeri bölgede
/// tektir (bütün tesislerde aynı).
fn site<'a>(
    local: &'a Local,
    outside: &[u64],
    reports: &[CompanyReport],
    closing: &Closing,
) -> Site<'a> {
    Site {
        local,
        outside_costs: outside.to_vec(),
        place_value: (reports.iter().map(|c| c.place_value)).max().unwrap_or(0),
        shortfalls: shortfalls(local, reports, &closing.region),
    }
}

/// Tesis sırasıyla, bu ay karşılanamayan yerel talep ve üretim: talep − satış,
/// yurt dışı pazarların karşılanmayan isteği düşülerek (yalnız yurt içi
/// alıcıların kıtlığı; ucuz alım talep sayılmaz, `month::trade_sale`).
fn shortfalls(local: &Local, reports: &[CompanyReport], region: &RegionReport) -> Vec<Shortfall> {
    (local.facilities().zip(reports))
        .map(|(plant, r)| {
            let k = plant.kind.index();
            let wanted = region.abroad_wanted.get(k).copied().unwrap_or(0);
            let sent = region.exported_abroad.get(k).copied().unwrap_or(0);
            let abroad = wanted.saturating_sub(sent);
            Shortfall {
                units: r.demand.saturating_sub(r.sold).saturating_sub(abroad),
                output: r.produced,
            }
        })
        .collect()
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
