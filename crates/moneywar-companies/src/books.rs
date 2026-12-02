//! Her ay sonunda mal, kasa, değer ve işçi hesaplarını kontrol eder.
//!
//! Kayıtlar birbiriyle olduğu kadar toplumun kendi raporuyla da karşılaştırılır;
//! yoksa iki tarafta aynı yanlış sayı kullanıldığında hata görünmezdi.

use moneywar_society::{EconomyInput, Job, Labor, MAX_REGION_POPULATION, Need, Region, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, Materials, MaterialsReport, PlantReport, RegionReport,
    Route, RouteKind, company::Local, math::BPS, month::Closing, rules::MAX_VALUE, trade::Freights,
};

const GENERAL: usize = Job::General as usize;

/// Maaş hesabının, şirketlerin kayıtlarından bağımsız kaynakları.
#[derive(Debug)]
pub(crate) struct Payroll<'a> {
    /// Gelenler dahil bölgedeki bütün genel işçiler.
    pub general: u64,
    /// Senaryodaki genel işçi maaşı.
    pub other_wage: u64,
    /// Toplumun bu ayki girdisi ve ay sonundaki işçileri.
    pub economy: &'a EconomyInput,
    pub labor: &'a Labor,
}

/// Aynı şirketin ay başı, ay sonu ve kaydı.
type Entry<'a> = (&'a Company, &'a Company, &'a CompanyReport);

/// Tesisler, sonra ham madde şirketi.
fn entries<'a>(
    (old, new): (&'a Local, &'a Local),
    closing: &'a Closing,
) -> impl Iterator<Item = Entry<'a>> {
    let plants = (old.plants.iter().zip(&new.plants).zip(&closing.plants))
        .map(|((old, new), r)| (&old.company, &new.company, &r.company));
    plants.chain([(&old.raw, &new.raw, &closing.raw)])
}

/// `pair`, bölgenin ay başındaki ve sonundaki durumudur.
pub(crate) fn check(
    region: Region,
    pair: (&Local, &Local),
    closing: &Closing,
    society: &StepReport,
    payroll: &Payroll,
) -> Result<(), CompanyError> {
    let r = &closing.region;
    let every = |check: fn(&Company, &Company, &CompanyReport) -> bool| {
        entries(pair, closing).all(|(old, new, r)| check(old, new, r))
    };
    let posts = u128::from(society.labor[region.index()].posts[GENERAL]);
    let jobs: u128 = entries(pair, closing)
        .map(|(.., r)| u128::from(r.jobs))
        .sum();
    let materials = (closing.plants.iter())
        .map(|plant| &plant.materials)
        .map(|m| (m.opening, m.closing, m.value))
        .chain([(0, 0, 0)]);
    let books = [
        ("tesis", are_plants_matched(pair, closing)),
        ("mal", every(are_goods_balanced)),
        ("ham madde", are_materials_balanced(pair, closing)),
        ("satış", is_sale_real(pair.0, closing, society, region)),
        ("dükkân", is_shop_balanced(pair, closing)),
        ("pay", are_points_kept(pair, closing)),
        ("fiyat", are_prices_balanced(pair, closing)),
        ("kasa", every(is_cash_balanced)),
        (
            "maaş",
            is_pay_balanced(pair, closing)
                && entries(pair, closing).all(|(.., c)| is_wage_right(c, r, payroll))
                && are_households_paid(r, society, region, payroll),
        ),
        (
            "net değer",
            (entries(pair, closing).zip(materials))
                .all(|((old, new, r), change)| is_worth_balanced(old, new, r, change)),
        ),
        (
            "işçi",
            every(are_jobs_right)
                && are_workers_balanced(pair.1, r, (payroll.general, posts))
                && jobs + u128::from(r.other_posts) == posts,
        ),
    ];
    match books.into_iter().find(|(_, is_balanced)| !is_balanced) {
        Some((book, _)) => Err(broken(region, society.month, book)),
        None => Ok(()),
    }
}

/// Hiçbir tesis kaybolmamalı; yoksa diğer kontroller onu atlardı.
fn are_plants_matched((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let count = old.plants.len();
    (count, count) == (new.plants.len(), closing.plants.len())
}

const fn broken(region: Region, month: u32, book: &'static str) -> CompanyError {
    CompanyError::BooksBroken {
        region: region.name(),
        month,
        book,
    }
}

fn sum(values: &[u64]) -> u128 {
    values.iter().map(|v| u128::from(*v)).sum()
}

fn product(a: u64, b: u64) -> u128 {
    u128::from(a) * u128::from(b)
}

/// Satış stoğu ve talebi aşmaz, geçerli fiyattan yapılır.
fn are_goods_balanced(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    r.opening_stock == old.stock
        && r.sold <= r.demand.min(old.stock)
        && sum(&[old.stock, r.produced]) == sum(&[r.sold, new.stock])
        && r.price == old.price
        && u128::from(r.sales) == product(r.sold, r.price)
}

/// Her birim gıda bir birim ham madde kullanır. Yerelden alınan her birim ve
/// ödenen her kuruş, bölgenin ham madde şirketinin satışıdır; dış alım ve satış
/// `check_trade`'dedir.
fn are_materials_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let (raw, exported) = (&closing.raw, closing.region.exported);
    let plants = || closing.plants.iter();
    let total = |value: fn(&PlantReport) -> u64| -> u128 {
        plants().map(|plant| u128::from(value(plant))).sum()
    };
    (old.plants.iter().zip(&new.plants).zip(plants()))
        .all(|((old, new), r)| is_material_kept(&old.materials, &new.materials, r))
        && u128::from(raw.demand) + total(|r| r.materials.cheap)
            == total(|r| r.materials.ordered) + u128::from(exported)
        && (raw.needed, raw.purchases) == (raw.demand, 0)
        && u128::from(raw.sold) + total(|r| r.materials.imported)
            == total(|r| r.materials.bought) + u128::from(exported)
        && total(|r| r.company.purchases) + product(exported, raw.price)
            == u128::from(raw.sales)
                + total(|r| r.materials.import_cost)
                + total(|r| r.materials.freight)
}

fn is_material_kept(old: &Materials, new: &Materials, r: &PlantReport) -> bool {
    let (food, m) = (&r.company, &r.materials);
    let cost = match m.bought {
        0 => old.cost,
        bought => food.purchases.div_ceil(bought),
    };
    m.opening == old.stock
        && (m.closing, m.cost) == (new.stock, new.cost)
        && m.cost == cost
        && m.used == food.produced
        && m.used <= m.opening
        && sum(&[m.opening, m.bought]) == sum(&[m.used, m.closing])
        && m.bought <= m.ordered
        && m.imported <= m.bought
        && m.cheap <= m.imported
}

/// Bölgelerin dış alım, satış ve taşıma kayıtları gönderilerle aynı olmalı.
/// `sellers`, ay başındaki ham madde şirketleridir.
pub(crate) fn check_trade(
    sellers: &[&Company; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    routes: &[Route],
    freights: &Freights,
    month: u32,
) -> Result<(), CompanyError> {
    let wrong = (Region::ALL.into_iter()).find(|region| {
        let closing = &closings[region.index()];
        let inward = || routes.iter().filter(|route| route.to == *region);
        let units = |route: &Route| u128::from(route.units);
        let outward = routes.iter().filter(|route| route.from == *region);
        let exported: u128 = outward.map(units).sum();
        let is_right = exported == closing.region.exported.into()
            && (exported == 0 || inward().next().is_none())
            && inward().all(|route| route.from != *region && route.plant < closing.plants.len())
            && (closing.plants.iter().enumerate()).all(|(plant, r)| {
                let routes = inward().filter(|route| route.plant == plant);
                are_imports_right(routes, &r.materials, sellers, freights)
            });
        !is_right
    });
    let wrong = wrong.or_else(|| {
        let bad = (routes.iter()).find(|r| !is_route_right(r, sellers, closings, freights));
        bad.map(|route| route.to)
    });
    match wrong {
        Some(region) => Err(broken(region, month, "ticaret")),
        None => Ok(()),
    }
}

/// `routes`, bir tesise gelen gönderilerdir.
fn are_imports_right<'a>(
    routes: impl Iterator<Item = &'a Route>,
    m: &MaterialsReport,
    sellers: &[&Company; Region::COUNT],
    freights: &Freights,
) -> bool {
    let (mut units, mut cheap, mut goods, mut freight) = (0, 0, 0, 0_u128);
    for route in routes {
        let from = route.from.index();
        units += u128::from(route.units);
        goods += product(route.units, sellers[from].price);
        let cost = freights[from][route.to.index()];
        freight = freight.saturating_add(cost.map_or(u128::MAX, |cost| product(route.units, cost)));
        if route.kind == RouteKind::Cheap {
            cheap += u128::from(route.units);
        }
    }
    let recorded = [m.imported, m.cheap, m.import_cost, m.freight].map(u128::from);
    recorded == [units, cheap, goods, freight]
}

/// Toplamlar tutsa bile her gönderinin kendi fiyatı, taşıması ve nedeni doğru
/// olmalı; satıcının kendi bölgesinin siparişi ayrılmış olmalı.
fn is_route_right(
    route: &Route,
    sellers: &[&Company; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    freights: &Freights,
) -> bool {
    let (from, to) = (route.from.index(), route.to.index());
    let seller = &closings[from];
    let ordered = seller
        .plants
        .iter()
        .map(|r| u128::from(r.materials.ordered));
    let kept = ordered.sum::<u128>() + u128::from(seller.region.exported);
    let is_cheaper = sum(&[route.price, route.freight]) < u128::from(sellers[to].price);
    route.units > 0
        && route.price == sellers[from].price
        && Some(route.freight) == freights[from][to]
        && (route.kind == RouteKind::Shortage || is_cheaper)
        && kept <= u128::from(sellers[from].stock)
}

/// Gıda satışı ihtiyacı ve gıdaya yeten parayı aşmamalı; stok yettikçe bütün
/// talep karşılanmalı. Başka bölgeden gelenler oradaki geçim masrafını her
/// zaman öder; bu, toplum kodunun kuralıdır.
fn is_sale_real(old: &Local, closing: &Closing, society: &StepReport, region: Region) -> bool {
    let i = region.index();
    let (market, essentials) = (&closing.region.market, closing.region.essentials);
    let stock = old
        .plants
        .iter()
        .map(|plant| u128::from(plant.company.stock));
    let available = u128::from(old.shop) + stock.sum::<u128>();
    let money: u128 = (society.income[i].groups.iter())
        .map(|g| u128::from(g.income).min(product(g.people, essentials)))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let budget = money + product(incoming, essentials);
    let food = &society.wellbeing[i].needs[Need::Food as usize];
    market.needed == food.needed
        && u128::from(market.available) == available
        && food.supplied == market.available.min(MAX_REGION_POPULATION)
        && market.demand <= market.needed
        && u128::from(market.sold) == available.min(market.demand.into())
        && product(market.paid, essentials) <= budget * u128::from(market.price)
}

/// Dükkâna giren mal hanelere satılır ya da sonraki aya kalır. Kalan, tesis
/// sayısından azdır.
fn is_shop_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let market = &closing.region.market;
    let given = (closing.plants.iter()).map(|r| u128::from(r.company.sold));
    u128::from(old.shop) + given.sum::<u128>() == sum(&[market.sold, market.left])
        && market.left == new.shop
        && usize::try_from(market.left).is_ok_and(|left| left < closing.plants.len())
        && are_shares_given(old, closing)
}

/// Her tesis önce kendi payını, stoğu yettiğince verir; fazlası başkasının
/// eksiğidir. Öğrendiği talep, payı ile verdiğinden büyük olanıdır.
fn are_shares_given(old: &Local, closing: &Closing) -> bool {
    let market = &closing.region.market;
    let points: u128 = (closing.plants.iter()).map(|r| u128::from(r.points)).sum();
    let asked = market.demand.saturating_sub(old.shop);
    points > 0
        && closing.plants.iter().all(|r| {
            let part = |all| product(all, r.points).div_ceil(points);
            let (food, share) = (&r.company, part(asked));
            u128::from(food.needed) == part(market.needed)
                && u128::from(food.demand) == share.max(food.sold.into())
                && u128::from(food.sold) >= share.min(food.opening_stock.into())
        })
}

/// Puan oluşmaz; yalnız aşağı yuvarlanan, tesis sayısından az puan eksilir.
fn are_points_kept((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let total = |local: &Local| -> u128 { local.plants.iter().map(|p| u128::from(p.points)).sum() };
    let recorded = new.plants.iter().zip(&closing.plants);
    let lost = total(old).checked_sub(total(new));
    recorded
        .into_iter()
        .all(|(plant, r)| plant.points == r.points)
        && lost.is_some_and(|lost| lost < old.plants.len() as u128)
}

/// Hanelerin ödediği = tesislere ödenen + fiyat hesabındaki değişim. Ortalama
/// fiyat, tesis fiyatlarının dışına çıkamaz.
fn are_prices_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let market = &closing.region.market;
    let prices = || old.plants.iter().map(|plant| plant.company.price);
    let due: i128 = closing
        .plants
        .iter()
        .map(|r| i128::from(r.company.sales))
        .sum();
    let change = i128::from(new.price_balance) - i128::from(old.price_balance);
    u128::from(market.paid) == product(market.sold, market.price)
        && i128::from(market.paid) - due == change
        && market.balance == new.price_balance
        && prices().any(|price| price <= market.price)
        && prices().any(|price| price >= market.price)
}

fn is_cash_balanced(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    let income = sum(&[old.cash, r.sales, r.injection, r.grant]);
    let paid = [r.wages, r.inputs, r.purchases, r.construction, r.payout];
    // Geçen ay verilen pay ya kullanılır ya geri döner.
    let offered = old.grant.map_or(0, |g| u128::from(g.money));
    offered == sum(&[r.grant, r.returned])
        && new.grant.is_none()
        && u128::from(r.wages) == product(new.staff, r.wage)
        && r.closing_cash == new.cash
        && income == sum(&paid) + u128::from(new.cash)
}

/// Diğer maaş senaryodan gelir; şirketin maaşı prim kadar fazladır.
fn is_wage_right(company: &CompanyReport, r: &RegionReport, payroll: &Payroll) -> bool {
    let other = u128::from(r.other_wage);
    let full = u128::from(BPS);
    let wage = other + other * u128::from(company.premium_bps) / full;
    let limit = other.max(u128::from(MAX_VALUE));
    r.other_wage == payroll.other_wage && u128::from(company.wage) == wage.min(limit)
}

/// Toplumun ödediği bütün maaşlardan diğer meslekler çıkınca, bölgenin kendi
/// genel işçilerinin ortalama maaşı kalır.
fn are_households_paid(
    r: &RegionReport,
    society: &StepReport,
    region: Region,
    payroll: &Payroll,
) -> bool {
    let (economy, labor) = (payroll.economy, payroll.labor);
    let jobs: u128 = (Job::ALL.into_iter())
        .filter(|job| *job != Job::General)
        .map(|job| product(labor.employed_in(job), economy.wages[job as usize]))
        .sum();
    let apprentices = product(labor.apprentices, economy.apprentice_wage);
    let general = product(labor.employed_in(Job::General), r.average_wage);
    u128::from(society.income[region.index()].wages) == jobs + apprentices + general
        && economy.wages[GENERAL] == r.average_wage
}

/// Hanelere ödenen ortalama maaş = işverenlerin borcu + hesaptaki değişim.
fn is_pay_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let r = &closing.region;
    let signed = |value: u128| i128::try_from(value).ok();
    let pair = (old, new);
    let companies = entries(pair, closing).map(|(_, new, r)| (new.staff, r.wage));
    let sides: Vec<_> = companies.chain([(r.other_staff, r.other_wage)]).collect();
    let due = sides.iter().map(|(staff, wage)| product(*staff, *wage));
    let paid = (sides.iter()).map(|(staff, _)| product(*staff, r.average_wage));
    let change = i128::from(new.pay_balance) - i128::from(old.pay_balance);
    let balances = signed(paid.sum()).zip(signed(due.sum()));
    let highest = sides.iter().map(|(_, wage)| *wage).max();
    let highest = highest.unwrap_or(r.other_wage);
    balances.is_some_and(|(paid, due)| paid - due == change)
        && r.pay_balance == new.pay_balance
        && entries(pair, closing).all(|(_, new, r)| r.premium_bps == new.premium_bps)
        && (r.other_wage..=highest).contains(&r.average_wage)
}

/// `(önce, sonra, birim değeri)` olarak stok değişiminin değeri.
fn change((old, new, value): (u64, u64, u64)) -> i128 {
    (i128::from(new) - i128::from(old)) * i128::from(value)
}

/// Kâr yeniden hesaplanır; net değer kâr, kâr payı, yeni sahibin parası ve
/// kapanan iş yerleri kadar değişir.
fn is_worth_balanced(
    old: &Company,
    new: &Company,
    r: &CompanyReport,
    materials: (u64, u64, u64),
) -> bool {
    let places = |c: &Company| i128::from(c.capacity) + c.project.map_or(0, |p| p.places.into());
    let goods = change((old.stock, new.stock, r.stock_value)) + change(materials);
    let built = (places(new) - places(old)) * i128::from(r.place_value);
    let closed = i128::from(r.closed_places) * i128::from(r.place_value);
    let profit =
        i128::from(r.sales) - i128::from(r.wages) - i128::from(r.inputs) - i128::from(r.purchases)
            + goods;
    let expected =
        profit + i128::from(r.injection) + i128::from(r.grant) - i128::from(r.payout) - closed;
    i128::from(r.profit) == profit && change((old.cash, new.cash, 1)) + goods + built == expected
}

fn are_jobs_right(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    new.staff <= new.jobs && new.jobs == r.jobs && r.jobs <= old.capacity
}

/// Bölünemeyen birkaç kişi "diğer işlere" girer; onların sayısı taraf
/// sayısından azdır ve bölgenin toplam işi aşılmaz.
fn are_workers_balanced(new: &Local, r: &RegionReport, (general, posts): (u64, u128)) -> bool {
    let sides = new.plants.len() as u128 + 2;
    u128::from(r.other_staff) < u128::from(r.other_posts) + sides
        && u128::from(general) <= posts
        && sum(&new.staff()) + u128::from(r.other_staff) == u128::from(general)
}

#[cfg(test)]
mod tests;
