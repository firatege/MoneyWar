//! Ülke senaryosu (`scenarios/country.json`): tam mal ağacı, bölgeye göre
//! kaynaklar, beş dış pazar. Gönderilen oyunun uzun süreli güvenceleri
//! (`common/guarantees.rs` ve `common::check_*`) aynı sınırlarla bu senaryoda da
//! çalışır; hiçbir sınır gevşetilmedi. "Ham madde" burada tahıl tarlasıdır
//! (tür 1), gıda tesisi tür 0. Defter denetimi (`check_books`) iki tesisli
//! gönderilen oyuna özgü olduğu için burada yok; kodun aylık hesap kontrolleri her
//! ay çalışır.
//!
//! **Tutmayan güvence** (test olarak eklenmedi, gevşetilmedi; ayrıntı
//! `docs/goods-chains-plan.md` §4.7 ve s13):
//!
//! - `check_society` (işsizlik en çok +300 bps, nüfus): `together` Doğu nüfusu
//!   5.226 / şirketsiz 5.473 (baş 6.000; değişim 1,25 katı aşıyor). `baseline`
//!   Doğu işsizliği 966 / 746 ile artık geçiyor. s13'ten önce: işsizlik 1.120,
//!   nüfus 5.135 (Doğu'nun %30 verimli petrol kuyusu her oyunda kapanıyordu).
//!
//! `check_never_stopped` s13'te Doğu'dan petrol kaldırılınca geçti
//! (`no_facility_stops`). Gönderilen kurallarda pazar fiyatı açık (2026-12-06);
//! maliyet-artı fiyatın güvenceleri `cost_plus()` kopyasıyla, pazar fiyatınınkiler
//! `with_market()` ile koşar.

mod common;

use std::collections::BTreeMap;

use common::guarantees::{check_calm, check_prices};
use common::{SETTLED, STEPS, check_never_stopped, coverage, is_stopped, play, scenario};
use moneywar_companies::{
    CompanyRules, Direction, History, Kind, MarketPriceRules, MonthReport, PriceReport, Simulation,
    WageResponseRules,
};
use moneywar_society::Region;

const SCENARIOS: [&str; 2] = ["baseline", "together"];

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../scenarios/country.json")).unwrap()
}

/// Ülke kuralları, maliyet-artı fiyatla (pazar fiyatı ve ücret tepkisi yok): eski
/// fiyat güvencesi bununla koşar.
fn cost_plus() -> CompanyRules {
    CompanyRules {
        market_price: None,
        wage_response: None,
        ..country()
    }
}

/// Ülke kuralları, pazar fiyatıyla (gönderilen kurallarda yoksa Victoria 3 bandı,
/// ayda %25 yaklaşma) ve ücret tepkisiyle (yoksa eşik %90, adım %2).
fn with_market() -> CompanyRules {
    let rules = country();
    CompanyRules {
        market_price: rules.market_price.or(Some(MarketPriceRules {
            price_follow_bps: 2_500,
            market_low_bps: 2_500,
            market_high_bps: 17_500,
        })),
        wage_response: rules.wage_response.or(Some(WageResponseRules {
            raise_fill_bps: 9_000,
            step_bps: 200,
        })),
        ..rules
    }
}

/// Kaynak tablosu (`docs/goods-chains-plan.md` §4.7): kaynağı olmayan bölgede
/// türün tesisi kapalı başlar; dış pazarlar ve gümrük yüklüdür.
#[test]
fn the_country_starts_with_its_resource_table() {
    let rules = country();
    assert_eq!(rules.foreign.as_ref().map(|f| f.markets.len()), Some(5));
    let world = Simulation::new(&scenario("baseline"), &rules)
        .unwrap()
        .start();
    // Kömür, demir, petrol, pamuk, orman ve meyve: bulunduğu bölgeler.
    let present: [(usize, &[Region]); 6] = [
        (4, &[Region::Karadeniz]),
        (5, &[Region::IcAnadolu, Region::DoguAnadolu]),
        (6, &[Region::GuneydoguAnadolu]),
        (
            14,
            &[Region::Ege, Region::Akdeniz, Region::GuneydoguAnadolu],
        ),
        (
            17,
            &[
                Region::Marmara,
                Region::Ege,
                Region::Akdeniz,
                Region::Karadeniz,
            ],
        ),
        (2, &[Region::Ege, Region::Akdeniz, Region::Karadeniz]),
    ];
    for (kind, regions) in present {
        for region in Region::ALL {
            let open = world.facilities(region)[kind].company.capacity > 0;
            assert_eq!(
                open,
                regions.contains(&region),
                "tür {kind} {}",
                region.name()
            );
        }
    }
}

/// `common::check_stock` ile aynı sınır (ay başı gıda stoğu ihtiyacın en az
/// %95'i); orada bölgenin tek pazarı gıdadır, burada beş hane malından biridir.
fn check_food_stock(name: &str, h: &History, from: usize) {
    for month in from..=h.reports().len() {
        for (i, region) in h.reports()[month - 1].regions.iter().enumerate() {
            let food = (region.markets.iter().find(|m| m.good == Kind::FOOD)).expect("gıda pazarı");
            let c = coverage(food);
            assert!(
                c >= 9_500,
                "{name}, ay {month} {}: stok {c}",
                Region::ALL[i].name()
            );
        }
    }
}

#[test]
fn food_stays_available() {
    for name in SCENARIOS {
        check_food_stock(name, &play(&scenario(name), &country(), STEPS), SETTLED);
    }
}

/// Maliyet-artı fiyat kuralının güvencesi (gıda fiyatı maliyetin %102,5–115'i,
/// ayda en çok %2); pazar fiyatı kuralında anlamı yoktur, eski kuralla koşar.
#[test]
fn prices_stay_near_cost_and_move_slowly() {
    for name in SCENARIOS {
        check_prices(name, &play(&scenario(name), &cost_plus(), STEPS));
    }
}

/// Pazar fiyatının güvencesi: yerleşmeden sonra her pazarın gelecek fiyatı
/// bazın bandındadır (%25–175) ve hedefe her ay farkın en çok `price_follow_bps`'i
/// kadar yaklaşır (bant kırpması hariç); gıdanın fiyatı ayda en çok %5 oynar
/// (yerleşmeden sonra).
#[test]
fn market_prices_stay_in_their_band_and_move_slowly() {
    let rules = with_market();
    let market = rules.market_price.unwrap();
    for name in SCENARIOS {
        let h = play(&scenario(name), &rules, STEPS);
        for (m, report) in h.reports().iter().enumerate().skip(SETTLED) {
            assert!(!report.prices.is_empty(), "{name}, ay {}: pazar yok", m + 1);
            for p in &report.prices {
                let at = format!(
                    "{name}, ay {} bölge {} mal {}",
                    m + 1,
                    p.region,
                    p.good.index()
                );
                check_market(&at, p, market);
            }
        }
    }
}

fn check_market(at: &str, p: &PriceReport, market: MarketPriceRules) {
    let low = (p.base * u64::from(market.market_low_bps) / 10_000).max(1);
    let high = (p.base * u64::from(market.market_high_bps) / 10_000).max(1);
    assert!((low..=high).contains(&p.next_price), "{at}: {p:?}");
    let step = p.next_price.abs_diff(p.price);
    let gap = p.target.abs_diff(p.price);
    let follow = (gap * u64::from(market.price_follow_bps)).div_ceil(10_000);
    let is_clipped = p.next_price == low || p.next_price == high;
    assert!(step <= follow.max(1) || is_clipped, "{at}: {p:?}");
    if p.good == Kind::FOOD && !p.closed {
        assert!(step * 100 <= p.price * 5, "{at}: gıda {step} / {}", p.price);
    }
}

#[test]
fn staffing_is_calm_and_waves_do_not_grow() {
    for name in SCENARIOS {
        check_calm(name, &play(&scenario(name), &country(), STEPS));
    }
}

/// Maliyet-artı fiyatın güvencesi: durmuş tesis yok (s13: Doğu'da petrol yok;
/// eskiden %30 verimli kuyu her oyunda duruyordu). Pazar fiyatında yenilen tesis
/// durabilir; onun güvencesi `market_price_stops_only_beaten_plants`.
#[test]
fn no_facility_stops() {
    for name in SCENARIOS {
        check_never_stopped(name, &play(&scenario(name), &cost_plus(), STEPS));
    }
}

/// Pazar fiyatının güvencesi (sahibin kararı 2026-12-06: batma normal, geçiş
/// kabul): (a) yerleşmeden sonra hiçbir bölge-ayda gıda ve ısınma stoğu ihtiyacın
/// %95'inin, sepet malının satışı talebin %95'inin altına düşmez; (b) duran (iş
/// yeri kaybeden) ya da kapanan her tesisin birim maliyeti (son 12 ayın son
/// sıfır olmayanı) aynı malın son 12 ayda bölgeye gelen en ucuz varış fiyatının
/// (başka bölgeden fiyat + taşıma; yurt dışından fiyat + deniz + iç taşıma +
/// gümrük) üstündedir, yani tesis yenilmiştir; (c) girdi eksiği yalnız
/// `SHORTFALL_MONTHS`. aya kadar olur.
#[test]
fn market_price_stops_only_beaten_plants() {
    let rules = with_market();
    let mut closures = 0;
    for name in SCENARIOS {
        let h = play(&scenario(name), &rules, STEPS);
        check_basket(name, &h);
        closures += check_only_beaten_stop(name, &h);
        check_shortfall_ends(name, &h);
    }
    assert!(closures > 0, "hiç kapanış yok; test bir şey denetlemiyor");
}

/// Pazar fiyatında girdi eksiğinin görüldüğü son ay (ölçüm: 50 oyun × 500 ay,
/// eksik yalnız tomruk → kereste, 72. aydan sonra yok).
const SHORTFALL_MONTHS: usize = 72;

fn check_basket(name: &str, h: &History) {
    for (m, report) in h.reports().iter().enumerate().skip(SETTLED) {
        for (i, region) in report.regions.iter().enumerate() {
            for market in &region.markets {
                let at = format!("{name}, ay {} {}", m + 1, Region::ALL[i].name());
                if market.needed > 0 {
                    assert!(coverage(market) >= 9_500, "{at}: {market:?}");
                } else if market.demand > 0 {
                    assert!(
                        market.sold * 10_000 >= market.demand * 9_500,
                        "{at}: {market:?}"
                    );
                }
            }
        }
    }
}

/// (bölge, mal) → bu ay gelen malın en ucuz varış fiyatı (gelmediyse yok).
fn landed(report: &MonthReport) -> BTreeMap<(usize, usize), u64> {
    let mut best = BTreeMap::new();
    let mut put = |region: Region, good: Kind, price: u64| {
        let at = best.entry((region.index(), good.index())).or_insert(price);
        *at = (*at).min(price);
    };
    for r in report.routes.iter().filter(|r| r.units > 0) {
        put(r.to, r.good, r.price + r.freight);
    }
    let imports = (report.foreign.iter().flat_map(|f| &f.routes))
        .filter(|r| r.direction == Direction::Import && r.units > 0);
    for r in imports {
        put(
            r.region,
            r.good,
            r.price + r.sea_freight + r.inland_freight + r.tariff,
        );
    }
    best
}

/// Denetlenen kapanışların sayısı döner.
fn check_only_beaten_stop(name: &str, h: &History) -> usize {
    let arrivals: Vec<_> = h.reports().iter().map(landed).collect();
    let mut closures = 0;
    for month in 1..=h.reports().len() {
        let window = month.saturating_sub(12)..month;
        for region in Region::ALL {
            for f in &h.reports()[month - 1].facilities[region.index()] {
                let capacity = |w: usize| {
                    h.worlds()[w]
                        .facility(region, f.kind)
                        .map(|p| p.company.capacity)
                };
                let closes = capacity(month - 1) > Some(0) && capacity(month) == Some(0);
                let stops = is_stopped(&f.company) && f.company.closed_places > 0;
                if !closes && !stops {
                    continue;
                }
                let at = format!("{name}, ay {month} {} {:?}", region.name(), f.kind);
                let cost = (h.reports()[window.clone()].iter().rev())
                    .map(|r| {
                        r.facilities[region.index()]
                            .iter()
                            .find(|x| x.kind == f.kind)
                    })
                    .find_map(|x| x.map(|x| x.company.unit_cost).filter(|c| *c > 0))
                    .expect(&at);
                let cheapest = (arrivals[window.clone()].iter())
                    .filter_map(|a| a.get(&(region.index(), f.kind.index())).copied())
                    .min()
                    .unwrap_or_else(|| panic!("{at}: mal gelmedi, maliyet {cost}"));
                assert!(
                    cost > cheapest,
                    "{at}: maliyet {cost}, en ucuz gelen {cheapest}"
                );
                closures += usize::from(closes);
            }
        }
    }
    closures
}

fn check_shortfall_ends(name: &str, h: &History) {
    for (m, report) in h.reports().iter().enumerate().skip(SHORTFALL_MONTHS) {
        for (i, plants) in report.facilities.iter().enumerate() {
            for f in plants {
                let missing: u64 = f.materials.iter().map(|x| x.missing).sum();
                let at = format!(
                    "{name}, ay {} {} {:?}",
                    m + 1,
                    Region::ALL[i].name(),
                    f.kind
                );
                assert_eq!(missing, 0, "{at}: girdi eksiği");
            }
        }
    }
}
