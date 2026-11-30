//! Testlerin ortak yardımcıları.
#![allow(dead_code, clippy::many_single_char_names)]

use moneywar_companies::{FoodReport, FoodRules, History, Simulation};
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
pub fn food(h: &History, month: usize, region: Region) -> &FoodReport {
    &h.reports()[month - 1].food[region.index()]
}

/// Ay başı stokunun gıda ihtiyacını karşılama oranı.
pub fn coverage(r: &FoodReport) -> u64 {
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
            let r = food(h, month, region);
            assert_eq!(r.injection, 0, "{name}, ay {month} {}", region.name());
        }
    }
}

/// Bütün hesapları, kodun kendi kontrolünden bağımsız olarak yeniden kurar.
pub fn check_books(h: &History) {
    for (m, report) in h.reports().iter().enumerate() {
        let (old, new) = (&h.worlds()[m], &h.worlds()[m + 1]);
        for region in Region::ALL {
            let i = region.index();
            let (a, b, r) = (old.company(region), new.company(region), &report.food[i]);
            let at = format!("ay {} {}", m + 1, region.name());
            assert_eq!(a.stock, r.opening_stock, "{at}");
            assert_eq!(a.stock + r.produced, r.sold + b.stock, "{at}: gıda");
            assert_eq!(
                a.cash + r.sales + r.injection,
                r.wages + r.inputs + r.construction + r.payout + b.cash,
                "{at}: kasa"
            );
            assert_eq!(r.sales, r.sold * r.price, "{at}");
            assert_eq!(r.sold, r.demand.min(r.opening_stock), "{at}");
            assert!(r.demand <= r.needed, "{at}");
            let stock = (i128::from(b.stock) - i128::from(a.stock)) * i128::from(r.stock_value);
            let profit = i128::from(r.sales) - i128::from(r.wages) - i128::from(r.inputs) + stock;
            assert_eq!(i128::from(r.profit), profit, "{at}: kâr");
            let worth = |c: &moneywar_companies::Company| {
                let built = c.project.map_or(0, |p| p.places);
                i128::from(c.cash)
                    + i128::from(c.stock) * i128::from(r.stock_value)
                    + i128::from(c.capacity + built) * i128::from(r.place_value)
            };
            assert_eq!(
                worth(b) - worth(a),
                profit - i128::from(r.payout) + i128::from(r.injection)
                    - i128::from(r.closed_places * r.place_value),
                "{at}: net değer"
            );
            assert!(r.jobs <= a.capacity, "{at}");
            check_pay(a, b, r, &at);
            // Girdi ancak gelecek ayın maaşı ayrıldıktan sonra alınır.
            let before_inputs = a.cash + r.injection + r.sales - r.wages;
            assert!(
                r.inputs == 0 || before_inputs - r.inputs >= r.jobs * r.wage,
                "{at}: gelecek ayın maaşı"
            );
            check_society(b, r, report, new, region, &at);
        }
    }
}

/// Ödenen ortalama maaş ile işverenlerin borcu arasındaki fark hesapta kalır.
fn check_pay(
    a: &moneywar_companies::Company,
    b: &moneywar_companies::Company,
    r: &FoodReport,
    at: &str,
) {
    let money = |count: u64, wage: u64| i128::from(count) * i128::from(wage);
    let paid = money(r.staff + r.other_staff, r.average_wage);
    let due = money(r.staff, r.wage) + money(r.other_staff, r.other_wage);
    let change = i128::from(b.pay_balance) - i128::from(a.pay_balance);
    assert_eq!(paid - due, change, "{at}: maaş hesabı");
    assert_eq!(r.wages, r.staff * r.wage, "{at}: şirketin maaşları");
    let expected = r.other_wage + r.other_wage * u64::from(r.premium_bps) / 10_000;
    assert_eq!(r.wage, expected.min(1_000_000.max(r.other_wage)), "{at}");
    assert!((r.other_wage..=r.wage).contains(&r.average_wage), "{at}");
    assert!(r.moved <= r.staff, "{at}: geçenler");
}

/// Şirketin kaydı toplumun kaydıyla aynı mı?
fn check_society(
    b: &moneywar_companies::Company,
    r: &FoodReport,
    report: &moneywar_companies::MonthReport,
    new: &moneywar_companies::World,
    region: Region,
    at: &str,
) {
    let i = region.index();
    let society = &report.society;
    let supplied = society.wellbeing[i].needs[Need::Food as usize].supplied;
    assert_eq!(supplied, r.opening_stock, "{at}: toplumun gıdası");
    let general = new.society().labor(region).employed_in(Job::General)
        + society.away[i].incoming[Job::General as usize];
    assert_eq!(b.staff + r.other_staff, general, "{at}: işçi");
    assert!(b.staff <= b.jobs, "{at}");
    assert!(r.other_staff <= r.other_posts, "{at}");
    assert_eq!(
        society.labor[i].posts[Job::General as usize],
        r.jobs + r.other_posts,
        "{at}"
    );
    assert_eq!(r.wages, b.staff * r.wage, "{at}");

    // Gıda harcaması, buna yeten parayı aşmaz (gelen işçiler dahil).
    let money: u128 = (society.income[i].groups.iter())
        .map(|g| u128::from(g.income).min(u128::from(g.people) * u128::from(r.essentials)))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let limit = (money + u128::from(incoming) * u128::from(r.essentials)) * u128::from(r.price);
    assert!(
        u128::from(r.sales) * u128::from(r.essentials) <= limit,
        "{at}"
    );
}
