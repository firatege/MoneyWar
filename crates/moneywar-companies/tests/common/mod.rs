//! Testlerin ortak yardımcıları.
#![allow(dead_code, clippy::many_single_char_names)]

use moneywar_companies::{
    Company, CompanyReport, FirmRules, FoodRules, History, MarketReport, MarketRules,
    MaterialsReport, MonthReport, Plant, PlantReport, PlantRules, RegionReport, Route, RouteKind,
    Simulation, World,
};
use moneywar_society::{Job, Need, Region, Scenario};

pub const STEPS: u32 = 500;
/// Başlangıçtaki yerleşme dönemi.
pub const SETTLED: usize = 24;

pub fn rules() -> FoodRules {
    FoodRules::from_json(include_str!("../../scenarios/food.json")).unwrap()
}

/// Eski başlangıçtaki (D0–D3) yedi firmanın verimi.
pub const OLD_SPREAD: [u32; 7] = [9_100, 9_400, 9_700, 10_000, 10_300, 10_600, 10_900];

/// Eski başlangıç: ilk tesisler kaymayla 7 firmanındır, firmaların başlangıç
/// kasası yoktur ve tesis satın almazlar; verim, giriş, çekirdek kadro ve kapanış
/// bugünkü kurallarla aynıdır. Satın almadan önceki `food.json` ile birebir aynıdır.
pub fn old_start() -> FoodRules {
    let rules = rules();
    let firms = rules.firms.map(|firms| FirmRules {
        shift: Some(1),
        start_fund: 0,
        input_bps: OLD_SPREAD.to_vec(),
        purchase: None,
        ..firms
    });
    FoodRules { firms, ..rules }
}

/// Eski başlangıçta firmaları eşit verimli, girişsiz, çekirdek kadrosuz ve
/// kapanışsız kurallar: yalnız firmalar eşitken doğru olan (simetri, kesin sayı)
/// sınırlar bununla ölçülür.
pub fn equal() -> FoodRules {
    let rules = old_start();
    let firms = rules.firms.map(|firms| FirmRules {
        input_bps: vec![10_000; 7],
        entry: None,
        ..firms
    });
    FoodRules {
        firms,
        core_crew: 0,
        closes_broke: false,
        ..rules
    }
}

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

pub fn play(s: &Scenario, rules: &FoodRules, months: u32) -> History {
    Simulation::new(s, rules).unwrap().run(months).unwrap()
}

/// Bölgedeki bütün gıda tesislerinin kayıtları; aylar 1'den sayılır.
pub fn plants(h: &History, month: usize, region: Region) -> &[PlantReport] {
    &h.reports()[month - 1].plants[region.index()]
}

/// İlk gıda tesisi. Tesisler eşitken hepsi birebir aynıdır (45. sınır).
pub fn food(h: &History, month: usize, region: Region) -> &CompanyReport {
    &plants(h, month, region)[0].company
}

/// İlk tesisin ham maddesi.
pub fn materials(h: &History, month: usize, region: Region) -> &MaterialsReport {
    &plants(h, month, region)[0].materials
}

pub fn raw(h: &History, month: usize, region: Region) -> &CompanyReport {
    &h.reports()[month - 1].raw[region.index()]
}

pub fn shared(h: &History, month: usize, region: Region) -> &RegionReport {
    &h.reports()[month - 1].regions[region.index()]
}

pub fn market(h: &History, month: usize, region: Region) -> &MarketReport {
    &shared(h, month, region).market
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
    let plants = plants(h, month, region).iter();
    let money: u64 = plants.map(|plant| plant.company.injection).sum();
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

/// Ticaretsiz oyunun kuralları.
pub fn closed() -> FoodRules {
    FoodRules {
        trade: None,
        ..equal()
    }
}

/// Plandaki farklı toprak; ölçümden önce seçildi.
pub fn uneven() -> FoodRules {
    FoodRules {
        land_bps: [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500],
        ..equal()
    }
}

/// Her bölgede verilen tesisler; `(büyüklük, ilk müşteriler, dış girdi bedeli)`.
pub fn with_plants(rules: FoodRules, plants: &[(u32, u32, u32)]) -> FoodRules {
    let plants = (plants.iter())
        .map(|&(size_bps, customers_bps, input_bps)| PlantRules {
            size_bps,
            customers_bps,
            input_bps,
        })
        .collect();
    let market = MarketRules {
        plants,
        ..rules.market
    };
    FoodRules { market, ..rules }
}

/// Bütün hesapları, kodun kendi kontrolünden bağımsız olarak yeniden kurar.
/// Ay sonundaki tesisler, o ayın kayıtlarındaki sırayla: kapananlar yerlerinde,
/// yeni açılanlar sonda.
pub fn plants_after<'a>(new: &'a World, report: &'a MonthReport, region: Region) -> Vec<&'a Plant> {
    let i = region.index();
    let mut left = new.plants(region).iter();
    let closed = |at: usize| (report.closed.iter()).find(|c| c.region == i && c.plant == at);
    let played = (0..report.plants[i].len()).map(|at| match closed(at) {
        Some(gone) => &gone.state,
        None => left.next().expect("eksik tesis"),
    });
    let mut all: Vec<&Plant> = played.collect();
    all.extend(left);
    all
}

pub fn check_books(h: &History) {
    for (m, report) in h.reports().iter().enumerate() {
        let (old, new) = (&h.worlds()[m], &h.worlds()[m + 1]);
        check_total(old, new, report);
        for region in Region::ALL {
            let i = region.index();
            let at = format!("ay {} {}", m + 1, region.name());
            let (before, after) = (old.plants(region), plants_after(new, report, region));
            let count = report.plants[i].len();
            // Ay sonunda açılan tesisler listenin sonuna eklenir.
            let opened = (report.entries.opened.iter()).filter(|e| e.region == i);
            let opened: Vec<_> = opened.map(|e| &e.plant).collect();
            assert!(count > 0 && count == before.len());
            assert_eq!(after.len(), count + opened.len(), "{at}");
            assert!(after[count..].iter().zip(&opened).all(|(a, b)| a == b));
            for ((a, b), r) in before.iter().zip(&after).zip(&report.plants[i]) {
                check_company(&a.company, &b.company, &r.company, &at);
                let m = &r.materials;
                let change = (m.opening, m.closing, m.value);
                check_worth((&a.company, &b.company), &r.company, change, &at);
            }
            let (a, b) = (old.raw_company(region), new.raw_company(region));
            check_company(a, b, &report.raw[i], &at);
            check_worth((a, b), &report.raw[i], (0, 0, 0), &at);
            check_materials(old, new, report, region, &at);
            check_market(old, new, report, region, &at);
            check_pay(old, new, report, region, &at);
            check_society(report, new, region, &at);
        }
    }
}

/// Gıda, dükkân, müşteri payı ve fiyat hesabı.
fn check_market(old: &World, new: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let (market, plants) = (&report.regions[i].market, &report.plants[i]);
    let stock: u64 = old.plants(region).iter().map(|p| p.company.stock).sum();
    let given: u64 = plants.iter().map(|r| r.company.sold).sum();
    assert_eq!(market.available, old.shop(region) + stock, "{at}: gıda");
    assert_eq!(market.sold, market.demand.min(market.available), "{at}");
    assert!(market.demand <= market.needed, "{at}");
    assert_eq!(old.shop(region) + given, market.sold + market.left, "{at}");
    assert_eq!(new.shop(region), market.left, "{at}: dükkân");
    assert!(market.left < plants.len() as u64, "{at}: {}", market.left);

    let after = plants_after(new, report, region);
    let before: u64 = old.plants(region).iter().map(|p| p.points).sum();
    let points: u64 = after.iter().map(|p| p.points).sum();
    let lost = before.checked_sub(points).expect("puan oluştu");
    assert!(lost < plants.len() as u64, "{at}: {lost} puan");
    let needed = u128::from(market.demand.saturating_sub(old.shop(region)));
    for (plant, r) in after.iter().zip(plants) {
        assert_eq!(plant.points, r.points, "{at}");
        // Kendi payını vermeden başkasının eksiğini karşılayamaz.
        let asked = (needed * u128::from(r.points)).div_ceil(points.into());
        let own = asked.min(r.company.opening_stock.into());
        assert!(own <= r.company.sold.into(), "{at}: kendi payı");
    }

    let due: u64 = plants.iter().map(|r| r.company.sales).sum();
    assert_eq!(market.paid, market.sold * market.price, "{at}");
    let change = i128::from(new.price_balance(region)) - i128::from(old.price_balance(region));
    let paid = i128::from(market.paid) - i128::from(due);
    assert_eq!(paid, change, "{at}: fiyat hesabı");
    assert_eq!(market.balance, new.price_balance(region), "{at}");
    let prices = || plants.iter().map(|r| r.company.price);
    let range = prices().min().unwrap()..=prices().max().unwrap();
    assert!(range.contains(&market.price), "{at}: ortalama fiyat");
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
            let plants = w.plants(*r).iter().map(|p| p.materials.stock);
            w.raw_company(*r).stock + plants.sum::<u64>()
        };
        Region::ALL.iter().map(local).sum()
    };
    let made: u64 = report.raw.iter().map(|r| r.produced).sum();
    let plants = report.plants.iter().flatten();
    let used: u64 = plants.map(|r| r.company.produced).sum();
    // Yeni açılan tesisin ilk ham maddesi dışarıdan gelir.
    let opened = (report.entries.opened.iter()).map(|e| e.plant.materials.stock);
    let brought: u64 = opened.sum();
    // Kapanan tesisin ham maddesi silinir.
    let scrapped: u64 = (report.closed.iter())
        .map(|c| c.state.materials.stock)
        .sum();
    assert_eq!(
        total(old) + made + brought,
        total(new) + used + scrapped,
        "bütün ham madde"
    );
}

/// Ham madde: her birim ve her ödeme bir üreticiye, taşıma ücreti taşımacıya
/// gider. Dış alım ve satış, yol kayıtlarından yeniden hesaplanır.
fn check_materials(old: &World, new: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let raw = &report.raw[i];
    let exported: u64 = (report.routes.iter())
        .filter(|route| route.from == region)
        .map(|route| route.units)
        .sum();
    assert_eq!(report.regions[i].exported, exported, "{at}");
    let (mut sold, mut demand, mut imports) = (exported, exported, 0);
    let after = plants_after(new, report, region);
    let owners = old.plants(region).iter().zip(&after);
    for (plant, ((a, b), r)) in owners.zip(&report.plants[i]).enumerate() {
        check_plant_materials(old, (a, *b), r, (&report.routes, region, plant), at);
        let m = &r.materials;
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
    r: &PlantReport,
    (routes, region, plant): (&[Route], Region, usize),
    at: &str,
) {
    let (food, m) = (&r.company, &r.materials);
    assert_eq!(
        (m.opening, m.closing),
        (a.materials.stock, b.materials.stock)
    );
    assert_eq!(m.used, food.produced, "{at}: kullanım");
    assert_eq!(m.opening + m.bought, m.used + m.closing, "{at}: ham madde");
    assert!(m.used <= m.opening && m.bought <= m.ordered, "{at}");
    let (mut imported, mut cheap, mut goods, mut freight) = (0, 0, 0, 0);
    for route in (routes.iter()).filter(|route| route.to == region && route.plant == plant) {
        imported += route.units;
        goods += route.units * old.raw_company(route.from).price;
        freight += route.units * route.freight;
        if route.kind == RouteKind::Cheap {
            cheap += route.units;
        }
        assert!(route.from != route.to && route.units > 0, "{at}");
    }
    assert_eq!((m.imported, m.cheap), (imported, cheap), "{at}");
    assert_eq!((m.import_cost, m.freight), (goods, freight), "{at}");
    let local = (m.bought - imported) * old.raw_company(region).price;
    assert_eq!(food.purchases, local + goods + freight, "{at}: ödeme");
    let cost = match m.bought {
        0 => a.materials.cost,
        bought => food.purchases.div_ceil(bought),
    };
    assert_eq!((m.cost, b.materials.cost), (cost, cost), "{at}: maliyet");
}

/// Bölgedeki bütün şirketler: tesisler, sonra ham madde şirketi.
fn companies(report: &MonthReport, i: usize) -> impl Iterator<Item = &CompanyReport> {
    let plants = report.plants[i].iter().map(|r| &r.company);
    plants.chain([&report.raw[i]])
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
    let (society, market) = (&report.society, &r.market);
    let food = &society.wellbeing[i].needs[Need::Food as usize];
    assert_eq!(food.supplied, market.available, "{at}: toplumun gıdası");
    assert_eq!(food.needed, market.needed, "{at}: ihtiyaç");
    let general = new.society().labor(region).employed_in(Job::General)
        + society.away[i].incoming[Job::General as usize];
    let staff: u64 = companies(report, i).map(|c| c.staff).sum();
    assert_eq!(staff + r.other_staff, general, "{at}: işçi");
    let sides = report.plants[i].len() as u64 + 2;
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
