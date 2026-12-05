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
//! (`no_facility_stops`).

mod common;

use common::guarantees::{check_calm, check_prices};
use common::{SETTLED, STEPS, check_never_stopped, coverage, play, scenario};
use moneywar_companies::{
    CompanyRules, History, Kind, MarketPriceRules, PriceReport, Simulation, WageResponseRules,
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

/// Durmuş tesis yok (s13: Doğu'da petrol yok; eskiden %30 verimli kuyu her oyunda
/// duruyordu).
#[test]
fn no_facility_stops() {
    for name in SCENARIOS {
        check_never_stopped(name, &play(&scenario(name), &country(), STEPS));
    }
}
