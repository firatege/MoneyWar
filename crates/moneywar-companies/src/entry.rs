//! Firmanın, tesisi olmayan bölgeye girişi (D2c). Kurallar koddan önce
//! `docs/company-rivals-plan.md` dosyasına yazıldı.
//!
//! Firma her ay, olmadığı her bölge için yeni bir tesisin kaç ayda kendini
//! ödeyeceğini tahmin eder; süre sınırın altındaysa ve kasası yetiyorsa girer.
//! Bedelin tamamı karar ayında kasadan çıkar; tesis yapım bitince açılır.
//!
//! Tahmin, seçim ve kasa sınırı her zaman tam iş yeri bedeli ve tam yapım
//! süresiyle yapılır; bölgede satılık yer olması girişi kabul ettiremez ve
//! kazananı değiştiremez. Kabul edilen giriş, ancak ondan sonra satılık yerleri
//! hurda fiyatına devralır ve daha erken açılır.

use moneywar_society::Region;
use serde::{Deserialize, Serialize};

use crate::{
    Company, CompanyError, Firm, FirmReport, FirmRules, FoodRules, Materials, Plant, Purchase,
    company::{Local, PROFIT_MONTHS, Streaks, core_cost, jobs_for, normal_price, unit_cost},
    firm::Owners,
    math::{BPS, add, approach, mul, ratio, share},
    sale::Vacancy,
    shop::{self, Stand},
};

/// Yeni tesis, açılıştan bu kadar ay sonra beklediği satışa göre kurulur.
const FIRST_YEAR: u32 = 12;

/// Giriş kuralları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryRules {
    /// Yeni tesisin büyüklüğü, bölgedeki ortalama tesise göre.
    pub size_bps: u32,
    pub build_months: u32,
    /// Tahminin baktığı, açılıştan sonraki aylar.
    pub forecast_months: u32,
    /// Yapım dahil geri ödeme sınırı: normalde ve kötü durumda.
    pub payback_months: u32,
    pub bad_payback_months: u32,
    /// Kötü durum: talep bu kadarına iner, iş yeri bedeli bu kadarına çıkar.
    pub bad_demand_bps: u32,
    pub bad_place_bps: u32,
    /// Kapanan tesisin iş yerlerini devralan firma, yeni iş yeri bedelinin bu
    /// kadarını eski sahibine öder ve tesisi bu kadar ayda açar.
    pub scrap_bps: u32,
    pub handover_months: u32,
    /// Kapanan tesisin iş yerleri bu kadar ay satılık kalır; sıfır, satış yok.
    pub sale_months: u32,
}

/// Yapımı süren yeni tesis; parası ödenmiştir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub firm: usize,
    /// Bölgenin sırası (`Region::index`).
    pub region: usize,
    pub months_left: u32,
    /// Firmanın kasasından çıkan: iş yerleri, ilk mal ve tesisin kasası.
    pub paid: u64,
    /// Bunun iş yerlerine (ustalara) ve ilk mal ile ham maddeye (tedarikçilere)
    /// giden kısımları; kalanı tesisin kasasıdır.
    pub place: u64,
    pub goods: u64,
    /// Kapanan tesisten devralınan iş yerleri, `place` içinden eski sahibine
    /// giden para ve eski sahip. `seller` `None` iken `to_seller`, kapanan
    /// tesisin bağımsız sahibine gider ve oyundan çıkar; devralma yoksa sıfırdır.
    pub reused: u64,
    pub to_seller: u64,
    pub seller: Option<usize>,
    /// Hiçbir yer satılık olmasaydı ödenecek olan: bütün iş yerleri tam fiyatla.
    /// Kasa sınırı ve seçim bununla yapılır.
    pub full_paid: u64,
    /// Tahmin edilen geri ödeme, tam iş yeri bedeli ve tam yapım süresiyle (ay).
    pub payback: u32,
    /// Açılacak tesis.
    pub plant: Plant,
}

/// Bir ayın giriş kayıtları.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct EntryReport {
    /// Bu ay karar verilen girişler.
    pub started: Vec<Entry>,
    /// Bu ay açılan tesisler. İlk malları ve ham maddeleri dışarıdan gelir;
    /// parası karar ayında ödenmiştir.
    pub opened: Vec<Entry>,
    /// Eşitlik bozulamadığı için vazgeçilen seçimler: firmanın iki bölge
    /// arasında ya da bir bölgede iki firmanın arasında.
    pub ties: u32,
    /// Bağımsız sahibin kapanan tesisinden devralınan yerlerin parası: oyundan
    /// çıkar.
    pub to_outside: u64,
}

/// Bir bölgenin, giriş kararının baktığı ay sonu durumu.
pub(crate) struct Site<'a> {
    pub local: &'a Local,
    /// Hanelerin bu ay parasının yettiği gıda.
    pub demand: u64,
    /// Bölgedeki tesislerin ödediği en yüksek maaş (primli): yeni tesis işçi
    /// bulmak için bunu ödemeyi göze almalıdır.
    pub wage: u64,
    /// Dış girdinin normal bedeli.
    pub outside_cost: u64,
    pub place_value: u64,
    /// Bölgede iş arayanlar.
    pub idle: u64,
    /// Bölgenin satılık iş yerleri.
    pub sale: Option<Vacancy>,
}

/// Yeni tesisin iş yerlerinin bedeli: devralınanlar hurda fiyatına eski
/// sahibinden, kalanı tam fiyata yapılır. Firma kendi kapanan tesisini devralmaz.
struct Places {
    cost: u64,
    reused: u64,
    to_seller: u64,
    seller: Option<usize>,
    months: u32,
}

fn places(
    firm: usize,
    capacity: u64,
    site: &Site,
    rules: &EntryRules,
) -> Result<Places, CompanyError> {
    let sale = site.sale.filter(|sale| sale.seller != Some(firm));
    let reused = sale.map_or(0, |sale| sale.capacity.min(capacity));
    let to_seller = mul(reused, share(site.place_value, rules.scrap_bps)?)?;
    let built = mul(capacity - reused, site.place_value)?;
    Ok(Places {
        cost: add(to_seller, built)?,
        reused,
        to_seller,
        seller: sale.filter(|_| reused > 0).and_then(|sale| sale.seller),
        months: match reused {
            0 => rules.build_months,
            _ => rules.handover_months,
        },
    })
}

/// Bölgelerin gıda kuralları, firma ve giriş kuralları.
type Rules<'a> = (
    &'a [&'a FoodRules; Region::COUNT],
    &'a FirmRules,
    &'a EntryRules,
);

pub(crate) struct Decided {
    pub firms: Vec<Firm>,
    pub reports: Vec<FirmReport>,
    pub started: Vec<Entry>,
    /// Bu ay satın alınan tesisler.
    pub bought: Vec<Purchase>,
    pub ties: u32,
    pub to_outside: u64,
}

/// Seçimin baktığı: kimin, nereye, kaç ayda döneceği ve ne kadar parayla.
pub(crate) trait Bid {
    fn firm(&self) -> usize;
    fn region(&self) -> usize;
    fn payback(&self) -> u32;
    /// Girişte tam bedel (satılık yer seçimi değiştirmez), satın almada fiyat.
    fn money(&self) -> u64;
}

impl Bid for Entry {
    fn firm(&self) -> usize {
        self.firm
    }
    fn region(&self) -> usize {
        self.region
    }
    fn payback(&self) -> u32 {
        self.payback
    }
    fn money(&self) -> u64 {
        self.full_paid
    }
}

impl Bid for Purchase {
    fn firm(&self) -> usize {
        self.firm
    }
    fn region(&self) -> usize {
        self.region
    }
    fn payback(&self) -> u32 {
        self.payback
    }
    fn money(&self) -> u64 {
        self.price
    }
}

/// Firmanın bir ayda yapabileceği tek yeni iş.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Move {
    Enter(Box<Entry>),
    Buy(Purchase),
}

impl Move {
    fn bid(&self) -> &dyn Bid {
        match self {
            Self::Enter(entry) => entry.as_ref(),
            Self::Buy(purchase) => purchase,
        }
    }
}

impl Bid for Move {
    fn firm(&self) -> usize {
        self.bid().firm()
    }
    fn region(&self) -> usize {
        self.bid().region()
    }
    fn payback(&self) -> u32 {
        self.bid().payback()
    }
    fn money(&self) -> u64 {
        self.bid().money()
    }
}

/// Yapımı bir ay ilerletir: süren yapımlar ve bu ay açılacak tesisler.
pub(crate) fn advance(building: &[Entry]) -> (Vec<Entry>, Vec<Entry>) {
    let (ready, waiting): (Vec<&Entry>, Vec<&Entry>) =
        building.iter().partition(|entry| entry.months_left <= 1);
    let waiting = (waiting.into_iter())
        .map(|entry| Entry {
            months_left: entry.months_left - 1,
            ..entry.clone()
        })
        .collect();
    (waiting, ready.into_iter().cloned().collect())
}

/// Biten tesisleri bölgelerine ve sahiplerine ekler; ikisi de `ready` sırasıyla.
pub(crate) fn open(
    locals: [Local; Region::COUNT],
    owners: &Owners,
    ready: &[Entry],
) -> Result<([Local; Region::COUNT], Owners), CompanyError> {
    let mine = |region: usize| ready.iter().filter(move |entry| entry.region == region);
    let locals: Vec<Local> = (locals.into_iter().enumerate())
        .map(|(region, local)| {
            let new = mine(region).map(|entry| entry.plant.clone());
            let plants = local.plants.into_iter().chain(new).collect();
            Local { plants, ..local }
        })
        .collect();
    let locals = (locals.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı"))?;
    let owners = std::array::from_fn(|region| {
        let new = mine(region).map(|entry| Some(entry.firm));
        owners[region].iter().copied().chain(new).collect()
    });
    Ok((locals, owners))
}

/// Firmanın bu bölgeye açacağı tesis ve geri ödemesi; sınırları geçemezse yoktur.
fn offer(
    (firm, region): (usize, usize),
    site: &Site,
    building: &[Entry],
    (foods, firms, rules): Rules,
) -> Result<Option<Entry>, CompanyError> {
    let food = foods[region];
    let plants = &site.local.plants;
    let Ok(count @ 1..) = u64::try_from(plants.len()) else {
        return Ok(None);
    };
    let total = |pick: fn(&Company) -> u64| {
        plants
            .iter()
            .try_fold(0, |sum, plant| add(sum, pick(&plant.company)))
    };
    let capacity = share(total(|c| c.capacity)? / count, rules.size_bps)?.max(1);
    let jobs = share(capacity, food.start_use_bps)?.max(1);
    if !has_workers(site, building, region, jobs)? {
        return Ok(None);
    }
    let fill_bps = total(|c| c.expected_fill_bps)? / count;
    let output = ratio(mul(jobs, food.output_per_worker)?, fill_bps, u64::from(BPS))?;
    if output == 0 || fill_bps == 0 {
        return Ok(None);
    }
    let input_bps = (firms.input_bps.get(firm).copied())
        .ok_or(CompanyError::Inconsistent("verimi olmayan firma"))?;
    let material = site.local.raw.price;
    let cost = unit_cost(
        site.wage,
        add(share(site.outside_cost, input_bps)?, material)?,
        u64::from(BPS),
        food,
    )?;
    let price = normal_price(cost, food)?;
    // Satılık yerler tahmini değiştirmez: bedel, hiçbir şey satılık değilmiş gibi.
    let place = mul(capacity, site.place_value)?;
    let stands = stands(site.local, building, region, (price, capacity))?;
    let margin = price.saturating_sub(cost);
    let span = (rules.forecast_months, food);
    // Önce malı hiç tükenmeyen tesis: ilk yılın sonunda ne kadar mal istenir?
    let free = Newcomer {
        output,
        margin,
        start: None,
        fixed: 0,
    };
    let demand = (forecast(&stands, site.demand, free, place, span)?.first_year).clamp(1, output);
    // Çekirdek kadro her ay ödenir ve küçük tesisin fiyatını yükseltir.
    let (price, fixed) = with_core(cost, demand, site.wage, food)?;
    let stands = self::stands(site.local, building, region, (price, capacity))?;
    let newcomer = Newcomer {
        start: Some(demand),
        margin: price.saturating_sub(cost),
        fixed,
        ..free
    };
    let within = |months, limit| with_build(months, rules.build_months, limit);
    let normal = forecast(&stands, site.demand, newcomer, place, span)?;
    let bad = forecast(
        &stands,
        share(site.demand, rules.bad_demand_bps)?,
        newcomer,
        share(place, rules.bad_place_bps)?,
        span,
    )?;
    let limits = (
        within(normal.payback, rules.payback_months),
        within(bad.payback, rules.bad_payback_months),
    );
    let (Some(payback), Some(_)) = limits else {
        return Ok(None);
    };
    let sized = (demand, jobs, capacity, fill_bps);
    let (plant, goods) = first_plant(sized, (cost, material, price), (site.wage, input_bps), food)?;
    let deal = places(firm, capacity, site, rules)?;
    let rest = add(plant.company.cash, goods)?;
    Ok(Some(Entry {
        firm,
        region,
        months_left: deal.months,
        paid: add(deal.cost, rest)?,
        place: deal.cost,
        goods,
        reused: deal.reused,
        to_seller: deal.to_seller,
        seller: deal.seller,
        full_paid: add(place, rest)?,
        payback,
        plant,
    }))
}

/// Tesis ilk yılın sonunda beklediği satışa göre açılır; boş kadro ve satılmayan
/// mal ilk yılı zarara sokardı. İlk malının ve ham maddesinin bedeliyle döner.
fn first_plant(
    (demand, most_jobs, capacity, fill_bps): (u64, u64, u64, u64),
    (cost, material, price): (u64, u64, u64),
    (wage, input_bps): (u64, u32),
    food: &FoodRules,
) -> Result<(Plant, u64), CompanyError> {
    let workers = add(demand.div_ceil(food.output_per_worker), food.core_crew)?;
    let jobs = jobs_for(workers, fill_bps)?.clamp(1, most_jobs);
    let stock = add(demand, share(demand, food.spare_stock_bps)?)?;
    let materials = add(demand, share(demand, food.raw.spare_bps)?)?;
    let company = Company {
        cash: mul(mul(jobs, wage)?, u64::from(food.start_cash_months))?,
        stock,
        jobs,
        capacity,
        price,
        expected_demand: demand,
        expected_fill_bps: fill_bps,
        ..empty_company()
    };
    let plant = Plant {
        company,
        materials: Materials {
            stock: materials,
            cost: material,
        },
        points: 0,
        input_bps,
        // Yeni tesisin kendi bedeli normaldir; `input_bps` firmanın verimidir.
        base_input_bps: BPS,
        was_short: false,
    };
    Ok((plant, add(mul(stock, cost)?, mul(materials, material)?)?))
}

/// Yapım ayları eklenmiş geri ödeme; sınırı aşıyorsa yoktur.
fn with_build(months: Option<u32>, build: u32, limit: u32) -> Option<u32> {
    months
        .and_then(|months| months.checked_add(build))
        .filter(|months| *months <= limit)
}

/// Bölgedeki işsizler, yapımı süren tesislerin bekledikleri düşülünce yeter mi?
fn has_workers(
    site: &Site,
    building: &[Entry],
    region: usize,
    jobs: u64,
) -> Result<bool, CompanyError> {
    let coming = (building.iter())
        .filter(|entry| entry.region == region)
        .try_fold(0, |sum, entry| add(sum, entry.plant.company.jobs))?;
    Ok(site.idle.saturating_sub(coming) >= jobs)
}

/// Firmanın, henüz hiçbir şeyi olmayan yeni tesisi.
pub(crate) fn empty_company() -> Company {
    Company {
        cash: 0,
        stock: 0,
        jobs: 0,
        staff: 0,
        capacity: 0,
        project: None,
        price: 0,
        expected_demand: 0,
        expected_yield_bps: u64::from(BPS),
        expected_fill_bps: 0,
        premium_bps: 0,
        move_carry: 0,
        staff_part: 0,
        streaks: Streaks::default(),
        profits: [0; PROFIT_MONTHS],
        last_takeover: None,
        by_firm: true,
        grant: None,
    }
}

/// Tahmindeki tezgâhlar: bölgenin tesisleri, yapımı sürenler ve en sonda
/// `(fiyat, iş yeri)` ile yeni giren.
fn stands(
    local: &Local,
    building: &[Entry],
    region: usize,
    (price, capacity): (u64, u64),
) -> Result<Vec<Stand>, CompanyError> {
    let open = local.plants.iter().map(|plant| stand(plant, plant.points));
    let coming = (building.iter())
        .filter(|entry| entry.region == region)
        .map(|entry| stand(&entry.plant, 0));
    let newcomer = Stand {
        points: 0,
        price,
        stock: 1,
        was_short: false,
        capacity,
    };
    open.chain(coming).chain([Ok(newcomer)]).collect()
}

/// Tahminde her tesisin malı vardır. Yapımdaki tesisler ve süren büyümeler
/// bitmiş sayılır: gerçek seçim yalnız açık iş yerlerine bakar, ama yeni tesis
/// açıldığında rakipleri büyümüş olacaktır (temkinli taraf).
fn stand(plant: &Plant, points: u64) -> Result<Stand, CompanyError> {
    Ok(Stand {
        points,
        price: plant.company.price,
        stock: 1,
        was_short: false,
        capacity: plant.company.planned_capacity()?,
    })
}

/// Çekirdek kadroyla birlikte fiyat ve kadronun aylık maaşı.
fn with_core(
    cost: u64,
    demand: u64,
    wage: u64,
    rules: &FoodRules,
) -> Result<(u64, u64), CompanyError> {
    let cost = add(cost, core_cost(wage, demand, rules)?)?;
    Ok((normal_price(cost, rules)?, mul(wage, rules.core_crew)?))
}

/// Tahminin sonucu.
struct Forecast {
    /// Birikmiş kazancın iş yeri bedelini geçtiği ay (açılıştan sonra).
    payback: Option<u32>,
    /// On ikinci ayda (tahmin kısaysa son ayda) istenen aylık mal.
    first_year: u64,
}

/// Tahmindeki yeni tesis: en çok üretebileceği, bir birimin kazancı ve açılışta
/// beklediği aylık satış (`None`: malı hiç tükenmez).
#[derive(Clone, Copy)]
struct Newcomer {
    output: u64,
    margin: u64,
    start: Option<u64>,
    /// Çekirdek kadronun aylık maaşı.
    fixed: u64,
}

/// Müşteri kuralını yürütür; son tesis yeni girendir. Yeni tesis beklediği
/// kadar üretir, beklentisini istenen mala doğru yavaşça düzeltir ve malı
/// tükenirse ertesi ay müşteri kaybeder: gerçek tesisin yavaş büyümesi budur.
fn forecast(
    stands: &[Stand],
    demand: u64,
    newcomer: Newcomer,
    place: u64,
    (months, rules): (u32, &FoodRules),
) -> Result<Forecast, CompanyError> {
    let Newcomer { output, margin, .. } = newcomer;
    let mut stands = stands.to_vec();
    let (mut earned, mut payback, mut first_year) = (0_i128, None, 0);
    let mut expected = newcomer.start.unwrap_or(output).min(output);
    let mut stock = add(expected, share(expected, rules.spare_stock_bps)?)?;
    for month in 1..=months {
        let points = shop::choose(&stands, &rules.market)?;
        let all = points.iter().try_fold(0, |sum, p| add(sum, *p))?;
        let mine = points.last().copied().unwrap_or(0);
        let asked = match all {
            0 => 0,
            all => ratio(demand, mine, all)?,
        };
        let sold = match newcomer.start {
            Some(_) => asked.min(stock),
            None => asked.min(output),
        };
        earned += i128::from(mul(sold, margin)?) - i128::from(newcomer.fixed);
        if payback.is_none() && earned >= i128::from(place) {
            payback = Some(month);
        }
        if month <= FIRST_YEAR {
            first_year = asked.min(output);
        }
        let last = stands.len().saturating_sub(1);
        stands = (stands.iter().zip(points).enumerate())
            .map(|(at, (stand, points))| Stand {
                points,
                was_short: at == last && asked > sold,
                ..*stand
            })
            .collect();
        stock = add(stock - sold.min(stock), expected)?;
        expected = approach(expected, asked, rules.learning_bps)?.min(output);
    }
    Ok(Forecast {
        payback,
        first_year,
    })
}

/// Firmanın bu bölgeye komşu bir bölgede tesisi var mı?
fn is_near(firm: usize, region: usize, owners: &Owners, neighbors: &[(Region, Region)]) -> bool {
    let has = |at: Region| owners[at.index()].contains(&Some(firm));
    (neighbors.iter())
        .any(|(a, b)| (a.index() == region && has(*b)) || (b.index() == region && has(*a)))
}

/// Geri ödemesi en kısa olan; eşitlikte komşuda tesisi olan; yine eşitlikte
/// en az parayla gelen (girişte tam fiyatla; satılık yer seçimi değiştirmez).
/// Eşitlik sürerse kimse seçilmez (`Err`); sıra ve numara kullanılmaz.
fn best<'a, T: Bid>(offers: &[&'a T], is_near: impl Fn(&T) -> bool) -> Result<Option<&'a T>, ()> {
    let Some(shortest) = offers.iter().map(|offer| offer.payback()).min() else {
        return Ok(None);
    };
    let first: Vec<&T> = (offers.iter().copied())
        .filter(|offer| offer.payback() == shortest)
        .collect();
    let near: Vec<&T> = (first.iter().copied())
        .filter(|offer| is_near(offer))
        .collect();
    let rivals = if near.is_empty() { first } else { near };
    let cheapest = rivals.iter().map(|offer| offer.money()).min();
    let cheap: Vec<&T> = (rivals.iter().copied())
        .filter(|offer| Some(offer.money()) == cheapest)
        .collect();
    match cheap.as_slice() {
        [one] => Ok(Some(one)),
        _ => Err(()),
    }
}

/// Bu ayın kararları. Yapımı süren firma hiçbir şey yapmaz; diğerleri en iyi
/// girişlerini ve en iyi satın almalarını (`purchases`, kasaya yetenler) geri
/// ödemeyle karşılaştırır, birini seçer. Bir bölgede ayda en çok bir yeni iş olur.
pub(crate) fn decide(
    (firms, reports): (&[Firm], &[FirmReport]),
    owners: &Owners,
    (building, purchases): (&[Entry], &[Purchase]),
    sites: &[Site; Region::COUNT],
    rules: Rules,
    neighbors: &[(Region, Region)],
) -> Result<Decided, CompanyError> {
    let near = |offer: &Move| is_near(offer.firm(), offer.region(), owners, neighbors);
    let mut ties = 0;
    let mut choices = Vec::new();
    for (firm, state) in firms.iter().enumerate() {
        if building.iter().any(|entry| entry.firm == firm) {
            continue;
        }
        let entries = (0..Region::COUNT)
            .filter(|region| !owners[*region].contains(&Some(firm)))
            .map(|region| offer((firm, region), &sites[region], building, rules))
            .collect::<Result<Vec<_>, _>>()?;
        let entries = (entries.into_iter().flatten())
            .filter(|entry| entry.full_paid <= state.fund)
            .map(|entry| Move::Enter(Box::new(entry)));
        let buys = (purchases.iter())
            .filter(|purchase| purchase.firm == firm)
            .map(|purchase| Move::Buy(purchase.clone()));
        let offers: Vec<Move> = entries.chain(buys).collect();
        match best(&offers.iter().collect::<Vec<_>>(), near) {
            Ok(choice) => choices.extend(choice.cloned()),
            Err(()) => ties += 1,
        }
    }
    let (mut started, mut bought) = (Vec::new(), Vec::new());
    for region in 0..Region::COUNT {
        let rivals: Vec<&Move> = choices.iter().filter(|m| m.region() == region).collect();
        match best(&rivals, near) {
            Ok(Some(Move::Enter(entry))) => started.push(entry.as_ref().clone()),
            Ok(Some(Move::Buy(purchase))) => bought.push(purchase.clone()),
            Ok(None) => {}
            Err(()) => ties += 1,
        }
    }
    let (firms, reports) = pay(firms, reports, &started, &bought)?;
    let to_outside = (started.iter())
        .filter(|entry| entry.seller.is_none())
        .try_fold(0, |sum, entry| add(sum, entry.to_seller))?;
    Ok(Decided {
        firms,
        reports,
        started,
        bought,
        ties,
        to_outside,
    })
}

/// Girişin ve satın almanın parası firma kasasından çıkar; devralınan yerlerin
/// parası satıcı firmaya girer.
fn pay(
    firms: &[Firm],
    reports: &[FirmReport],
    started: &[Entry],
    bought: &[Purchase],
) -> Result<(Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let paid = |firm: usize| {
        (started.iter())
            .filter(|entry| entry.firm == firm)
            .try_fold(0, |sum, entry| add(sum, entry.paid))
    };
    let spent = |firm: usize| {
        (bought.iter())
            .filter(|purchase| purchase.firm == firm)
            .try_fold(0, |sum, purchase| add(sum, purchase.price))
    };
    let sold = |firm: usize| {
        (started.iter())
            .filter(|entry| entry.seller == Some(firm))
            .try_fold(0, |sum, entry| add(sum, entry.to_seller))
    };
    let mut funds = Vec::with_capacity(firms.len());
    let mut books = Vec::with_capacity(reports.len());
    for (firm, (state, report)) in firms.iter().zip(reports).enumerate() {
        let (paid, spent, sold) = (paid(firm)?, spent(firm)?, sold(firm)?);
        let out = add(paid, spent)?;
        let short = || CompanyError::Inconsistent("kasa yetmedi");
        funds.push(Firm {
            fund: add(state.fund.checked_sub(out).ok_or_else(short)?, sold)?,
        });
        books.push(FirmReport {
            entered: paid,
            bought: spent,
            sold,
            closing: add(report.closing.checked_sub(out).ok_or_else(short)?, sold)?,
            ..report.clone()
        });
    }
    Ok((funds, books))
}

/// Devralma kaydı tutarlı mı? Devralınan iş yerleri bölgenin satılık yerlerini
/// ve tesisin boyunu aşmaz, parası hurda fiyatıdır ve eski sahibine gider;
/// firma kendi tesisinin yerlerini devralmaz. Devralma yoksa hiçbir şey ödenmez
/// ve yapım tam sürer.
fn is_fair_sale(entry: &Entry, site: &Site, rules: &EntryRules) -> bool {
    let scrap = u128::from(site.place_value) * u128::from(rules.scrap_bps) / u128::from(BPS);
    let paid = u128::from(entry.to_seller) == u128::from(entry.reused) * scrap;
    match (entry.reused, site.sale) {
        (0, _) => paid && entry.seller.is_none() && entry.months_left == rules.build_months,
        (reused, Some(sale)) => {
            paid && reused <= sale.capacity
                && reused <= entry.plant.company.capacity
                && sale.region == entry.region
                && entry.seller == sale.seller
                && sale.seller != Some(entry.firm)
                && entry.months_left == rules.handover_months
        }
        (_, None) => false,
    }
}

/// Giriş kayıtlarını `decide` kullanmadan yeniden kurar: para yalnız firma
/// kasasından çıkar (giriş ve satın alma) ve iş yeri bedeli, ilk mal ve tesisin
/// kasasına tam bölünür;
/// devralınan yerlerin parası ya satıcı firmanın kasasına ya da (bağımsız
/// sahipse) `to_outside` ile oyundan çıkar; kasa tam bedele yetmelidir;
/// firma zaten olduğu ya da yapımı süren bir yere girmez. Bir bölgeye ayda en
/// çok bir giriş başlar (yapımı sürenler ayrıca sayılmaz; tahmin onları görür).
pub(crate) fn check(
    (before, after): (&[Firm], &[Firm]),
    (reports, to_outside): (&[FirmReport], u64),
    owners: &Owners,
    (building, started, bought): (&[Entry], &[Entry], &[Purchase]),
    (sites, rules): (&[Site; Region::COUNT], &EntryRules),
    month: u32,
) -> Result<(), CompanyError> {
    let paid = |firm: usize| -> u128 {
        (started.iter())
            .filter(|entry| entry.firm == firm)
            .map(|entry| u128::from(entry.paid))
            .sum()
    };
    let spent = |firm: usize| -> u128 {
        (bought.iter())
            .filter(|purchase| purchase.firm == firm)
            .map(|purchase| u128::from(purchase.price))
            .sum()
    };
    let sold = |firm: usize| -> u128 {
        (started.iter())
            .filter(|entry| entry.seller == Some(firm))
            .map(|entry| u128::from(entry.to_seller))
            .sum()
    };
    let outside: u128 = (started.iter())
        .filter(|entry| entry.seller.is_none())
        .map(|entry| u128::from(entry.to_seller))
        .sum();
    let to_sellers: u128 = started.iter().map(|e| u128::from(e.to_seller)).sum();
    let firms_got: u128 = (0..before.len()).map(sold).sum();
    let sellers = outside == u128::from(to_outside) && firms_got + outside == to_sellers;
    let funds = before.len() == after.len()
        && before.len() == reports.len()
        && (before.iter().zip(after).zip(reports).enumerate()).all(|(firm, ((old, new), r))| {
            u128::from(old.fund) + sold(firm) == u128::from(new.fund) + paid(firm) + spent(firm)
                && r.closing == new.fund
                && u128::from(r.entered) == paid(firm)
                && u128::from(r.bought) == spent(firm)
                && u128::from(r.sold) == sold(firm)
        });
    let places = started.iter().enumerate().all(|(at, entry)| {
        let is_new = |other: &Entry| other.firm == entry.firm || other.region == entry.region;
        let alone = !started[at + 1..].iter().any(is_new);
        let free = !building.iter().any(|other| other.firm == entry.firm);
        let (region, plant) = (owners.get(entry.region), &entry.plant);
        let parts = u128::from(entry.place) + u128::from(entry.goods);
        let site = sites.get(entry.region);
        let built = plant.company.capacity.checked_sub(entry.reused);
        let value = site.map(|site| u128::from(site.place_value));
        let place = value
            .zip(built)
            .map(|(value, built)| u128::from(built) * value + u128::from(entry.to_seller));
        let full = value.map(|value| {
            u128::from(plant.company.capacity) * value + parts - u128::from(entry.place)
                + u128::from(plant.company.cash)
        });
        alone
            && site.is_some_and(|site| is_fair_sale(entry, site, rules))
            && free
            && before
                .get(entry.firm)
                .is_some_and(|firm| entry.full_paid <= firm.fund)
            && full == Some(u128::from(entry.full_paid))
            && region.is_some_and(|owners| !owners.contains(&Some(entry.firm)))
            && u128::from(entry.paid) == parts + u128::from(plant.company.cash)
            && place == Some(u128::from(entry.place))
            && plant.points == 0
            && plant.company.staff == 0
            && plant.company.by_firm
    });
    if sellers && funds && places {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "bölgeye giriş",
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
