//! Testlerin ortak yardımcıları.
#![allow(dead_code, clippy::many_single_char_names)]

use moneywar_companies::{
    Company, CompanyReport, FoodRules, History, MonthReport, RegionReport, RouteKind, Simulation,
    World,
};
use moneywar_society::{Job, Need, Region, Scenario};

pub const STEPS: u32 = 500;
/// Başlangıçtaki yerleşme dönemi.
pub const SETTLED: usize = 24;

pub fn rules() -> FoodRules {
    FoodRules::from_json(include_str!("../../scenarios/food.json")).unwrap()
}

pub fn scenario(name: &str) -> Scenario {
    let json = match name {
        "baseline" => include_str!("../../../moneywar-society/scenarios/baseline.json"),
        "together" => include_str!("../../../moneywar-society/scenarios/together.json"),
        "growing" => include_str!("../../../moneywar-society/scenarios/growing.json"),
        "aging" => include_str!("../../../moneywar-society/scenarios/aging.json"),
        "crisis" => include_str!("../../../moneywar-society/scenarios/crisis.json"),
        "price_crisis" => include_str!("../../../moneywar-society/scenarios/price_crisis.json"),
        _ => panic!("bilinmeyen senaryo: {name}"),
    };
    Scenario::from_json(json).unwrap()
}

pub fn play(s: &Scenario, rules: &FoodRules, months: u32) -> History {
    Simulation::new(s, rules).unwrap().run(months).unwrap()
}

/// Ayları 1'den sayar: `food(h, 1, r)` ilk aydır.
pub fn food(h: &History, month: usize, region: Region) -> &CompanyReport {
    &h.reports()[month - 1].food[region.index()]
}

pub fn raw(h: &History, month: usize, region: Region) -> &CompanyReport {
    &h.reports()[month - 1].raw[region.index()]
}

pub fn shared(h: &History, month: usize, region: Region) -> &RegionReport {
    &h.reports()[month - 1].regions[region.index()]
}

/// Ay başı stokunun gıda ihtiyacını karşılama oranı.
pub fn coverage(r: &CompanyReport) -> u64 {
    (r.opening_stock * 10_000)
        .checked_div(r.needed)
        .unwrap_or(10_000)
}

pub fn check_stock(name: &str, h: &History, from: usize) {
    for month in from..=h.reports().len() {
        for region in Region::ALL {
            let c = coverage(food(h, month, region));
            assert!(c >= 9_500, "{name}, ay {month} {}: stok {c}", region.name());
        }
    }
}

pub fn check_no_takeover(name: &str, h: &History) {
    for month in 1..=h.reports().len() {
        for region in Region::ALL {
            let money = food(h, month, region).injection + raw(h, month, region).injection;
            assert_eq!(money, 0, "{name}, ay {month} {}", region.name());
        }
    }
}

/// Ticaretsiz oyunun kuralları.
pub fn closed() -> FoodRules {
    FoodRules {
        trade: None,
        ..rules()
    }
}

/// Plandaki farklı toprak; ölçümden önce seçildi.
pub fn uneven() -> FoodRules {
    FoodRules {
        land_bps: [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500],
        ..rules()
    }
}

/// Bütün hesapları, kodun kendi kontrolünden bağımsız olarak yeniden kurar.
pub fn check_books(h: &History) {
    for (m, report) in h.reports().iter().enumerate() {
        let (old, new) = (&h.worlds()[m], &h.worlds()[m + 1]);
        check_total(old, new, report);
        for region in Region::ALL {
            let i = region.index();
            let at = format!("ay {} {}", m + 1, region.name());
            let (food, raw) = (&report.food[i], &report.raw[i]);
            let materials = &report.regions[i].materials;
            check_company(old.company(region), new.company(region), food, &at);
            check_company(old.raw_company(region), new.raw_company(region), raw, &at);
            check_worth(
                (old.company(region), new.company(region)),
                food,
                (materials.opening, materials.closing, materials.value),
                &at,
            );
            let companies = (old.raw_company(region), new.raw_company(region));
            check_worth(companies, raw, (0, 0, 0), &at);
            check_materials(old, new, report, region, &at);
            check_pay(old, new, report, region, &at);
            check_society(report, new, region, &at);
        }
    }
}

/// Bir şirketin stoğu, kasası, işleri ve ayırdığı maaş.
fn check_company(a: &Company, b: &Company, r: &CompanyReport, at: &str) {
    assert_eq!(a.stock, r.opening_stock, "{at}");
    assert_eq!(a.stock + r.produced, r.sold + b.stock, "{at}: mal");
    assert_eq!(
        a.cash + r.sales + r.injection,
        r.wages + r.inputs + r.purchases + r.construction + r.payout + b.cash,
        "{at}: kasa"
    );
    assert_eq!(r.sales, r.sold * r.price, "{at}");
    assert!(r.sold <= r.demand.min(r.opening_stock), "{at}");
    assert!(r.demand <= r.needed, "{at}");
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
        profit - i128::from(r.payout) + i128::from(r.injection)
            - i128::from(r.closed_places * r.place_value),
        "{at}: net değer"
    );
}

/// Bütün bölgelerde ham madde yalnız üretimle artar, yalnız kullanımla azalır.
fn check_total(old: &World, new: &World, report: &MonthReport) {
    let total = |w: &World| -> u64 {
        (Region::ALL.iter())
            .map(|r| w.raw_company(*r).stock + w.materials(*r).stock)
            .sum()
    };
    let made: u64 = report.raw.iter().map(|r| r.produced).sum();
    let used: u64 = report.food.iter().map(|r| r.produced).sum();
    assert_eq!(total(old) + made, total(new) + used, "bütün ham madde");
}

/// Ham madde: her birim ve her ödeme bir üreticiye, taşıma ücreti taşımacıya
/// gider. Dış alım ve satış, yol kayıtlarından yeniden hesaplanır.
fn check_materials(old: &World, new: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let (food, raw) = (&report.food[i], &report.raw[i]);
    let m = &report.regions[i].materials;
    assert_eq!(m.opening, old.materials(region).stock, "{at}");
    assert_eq!(m.closing, new.materials(region).stock, "{at}");
    assert_eq!(m.used, food.produced, "{at}: kullanım");
    assert_eq!(m.opening + m.bought, m.used + m.closing, "{at}: ham madde");
    assert!(m.used <= m.opening && m.bought <= m.ordered, "{at}");
    let (mut imported, mut cheap, mut goods, mut freight, mut exported) = (0, 0, 0, 0, 0);
    for route in &report.routes {
        if route.to == region {
            imported += route.units;
            goods += route.units * old.raw_company(route.from).price;
            freight += route.units * route.freight;
            cheap += if route.kind == RouteKind::Cheap {
                route.units
            } else {
                0
            };
        }
        if route.from == region {
            exported += route.units;
        }
        assert!(route.from != route.to && route.units > 0, "{at}");
    }
    assert_eq!(
        (m.imported, m.cheap, m.exported),
        (imported, cheap, exported),
        "{at}"
    );
    assert_eq!((m.import_cost, m.freight), (goods, freight), "{at}");
    assert!(imported == 0 || exported == 0, "{at}: hem aldı hem sattı");
    assert_eq!(
        m.bought - imported + exported,
        raw.sold,
        "{at}: alım = satış"
    );
    let local = (m.bought - imported) * raw.price;
    assert_eq!(food.purchases, local + goods + freight, "{at}: ödeme");
    let cost = match m.bought {
        0 => old.materials(region).cost,
        bought => food.purchases.div_ceil(bought),
    };
    assert_eq!(m.cost, cost, "{at}: taşıma dahil birim maliyet");
    assert_eq!(raw.sales, raw.sold * raw.price, "{at}: gelir");
    assert_eq!(raw.purchases, 0, "{at}");
    assert_eq!(raw.demand, m.ordered - cheap + exported, "{at}");
}

/// Ödenen ortalama maaş ile işverenlerin borcu arasındaki fark hesapta kalır.
fn check_pay(old: &World, new: &World, report: &MonthReport, region: Region, at: &str) {
    let i = region.index();
    let (food, raw, r) = (&report.food[i], &report.raw[i], &report.regions[i]);
    let money = |count: u64, wage: u64| i128::from(count) * i128::from(wage);
    let workers = food.staff + raw.staff + r.other_staff;
    let due = money(food.staff, food.wage)
        + money(raw.staff, raw.wage)
        + money(r.other_staff, r.other_wage);
    let change = i128::from(new.pay_balance(region)) - i128::from(old.pay_balance(region));
    assert_eq!(
        money(workers, r.average_wage) - due,
        change,
        "{at}: maaş hesabı"
    );
    assert_eq!(new.pay_balance(region), r.pay_balance, "{at}");
    for company in [food, raw] {
        let expected = r.other_wage + r.other_wage * u64::from(company.premium_bps) / 10_000;
        assert_eq!(
            company.wage,
            expected.min(1_000_000.max(r.other_wage)),
            "{at}"
        );
    }
    let highest = food.wage.max(raw.wage);
    assert!((r.other_wage..=highest).contains(&r.average_wage), "{at}");
}

/// Şirketlerin kaydı toplumun kaydıyla aynı mı?
fn check_society(report: &MonthReport, new: &World, region: Region, at: &str) {
    let i = region.index();
    let (food, raw, r) = (&report.food[i], &report.raw[i], &report.regions[i]);
    let society = &report.society;
    let supplied = society.wellbeing[i].needs[Need::Food as usize].supplied;
    assert_eq!(supplied, food.opening_stock, "{at}: toplumun gıdası");
    assert_eq!(food.sold, food.demand.min(food.opening_stock), "{at}");
    let general = new.society().labor(region).employed_in(Job::General)
        + society.away[i].incoming[Job::General as usize];
    assert_eq!(
        food.staff + raw.staff + r.other_staff,
        general,
        "{at}: işçi"
    );
    assert!(r.other_staff <= r.other_posts, "{at}");
    assert_eq!(
        society.labor[i].posts[Job::General as usize],
        food.jobs + raw.jobs + r.other_posts,
        "{at}"
    );

    // Gıda harcaması, buna yeten parayı aşmaz (gelen işçiler dahil).
    let money: u128 = (society.income[i].groups.iter())
        .map(|g| u128::from(g.income).min(u128::from(g.people) * u128::from(r.essentials)))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let limit = (money + u128::from(incoming) * u128::from(r.essentials)) * u128::from(food.price);
    assert!(
        u128::from(food.sales) * u128::from(r.essentials) <= limit,
        "{at}"
    );
}
