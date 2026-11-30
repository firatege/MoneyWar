//! Bir bölgenin bir ayı.
//!
//! Sıra: maaş, el değiştirme ve kadro planı → (toplum) → gıda satışı, maaşlar
//! ve gıda üretimi → ham madde siparişi ve ticareti → ham madde üretimi → iki şirketin
//! yatırımı, kâr payı, fiyatı ve beklentileri.

use moneywar_society::{Need, Region, RegionInput, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, Decision, FoodRules, Materials, MaterialsReport,
    PayDecision, Project, RegionReport,
    company::{Local, Streaks},
    finance,
    market::{self, Order, Sale},
    math::{add, mul, share},
    pay::{self, Side},
    plan::{self, Plan, count},
    setup::{Conditions, Rulebook, Setup, Shared, Values},
    staff::{SIDES, Staffing, Team, Workers, assign, other_workers},
    trade::{Deal, Stall},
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

/// Bölgenin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct Opening {
    pub food: Desk,
    pub raw: Desk,
    pub shared: Shared,
    pub average_wage: u64,
    materials: Materials,
    pay_balance: i64,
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
        let (shared, [food, raw]) =
            (self.setup).conditions(inputs.0, inputs.1, local, self.rules)?;
        let food = self.open_desk(&local.food, food, &self.rules.food)?;
        let raw = self.open_desk(&local.raw, raw, &self.rules.raw)?;
        let staff = [local.food.staff, local.raw.staff];
        let others = other_workers(general, staff)?;
        let sides = sides([&food, &raw], staff, others, &shared);
        Ok(Opening {
            average_wage: pay::average_wage(&sides, local.pay_balance)?,
            food,
            raw,
            shared,
            materials: local.materials,
            pay_balance: local.pay_balance,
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

    /// İşçileri paylaştırır; gıda şirketi satar, maaş öder, üretir ve sipariş verir.
    pub(crate) fn make_food(
        &self,
        opening: &Opening,
        workers: &Workers,
        society: &StepReport,
    ) -> Result<Midmonth, CompanyError> {
        let Opening {
            food, raw, shared, ..
        } = opening;
        let rules = &self.rules.food;
        let teams = [team(food)?, team(raw)?];
        let posts = shared.other_posts;
        let staffing = assign(workers, &teams, posts, rules.move_bps, self.month)?;
        let staff = staffing.map(|s| s.staff);
        let others = other_workers(workers.total, staff)?;
        let sides = sides([food, raw], staff, others, shared);

        let i = self.region.index();
        let needed = society.wellbeing[i].needs[Need::Food as usize].needed;
        let sale = market::sell(&food.company, needed, society.income[i].essentials_bps)?;
        let sale = Sold { needed, sale };
        let shift = work(food, staffing[0], sale, opening.materials.stock, rules)?;
        let left = opening.materials.stock - shift.made;
        let budget = shift.cash.saturating_sub(next_payroll(food)?);
        Ok(Midmonth {
            order: market::order(food.company.expected_demand, left, budget, rules)?,
            food: shift,
            raw_staffing: staffing[1],
            others,
            materials_left: left,
            pay_balance: pay::close_balance(opening.pay_balance, opening.average_wage, &sides)?,
        })
    }

    /// Ham madde satılır ve üretilir; iki şirket de ayı kapatır.
    pub(crate) fn close(
        &self,
        opening: &Opening,
        middle: Midmonth,
        deal: &Deal,
    ) -> Result<(Local, Closing), CompanyError> {
        let (setup, rules) = (self.setup, self.rules);
        let paid = add(add(deal.local.paid, deal.imported.paid)?, deal.freight)?;
        let bought = add(deal.local.units, deal.imported.units)?;
        let materials = restocked(opening, &middle, bought, paid)?;
        let sale = raw_sale(&middle.order, deal)?;
        let raw = work(
            &opening.raw,
            middle.raw_staffing,
            sale,
            u64::MAX,
            &rules.raw,
        )?;
        let value = setup.material_value;
        let described = describe_materials(opening, &middle, deal, &materials, value)?;
        let report = describe_region(opening, &middle, described);
        // Gelecek fiyat, en son alınan ham maddenin maliyetine dayanır.
        let now = Conditions {
            input_cost: add(opening.food.now.outside_cost, materials.cost)?,
            ..opening.food.now
        };
        let change = (opening.materials.stock, materials.stock, value);
        let food = middle.food.pay(paid)?;
        let food = self.settle(
            &opening.food,
            &food,
            (&now, change),
            setup.food,
            &rules.food,
        )?;
        let same = (&opening.raw.now, (0, 0, 0));
        let raw = self.settle(&opening.raw, &raw, same, setup.raw, &rules.raw)?;
        let local = Local {
            food: food.0,
            raw: raw.0,
            materials,
            pay_balance: middle.pay_balance,
        };
        let closing = Closing {
            food: food.1,
            raw: raw.1,
            region: report,
        };
        Ok((local, closing))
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

/// Gıda üretiminden sonra, ham madde alışverişinden önce.
#[derive(Debug)]
pub(crate) struct Midmonth {
    pub order: Order,
    food: Shift,
    raw_staffing: Staffing,
    others: u64,
    materials_left: u64,
    pay_balance: i64,
}

/// Bölgenin ay sonu kayıtları.
#[derive(Debug)]
pub(crate) struct Closing {
    pub food: CompanyReport,
    pub raw: CompanyReport,
    pub region: RegionReport,
}

fn team(desk: &Desk) -> Result<Team, CompanyError> {
    Ok(Team {
        jobs: desk.plan.jobs,
        premium_bps: pay::paid_premium(&desk.now)?,
        carry: desk.company.move_carry,
    })
}

fn sides(desks: [&Desk; 2], staff: [u64; 2], others: u64, shared: &Shared) -> [Side; SIDES] {
    let [food, raw] = [0, 1].map(|i| Side {
        workers: staff[i],
        wage: desks[i].now.wage,
    });
    let other = Side {
        workers: others,
        wage: shared.other_wage,
    };
    [food, raw, other]
}

fn next_payroll(desk: &Desk) -> Result<u64, CompanyError> {
    mul(desk.plan.jobs, desk.now.wage)
}

/// Bölgenin, ticaret kararlarında kullanılan ay başı fiyatı ve stoğu.
/// Kıtlıkta ödenebilecek en yüksek fiyat, gıda fiyatından diğer girdi çıkınca
/// kalandır.
pub(crate) fn stall(opening: &Opening, middle: &Midmonth) -> Stall {
    let (food, raw) = (&opening.food, &opening.raw.company);
    Stall {
        price: raw.price,
        stock: raw.stock,
        order: middle.order,
        highest: food.company.price.saturating_sub(food.now.outside_cost),
    }
}

/// Alımdan sonraki ham madde. Hiç alınmadıysa son maliyet geçerli kalır.
fn restocked(
    opening: &Opening,
    middle: &Midmonth,
    units: u64,
    paid: u64,
) -> Result<Materials, CompanyError> {
    Ok(Materials {
        stock: add(middle.materials_left, units)?,
        cost: match units {
            0 => opening.materials.cost,
            _ => paid.div_ceil(units),
        },
    })
}

/// Ham madde şirketinin satışı. Kıtlık için dışarıdan alınan miktar yerel
/// talepte kalır; böylece yerel şirket toparlanabilir. Dışarıya satışta yalnız
/// gerçekleşen kısım talep sayılır.
fn raw_sale(order: &Order, deal: &Deal) -> Result<Sold, CompanyError> {
    let local = (order.units.checked_sub(deal.cheap))
        .ok_or(CompanyError::Inconsistent("ucuz alım siparişten fazla"))?;
    let demand = add(local, deal.exported.units)?;
    Ok(Sold {
        needed: demand,
        sale: Sale {
            demand,
            sold: add(deal.local.units, deal.exported.units)?,
            money: add(deal.local.paid, deal.exported.paid)?,
        },
    })
}

fn describe_materials(
    opening: &Opening,
    middle: &Midmonth,
    deal: &Deal,
    closing: &Materials,
    value: u64,
) -> Result<MaterialsReport, CompanyError> {
    Ok(MaterialsReport {
        opening: opening.materials.stock,
        used: middle.food.made,
        missing: middle.food.missing,
        ordered: middle.order.units,
        bought: add(deal.local.units, deal.imported.units)?,
        imported: deal.imported.units,
        cheap: deal.cheap,
        exported: deal.exported.units,
        import_cost: deal.imported.paid,
        freight: deal.freight,
        reason: deal.reason,
        closing: closing.stock,
        cost: closing.cost,
        value,
    })
}

fn describe_region(
    opening: &Opening,
    middle: &Midmonth,
    materials: MaterialsReport,
) -> RegionReport {
    RegionReport {
        other_posts: opening.shared.other_posts,
        other_staff: middle.others,
        other_wage: opening.shared.other_wage,
        average_wage: opening.average_wage,
        pay_balance: middle.pay_balance,
        basket: opening.shared.basket,
        essentials: opening.shared.essentials,
        materials,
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
    rules: &FoodRules,
) -> Result<Shift, CompanyError> {
    let Desk { company, now, .. } = desk;
    let Sold { needed, sale } = sold;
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
    let started = finance::expansion(&built, cash, reserve, place_value, month, rules)?;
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
        payout: 0,
        closing_cash: shift.cash,
        profit: 0,
        stock_value: values.stock,
        place_value: values.place,
        closed_places: 0,
    }
}
