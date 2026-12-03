//! Bir bölgenin bir ayı.
//!
//! Sıra: maaş, el değiştirme ve kadro planı → (toplum) →
//! gıda satışı, maaşlar ve gıda üretimi → ham madde siparişi ve ticareti → ham
//! madde üretimi → şirketlerin yatırımı, kâr payı, fiyatı ve beklentileri.

use moneywar_society::{Region, RegionInput, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, CompanyRules, Decision, FacilityReport, Grant, Kind,
    MarketReport, Materials, MaterialsReport, PayDecision, Plant, Project, RegionReport,
    company::{Local, Streaks},
    finance,
    holdings::Holdings,
    inputs::{self, Bin},
    kinds::TypeRules,
    kinds::{Feed, Input, JobKind, Types},
    market::{self, Purchase, Sale},
    math::{add, mul, share},
    pay::{self, Side},
    plan::{self, Plan, count},
    setup::{Conditions, Rulebook, Setup, Shared, Values},
    staff::{Staffing, Team, Workers, assign, other_workers},
    trade::{Deal, RegionDeal},
};

/// Bir şirketin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct Desk {
    /// El değiştirdiyse yeni sahibin parasıyla birlikte.
    pub company: Company,
    pub plan: Plan,
    jobs_before: u64,
    injection: u64,
    now: Conditions,
    pay_decision: PayDecision,
}

/// Bir tesisin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct PlantDesk {
    kind: Kind,
    /// Malı hiçbir türün girdisi değil: hanelere satar (zincirin 0. katmanı).
    /// Diğerleri malını, onu girdi olarak kullanan tesislere satar.
    to_households: bool,
    /// Malın beslediği toplum arzı; hanelerin talebi onun ihtiyacından çıkar.
    /// Hanelere satan ama arz beslemeyen malın hane alıcısı yoktur.
    pub feeds: Option<Feed>,
    pub job: JobKind,
    pub desk: Desk,
    /// Türün girdileri ve tesisin her girdiden stoğu, aynı sırayla.
    inputs: Vec<Input>,
    materials: Vec<Materials>,
    /// Her girdinin yerel üreticisinin ay başı fiyatı, aynı sırayla.
    input_prices: Vec<u64>,
    input_bps: u32,
    base_input_bps: u32,
}

/// Bölgenin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct Opening {
    /// Bütün tesisler, tesis sırasıyla.
    pub desks: Vec<PlantDesk>,
    pub shared: Shared,
    pub average_wage: u64,
    pay_balance: i64,
}

impl Opening {
    /// Bütün tesisler, tesis sırasıyla.
    fn desks(&self) -> impl Iterator<Item = &Desk> {
        self.desks.iter().map(|plant| &plant.desk)
    }
}

/// Hesapların, her bölge için hiç değişmeyen kısmı.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Office<'a> {
    pub region: Region,
    pub setup: &'a Setup,
    pub rules: &'a Rulebook,
    pub types: &'a Types,
    pub month: u32,
}

impl Office<'_> {
    /// `inputs`, bu ayın girdisi ve aynı ayın olaysız hâlidir; `general`,
    /// geçen ayın bütün genel işçileridir.
    pub(crate) fn open(
        &self,
        local: &Local,
        inputs: (&RegionInput, &RegionInput),
        general: u64,
    ) -> Result<Opening, CompanyError> {
        let conditions = (self.setup).conditions(inputs, local, self.rules, self.types);
        let (shared, now) = conditions?;
        let desks = (local.facilities().zip(now))
            .map(|(plant, now)| self.open_plant(plant, now, local))
            .collect::<Result<_, CompanyError>>()?;
        let opening = Opening {
            desks,
            shared,
            average_wage: 0,
            pay_balance: local.pay_balance,
        };
        let staff = local.staff();
        let sides = sides(&opening, &staff, other_workers(general, &staff)?);
        Ok(Opening {
            average_wage: pay::average_wage(&sides, local.pay_balance)?,
            ..opening
        })
    }

    fn open_plant(
        &self,
        plant: &Plant,
        now: Conditions,
        local: &Local,
    ) -> Result<PlantDesk, CompanyError> {
        let rules = self.rules.of(plant.kind)?;
        let kind = self.types.get(plant.kind)?;
        if plant.materials.len() != kind.inputs.len() {
            return Err(CompanyError::Inconsistent(
                "tesisin girdi sayısı türüne uymuyor",
            ));
        }
        let input_prices = (kind.inputs.iter())
            .map(|input| {
                let maker = local.of(input.good);
                maker
                    .map(|p| p.company.price)
                    .ok_or(CompanyError::Inconsistent("bölgede girdinin üreticisi yok"))
            })
            .collect::<Result<_, _>>()?;
        Ok(PlantDesk {
            kind: plant.kind,
            to_households: !self.types.is_input(plant.kind),
            feeds: kind.feeds,
            job: kind.job,
            desk: self.open_desk(&plant.company, now, rules)?,
            inputs: kind.inputs.clone(),
            materials: plant.materials.clone(),
            input_prices,
            input_bps: plant.input_bps,
            base_input_bps: plant.base_input_bps,
        })
    }

    /// Maaş → el değiştirme → kadro planı.
    fn open_desk(
        &self,
        old: &Company,
        now: Conditions,
        rules: &TypeRules,
    ) -> Result<Desk, CompanyError> {
        let (company, pay_decision) = pay::review(old, &now, rules, self.month)?;
        let now = Conditions {
            wage: pay::company_wage(now.other_wage, company.premium_bps)?,
            ..now
        };
        let (company, injection) = plan::take_over(&company, &now, rules, self.month)?;
        let plan = plan::plan(&company, &now, rules)?;
        Ok(Desk {
            company,
            plan,
            jobs_before: old.jobs,
            injection,
            now,
            pay_decision,
        })
    }

    /// İşçileri paylaştırır; hanelere satan tesisler (zincirin 0. katmanı) satar,
    /// maaş öder, üretir ve girdilerini sipariş eder. Diğer tesisler malının
    /// ticaretini bekler (`chain::trade`).
    pub(crate) fn serve_households(
        &self,
        opening: &Opening,
        workers: &Workers,
        society: &StepReport,
    ) -> Result<Midmonth, CompanyError> {
        let teams = teams(opening)?;
        let posts = opening.shared.other_posts;
        let staffing = assign(workers, &teams, posts, self.rules.common.move_bps)?;
        let staff: Vec<u64> = staffing.iter().map(|s| s.staff).collect();
        let others = other_workers(workers.total, &staff)?;
        let sides = sides(opening, &staff, others);
        if staffing.len() != opening.desks.len() {
            return Err(CompanyError::Inconsistent("şirket eksik"));
        }
        let mut markets = Vec::new();
        let mut stages = Vec::with_capacity(staffing.len());
        for (plant, staffing) in opening.desks.iter().zip(staffing) {
            if !plant.to_households {
                stages.push(Stage::Waiting(staffing));
                continue;
            }
            let sold = household_sale(plant, society, self.region)?;
            markets.push(describe_market(plant, &sold)?);
            let kitchen = cook(plant, staffing, sold, self.rules.of(plant.kind)?)?;
            stages.push(Stage::Buyer(kitchen));
        }
        Ok(Midmonth {
            stages,
            others,
            markets,
            pay_balance: pay::close_balance(opening.pay_balance, opening.average_wage, &sides)?,
        })
    }

    /// Bütün tesisler ayı kapatır: girdi başına alım stoğa eklenir, sonra
    /// yatırım, kâr payı, fiyat ve beklentiler. `deals`, bölgenin mal başına
    /// alım satımıdır (`chain::trade`); her tesisin her girdisinin alımı, o malın
    /// alımları arasında tesisin sırasıyla bulunur. `ledgers`, tesislerin ay
    /// başındaki sahiplik defterleridir (kaldırma sırası için), tesis sırasıyla.
    pub(crate) fn close(
        &self,
        opening: &Opening,
        middle: Midmonth,
        deals: &[(Kind, RegionDeal)],
        ledgers: &[Holdings],
    ) -> Result<(Local, Closing), CompanyError> {
        let count = opening.desks.len();
        if ledgers.len() != count || middle.stages.len() != count {
            return Err(CompanyError::Inconsistent("defter ve tesis sayısı farklı"));
        }
        let mut exported = vec![0; self.types.len()];
        for (good, deal) in deals {
            let slot =
                (exported.get_mut(good.index())).ok_or(CompanyError::Inconsistent("mal yok"))?;
            *slot = add(*slot, deal.exported.units)?;
        }
        let Midmonth {
            stages,
            others,
            markets,
            pay_balance,
        } = middle;
        let region = describe_region(opening, (others, pay_balance), markets, exported);
        let (mut facilities, mut reports, mut materials) = (Vec::new(), Vec::new(), Vec::new());
        let mut matched = 0;
        let stages = opening.desks.iter().zip(stages).zip(ledgers);
        for (at, ((plant, stage), held)) in stages.enumerate() {
            let Stage::Buyer(kitchen) = stage else {
                return Err(CompanyError::Inconsistent("tesis ayın işini bitirmedi"));
            };
            let bought = (plant.inputs.iter())
                .map(|input| chain::deal_of(deals, input.good, at))
                .collect::<Result<Vec<_>, _>>()?;
            matched += bought.len();
            let (next, report) = self.close_plant(plant, kitchen, &bought, held)?;
            facilities.push(next);
            reports.push(report.company);
            materials.push(report.materials);
        }
        let all: usize = deals.iter().map(|(_, deal)| deal.deals.len()).sum();
        if matched != all {
            return Err(CompanyError::Inconsistent("alıcısız alım"));
        }
        let local = Local::new(facilities, region.pay_balance)?;
        let closing = Closing {
            facilities: reports,
            materials,
            region,
        };
        Ok((local, closing))
    }

    /// Tesisin ay sonu. `deals`, girdi başına alımdır (girdi sırasıyla); girdisiz
    /// tesiste boştur ve fiyatın dayanağı yalnız dış girdidir.
    fn close_plant(
        &self,
        plant: &PlantDesk,
        kitchen: Kitchen,
        deals: &[&Deal],
        held: &Holdings,
    ) -> Result<(Plant, FacilityReport), CompanyError> {
        let desk = &plant.desk;
        // Gelecek fiyat, her girdinin en son alımının maliyetine ve tesisin kendi
        // dış girdi bedeline dayanır; firma verimi fiyata girmez.
        let values = (plant.inputs.iter())
            .map(|input| self.setup.material_value(input.good))
            .collect::<Result<Vec<_>, _>>()?;
        let pair = (plant.inputs.as_slice(), plant.materials.as_slice());
        let outside = desk.now.priced_outside_cost;
        let done = inputs::restock(pair, (&kitchen.bins, deals), &values, outside)?;
        let now = Conditions {
            input_cost: done.input_cost,
            ..desk.now
        };
        let shift = kitchen.shift.pay(done.paid)?;
        let (values, rules) = (self.setup.values(plant.kind)?, self.rules.of(plant.kind)?);
        let (company, company_report) =
            self.settle((desk, held), &shift, (&now, &done.changes), values, rules)?;
        let next = Plant {
            kind: plant.kind,
            company,
            materials: done.materials,
            input_bps: plant.input_bps,
            base_input_bps: plant.base_input_bps,
        };
        let report = FacilityReport {
            kind: plant.kind,
            company: company_report,
            materials: done.reports,
        };
        Ok((next, report))
    }

    /// Yatırım ve kâr payı → fiyat ve beklentiler. `later`, yeni fiyatın
    /// dayandığı koşullar ve girdi başına girdi stoğundaki değişimdir
    /// (`(önce, sonra, birim değeri)`). `held`, tesisin ay başındaki sahiplik
    /// defteridir.
    fn settle(
        &self,
        (desk, held): (&Desk, &Holdings),
        shift: &Shift,
        later: (&Conditions, &[(u64, u64, u64)]),
        values: Values,
        rules: &TypeRules,
    ) -> Result<(Company, CompanyReport), CompanyError> {
        let Desk { company, plan, .. } = desk;
        let costs = add(add(shift.wages, shift.inputs)?, shift.purchases)?;
        let own = (company.stock, shift.stock, values.stock);
        let stocks: Vec<_> = [own].into_iter().chain(later.1.iter().copied()).collect();
        let profit = finance::profit(shift.sale.money, costs, &stocks)?;

        let updated = record(company, plan, shift, profit, rules)?;
        let payroll = next_payroll(desk)?;
        let reserve = Company::reserve(plan.jobs, desk.now.wage, rules)?;
        let money = (shift.cash, reserve, payroll);
        let dated = (values.place, self.month);
        let spending = spend(&updated, money, profit, dated, held, rules)?;
        let outlook = market::learn(&updated, later.0, shift.sale.demand, rules)?;
        let left = company.stock - shift.sale.sold;
        let price = if company.last_takeover == Some(self.month) {
            market::restart_price(company.price, &outlook, rules)?
        } else {
            market::next_price(company.price, &outlook, left, self.month, rules)?
        };
        let next = Company {
            price,
            expected_demand: outlook.demand,
            expected_yield_bps: outlook.yield_bps,
            expected_fill_bps: outlook.fill_bps,
            ..spending.company
        };
        let report = CompanyReport {
            construction: spending.construction,
            grant: spending.grant,
            returned: spending.returned,
            grant_firm: company.grant.map(|g| g.firm),
            opened_places: spending.opened.map_or(0, |p| p.places),
            opened_for: spending.opened.and_then(|p| p.firm),
            payout: spending.payout,
            closed_places: spending.closed_places,
            next_price: price,
            unit_cost: outlook.unit_cost,
            closing_cash: next.cash,
            profit,
            decision: explain(plan.decision, shift.staffing.staff, plan.jobs, rules)?,
            ..describe(desk, shift, values)
        };
        Ok((next, report))
    }
}

mod chain;

pub(crate) use chain::trade;

/// Bir tesisin, üretimden sonra ve girdi alışverişinden önceki hâli.
#[derive(Debug)]
pub(crate) struct Kitchen {
    /// Girdi başına, türün girdi sırasıyla.
    bins: Vec<Bin>,
    shift: Shift,
}

/// Bir tesisin ay ortasındaki hâli: işçileri belli, malı henüz satılmadı
/// (`Waiting`); ya da satmış, üretmiş ve girdilerini sipariş etmiştir
/// (`Buyer`; girdisiz tesiste sipariş listesi boştur).
#[derive(Debug)]
enum Stage {
    Waiting(Staffing),
    Buyer(Kitchen),
}

/// Gıda üretiminden sonra, ham madde alışverişinden önce.
#[derive(Debug)]
pub(crate) struct Midmonth {
    /// Bütün tesisler, tesis sırasıyla.
    stages: Vec<Stage>,
    others: u64,
    /// Hanelere satan tesislerin pazarları, tesis sırasıyla.
    markets: Vec<MarketReport>,
    pay_balance: i64,
}

/// Bölgenin ay sonu kayıtları.
#[derive(Debug, Clone)]
pub(crate) struct Closing {
    /// Bütün tesislerin kayıtları, tesis sırasıyla.
    pub facilities: Vec<CompanyReport>,
    /// Bütün tesislerin girdi kayıtları, tesis sırasıyla; her tesiste türün girdi
    /// sırasıyla (girdisiz türde boş). Gönderinin `Route.plant`'ı bu listedeki
    /// yerdir (tesisin bölgedeki sırası), `Route.good` da girdiyi seçer.
    pub materials: Vec<Vec<MaterialsReport>>,
    /// Pazarlar ve mal başına dış satış bölge kaydındadır.
    pub region: RegionReport,
}

/// Hanelere satan tesisin satışı: talep, malın beslediği ihtiyacın hanelerin
/// parasının yettiği kısmıdır (`essentials_bps`); arz beslemeyen malın hane
/// alıcısı yoktur.
fn household_sale(
    plant: &PlantDesk,
    society: &StepReport,
    region: Region,
) -> Result<Sold, CompanyError> {
    let i = region.index();
    let needed = (plant.feeds).map_or(0, |feed| {
        society.wellbeing[i].needs[feed.need() as usize].needed
    });
    let demand = market::demand(needed, society.income[i].essentials_bps)?;
    sell(plant, needed, demand)
}

/// Haneler tesisin stoğundan, paralarının yettiği kadar, tesisin fiyatıyla alır.
fn sell(plant: &PlantDesk, needed: u64, demand: u64) -> Result<Sold, CompanyError> {
    let company = &plant.desk.company;
    let sold = demand.min(company.stock);
    Ok(Sold {
        needed,
        sale: Sale {
            demand,
            sold,
            money: mul(sold, company.price)?,
        },
    })
}

/// Üretim girdilerin en kıtının yettiği kadardır; her girdiden gereken harcanır.
/// Sipariş girdi başına, beklenen talebin o girdiye düşeniyle ve kendi kalan
/// stoğuyla; para girdilere sipariş değeriyle bölünür.
fn cook(
    plant: &PlantDesk,
    staffing: Staffing,
    sold: Sold,
    rules: &TypeRules,
) -> Result<Kitchen, CompanyError> {
    let desk = &plant.desk;
    let allowed = market::allowed(&plant.inputs, &plant.materials)?;
    let shift = work(desk, staffing, sold, allowed, rules)?;
    let budget = shift.cash.saturating_sub(next_payroll(desk)?);
    let expected = desk.company.expected_demand;
    let bins = inputs::bins(
        (&plant.inputs, &plant.materials),
        (shift.made, shift.missing),
        (expected, budget, &plant.input_prices),
        rules,
    )?;
    Ok(Kitchen { bins, shift })
}

/// Gıda tesisi, sonra ham madde şirketi.
fn teams(opening: &Opening) -> Result<Vec<Team>, CompanyError> {
    opening.desks().map(team).collect()
}

fn team(desk: &Desk) -> Result<Team, CompanyError> {
    Ok(Team {
        jobs: desk.plan.jobs,
        premium_bps: pay::paid_premium(&desk.now)?,
        carry: desk.company.move_carry,
        part: desk.company.staff_part,
    })
}

/// `staff`, tesislerin ve ham madde şirketinin işçileridir.
fn sides(opening: &Opening, staff: &[u64], others: u64) -> Vec<Side> {
    let companies = opening.desks().zip(staff).map(|(desk, workers)| Side {
        workers: *workers,
        wage: desk.now.wage,
    });
    let other = Side {
        workers: others,
        wage: opening.shared.other_wage,
    };
    companies.chain([other]).collect()
}

fn next_payroll(desk: &Desk) -> Result<u64, CompanyError> {
    mul(desk.plan.jobs, desk.now.wage)
}

/// Malını tesislere satan tesisin satışı. Kıtlık için dışarıdan alınan miktar
/// yerel talepte kalır; böylece yerel şirket toparlanabilir. Dışarıya satışta
/// yalnız gerçekleşen kısım talep sayılır.
fn trade_sale(deal: &RegionDeal) -> Result<Sold, CompanyError> {
    let Purchase { units, paid } = deal.exported;
    let (mut demand, mut sold, mut money) = (units, units, paid);
    for deal in &deal.deals {
        let local = (deal.ordered.checked_sub(deal.cheap))
            .ok_or(CompanyError::Inconsistent("ucuz alım siparişten fazla"))?;
        demand = add(demand, local)?;
        sold = add(sold, deal.local.units)?;
        money = add(money, deal.local.paid)?;
    }
    Ok(Sold {
        needed: demand,
        sale: Sale {
            demand,
            sold,
            money,
        },
    })
}

/// Bir tüketim malının bölgedeki pazarı: hanelerin tesisten aldığı ve
/// ödedikleri; satılabilecek, tesisin ay başı stoğudur.
fn describe_market(plant: &PlantDesk, sold: &Sold) -> Result<MarketReport, CompanyError> {
    let company = &plant.desk.company;
    Ok(MarketReport {
        good: plant.kind,
        needed: sold.needed,
        demand: sold.sale.demand,
        sold: sold.sale.sold,
        available: company.stock,
        price: company.price,
        paid: mul(sold.sale.sold, company.price)?,
    })
}

/// `exported`, mal başına dış satış; `markets`, hanelere satan tesislerin
/// pazarları; `(others, pay_balance)`, ay ortasındaki diğer işçiler ve maaş hesabı.
fn describe_region(
    opening: &Opening,
    (others, pay_balance): (u64, i64),
    markets: Vec<MarketReport>,
    exported: Vec<u64>,
) -> RegionReport {
    RegionReport {
        other_posts: opening.shared.other_posts,
        other_staff: others,
        other_wage: opening.shared.other_wage,
        average_wage: opening.average_wage,
        pay_balance,
        basket: opening.shared.basket,
        essentials: opening.shared.essentials,
        exported,
        markets,
    }
}

/// Satış ve onun geldiği ihtiyaç (ham maddede sipariş).
#[derive(Debug, Clone, Copy)]
struct Sold {
    needed: u64,
    sale: Sale,
}

/// Satıştan üretime kadar olan kısım.
#[derive(Debug)]
struct Shift {
    needed: u64,
    sale: Sale,
    staffing: Staffing,
    wages: u64,
    inputs: u64,
    purchases: u64,
    made: u64,
    missing: u64,
    /// Üretimden sonraki stok ve kasa.
    stock: u64,
    cash: u64,
}

impl Shift {
    /// Ham madde alışverişinin ödemesi.
    fn pay(self, purchases: u64) -> Result<Self, CompanyError> {
        let cash = (self.cash.checked_sub(purchases))
            .ok_or(CompanyError::Inconsistent("kasa ham maddeye yetmiyor"))?;
        Ok(Self {
            purchases,
            cash,
            ..self
        })
    }
}

/// Satış geliri → maaşlar → üretim ve dış girdiler.
fn work(
    desk: &Desk,
    staffing: Staffing,
    sold: Sold,
    materials: u64,
    rules: &TypeRules,
) -> Result<Shift, CompanyError> {
    let Desk { company, now, .. } = desk;
    let Sold { needed, sale, .. } = sold;
    let wages = mul(staffing.staff, now.wage)?;
    // İş sayısı kasaya göre sınırlı olduğu için maaş her zaman ödenir.
    let cash = add(company.cash, sale.money)?
        .checked_sub(wages)
        .ok_or(CompanyError::Inconsistent("kasa maaşa yetmiyor"))?;
    let left = (company.stock.checked_sub(sale.sold))
        .ok_or(CompanyError::Inconsistent("satış stoktan fazla"))?;
    // Girdiden önce gelecek ayın maaşı ayrılır; yoksa kasa boşalınca kadro
    // bir anda dağılır ve yeniden kurulması yıllar sürer.
    let spare = cash.saturating_sub(next_payroll(desk)?);
    let output = market::produce(company, now, staffing.staff, left, spare, materials, rules)?;
    let inputs = mul(output.made, now.outside_cost)?;
    Ok(Shift {
        needed,
        sale,
        staffing,
        wages,
        inputs,
        purchases: 0,
        made: output.made,
        missing: output.missing,
        stock: add(left, output.made)?,
        cash: cash - inputs,
    })
}

#[derive(Debug)]
struct Spending {
    company: Company,
    construction: u64,
    grant: u64,
    returned: u64,
    payout: u64,
    closed_places: u64,
    /// Bu ay biten yapım.
    opened: Option<Project>,
}

/// Önce iş yerleri, sonra sahiplerin payı. `money`: kasa, yedek ve aylık maaş.
/// `held`, tesisin (gıda ya da ham madde) ay başındaki defteridir: büyüme adımı
/// önce firmalara sunulur (ay sonunda `wanted`), kimse kurdurmazsa tesis ertesi ay
/// kendi kasasıyla büyür; kaldırılan seviyeler kaldırma sırasına uyar.
fn spend(
    company: &Company,
    (cash, reserve, payroll): (u64, u64, u64),
    profit: i64,
    (place_value, month): (u64, u32),
    held: &Holdings,
    rules: &CompanyRules,
) -> Result<Spending, CompanyError> {
    let (built, opened) = build(company)?;
    // Bu ay dış parayla kurtarılan tesis firmanın parasını kullanmaz.
    let is_rescued = company.last_takeover == Some(month);
    let started = match built.grant {
        Some(granted) if !is_rescued => granted_project(&built, granted, place_value, rules)?,
        None if built.wanted.is_some() => {
            finance::expansion(&built, cash, reserve, place_value, month, rules)?
        }
        Some(_) | None => None,
    };
    let construction = started.map_or(0, |(_, cost)| cost);
    // Firmanın parası yalnız onun yapımına gider; kalan bütünüyle ona döner.
    let offered = built.grant.map_or(0, |g| g.money);
    let grant = if built.grant.is_some() {
        construction
    } else {
        0
    };
    let returned = offered - grant;
    let closed_places = closing(&built, opened, held, rules)?;
    let cash = add(cash, grant)? - construction;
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
    let next = Company {
        cash: cash - payout,
        capacity: built.capacity - closed_places,
        project: started.map(|(project, _)| project).or(built.project),
        streaks,
        grant: None,
        wanted: None,
        ..built
    };
    let wanted = finance::wanted_places(&next, month, rules)?;
    Ok(Spending {
        company: Company { wanted, ..next },
        construction,
        grant,
        returned,
        payout,
        closed_places,
        opened,
    })
}

/// Kaldırılacak iş yerleri: boş kalan tam seviyeler, kaldırma sırasının izin
/// verdiği kadar (bu ay biten seviyeler deftere eklendikten sonra).
fn closing(
    built: &Company,
    opened: Option<Project>,
    held: &Holdings,
    rules: &CompanyRules,
) -> Result<u64, CompanyError> {
    let places = finance::closing_places(built, built.jobs, rules)?;
    let levels = |places: u64| {
        u32::try_from(places / built.level_places).map_err(|_| CompanyError::Overflow)
    };
    let new = opened.map_or(Ok(0), |p| levels(p.places))?;
    let grown = held.grown(opened.and_then(|p| p.firm), new)?;
    let (_, removed) = grown.shrunk(levels(places)?)?;
    mul(u64::from(removed), built.level_places)
}

/// Firmanın parasıyla yapım: o ayın iş yeri değeriyle, yalnız firmanın parasının
/// yettiği kadar tam seviye (tesisin kasası katılmaz). Biten seviyeler firmanındır.
fn granted_project(
    company: &Company,
    grant: Grant,
    place_value: u64,
    rules: &CompanyRules,
) -> Result<Option<(Project, u64)>, CompanyError> {
    let level_value = mul(place_value, company.level_places)?;
    let affordable = mul(
        grant.money.checked_div(level_value).unwrap_or(0),
        company.level_places,
    )?;
    let places = grant.places.min(affordable);
    if places == 0 || company.project.is_some() {
        return Ok(None);
    }
    let project = Project {
        places,
        months_left: rules.build_months,
        firm: Some(grant.firm),
    };
    Ok(Some((project, mul(places, place_value)?)))
}

/// Yapım bir ay ilerler; bitince iş yerleri açılır. Biten yapım da döner.
fn build(company: &Company) -> Result<(Company, Option<Project>), CompanyError> {
    let Some(project) = company.project else {
        return Ok((company.clone(), None));
    };
    let (capacity, rest, opened) = match project.months_left {
        0 | 1 => (add(company.capacity, project.places)?, None, Some(project)),
        months => {
            let rest = Project {
                months_left: months - 1,
                ..project
            };
            (company.capacity, Some(rest), None)
        }
    };
    let next = Company {
        capacity,
        project: rest,
        ..company.clone()
    };
    Ok((next, opened))
}

/// Ayın işçileri, stoku, kârı ve sayaçları; kasa ve iş yerleri sonra değişir.
fn record(
    company: &Company,
    plan: &Plan,
    shift: &Shift,
    profit: i64,
    rules: &TypeRules,
) -> Result<Company, CompanyError> {
    let streaks = plan::capacity_streaks(company, plan.needed, &plan.streaks, rules)?;
    let profits = std::array::from_fn(|i| match i {
        0 => profit,
        _ => company.profits[i - 1],
    });
    Ok(Company {
        jobs: plan.jobs,
        staff: shift.staffing.staff,
        move_carry: shift.staffing.carry,
        staff_part: shift.staffing.part,
        stock: shift.stock,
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
    rules: &CompanyRules,
) -> Result<Decision, CompanyError> {
    let is_short = staff < share(jobs, rules.min_fill_bps)?;
    Ok(match decision {
        Decision::Steady if is_short => Decision::NoWorkers,
        _ => decision,
    })
}

/// Ayın satış ve üretim kaydı; ödemeler ve yeni fiyat sonradan eklenir.
fn describe(desk: &Desk, shift: &Shift, values: Values) -> CompanyReport {
    let Desk {
        company, now, plan, ..
    } = desk;
    CompanyReport {
        decision: plan.decision,
        jobs_before: desk.jobs_before,
        jobs: plan.jobs,
        staff: shift.staffing.staff,
        needed_jobs: plan.needed,
        moved: shift.staffing.moved,
        needed: shift.needed,
        demand: shift.sale.demand,
        sold: shift.sale.sold,
        opening_stock: company.stock,
        produced: shift.made,
        harvest_bps: now.harvest_bps,
        wage: now.wage,
        premium_bps: company.premium_bps,
        pay_decision: desk.pay_decision,
        price: company.price,
        next_price: company.price,
        unit_cost: 0,
        sales: shift.sale.money,
        injection: desk.injection,
        wages: shift.wages,
        inputs: shift.inputs,
        purchases: shift.purchases,
        construction: 0,
        grant: 0,
        returned: 0,
        grant_firm: None,
        opened_places: 0,
        opened_for: None,
        payout: 0,
        closing_cash: shift.cash,
        profit: 0,
        stock_value: values.stock,
        place_value: values.place,
        closed_places: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finance::tests::{ready, rules};

    /// 100 seviyeli, bütünüyle bağımsız tesisin defteri.
    fn independent() -> Holdings {
        Holdings::independent(100).unwrap()
    }

    /// Yedeği ve maaşı ayrılmış gıda tesisinin (defterli) yapım harcaması.
    fn spent(company: &Company, cash: u64, reserve: u64, place_value: u64) -> Spending {
        let held = independent();
        spend(
            company,
            (cash, reserve, 1_000),
            0,
            (place_value, 24),
            &held,
            &rules(),
        )
        .unwrap()
    }

    /// Firma 3'ün 5 iş yerlik, 50 kuruşluk yapım parası.
    fn granted() -> Company {
        Company {
            grant: Some(Grant {
                places: 5,
                money: 50,
                firm: 3,
            }),
            ..ready()
        }
    }

    #[test]
    fn a_firm_paid_build_uses_only_the_firm_money_and_belongs_to_the_firm() {
        let s = spent(&granted(), 1_000, 0, 10);
        assert_eq!((s.construction, s.grant, s.returned), (50, 50, 0));
        let project = s.company.project.unwrap();
        assert_eq!((project.places, project.firm), (5, Some(3)));
        assert_eq!((s.company.grant, s.company.cash), (None, 1_000));
        // İş yeri pahalanınca daha az seviye kurulur; tesisin kasası katılmaz,
        // artan para bütünüyle firmaya döner.
        let dear = spent(&granted(), 1_000, 0, 12);
        assert_eq!((dear.construction, dear.grant, dear.returned), (48, 48, 2));
        assert_eq!(dear.company.project.map(|p| p.places), Some(4));
        assert_eq!(dear.company.cash, 1_000);
    }

    #[test]
    fn a_rescued_or_busy_plant_returns_the_whole_grant() {
        let rescued = Company {
            last_takeover: Some(24),
            ..granted()
        };
        let taken = spent(&rescued, 0, 0, 10);
        assert_eq!(
            (taken.construction, taken.grant, taken.returned),
            (0, 0, 50)
        );
        assert_eq!(taken.company.project, None);
        let building = Company {
            project: Some(Project {
                places: 1,
                months_left: 2,
                firm: None,
            }),
            ..granted()
        };
        let busy = spent(&building, 0, 0, 10);
        assert_eq!((busy.construction, busy.returned), (0, 50));
        let none = spent(&granted(), 0, 0, 11);
        assert_eq!((none.construction, none.returned), (44, 6));
        let poor = spent(&granted(), 0, 0, 51);
        assert_eq!(
            (poor.construction, poor.returned),
            (0, 50),
            "bir seviyeye yetmiyor"
        );
    }

    /// Büyüme adımı önce firmalara sunulur: tesis (gıda ya da ham madde, ikisi de
    /// bu yoldan) ay sonunda `wanted` ile büyümek ister, kendi kasasıyla ancak
    /// ertesi ay büyür; yeni seviyeler bağımsızdır.
    #[test]
    fn own_cash_growth_waits_one_month_for_the_firms() {
        let first = spent(&ready(), 1_000, 0, 10);
        assert_eq!((first.construction, first.company.project), (0, None));
        assert_eq!(first.company.wanted, Some(5));
        let offered = Company {
            wanted: Some(5),
            ..ready()
        };
        let next = spent(&offered, 1_000, 0, 10);
        assert_eq!(next.construction, 50);
        assert_eq!(next.company.project.map(|p| p.firm), Some(None));
        assert_eq!(next.company.wanted, None, "yapım sürerken istemez");
        assert_eq!(spent(&offered, 49, 0, 10).construction, 0, "kasa yetmiyor");
    }

    /// Biten yapımın seviyeleri parasını ödeyenindir; kayıt bunu söyler.
    #[test]
    fn a_finished_build_names_its_payer() {
        let ending = |firm| Company {
            project: Some(Project {
                places: 5,
                months_left: 1,
                firm,
            }),
            ..ready()
        };
        let s = spent(&ending(Some(2)), 0, 0, 10);
        assert_eq!(s.company.capacity, 105);
        assert_eq!(s.opened.map(|p| (p.places, p.firm)), Some((5, Some(2))));
        assert_eq!(
            spent(&ending(None), 0, 0, 10).opened.map(|p| p.firm),
            Some(None)
        );
    }

    /// Boş seviyeler kaldırma sırasına göre kaldırılır: en çok seviyede eşit iki
    /// firma varken bir seviye kaldırılamaz, iki seviye kaldırılır.
    #[test]
    fn closing_follows_the_removal_order() {
        let idle = |capacity| Company {
            capacity,
            streaks: Streaks {
                idle: 12,
                ..Streaks::default()
            },
            jobs: 1,
            ..ready()
        };
        let tied = Holdings::independent(2)
            .and_then(|h| h.transfer(0, 2))
            .unwrap();
        let tied = tied.grown(Some(1), 2).unwrap();
        let close = |company: &Company, held: &Holdings| {
            let money = (0, 0, 1_000);
            let s = spend(company, money, 0, (10, 24), held, &rules()).unwrap();
            s.closed_places
        };
        // 4 seviye, adım 1: iki eşit firmanın biri seçilemez.
        assert_eq!(close(&idle(4), &tied), 0);
        // 40 seviye, adım 2: her biri birer seviye kaybeder.
        let forty = Holdings::independent(20)
            .and_then(|h| h.transfer(0, 20))
            .unwrap()
            .grown(Some(1), 20)
            .unwrap();
        assert_eq!(close(&idle(40), &forty), 2);
        let mixed = Holdings::independent(38)
            .and_then(|h| h.transfer(0, 38))
            .unwrap()
            .grown(None, 2)
            .unwrap();
        assert_eq!(close(&idle(40), &mixed), 2);
        assert_eq!(close(&idle(40), &Holdings::independent(40).unwrap()), 2);
    }
}
