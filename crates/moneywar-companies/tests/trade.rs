//! Bölgeler arası ham madde ticareti. Sınırlar ölçümden önce
//! `docs/company-plan.md` dosyasına yazıldı (33–42).

mod common;
use common::Shipped;

use common::{
    SETTLED, STEPS, check_books, check_no_takeover, check_stock, closed, coverage, equal, exported,
    facility, firm_less, food, freight, land, market, new_money, plants, play, raw, scenario,
    uneven, with_freight,
};
use moneywar_companies::{CompanyRules, FacilityRules, History, OrderRules, RouteKind, TradeRules};
use moneywar_society::{Event, Region, Scenario, Supply};

const START: u32 = 61;
const END: u32 = 72;
const LATE: usize = END as usize + 36;

fn trade_of(rules: &CompanyRules) -> TradeRules {
    rules.trade.clone().unwrap()
}

/// 12 ay sıfır hasat; `region` yoksa her bölgede.
fn no_harvest(region: Option<Region>) -> Scenario {
    let mut event = Event::new("hasat yok", region, START, END);
    event.supplies_bps[Supply::Food as usize] = 0;
    Scenario {
        events: vec![event],
        ..scenario("baseline")
    }
}

fn imported(h: &History, month: usize, region: Region) -> u64 {
    let plants = plants(h, month, region);
    plants.iter().map(|r| r.materials[0].imported).sum()
}

fn ordered(h: &History, month: usize, region: Region) -> u64 {
    let plants = plants(h, month, region);
    plants.iter().map(|r| r.materials[0].ordered).sum()
}

fn total_trade(h: &History, month: usize) -> u64 {
    Region::ALL.iter().map(|r| imported(h, month, *r)).sum()
}

fn exports(h: &History, region: Region) -> u64 {
    (1..=h.reports().len())
        .map(|m| exported(h, m, region))
        .sum()
}

/// Karşılanmayan ve istenen gıda.
fn unmet(h: &History, regions: &[Region]) -> (u64, u64) {
    let reports = (1..=h.reports().len()).flat_map(|m| regions.iter().map(move |r| (m, *r)));
    reports.fold((0, 0), |(missing, demand), (m, region)| {
        let r = market(h, m, region);
        (missing + r.demand - r.sold, demand + r.demand)
    })
}

/// 33. sınır: her gönderi, ay başındaki fiyat ve stoklara göre denetlenir.
fn check_routes(h: &History, rules: &CompanyRules) {
    let trade = trade_of(rules);
    for (m, report) in h.reports().iter().enumerate() {
        let old = &h.worlds()[m];
        for route in &report.routes {
            let (from, to) = (route.from, route.to);
            let at = format!("ay {} {} → {}", m + 1, from.name(), to.name());
            let landed = old.raw_plant(from).company.price + route.freight;
            assert_eq!(route.price, old.raw_plant(from).company.price, "{at}");
            let step = freight(rules);
            assert!(route.freight >= step, "{at}");
            assert_eq!(route.freight % step.max(1), 0, "{at}");
            let buyer = &report.facilities[to.index()][route.plant].company;
            let outside = (buyer.inputs)
                .checked_div(buyer.produced)
                .unwrap_or(facility(rules, "food_plant").outside_cost);
            match route.kind {
                RouteKind::Cheap => assert!(landed < old.raw_plant(to).company.price, "{at}"),
                RouteKind::Shortage => {
                    assert!(landed + outside <= buyer.price, "{at}");
                }
            }
            let ordered = ordered(h, m + 1, from);
            let kept = ordered + ordered * u64::from(trade.reserve_bps) / 10_000;
            let stock = old.raw_plant(from).company.stock;
            let sent = exported(h, m + 1, from);
            assert!(stock - sent >= kept, "{at}: {stock} {kept}");
        }
    }
}

#[test]
fn every_shipment_respects_price_stock_and_local_orders() {
    let mut kinds = [0, 0];
    for s in [scenario("together"), no_harvest(Some(Region::Ege))] {
        for rules in [equal(), uneven()] {
            let h = play(&s, &rules, STEPS);
            check_books(&h);
            check_routes(&h, &rules);
            for route in h.reports().iter().flat_map(|r| &r.routes) {
                kinds[usize::from(route.kind == RouteKind::Shortage)] += 1;
            }
        }
    }
    assert!(kinds.iter().all(|count| *count > 0), "{kinds:?}");
}

/// Kıtlıkta ödenen fiyattan gıdanın diğer girdisi çıkarılmıştır: varış fiyatı
/// gıda fiyatının altında olsa da zararına alım yapılmaz.
#[test]
fn a_shortage_is_not_filled_at_a_loss() {
    let dear = with_freight(equal(), 600);
    let h = play(&no_harvest(Some(Region::Ege)), &dear, STEPS);
    check_routes(&h, &dear);
    assert!((1..=END as usize).all(|m| total_trade(&h, m) == 0));
}

/// 34. sınır.
#[test]
fn equal_regions_do_not_trade() {
    let h = play(&scenario("baseline"), &equal(), STEPS);
    assert!((1..=STEPS as usize).all(|m| total_trade(&h, m) == 0));
}

/// 35. sınır.
#[test]
fn very_expensive_transport_gives_the_game_without_trade() {
    // Firmasız: firmaların seçimi komşu listesine bakar (komşu bölgede seviye).
    let uneven = || firm_less(uneven());
    for s in [scenario("together"), no_harvest(Some(Region::Ege))] {
        let expensive = with_freight(uneven(), 1_000_000);
        let without = CompanyRules {
            trade: None,
            ..uneven()
        };
        let (a, b) = (play(&s, &expensive, STEPS), play(&s, &without, STEPS));
        assert_eq!(a.worlds(), b.worlds());
    }
}

/// Net alışın yönü kaç kez değişti?
fn turns(h: &History, region: Region) -> usize {
    let directions: Vec<bool> = (SETTLED..=h.reports().len())
        .map(|m| (imported(h, m, region), exported(h, m, region)))
        .filter(|(bought, sold)| bought != sold)
        .map(|(bought, sold)| bought > sold)
        .collect();
    directions.windows(2).filter(|w| w[0] != w[1]).count()
}

/// 36. sınır.
#[test]
fn different_land_creates_calm_trade() {
    for name in ["baseline", "together"] {
        let h = play(&scenario(name), &uneven(), STEPS);
        check_books(&h);
        check_stock(name, &h, SETTLED);
        check_no_takeover(name, &h);
        let last = STEPS as usize;
        assert!(total_trade(&h, last) > 0, "{name}");
        for region in Region::ALL {
            let at = format!("{name} {}", region.name());
            let turns = turns(&h, region);
            assert!(turns <= 8, "{at}: {turns} dönüş");
            let shares: Vec<u64> = (last - 119..=last)
                .map(|m| {
                    let ordered = ordered(&h, m, region);
                    imported(&h, m, region) * 10_000 / ordered.max(1)
                })
                .collect();
            let range = shares.iter().max().unwrap() - shares.iter().min().unwrap();
            assert!(range <= 1_000, "{at}: {range}");
        }
    }
}

/// 37. sınır.
#[test]
fn trade_eases_a_regional_crisis_and_then_fades() {
    let s = no_harvest(Some(Region::Ege));
    let (with, without) = (play(&s, &equal(), STEPS), play(&s, &closed(), STEPS));
    check_books(&with);
    let missing = |h| unmet(h, &[Region::Ege]).0;
    let (a, b) = (missing(&with), missing(&without));
    assert!(b > 0 && a * 100 <= b * 80, "{a} {b}");
    for month in SETTLED..=STEPS as usize {
        for region in Region::ALL {
            let r = food(&with, month, region);
            let at = format!("ay {month} {}", region.name());
            assert!(
                region == Region::Ege || coverage(market(&with, month, region)) >= 9_500,
                "{at}"
            );
            if month >= LATE {
                let (price, cost) = (r.price * 10_000, r.unit_cost);
                assert!(price >= cost * 10_250 && price <= cost * 11_500, "{at}");
                assert_eq!(new_money(&with, month, region), 0, "{at}");
            }
        }
        let made: u64 = (Region::ALL.iter())
            .map(|r| raw(&with, month, *r).produced)
            .sum();
        let traded = total_trade(&with, month);
        assert!(
            month < LATE || traded * 100 <= made * 2,
            "ay {month}: {traded} {made}"
        );
    }
    check_stock("kriz", &with, LATE);
}

/// Yeni sahip kriz fiyatını sürdürmez; fiyat devralmadan sonraki ay düşer.
#[test]
fn a_new_owner_drops_the_crisis_price_next_month() {
    let h = play(&no_harvest(Some(Region::Ege)), &equal(), STEPS);
    let start = raw(&h, START as usize, Region::Ege).price;
    let month = (1..STEPS as usize)
        .find(|m| raw(&h, *m, Region::Ege).injection > 0)
        .expect("ham madde şirketi krizde el değiştirmeli");
    let price = |m| raw(&h, m, Region::Ege).price;
    assert!(price(month) > start * 2, "{start} {}", price(month));
    assert!(price(month + 1) * 10 <= start * 12, "{}", price(month + 1));
}

/// 43. sınır: hangi bölgede ve ne kadar sürerse sürsün, ticaret krizi ağırlaştırmaz.
#[test]
fn trade_does_not_worsen_a_crisis_in_any_region() {
    let (mut open_total, mut closed_total) = (0, 0);
    let mut worse = Vec::new();
    for name in ["baseline", "together"] {
        for region in Region::ALL {
            for months in [6, 12, 24] {
                let end = START + months - 1;
                let mut event = Event::new("hasat yok", Some(region), START, end);
                event.supplies_bps[Supply::Food as usize] = 0;
                let mut s = scenario(name);
                s.events.push(event);
                let h = play(&s, &equal(), STEPS);
                let open = unmet(&h, &Region::ALL).0;
                let closed = unmet(&play(&s, &closed(), STEPS), &Region::ALL).0;
                let need = market(&h, START as usize, region).needed;
                if open > closed + need / 2 {
                    worse.push((name, region.name(), months, closed, open));
                }
                let late = (end as usize + 36..=STEPS as usize)
                    .flat_map(|m| Region::ALL.map(|r| (m, r)))
                    .any(|(m, r)| new_money(&h, m, r) > 0);
                assert!(!late, "{name} {} {months}: geç devir", region.name());
                (open_total, closed_total) = (open_total + open, closed_total + closed);
            }
        }
    }
    assert!(worse.is_empty(), "{worse:#?}");
    assert!(open_total < closed_total, "{open_total} {closed_total}");
}

/// Çalışamayacak şirket el değiştirmez: uzun krizde yeni sahiplerin parası
/// boşa gitmez, her şirket en çok bir kez el değiştirir.
#[test]
fn a_long_crisis_does_not_waste_new_owners() {
    let mut event = Event::new("hasat yok", None, START, START + 35);
    event.supplies_bps[Supply::Food as usize] = 0;
    let s = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let h = play(&s, &closed(), STEPS);
    for region in Region::ALL {
        let months = || 1..=h.reports().len();
        let raws = months().filter(|m| raw(&h, *m, region).injection > 0);
        assert!(raws.count() <= 1, "{}", region.name());
        for plant in 0..h.first().food_plants(region).len() {
            let money = |m: &usize| plants(&h, *m, region)[plant].company.injection;
            let foods = months().filter(|m| money(m) > 0);
            assert!(foods.count() <= 1, "{} {plant}", region.name());
        }
    }
}

/// 38. sınır.
#[test]
fn trade_does_not_worsen_a_crisis_everywhere() {
    let s = no_harvest(None);
    let [a, b] = [equal(), closed()].map(|rules| {
        let (missing, demand) = unmet(&play(&s, &rules, STEPS), &Region::ALL);
        missing * 10_000 / demand
    });
    assert!(b > 0 && a <= b + 100, "{a} {b}");
}

/// 39. sınır.
#[test]
fn a_crisis_at_the_main_seller_heals() {
    let calm = play(&scenario("baseline"), &uneven(), STEPS);
    let seller = (Region::ALL.into_iter())
        .max_by_key(|region| exports(&calm, *region))
        .unwrap();
    let h = play(&no_harvest(Some(seller)), &uneven(), STEPS);
    check_books(&h);
    check_stock("satıcı krizi", &h, LATE);
    for month in LATE..=STEPS as usize {
        for region in Region::ALL {
            let money = new_money(&h, month, region);
            assert_eq!(money, 0, "ay {month} {}", region.name());
        }
    }
}

fn swap(region: Region) -> Region {
    match region {
        Region::Marmara => Region::DoguAnadolu,
        Region::DoguAnadolu => Region::Marmara,
        other => other,
    }
}

/// 40. sınır: bölgelerin verisi, toprağı ve komşuları birlikte değişir.
#[test]
fn region_order_does_not_change_trade() {
    // Firmasız: firmaların eşitlik kurası bölgenin sırasına bağlıdır.
    let (s, rules) = (scenario("together"), firm_less(uneven()));
    let mut swapped = s.clone();
    swapped.regions.swap(0, 5);
    let mut land = land(&rules);
    land.swap(0, 5);
    let trade = trade_of(&rules);
    let neighbors = (trade.neighbors.iter().rev())
        .map(|(a, b)| (swap(*b), swap(*a)))
        .collect();
    let other = CompanyRules {
        trade: Some(TradeRules { neighbors, ..trade }),
        ..rules.clone().with_land("grain", land)
    };
    let (first, second) = (play(&s, &rules, 240), play(&swapped, &other, 240));
    let mut count = 0;
    for (a, b) in first.worlds().iter().zip(second.worlds()) {
        for region in Region::ALL {
            let same = swap(region);
            assert_eq!(a.food_plants(region), b.food_plants(same));
            assert_eq!(a.raw_plant(region).company, b.raw_plant(same).company);
        }
    }
    for (a, b) in first.reports().iter().zip(second.reports()) {
        count += a.routes.len();
        assert_eq!(a.routes.len(), b.routes.len());
        for region in Region::ALL {
            let (i, j) = (region.index(), swap(region).index());
            assert_eq!(a.facilities[i], b.facilities[j]);
            assert_eq!(a.regions[i].exported, b.regions[j].exported);
        }
    }
    assert!(count > 0);
}

/// 42. sınır: her ayar tek başına yarıya iner ve iki katına çıkar.
#[test]
fn trade_does_not_depend_on_exact_numbers() {
    type Change = fn(&mut CompanyRules, u32, u32);
    let changes: [(&str, Change); 4] = [
        ("taşıma", |r, times, parts| {
            *r = with_freight(r.clone(), freight(r) * u64::from(times) / u64::from(parts));
        }),
        ("yedek", |r, times, parts| {
            let trade = r.trade.as_mut().unwrap();
            trade.reserve_bps = trade.reserve_bps * times / parts;
        }),
        ("ucuz alım", |r, times, parts| {
            let trade = r.trade.as_mut().unwrap();
            trade.gap_use_bps = trade.gap_use_bps * times / parts;
            trade.max_cheap_bps = trade.max_cheap_bps * times / parts;
        }),
        ("ham madde yedeği", |r, times, parts| {
            *r = r.clone().with_type("food_plant", |f| {
                let orders = f.orders.unwrap();
                FacilityRules {
                    orders: Some(OrderRules {
                        spare_bps: orders.spare_bps * times / parts,
                        ..orders
                    }),
                    ..f
                }
            });
        }),
    ];
    for (label, change) in changes {
        for (times, parts) in [(1, 2), (2, 1)] {
            let mut rules = uneven();
            change(&mut rules, times, parts);
            let h = play(&scenario("together"), &rules, STEPS);
            let label = format!("{label} {times}/{parts}");
            check_stock(&label, &h, SETTLED);
            check_no_takeover(&label, &h);
            check_routes(&h, &rules);
        }
    }
}
