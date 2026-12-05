//! Her ay sonunda mal, kasa, değer ve işçi hesaplarını kontrol eder.
//!
//! Kayıtlar birbiriyle olduğu kadar toplumun kendi raporuyla da karşılaştırılır;
//! yoksa iki tarafta aynı yanlış sayı kullanıldığında hata görünmezdi.

use moneywar_society::{EconomyInput, Job, Labor, MAX_REGION_POPULATION, Region, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, Kind, Materials, MaterialsReport, Plant, RegionReport,
    Route, RouteKind,
    company::Local,
    extra::{self, Extra},
    kinds::{FacilityType, Feed, Households, Input, Types},
    math::BPS,
    month::Closing,
    rules::MAX_VALUE,
    state::BuyLine,
    trade::Freights,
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

/// Bütün tesisler, tesis sırasıyla.
fn entries<'a>(
    (old, new): (&'a Local, &'a Local),
    closing: &'a Closing,
) -> impl Iterator<Item = Entry<'a>> {
    (old.facilities()
        .zip(new.facilities())
        .zip(&closing.facilities))
    .map(|((old, new), r)| (&old.company, &new.company, r))
}

/// Bir tesisin ay başı, ay sonu, kaydı, girdi başına kaydı ve türü.
struct Facility<'a> {
    old: &'a Plant,
    new: &'a Plant,
    report: &'a CompanyReport,
    /// Girdi başına, türün girdi sırasıyla.
    materials: &'a [MaterialsReport],
    kind: &'a FacilityType,
}

/// Bölgenin tesisleri, tesis sırasıyla; satıcıları ve alıcıları türlerden bulunur.
struct Roles<'a> {
    facilities: Vec<Facility<'a>>,
    /// Mal başına (tür numarasıyla) başka bölgelere satılan, yurt dışına
    /// satılan ve pazarların istediği.
    exported: &'a [u64],
    abroad: &'a [u64],
    wanted: &'a [u64],
    /// Devlete satışlar.
    state: &'a [BuyLine],
}

impl<'a> Roles<'a> {
    /// `good` malının bölgedeki üreticisi.
    fn seller(&self, good: Kind) -> Option<&Facility<'a>> {
        self.facilities.iter().find(|f| f.old.kind == good)
    }

    /// `good` malını kullanan girdiler: tesis ve girdinin yeri.
    fn buyers(&self, good: Kind) -> impl Iterator<Item = (&Facility<'a>, usize)> {
        (self.facilities.iter()).filter_map(move |f| Some((f, f.kind.input_of(good)?)))
    }

    /// Devletin `good` malından bu bölgede istediği ve aldığı (alım yoksa sıfır).
    fn state(&self, good: Kind) -> (u64, u64) {
        (self.state.iter())
            .find(|s| s.good == good)
            .map_or((0, 0), |s| (s.wanted, s.units))
    }

    /// Malı hanelere satan tesisler (malı hiçbir türün girdisi olmayanlar).
    fn consumers(&self, types: &Types) -> Vec<&Facility<'a>> {
        (self.facilities.iter())
            .filter(|f| !types.is_input(f.old.kind))
            .collect()
    }
}

/// Tesis sayıları, türleri ya da girdi sayıları tutmazsa `None`.
fn roles<'a>(
    (old, new): (&'a Local, &'a Local),
    closing: &'a Closing,
    types: &'a Types,
) -> Option<Roles<'a>> {
    let count = old.facilities.len();
    let counts = (
        new.facilities.len(),
        closing.facilities.len(),
        closing.materials.len(),
    );
    let r = &closing.region;
    let lengths = [
        r.exported.len(),
        r.exported_abroad.len(),
        r.abroad_wanted.len(),
    ];
    if counts != (count, count, count) || lengths != [types.len(); 3] {
        return None;
    }
    let mut facilities = Vec::with_capacity(count);
    let each = (old.facilities().zip(new.facilities()))
        .zip(closing.facilities.iter().zip(&closing.materials));
    for ((old, new), (report, materials)) in each {
        let kind = types.get(old.kind).ok()?;
        let inputs = kind.inputs.len();
        let lengths = (old.materials.len(), new.materials.len(), materials.len());
        if old.kind != new.kind || lengths != (inputs, inputs, inputs) {
            return None;
        }
        facilities.push(Facility {
            old,
            new,
            report,
            materials,
            kind,
        });
    }
    Some(Roles {
        facilities,
        exported: &closing.region.exported,
        abroad: &closing.region.exported_abroad,
        wanted: &closing.region.abroad_wanted,
        state: &closing.region.state_sales,
    })
}

/// `pair`, bölgenin ay başındaki ve sonundaki durumudur.
pub(crate) fn check(
    region: Region,
    pair: (&Local, &Local),
    closing: &Closing,
    (society, payroll): (&StepReport, &Payroll),
    (types, extra): (&Types, Option<&Extra>),
) -> Result<(), CompanyError> {
    let Some(roles) = roles(pair, closing, types) else {
        return Err(broken(region, society.month, "tesis"));
    };
    let r = &closing.region;
    let every = |check: fn(&Company, &Company, &CompanyReport) -> bool| {
        entries(pair, closing).all(|(old, new, r)| check(old, new, r))
    };
    let posts = u128::from(society.labor[region.index()].posts[GENERAL]);
    // Tesislerin genel işleri: nitelikli işler (`skills`) toplumun diğer işleridir.
    let jobs: u128 = entries(pair, closing)
        .map(|(.., r)| {
            let skilled = u128::from(r.skilled_posts[0]) + u128::from(r.skilled_posts[1]);
            u128::from(r.jobs).saturating_sub(skilled)
        })
        .sum();
    // Girdi stoklarının değişimi, girdi kayıtlarından (girdisiz türde sıfır).
    let materials = (closing.materials.iter()).map(|bins| {
        (bins.iter())
            .map(|m| change((m.opening, m.closing, m.value)))
            .sum::<i128>()
    });
    let books = [
        ("tesis", are_plants_matched(&roles, types)),
        (
            "mal",
            (roles.facilities.iter()).all(|f| {
                let sale = roles.state.iter().find(|s| s.good == f.old.kind);
                are_goods_balanced(&f.old.company, &f.new.company, f.report, sale)
            }),
        ),
        ("devlet alımı", is_state_sold(&roles, region)),
        ("ham madde", are_materials_balanced(&roles, types)),
        (
            "satış",
            is_sale_real(&roles, closing, (society, region), types),
        ),
        ("pazar", is_market_right(&roles, closing, types)),
        (
            "ek tüketim",
            extra::is_right(
                extra,
                r,
                (
                    &society.income[region.index()].groups,
                    &consumer_kinds(&roles, types),
                ),
            ),
        ),
        ("kasa", every(is_cash_balanced)),
        ("seviye", every(are_levels_whole)),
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

/// Hiçbir tesis kaybolmamalı (sayılar, türler ve girdi sayıları `roles`'da
/// denetlenir); yoksa diğer kontroller onu atlardı. Girdisiz tesisin (ham
/// madde tesisi) kendi bedeli değişmez; hanelere satan tesis en az bir tanedir.
fn are_plants_matched(roles: &Roles, types: &Types) -> bool {
    !roles.consumers(types).is_empty()
        && (roles.facilities.iter())
            .filter(|f| f.kind.is_raw())
            .all(|f| f.old.base_input_bps == f.new.base_input_bps)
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

/// Satış stoğu ve talebi aşmaz, geçerli fiyattan yapılır; devlete satış
/// (`state`) satırın fiyatından (ihalede sözleşme fiyatı).
fn are_goods_balanced(
    old: &Company,
    new: &Company,
    r: &CompanyReport,
    state: Option<&BuyLine>,
) -> bool {
    let (units, price) = state.map_or((0, 0), |s| (s.units, s.price));
    let others = r.sold.checked_sub(units);
    r.opening_stock == old.stock
        && r.sold <= r.demand.min(old.stock)
        && sum(&[old.stock, r.produced]) == sum(&[r.sold, r.scrapped, new.stock])
        && (r.scrapped == 0 || new.is_closed())
        && r.price == old.price
        && others
            .is_some_and(|o| u128::from(r.sales) == product(o, r.price) + product(units, price))
}

/// Devlete satış: bu bölgenin, ay başında açık bir üreticisinin malı; mal
/// başına en çok bir satır; teslim istenenden çok değil.
fn is_state_sold(roles: &Roles, region: Region) -> bool {
    (roles.state.iter().enumerate()).all(|(at, s)| {
        let is_once = roles.state[..at].iter().all(|o| o.good != s.good);
        let is_open = roles
            .seller(s.good)
            .is_some_and(|f| f.old.company.capacity > 0);
        s.region == Some(region.index()) && s.units <= s.wanted && is_once && is_open
    })
}

/// Girdi başına: her birim çıktı türün miktarı kadar girdi kullanır; alınan
/// her birim ve ödenen her kuruş bir üreticinin satışıdır. Mal başına: yerelden
/// alınan bütün birimler bölgenin o malı üreten tesisinin satışıdır, sipariş de
/// onun talebidir. Dış alım ve satış `check_trade`'dedir.
fn are_materials_balanced(roles: &Roles, types: &Types) -> bool {
    let traded = |good: &Kind| types.is_input(*good);
    let goods: Vec<Kind> = types.all().map(|t| t.kind).collect();
    let exported = |good: Kind| {
        let at = good.index();
        let each = [roles.exported, roles.abroad, roles.wanted].map(|l| l.get(at).copied());
        match each {
            [Some(a), Some(b), Some(c)] => Some([a, b, c]),
            _ => None,
        }
    };
    (goods.iter()).all(|good| traded(good) || exported(*good) == Some([0; 3]))
        && roles
            .facilities
            .iter()
            .all(|f| is_facility_supplied(roles, f))
        && (goods.iter().filter(|good| traded(good)))
            .all(|good| is_good_balanced(roles, *good, exported(*good)))
}

/// Tesisin bütün girdileri tutar ve ödemesi girdilerin ödemelerinin toplamıdır
/// (girdisiz tesiste sıfır).
fn is_facility_supplied(roles: &Roles, f: &Facility) -> bool {
    let mut purchases: u128 = 0;
    for (k, (input, m)) in f.kind.inputs.iter().zip(f.materials).enumerate() {
        let Some(seller) = roles.seller(input.good) else {
            return false;
        };
        let local = u128::from(m.bought.saturating_sub(m.imported).saturating_sub(m.abroad));
        let paid = local * u128::from(seller.report.price)
            + sum(&[m.import_cost, m.freight])
            + sum(&[m.abroad_cost, m.abroad_freight, m.tariff]);
        purchases += paid;
        let pair = (&f.old.materials[k], &f.new.materials[k]);
        if !is_material_kept(pair, m, (*input, f.report.produced, paid)) {
            return false;
        }
    }
    purchases == u128::from(f.report.purchases)
}

/// `good` malının yerel satışı: üreticinin talebi siparişlerdir (yurt içi ve
/// yurt dışı ucuz alım düşülür; başka bölgelere satılan ve pazarların isteği
/// eklenir); satışı yerel alımlar, başka bölgelere ve yurt dışına satıştır.
/// `exported`: başka bölgelere, yurt dışına satılan ve pazarların isteği.
fn is_good_balanced(roles: &Roles, good: Kind, exported: Option<[u64; 3]>) -> bool {
    let buyers: Vec<_> = roles.buyers(good).map(|(f, k)| &f.materials[k]).collect();
    let (Some(seller), Some([exported, abroad, wanted])) = (roles.seller(good), exported) else {
        return buyers.is_empty() && exported == Some([0; 3]);
    };
    let total = |value: fn(&MaterialsReport) -> u64| -> u128 {
        buyers.iter().map(|m| u128::from(value(m))).sum()
    };
    let r = seller.report;
    let (state_wanted, state_units) = roles.state(good);
    let cheap = total(|m| m.cheap) + total(|m| m.abroad_cheap);
    let bought_outside = total(|m| m.imported) + total(|m| m.abroad);
    let demand = total(|m| m.ordered) + sum(&[exported, wanted, state_wanted]);
    let sold = total(|m| m.bought) + sum(&[exported, abroad, state_units]);
    u128::from(r.demand) + cheap == demand
        && r.needed == r.demand
        && u128::from(r.sold) + bought_outside == sold
        && abroad <= wanted
}

/// `(input, produced, paid)`: girdinin miktarı, tesisin üretimi ve bu girdiye
/// ödenen.
fn is_material_kept(
    (old, new): (&Materials, &Materials),
    m: &MaterialsReport,
    (input, produced, paid): (Input, u64, u128),
) -> bool {
    let cost = match m.bought {
        0 => Some(old.cost),
        bought => u64::try_from(paid.div_ceil(u128::from(bought))).ok(),
    };
    m.opening == old.stock
        && (m.closing, m.cost) == (new.stock, new.cost)
        && Some(m.cost) == cost
        && input.scale(produced).ok() == Some(m.used)
        && m.used <= m.opening
        && sum(&[m.opening, m.bought]) == sum(&[m.used, m.scrapped, m.closing])
        && m.bought <= m.ordered
        && sum(&[m.imported, m.abroad]) <= u128::from(m.bought)
        && m.cheap <= m.imported
        && m.abroad_cheap <= m.abroad
}

/// Bölgelerin dış alım, satış ve taşıma kayıtları gönderilerle aynı olmalı,
/// mal başına. `olds`, bölgelerin ay başındaki tesisleridir (satıcının fiyatı ve
/// stoğu, alıcının türü bunlardan okunur).
pub(crate) fn check_trade(
    olds: &[&Local; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    routes: &[Route],
    (freights, types): (&[Freights], &Types),
    month: u32,
) -> Result<(), CompanyError> {
    let wrong = (Region::ALL.into_iter())
        .find(|region| !is_region_traded(*region, olds, closings, routes, (freights, types)));
    let wrong = wrong.or_else(|| {
        let bad = (routes.iter()).find(|r| !is_route_right(r, olds, closings, (freights, types)));
        bad.map(|route| route.to)
    });
    match wrong {
        Some(region) => Err(broken(region, month, "ticaret")),
        None => Ok(()),
    }
}

/// Bölgenin her malının dış satışı gönderileridir; alan bölge o malı satmaz;
/// her gönderi o malı girdi olarak kullanan bir tesise gider ve tesisin her
/// girdisinin dış alım kaydı kendi gönderileriyle tutar.
fn is_region_traded(
    region: Region,
    olds: &[&Local; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    routes: &[Route],
    (freights, types): (&[Freights], &Types),
) -> bool {
    let (local, closing) = (olds[region.index()], &closings[region.index()]);
    let inward = || routes.iter().filter(|route| route.to == region);
    let units = |route: &Route| u128::from(route.units);
    let is_exported_right = (types.all()).all(|t| {
        let outward = routes
            .iter()
            .filter(|r| r.from == region && r.good == t.kind);
        let exported: u128 = outward.map(units).sum();
        let is_buyer = inward().any(|r| r.good == t.kind);
        (closing.region.exported.get(t.kind.index())).map(|e| u128::from(*e)) == Some(exported)
            && (exported == 0 || !is_buyer)
    });
    let uses = |route: &Route| {
        (local.facility(route.plant))
            .and_then(|plant| types.get(plant.kind).ok())
            .is_some_and(|t| t.input_of(route.good).is_some())
    };
    let facilities = local.facilities().zip(&closing.materials);
    is_exported_right
        && inward().all(|route| route.from != region && uses(route))
        && facilities.enumerate().all(|(at, (plant, bins))| {
            let Ok(kind) = types.get(plant.kind) else {
                return false;
            };
            kind.inputs.len() == bins.len()
                && (kind.inputs.iter().zip(bins)).all(|(input, m)| {
                    let routes = inward().filter(|r| r.plant == at && r.good == input.good);
                    are_imports_right(routes, m, olds, freights)
                })
        })
}

/// `routes`, bir tesisin bir girdisine gelen gönderilerdir.
fn are_imports_right<'a>(
    routes: impl Iterator<Item = &'a Route>,
    m: &MaterialsReport,
    olds: &[&Local; Region::COUNT],
    freights: &[Freights],
) -> bool {
    let (mut units, mut cheap, mut goods, mut freight) = (0, 0, 0, 0_u128);
    for route in routes {
        let from = route.from.index();
        let Some(seller) = olds[from].of(route.good) else {
            return false;
        };
        units += u128::from(route.units);
        goods += product(route.units, seller.company.price);
        let cost = freight_of(freights, route.good, (from, route.to.index()));
        freight = freight.saturating_add(cost.map_or(u128::MAX, |cost| product(route.units, cost)));
        if route.kind == RouteKind::Cheap {
            cheap += u128::from(route.units);
        }
    }
    let recorded = [m.imported, m.cheap, m.import_cost, m.freight].map(u128::from);
    recorded == [units, cheap, goods, freight]
}

/// Toplamlar tutsa bile her gönderinin kendi fiyatı, taşıması ve nedeni doğru
/// olmalı; satıcının kendi bölgesinin o maldaki siparişi ayrılmış olmalı.
fn is_route_right(
    route: &Route,
    olds: &[&Local; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    (freights, types): (&[Freights], &Types),
) -> bool {
    let (from, to) = (route.from.index(), route.to.index());
    let (Some(seller), Some(local)) = (olds[from].of(route.good), olds[to].of(route.good)) else {
        return false;
    };
    let closing = &closings[from];
    let ordered = (olds[from].facilities().zip(&closing.materials)).map(|(plant, bins)| {
        let input = types
            .get(plant.kind)
            .ok()
            .and_then(|t| t.input_of(route.good));
        input
            .and_then(|k| bins.get(k))
            .map_or(0, |m| u128::from(m.ordered))
    });
    let exported = closing.region.exported.get(route.good.index()).copied();
    let kept = ordered.sum::<u128>() + u128::from(exported.unwrap_or(u64::MAX));
    let is_cheaper = sum(&[route.price, route.freight]) < u128::from(local.company.price);
    route.units > 0
        && route.price == seller.company.price
        && Some(route.freight) == freight_of(freights, route.good, (from, to))
        && (route.kind == RouteKind::Shortage || is_cheaper)
        && kept <= u128::from(seller.company.stock)
}

/// Hanelere satış, tüketim malı başına: satış ihtiyacı ve ona yeten parayı
/// aşmamalı; stok yettikçe bütün talep karşılanmalı. Arz besleyen malın
/// ihtiyacı ve arzı toplumun kendi raporundakidir ve parası temel ihtiyaç
/// parasıdır; sepet malının ihtiyacı buradaki kişilerdir (gıda ihtiyacı) ve
/// parası temel ihtiyaçtan sonra sepete kalan paradır; diğer tüketim malının
/// hane alıcısı yoktur. Başka bölgeden gelenler oradaki geçim masrafını her
/// zaman öder; bu, toplum kodunun kuralıdır.
fn is_sale_real(
    roles: &Roles,
    closing: &Closing,
    (society, region): (&StepReport, Region),
    types: &Types,
) -> bool {
    let i = region.index();
    let (essentials, basket) = (closing.region.essentials, closing.region.basket);
    let rest = basket.saturating_sub(essentials);
    let groups = &society.income[i].groups;
    let money: u128 = (groups.iter())
        .map(|g| u128::from(g.income).min(product(g.people, essentials)))
        .sum();
    let covered: u128 = (groups.iter())
        .map(|g| u128::from(g.income).min(product(g.people, basket)))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let budget = money + product(incoming, essentials);
    let left = covered.saturating_sub(money) + product(incoming, rest);
    let needs = &society.wellbeing[i].needs;
    let (consumers, markets) = (roles.consumers(types), &closing.region.markets);
    consumers.len() == markets.len()
        && (consumers.iter().zip(markets)).all(|(f, market)| {
            let available = u128::from(f.old.company.stock);
            let is_needed = match f.kind.households() {
                Households::Need(feed) => {
                    let need = &needs[feed.need() as usize];
                    market.needed == need.needed
                        && need.supplied == market.available.min(MAX_REGION_POPULATION)
                        && product(market.paid, essentials) <= budget * u128::from(market.price)
                }
                Households::Basket => {
                    market.needed == needs[Feed::Food.need() as usize].needed
                        && product(market.paid, rest) <= left * u128::from(market.price)
                }
                Households::Nobody => market.needed == 0,
            };
            is_needed
                && u128::from(market.available) == available
                && market.demand <= market.needed
                && u128::from(market.sold) == available.min(market.demand.into())
        })
}

fn consumer_kinds(roles: &Roles, types: &Types) -> Vec<Kind> {
    roles.consumers(types).iter().map(|f| f.old.kind).collect()
}

fn is_market_right(roles: &Roles, closing: &Closing, types: &Types) -> bool {
    let (consumers, markets) = (roles.consumers(types), &closing.region.markets);
    consumers.len() == markets.len()
        && (consumers.iter().zip(markets)).all(|(plant, market)| {
            let r = plant.report;
            let (wanted, units) = roles.state(plant.old.kind);
            let with_state = [
                market.needed.checked_add(wanted),
                (market.demand.checked_add(market.extra_demand))
                    .and_then(|d| d.checked_add(wanted)),
                (market.sold.checked_add(market.extra_sold)).and_then(|s| s.checked_add(units)),
            ];
            market.good == plant.old.kind
                && [Some(r.needed), Some(r.demand), Some(r.sold)] == with_state
                && market.price == plant.old.company.price
                && u128::from(market.paid) == product(market.sold, market.price)
        })
}

fn is_cash_balanced(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    let income = sum(&[old.cash, r.sales, r.grant, r.founding, r.public_grant]);
    let paid = [r.wages, r.inputs, r.purchases, r.construction, r.payout];
    // Geçen ay verilen pay ya kullanılır ya geri döner. Kuranların parası ya
    // bütünüyle girer ya hiç girmez; firmanınki girmezse ona döner.
    let founding = old.founding.map_or(0, |f| f.money);
    let founder = old.founding.and_then(|f| f.firm);
    let firm_founding = if founder.is_some() { founding } else { 0 };
    let firm_used = if founder.is_some() { r.founding } else { 0 };
    let offered = old.grant.map_or(0, |g| u128::from(g.money)) + u128::from(firm_founding);
    let founded = r.founding == 0 || (r.founding == founding && r.founding_firm == founder);
    // Devletin parası da ya yapıma gider ya bütünüyle hazineye döner.
    let public = old.public_grant.map_or(0, |g| u128::from(g.money));
    offered == sum(&[r.grant, r.returned, firm_used])
        && public == sum(&[r.public_grant, r.public_returned])
        && (r.public_grant == 0 || r.grant == 0)
        && new.public_grant.is_none()
        && founded
        && (r.founding > 0 || r.founding_firm.is_none())
        && new.grant.is_none()
        && new.founding.is_none()
        && u128::from(r.wages)
            == product(new.staff, r.wage)
                + product(r.skilled[0], r.skilled_wages[0])
                + product(r.skilled[1], r.skilled_wages[1])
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

/// Hanelere ödenen ortalama maaşın işverenlerin payı (devlet payı düşülmüş) =
/// işverenlerin borcu + hesaptaki değişim. Devlet payının hesabı
/// `check_state`'tedir.
fn is_pay_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let r = &closing.region;
    let signed = |value: u128| i128::try_from(value).ok();
    let pair = (old, new);
    let companies = entries(pair, closing).map(|(_, new, r)| (new.staff, r.wage));
    let sides: Vec<_> = companies.chain([(r.other_staff, r.other_wage)]).collect();
    let due = sides.iter().map(|(staff, wage)| product(*staff, *wage));
    let employers = r.average_wage.saturating_sub(r.wage_bonus);
    let paid = (sides.iter()).map(|(staff, _)| product(*staff, employers));
    let change = i128::from(new.pay_balance) - i128::from(old.pay_balance);
    let balances = signed(paid.sum()).zip(signed(due.sum()));
    let highest = sides.iter().map(|(_, wage)| *wage).max();
    let highest = highest.unwrap_or(r.other_wage);
    balances.is_some_and(|(paid, due)| paid - due == change)
        && r.pay_balance == new.pay_balance
        && entries(pair, closing).all(|(_, new, r)| r.premium_bps == new.premium_bps)
        && r.average_wage >= r.wage_bonus
        && (r.other_wage..=highest).contains(&employers)
}

/// `(önce, sonra, birim değeri)` olarak stok değişiminin değeri.
fn change((old, new, value): (u64, u64, u64)) -> i128 {
    (i128::from(new) - i128::from(old)) * i128::from(value)
}

/// Kâr yeniden hesaplanır (hurdaya çıkan mal ve girdi stok değişiminde zarar
/// olarak); net değer kâr, kâr payı ve kapanan iş yerleri kadar değişir.
/// `materials`, girdi stoklarının değerindeki değişimdir.
fn is_worth_balanced(old: &Company, new: &Company, r: &CompanyReport, materials: i128) -> bool {
    let places = |c: &Company| i128::from(c.capacity) + c.project.map_or(0, |p| p.places.into());
    let goods = change((old.stock, new.stock, r.stock_value)) + materials;
    let built = (places(new) - places(old)) * i128::from(r.place_value);
    let closed = i128::from(r.closed_places) * i128::from(r.place_value);
    let profit =
        i128::from(r.sales) - i128::from(r.wages) - i128::from(r.inputs) - i128::from(r.purchases)
            + goods;
    let expected =
        profit + i128::from(r.grant) + i128::from(r.founding) + i128::from(r.public_grant)
            - i128::from(r.payout)
            - closed;
    i128::from(r.profit) == profit && change((old.cash, new.cash, 1)) + goods + built == expected
}

/// Seviye boyu değişmez; kapasite ve süren yapım tam seviyedir. Seviyesiz
/// (kapalı) tesis yalnız durmuşken kapanır; kapanınca bütün kasası sahiplerine
/// gider (firmalara bölünmeyen kalan dahil): kapalı tesiste para kalmaz.
fn are_levels_whole(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    let places = new.level_places;
    let project = new.project.map_or(0, |p| p.places);
    let is_open = new.capacity >= places || new.project.is_some();
    let is_shut =
        new.is_closed() && new.cash == 0 && (old.is_closed() || (r.staff == 0 && r.jobs == 0));
    places > 0
        && places == old.level_places
        && (is_open || is_shut)
        && new.capacity.checked_rem(places) == Some(0)
        && project.checked_rem(places) == Some(0)
}

/// Genel işçiler genel işlere, dolu nitelikli işler nitelikli işlere sığar.
fn are_jobs_right(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    let [t, p] = r.skilled_posts.map(u128::from);
    let general = u128::from(new.jobs).checked_sub(t + p);
    general.is_some_and(|general| u128::from(new.staff) <= general)
        && r.skilled[0] <= r.skilled_posts[0]
        && r.skilled[1] <= r.skilled_posts[1]
        && u128::from(new.skilled) == u128::from(r.skilled[0]) + u128::from(r.skilled[1])
        && new.jobs == r.jobs
        && r.jobs <= old.capacity
}

/// Bölünemeyen birkaç kişi "diğer işlere" girer; onların sayısı taraf
/// sayısından azdır ve bölgenin toplam işi aşılmaz.
fn are_workers_balanced(new: &Local, r: &RegionReport, (general, posts): (u64, u128)) -> bool {
    let sides = new.facilities.len() as u128 + 1;
    u128::from(r.other_staff) < u128::from(r.other_posts) + sides
        && u128::from(general) <= posts
        && sum(&new.staff()) + u128::from(r.other_staff) == u128::from(general)
}

/// `good` malının `from`dan `to`ya taşınma ücreti; yol yoksa `None`.
fn freight_of(freights: &[Freights], good: Kind, (from, to): (usize, usize)) -> Option<u64> {
    freights.get(good.index()).and_then(|f| f[from][to])
}

mod abroad;
mod state;

pub(crate) use abroad::{Outside, check_foreign};
#[cfg(test)]
pub(crate) use state::check_owner_income;
pub(crate) use state::check_state;

#[cfg(test)]
mod tests;
