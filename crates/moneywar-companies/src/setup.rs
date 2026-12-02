//! Senaryo ile şirketler arasındaki bağlantı: ilk şirketler ve aylık girdiler.

use moneywar_society::{
    Job, MAX_REGION_POPULATION, MonthInput, Region, RegionInput, Scenario, State, Supply,
};

use crate::{
    Company, CompanyError, FoodRules, Materials,
    company::{
        Local, PROFIT_MONTHS, Plant, Streaks, core_cost, fill_rate, jobs_for, normal_price,
        unit_cost,
    },
    math::{BPS, add, mul, portions, ratio, share},
    month::Opening,
    rules::PlantRules,
    shop::ALL_POINTS,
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
    /// Yeni sahip şirketi çalıştırabilir mi? Gıda için yarım aylık ham madde
    /// gerekir: elindeki ve yerel stoktan beklenen talebe göre payı. Ham madde
    /// için hasat gerekir.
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
    let plants = (rules.food.market.plants.iter())
        .map(|plant| open_plant(&food, &raw, (demand, wage, food_cost), plant, &rules.food))
        .collect::<Result<Vec<_>, _>>()?;
    let jobs = plants.iter().map(|plant| plant.company.jobs);
    let jobs: Vec<u64> = jobs.chain([raw.jobs]).collect();
    let other_posts = (jobs.iter())
        .try_fold(0, |sum, jobs| add(sum, *jobs))
        .map(|jobs| general_posts.checked_sub(jobs))?
        .ok_or_else(|| error("şirketlerin işleri genel işlerden fazla"))?;
    let essentials_rest = (economy.essentials_cost.checked_sub(food.price))
        .ok_or_else(|| error("gıda fiyatı temel ihtiyaçlardan pahalı"))?;
    if food.price == 0 {
        return Err(error("gıda fiyatı sıfır olamaz"));
    }
    let sides: Vec<u64> = jobs.into_iter().chain([other_posts]).collect();
    let staff = portions(workers, &sides)?;
    let local = open_local(plants, &raw, &staff, &rules.food)?;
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

/// `whole`, bölgenin bütün talebine yeten tesistir. Her sayı tesisin
/// büyüklüğüne göre aşağı yuvarlanır; yoksa tesisler birlikte ondan büyük olurdu.
/// Ayın kullanımından sonra tam istenen ham madde yedeği kalır.
fn open_plant(
    whole: &Company,
    raw: &Company,
    (demand, wage, cost): (u64, u64, u64),
    plant: &PlantRules,
    rules: &FoodRules,
) -> Result<Plant, CompanyError> {
    let part = |value| share(value, plant.size_bps);
    let materials = add(demand, share(demand, rules.raw.spare_bps)?)?;
    // Çekirdek kadro tesisin boyuna bölünmez; her tesis kendi kadrosunu kurar.
    let core = rules.core_crew;
    let core_cash = mul(mul(core, wage)?, u64::from(rules.start_cash_months))?;
    let expected_demand = part(whole.expected_demand)?;
    let price = match core {
        0 => whole.price,
        _ => normal_price(add(cost, core_cost(wage, expected_demand, rules)?)?, rules)?,
    };
    Ok(Plant {
        company: Company {
            cash: add(part(whole.cash)?, core_cash)?,
            stock: part(whole.stock)?,
            jobs: add(part(whole.jobs)?, core)?,
            capacity: add(part(whole.capacity)?, core)?.max(1),
            expected_demand,
            price,
            ..whole.clone()
        },
        materials: Materials {
            stock: part(materials)?,
            cost: raw.price,
        },
        points: 0,
        input_bps: plant.input_bps,
        base_input_bps: plant.input_bps,
        was_short: false,
    })
}

/// Bölgenin işçileri ve müşterileri paylaştırılmış ilk hâli.
fn open_local(
    plants: Vec<Plant>,
    raw: &Company,
    staff: &[u64],
    rules: &FoodRules,
) -> Result<Local, CompanyError> {
    let customers = || (rules.market.plants.iter()).map(|p| u64::from(p.customers_bps));
    let all = customers().sum();
    let raw_staff = staff[plants.len()];
    let plants = (plants.into_iter().zip(customers()).zip(staff))
        .map(|((plant, customers), staff)| {
            let company = Company {
                staff: *staff,
                ..plant.company
            };
            Ok(Plant {
                company,
                points: ratio(ALL_POINTS, customers, all)?,
                ..plant
            })
        })
        .collect::<Result<_, CompanyError>>()?;
    Ok(Local {
        plants,
        raw: Company {
            staff: raw_staff,
            ..raw.clone()
        },
        shop: 0,
        price_balance: 0,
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
        staff_part: 0,
        streaks: Streaks::default(),
        profits: [0; PROFIT_MONTHS],
        last_takeover: None,
        by_firm: false,
        grant: None,
    };
    Ok((company, cost))
}

impl Setup {
    /// Gıda tesislerinin dış girdisinin bu ayki normal bedeli.
    pub(crate) fn outside_cost(
        &self,
        input: &RegionInput,
        rules: &Rulebook,
    ) -> Result<u64, CompanyError> {
        ratio(rules.food.input_cost, input.economy.basket, self.basket)
    }

    /// Bölgenin, tesislerin ve ham madde şirketinin koşulları. `price`,
    /// hanelerin ödediği ortalama gıda fiyatıdır. `calm`, aynı ayın olaysız
    /// girdisidir; yalnız hasadı ölçmek için gerekir. Hasat yalnız ham maddeyi
    /// etkiler. Fiyat olayları, gıda dışı sepeti ve dış girdileri değiştirir.
    /// Şirketlerin maaş primi sonra eklenir.
    pub(crate) fn conditions(
        &self,
        input: &RegionInput,
        calm: &RegionInput,
        (local, price): (&Local, u64),
        rules: &Rulebook,
    ) -> Result<(Shared, Vec<Conditions>, Conditions), CompanyError> {
        let economy = &input.economy;
        let index = |value| ratio(value, economy.basket, self.basket);
        let posts = economy.posts[GENERAL];
        let wage = economy.wages[GENERAL];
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
        let outside_cost = index(rules.raw.input_cost)?;
        let raw = Conditions {
            wage,
            other_wage: wage,
            input_cost: outside_cost,
            outside_cost,
            harvest_bps,
            has_materials: true,
            material_price: 0,
            can_restart: harvest_bps > 0,
        };
        let outside_cost = index(rules.food.input_cost)?;
        let all = (local.plants.iter())
            .try_fold(0, |sum, plant| add(sum, plant.company.expected_demand))?;
        let plants = (local.plants.iter())
            .map(|plant| plant_conditions(plant, (outside_cost, wage), &local.raw, all))
            .collect::<Result<_, _>>()?;
        Ok((shared, plants, raw))
    }
}

/// `expected`, bölgedeki tesislerin beklediği toplam taleptir.
fn plant_conditions(
    plant: &Plant,
    (outside_cost, wage): (u64, u64),
    raw: &Company,
    expected: u64,
) -> Result<Conditions, CompanyError> {
    let Plant {
        company, materials, ..
    } = plant;
    let demand = company.expected_demand;
    let local = match expected {
        0 => raw.stock,
        all => ratio(raw.stock, demand, all)?,
    };
    let outside_cost = share(outside_cost, plant.input_bps)?;
    Ok(Conditions {
        wage,
        other_wage: wage,
        input_cost: add(outside_cost, materials.cost)?,
        outside_cost,
        harvest_bps: BPS.into(),
        has_materials: materials.stock >= demand,
        material_price: raw.price,
        can_restart: add(materials.stock, local)? >= demand / 2,
    })
}

/// Toplumun bu ayki girdisi: gıdayı, genel işlerin bir kısmını, ortalama maaşı
/// ve gıda fiyatını şirketler belirler.
pub(crate) fn connect(
    input: &MonthInput,
    openings: &[Opening; Region::COUNT],
) -> Result<MonthInput, CompanyError> {
    let mut result = input.clone();
    for (region, opening) in result.regions.iter_mut().zip(openings) {
        let shared = &opening.shared;
        let jobs = (opening.plants.iter()).try_fold(opening.raw.plan.jobs, |sum, plant| {
            add(sum, plant.desk.plan.jobs)
        })?;
        region.economy.posts[GENERAL] = add(shared.other_posts, jobs)?;
        region.economy.wages[GENERAL] = opening.average_wage;
        region.economy.basket = shared.basket;
        region.economy.essentials_cost = shared.essentials;
        region.living.supplies[FOOD] = opening.food.min(MAX_REGION_POPULATION);
    }
    Ok(result)
}
