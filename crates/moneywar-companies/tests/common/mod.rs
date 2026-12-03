//! Testlerin ortak yardımcıları.
#![allow(dead_code, clippy::many_single_char_names)]

use moneywar_companies::{
    Company, CompanyReport, CompanyRules, FacilityReport, FacilityRules, GoodRules, GoodTrade,
    History, Holdings, Kind, MarketReport, MaterialsReport, MonthReport, Plant, RegionReport,
    Route, RouteKind, Shipping, Simulation, World,
};
use moneywar_society::{Job, Need, Region, Scenario};

pub mod guarantees;

pub const STEPS: u32 = 500;
/// Başlangıçtaki yerleşme dönemi.
pub const SETTLED: usize = 24;

pub fn rules() -> CompanyRules {
    CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap()
}

/// Gönderilen kurallar (tek tesis, 5 firma, seviye satın alma ve kurdurma),
/// çekirdek kadrosuz: kesin sayı ve simetri sınırları bununla ölçülür. Fiyat
/// tesisin kendi bedelinden kurulduğu için firmaların seviyeleri bu sınırları
/// değiştirmez.
pub fn equal() -> CompanyRules {
    rules().with_core_crew(0)
}

/// Aynı kurallar, firmasız. Firmaların eşitlik kurası bölgenin sırasına bağlıdır
/// (`tie_seed`) ve ödenen dış girdi bedeli firmanın seviyelerine bağlıdır; bölge
/// adlarının yer değiştirmesi ve birim girdi bedelinin kesin sayısı bununla ölçülür.
pub fn firm_less(rules: CompanyRules) -> CompanyRules {
    CompanyRules {
        firms: None,
        ..rules
    }
}

/// Toplum crate'indeki bütün senaryolar.
pub const ALL_SCENARIOS: [&str; 10] = [
    "aging",
    "away",
    "baseline",
    "craft",
    "crisis",
    "growing",
    "migration",
    "mixed",
    "price_crisis",
    "together",
];

pub fn scenario(name: &str) -> Scenario {
    let json = match name {
        "baseline" => include_str!("../../../moneywar-society/scenarios/baseline.json"),
        "together" => include_str!("../../../moneywar-society/scenarios/together.json"),
        "growing" => include_str!("../../../moneywar-society/scenarios/growing.json"),
        "aging" => include_str!("../../../moneywar-society/scenarios/aging.json"),
        "crisis" => include_str!("../../../moneywar-society/scenarios/crisis.json"),
        "price_crisis" => include_str!("../../../moneywar-society/scenarios/price_crisis.json"),
        "away" => include_str!("../../../moneywar-society/scenarios/away.json"),
        "craft" => include_str!("../../../moneywar-society/scenarios/craft.json"),
        "migration" => include_str!("../../../moneywar-society/scenarios/migration.json"),
        "mixed" => include_str!("../../../moneywar-society/scenarios/mixed.json"),
        _ => panic!("bilinmeyen senaryo: {name}"),
    };
    Scenario::from_json(json).unwrap()
}

pub fn play(s: &Scenario, rules: &CompanyRules, months: u32) -> History {
    Simulation::new(s, rules).unwrap().run(months).unwrap()
}

/// Gönderilen oyunun tesisleri: bir bölgenin gıda ve ham madde tesisi ile
/// defterleri, türlerinden bulunur.
pub trait Shipped {
    /// Bölgenin gıda tesisi (yoksa boş liste).
    fn food_plants(&self, region: Region) -> &[Plant];
    fn food_plant(&self, region: Region) -> &Plant;
    fn raw_plant(&self, region: Region) -> &Plant;
    fn food_ledgers(&self, region: Region) -> &[Holdings];
    fn raw_ledger(&self, region: Region) -> &Holdings;
}

impl Shipped for World {
    fn food_plants(&self, region: Region) -> &[Plant] {
        self.facility(region, Kind::FOOD)
            .map_or(&[], std::slice::from_ref)
    }

    fn food_plant(&self, region: Region) -> &Plant {
        self.facility(region, Kind::FOOD).expect("gıda tesisi")
    }

    fn raw_plant(&self, region: Region) -> &Plant {
        self.facility(region, Kind::RAW).expect("ham madde tesisi")
    }

    fn food_ledgers(&self, region: Region) -> &[Holdings] {
        self.ledger(region, Kind::FOOD)
            .map_or(&[], std::slice::from_ref)
    }

    fn raw_ledger(&self, region: Region) -> &Holdings {
        self.ledger(region, Kind::RAW).expect("ham madde defteri")
    }
}

/// Ayın kaydında bölgenin `kind` türünden tesislerinin kayıtları.
pub fn kind_reports(report: &MonthReport, region: usize, kind: Kind) -> Vec<&FacilityReport> {
    (report.facilities[region].iter())
        .filter(|f| f.kind == kind)
        .collect()
}

/// Bölgenin gıda tesisinin kayıtları (liste tek tesislidir); aylar 1'den sayılır.
pub fn plants(h: &History, month: usize, region: Region) -> Vec<&FacilityReport> {
    kind_reports(&h.reports()[month - 1], region.index(), Kind::FOOD)
}

/// Bölgenin gıda tesisi.
pub fn food(h: &History, month: usize, region: Region) -> &CompanyReport {
    let plant: &FacilityReport = plants(h, month, region)[0];
    &plant.company
}

/// Gıda tesisinin ham maddesi (tek girdisi).
pub fn materials(h: &History, month: usize, region: Region) -> &MaterialsReport {
    let plant: &FacilityReport = plants(h, month, region)[0];
    &plant.materials[0]
}

pub fn raw(h: &History, month: usize, region: Region) -> &CompanyReport {
    let raw: &FacilityReport = kind_reports(&h.reports()[month - 1], region.index(), Kind::RAW)[0];
    &raw.company
}

pub fn shared(h: &History, month: usize, region: Region) -> &RegionReport {
    &h.reports()[month - 1].regions[region.index()]
}

/// Bölgenin bütün mallarının dış satışı.
pub fn exported(h: &History, month: usize, region: Region) -> u64 {
    shared(h, month, region).exported.iter().sum()
}

/// Bölgenin gıda pazarı (tek pazar).
pub fn market(h: &History, month: usize, region: Region) -> &MarketReport {
    region_market(&h.reports()[month - 1], region.index())
}

pub fn region_market(report: &MonthReport, region: usize) -> &MarketReport {
    let markets = &report.regions[region].markets;
    assert_eq!(markets.len(), 1, "tek pazar");
    assert_eq!(markets[0].good, Kind::FOOD, "gıda pazarı");
    &markets[0]
}

/// Bölgenin ay başı stokunun gıda ihtiyacını karşılama oranı.
pub fn coverage(r: &MarketReport) -> u64 {
    (r.available * 10_000)
        .checked_div(r.needed)
        .unwrap_or(10_000)
}

pub fn check_stock(name: &str, h: &History, from: usize) {
    for month in from..=h.reports().len() {
        for region in Region::ALL {
            let c = coverage(market(h, month, region));
            assert!(c >= 9_500, "{name}, ay {month} {}: stok {c}", region.name());
        }
    }
}

/// Bölgedeki bütün şirketlere giren yeni sahip parası.
pub fn new_money(h: &History, month: usize, region: Region) -> u64 {
    let plants = plants(h, month, region);
    let money: u64 = plants.iter().map(|plant| plant.company.injection).sum();
    money + raw(h, month, region).injection
}

pub fn check_no_takeover(name: &str, h: &History) {
    for month in 1..=h.reports().len() {
        for region in Region::ALL {
            let money = new_money(h, month, region);
            assert_eq!(money, 0, "{name}, ay {month} {}", region.name());
        }
    }
}

/// Bölge tablosunun anahtarları, `Region::ALL` sırasıyla.
pub const REGION_KEYS: [&str; Region::COUNT] = [
    "marmara",
    "ege",
    "akdeniz",
    "ic_anadolu",
    "karadeniz",
    "dogu_anadolu",
    "guneydogu_anadolu",
];

/// Tahılın bölge sırasıyla verimi.
pub fn land(rules: &CompanyRules) -> [u32; Region::COUNT] {
    REGION_KEYS.map(|key| rules.regions[key]["grain"].yield_bps)
}

/// Tahılın bir adım taşınma ücreti.
pub fn freight(rules: &CompanyRules) -> u64 {
    let grain = rules.goods.iter().find(|g| g.id == "grain").unwrap();
    match grain.trade {
        GoodTrade::Shipped(shipping) => shipping.freight,
        GoodTrade::Local(_) => panic!("tahıl taşınır"),
    }
}

/// Aynı kurallar, tahılın taşınma ücreti `value`.
pub fn with_freight(rules: CompanyRules, value: u64) -> CompanyRules {
    let goods = (rules.goods.into_iter())
        .map(|g| match g.id.as_str() {
            "grain" => GoodRules {
                trade: GoodTrade::Shipped(Shipping { freight: value }),
                ..g
            },
            _ => g,
        })
        .collect();
    CompanyRules { goods, ..rules }
}

/// Gönderilen türlerin adları.
pub const FOOD: &str = "food_plant";
pub const FARM: &str = "farm";

/// `id` türünü yerinde değiştirir (testlerin değişiklik listeleri için).
pub fn edit(rules: &mut CompanyRules, id: &str, change: impl Fn(&mut FacilityRules)) {
    *rules = rules.clone().with_type(id, |f| {
        let mut f = f;
        change(&mut f);
        f
    });
}

/// `id` türünün kuralı.
pub fn facility<'a>(rules: &'a CompanyRules, id: &str) -> &'a FacilityRules {
    rules.facilities.iter().find(|f| f.id == id).unwrap()
}

/// Ticaretsiz oyunun kuralları.
pub fn closed() -> CompanyRules {
    CompanyRules {
        trade: None,
        ..equal()
    }
}

/// Plandaki farklı toprak; ölçümden önce seçildi.
pub fn uneven() -> CompanyRules {
    equal().with_land(
        "grain",
        [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500],
    )
}

/// Bütün hesapları, kodun kendi kontrolünden bağımsız olarak yeniden kurar.
/// Tesisler açılmaz ve kapanmaz: her bölgenin tesisleri ay boyunca aynıdır.
pub fn check_books(h: &History) {
    for region in Region::ALL {
        check_levels(&h.worlds()[0], region, "başlangıç");
    }
    for (m, report) in h.reports().iter().enumerate() {
        let (old, new) = (&h.worlds()[m], &h.worlds()[m + 1]);
        check_total(old, new, report);
        check_firm_money(old, new, report, m + 1);
        for region in Region::ALL {
            let i = region.index();
            let at = format!("ay {} {}", m + 1, region.name());
            let (before, after) = (old.food_plants(region), new.food_plants(region));
            let food = kind_reports(report, i, Kind::FOOD);
            let count = food.len();
            assert!(
                count > 0 && count == before.len() && count == after.len(),
                "{at}"
            );
            assert_eq!(report.facilities[i].len(), 2, "{at}: iki tesis");
            for ((a, b), r) in before.iter().zip(after).zip(food) {
                check_company(&a.company, &b.company, &r.company, &at);
                let m = &r.materials[0];
                let change = (m.opening, m.closing, m.value);
                check_worth((&a.company, &b.company), &r.company, change, &at);
            }
            let (a, b) = (
                &old.raw_plant(region).company,
                &new.raw_plant(region).company,
            );
            let raw = &kind_reports(report, i, Kind::RAW)[0].company;
            check_company(a, b, raw, &at);
            check_worth((a, b), raw, (0, 0, 0), &at);
            check_materials(old, new, report, region, &at);
            check_market(old, report, region, &at);
            check_pay(old, new, report, region, &at);
            check_society(report, new, region, &at);
            check_levels(new, region, &at);
        }
    }
}

/// Firma parası: açılış geçen ayın kasası, kapanış bu ayın kasası; açılış + kalan +
/// dönen = kurdurma + satın alma + fazla + kapanış. Satın alma ve kurdurma parası
/// o ayın işlerinin toplamı, sahibe giden kâr payının kalmayanı ve fazladır.
/// Firmanın seviyesi ay başındaki defterlerden sayılır.
fn check_firm_money(old: &World, new: &World, report: &MonthReport, month: usize) {
    assert_eq!(report.firms.len(), new.firms().len(), "ay {month}");
    for (id, f) in report.firms.iter().enumerate() {
        let at = format!("ay {month} firma {id}");
        assert_eq!(
            (f.opening, f.closing),
            (old.firms()[id].fund, new.firms()[id].fund),
            "{at}"
        );
        assert_eq!(
            f.opening + f.kept + f.returned,
            f.invested + f.bought + f.excess + f.closing,
            "{at}: para"
        );
        let paid: u64 = (report.purchases.iter().filter(|d| d.firm == id))
            .map(|d| d.price)
            .sum();
        let cost: u64 = (report.builds.iter().filter(|d| d.firm == id))
            .map(|d| d.cost)
            .sum();
        assert_eq!((f.bought, f.invested), (paid, cost), "{at}: işler");
        let projects = report.builds.iter().filter(|d| d.firm == id).count();
        assert_eq!(usize::try_from(f.projects).unwrap(), projects, "{at}");
        assert_eq!(f.to_owner, f.payouts - f.kept + f.excess, "{at}: sahibe");
    }
}

/// Bölgenin tesisleri tesis sırasıyla ve defterleri.
pub fn facilities(world: &World, region: Region) -> Vec<(&Plant, &Holdings)> {
    let ledgers = world.ledgers(region);
    assert_eq!(ledgers.len(), world.facilities(region).len(), "defter");
    world.facilities(region).iter().zip(ledgers).collect()
}

/// Ayın tesis kayıtları, `facilities` sırasıyla.
pub fn facility_reports(report: &MonthReport, region: usize) -> Vec<&CompanyReport> {
    report.facilities[region]
        .iter()
        .map(|f| &f.company)
        .collect()
}

/// Kapasite tam seviyedir ve defterin toplamı tesisin seviye sayısıdır; ham madde
/// tesisi de seviyelidir ve ham madde tutmaz.
fn check_levels(world: &World, region: Region, at: &str) {
    let raw = world.raw_plant(region);
    assert!(raw.materials.is_empty(), "{at}");
    for (plant, holdings) in facilities(world, region) {
        let c = &plant.company;
        assert!(
            c.level_places > 0 && c.capacity % c.level_places == 0,
            "{at}: tam seviye"
        );
        let levels = u64::from(holdings.total());
        assert_eq!(
            c.capacity,
            levels * c.level_places,
            "{at}: seviye × seviye yeri"
        );
        let project = c.project.map_or(0, |p| p.places);
        assert_eq!(project % c.level_places, 0, "{at}: yapım tam seviye");
    }
}

/// Gıda pazarı: bölgenin bütün satışı tek tesisindendir, haneler tesisin
/// fiyatını öder.
fn check_market(old: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let (market, plants) = (
        region_market(report, i),
        kind_reports(report, i, Kind::FOOD),
    );
    let ([plant], [r]) = (old.food_plants(region), plants.as_slice()) else {
        panic!("{at}: bölgede tek tesis olmalı");
    };
    let food = &r.company;
    assert_eq!(market.available, plant.company.stock, "{at}: gıda");
    assert_eq!(market.sold, market.demand.min(market.available), "{at}");
    assert!(market.demand <= market.needed, "{at}");
    let recorded = (food.needed, food.demand, food.sold);
    assert_eq!(
        recorded,
        (market.needed, market.demand, market.sold),
        "{at}"
    );
    assert_eq!(market.price, plant.company.price, "{at}: fiyat");
    assert_eq!(market.paid, market.sold * market.price, "{at}");
    assert_eq!(food.sales, market.paid, "{at}");
}

/// Bir şirketin stoğu, kasası, işleri ve ayırdığı maaş.
fn check_company(a: &Company, b: &Company, r: &CompanyReport, at: &str) {
    assert_eq!(a.stock, r.opening_stock, "{at}");
    assert_eq!(a.stock + r.produced, r.sold + b.stock, "{at}: mal");
    assert_eq!(
        a.cash + r.sales + r.injection + r.grant,
        r.wages + r.inputs + r.purchases + r.construction + r.payout + b.cash,
        "{at}: kasa"
    );
    assert_eq!(r.sales, r.sold * r.price, "{at}");
    assert!(r.sold <= r.demand.min(r.opening_stock), "{at}");
    assert!(r.jobs <= a.capacity && b.staff <= b.jobs, "{at}");
    assert_eq!((b.staff, b.jobs), (r.staff, r.jobs), "{at}");
    assert_eq!(r.wages, r.staff * r.wage, "{at}: şirketin maaşları");
    assert!(r.moved <= r.staff, "{at}: geçenler");
    // Girdi ve ham madde ancak gelecek ayın maaşı ayrıldıktan sonra alınır.
    let spent = r.inputs + r.purchases;
    let before = a.cash + r.injection + r.sales - r.wages;
    assert!(
        spent == 0 || before - spent >= r.jobs * r.wage,
        "{at}: gelecek ayın maaşı"
    );
}

/// `materials` gıda şirketinin ham maddesidir: önce, sonra ve birim değeri.
fn check_worth(
    (a, b): (&Company, &Company),
    r: &CompanyReport,
    materials: (u64, u64, u64),
    at: &str,
) {
    let change =
        |old: u64, new: u64, value: u64| (i128::from(new) - i128::from(old)) * i128::from(value);
    let goods =
        change(a.stock, b.stock, r.stock_value) + change(materials.0, materials.1, materials.2);
    let costs = i128::from(r.wages) + i128::from(r.inputs) + i128::from(r.purchases);
    let profit = i128::from(r.sales) - costs + goods;
    assert_eq!(i128::from(r.profit), profit, "{at}: kâr");
    let places = |c: &Company| c.capacity + c.project.map_or(0, |p| p.places);
    let worth = change(a.cash, b.cash, 1) + goods + change(places(a), places(b), r.place_value);
    assert_eq!(
        worth,
        profit - i128::from(r.payout) + i128::from(r.injection) + i128::from(r.grant)
            - i128::from(r.closed_places * r.place_value),
        "{at}: net değer"
    );
}

/// Bütün bölgelerde ham madde yalnız üretimle artar, yalnız kullanımla azalır.
fn check_total(old: &World, new: &World, report: &MonthReport) {
    let total = |w: &World| -> u64 {
        let local = |r: &Region| -> u64 {
            let plants = w.food_plants(*r).iter().map(|p| p.materials[0].stock);
            w.raw_plant(*r).company.stock + plants.sum::<u64>()
        };
        Region::ALL.iter().map(local).sum()
    };
    let all = || report.facilities.iter().flatten();
    let made: u64 = (all().filter(|f| f.kind == Kind::RAW))
        .map(|f| f.company.produced)
        .sum();
    let used: u64 = (all().filter(|f| f.kind == Kind::FOOD))
        .map(|f| f.company.produced)
        .sum();
    assert_eq!(total(old) + made, total(new) + used, "bütün ham madde");
}

/// Ham madde: her birim ve her ödeme bir üreticiye, taşıma ücreti taşımacıya
/// gider. Dış alım ve satış, yol kayıtlarından yeniden hesaplanır.
fn check_materials(old: &World, new: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let raw = &kind_reports(report, i, Kind::RAW)[0].company;
    let exported: u64 = (report.routes.iter())
        .filter(|route| route.from == region)
        .map(|route| route.units)
        .sum();
    assert_eq!(report.regions[i].exported, vec![0, exported], "{at}");
    let (mut sold, mut demand, mut imports) = (exported, exported, 0);
    let after: Vec<&Plant> = new.food_plants(region).iter().collect();
    let owners = old.food_plants(region).iter().zip(&after);
    for (plant, ((a, b), r)) in owners.zip(kind_reports(report, i, Kind::FOOD)).enumerate() {
        check_plant_materials(old, (a, *b), r, (&report.routes, region, plant), at);
        let m = &r.materials[0];
        sold += m.bought - m.imported;
        demand += m.ordered - m.cheap;
        imports += m.imported;
    }
    assert!(imports == 0 || exported == 0, "{at}: hem aldı hem sattı");
    assert_eq!(sold, raw.sold, "{at}: alım = satış");
    assert_eq!(raw.sales, raw.sold * raw.price, "{at}: gelir");
    assert_eq!((raw.purchases, raw.demand), (0, demand), "{at}");
}

fn check_plant_materials(
    old: &World,
    (a, b): (&Plant, &Plant),
    r: &FacilityReport,
    (routes, region, plant): (&[Route], Region, usize),
    at: &str,
) {
    let (food, m) = (&r.company, &r.materials[0]);
    assert_eq!(
        (m.opening, m.closing),
        (a.materials[0].stock, b.materials[0].stock)
    );
    assert_eq!(m.used, food.produced, "{at}: kullanım");
    assert_eq!(m.opening + m.bought, m.used + m.closing, "{at}: ham madde");
    assert!(m.used <= m.opening && m.bought <= m.ordered, "{at}");
    let (mut imported, mut cheap, mut goods, mut freight) = (0, 0, 0, 0);
    for route in (routes.iter()).filter(|route| route.to == region && route.plant == plant) {
        imported += route.units;
        goods += route.units * old.raw_plant(route.from).company.price;
        freight += route.units * route.freight;
        if route.kind == RouteKind::Cheap {
            cheap += route.units;
        }
        assert!(route.from != route.to && route.units > 0, "{at}");
    }
    assert_eq!((m.imported, m.cheap), (imported, cheap), "{at}");
    assert_eq!((m.import_cost, m.freight), (goods, freight), "{at}");
    let local = (m.bought - imported) * old.raw_plant(region).company.price;
    assert_eq!(food.purchases, local + goods + freight, "{at}: ödeme");
    let cost = match m.bought {
        0 => a.materials[0].cost,
        bought => food.purchases.div_ceil(bought),
    };
    assert_eq!((m.cost, b.materials[0].cost), (cost, cost), "{at}: maliyet");
}

/// Bölgedeki bütün şirketler, tesis sırasıyla.
fn companies(report: &MonthReport, i: usize) -> impl Iterator<Item = &CompanyReport> {
    report.facilities[i].iter().map(|f| &f.company)
}

/// Ödenen ortalama maaş ile işverenlerin borcu arasındaki fark hesapta kalır.
fn check_pay(old: &World, new: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let r = &report.regions[i];
    let money = |count: u64, wage: u64| i128::from(count) * i128::from(wage);
    let staff: u64 = companies(report, i).map(|c| c.staff).sum();
    let wages = companies(report, i).map(|c| money(c.staff, c.wage));
    let due = wages.sum::<i128>() + money(r.other_staff, r.other_wage);
    let change = i128::from(new.pay_balance(region)) - i128::from(old.pay_balance(region));
    let paid = money(staff + r.other_staff, r.average_wage);
    assert_eq!(paid - due, change, "{at}: maaş hesabı");
    assert_eq!(new.pay_balance(region), r.pay_balance, "{at}");
    for company in companies(report, i) {
        let expected = r.other_wage + r.other_wage * u64::from(company.premium_bps) / 10_000;
        let limit = 1_000_000.max(r.other_wage);
        assert_eq!(company.wage, expected.min(limit), "{at}");
    }
    let highest = companies(report, i).map(|c| c.wage).max().unwrap();
    assert!((r.other_wage..=highest).contains(&r.average_wage), "{at}");
}

/// Şirketlerin kaydı toplumun kaydıyla aynı mı?
fn check_society(report: &MonthReport, new: &World, region: Region, at: &str) {
    let i = region.index();
    let r = &report.regions[i];
    let (society, market) = (&report.society, region_market(report, i));
    let food = &society.wellbeing[i].needs[Need::Food as usize];
    assert_eq!(food.supplied, market.available, "{at}: toplumun gıdası");
    assert_eq!(food.needed, market.needed, "{at}: ihtiyaç");
    let general = new.society().labor(region).employed_in(Job::General)
        + society.away[i].incoming[Job::General as usize];
    let staff: u64 = companies(report, i).map(|c| c.staff).sum();
    assert_eq!(staff + r.other_staff, general, "{at}: işçi");
    let sides = kind_reports(report, i, Kind::FOOD).len() as u64 + 2;
    assert!(r.other_staff < r.other_posts + sides, "{at}: diğer işler");
    let jobs: u64 = companies(report, i).map(|c| c.jobs).sum();
    let posts = society.labor[i].posts[Job::General as usize];
    assert_eq!(posts, jobs + r.other_posts, "{at}");
    assert!(general <= posts, "{at}: toplam iş");

    // Gıda harcaması, buna yeten parayı aşmaz (gelen işçiler dahil).
    let essentials = u128::from(r.essentials);
    let money: u128 = (society.income[i].groups.iter())
        .map(|g| u128::from(g.income).min(u128::from(g.people) * essentials))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let limit = (money + u128::from(incoming) * essentials) * u128::from(market.price);
    assert!(u128::from(market.paid) * essentials <= limit, "{at}");
}
