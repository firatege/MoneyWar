//! Aynı bölgede birden çok gıda tesisi. Sınırlar ölçümden önce
//! `docs/company-rivals-plan.md` dosyasına yazıldı (45–48).

mod common;

use common::{
    SETTLED, STEPS, check_books, closed, coverage, equal, market, new_money, plants, play,
    scenario, with_plants,
};
use moneywar_companies::{FoodRules, History};
use moneywar_society::{Event, Region, Scenario, Supply};

const LONG: u32 = 1_200;
const HALF: (u32, u32, u32) = (5_000, 5_000, 10_000);
/// Dış girdisi kalıcı olarak %5 ucuz.
const CHEAP: (u32, u32, u32) = (5_000, 5_000, 9_500);
const SCENARIOS: [&str; 10] = [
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

fn one() -> FoodRules {
    with_plants(equal(), &[(10_000, 10_000, 10_000)])
}

fn two() -> FoodRules {
    with_plants(equal(), &[HALF, HALF])
}

/// Tesisin müşteri payı, on binde.
fn customers(h: &History, month: usize, region: Region, plant: usize) -> u64 {
    let plants = plants(h, month, region);
    let all: u64 = plants.iter().map(|r| r.points).sum();
    u64::try_from(u128::from(plants[plant].points) * 10_000 / u128::from(all)).unwrap()
}

/// 45. sınırın eki: fiyat hesabındaki fark aylık ödemenin en çok %5'idir.
fn check_price_balance(name: &str, h: &History) {
    for month in 1..=h.reports().len() {
        for region in Region::ALL {
            let r = market(h, month, region);
            let at = format!("{name}, ay {month} {}: {}", region.name(), r.balance);
            assert!(r.balance.unsigned_abs() * 20 <= r.paid, "{at}");
        }
    }
}

/// 45. sınır.
#[test]
fn equal_plants_stay_identical_for_a_hundred_years() {
    for name in ["baseline", "together", "aging"] {
        let h = play(&scenario(name), &two(), LONG);
        check_books(&h);
        check_price_balance(name, &h);
        for (month, world) in h.worlds().iter().enumerate() {
            for region in Region::ALL {
                let plants = world.plants(region);
                assert_eq!(plants[0], plants[1], "{name}, ay {month} {}", region.name());
            }
        }
    }
}

/// 45. sınır: tesislerin listedeki yeri hiçbir şeyi değiştirmez.
#[test]
fn plant_order_does_not_change_the_game() {
    let list = [CHEAP, HALF, (2_500, 0, 10_000)];
    let reversed: Vec<_> = list.iter().rev().copied().collect();
    for name in ["together", "aging"] {
        let [a, b] = [&list[..], &reversed]
            .map(|list| play(&scenario(name), &with_plants(equal(), list), STEPS));
        check_books(&a);
        for (x, y) in a.worlds().iter().zip(b.worlds()) {
            assert_eq!(x.society(), y.society(), "{name}");
            for region in Region::ALL {
                assert!(x.plants(region).iter().eq(y.plants(region).iter().rev()));
                assert_eq!(x.raw_company(region), y.raw_company(region));
                let shops = [x, y].map(|w| (w.shop(region), w.price_balance(region)));
                assert_eq!(shops[0], shops[1]);
            }
        }
        for (x, y) in a.reports().iter().zip(b.reports()) {
            assert_eq!((&x.raw, &x.regions), (&y.raw, &y.regions), "{name}");
            for (x, y) in x.plants.iter().zip(&y.plants) {
                assert!(x.iter().eq(y.iter().rev()), "{name}");
            }
        }
    }
}

/// 46. sınır.
#[test]
fn a_cheaper_plant_wins_customers_slowly_but_not_all() {
    for name in ["baseline", "together"] {
        let h = play(
            &scenario(name),
            &with_plants(equal(), &[CHEAP, HALF]),
            STEPS,
        );
        check_books(&h);
        check_price_balance(name, &h);
        for region in Region::ALL {
            let share = |month| customers(&h, month, region, 0);
            let at = format!("{name} {}", region.name());
            assert!(
                share(60) > 5_000 && share(60) < 8_000,
                "{at}: {}",
                share(60)
            );
            for month in 2..=STEPS as usize {
                let change = share(month).abs_diff(share(month - 1));
                assert!(change <= 300, "{at}, ay {month}: {change}");
            }
        }
    }
}

/// 46. sınır: müşterisi olmayan küçük tesis büyür ama elindekinden fazlasını satamaz.
#[test]
fn a_small_new_plant_wins_customers_within_its_capacity() {
    let rules = with_plants(equal(), &[HALF, HALF, (2_500, 0, 10_000)]);
    let per_place = rules.output_per_worker;
    for name in ["baseline", "together"] {
        let h = play(&scenario(name), &rules, STEPS);
        check_books(&h);
        for region in Region::ALL {
            let at = format!("{name} {}", region.name());
            assert_eq!(h.first().plants(region)[2].points, 0, "{at}");
            assert!(customers(&h, 24, region, 2) > 0, "{at}");
            let sold: u64 = (1..=24)
                .map(|m| plants(&h, m, region)[2].company.sold)
                .sum();
            assert!(sold > 0, "{at}");
            // Baştan beri satılan, ilk stok ile ay başı kapasitelerinin toplamını aşamaz.
            let mut most = h.first().plants(region)[2].company.stock;
            let mut sold = 0;
            for month in 1..=STEPS as usize {
                sold += plants(&h, month, region)[2].company.sold;
                assert!(sold <= most, "{at}, ay {month}: {sold} {most}");
                most += h.worlds()[month - 1].plants(region)[2].company.capacity * per_place;
            }
        }
    }
}

/// D2a: küçük tesis yarı pazarı bedavaya alamaz; pahalı tesis de yok olmaz.
#[test]
fn size_matters_but_no_plant_takes_the_whole_market() {
    let uneven = with_plants(equal(), &[(7_000, 7_000, 10_000), (3_000, 3_000, 10_000)]);
    let h = play(&scenario("baseline"), &uneven, 120);
    check_books(&h);
    for region in Region::ALL {
        let small = customers(&h, 120, region, 1);
        assert!(
            (3_000..=4_500).contains(&small),
            "{}: {small}",
            region.name()
        );
    }
    let dear = with_plants(equal(), &[(5_000, 5_000, 9_000), (5_000, 5_000, 11_000)]);
    for name in ["baseline", "growing"] {
        let h = play(&scenario(name), &dear, 500);
        check_books(&h);
        for region in Region::ALL {
            let share = customers(&h, 500, region, 1);
            assert!(
                (3_000..=4_000).contains(&share),
                "{name} {}: {share}",
                region.name()
            );
            let losses = (1..=500).filter(|m| plants(&h, *m, region)[1].company.profit < 0);
            assert_eq!(losses.count(), 0, "{name} {}", region.name());
        }
    }
}

fn unmet(h: &History) -> u64 {
    let markets = h.reports().iter().flat_map(|r| &r.regions);
    markets.map(|r| r.market.demand - r.market.sold).sum()
}

fn crisis(name: &str, region: Region, end: u32) -> Scenario {
    let mut event = Event::new("hasat yok", Some(region), 61, end);
    event.supplies_bps[Supply::Food as usize] = 0;
    let mut s = scenario(name);
    s.events.push(event);
    s
}

/// Sınır 47: 43. sınırdaki 42 kriz iki tesisle de geçer. Ticaretsiz oyunlardan
/// iyisi ölçüdür; kötüleşen bir karşılaştırma sınırı geçirmez.
#[test]
fn two_plants_do_not_worsen_a_crisis() {
    let without_trade = |rules: FoodRules| FoodRules {
        trade: closed().trade,
        ..rules
    };
    let (mut two_total, mut one_total, mut closed_total) = (0, 0, 0);
    let mut worse = Vec::new();
    for name in ["baseline", "together"] {
        for region in Region::ALL {
            for months in [6, 12, 24] {
                let end = 60 + months;
                let s = crisis(name, region, end);
                let h = play(&s, &two(), STEPS);
                let missing = |rules| unmet(&play(&s, &rules, STEPS));
                let (open, single) = (unmet(&h), missing(one()));
                let closed = missing(without_trade(one())).min(missing(without_trade(two())));
                let need = market(&h, 61, region).needed;
                if open > closed + need / 2 {
                    worse.push((name, region.name(), months, closed, open));
                }
                let late = (end as usize + 36..=STEPS as usize)
                    .flat_map(|m| Region::ALL.map(|r| (m, r)))
                    .any(|(m, r)| new_money(&h, m, r) > 0);
                assert!(!late, "{name} {} {months}: geç devir", region.name());
                two_total += open;
                one_total += single;
                closed_total += closed;
            }
        }
    }
    assert!(worse.is_empty(), "{worse:#?}");
    assert!(two_total < closed_total, "{two_total} {closed_total}");
    assert!(
        two_total * 100 <= one_total * 105,
        "{two_total} {one_total}"
    );
}

/// 24. aydan sonraki en düşük stok, ihtiyaca göre; on binde.
fn lowest_stock(h: &History) -> u64 {
    (SETTLED..=h.reports().len())
        .flat_map(|m| Region::ALL.map(|r| coverage(market(h, m, r))))
        .min()
        .unwrap()
}

/// Sınır 48: pazarın her ayarı tek başına yarıya iner ve iki katına çıkar.
/// Eşit tesislerde bu ayarlar sonucu değiştirmez; bu yüzden stok, girdisi ucuz
/// tesisle de denetlenir. Stok bitince geçiş `world.rs`'teki durma testindedir.
#[test]
fn the_market_does_not_depend_on_exact_numbers() {
    type Change = fn(&mut FoodRules, u32);
    let changes: [(&str, Change, [u32; 2]); 3] = [
        ("seçim", |r, v| r.market.choose_bps = v, [100, 400]),
        ("fiyat kuvveti", |r, v| r.market.price_power = v, [4, 16]),
        ("stok bitince", |r, v| r.market.short_bps = v, [500, 2_000]),
    ];
    let base = SCENARIOS.map(|name| lowest_stock(&play(&scenario(name), &one(), STEPS)));
    let mut failed = Vec::new();
    for (label, change, values) in changes {
        for value in values {
            let mut same = two();
            change(&mut same, value);
            let mut uneven = with_plants(equal(), &[CHEAP, HALF]);
            change(&mut uneven, value);
            for (name, base) in SCENARIOS.iter().zip(base) {
                for rules in [&same, &uneven] {
                    let h = play(&scenario(name), rules, STEPS);
                    check_books(&h);
                    let low = lowest_stock(&h);
                    if low + 500 < base {
                        failed.push(format!("{label} {value} {name}: stok {base} → {low}"));
                    }
                }
            }
            let h = play(&scenario("baseline"), &uneven, STEPS);
            check_books(&h);
            for region in Region::ALL {
                let share = customers(&h, 60, region, 0);
                if share <= 5_000 {
                    failed.push(format!("{label} {value} {}: pay {share}", region.name()));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
