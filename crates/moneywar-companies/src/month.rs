//! Bir bölgenin bir ayı.
//!
//! Sıra: müşterilerin seçimi, maaş, el değiştirme ve kadro planı → (toplum) →
//! gıda satışı, maaşlar ve gıda üretimi → ham madde siparişi ve ticareti → ham
//! madde üretimi → şirketlerin yatırımı, kâr payı, fiyatı ve beklentileri.

use moneywar_society::{Need, Region, RegionInput, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, Decision, FoodRules, Grant, MarketReport, Materials,
    MaterialsReport, PayDecision, Plant, PlantReport, Project, RegionReport,
    company::{Local, Streaks},
    finance,
    market::{self, Order, Purchase, Sale},
    math::{add, mul, ratio_up, share, sum},
    pay::{self, Side},
    plan::{self, Plan, count},
    setup::{Conditions, Rulebook, Setup, Shared, Values},
    shop::{self, Delivery, Stand},
    staff::{Staffing, Team, Workers, assign, other_workers},
    trade::{Buyer, Deal, RegionDeal, Stall},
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

/// Bir gıda tesisinin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct PlantDesk {
    pub desk: Desk,
    materials: Materials,
    /// Bu ayki seçimden sonraki pay.
    points: u64,
    input_bps: u32,
    base_input_bps: u32,
}

/// Bölgenin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct Opening {
    pub plants: Vec<PlantDesk>,
    pub raw: Desk,
    pub shared: Shared,
    pub average_wage: u64,
    /// Hanelerin bu ay alabileceği gıda ve göreceği ortalama fiyat.
    pub food: u64,
    price: u64,
    shop: u64,
    price_balance: i64,
    pay_balance: i64,
}

impl Opening {
    /// Tesisler, sonra ham madde şirketi.
    fn desks(&self) -> impl Iterator<Item = &Desk> {
        let plants = self.plants.iter().map(|plant| &plant.desk);
        plants.chain([&self.raw])
    }
}

/// Hesapların, her bölge için hiç değişmeyen kısmı.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Office<'a> {
    pub region: Region,
    pub setup: &'a Setup,
    pub rules: &'a Rulebook,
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
        let rules = &self.rules.food;
        let points = shop::choose(&stands(local), &rules.market)?;
        let price = average_price(local, &points)?;
        let (shared, plants, raw) =
            (self.setup).conditions(inputs.0, inputs.1, (local, price), self.rules)?;
        let plants = (local.plants.iter().zip(plants).zip(points))
            .map(|((plant, now), points)| {
                Ok(PlantDesk {
                    desk: self.open_desk(&plant.company, now, rules)?,
                    materials: plant.materials,
                    points,
                    input_bps: plant.input_bps,
                    base_input_bps: plant.base_input_bps,
                })
            })
            .collect::<Result<_, CompanyError>>()?;
        let opening = Opening {
            plants,
            raw: self.open_desk(&local.raw, raw, &self.rules.raw)?,
            shared,
            average_wage: 0,
            food: local.food()?,
            price,
            shop: local.shop,
            price_balance: local.price_balance,
            pay_balance: local.pay_balance,
        };
        let staff = local.staff();
        let sides = sides(&opening, &staff, other_workers(general, &staff)?);
        Ok(Opening {
            average_wage: pay::average_wage(&sides, local.pay_balance)?,
            ..opening
        })
    }

    /// Maaş → el değiştirme → kadro planı.
    fn open_desk(
        &self,
        old: &Company,
        now: Conditions,
        rules: &FoodRules,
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

    /// İşçileri paylaştırır; tesisler satar, maaş öder, üretir ve sipariş verir.
    pub(crate) fn make_food(
        &self,
        opening: &Opening,
        workers: &Workers,
        society: &StepReport,
    ) -> Result<Midmonth, CompanyError> {
        let rules = &self.rules.food;
        let teams = teams(opening)?;
        let posts = opening.shared.other_posts;
        let staffing = assign(workers, &teams, posts, rules.move_bps)?;
        let staff: Vec<u64> = staffing.iter().map(|s| s.staff).collect();
        let others = other_workers(workers.total, &staff)?;
        let sides = sides(opening, &staff, others);

        let i = self.region.index();
        let needed = society.wellbeing[i].needs[Need::Food as usize].needed;
        let demand = market::demand(needed, society.income[i].essentials_bps)?;
        let plants: Vec<_> = (opening.plants.iter())
            .map(|plant| (plant.points, plant.desk.company.stock))
            .collect();
        let trade = shop::deliver(demand, opening.shop, &plants)?;
        let market = describe_market(opening, needed, demand, &trade)?;
        let points = (plants.iter()).try_fold(0, |sum, (points, _)| add(sum, *points))?;
        let kitchens = (opening.plants.iter().zip(&trade.deliveries).zip(&staffing))
            .map(|((plant, delivery), staffing)| {
                let needed = ratio_up(needed, plant.points, points)?;
                let sold = delivered(plant, needed, delivery)?;
                cook(plant, *staffing, sold, rules)
            })
            .collect::<Result<_, CompanyError>>()?;
        let raw_staffing = (staffing.last().copied())
            .ok_or(CompanyError::Inconsistent("ham madde şirketi eksik"))?;
        Ok(Midmonth {
            kitchens,
            raw_staffing,
            others,
            market,
            pay_balance: pay::close_balance(opening.pay_balance, opening.average_wage, &sides)?,
        })
    }

    /// Ham madde satılır ve üretilir; bütün şirketler ayı kapatır.
    pub(crate) fn close(
        &self,
        opening: &Opening,
        middle: Midmonth,
        deal: &RegionDeal,
    ) -> Result<(Local, Closing), CompanyError> {
        let rules = &self.rules.raw;
        let sale = raw_sale(&middle, deal)?;
        let raw = work(&opening.raw, middle.raw_staffing, sale, u64::MAX, rules)?;
        let same = (&opening.raw.now, (0, 0, 0));
        let raw = self.settle(&opening.raw, &raw, same, self.setup.raw, rules)?;
        let region = describe_region(opening, &middle, deal);
        let closed = (opening.plants.iter().zip(middle.kitchens).zip(&deal.deals))
            .map(|((plant, kitchen), deal)| self.close_plant(plant, kitchen, deal))
            .collect::<Result<Vec<_>, _>>()?;
        let (plants, reports) = closed.into_iter().unzip();
        let local = Local {
            plants,
            raw: raw.0,
            shop: region.market.left,
            price_balance: region.market.balance,
            pay_balance: region.pay_balance,
        };
        let closing = Closing {
            plants: reports,
            raw: raw.1,
            region,
        };
        Ok((local, closing))
    }

    fn close_plant(
        &self,
        plant: &PlantDesk,
        kitchen: Kitchen,
        deal: &Deal,
    ) -> Result<(Plant, PlantReport), CompanyError> {
        let PlantDesk {
            desk, materials, ..
        } = plant;
        let value = self.setup.material_value;
        let paid = add(add(deal.local.paid, deal.imported.paid)?, deal.freight)?;
        let bought = add(deal.local.units, deal.imported.units)?;
        let closing = restocked(materials, kitchen.left, bought, paid)?;
        let report = describe_materials(materials, &kitchen, deal, &closing, value)?;
        // Gelecek fiyat, en son alınan ham maddenin maliyetine dayanır.
        let now = Conditions {
            input_cost: add(desk.now.outside_cost, closing.cost)?,
            ..desk.now
        };
        let change = (materials.stock, closing.stock, value);
        let shift = kitchen.shift.pay(paid)?;
        let (values, rules) = (self.setup.food, &self.rules.food);
        let (company, company_report) = self.settle(desk, &shift, (&now, change), values, rules)?;
        let next = Plant {
            company,
            materials: closing,
            points: plant.points,
            input_bps: plant.input_bps,
            base_input_bps: plant.base_input_bps,
            was_short: kitchen.was_short,
        };
        let report = PlantReport {
            company: company_report,
            materials: report,
            points: plant.points,
        };
        Ok((next, report))
    }

    /// Yatırım ve kâr payı → fiyat ve beklentiler. `later`, yeni fiyatın
    /// dayandığı koşullar ve ham madde stokundaki değişimdir.
    fn settle(
        &self,
        desk: &Desk,
        shift: &Shift,
        later: (&Conditions, (u64, u64, u64)),
        values: Values,
        rules: &FoodRules,
    ) -> Result<(Company, CompanyReport), CompanyError> {
        let Desk { company, plan, .. } = desk;
        let costs = add(add(shift.wages, shift.inputs)?, shift.purchases)?;
        let stocks = [(company.stock, shift.stock, values.stock), later.1];
        let profit = finance::profit(shift.sale.money, costs, &stocks)?;

        let updated = record(company, plan, shift, profit, rules)?;
        let payroll = next_payroll(desk)?;
        let reserve = Company::reserve(plan.jobs, desk.now.wage, rules)?;
        let money = (shift.cash, reserve, payroll);
        let spending = spend(&updated, money, profit, values.place, self.month, rules)?;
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

/// Bir tesisin, üretimden sonra ve ham madde alışverişinden önceki hâli.
#[derive(Debug)]
pub(crate) struct Kitchen {
    order: Order,
    shift: Shift,
    /// Üretimden kalan ham madde.
    left: u64,
    was_short: bool,
}

/// Gıda üretiminden sonra, ham madde alışverişinden önce.
#[derive(Debug)]
pub(crate) struct Midmonth {
    kitchens: Vec<Kitchen>,
    raw_staffing: Staffing,
    others: u64,
    market: MarketReport,
    pay_balance: i64,
}

/// Bölgenin ay sonu kayıtları.
#[derive(Debug)]
pub(crate) struct Closing {
    pub plants: Vec<PlantReport>,
    pub raw: CompanyReport,
    pub region: RegionReport,
}

fn stands(local: &Local) -> Vec<Stand> {
    let stand = |plant: &Plant| Stand {
        points: plant.points,
        price: plant.company.price,
        stock: plant.company.stock,
        was_short: plant.was_short,
        capacity: plant.company.capacity,
    };
    local.plants.iter().map(stand).collect()
}

/// Fiyat hesabı, tesislerin beklediği toplam satışa bölünerek kapatılır.
fn average_price(local: &Local, points: &[u64]) -> Result<u64, CompanyError> {
    let companies = || local.plants.iter().map(|plant| &plant.company);
    let prices: Vec<_> = (points.iter().copied())
        .zip(companies().map(|company| company.price))
        .collect();
    let units = companies().try_fold(0, |sum, company| add(sum, company.expected_demand))?;
    shop::average_price(&prices, units, local.price_balance)
}

/// `needed`, bölgenin ihtiyacından tesisin payıdır.
fn delivered(plant: &PlantDesk, needed: u64, delivery: &Delivery) -> Result<Sold, CompanyError> {
    Ok(Sold {
        needed,
        sale: Sale {
            demand: delivery.demand()?,
            sold: delivery.given,
            money: mul(delivery.given, plant.desk.company.price)?,
        },
        is_short: delivery.is_short,
    })
}

fn cook(
    plant: &PlantDesk,
    staffing: Staffing,
    sold: Sold,
    rules: &FoodRules,
) -> Result<Kitchen, CompanyError> {
    let desk = &plant.desk;
    let shift = work(desk, staffing, sold, plant.materials.stock, rules)?;
    let left = plant.materials.stock - shift.made;
    let budget = shift.cash.saturating_sub(next_payroll(desk)?);
    Ok(Kitchen {
        order: market::order(desk.company.expected_demand, left, budget, rules)?,
        shift,
        left,
        was_short: sold.is_short,
    })
}

/// Gıda tesisleri birbirinin dengidir; ham madde şirketi tektir.
fn teams(opening: &Opening) -> Result<Vec<Team>, CompanyError> {
    let jobs: Vec<u64> = (opening.plants.iter())
        .map(|plant| plant.desk.plan.jobs)
        .collect();
    let food_jobs = sum(&jobs)?;
    (opening.plants.iter())
        .map(|plant| team(&plant.desk, food_jobs))
        .chain([team(&opening.raw, opening.raw.plan.jobs)])
        .collect()
}

fn team(desk: &Desk, peer_jobs: u64) -> Result<Team, CompanyError> {
    Ok(Team {
        jobs: desk.plan.jobs,
        peer_jobs,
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

/// Bölgenin, ticaret kararlarında kullanılan ay başı fiyatı ve stoğu.
/// Kıtlıkta ödenebilecek en yüksek fiyat, tesisin gıda fiyatından diğer girdi
/// çıkınca kalandır.
pub(crate) fn stall(opening: &Opening, middle: &Midmonth) -> Stall {
    let raw = &opening.raw.company;
    let buyers = (opening.plants.iter().zip(&middle.kitchens)).map(|(plant, kitchen)| {
        let Desk { company, now, .. } = &plant.desk;
        Buyer {
            order: kitchen.order,
            highest: company.price.saturating_sub(now.outside_cost),
        }
    });
    Stall {
        price: raw.price,
        stock: raw.stock,
        buyers: buyers.collect(),
    }
}

/// Alımdan sonraki ham madde. Hiç alınmadıysa son maliyet geçerli kalır.
fn restocked(
    opening: &Materials,
    left: u64,
    units: u64,
    paid: u64,
) -> Result<Materials, CompanyError> {
    Ok(Materials {
        stock: add(left, units)?,
        cost: match units {
            0 => opening.cost,
            _ => paid.div_ceil(units),
        },
    })
}

/// Ham madde şirketinin satışı. Kıtlık için dışarıdan alınan miktar yerel
/// talepte kalır; böylece yerel şirket toparlanabilir. Dışarıya satışta yalnız
/// gerçekleşen kısım talep sayılır.
fn raw_sale(middle: &Midmonth, deal: &RegionDeal) -> Result<Sold, CompanyError> {
    let Purchase { units, paid } = deal.exported;
    let (mut demand, mut sold, mut money) = (units, units, paid);
    for (kitchen, deal) in middle.kitchens.iter().zip(&deal.deals) {
        let local = (kitchen.order.units.checked_sub(deal.cheap))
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
        is_short: false,
    })
}

fn describe_materials(
    opening: &Materials,
    kitchen: &Kitchen,
    deal: &Deal,
    closing: &Materials,
    value: u64,
) -> Result<MaterialsReport, CompanyError> {
    Ok(MaterialsReport {
        opening: opening.stock,
        used: kitchen.shift.made,
        missing: kitchen.shift.missing,
        ordered: kitchen.order.units,
        bought: add(deal.local.units, deal.imported.units)?,
        imported: deal.imported.units,
        cheap: deal.cheap,
        import_cost: deal.imported.paid,
        freight: deal.freight,
        reason: deal.reason,
        closing: closing.stock,
        cost: closing.cost,
        value,
    })
}

/// Haneler ortalama fiyatı, dükkân tesislere kendi fiyatlarını öder; fark
/// fiyat hesabında kalır.
fn describe_market(
    opening: &Opening,
    needed: u64,
    demand: u64,
    trade: &shop::Trade,
) -> Result<MarketReport, CompanyError> {
    let paid = mul(trade.sold, opening.price)?;
    let due = (opening.plants.iter().zip(&trade.deliveries))
        .try_fold(0, |sum, (plant, delivery)| {
            add(sum, mul(delivery.given, plant.desk.company.price)?)
        })?;
    let balance = i128::from(opening.price_balance) + i128::from(paid) - i128::from(due);
    Ok(MarketReport {
        needed,
        demand,
        sold: trade.sold,
        available: opening.food,
        left: trade.left,
        price: opening.price,
        paid,
        balance: i64::try_from(balance).map_err(|_| CompanyError::Overflow)?,
    })
}

fn describe_region(opening: &Opening, middle: &Midmonth, deal: &RegionDeal) -> RegionReport {
    RegionReport {
        other_posts: opening.shared.other_posts,
        other_staff: middle.others,
        other_wage: opening.shared.other_wage,
        average_wage: opening.average_wage,
        pay_balance: middle.pay_balance,
        basket: opening.shared.basket,
        essentials: opening.shared.essentials,
        exported: deal.exported.units,
        market: middle.market.clone(),
    }
}

/// Satış ve onun geldiği ihtiyaç (ham maddede sipariş).
#[derive(Debug, Clone, Copy)]
struct Sold {
    needed: u64,
    sale: Sale,
    /// Tesisin stoğu kendi payına yetmedi; ham maddede kullanılmaz.
    is_short: bool,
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
    rules: &FoodRules,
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
}

/// Önce iş yerleri, sonra sahiplerin payı. `money`: kasa, yedek ve aylık maaş.
fn spend(
    company: &Company,
    (cash, reserve, payroll): (u64, u64, u64),
    profit: i64,
    place_value: u64,
    month: u32,
    rules: &FoodRules,
) -> Result<Spending, CompanyError> {
    let built = build(company)?;
    let started = match built.grant {
        // El değiştiren tesis firmanın parasını kullanmaz.
        Some(granted) if built.by_firm => {
            granted_project(&built, granted, (cash, reserve), place_value, rules)?
        }
        Some(_) => None,
        None if built.by_firm => None,
        None => finance::expansion(&built, cash, reserve, place_value, month, rules)?,
    };
    // Yapım başlamazsa pay firmaya geri döner.
    let offered = built.grant.map_or(0, |g| g.money);
    let (grant, returned) = match (built.grant, started) {
        (Some(_), Some(_)) => (offered, 0),
        _ => (0, offered),
    };
    let cash = add(cash, grant)?;
    let construction = started.map_or(0, |(_, cost)| cost);
    let closed_places = finance::closing_places(&built, built.jobs, rules)?;
    let cash = cash - construction;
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
            grant: None,
            ..built
        },
        construction,
        grant,
        returned,
        payout,
        closed_places,
    })
}

/// Firmanın parasıyla yapım: o ayın iş yeri değeriyle, pay ve tesisin yedek
/// üstü kasasının yettiği kadar. Artan pay tesiste kalır.
fn granted_project(
    company: &Company,
    grant: Grant,
    (cash, reserve): (u64, u64),
    place_value: u64,
    rules: &FoodRules,
) -> Result<Option<(Project, u64)>, CompanyError> {
    let money = add(grant.money, cash.saturating_sub(reserve))?;
    let affordable = money.checked_div(place_value).unwrap_or(0);
    let places = grant.places.min(affordable);
    if places == 0 || company.project.is_some() {
        return Ok(None);
    }
    let project = Project {
        places,
        months_left: rules.build_months,
    };
    Ok(Some((project, mul(places, place_value)?)))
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

/// Ayın işçileri, stoku, kârı ve sayaçları; kasa ve iş yerleri sonra değişir.
fn record(
    company: &Company,
    plan: &Plan,
    shift: &Shift,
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
    rules: &FoodRules,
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

    /// Kasası boş, yedeği ve maaşı ayrılmış şirketin yapım harcaması.
    fn spent(company: &Company, cash: u64, reserve: u64, place_value: u64) -> Spending {
        spend(
            company,
            (cash, reserve, 1_000),
            0,
            place_value,
            24,
            &rules(),
        )
        .unwrap()
    }

    fn granted(by_firm: bool) -> Company {
        Company {
            by_firm,
            grant: Some(Grant {
                places: 5,
                money: 50,
            }),
            ..ready()
        }
    }

    #[test]
    fn a_firm_plant_builds_with_the_grant() {
        let s = spent(&granted(true), 0, 0, 10);
        assert_eq!((s.construction, s.grant, s.returned), (50, 50, 0));
        assert_eq!(s.company.project.map(|p| p.places), Some(5));
        assert_eq!(s.company.grant, None);
        // Firmanın tesisi payı olmadan kendi parasıyla büyümez.
        let own = Company {
            by_firm: true,
            ..ready()
        };
        assert_eq!(spent(&own, 1_000, 0, 10).construction, 0);
    }

    #[test]
    fn a_taken_over_or_busy_plant_returns_the_grant() {
        let taken = spent(&granted(false), 0, 0, 10);
        assert_eq!(
            (taken.construction, taken.grant, taken.returned),
            (0, 0, 50)
        );
        assert_eq!(taken.company.project, None);
        let building = Company {
            project: Some(Project {
                places: 1,
                months_left: 2,
            }),
            ..granted(true)
        };
        let busy = spent(&building, 0, 0, 10);
        assert_eq!((busy.construction, busy.returned), (0, 50));
    }

    /// İş yeri pahalanırsa fark tesisin yedek üstü kasasından çıkar, yedekten değil.
    #[test]
    fn a_dearer_place_never_eats_the_reserve() {
        let enough = spent(&granted(true), 30, 20, 12);
        assert_eq!((enough.construction, enough.company.cash), (60, 20));
        let short = spent(&granted(true), 30, 25, 12);
        assert_eq!((short.construction, short.company.cash), (48, 32));
        assert_eq!(short.company.project.map(|p| p.places), Some(4));
    }
}
