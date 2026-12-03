//! Ekonominin uzun süreli güvenceleri: `tests/economy.rs` ve `tests/facility.rs`
//! aynı kontrolleri farklı kurallarla çalıştırır. Sınırlar ölçümden önce
//! `docs/company-plan.md` dosyasına yazıldı.

use moneywar_companies::{CompanyReport, CompanyRules, History, Simulation};
use moneywar_society::{Region, Scenario};

use super::{SETTLED, STEPS, food, raw};

pub fn each_settled(h: &History, check: impl Fn(usize, Region)) {
    for month in SETTLED..=h.reports().len() {
        for region in Region::ALL {
            check(month, region);
        }
    }
}

/// Gıda ya da ham madde şirketinin bir ayı.
pub type Pick = fn(&History, usize, Region) -> &CompanyReport;
pub const COMPANIES: [(&str, Pick); 2] = [("gıda", food), ("ham madde", raw)];

/// İş açmadan kapatmaya (ya da tersine) kaç kez dönüldü?
pub fn reversals(h: &History, region: Region, pick: Pick) -> usize {
    let changes: Vec<bool> = (SETTLED..=h.reports().len())
        .map(|m| pick(h, m, region))
        .filter(|r| r.jobs != r.jobs_before)
        .map(|r| r.jobs > r.jobs_before)
        .collect();
    changes.windows(2).filter(|w| w[0] != w[1]).count()
}

/// Stokun talebe oranındaki en büyük fark, baz puan.
pub fn stock_range(
    h: &History,
    months: std::ops::RangeInclusive<usize>,
    region: Region,
    pick: Pick,
) -> u64 {
    let ratios = months.map(|m| {
        let r = pick(h, m, region);
        r.opening_stock * 10_000 / r.demand.max(1)
    });
    let (low, high) = ratios.fold((u64::MAX, 0), |(l, h), x| (l.min(x), h.max(x)));
    high - low
}

pub fn check_calm(name: &str, h: &History) {
    for (company, pick) in COMPANIES {
        for region in Region::ALL {
            let turns = reversals(h, region, pick);
            let at = format!("{name} {company} {}", region.name());
            assert!(turns <= 20, "{at}: {turns} dönüş");
        }
    }
    check_waves(name, h);
}

pub fn check_waves(name: &str, h: &History) {
    for (company, pick) in COMPANIES {
        for region in Region::ALL {
            let early = stock_range(h, 61..=180, region, pick);
            let late = stock_range(h, STEPS as usize - 119..=STEPS as usize, region, pick);
            assert!(
                late <= early + 1_000,
                "{name} {company} {}: {early} → {late}",
                region.name()
            );
        }
    }
}

/// Şirketsiz oyunda iş sayısı senaryodan sabit gelir; şirketli oyunda işler
/// nüfusu izler. Bu yüzden şirketler bir bölgenin göç yönünü güçlendirir:
/// küçülen daha çok küçülür, büyüyen daha çok büyür. Yön aynı kaldıkça ve
/// değişim şirketsiz oyundakinin en çok 1,25 katı oldukça bu kusur sayılmaz.
pub fn follows_trend(first: u64, with: u64, without: u64) -> bool {
    let same_way = (with >= first) == (without >= first);
    same_way && with.abs_diff(first) * 100 <= without.abs_diff(first) * TREND_PERCENT
}

/// Bölgenin kendi nüfus değişimi şirketlerle en çok bu kadar büyüyebilir.
pub const TREND_PERCENT: u64 = 125;

/// Nüfus, işsizlik ve refah, gıdanın dışarıdan geldiği (şirketsiz) oyundan
/// kötü değil.
pub fn check_society(name: &str, scenario: &Scenario, rules: &CompanyRules) {
    let simulation = Simulation::new(scenario, rules).unwrap();
    let with = simulation.run(STEPS).unwrap();
    let without = simulation.control(STEPS).unwrap();
    let (a, b) = (with.last().society(), without.last());
    let start = with.worlds()[0].society();
    let all = |s: &moneywar_society::State| -> u64 {
        Region::ALL.iter().map(|r| s.region(*r).total()).sum()
    };
    let (x, y) = (all(a), all(b));
    assert!(x.abs_diff(y) * 200 <= y, "{name}: ülke nüfusu {x} {y}");
    for region in Region::ALL {
        let at = format!("{name} {}", region.name());
        let (x, y) = (a.region(region).total(), b.region(region).total());
        let first = start.region(region).total();
        assert!(
            x.abs_diff(y) * 100 <= y * 2 || follows_trend(first, x, y),
            "{at}: nüfus {x} {y} (baş {first})"
        );
        let rate = |s: &moneywar_society::State| s.labor(region).unemployment_bps();
        let (x, y) = (rate(a), rate(b));
        assert!(x <= y + 300, "{at}: işsizlik {x} {y}");
        let (x, y) = (a.wellbeing(region), b.wellbeing(region));
        assert!(x + 300 >= y, "{at}: refah {x} {y}");
    }
}

/// Yerleşmeden sonra fiyat maliyetin %102,5–115'i arasında kalır ve ayda en
/// çok %2 değişir.
pub fn check_prices(name: &str, h: &History) {
    each_settled(h, |month, region| {
        let r = food(h, month, region);
        let at = format!("{name}, ay {month} {}", region.name());
        let (price, cost) = (r.price * 10_000, r.unit_cost);
        assert!(price >= cost * 10_250, "{at}: {} {cost}", r.price);
        assert!(price <= cost * 11_500, "{at}: {} {cost}", r.price);
        let change = r.next_price.abs_diff(r.price);
        assert!(change * 100 <= r.price * 2, "{at}: {change}");
    });
}
