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
    kinds::{FacilityType, Feed, Households, Input, JobKind, StartShare, Types},
    market,
    math::{BPS, add, mul, portions, ratio, share},
    month::Opening,
    skills::SKILLED,
    trade::Freights,
    world::try_regions,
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
    /// Gelirle esneyen hane talebi; kural yoksa yok.
    pub extra: Option<crate::extra::Extra>,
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
            extra: crate::extra::resolve(rules, types)?,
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
    /// Bir işin maaşı, tesisin iş karışımıyla (`skills`): genel işler tesisin
    /// maaşı, nitelikli işler toplumun o işteki maaşı (tesisinkinden düşükse
    /// tesisinki). Kadro, kasa sınırı ve birim maliyet bununla hesaplanır;
    /// karışımsız türde `wage`'dir.
    pub labor_wage: u64,
    /// Toplumun bu ayki teknik ve uzmanlık maaşı: tesis nitelikli işçisine
    /// bunu öder.
    pub skilled_wages: [u64; 2],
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
    /// Girdilerin ay başı stoğunun bu ay yettiği çıktı (`market::allowed`;
    /// alınan girdi ay sonunda gelir, bu ayın üretimine katılmaz). Girdisiz türde
    /// sınır yoktur (`None`). Tesis yalnız bunun ve hasadın izin verdiği kadar
    /// işçi tutar (`plan::input_limit`).
    pub allowed: Option<u64>,
}

/// Bölgenin ilk ayı. `scenario` kuruş cinsindendir; `first`, toplumun olaysız
/// ilk ayıdır. Tesisler zincir boyunca kurulur (`start_demands`): önce girdi
/// üreten türler (en derin katman), çünkü alıcının birim maliyeti girdisinin
/// başlangıç fiyatını içerir. Temel ihtiyaçtaki payı verilen türün dış girdi
/// bedeli bu bölgede paydan kurulur (`calibrate`); dönen kurallar bunu taşır.
/// `refs`, girdilerin ülke dayanağıdır (`country_prices`, tür numarasıyla):
/// kalibrasyon girdiyi yerel fiyatla ve dayanakla ölçer, küçüğünü alır.
/// `exports` dışarıya satılan başlangıç talebidir: `(bütün, temel)`; ikincisi
/// ek hane talebi (`extra`) sayılmadan (kural yoksa ikisi aynı).
///
/// Tesisler temel + ek talebe göre kurulur; senaryonun genel işleri temel
/// tüketimin işleridir. Bu yüzden tesislerin dışındaki genel işler, tesis
/// işlerinin temel talebe düşen kısmı (`basic_jobs`) düşülerek bulunur: ek
/// tüketimin işleri senaryonun genel işlerinin üstüne biner (kural yoksa
/// bütün işler).
pub(crate) fn start_local(
    scenario: &Scenario,
    state: &State,
    region: Region,
    first: &StepReport,
    (rules, types): (&Rulebook, &Types),
    (refs, (exports, basic)): (&[Option<u64>], StartExports<'_>),
) -> Result<(Setup, Local, Rulebook), CompanyError> {
    let error = |reason| CompanyError::InvalidStart {
        region: region.name(),
        reason,
    };
    let (economy, living) = (
        &scenario.region(region).economy,
        &scenario.region(region).living,
    );
    let ground = Ground::new(scenario, state, (region, first, exports), (rules, types))?;
    let (wage, general_posts, workers) = (ground.wage, ground.general_posts, ground.workers);
    let (opened, own): (Vec<Opened>, Vec<TypeRules>) =
        (open_types(&ground, (rules, types), Some(refs), refs)?.into_iter())
            .collect::<Option<Vec<_>>>()
            .ok_or(CompanyError::Inconsistent("tür kurulmadı"))?
            .into_iter()
            .unzip();
    let jobs: Vec<u64> = opened.iter().map(|o| o.plant.company.jobs).collect();
    let plain = Ground {
        demands: start_demands(types, first, (region, None), basic)?,
        ..ground.clone()
    };
    let other_posts = basic_jobs(&jobs, (&plain.demands, &ground.demands))
        .map(|jobs| general_posts.checked_sub(jobs))?
        .ok_or_else(|| error("şirketlerin işleri genel işlerden fazla"))?;
    // Hanelerin aldığı malların kişi başı bedeli (fiyat × kişi başı ihtiyaç),
    // bütün tesisin başlangıç fiyatıyla: arz besleyenler temel ihtiyaçtan ve
    // sepetten, sepet malları yalnız sepetten düşülür.
    let prices: Vec<(Households, u64)> = (types.all().zip(&opened))
        .map(|(t, o)| (t.households(), o.whole_price))
        .collect();
    if (prices.iter()).any(|(buyers, price)| *buyers != Households::Nobody && *price == 0) {
        return Err(error("hanelere satılan malın fiyatı sıfır olamaz"));
    }
    let (fed_cost, basket_cost) = household_costs(&prices, living.cold_bps)?;
    let essentials_rest = (economy.essentials_cost.checked_sub(fed_cost))
        .ok_or_else(|| error("arz besleyen malların fiyatı temel ihtiyaçlardan pahalı"))?;
    let basket_rest = (economy.basket.checked_sub(add(fed_cost, basket_cost)?))
        .ok_or_else(|| error("hanelere satılan malların fiyatı sepetten pahalı"))?;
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
        extra: rules.extra.clone(),
    };
    Ok((setup, local, book))
}

/// Dışarıya satılan başlangıç talebi: `(bütün, ek hane talebi sayılmadan)`.
pub(crate) type StartExports<'a> = (&'a [u64], &'a [u64]);

/// Tesis işlerinin temel talebe düşen kısmı: her türde işler × temel talep ÷
/// bütün talep (talebi olmayan türde bütün işler). Ek talep yoksa iki talep
/// aynıdır, toplam bütün işlerdir.
fn basic_jobs(jobs: &[u64], (basic, all): (&[u64], &[u64])) -> Result<u64, CompanyError> {
    (jobs.iter().zip(basic.iter().zip(all))).try_fold(0, |sum, (jobs, (basic, all))| {
        let part = if *all == 0 || basic >= all {
            *jobs
        } else {
            ratio(*jobs, *basic, *all)?
        };
        add(sum, part)
    })
}

/// Kural varsa başlangıç boyutlamasının ek talebi.
pub(crate) fn start_extra_of<'a>(
    scenario: &'a Scenario,
    rules: &'a Rulebook,
) -> Option<StartExtra<'a>> {
    (rules.extra.as_ref()).map(|extra| StartExtra { extra, scenario })
}

/// Bir bölgenin, türlerin kurulmasına yeten başlangıç değerleri.
#[derive(Clone)]
struct Ground {
    region: Region,
    wage: u64,
    general_posts: u64,
    /// Başlangıçta genel işlerde çalışanlar.
    workers: u64,
    fill: u64,
    essentials: u64,
    basket: u64,
    demands: Vec<u64>,
}

impl Ground {
    fn new(
        scenario: &Scenario,
        state: &State,
        (region, first, exports): (Region, &StepReport, &[u64]),
        (rules, types): (&Rulebook, &Types),
    ) -> Result<Self, CompanyError> {
        let economy = &scenario.region(region).economy;
        let (wage, general_posts) = (economy.wages[GENERAL], economy.posts[GENERAL]);
        let workers = state.labor(region).employed_in(Job::General);
        Ok(Self {
            region,
            wage,
            general_posts,
            workers,
            fill: fill_rate(workers, general_posts, &rules.common)?,
            essentials: economy.essentials_cost,
            basket: economy.basket,
            demands: start_demands(
                types,
                first,
                (region, start_extra_of(scenario, rules)),
                exports,
            )?,
        })
    }
}

/// Bölgenin türleri, en derin katmandan başlayarak, tür numarasıyla. `refs`
/// yoksa (fiyat turu) payı verilen türler kurulmaz: onlar hiçbir türün girdisi
/// değildir (arz besleyen mal), fiyatları kimsenin dayanağı olmaz. `imports`,
/// bölgede olmayan girdilerin ülke dayanağıdır (tür numarasıyla): fiyat
/// turunda dayanağı henüz olmayan girdiyi kullanan tür fiyatlanmaz; son turda
/// (`refs` var) bu bir başlangıç hatasıdır. Bölgede olmayan tür son turda kapalı
/// tesis olarak kurulur (`absent`).
fn open_types(
    ground: &Ground,
    (rules, types): (&Rulebook, &Types),
    refs: Option<&[Option<u64>]>,
    imports: &[Option<u64>],
) -> Result<Vec<Option<(Opened, TypeRules)>>, CompanyError> {
    let error = |reason| CompanyError::InvalidStart {
        region: ground.region.name(),
        reason,
    };
    let mut opened: Vec<Option<(Opened, TypeRules)>> = vec![None; types.len()];
    for kind in types.work_order()?.iter().rev().flatten() {
        let t = types.get(*kind)?;
        let own = rules.of(*kind)?;
        let at = kind.index();
        let prices = input_prices(ground.region, (t, types), &opened, imports)?;
        if !t.is_present(ground.region) {
            if t.households() != Households::Nobody {
                return Err(error("hanelere satılan malın tesisi bölgede kurulamıyor"));
            }
            if refs.is_some() {
                let price = imports.get(at).copied().flatten().unwrap_or(0);
                opened[at] = Some((absent(t, price, &prices, ground.fill), own.clone()));
            }
            continue;
        }
        let Some(inputs) = prices.iter().copied().collect::<Option<Vec<_>>>() else {
            if refs.is_some() {
                return Err(error(
                    "girdi bölgeye ulaşamıyor: bölgede yok, taşınmaz ya da hiçbir yerde üretilmiyor",
                ));
            }
            continue;
        };
        let own = match (t.start_share(), refs) {
            (None, _) => own.clone(),
            (Some(_), None) => continue,
            (Some(share), Some(refs)) => TypeRules {
                input_cost: calibrated(ground, share, (&inputs, refs), own)?,
                ..own.clone()
            },
        };
        let demand = ground.demands[at];
        let plant = open_type(
            (t, &own),
            &inputs,
            (demand.max(1), ground.wage, ground.fill),
        )?;
        // Bölgede alıcısı ve dışa satımı olmayan tür kapalı (seviyesiz) başlar;
        // fiyatı bir birimlik tesisin fiyatıdır (yeniden kurulmanın dayanağı).
        let plant = if demand == 0 { unwanted(plant) } else { plant };
        opened[at] = Some((plant, own));
    }
    Ok(opened)
}

/// Türün girdileri ve başlangıç fiyatları, girdi sırasıyla: girdi bölgede
/// varsa yerel tesisin fiyatı (kurulmadıysa `None`), yoksa ülke dayanağı
/// (`imports`; dayanak yoksa `None`).
fn input_prices(
    region: Region,
    (t, types): (&FacilityType, &Types),
    opened: &[Option<(Opened, TypeRules)>],
    imports: &[Option<u64>],
) -> Result<Vec<Option<(Input, u64)>>, CompanyError> {
    (t.inputs.iter())
        .map(|input| {
            let at = input.good.index();
            let price = if types.get(input.good)?.is_present(region) {
                let maker = opened.get(at).and_then(Option::as_ref);
                maker.map(|maker| maker.0.plant.company.price)
            } else {
                imports.get(at).copied().flatten()
            };
            Ok(price.map(|price| (*input, price)))
        })
        .collect()
}

/// Bölgede olmayan türün kapalı tesisi: seviyesi, işi, kasası ve stoğu yok;
/// seviye boyu 1. Fiyatı ülke dayanağıdır (yerel alıcıların girdi bütçesi
/// buna dayanır); girdileri bilinen fiyatla, bilinmeyen sıfırla tutulur.
fn absent(t: &FacilityType, price: u64, inputs: &[Option<(Input, u64)>], fill: u64) -> Opened {
    let materials = (inputs.iter())
        .map(|input| Materials {
            stock: 0,
            cost: input.map_or(0, |(_, price)| price),
        })
        .collect();
    let company = Company {
        cash: 0,
        stock: 0,
        jobs: 0,
        staff: 0,
        skilled: 0,
        capacity: 0,
        level_places: 1,
        project: None,
        price,
        expected_demand: 0,
        expected_yield_bps: u64::from(BPS),
        expected_fill_bps: fill,
        premium_bps: 0,
        move_carry: 0,
        staff_part: 0,
        streaks: Streaks::default(),
        profits: [0; PROFIT_MONTHS],
        wanted: None,
        grant: None,
        founding: None,
        public_grant: None,
    };
    Opened {
        plant: Plant {
            kind: t.kind,
            company,
            materials,
            input_bps: t.start.own_input_bps,
            base_input_bps: t.start.own_input_bps,
        },
        whole_price: price,
        cost: price,
    }
}

/// Başlangıçta talebi olmayan türün kapalı tesisi: seviyesi, işi, kasası ve
/// stoğu yok; seviye boyu ve fiyatı bir birimlik tesisinki.
fn unwanted(opened: Opened) -> Opened {
    let Opened {
        plant,
        whole_price,
        cost,
    } = opened;
    let Plant {
        company, materials, ..
    } = plant.clone();
    let company = Company {
        cash: 0,
        stock: 0,
        jobs: 0,
        staff: 0,
        skilled: 0,
        capacity: 0,
        project: None,
        expected_demand: 0,
        ..company
    };
    let materials = (materials.into_iter())
        .map(|m| Materials { stock: 0, ..m })
        .collect();
    Opened {
        plant: Plant {
            company,
            materials,
            ..plant
        },
        whole_price,
        cost,
    }
}

/// Payı verilen türün bu bölgedeki dış girdi bedeli (`calibrate`). Girdi,
/// yerel başlangıç fiyatıyla ülke dayanağının küçüğüyle fiyatlanır: kıt girdi
/// dışarıdan daha ucuza gelebiliyorsa kıtlık dış bedelin içine gömülmez. Hedef
/// fiyat, temel ihtiyacın ya da temel ihtiyaç dışındaki sepetin payıdır.
fn calibrated(
    ground: &Ground,
    share: StartShare,
    (inputs, refs): (&[(Input, u64)], &[Option<u64>]),
    own: &TypeRules,
) -> Result<u64, CompanyError> {
    let priced: Vec<(Input, u64)> = (inputs.iter())
        .map(|(input, local)| {
            let country = refs.get(input.good.index()).copied().flatten();
            (*input, country.map_or(*local, |c| c.min(*local)))
        })
        .collect();
    let error = |reason| CompanyError::InvalidStart {
        region: ground.region.name(),
        reason,
    };
    let target = match share {
        StartShare::Essentials(bps) => crate::math::share(ground.essentials, bps)?,
        StartShare::Basket(bps) => {
            let rest = (ground.basket.checked_sub(ground.essentials))
                .ok_or_else(|| error("sepet temel ihtiyaçtan küçük"))?;
            crate::math::share(rest, bps)?
        }
    };
    calibrate(target, ground.wage, &priced, own)?.ok_or_else(|| {
        error("temel ihtiyaçtaki ya da sepetteki pay, tesisin kendi maliyetine yetmiyor")
    })
}

/// Bölgenin türlerinin başlangıç fiyatları, tür numarasıyla (fiyat turu): payı
/// verilen türde, bölgede olmayan türde ve bölgede olmayan girdisinin dayanağı
/// (`imports`) henüz bilinmeyen türde yok.
pub(crate) fn start_prices(
    scenario: &Scenario,
    state: &State,
    region: Region,
    first: &StepReport,
    (rules, types): (&Rulebook, &Types),
    (imports, exports): (&[Option<u64>], &[u64]),
) -> Result<Vec<Option<u64>>, CompanyError> {
    let ground = Ground::new(scenario, state, (region, first, exports), (rules, types))?;
    let opened = open_types(&ground, (rules, types), None, imports)?;
    Ok((opened.iter())
        .map(|o| o.as_ref().map(|(o, _)| o.plant.company.price))
        .collect())
}

/// Girdilerin ülke dayanağı, tür numarasıyla: taşınabilen malda fiyatı olan
/// bölgelerin en ucuz başlangıç fiyatı + malın bir adım taşıma ücreti. Yerel
/// malda, ticaret kapalıyken (`freights` yok) ya da hiçbir bölgede fiyatı yoksa
/// dayanak yoktur. `prices`, bölge başına `start_prices`'tır.
pub(crate) fn country_prices(
    prices: &[Vec<Option<u64>>],
    freights: &[Option<u64>],
) -> Result<Vec<Option<u64>>, CompanyError> {
    (freights.iter().enumerate())
        .map(|(kind, freight)| {
            let cheapest = (prices.iter())
                .filter_map(|region| region.get(kind).copied().flatten())
                .min();
            (cheapest.zip(*freight))
                .map(|(price, freight)| add(price, freight))
                .transpose()
        })
        .collect()
}

/// Hanelere satılan malların kişi başı bedeli, `(arz besleyenler, sepet
/// malları)`: arz besleyende fiyat × kişi başı ihtiyaç, sepet malında fiyat
/// (kişi başı bir birim).
fn household_costs(
    prices: &[(Households, u64)],
    cold_bps: u32,
) -> Result<(u64, u64), CompanyError> {
    prices
        .iter()
        .try_fold((0, 0), |(fed, basket), (buyers, price)| match buyers {
            Households::Need(feed) => Ok((add(fed, per_person(*feed, *price, cold_bps)?)?, basket)),
            Households::Basket => Ok((fed, add(basket, *price)?)),
            Households::Nobody => Ok((fed, basket)),
        })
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
/// beslediği ihtiyacın ilk ay paranın yettiği kısmı; sepet malında buradaki
/// kişiler × kalan paranın yetme oranı (hane alıcısı olmayan malda sıfır);
/// diğer mallarda, malı kullanan türlerin talebi × girdi miktarı, artı bu
/// bölgenin türün olmadığı bölgelere sattığı (`exports`, `export_demands`).
/// Gelirle esneyen hane talebi (`extra`) varsa hanelere satılan malın talebine
/// ilk ayın ek talebi eklenir (`StartExtra`); tesisler ve zincir onunla kurulur.
/// Katmanlar sırasıyla hesaplanır: kullanıcının katmanı daha küçüktür.
pub(crate) fn start_demands(
    types: &Types,
    first: &StepReport,
    (region, extra): (Region, Option<StartExtra<'_>>),
    exports: &[u64],
) -> Result<Vec<u64>, CompanyError> {
    let i = region.index();
    let mut demands = vec![0; types.len()];
    for kind in types.work_order()?.iter().flatten() {
        let t = types.get(*kind)?;
        let needs = &first.wellbeing[i].needs;
        let demand = match t.households() {
            Households::Need(feed) => {
                let needed = needs[feed.need() as usize].needed;
                let basic = market::demand(needed, first.income[i].essentials_bps)?;
                add(basic, start_extra(extra, t, (first, region), needed)?)?
            }
            Households::Basket => {
                let people = needs[Feed::Food.need() as usize].needed;
                let basic = market::demand(people, first.income[i].remaining_bps)?;
                add(basic, start_extra(extra, t, (first, region), people)?)?
            }
            // Bölgede olmayan kullanıcının talebi üretici bölgelere dışa satım
            // olarak yazılır; girdisi burada ikinci kez sayılmaz.
            Households::Nobody => (types.all()).try_fold(0, |sum, user| {
                let Some(k) = user.input_of(*kind).filter(|_| user.is_present(region)) else {
                    return Ok(sum);
                };
                add(sum, user.inputs[k].scale(demands[user.kind.index()])?)
            })?,
        };
        let sent = exports.get(kind.index()).copied().unwrap_or(0);
        demands[kind.index()] = add(demand, sent)?;
    }
    Ok(demands)
}

/// Başlangıç boyutlamasının gördüğü ek hane talebi (`extra`): kural ve
/// senaryo (kuruş). Oyunda ek talep ilk aydan gelir; tesisler yalnız temel
/// talebe göre kurulsa ilk yıllar zincir boyunca girdi kıtlığıyla geçer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StartExtra<'a> {
    pub extra: &'a crate::extra::Extra,
    pub scenario: &'a Scenario,
}

/// Hanelere satılan `t` malının ilk ayki ek talebi: bölgenin ilk ay ek bütçesi
/// (senaryonun sepetiyle), malın başlangıç payından çıkan birim fiyatı
/// (`StartShare`; payı olmayan malda ek talep sayılmaz). Kural yoksa sıfır.
fn start_extra(
    extra: Option<StartExtra<'_>>,
    t: &FacilityType,
    (first, region): (&StepReport, Region),
    needed: u64,
) -> Result<u64, CompanyError> {
    let Some(StartExtra { extra, scenario }) = extra else {
        return Ok(0);
    };
    let place = scenario.region(region);
    let (essentials, basket) = (place.economy.essentials_cost, place.economy.basket);
    let price = match (t.start_share(), t.households()) {
        (Some(StartShare::Essentials(bps)), Households::Need(feed)) => {
            let per_person = feed.per_person_bps(place.living.cold_bps);
            share(essentials, bps)?
                .checked_mul(u64::from(BPS))
                .and_then(|v| v.checked_div(per_person))
                .unwrap_or(0)
        }
        (Some(StartShare::Basket(bps)), _) => share(basket.saturating_sub(essentials), bps)?,
        _ => 0,
    };
    let budget = extra.budget(&first.income[region.index()].groups, basket)?;
    extra.wanted((t.kind.index(), budget), (needed, price))
}

/// Başlangıç fiyatları (bölge sırasıyla, tür numarasıyla; `start_prices`) ve
/// türlerin bölgeden bölgeye taşıma ücretleri (tür numarasıyla; `trade::freights`).
pub(crate) type Landing<'a> = (&'a [Vec<Option<u64>>], &'a [Freights]);

/// Bölge başına, tür numarasıyla, türün olmadığı bölgelerin başlangıç talebinden
/// bu bölgeye düşen. Üretici bölgeler böylece dışarıya satacakları kadarla
/// kurulur. Katman katman hesaplanır: ek talep de zincirde aşağı iner.
/// - *Fiyatlar bilinmeden* (`landing` yok; ilk boyutlama): olmayan bölgelerin
///   talebi türün bulunduğu bölgelere kaynağın verimi oranında dağıtılır.
/// - *Fiyatlar bilinince:* olmayan her bölgenin talebi ticaretin alacağı
///   üreticiye gider: o bölgeye varış fiyatı (başlangıç fiyatı + taşıma) en düşük
///   olana; eşitlerde verim oranında. Kaynakta miktar sınırı yoktur (verim işçi
///   başına çıktıdır), bu yüzden en ucuz üretici talebin tamamını alır. Yolu
///   olmayan üretici pay almaz; hiçbirine yol yoksa talep kimseye yazılmaz.
///
/// Paylar aşağı yuvarlanır; en çok bölge sayısından az birim kimseye yazılmaz.
pub(crate) fn export_demands(
    types: &Types,
    (first, extra): (&StepReport, Option<StartExtra<'_>>),
    landing: Option<Landing<'_>>,
) -> Result<[Vec<u64>; Region::COUNT], CompanyError> {
    let mut exports: [Vec<u64>; Region::COUNT] = std::array::from_fn(|_| vec![0; types.len()]);
    for layer in types.work_order()? {
        let demands = try_regions(|region| {
            start_demands(types, first, (region, extra), &exports[region.index()])
        })?;
        for kind in layer {
            let t = types.get(kind)?;
            let Some(land) = t.land_bps else {
                continue;
            };
            let at = kind.index();
            let (absent, present): (Vec<Region>, Vec<Region>) =
                Region::ALL.into_iter().partition(|r| !t.is_present(*r));
            let wanted = |r: &Region| demands[r.index()][at];
            let parts = match landing {
                None => {
                    let all = (absent.iter()).try_fold(0, |sum, r| add(sum, wanted(r)))?;
                    split(all, &present, &land)?
                }
                Some(landing) => (absent.iter()).try_fold([0; Region::COUNT], |sum, r| {
                    let among = cheapest(*r, &present, at, landing)?;
                    let part = split(wanted(r), &among, &land)?;
                    try_regions(|region| add(sum[region.index()], part[region.index()]))
                })?,
            };
            for region in present {
                exports[region.index()][at] = parts[region.index()];
            }
        }
    }
    Ok(exports)
}

/// `units`, `among` bölgelerine kaynağın verimi oranında (aşağı yuvarlanır).
fn split(
    units: u64,
    among: &[Region],
    land: &[u32; Region::COUNT],
) -> Result<[u64; Region::COUNT], CompanyError> {
    let weight = (among.iter()).try_fold(0, |sum, r| add(sum, u64::from(land[r.index()])))?;
    let mut parts = [0; Region::COUNT];
    for region in among {
        parts[region.index()] = ratio(units, u64::from(land[region.index()]), weight)?;
    }
    Ok(parts)
}

/// `to` bölgesine varış fiyatı en düşük üreticiler (`present` içinden; fiyatı
/// ve yolu olanlar). Varış fiyatı ticaretin hesabıdır: satıcının fiyatı + yolun
/// taşıma ücreti.
fn cheapest(
    to: Region,
    present: &[Region],
    at: usize,
    (prices, freights): Landing<'_>,
) -> Result<Vec<Region>, CompanyError> {
    let landed = |from: Region| -> Result<Option<u64>, CompanyError> {
        let price = prices
            .get(from.index())
            .and_then(|p| p.get(at))
            .copied()
            .flatten();
        let freight = freights.get(at).and_then(|f| f[from.index()][to.index()]);
        price.zip(freight).map(|(p, f)| add(p, f)).transpose()
    };
    let offers = (present.iter())
        .map(|r| Ok(landed(*r)?.map(|price| (*r, price))))
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let best = offers.iter().flatten().map(|(_, price)| *price).min();
    Ok(offers
        .into_iter()
        .flatten()
        .filter(|(_, price)| Some(*price) == best)
        .map(|(r, _)| r)
        .collect())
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
        skilled: 0,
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
        wanted: None,
        grant: None,
        founding: None,
        public_grant: None,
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

    /// Başlangıç sepeti (dış fiyat endeksinin paydası).
    pub(crate) const fn basket(&self) -> u64 {
        self.basket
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
        let prices: Vec<(Households, u64)> = (local.facilities())
            .map(|plant| Ok((types.get(plant.kind)?.households(), plant.company.price)))
            .collect::<Result<_, CompanyError>>()?;
        let (fed, in_basket) = household_costs(&prices, cold)?;
        let shared = Shared {
            other_posts: match self.general_posts {
                0 => posts,
                all => ratio(posts, self.other_posts, all)?,
            },
            other_wage: wage,
            basket: add(add(index(self.basket_rest)?, fed)?, in_basket)?,
            essentials: add(index(self.essentials_rest)?, fed)?,
        };
        let facilities = (local.facilities())
            .map(|plant| {
                let outside_cost = self.outside_cost(input, rules, plant.kind)?;
                let kind = types.get(plant.kind)?;
                let inputs = &kind.inputs;
                let harvest_bps = harvest(kind.yield_from, (input, calm))?;
                let now = if inputs.is_empty() {
                    raw_conditions(plant, (outside_cost, wage), harvest_bps)?
                } else {
                    plant_conditions(plant, (outside_cost, wage), harvest_bps, inputs)?
                };
                Ok(Conditions {
                    skilled_wages: SKILLED.map(|job| economy.wages[job as usize]),
                    ..now
                })
            })
            .collect::<Result<_, CompanyError>>()?;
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
        labor_wage: wage,
        skilled_wages: [0, 0],
        input_cost: priced_outside_cost,
        outside_cost: share(outside_cost, raw.input_bps)?,
        priced_outside_cost,
        harvest_bps,
        has_materials: true,
        allowed: None,
    })
}

/// Girdi kullanan tesisin bu ayki koşulları. `inputs` türün girdileridir. Tek
/// birimlik tek girdide: maliyet + son girdi maliyeti, stok ≥ talep.
/// `harvest_bps`, hasat bağının verimidir (bağ yoksa normal).
fn plant_conditions(
    plant: &Plant,
    (outside_cost, wage): (u64, u64),
    harvest_bps: u64,
    inputs: &[Input],
) -> Result<Conditions, CompanyError> {
    let Plant {
        company, materials, ..
    } = plant;
    if materials.len() != inputs.len() {
        return Err(CompanyError::Inconsistent("girdi sayısı farklı"));
    }
    let demand = company.expected_demand;
    let priced_outside_cost = share(outside_cost, plant.base_input_bps)?;
    let mut input_cost = priced_outside_cost;
    let mut has_materials = true;
    for (input, own) in inputs.iter().zip(materials) {
        let needed = input.scale(demand)?;
        input_cost = add(input_cost, input.scale(own.cost)?)?;
        has_materials &= own.stock >= needed;
    }
    Ok(Conditions {
        wage,
        other_wage: wage,
        labor_wage: wage,
        skilled_wages: [0, 0],
        input_cost,
        outside_cost: share(outside_cost, plant.input_bps)?,
        priced_outside_cost,
        harvest_bps,
        has_materials,
        allowed: Some(market::allowed(inputs, materials)?),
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
        let [general, technical, professional] = plant_posts(opening)?;
        region.economy.posts[GENERAL] = add(shared.other_posts, general)?;
        // Tesislerin nitelikli işleri senaryonun sabit işlerinin üstüne biner.
        for (job, posts) in SKILLED.iter().zip([technical, professional]) {
            let slot = &mut region.economy.posts[*job as usize];
            *slot = add(*slot, posts)?;
        }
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

/// Genel işli tesislerin işleri: genel, teknik, uzmanlık (`skills`).
fn plant_posts(opening: &Opening) -> Result<[u64; 3], CompanyError> {
    (opening.desks.iter())
        .filter(|plant| plant.job == JobKind::General)
        .try_fold([0; 3], |[g, t, p], plant| {
            let jobs = plant.desk.plan.jobs;
            let [technical, professional] = plant.skills.posts(jobs)?;
            Ok([
                add(g, plant.skills.general(jobs)?)?,
                add(t, technical)?,
                add(p, professional)?,
            ])
        })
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
        let demands = start_demands(&bakery_chain(true), &first, (Region::Ege, None), &[]).unwrap();
        let salt = bread.div_ceil(2) + bread.div_ceil(5);
        assert_eq!(demands, [bread, bread, salt, 2 * bread]);
        let none = start_demands(&bakery_chain(false), &first, (Region::Ege, None), &[]).unwrap();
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
            let (setup, local, _) = start_local(
                &scenario,
                &state,
                Region::Ege,
                &first,
                (&book, &types),
                (&[], (&[], &[])),
            )
            .unwrap();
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
        start_with(types, (region, cold), &[])
    }

    /// `start_in`, girdilerin ülke dayanağı `refs` ile.
    fn start_with(
        types: &Types,
        (region, cold): (Region, u32),
        refs: &[Option<u64>],
    ) -> Result<(Setup, Local, Rulebook), CompanyError> {
        let (mut scenario, state, first) = baseline();
        for r in &mut scenario.regions {
            r.living.cold_bps = cold;
        }
        let rules = crate::finance::tests::rules();
        let book = Rulebook::new(&rules, types, region).unwrap();
        start_local(
            &scenario,
            &state,
            region,
            &first,
            (&book, types),
            (refs, (&[], &[])),
        )
    }

    /// Ülke dayanağı: taşınabilen malda bölgelerin en ucuz başlangıç fiyatı + bir
    /// adım taşıma; yerel malda (taşıma yok) ve hiçbir bölgede fiyatı olmayan
    /// türde (payı verilen) yok. Eski kural: bir bölgede fiyatı yoksa dayanak
    /// yoktu. Yeni kural: türün olmadığı bölge sayılmaz, en ucuzu olanlardandır.
    #[test]
    fn the_country_price_is_the_cheapest_start_price_plus_freight() {
        let prices = [
            vec![Some(500), Some(300), None, Some(90)],
            vec![Some(400), Some(200), None, Some(70)],
            vec![Some(450), Some(260), None, Some(80)],
        ];
        let steps = [None, Some(40), Some(40), Some(15)];
        assert_eq!(
            country_prices(&prices, &steps).unwrap(),
            [None, Some(240), None, Some(85)]
        );
        // Sıra sonucu değiştirmez.
        let turned: Vec<Vec<Option<u64>>> = prices.iter().rev().cloned().collect();
        assert_eq!(
            country_prices(&turned, &steps).unwrap(),
            [None, Some(240), None, Some(85)]
        );
        // Tür 1 ikinci bölgede yok: dayanak kalan bölgelerin en ucuzundan.
        let mut absent = prices.to_vec();
        absent[1][1] = None;
        assert_eq!(
            country_prices(&absent, &steps).unwrap(),
            [None, Some(300), None, Some(85)]
        );
    }

    /// Fırın zinciri, tuzu (tür 2) `region`'da olmayan kaynağa bağlı.
    fn saltless(region: Region) -> Types {
        let mut list: Vec<FacilityType> = bakery_chain(true).all().cloned().collect();
        let mut land = [10_000; Region::COUNT];
        land[region.index()] = 0;
        list[2].land_bps = Some(land);
        Types::from_list(list).unwrap()
    }

    /// Bölgede olmayan tür kapalı (seviyesiz) tesis olarak listede durur: işi,
    /// kasası, stoğu ve defterinde seviyesi yoktur; fiyatı ülke dayanağıdır (en
    /// ucuz bölge + taşıma). Onu kullanan tesisler girdiyi bu dayanakla fiyatlar.
    #[test]
    fn an_absent_type_starts_closed_at_the_country_price() {
        let types = saltless(Region::Ege);
        let mut refs = vec![None; 4];
        refs[2] = Some(77);
        let (setup, local, book) = start_with(&types, (Region::Ege, 0), &refs).unwrap();
        let salt = local.of(Kind::at(2)).unwrap();
        let c = &salt.company;
        assert!(c.is_closed());
        assert_eq!(
            (c.price, c.cash, c.stock, c.jobs, c.staff),
            (77, 0, 0, 0, 0)
        );
        assert_eq!((c.expected_demand, c.level_places), (0, 1));
        assert_eq!(book.of(Kind::at(2)).unwrap().output_per_worker, 0);
        assert_eq!(setup.material_value(Kind::at(2)).unwrap(), 77);
        for user in [Kind::at(0), Kind::at(1)] {
            let plant = local.of(user).unwrap();
            assert_eq!(plant.materials[1].cost, 77, "{user:?}");
            assert!(plant.materials[1].stock > 0);
        }
        // Tuz başka bölgede var; Ege'deki tesisi o bölgede açıktır.
        let elsewhere = start_with(&types, (Region::Marmara, 0), &refs).unwrap().1;
        assert!(!elsewhere.of(Kind::at(2)).unwrap().company.is_closed());
    }

    /// Bölgede olmayan girdinin dayanağı yoksa (taşınmaz ya da hiçbir yerde
    /// üretilmiyor) ya da hanelere satılan mal bölgede yoksa oyun başlamaz.
    #[test]
    fn a_good_that_cannot_reach_a_region_stops_the_start() {
        let unreachable = start_with(&saltless(Region::Ege), (Region::Ege, 0), &[]);
        assert!(matches!(
            unreachable,
            Err(CompanyError::InvalidStart { .. })
        ));
        let mut list: Vec<FacilityType> = bakery_chain(true).all().cloned().collect();
        let mut land = [10_000; Region::COUNT];
        land[Region::Ege.index()] = 0;
        list[0].land_bps = Some(land);
        let breadless = Types::from_list(list).unwrap();
        let refs = [Some(1_000), None, None, None];
        let start = start_with(&breadless, (Region::Ege, 0), &refs);
        assert!(matches!(start, Err(CompanyError::InvalidStart { .. })));
    }

    /// Bölgede olmayan türün başlangıç talebi (Ege'nin tuzu), türün bulunduğu
    /// bölgelere kaynağın verimi oranında (aşağı yuvarlanır) dağıtılır; bütün
    /// türler her yerdeyse ek talep yoktur. Ek talep zincirde aşağı iner.
    #[test]
    fn an_absent_region_s_demand_is_served_by_the_producing_regions() {
        let (_, _, first) = baseline();
        let types = saltless(Region::Ege);
        let salt = start_demands(&types, &first, (Region::Ege, None), &[]).unwrap()[2];
        let exports = export_demands(&types, (&first, None), None).unwrap();
        assert_eq!(exports[Region::Ege.index()], [0, 0, 0, 0]);
        for region in Region::ALL.into_iter().filter(|r| *r != Region::Ege) {
            assert_eq!(
                exports[region.index()],
                [0, 0, salt / 6, 0],
                "{}",
                region.name()
            );
        }
        let all = export_demands(&bakery_chain(true), (&first, None), None).unwrap();
        assert!(all.iter().flatten().all(|e| *e == 0));
        // Verim oranı: Marmara'nın verimi iki kat.
        let mut list: Vec<FacilityType> = types.all().cloned().collect();
        let mut land = [10_000; Region::COUNT];
        (land[Region::Ege.index()], land[Region::Marmara.index()]) = (0, 20_000);
        list[2].land_bps = Some(land);
        let rich = export_demands(&Types::from_list(list).unwrap(), (&first, None), None).unwrap();
        assert_eq!(rich[Region::Marmara.index()][2], salt * 2 / 7);
        assert_eq!(rich[Region::Akdeniz.index()][2], salt / 7);
        // Ek talep bölgenin kendi talebine eklenir ve girdilerine iner.
        let mut chain: Vec<FacilityType> = bakery_chain(true).all().cloned().collect();
        let mut land = [10_000; Region::COUNT];
        land[Region::Ege.index()] = 0;
        chain[1].land_bps = Some(land);
        let millless = Types::from_list(chain).unwrap();
        let flour = start_demands(&millless, &first, (Region::Ege, None), &[]).unwrap()[1];
        let exports = export_demands(&millless, (&first, None), None).unwrap();
        let at = Region::Marmara.index();
        let own = start_demands(&millless, &first, (Region::Marmara, None), &[]).unwrap();
        let more = start_demands(&millless, &first, (Region::Marmara, None), &exports[at]).unwrap();
        assert_eq!(more[1], own[1] + flour / 6);
        assert_eq!(more[3], own[3] + 2 * (flour / 6), "un tahıl ister");
    }

    /// Başlangıç fiyatları bilinince olmayan bölgenin talebi ticaretin gerçekten
    /// alacağı üreticiye gider: varış fiyatı (başlangıç fiyatı + taşıma) en düşük
    /// olana; eşitlerde verim oranında. Yolu olmayan üretici pay almaz; hiçbir
    /// üreticiye yol yoksa kimse almaz.
    #[test]
    fn an_absent_region_s_demand_goes_to_the_cheapest_landed_producer() {
        let (_, _, first) = baseline();
        let types = saltless(Region::Ege);
        let salt = start_demands(&types, &first, (Region::Ege, None), &[]).unwrap()[2];
        let (ege, marmara, akdeniz) = (
            Region::Ege.index(),
            Region::Marmara.index(),
            Region::Akdeniz.index(),
        );
        let prices: Vec<Vec<Option<u64>>> = (Region::ALL.iter())
            .map(|r| {
                let price = match *r {
                    Region::Marmara => 100,
                    Region::Akdeniz => 90,
                    _ => 120,
                };
                vec![Some(1), Some(1), Some(price), Some(1)]
            })
            .collect();
        let road = |akdeniz_freight| {
            let mut salt: crate::trade::Freights = [[Some(10); Region::COUNT]; Region::COUNT];
            salt[akdeniz][ege] = Some(akdeniz_freight);
            vec![
                [[None; Region::COUNT]; Region::COUNT],
                [[None; Region::COUNT]; Region::COUNT],
                salt,
                [[None; Region::COUNT]; Region::COUNT],
            ]
        };
        let exports = |freights: &[crate::trade::Freights]| {
            export_demands(&types, (&first, None), Some((&prices, freights))).unwrap()
        };
        let one = exports(&road(30));
        assert_eq!(
            one[marmara][2], salt,
            "Marmara 110, Akdeniz 120, diğerleri 130"
        );
        assert!(
            Region::ALL
                .iter()
                .filter(|r| r.index() != marmara)
                .all(|r| one[r.index()][2] == 0)
        );
        let tie = exports(&road(20));
        assert_eq!(
            (tie[marmara][2], tie[akdeniz][2]),
            (salt / 2, salt / 2),
            "eşit varış"
        );
        let mut cut = road(30);
        for row in &mut cut[2] {
            row[ege] = None;
        }
        let none = exports(&cut);
        assert!(none.iter().all(|e| e[2] == 0), "yol yok");
    }

    /// Bölgede olmayan kullanıcının talebi bölgenin girdi talebine girmez (o
    /// talep üretici bölgelere dışa satım olarak yazılır; iki kez sayılmaz).
    /// Ege'de un yoksa tahılı yalnız un ister: talebi sıfırdır; tuzu yalnız
    /// ekmek ister. Talebi sıfır olan tür bölgede kapalı (seviyesiz) başlar.
    #[test]
    fn an_absent_user_adds_no_local_demand_and_an_unwanted_type_starts_closed() {
        let (_, _, first) = baseline();
        let i = Region::Ege.index();
        let needed = first.wellbeing[i].needs[moneywar_society::Need::Food as usize].needed;
        let bread = market::demand(needed, first.income[i].essentials_bps).unwrap();
        let mut chain: Vec<FacilityType> = bakery_chain(true).all().cloned().collect();
        let mut land = [10_000; Region::COUNT];
        land[Region::Ege.index()] = 0;
        chain[1].land_bps = Some(land);
        let millless = Types::from_list(chain).unwrap();
        let demands = start_demands(&millless, &first, (Region::Ege, None), &[]).unwrap();
        // Unun kendi talebi kalır: üretici bölgelere dışa satım olarak yazılır.
        assert_eq!(demands, [bread, bread, bread.div_ceil(2), 0]);
        let refs = [None, Some(900), None, None];
        let (_, local, _) = start_with(&millless, (Region::Ege, 0), &refs).unwrap();
        let grain = &local.of(Kind::at(3)).unwrap().company;
        assert!(grain.is_closed());
        assert_eq!((grain.cash, grain.stock, grain.jobs), (0, 0, 0));
        assert!(grain.price > 0, "yerel alıcıların dayanağı");
        assert!(!local.of(Kind::at(2)).unwrap().company.is_closed());
    }

    /// Fiyat turunda olmayan girdinin dayanağı henüz yoksa onu kullanan türün
    /// fiyatı da yoktur; dayanak gelince fiyatlanır. Olmayan türün fiyatı yoktur.
    #[test]
    fn the_price_round_waits_for_an_absent_input() {
        let types = saltless(Region::Ege);
        let (scenario, state, first) = baseline();
        let rules = crate::finance::tests::rules();
        let book = Rulebook::new(&rules, &types, Region::Ege).unwrap();
        let round = |refs: &[Option<u64>]| {
            start_prices(
                &scenario,
                &state,
                Region::Ege,
                &first,
                (&book, &types),
                (refs, &[]),
            )
            .unwrap()
        };
        let first_round = round(&[]);
        assert_eq!(
            (first_round[0], first_round[1], first_round[2]),
            (None, None, None)
        );
        assert!(first_round[3].is_some());
        let mut refs = vec![None; 4];
        refs[2] = Some(77);
        let second = round(&refs);
        assert!(second[0].is_some() && second[1].is_some());
        assert_eq!(second[2], None);
    }

    /// Kalibrasyon girdiyi yerel fiyatla ülke dayanağının küçüğüyle fiyatlar:
    /// dayanak yerel kömürden ucuzsa payın dış girdi bedeli büyür (kıtlık dış
    /// bedele gömülmez); pahalıysa ya da yoksa yerel fiyat kalır. Tesisin gerçek
    /// birim maliyeti yine yerel kömürledir.
    #[test]
    fn the_calibration_prices_an_input_at_the_cheaper_of_local_and_country() {
        let types = heated_chain(Some(2_000));
        let start = |refs: &[Option<u64>]| start_with(&types, (Region::Ege, 10_000), refs);
        let (_, local, book) = start(&[]).unwrap();
        let coal = local.of(Kind::at(5)).unwrap().company.price;
        let fuel = |book: &Rulebook| book.of(Kind::at(4)).unwrap().input_cost;
        let with = |price| {
            let mut refs = vec![None; 6];
            refs[5] = Some(price);
            refs
        };
        let (_, _, cheap) = start(&with(coal / 2)).unwrap();
        assert!(
            fuel(&cheap) > fuel(&book),
            "ucuz dayanak dış bedeli büyütür"
        );
        // 1,5 kömür: dış bedel tam kömür farkı × 1,5 kadar büyür (yuvarlamayla).
        let gap = (coal - coal / 2) * 15_000 / 10_000;
        assert!(fuel(&cheap).abs_diff(fuel(&book) + gap) <= 2, "{gap}");
        for refs in [with(coal), with(coal * 2), vec![None; 6]] {
            let (_, _, same) = start(&refs).unwrap();
            assert_eq!(fuel(&same), fuel(&book), "dayanak yerelden pahalıysa yerel");
        }
        // Dayanak başka türdeyse kömür yerel kalır.
        let mut other = vec![None; 6];
        other[0] = Some(1);
        assert_eq!(fuel(&start(&other).unwrap().2), fuel(&book));
    }

    /// Fırın zincirinin yanına tuzdan (0,5) ev eşyası yapan tesis (4) eklenir;
    /// malı sepet malıdır, payı `share` (temel ihtiyaç dışındaki sepetin payı).
    fn durable_chain(share: u32) -> Types {
        let mut list: Vec<FacilityType> = bakery_chain(true).all().cloned().collect();
        let mut durable = crate::kinds::tests::plain(4, &[(2, 5_000)]);
        durable.output_per_worker = 500;
        durable.basket_bps = Some(share);
        list.push(durable);
        Types::from_list(list).unwrap()
    }

    /// Sepet malı yalnız sepetten düşülür (temel ihtiyaçtan değil); fiyatı,
    /// payıyla temel ihtiyaç dışındaki sepetten kurulur (bütün tesisin başlangıç
    /// fiyatı `pay × (sepet − temel ihtiyaç)`'ı aşmayan en büyük); başlangıç
    /// talebi buradaki kişiler × `remaining_bps`'tir; ayın sepetine tesis
    /// fiyatıyla geri eklenir, temel ihtiyaca eklenmez. Başlangıçta sepet ve
    /// temel ihtiyaç yine birebir senaryonundur.
    #[test]
    fn a_basket_good_is_taken_out_of_the_basket_only() {
        use moneywar_society::Need;
        let (scenario, _, first) = baseline();
        let economy = &scenario.region(Region::Ege).economy;
        let types = durable_chain(2_000);
        let (setup, local, book) = start_in(&types, Region::Ege, 5_000).unwrap();
        let (bread_only, ..) = start_in(&bakery_chain(true), Region::Ege, 5_000).unwrap();
        assert_eq!(
            setup.essentials_rest, bread_only.essentials_rest,
            "temel ihtiyaç aynı"
        );
        let taken = bread_only.basket_rest - setup.basket_rest;
        let target = (economy.basket - economy.essentials_cost) * 2_000 / 10_000;
        assert!(taken <= target && taken + 2 >= target, "{taken} / {target}");
        let durable = local.of(Kind::at(4)).unwrap();
        assert_eq!(durable.materials.len(), 1);
        assert_ne!(
            book.of(Kind::at(4)).unwrap().input_cost,
            100,
            "dış bedel paydan"
        );
        let i = Region::Ege.index();
        let people = first.wellbeing[i].needs[Need::Food as usize].needed;
        let demands = start_demands(&types, &first, (Region::Ege, None), &[]).unwrap();
        assert_eq!(
            demands[4],
            market::demand(people, first.income[i].remaining_bps).unwrap()
        );
        assert!(demands[4] > 0);
        assert_eq!(
            demands[2],
            demands[0].div_ceil(2) + demands[1].div_ceil(5) + demands[4].div_ceil(2)
        );
        let input = scenario.input(1).regions[i].clone();
        let (shared, _) = setup
            .conditions((&input, &input), &local, &book, &types)
            .unwrap();
        let bread = local.of(Kind::at(0)).unwrap().company.price;
        let index = |v| ratio(v, input.economy.basket, setup.basket).unwrap();
        assert_eq!(shared.essentials, index(setup.essentials_rest) + bread);
        assert_eq!(
            shared.basket,
            index(setup.basket_rest) + bread + durable.company.price
        );
        // Payı tesisin kendi maliyetine yetmiyorsa başlamaz.
        assert!(matches!(
            start_in(&durable_chain(1), Region::Ege, 5_000),
            Err(CompanyError::InvalidStart { .. })
        ));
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
        assert!(c.has_materials);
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
        let c = plant_conditions(&plant, (400, 1_000), 10_000, &inputs).unwrap();
        // 400 + 30 + ⌈9 × 0,5⌉.
        assert_eq!(c.input_cost, 435);
        assert!(c.has_materials);
        // Tuz 49: bir aylık (50) yok.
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
        let c = plant_conditions(&short(49), (400, 1_000), 10_000, &inputs).unwrap();
        assert!(!c.has_materials);
        assert!(plant_conditions(&plant, (400, 1_000), 10_000, &inputs[..1]).is_err());
    }

    /// Girdili tesis de hasat bağının verimini alır (gübre kullanan tarla): verim
    /// koşullara geçer. Girdiler yine ayrıca aranır.
    #[test]
    fn a_plant_with_inputs_takes_its_harvest() {
        let plant = Plant {
            kind: Kind::FOOD,
            company: Company {
                expected_demand: 100,
                ..ready()
            },
            materials: vec![Materials {
                stock: 100,
                cost: 30,
            }],
            input_bps: 10_000,
            base_input_bps: 10_000,
        };
        let grain = grain();
        let at = |harvest| plant_conditions(&plant, (400, 1_000), harvest, &grain);
        let half = at(5_000).unwrap();
        assert_eq!(half.harvest_bps, 5_000);
        let none = at(0).unwrap();
        assert_eq!(none.harvest_bps, 0);
        assert_eq!((none.input_cost, none.has_materials), (430, true));
    }

    /// Kaynağa bağlı, gübre kullanan tarla zincirde gübreden önce kurulur ve
    /// başlar: girdi stoğuyla, fiyatına gübrenin başlangıç fiyatı girerek; verimi
    /// kaynağın, hasadı gıda arzının. Koşullarda hasat gıda arzını izler.
    #[test]
    fn a_farm_with_inputs_starts_with_its_inputs_and_follows_the_harvest() {
        let (scenario, state, first) = baseline();
        let rules = crate::finance::tests::rules();
        let farm = |fertilizer: bool| {
            let mut farm = crate::kinds::tests::plain(1, &[]);
            if fertilizer {
                farm.inputs.push(Input {
                    good: Kind::at(2),
                    amount_bps: 2_000,
                });
            }
            farm.output_per_worker = 50;
            farm.land_bps = Some([20_000; Region::COUNT]);
            farm.yield_from = Some(Feed::Food);
            farm.orders = crate::OrderRules {
                spare_bps: 5_000,
                speed_bps: 2_500,
            };
            let mut food = crate::kinds::tests::plain(0, &[(1, 10_000)]);
            food.feeds = Some(Feed::Food);
            food.output_per_worker = 50;
            let mut list = vec![food, farm, crate::kinds::tests::plain(2, &[])];
            list[2].output_per_worker = 500;
            Types::from_list(list).unwrap()
        };
        let start = |types: &Types| {
            let book = Rulebook::new(&rules, types, Region::Ege).unwrap();
            let started = start_local(
                &scenario,
                &state,
                Region::Ege,
                &first,
                (&book, types),
                (&[], (&[], &[])),
            )
            .unwrap();
            (started, book)
        };
        let types = farm(true);
        let ((setup, local, book), _) = start(&types);
        let ((_, bare, _), _) = start(&farm(false));
        let bare_price = bare.of(Kind::at(1)).unwrap().company.price;
        let grown = local.of(Kind::at(1)).unwrap();
        let fertilizer = local.of(Kind::at(2)).unwrap();
        assert_eq!(grown.materials.len(), 1);
        assert!(grown.materials[0].stock > 0);
        assert_eq!(grown.materials[0].cost, fertilizer.company.price);
        assert_eq!(
            book.of(Kind::at(1)).unwrap().output_per_worker,
            100,
            "kaynak verimi"
        );
        assert!(
            grown.company.price > bare_price,
            "gübrenin bedeli fiyata girer"
        );
        let mut now = scenario.input(1).regions[Region::Ege.index()].clone();
        let calm = now.clone();
        now.living.supplies[moneywar_society::Supply::Food as usize] /= 2;
        let (_, all) = setup
            .conditions((&now, &calm), &local, &book, &types)
            .unwrap();
        assert_eq!(all[1].harvest_bps, 5_000, "girdili tarla da hasadı izler");
        assert_eq!(all[0].harvest_bps, 10_000, "hasat bağı olmayan tür normal");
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
        let grain = grain();
        let c = plant_conditions(&plant, (400, 1_000), 10_000, &grain).unwrap();
        assert_eq!(
            (c.priced_outside_cost, c.input_cost, c.outside_cost),
            (400, 430, 364)
        );
        let dear = Plant {
            base_input_bps: 11_000,
            ..plant
        };
        let c = plant_conditions(&dear, (400, 1_000), 10_000, &grain).unwrap();
        assert_eq!(
            (c.priced_outside_cost, c.input_cost, c.outside_cost),
            (440, 470, 364)
        );
    }
}
