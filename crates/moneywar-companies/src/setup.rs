//! Senaryo ile şirketler arasındaki bağlantı: ilk şirketler ve aylık girdiler.

use moneywar_society::{
    Job, MAX_REGION_POPULATION, MonthInput, Region, RegionInput, Scenario, State, Supply,
};

use crate::{
    Company, CompanyError, FoodRules, Materials,
    company::{Local, PROFIT_MONTHS, Streaks, fill_rate, jobs_for, normal_price, unit_cost},
    math::{BPS, add, mul, ratio, share, split},
    month::Opening,
};

const KURUS: u64 = 100;
const GENERAL: usize = Job::General as usize;
const FOOD: usize = Supply::Food as usize;

/// Senaryonun bütün para değerlerini 100 katına çıkarır; gıda fiyatı böylece
/// küçük adımlarla değişebilir.
#[must_use]
pub fn in_kurus(scenario: &Scenario) -> Scenario {
    let money = |value: u64| value.saturating_mul(KURUS);
    let mut result = scenario.clone();
    for region in &mut result.regions {
        let e = &mut region.economy;
        e.wages = e.wages.map(money);
        e.craft.wage = money(e.craft.wage);
        e.craft.apprentice_wage = money(e.craft.apprentice_wage);
        e.basket = money(e.basket);
        e.essentials_cost = money(e.essentials_cost);
        e.support.unemployed = money(e.support.unemployed);
        e.support.inactive = money(e.support.inactive);
        e.support.child = money(e.support.child);
        e.support.elderly = money(e.support.elderly);
    }
    if let Some(away) = &mut result.work_elsewhere {
        away.travel_cost = money(away.travel_cost);
        away.min_gain = money(away.min_gain);
    }
    result
}

/// Gıda ve ham madde şirketinin kuralları; ikincisi bölgenin toprağına göredir.
#[derive(Debug, Clone)]
pub(crate) struct Rulebook {
    pub food: FoodRules,
    pub raw: FoodRules,
}

impl Rulebook {
    pub(crate) fn new(rules: &FoodRules, region: Region) -> Result<Self, CompanyError> {
        Ok(Self {
            food: rules.clone(),
            raw: rules.for_raw(region)?,
        })
    }
}

/// Bir şirketin stokunun ve iş yerlerinin sabit birim değerleri.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Values {
    pub stock: u64,
    pub place: u64,
}

/// Bir bölgenin hiç değişmeyen başlangıç değerleri.
#[derive(Debug, Clone)]
pub(crate) struct Setup {
    general_posts: u64,
    other_posts: u64,
    /// Sepetin ve temel ihtiyaçların gıda dışında kalan kısmı.
    basket: u64,
    basket_rest: u64,
    essentials_rest: u64,
    pub food: Values,
    pub raw: Values,
    /// Gıda şirketinin elindeki ham maddenin birim değeri.
    pub material_value: u64,
}

/// Bir bölgenin o ayki ortak koşulları.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shared {
    pub other_posts: u64,
    pub other_wage: u64,
    pub basket: u64,
    pub essentials: u64,
}

/// Bir şirketin o ayki koşulları.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Conditions {
    pub wage: u64,
    pub other_wage: u64,
    /// Bir birim malın bütün girdisi; gıdada ham madde dahil.
    pub input_cost: u64,
    /// Girdinin dış tedarikçiye ödenen kısmı.
    pub outside_cost: u64,
    /// Bu ayın verimi, normale göre.
    pub harvest_bps: u64,
    /// Elde en az bir aylık ham madde var mı? Ham madde şirketinde hep evet.
    pub has_materials: bool,
    /// Ham maddenin yerel fiyatı; ham madde şirketinde sıfır.
    pub material_price: u64,
    /// Yeni sahip şirketi çalıştırabilir mi? Gıda için bölgede en az yarım
    /// aylık ham madde, ham madde için hasat gerekir.
    pub can_restart: bool,
}

/// Bölgenin ilk ayı. `scenario` kuruş cinsindendir; `demand`, hanelerin ilk ay
/// parasının yettiği gıdadır.
pub(crate) fn start_local(
    scenario: &Scenario,
    state: &State,
    region: Region,
    demand: u64,
    rules: &Rulebook,
) -> Result<(Setup, Local), CompanyError> {
    let error = |reason| CompanyError::InvalidStart {
        region: region.name(),
        reason,
    };
    let economy = &scenario.region(region).economy;
    let (wage, general_posts) = (economy.wages[GENERAL], economy.posts[GENERAL]);
    let workers = state.labor(region).employed_in(Job::General);
    let fill = fill_rate(workers, general_posts, &rules.food)?;

    let (raw, raw_cost) = found(demand, wage, rules.raw.input_cost, fill, &rules.raw)?;
    let input_cost = add(rules.food.input_cost, raw.price)?;
    let (food, food_cost) = found(demand, wage, input_cost, fill, &rules.food)?;
    let other_posts = (general_posts.checked_sub(add(food.jobs, raw.jobs)?))
        .ok_or_else(|| error("şirketlerin işleri genel işlerden fazla"))?;
    let essentials_rest = (economy.essentials_cost.checked_sub(food.price))
        .ok_or_else(|| error("gıda fiyatı temel ihtiyaçlardan pahalı"))?;
    if food.price == 0 {
        return Err(error("gıda fiyatı sıfır olamaz"));
    }
    let staff = split(workers, [food.jobs, raw.jobs, other_posts], 0)?;
    let local = open_local(&food, &raw, staff, demand, &rules.food)?;
    let place = mul(wage, u64::from(rules.food.place_cost_wages))?;
    let setup = Setup {
        general_posts,
        other_posts,
        basket: economy.basket,
        basket_rest: economy.basket - food.price,
        essentials_rest,
        food: Values {
            stock: food_cost,
            place,
        },
        raw: Values {
            stock: raw_cost,
            place,
        },
        material_value: raw.price,
    };
    Ok((setup, local))
}

/// İşçileri ve ilk ham maddesiyle bölgenin iki şirketi. Ayın kullanımından
/// sonra tam istenen ham madde yedeği kalır.
fn open_local(
    food: &Company,
    raw: &Company,
    staff: [u64; 3],
    demand: u64,
    rules: &FoodRules,
) -> Result<Local, CompanyError> {
    let materials = Materials {
        stock: add(demand, share(demand, rules.raw.spare_bps)?)?,
        cost: raw.price,
    };
    Ok(Local {
        food: Company {
            staff: staff[0],
            ..food.clone()
        },
        raw: Company {
            staff: staff[1],
            ..raw.clone()
        },
        materials,
        pay_balance: 0,
    })
}

/// Henüz işçisi olmayan yeni şirket ve bir birim malının maliyeti.
fn found(
    demand: u64,
    wage: u64,
    input_cost: u64,
    fill_bps: u64,
    rules: &FoodRules,
) -> Result<(Company, u64), CompanyError> {
    let full = u64::from(BPS);
    let jobs = jobs_for(demand.div_ceil(rules.output_per_worker), fill_bps)?;
    let cost = unit_cost(wage, input_cost, full, rules)?;
    let company = Company {
        cash: mul(mul(jobs, wage)?, u64::from(rules.start_cash_months))?,
        stock: add(demand, share(demand, rules.spare_stock_bps)?)?,
        jobs,
        staff: 0,
        capacity: ratio(jobs, full, u64::from(rules.start_use_bps))?.max(1),
        project: None,
        price: normal_price(cost, rules)?,
        expected_demand: demand,
        expected_yield_bps: full,
        expected_fill_bps: fill_bps,
        premium_bps: 0,
        move_carry: 0,
        streaks: Streaks::default(),
        profits: [0; PROFIT_MONTHS],
        last_takeover: None,
    };
    Ok((company, cost))
}

impl Setup {
    /// Bölgenin ve iki şirketin koşulları. `calm`, aynı ayın olaysız
    /// girdisidir; yalnız hasadı ölçmek için gerekir. Hasat yalnız ham maddeyi
    /// etkiler. Fiyat olayları, gıda dışı sepeti ve dış girdileri değiştirir.
    /// Şirketlerin maaş primi sonra eklenir.
    pub(crate) fn conditions(
        &self,
        input: &RegionInput,
        calm: &RegionInput,
        local: &Local,
        rules: &Rulebook,
    ) -> Result<(Shared, [Conditions; 2]), CompanyError> {
        let economy = &input.economy;
        let index = |value| ratio(value, economy.basket, self.basket);
        let posts = economy.posts[GENERAL];
        let wage = economy.wages[GENERAL];
        let price = local.food.price;
        let shared = Shared {
            other_posts: match self.general_posts {
                0 => posts,
                all => ratio(posts, self.other_posts, all)?,
            },
            other_wage: wage,
            basket: add(index(self.basket_rest)?, price)?,
            essentials: add(index(self.essentials_rest)?, price)?,
        };
        let full = u64::from(BPS);
        let harvest_bps = match (input.living.supplies[FOOD], calm.living.supplies[FOOD]) {
            (_, 0) => full,
            (now, normal) => ratio(now, full, normal)?,
        };
        let outside = [index(rules.food.input_cost)?, index(rules.raw.input_cost)?];
        let supply = add(local.materials.stock, local.raw.stock)?;
        let food = Conditions {
            wage,
            other_wage: wage,
            input_cost: add(outside[0], local.materials.cost)?,
            outside_cost: outside[0],
            harvest_bps: full,
            has_materials: local.materials.stock >= local.food.expected_demand,
            material_price: local.raw.price,
            can_restart: supply >= local.food.expected_demand / 2,
        };
        let raw = Conditions {
            input_cost: outside[1],
            outside_cost: outside[1],
            harvest_bps,
            has_materials: true,
            material_price: 0,
            can_restart: harvest_bps > 0,
            ..food
        };
        Ok((shared, [food, raw]))
    }
}

/// Toplumun bu ayki girdisi: gıdayı, genel işlerin bir kısmını, ortalama maaşı
/// ve gıda fiyatını şirketler belirler.
pub(crate) fn connect(
    input: &MonthInput,
    openings: &[Opening; Region::COUNT],
) -> Result<MonthInput, CompanyError> {
    let mut result = input.clone();
    for (region, opening) in result.regions.iter_mut().zip(openings) {
        let (shared, food) = (&opening.shared, &opening.food);
        let jobs = add(food.plan.jobs, opening.raw.plan.jobs)?;
        region.economy.posts[GENERAL] = add(shared.other_posts, jobs)?;
        region.economy.wages[GENERAL] = opening.average_wage;
        region.economy.basket = shared.basket;
        region.economy.essentials_cost = shared.essentials;
        region.living.supplies[FOOD] = food.company.stock.min(MAX_REGION_POPULATION);
    }
    Ok(result)
}
