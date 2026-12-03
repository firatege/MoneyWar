//! Senaryo ile şirketler arasındaki bağlantı: ilk şirketler ve aylık girdiler.

use moneywar_society::{
    Job, MAX_REGION_POPULATION, MonthInput, Region, RegionInput, Scenario, State, StepReport,
};

use crate::{
    Company, CompanyError, CompanyRules, Kind, Materials,
    company::{
        Local, PROFIT_MONTHS, Plant, Streaks, core_cost, fill_rate, jobs_for, normal_price,
        unit_cost,
    },
    holdings::levelled,
    kinds::TypeRules,
    kinds::{FacilityType, Feed, Input, JobKind, Types},
    market,
    math::{BPS, add, mul, portions, ratio, share},
    month::Opening,
};

const KURUS: u64 = 100;
const GENERAL: usize = Job::General as usize;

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

/// Bir bölgenin kuralları: bütün türlerin ortak kuralları ve tür başına bir kural
/// kopyası (verim, dış girdi ve çekirdek kadro türün; tarlada verim bölgenin
/// toprağına göre).
#[derive(Debug, Clone)]
pub(crate) struct Rulebook {
    pub common: CompanyRules,
    types: Vec<TypeRules>,
}

impl Rulebook {
    pub(crate) fn new(
        rules: &CompanyRules,
        types: &Types,
        region: Region,
    ) -> Result<Self, CompanyError> {
        Ok(Self {
            common: rules.clone(),
            types: (types.all())
                .map(|t| t.rules(rules, region))
                .collect::<Result<_, _>>()?,
        })
    }

    /// `kind` türünden tesisin kuralları.
    pub(crate) fn of(&self, kind: Kind) -> Result<&TypeRules, CompanyError> {
        (self.types.get(kind.index())).ok_or(CompanyError::Inconsistent("türün kuralı yok"))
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
    /// Tür başına, tür numarasıyla.
    values: Vec<Values>,
    /// Mal başına (malı üreten türün numarasıyla), girdi olarak tutulan bir
    /// birimin sabit değeri: malın başlangıç fiyatı.
    material_values: Vec<u64>,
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
    /// Bir birim malın fiyata giren bütün girdisi; girdi malları dahil
    /// (`Σ miktar_i × maliyet_i`, girdi başına yukarı yuvarlanır). Dış
    /// girdi burada tesisin kendi bedeliyledir (`priced_outside_cost`): firma
    /// verimi fiyatı, işe alma ve maaş kararlarını değiştirmez.
    pub input_cost: u64,
    /// Girdinin dış tedarikçiye gerçekten ödenen kısmı: seviye ağırlıklı firma
    /// verimiyle. Yalnız harcamada (üretim, kurtarma parası) kullanılır.
    pub outside_cost: u64,
    /// Dış girdinin tesisin kendi bedeliyle birim maliyeti; fiyatın dayanağı.
    pub priced_outside_cost: u64,
    /// Bu ayın verimi, normale göre.
    pub harvest_bps: u64,
    /// Her girdiden en az bir aylık stok var mı? Girdisiz türde hep evet.
    pub has_materials: bool,
    /// Bir birim çıktının girdilerinin yerel fiyatı (`Σ miktar_i × fiyat_i`,
    /// girdi başına yukarı yuvarlanır); girdisiz türde sıfır.
    pub material_price: u64,
    /// Yeni sahip şirketi çalıştırabilir mi? Girdi kullanan tesiste her girdiden
    /// yarım aylık gerekir: elindeki ve yerel üreticinin stoğu, beklenen talebe
    /// göre. Ham madde için hasat gerekir.
    pub can_restart: bool,
}

/// Bölgenin ilk ayı. `scenario` kuruş cinsindendir; `first`, toplumun olaysız
/// ilk ayıdır. Tesisler zincir boyunca kurulur (`start_demands`): önce girdi
/// üreten türler (en derin katman), çünkü alıcının birim maliyeti girdisinin
/// başlangıç fiyatını içerir. Temel ihtiyaçtaki payı verilen türün dış girdi
/// bedeli bu bölgede paydan kurulur (`calibrate`); dönen kurallar bunu taşır.
pub(crate) fn start_local(
    scenario: &Scenario,
    state: &State,
    region: Region,
    first: &StepReport,
    (rules, types): (&Rulebook, &Types),
) -> Result<(Setup, Local, Rulebook), CompanyError> {
    let error = |reason| CompanyError::InvalidStart {
        region: region.name(),
        reason,
    };
    let (economy, living) = (
        &scenario.region(region).economy,
        &scenario.region(region).living,
    );
    let (wage, general_posts) = (economy.wages[GENERAL], economy.posts[GENERAL]);
    let workers = state.labor(region).employed_in(Job::General);
    let fill = fill_rate(workers, general_posts, &rules.common)?;
    let demands = start_demands(types, first, region)?;
    let mut opened: Vec<Option<(Opened, TypeRules)>> = vec![None; types.len()];
    for kind in types.work_order()?.iter().rev().flatten() {
        let t = types.get(*kind)?;
        let inputs = (t.inputs.iter())
            .map(|input| {
                let maker = (opened.get(input.good.index()).and_then(Option::as_ref))
                    .ok_or(CompanyError::Inconsistent("girdinin üreticisi kurulmadı"))?;
                Ok((*input, maker.0.plant.company.price))
            })
            .collect::<Result<Vec<_>, CompanyError>>()?;
        let own = rules.of(*kind)?;
        let own = match t.essentials_bps {
            None => own.clone(),
            Some(bps) => TypeRules {
                input_cost: calibrate(share(economy.essentials_cost, bps)?, wage, &inputs, own)?
                    .ok_or_else(|| {
                        error("temel ihtiyaçtaki pay, tesisin kendi maliyetine yetmiyor")
                    })?,
                ..own.clone()
            },
        };
        let at = kind.index();
        let plant = open_type((t, &own), &inputs, (demands[at], wage, fill))?;
        opened[at] = Some((plant, own));
    }
    let (opened, own): (Vec<Opened>, Vec<TypeRules>) = (opened.into_iter())
        .collect::<Option<Vec<_>>>()
        .ok_or(CompanyError::Inconsistent("tür kurulmadı"))?
        .into_iter()
        .unzip();
    let jobs: Vec<u64> = opened.iter().map(|o| o.plant.company.jobs).collect();
    let other_posts = (jobs.iter())
        .try_fold(0, |sum, jobs| add(sum, *jobs))
        .map(|jobs| general_posts.checked_sub(jobs))?
        .ok_or_else(|| error("şirketlerin işleri genel işlerden fazla"))?;
    // Arz besleyen malların kişi başı bedeli (fiyat × kişi başı ihtiyaç),
    // bütün tesisin başlangıç fiyatıyla.
    let fed: Vec<u64> = (types.all().zip(&opened))
        .filter_map(|(t, o)| {
            t.feeds
                .map(|feed| per_person(feed, o.whole_price, living.cold_bps))
        })
        .collect::<Result<_, _>>()?;
    let fed_cost = fed.iter().try_fold(0, |sum, price| add(sum, *price))?;
    let essentials_rest = (economy.essentials_cost.checked_sub(fed_cost))
        .ok_or_else(|| error("arz besleyen malların fiyatı temel ihtiyaçlardan pahalı"))?;
    if (types.all().zip(&opened)).any(|(t, o)| t.feeds.is_some() && o.whole_price == 0) {
        return Err(error("arz besleyen malın fiyatı sıfır olamaz"));
    }
    let basket_rest = (economy.basket.checked_sub(fed_cost))
        .ok_or_else(|| error("arz besleyen malların fiyatı sepetten pahalı"))?;
    let sides: Vec<u64> = jobs.into_iter().chain([other_posts]).collect();
    let staff = portions(workers, &sides)?;
    let place = mul(wage, u64::from(rules.common.place_cost_wages))?;
    let setup = Setup {
        general_posts,
        other_posts,
        basket: economy.basket,
        basket_rest,
        essentials_rest,
        values: (opened.iter())
            .map(|o| Values {
                stock: o.cost,
                place,
            })
            .collect(),
        material_values: opened.iter().map(|o| o.plant.company.price).collect(),
    };
    let facilities = opened.into_iter().map(|o| o.plant).collect();
    let local = open_local(facilities, &staff)?;
    let book = Rulebook {
        common: rules.common.clone(),
        types: own,
    };
    Ok((setup, local, book))
}

/// Arz besleyen bir malın kişi başı bedeli: fiyat × kişi başı ihtiyaç
/// (`Feed::per_person_bps`; gıdada fiyatın kendisi).
pub(crate) fn per_person(feed: Feed, price: u64, cold_bps: u32) -> Result<u64, CompanyError> {
    ratio(price, feed.per_person_bps(cold_bps), u64::from(BPS))
}

/// Temel ihtiyaçtaki payı verilen türün bu bölgedeki dış girdi bedeli: bütün
/// tesisin başlangıç fiyatı (`found`: normal kâr payıyla birim maliyet)
/// `target`'ı aşmayan en büyük bedel. İşçilik ve girdiler `target`'a zaten
/// yetmiyorsa `None`. `inputs`, girdiler ve başlangıç fiyatlarıdır.
fn calibrate(
    target: u64,
    wage: u64,
    inputs: &[(Input, u64)],
    rules: &TypeRules,
) -> Result<Option<u64>, CompanyError> {
    let materials =
        (inputs.iter()).try_fold(0, |sum, (input, price)| add(sum, input.scale(*price)?))?;
    let base = unit_cost(wage, materials, u64::from(BPS), rules)?;
    let full = u64::from(BPS);
    let rough = ratio(target, full, add(full, u64::from(rules.normal_margin_bps))?)?;
    let fits = |cost: &u64| normal_price(*cost, rules).is_ok_and(|price| price <= target);
    let most = (rough..=target).take_while(fits).last();
    Ok(most.and_then(|cost| cost.checked_sub(base)))
}

/// Oyun başında kurulan bir tesis, bölgenin bütün talebine yeten tesisin
/// fiyatı ve bir birim malının maliyeti.
#[derive(Debug, Clone)]
struct Opened {
    plant: Plant,
    whole_price: u64,
    cost: u64,
}

/// Türlerin başlangıç talebi, tür numarasıyla (3.12): tüketim malında
/// beslediği ihtiyacın ilk ay paranın yettiği kısmı (arz beslemeyen malda
/// sıfır); diğer mallarda, malı kullanan türlerin talebi × girdi miktarı.
/// Katmanlar sırasıyla hesaplanır: kullanıcının katmanı daha küçüktür.
pub(crate) fn start_demands(
    types: &Types,
    first: &StepReport,
    region: Region,
) -> Result<Vec<u64>, CompanyError> {
    let i = region.index();
    let mut demands = vec![0; types.len()];
    for kind in types.work_order()?.iter().flatten() {
        let t = types.get(*kind)?;
        let demand = match t.feeds {
            Some(feed) => {
                let needed = first.wellbeing[i].needs[feed.need() as usize].needed;
                market::demand(needed, first.income[i].essentials_bps)?
            }
            None => (types.all()).try_fold(0, |sum, user| {
                let Some(k) = user.input_of(*kind) else {
                    return Ok(sum);
                };
                add(sum, user.inputs[k].scale(demands[user.kind.index()])?)
            })?,
        };
        demands[kind.index()] = demand;
    }
    Ok(demands)
}

/// Bir türün tesisi: `inputs`, türün girdileri ve her birinin başlangıç
/// fiyatıdır; birim maliyet dış girdi + girdilerin bedelidir.
fn open_type(
    (t, rules): (&FacilityType, &TypeRules),
    inputs: &[(Input, u64)],
    (demand, wage, fill): (u64, u64, u64),
) -> Result<Opened, CompanyError> {
    let input_cost = (inputs.iter()).try_fold(rules.input_cost, |sum, (input, price)| {
        add(sum, input.scale(*price)?)
    })?;
    let (whole, cost) = found(demand, wage, input_cost, fill, rules)?;
    let plant = open_plant(t, &whole, inputs, (demand, wage, cost), rules)?;
    Ok(Opened {
        plant,
        whole_price: whole.price,
        cost,
    })
}

/// `whole`, bölgenin bütün talebine yeten tesistir. Her sayı tesisin
/// başlangıç boyuna göre aşağı yuvarlanır; yoksa tesisler birlikte ondan büyük
/// olurdu. Ayın kullanımından sonra her girdiden tam istenen yedek kalır.
/// `inputs`, türün girdileri ve her birinin başlangıç fiyatıdır; girdisiz
/// türde boştur. Kapasite tam seviyeye yuvarlanır.
fn open_plant(
    t: &FacilityType,
    whole: &Company,
    inputs: &[(Input, u64)],
    (demand, wage, cost): (u64, u64, u64),
    rules: &TypeRules,
) -> Result<Plant, CompanyError> {
    let part = |value| share(value, t.start.size_bps);
    let materials = (inputs.iter())
        .map(|(input, price)| {
            let needed = input.scale(demand)?;
            let stock = add(needed, share(needed, rules.orders.spare_bps)?)?;
            Ok(Materials {
                stock: part(stock)?,
                cost: *price,
            })
        })
        .collect::<Result<_, CompanyError>>()?;
    // Çekirdek kadro tesisin boyuna bölünmez; her tesis kendi kadrosunu kurar.
    let core = rules.core_crew;
    let core_cash = mul(mul(core, wage)?, u64::from(rules.start_cash_months))?;
    let expected_demand = part(whole.expected_demand)?;
    // Kapasite tam seviyeye yuvarlanır; seviye boyu tesisin kendi başlangıcından.
    let capacity = add(part(whole.capacity)?, core)?.max(1);
    let (level_places, capacity) = levelled(capacity, rules.level_bps)?;
    let price = match core {
        0 => whole.price,
        _ => normal_price(add(cost, core_cost(wage, expected_demand, rules)?)?, rules)?,
    };
    Ok(Plant {
        kind: t.kind,
        company: Company {
            cash: add(part(whole.cash)?, core_cash)?,
            stock: part(whole.stock)?,
            jobs: add(part(whole.jobs)?, core)?.min(capacity),
            capacity,
            level_places,
            expected_demand,
            price,
            ..whole.clone()
        },
        materials,
        input_bps: t.start.own_input_bps,
        base_input_bps: t.start.own_input_bps,
    })
}

/// Bölgenin işçileri paylaştırılmış ilk hâli. `facilities` ve `staff` tesis
/// sırasıyladır.
fn open_local(facilities: Vec<Plant>, staff: &[u64]) -> Result<Local, CompanyError> {
    let staffed = |plant: Plant, staff: &u64| Plant {
        company: Company {
            staff: *staff,
            ..plant.company
        },
        ..plant
    };
    let facilities = (facilities.into_iter().zip(staff))
        .map(|(plant, staff)| staffed(plant, staff))
        .collect();
    Local::new(facilities, 0)
}

/// Henüz işçisi olmayan yeni şirket ve bir birim malının maliyeti.
fn found(
    demand: u64,
    wage: u64,
    input_cost: u64,
    fill_bps: u64,
    rules: &TypeRules,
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
        // Seviye boyu `open_plant`'ta belirlenir.
        level_places: 1,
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
        wanted: None,
        grant: None,
    };
    Ok((company, cost))
}

#[cfg(test)]
impl Setup {
    /// Elle kurulan tür tablosu için: her türün malı ve iş yeri `value` değerinde.
    pub(crate) fn plain(types: usize, value: u64) -> Self {
        Self {
            general_posts: 0,
            other_posts: 0,
            basket: 1,
            basket_rest: 0,
            essentials_rest: 0,
            values: vec![
                Values {
                    stock: value,
                    place: value,
                };
                types
            ],
            material_values: vec![value; types],
        }
    }
}

impl Setup {
    /// Tesisin dış girdisinin bu ayki normal birim bedeli, tesisin türüne göre.
    pub(crate) fn outside_cost(
        &self,
        input: &RegionInput,
        rules: &Rulebook,
        kind: Kind,
    ) -> Result<u64, CompanyError> {
        ratio(
            rules.of(kind)?.input_cost,
            input.economy.basket,
            self.basket,
        )
    }

    /// Girdi olarak tutulan bir birim `good` malının değeri.
    pub(crate) fn material_value(&self, good: Kind) -> Result<u64, CompanyError> {
        (self.material_values.get(good.index()).copied())
            .ok_or(CompanyError::Inconsistent("malın değeri yok"))
    }

    /// `kind` türünden tesisin stoğunun ve iş yerlerinin birim değerleri.
    pub(crate) fn values(&self, kind: Kind) -> Result<Values, CompanyError> {
        (self.values.get(kind.index()).copied())
            .ok_or(CompanyError::Inconsistent("türün değeri yok"))
    }

    /// Bölgenin ve tesislerinin (tesis sırasıyla) koşulları. `inputs`, bu ayın
    /// girdisi ve aynı ayın olaysız hâlidir; olaysız girdi yalnız hasadı ölçmek
    /// için gerekir. Sepet ve temel ihtiyaçlar, arz besleyen malların tesis
    /// fiyatıyla (hanelerin ödediği), kişi başı ihtiyaçları kadar kurulur. Hasat yalnız hasat bağı olan türü
    /// etkiler. Fiyat olayları, üretilmeyen sepeti ve dış girdileri değiştirir.
    /// Şirketlerin maaş primi sonra eklenir.
    pub(crate) fn conditions(
        &self,
        (input, calm): (&RegionInput, &RegionInput),
        local: &Local,
        rules: &Rulebook,
        types: &Types,
    ) -> Result<(Shared, Vec<Conditions>), CompanyError> {
        let economy = &input.economy;
        let index = |value| ratio(value, economy.basket, self.basket);
        let posts = economy.posts[GENERAL];
        let wage = economy.wages[GENERAL];
        let cold = input.living.cold_bps;
        let fed =
            (local.facilities()).try_fold(0, |sum, plant| match types.get(plant.kind)?.feeds {
                Some(feed) => add(sum, per_person(feed, plant.company.price, cold)?),
                None => Ok(sum),
            })?;
        let shared = Shared {
            other_posts: match self.general_posts {
                0 => posts,
                all => ratio(posts, self.other_posts, all)?,
            },
            other_wage: wage,
            basket: add(index(self.basket_rest)?, fed)?,
            essentials: add(index(self.essentials_rest)?, fed)?,
        };
        let facilities = (local.facilities())
            .map(|plant| {
                let outside_cost = self.outside_cost(input, rules, plant.kind)?;
                let kind = types.get(plant.kind)?;
                let inputs = &kind.inputs;
                if inputs.is_empty() {
                    let harvest_bps = harvest(kind.yield_from, (input, calm))?;
                    return raw_conditions(plant, (outside_cost, wage), harvest_bps);
                }
                let makers = (inputs.iter())
                    .map(|input| {
                        let maker = (local.of(input.good))
                            .ok_or(CompanyError::Inconsistent("bölgede girdinin üreticisi yok"))?;
                        Ok(&maker.company)
                    })
                    .collect::<Result<Vec<_>, CompanyError>>()?;
                plant_conditions(plant, (outside_cost, wage), (inputs, &makers))
            })
            .collect::<Result<_, _>>()?;
        Ok((shared, facilities))
    }
}

/// Bu ayın verimi, normale göre: hasat bağının arzı, olaylı ÷ olaysız (bağ
/// yoksa ya da olaysız arz sıfırsa normal).
fn harvest(
    link: Option<Feed>,
    (input, calm): (&RegionInput, &RegionInput),
) -> Result<u64, CompanyError> {
    let full = u64::from(BPS);
    let Some(feed) = link else {
        return Ok(full);
    };
    let supply = feed.supply() as usize;
    match (input.living.supplies[supply], calm.living.supplies[supply]) {
        (_, 0) => Ok(full),
        (now, normal) => ratio(now, full, normal),
    }
}

/// Ham madde tesisinin bu ayki koşulları. Gıda tesisi gibi, fiyat tesisin kendi
/// dış girdi bedelinden kurulur; ödenen bedel seviye ağırlıklı firma verimiyledir.
fn raw_conditions(
    raw: &Plant,
    (outside_cost, wage): (u64, u64),
    harvest_bps: u64,
) -> Result<Conditions, CompanyError> {
    let priced_outside_cost = share(outside_cost, raw.base_input_bps)?;
    Ok(Conditions {
        wage,
        other_wage: wage,
        input_cost: priced_outside_cost,
        outside_cost: share(outside_cost, raw.input_bps)?,
        priced_outside_cost,
        harvest_bps,
        has_materials: true,
        material_price: 0,
        can_restart: harvest_bps > 0,
    })
}

/// Girdi kullanan tesisin bu ayki koşulları. `inputs` türün girdileri, `makers`
/// her girdinin yerel üreticisidir (aynı sırayla); yeniden başlamada üreticinin
/// bütün stoğu sayılır. Tek birimlik tek girdide: maliyet + son girdi maliyeti,
/// stok ≥ talep, (stok + üreticinin stoğu) ≥ talep / 2.
fn plant_conditions(
    plant: &Plant,
    (outside_cost, wage): (u64, u64),
    (inputs, makers): (&[Input], &[&Company]),
) -> Result<Conditions, CompanyError> {
    let Plant {
        company, materials, ..
    } = plant;
    if materials.len() != inputs.len() || makers.len() != inputs.len() {
        return Err(CompanyError::Inconsistent("girdi sayısı farklı"));
    }
    let demand = company.expected_demand;
    let priced_outside_cost = share(outside_cost, plant.base_input_bps)?;
    let (mut input_cost, mut price) = (priced_outside_cost, 0);
    let (mut has_materials, mut can_restart) = (true, true);
    for ((input, own), maker) in inputs.iter().zip(materials).zip(makers) {
        let needed = input.scale(demand)?;
        input_cost = add(input_cost, input.scale(own.cost)?)?;
        price = add(price, input.scale(maker.price)?)?;
        has_materials &= own.stock >= needed;
        can_restart &= add(own.stock, maker.stock)? >= needed / 2;
    }
    Ok(Conditions {
        wage,
        other_wage: wage,
        input_cost,
        outside_cost: share(outside_cost, plant.input_bps)?,
        priced_outside_cost,
        harvest_bps: BPS.into(),
        has_materials,
        material_price: price,
        can_restart,
    })
}

/// Toplumun bu ayki girdisi: arz besleyen malları (tesisin ay başı stoğu),
/// genel işlerin bir kısmını, ortalama maaşı, sepeti ve temel ihtiyaç bedelini
/// şirketler belirler. Hiçbir malın beslemediği arz senaryodan gelir.
pub(crate) fn connect(
    input: &MonthInput,
    openings: &[Opening; Region::COUNT],
) -> Result<MonthInput, CompanyError> {
    let mut result = input.clone();
    for (region, opening) in result.regions.iter_mut().zip(openings) {
        let shared = &opening.shared;
        let jobs = (opening.desks.iter())
            .filter(|plant| plant.job == JobKind::General)
            .try_fold(0, |sum, plant| add(sum, plant.desk.plan.jobs))?;
        region.economy.posts[GENERAL] = add(shared.other_posts, jobs)?;
        region.economy.wages[GENERAL] = opening.average_wage;
        region.economy.basket = shared.basket;
        region.economy.essentials_cost = shared.essentials;
        for plant in &opening.desks {
            if let Some(feed) = plant.feeds {
                let stock = plant.desk.company.stock.min(MAX_REGION_POPULATION);
                region.living.supplies[feed.supply() as usize] = stock;
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finance::tests::ready;

    /// Bugünkü gıda tesisinin tek girdisi: bir birim tahıl.
    fn grain() -> [Input; 1] {
        [Input {
            good: Kind::RAW,
            amount_bps: 10_000,
        }]
    }

    /// Fırın (un 1 + tuz 0,5), değirmen (tahıl 2 + tuz 0,2), tuz, tahıl; işçi
    /// başına 500 birim. `fed`: fırının malı gıda arzını besler mi?
    fn bakery_chain(fed: bool) -> Types {
        let mut list: Vec<FacilityType> = crate::kinds::tests::chain().all().cloned().collect();
        list[1].inputs.push(Input {
            good: Kind::at(2),
            amount_bps: 2_000,
        });
        for t in &mut list {
            t.output_per_worker = 500;
        }
        list[0].feeds = fed.then_some(Feed::Food);
        Types::from_list(list).unwrap()
    }

    /// Baseline'ın (kuruş) Ege'si ve toplumun olaysız ilk ayı.
    fn baseline() -> (Scenario, State, StepReport) {
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
        let scenario = in_kurus(&Scenario::from_json(json).unwrap());
        let state = State::new(&scenario).unwrap();
        let (_, first) =
            moneywar_society::step(&state, &scenario.without_events().input(1)).unwrap();
        (scenario, state, first)
    }

    /// Başlangıç talebi zincir boyunca: tüketim malında beslediği ihtiyacın
    /// paranın yettiği kısmı, diğerlerinde kullananların talebi × miktar (yukarı
    /// yuvarlanır). Arz beslemeyen zincirin bütün talebi sıfırdır.
    #[test]
    fn start_demand_flows_down_the_chain() {
        use moneywar_society::Need;
        let (_, _, first) = baseline();
        let i = Region::Ege.index();
        let needed = first.wellbeing[i].needs[Need::Food as usize].needed;
        let bread = market::demand(needed, first.income[i].essentials_bps).unwrap();
        let demands = start_demands(&bakery_chain(true), &first, Region::Ege).unwrap();
        let salt = bread.div_ceil(2) + bread.div_ceil(5);
        assert_eq!(demands, [bread, bread, salt, 2 * bread]);
        let none = start_demands(&bakery_chain(false), &first, Region::Ege).unwrap();
        assert_eq!(none, [0; 4]);
    }

    /// Temel ihtiyaçlardan ve sepetten yalnız arz besleyen malların başlangıç
    /// fiyatı düşülür; hiçbir mal beslemiyorsa ikisi de senaryonundur. Dört
    /// türlü zincirin tesisleri tür sırasıyla, girdi stoklarıyla kurulur.
    #[test]
    fn only_fed_goods_are_taken_out_of_the_essentials() {
        let (scenario, state, first) = baseline();
        let rules = crate::finance::tests::rules();
        let economy = &scenario.region(Region::Ege).economy;
        let start = |fed| {
            let types = bakery_chain(fed);
            let book = Rulebook::new(&rules, &types, Region::Ege).unwrap();
            let (setup, local, _) =
                start_local(&scenario, &state, Region::Ege, &first, (&book, &types)).unwrap();
            (setup, local)
        };
        let (setup, local) = start(true);
        let kinds: Vec<u64> = local.facilities().map(|p| p.kind.number()).collect();
        assert_eq!(kinds, [0, 1, 2, 3]);
        let inputs: Vec<usize> = local.facilities().map(|p| p.materials.len()).collect();
        assert_eq!(inputs, [2, 2, 0, 0]);
        let bread = setup.essentials_rest.abs_diff(economy.essentials_cost);
        assert!(bread > 0);
        assert_eq!(economy.basket - setup.basket_rest, bread, "aynı fiyat");
        let (unfed, _) = start(false);
        assert_eq!(unfed.essentials_rest, economy.essentials_cost);
        assert_eq!(unfed.basket_rest, economy.basket);
    }

    /// Fırın zincirinin yanına kömür ocağı (5) ve kömürden ısınma yakıtı yapan
    /// tesis (4, kömür 1,5) eklenir; yakıt ısınma arzını besler. `share`,
    /// yakıtın temel ihtiyaçtaki payı.
    fn heated_chain(share: Option<u32>) -> Types {
        let mut list: Vec<FacilityType> = bakery_chain(true).all().cloned().collect();
        let mut fuel = crate::kinds::tests::plain(4, &[(5, 15_000)]);
        fuel.output_per_worker = 500;
        fuel.feeds = Some(Feed::Heating);
        fuel.essentials_bps = share;
        let mut coal = crate::kinds::tests::plain(5, &[]);
        coal.output_per_worker = 500;
        list.extend([fuel, coal]);
        Types::from_list(list).unwrap()
    }

    /// `region` bölgesinde `types` zinciri baseline'da (soğukluk `cold`) kurulur.
    fn start_in(
        types: &Types,
        region: Region,
        cold: u32,
    ) -> Result<(Setup, Local, Rulebook), CompanyError> {
        let (mut scenario, state, first) = baseline();
        for r in &mut scenario.regions {
            r.living.cold_bps = cold;
        }
        let rules = crate::finance::tests::rules();
        let book = Rulebook::new(&rules, types, region).unwrap();
        start_local(&scenario, &state, region, &first, (&book, types))
    }

    /// Kişi başı ihtiyaç: gıda ve konutta bir birim, ısınmada soğukluk kadar
    /// (toplumun ⌈kişi × `cold_bps` / 10.000⌉ ihtiyacıyla aynı oran).
    #[test]
    fn each_fed_good_costs_its_need_per_person() {
        assert_eq!(Feed::Food.per_person_bps(9_000), 10_000);
        assert_eq!(Feed::Housing.per_person_bps(9_000), 10_000);
        assert_eq!(Feed::Heating.per_person_bps(9_000), 9_000);
        assert_eq!(per_person(Feed::Heating, 1_001, 5_000).unwrap(), 500);
        assert_eq!(per_person(Feed::Food, 1_001, 5_000).unwrap(), 1_001);
    }

    /// Isınma yakıtının kişi başı bedeli (fiyat × soğukluk) temel ihtiyaçtan ve
    /// sepetten düşülür, gıdanınki gibi; başlangıçta ikisi senaryonundur. Soğuk
    /// bölgede düşülen daha büyüktür.
    #[test]
    fn heating_is_taken_out_of_the_essentials_by_cold() {
        let (scenario, ..) = baseline();
        let economy = &scenario.region(Region::Ege).economy;
        let fed = |cold| {
            let (setup, local, _) = start_in(&heated_chain(None), Region::Ege, cold).unwrap();
            let bread = local.of(Kind::at(0)).unwrap();
            let fuel = local.of(Kind::at(4)).unwrap();
            assert_eq!(local.facilities().count(), 6);
            assert!(fuel.company.price > 0 && fuel.materials.len() == 1);
            (setup, bread.company.price, fuel.company.price)
        };
        let (warm, _, _) = fed(2_000);
        let (cold, _, _) = fed(9_000);
        let taken = |s: &Setup| economy.essentials_cost - s.essentials_rest;
        assert!(taken(&cold) > taken(&warm), "soğukta ısınma daha pahalı");
        for setup in [&warm, &cold] {
            assert_eq!(
                economy.basket - setup.basket_rest,
                taken(setup),
                "sepetten de aynısı"
            );
        }
        let (without, ..) = start_in(&bakery_chain(true), Region::Ege, 9_000).unwrap();
        assert!(taken(&cold) > taken(&without), "ısınma da düşüldü");
    }

    /// Payı verilen malın dış girdi bedeli, bütün tesisin başlangıç fiyatı
    /// payın fiyatını (temel ihtiyaç × pay) aşmayacak en büyük bedeldir; bölgenin
    /// kurallarına yazılır. Pay büyüdükçe fiyat ve bedel büyür; tesisin kendi
    /// maliyetine yetmeyen pay ve temel ihtiyaçtan büyük toplam reddedilir.
    #[test]
    fn a_share_sets_the_start_price_through_the_outside_cost() {
        let (scenario, ..) = baseline();
        let essentials = scenario.region(Region::Ege).economy.essentials_cost;
        let start = |share| start_in(&heated_chain(Some(share)), Region::Ege, 10_000);
        let (setup, _, book) = start(2_000).unwrap();
        let fuel = book.of(Kind::at(4)).unwrap();
        let target = essentials * 2_000 / 10_000;
        let (bread_only, ..) = start_in(&bakery_chain(true), Region::Ege, 10_000).unwrap();
        // Tam soğukta kişi başı ısınma bedeli, bütün tesisin fiyatıdır.
        let whole = bread_only.essentials_rest - setup.essentials_rest;
        assert!(whole <= target && whole + 2 >= target, "{whole} / {target}");
        assert_ne!(fuel.input_cost, 100, "dış bedel veriden değil, paydan");
        let (_, _, dear) = start(3_000).unwrap();
        assert!(dear.of(Kind::at(4)).unwrap().input_cost > fuel.input_cost);
        let untouched = book.of(Kind::at(0)).unwrap().input_cost;
        assert_eq!(untouched, 100, "payı olmayan tür veride kalır");
        assert!(matches!(start(1), Err(CompanyError::InvalidStart { .. })));
        assert!(matches!(
            start(10_000),
            Err(CompanyError::InvalidStart { .. })
        ));
    }

    /// Ayın temel ihtiyaç bedeli: endekslenmiş kalan + her arz besleyen malın
    /// tesis fiyatı × kişi başı ihtiyacı (ısınmada bu ayın soğukluğu).
    #[test]
    fn the_monthly_essentials_add_every_fed_good_by_its_need() {
        let (scenario, ..) = baseline();
        let types = heated_chain(None);
        let (setup, local, book) = start_in(&types, Region::Ege, 6_000).unwrap();
        let mut input = scenario.input(1).regions[Region::Ege.index()].clone();
        input.living.cold_bps = 6_000;
        let (shared, _) = setup
            .conditions((&input, &input), &local, &book, &types)
            .unwrap();
        let bread = local.of(Kind::at(0)).unwrap().company.price;
        let fuel = local.of(Kind::at(4)).unwrap().company.price;
        let rest = ratio(setup.essentials_rest, input.economy.basket, setup.basket).unwrap();
        assert_eq!(shared.essentials, rest + bread + fuel * 6_000 / 10_000);
        input.living.cold_bps = 3_000;
        let (half, _) = setup
            .conditions((&input, &input), &local, &book, &types)
            .unwrap();
        assert_eq!(half.essentials, rest + bread + fuel * 3_000 / 10_000);
    }

    /// Hasat bağı arzın olaylı ÷ olaysız oranıdır; bağ yoksa ya da olaysız arz
    /// sıfırsa normal.
    #[test]
    fn the_harvest_follows_its_linked_supply() {
        let (scenario, ..) = baseline();
        let calm = scenario.input(1).regions[1].clone();
        let mut now = calm.clone();
        now.living.supplies[moneywar_society::Supply::Food as usize] /= 2;
        assert_eq!(harvest(Some(Feed::Food), (&now, &calm)).unwrap(), 5_000);
        assert_eq!(harvest(Some(Feed::Heating), (&now, &calm)).unwrap(), 10_000);
        assert_eq!(harvest(None, (&now, &calm)).unwrap(), 10_000);
        let mut none = calm.clone();
        none.living.supplies = [0; 5];
        assert_eq!(harvest(Some(Feed::Food), (&now, &none)).unwrap(), 10_000);
    }

    /// Ham madde tesisi gıda tesisiyle aynı kuralla seviyelenir: seviye boyu
    /// başlangıç kapasitesinin %2,5'i (en yakın), kapasite en yakın tam seviye;
    /// kendi dış girdi bedeli normaldir ve ham madde tutmaz.
    #[test]
    fn the_raw_facility_starts_in_whole_levels() {
        let raw = |capacity, jobs| {
            let company = Company {
                jobs,
                capacity,
                ..ready()
            };
            let types = Types::shipped();
            let rules = TypeRules {
                core_crew: 0,
                ..TypeRules::shipped(Kind::RAW)
            };
            let t = types.get(Kind::RAW).unwrap();
            open_plant(t, &company, &[], (0, 0, 0), &rules).unwrap()
        };
        // 219 × 250 / 10.000 = 5,475 → 5; (219 + 2) / 5 = 44 seviye → 220.
        let p = raw(219, 186);
        assert_eq!((p.company.level_places, p.company.capacity), (5, 220));
        assert_eq!(p.company.levels().unwrap(), 44);
        assert_eq!(p.company.jobs, 186);
        // 223 → 5,575 → 6; (223 + 3) / 6 = 37 → 222. 218 → 5; 220 / 5 = 44 → 220.
        assert_eq!(raw(223, 0).company.capacity, 222);
        assert_eq!(raw(218, 0).company.capacity, 220);
        // İşler yuvarlanan kapasiteyi aşmaz (224 → 6 × 37 = 222); küçük tesis en
        // az bir seviyedir.
        assert_eq!(raw(224, 224).company.jobs, 222);
        let tiny = raw(3, 3);
        assert_eq!((tiny.company.level_places, tiny.company.capacity), (1, 3));
        assert_eq!((p.input_bps, p.base_input_bps), (10_000, 10_000));
        assert!(p.materials.is_empty());
    }

    /// Ham madde tesisinde de fiyatın baktığı bedel kendi bedelidir; firma verimi
    /// yalnız ödenen bedeli düşürür (tasarruf kâr olur, fiyata girmez).
    #[test]
    fn the_raw_price_basis_ignores_firm_efficiency() {
        let raw = Plant {
            kind: Kind::RAW,
            company: ready(),
            materials: Vec::new(),
            input_bps: 9_100,
            base_input_bps: 10_000,
        };
        let c = raw_conditions(&raw, (200, 1_000), 10_000).unwrap();
        assert_eq!(
            (c.priced_outside_cost, c.input_cost, c.outside_cost),
            (200, 200, 182)
        );
        assert_eq!((c.material_price, c.has_materials), (0, true));
        let free = Plant {
            input_bps: 10_000,
            ..raw
        };
        let same = raw_conditions(&free, (200, 1_000), 10_000).unwrap();
        assert_eq!(same.input_cost, c.input_cost, "verim fiyata sızmaz");
    }

    /// İki girdide: birim girdi bedeli her girdinin miktar × maliyetidir; bir
    /// aylık stok ve yeniden başlama her girdide ayrı aranır.
    #[test]
    fn every_input_counts_in_the_conditions() {
        let inputs = [
            grain()[0],
            Input {
                good: Kind::FOOD,
                amount_bps: 5_000,
            },
        ];
        let plant = Plant {
            kind: Kind::FOOD,
            company: Company {
                expected_demand: 100,
                ..ready()
            },
            materials: vec![
                Materials {
                    stock: 100,
                    cost: 30,
                },
                Materials { stock: 50, cost: 9 },
            ],
            input_bps: 10_000,
            base_input_bps: 10_000,
        };
        let maker = |price, stock| Company {
            stock,
            price,
            ..ready()
        };
        let (grain_maker, salt_maker) = (maker(40, 0), maker(21, 0));
        let makers = [&grain_maker, &salt_maker];
        let c = plant_conditions(&plant, (400, 1_000), (&inputs, &makers)).unwrap();
        // 400 + 30 + ⌈9 × 0,5⌉; yerel fiyat 40 + ⌈21 × 0,5⌉.
        assert_eq!((c.input_cost, c.material_price), (435, 51));
        assert_eq!((c.has_materials, c.can_restart), (true, true));
        // Tuz 49: bir aylık (50) yok; yeniden başlamaya (25) yeter.
        let short = |salt: u64| Plant {
            materials: vec![
                Materials {
                    stock: 100,
                    cost: 30,
                },
                Materials {
                    stock: salt,
                    cost: 9,
                },
            ],
            ..plant.clone()
        };
        let c = plant_conditions(&short(49), (400, 1_000), (&inputs, &makers)).unwrap();
        assert_eq!((c.has_materials, c.can_restart), (false, true));
        let c = plant_conditions(&short(24), (400, 1_000), (&inputs, &makers)).unwrap();
        assert_eq!((c.has_materials, c.can_restart), (false, false));
        // Üreticinin stoğu da sayılır, girdi başına.
        let stocked = maker(21, 1);
        let c = plant_conditions(
            &short(24),
            (400, 1_000),
            (&inputs, &[&grain_maker, &stocked]),
        );
        assert!(c.unwrap().can_restart);
        assert!(plant_conditions(&plant, (400, 1_000), (&inputs, &[&grain_maker])).is_err());
    }

    /// Fiyatın baktığı bedel tesisin kendi dış girdi bedelidir; ödenen bedel
    /// defterin karışık verimidir. Firma verimi fiyata sızmaz.
    #[test]
    fn the_price_basis_is_the_own_input_and_the_paid_cost_is_blended() {
        let plant = Plant {
            kind: Kind::FOOD,
            company: ready(),
            materials: vec![Materials { stock: 0, cost: 30 }],
            input_bps: 9_100,
            base_input_bps: 10_000,
        };
        let (grain, maker) = (grain(), ready());
        let c = plant_conditions(&plant, (400, 1_000), (&grain, &[&maker])).unwrap();
        assert_eq!(
            (c.priced_outside_cost, c.input_cost, c.outside_cost),
            (400, 430, 364)
        );
        let dear = Plant {
            base_input_bps: 11_000,
            ..plant
        };
        let c = plant_conditions(&dear, (400, 1_000), (&grain, &[&maker])).unwrap();
        assert_eq!(
            (c.priced_outside_cost, c.input_cost, c.outside_cost),
            (440, 470, 364)
        );
    }
}
