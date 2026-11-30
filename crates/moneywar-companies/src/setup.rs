//! Senaryo ile şirketler arasındaki bağlantı: ilk şirketler ve aylık girdiler.

use moneywar_society::{
    Job, MAX_REGION_POPULATION, MonthInput, Region, RegionInput, Scenario, State, Supply,
};

use crate::{
    Company, CompanyError, FoodRules,
    company::{PROFIT_MONTHS, Streaks, fill_rate, jobs_for, unit_cost},
    math::{BPS, add, first_share, mul, ratio, share},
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

/// Bir bölgenin hiç değişmeyen başlangıç değerleri.
#[derive(Debug, Clone)]
pub(crate) struct Setup {
    general_posts: u64,
    other_posts: u64,
    /// Sepetin ve temel ihtiyaçların gıda dışında kalan kısmı.
    basket: u64,
    basket_rest: u64,
    essentials_rest: u64,
    pub stock_value: u64,
    pub place_value: u64,
}

/// Bir bölgenin o ayki dış koşulları.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Conditions {
    /// Şirketin, diğer genel işlerin ve toplumun gördüğü ortalama maaş.
    pub wage: u64,
    pub other_wage: u64,
    pub average_wage: u64,
    pub input_cost: u64,
    pub other_posts: u64,
    /// Bu ayın verimi, normale göre.
    pub harvest_bps: u64,
    pub basket: u64,
    pub essentials: u64,
}

/// İlk ayın şirketi. `scenario` kuruş cinsindendir; `demand`, hanelerin ilk ay
/// parasının yettiği gıdadır.
pub(crate) fn start_company(
    scenario: &Scenario,
    state: &State,
    region: Region,
    demand: u64,
    rules: &FoodRules,
) -> Result<(Setup, Company), CompanyError> {
    let error = |reason| CompanyError::InvalidStart {
        region: region.name(),
        reason,
    };
    let economy = &scenario.region(region).economy;
    let (wage, general_posts) = (economy.wages[GENERAL], economy.posts[GENERAL]);
    let workers = state.labor(region).employed_in(Job::General);
    let fill = fill_rate(workers, general_posts, rules)?;
    let jobs = jobs_for(demand.div_ceil(rules.output_per_worker), fill)?;
    let other_posts = general_posts
        .checked_sub(jobs)
        .ok_or_else(|| error("gıda şirketinin işleri genel işlerden fazla"))?;
    let cost = unit_cost(wage, rules.input_cost, u64::from(BPS), rules)?;
    let price = add(cost, share(cost, rules.normal_margin_bps)?)?;
    let essentials_rest = economy
        .essentials_cost
        .checked_sub(price)
        .ok_or_else(|| error("gıda fiyatı temel ihtiyaçlardan pahalı"))?;
    if price == 0 {
        return Err(error("gıda fiyatı sıfır olamaz"));
    }
    let company = Company {
        staff: first_share(workers, jobs, other_posts, 0),
        ..found(jobs, demand, wage, price, fill, rules)?
    };
    let setup = Setup {
        general_posts,
        other_posts,
        basket: economy.basket,
        basket_rest: economy.basket - price,
        essentials_rest,
        stock_value: cost,
        place_value: mul(wage, u64::from(rules.place_cost_wages))?,
    };
    Ok((setup, company))
}

/// Henüz işçisi olmayan yeni şirket.
fn found(
    jobs: u64,
    demand: u64,
    wage: u64,
    price: u64,
    fill_bps: u64,
    rules: &FoodRules,
) -> Result<Company, CompanyError> {
    let full = u64::from(BPS);
    Ok(Company {
        cash: mul(mul(jobs, wage)?, u64::from(rules.start_cash_months))?,
        stock: add(demand, share(demand, rules.spare_stock_bps)?)?,
        jobs,
        staff: 0,
        capacity: ratio(jobs, full, u64::from(rules.start_use_bps))?.max(1),
        project: None,
        price,
        expected_demand: demand,
        expected_yield_bps: full,
        expected_fill_bps: fill_bps,
        premium_bps: 0,
        pay_balance: 0,
        move_carry: 0,
        streaks: Streaks::default(),
        profits: [0; PROFIT_MONTHS],
        last_takeover: None,
    })
}

impl Setup {
    /// `calm`, aynı ayın olaysız girdisidir; yalnız hasadı ölçmek için gerekir.
    /// Fiyat olayları, gıda dışı sepeti ve girdi maliyetini birlikte değiştirir.
    pub(crate) fn conditions(
        &self,
        input: &RegionInput,
        calm: &RegionInput,
        price: u64,
        rules: &FoodRules,
    ) -> Result<Conditions, CompanyError> {
        let economy = &input.economy;
        let index = |value| ratio(value, economy.basket, self.basket);
        let posts = economy.posts[GENERAL];
        let other_posts = match self.general_posts {
            0 => posts,
            all => ratio(posts, self.other_posts, all)?,
        };
        let harvest = (input.living.supplies[FOOD], calm.living.supplies[FOOD]);
        Ok(Conditions {
            // Şirketin primi `pay::set_wages` ile eklenir.
            wage: economy.wages[GENERAL],
            other_wage: economy.wages[GENERAL],
            average_wage: economy.wages[GENERAL],
            input_cost: index(rules.input_cost)?,
            other_posts,
            harvest_bps: match harvest {
                (_, 0) => u64::from(BPS),
                (now, normal) => ratio(now, u64::from(BPS), normal)?,
            },
            basket: add(index(self.basket_rest)?, price)?,
            essentials: add(index(self.essentials_rest)?, price)?,
        })
    }
}

/// Toplumun bu ayki girdisi: gıdayı, genel işlerin bir kısmını ve gıda
/// fiyatını şirketler belirler.
pub(crate) fn connect(
    input: &MonthInput,
    conditions: &[Conditions; Region::COUNT],
    jobs: &[u64; Region::COUNT],
    companies: &[Company; Region::COUNT],
) -> Result<MonthInput, CompanyError> {
    let mut result = input.clone();
    for (i, region) in result.regions.iter_mut().enumerate() {
        let now = &conditions[i];
        region.economy.posts[GENERAL] = add(now.other_posts, jobs[i])?;
        region.economy.wages[GENERAL] = now.average_wage;
        region.economy.basket = now.basket;
        region.economy.essentials_cost = now.essentials;
        region.living.supplies[FOOD] = companies[i].stock.min(MAX_REGION_POPULATION);
    }
    Ok(result)
}
