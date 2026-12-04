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
use moneywar_companies::{CompanyRules, History, Kind, Simulation};
use moneywar_society::Region;

const SCENARIOS: [&str; 2] = ["baseline", "together"];

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../scenarios/country.json")).unwrap()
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

#[test]
fn prices_stay_near_cost_and_move_slowly() {
    for name in SCENARIOS {
        check_prices(name, &play(&scenario(name), &country(), STEPS));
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
