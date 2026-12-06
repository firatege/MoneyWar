//! Dış ticaret ofisinin kuralları: ucuz ithalat marjı, ortak sınır, kıtlık
//! ithalatı, derinliğin kesilmesi, ihracatta yurt içi önceliği ve sıradan
//! bağımsızlık. Bölgeler bir çizgi üzerindedir: 0–1–2–3–4–5; 6'ya yol yoktur;
//! bir adım taşıma 10.

use super::super::{Settled, Stall as Market, settle};
use super::*;
use crate::{
    foreign::{OfficeRules, Quote, Tariff},
    market::Order,
    rules::TradeRules,
    trade::{Buyer, TradeReason, freights},
};

const FREIGHT: u64 = 10;

fn rules() -> TradeRules {
    let all = Region::ALL;
    TradeRules {
        neighbors: (0..5).map(|i| (all[i], all[i + 1])).collect(),
        gap_use_bps: 20_000,
        max_cheap_bps: 2_500,
        reserve_bps: 3_000,
    }
}

/// Fiyatı 400, stoğu siparişine ve yedeğine yeten bölge.
fn calm() -> Market {
    stall(400, 1_300, 800)
}

fn stall(price: u64, stock: u64, highest: u64) -> Market {
    Market {
        price,
        stock,
        buyers: vec![Buyer {
            plant: 0,
            order: Order {
                units: 1_000,
                budget: 10_000_000,
            },
            highest,
        }],
    }
}

const OFFICE: OfficeRules = OfficeRules {
    import_margin_bps: 500,
    export_margin_bps: 500,
    gap_use_bps: 20_000,
    max_export_bps: 5_000,
};

/// Kapısı `gate` bölgesinde, dış taşıması 20 olan teklif.
fn quote(partner: usize, side: Side, (gate, price): (usize, u64), depth: u64) -> Quote {
    Quote {
        partner,
        key: 1_000 + partner as u64,
        side,
        depth,
        gates: vec![Gate {
            region: gate,
            price,
            sea: 20,
        }],
    }
}

fn play(stalls: &[Market; N], quotes: &[Quote], office: OfficeRules) -> Settled {
    let offer = Offer {
        quotes,
        tariff: Tariff {
            import_bps: 1_000,
            export_bps: 0,
        },
        office,
        draw: (7, 1),
        premium: None,
    };
    let paths = freights(&rules(), FREIGHT).unwrap();
    settle(
        Kind::RAW,
        stalls,
        &paths,
        Some(&rules()),
        Some(&offer),
        false,
    )
    .unwrap()
}

fn calm_all() -> [Market; N] {
    std::array::from_fn(|_| calm())
}

fn per_region(settled: &Settled, value: fn(&super::super::Deal) -> u64) -> [u64; N] {
    std::array::from_fn(|i| value(&settled.deals[i].deals[0]))
}

/// Pazar 0'da 300'e satar: sınırda 320, %10 gümrük 32, iç taşıma adım başına
/// 10. Marjlı varış (÷ 0,95) yerel fiyattan (400) küçük olan bölgeler ucuz
/// alır, fark payıyla: 0'da 352 → 370 (pay %15), 1'de 381 (%9,5), 2'de 391
/// (%4,5), 3'te 402 (yok). Ödenen: birim × (300 + 20 + 32 + iç taşıma).
#[test]
fn a_cheap_import_needs_the_margin_and_follows_the_gap() {
    let sells = [quote(0, Side::Sells, (0, 300), 100_000)];
    let settled = play(&calm_all(), &sells, OFFICE);
    let cheap = per_region(&settled, |d| d.abroad_cheap);
    assert_eq!(cheap, [150, 95, 45, 0, 0, 0, 0]);
    let deal = &settled.deals[1].deals[0];
    assert_eq!(deal.abroad.units, 95);
    assert_eq!(deal.abroad.paid, 95 * 300);
    assert_eq!(deal.abroad_freight, 95 * (20 + 10));
    assert_eq!(deal.tariff, 95 * 32);
    assert_eq!(deal.reason, TradeReason::CheaperOutside);
    assert_eq!(deal.local.units, 1_000 - 95);
    // Marj sıfırken 3 de alır (382 < 400); en büyük marjla kimse almaz.
    let open = OfficeRules {
        import_margin_bps: 0,
        ..OFFICE
    };
    assert!(per_region(&play(&calm_all(), &sells, open), |d| d.abroad_cheap)[3] > 0);
    let shut = OfficeRules {
        import_margin_bps: 5_000,
        ..OFFICE
    };
    let none = play(&calm_all(), &sells, shut);
    assert!(none.foreign.is_empty());
}

/// Yurt içi ve yurt dışı ucuz alım aynı sınırı paylaşır: en çok siparişin dörtte biri.
#[test]
fn domestic_and_foreign_cheap_purchases_share_one_cap() {
    let mut stalls = calm_all();
    stalls[0] = stall(200, 9_000, 800);
    let sells = [quote(0, Side::Sells, (0, 100), 100_000)];
    let settled = play(&stalls, &sells, OFFICE);
    let deal = &settled.deals[1].deals[0];
    assert!(deal.cheap > 0 && deal.abroad_cheap > 0, "{deal:?}");
    assert!(deal.cheap + deal.abroad_cheap <= 250, "{deal:?}");
    assert!(deal.cheap + deal.abroad_cheap >= 248, "{deal:?}");
}

/// Yerel stok siparişin 400'ünü karşılar; kalan 600 kıtlıktır ve varış (362)
/// en yüksek fiyatı aşmadıkça yurt dışından gelir (marj kıtlıkta yoktur).
#[test]
fn a_shortage_is_imported_up_to_the_highest_price() {
    let short = |highest| {
        let mut stalls = calm_all();
        stalls[1] = stall(400, 400, highest);
        let sells = [quote(0, Side::Sells, (0, 300), 100_000)];
        let deal = play(&stalls, &sells, OFFICE).deals[1].deals[0];
        (deal.abroad.units - deal.abroad_cheap, deal.reason)
    };
    assert_eq!(short(800), (600, TradeReason::Shortage));
    assert_eq!(short(362), (600, TradeReason::Shortage));
    assert_eq!(short(361).0, 0);
}

/// Pazarın derinliği bütün bölgelere ortaktır; istekler aşınca hepsi aynı
/// oranda kesilir (150, 95, 45 → 100'e).
#[test]
fn the_depth_is_shared_and_cut_in_proportion() {
    let sells = [quote(0, Side::Sells, (0, 300), 100)];
    let settled = play(&calm_all(), &sells, OFFICE);
    let units = per_region(&settled, |d| d.abroad.units);
    assert_eq!(units, [51, 32, 15, 0, 0, 0, 0]);
    let total: u64 = settled.foreign.iter().map(|r| r.units).sum();
    assert!(total <= 100);
}

/// Yalnız yurt dışından alan bölge yurt içine satmaya devam eder: 1 ucuz ithal
/// eder ve kıt 2'ye satar.
#[test]
fn a_region_buying_only_abroad_still_sells_at_home() {
    let mut stalls = calm_all();
    stalls[1] = stall(400, 9_000, 800);
    stalls[2] = stall(400, 0, 800);
    let sells = [quote(0, Side::Sells, (0, 300), 100_000)];
    let settled = play(&stalls, &sells, OFFICE);
    assert!(settled.deals[1].deals[0].abroad.units > 0);
    assert!(settled.deals[1].exported.units > 0);
    assert!(settled.routes.iter().any(|r| r.from == Region::ALL[1]));
}

/// İhracat, bölgeler arası gönderilerden sonra kalan satılabilir stoktandır:
/// 0'ın satılabilir stoğu 9.000 − 1.300 = 7.700; kıt 1'e 1.000 gider, kalan
/// 6.700 ihraç edilir. Pazarın isteği (derinliğin yarısı, 10.000) talep sayılır.
#[test]
fn exports_come_after_home_sales_from_the_surplus() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 9_000, 800);
    stalls[1] = stall(400, 0, 800);
    let buys = [quote(0, Side::Buys, (0, 600), 20_000)];
    let settled = play(&stalls, &buys, OFFICE);
    let home: u64 = settled.routes.iter().map(|r| r.units).sum();
    assert_eq!(home, 1_000);
    let deal = &settled.deals[0];
    assert_eq!(deal.abroad.units, 6_700);
    assert_eq!(deal.abroad.paid, 6_700 * 400);
    assert_eq!(deal.abroad_wanted, 10_000);
    let route = settled.foreign[0];
    assert_eq!(
        (
            route.direction,
            route.price,
            route.market_price,
            route.tariff
        ),
        (Direction::Export, 400, 600, 0)
    );
    // Yedeğin altına inilmez: kendi siparişi ve yedeği ayrılır.
    assert!(deal.exported.units + deal.abroad.units + 1_300 <= 9_000);
}

/// Yurt içi alıcının kıtlığı karşılanmadıysa aynı stok yurt dışına gitmez:
/// 0'ın satılabilir stoğu 3, kıt 1 ve 2'nin istekleri 1.000'er; orantılı kesimde
/// 1'er birim gider, yuvarlamadan artan 1 birim ihraç edilmez (s13).
#[test]
fn a_rationed_seller_exports_nothing() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 1_303, 800);
    stalls[1] = stall(400, 0, 800);
    stalls[2] = stall(400, 0, 800);
    let buys = [quote(0, Side::Buys, (0, 600), 20_000)];
    let settled = play(&stalls, &buys, OFFICE);
    let home: u64 = settled.routes.iter().map(|r| r.units).sum();
    assert_eq!(home, 2);
    assert_eq!(settled.deals[0].abroad.units, 0);
}

/// Net fiyat (fiyat − taşımalar) marjla üreticinin fiyatını geçmezse ihracat yok:
/// 0'da net 440 − 20 = 420, × 0,95 = 399 < 400; 443'te 401.
#[test]
fn an_export_needs_the_margin() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 9_000, 800);
    let deal = |price| {
        let buys = [quote(0, Side::Buys, (0, price), 20_000)];
        play(&stalls, &buys, OFFICE).deals[0].abroad.units
    };
    assert_eq!(deal(440), 0);
    assert!(deal(443) > 0);
}

fn backed(stalls: &[Market; N], quotes: &[Quote], premium: Option<Premium>) -> Settled {
    let offer = Offer {
        quotes,
        tariff: Tariff {
            import_bps: 1_000,
            export_bps: 0,
        },
        office: OFFICE,
        draw: (7, 1),
        premium,
    };
    let paths = freights(&rules(), FREIGHT).unwrap();
    settle(
        Kind::RAW,
        stalls,
        &paths,
        Some(&rules()),
        Some(&offer),
        false,
    )
    .unwrap()
}

/// İhracat primi: 0'da net 430 − 20 = 410, × 0,95 = 389 < 400, primsiz satış
/// kârsız. %5 prim (20) ile 380 < 389: fark 9 → talep 20.000 × min(9 × 2 ÷ 380,
/// %50) = 946 birim. Üretici kendi fiyatını (400) alır; birim başına 20'yi
/// hazine öder. Bütçe isteğin yarısıysa yarısı gider; bütçe yoksa hiç gitmez
/// ama istek (gelecek ayın payı için) aynı kalır. Kural yoksa istek de yok.
#[test]
fn a_premium_opens_an_unprofitable_export_within_its_budget() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 9_000, 800);
    let buys = [quote(0, Side::Buys, (0, 430), 20_000)];
    let rich = Premium {
        rate_bps: 500,
        budget: u64::MAX,
    };
    let settled = backed(&stalls, &buys, Some(rich));
    let route = settled.foreign[0];
    assert_eq!((route.units, route.price, route.premium), (946, 400, 20));
    assert_eq!(settled.premium_need, 946 * 20);
    assert_eq!(settled.deals[0].abroad.paid, 946 * 400);
    assert_eq!(settled.deals[0].abroad_wanted, 946);
    let half = backed(
        &stalls,
        &buys,
        Some(Premium {
            budget: 946 * 10,
            ..rich
        }),
    );
    assert_eq!(half.foreign[0].units, 473);
    assert_eq!(half.premium_need, 946 * 20);
    let broke = backed(&stalls, &buys, Some(Premium { budget: 0, ..rich }));
    assert!(broke.foreign.is_empty());
    assert_eq!(broke.premium_need, 946 * 20);
    let plain = backed(&stalls, &buys, None);
    assert!(plain.foreign.is_empty());
    assert_eq!(plain.premium_need, 0);
    // Prim yetmiyorsa (net 400 × 0,95 = 361 + 20 < 400) istek yok.
    let far = [quote(0, Side::Buys, (0, 400), 20_000)];
    let none = backed(&stalls, &far, Some(rich));
    assert!(none.foreign.is_empty());
    assert_eq!(none.premium_need, 0);
}

/// Primsiz kârlı ihracata prim verilmez: gönderiler primsiz oyunla aynıdır.
#[test]
fn a_profitable_export_gets_no_premium() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 9_000, 800);
    let buys = [quote(0, Side::Buys, (0, 600), 20_000)];
    let premium = Premium {
        rate_bps: 500,
        budget: u64::MAX,
    };
    let with = backed(&stalls, &buys, Some(premium));
    let without = backed(&stalls, &buys, None);
    assert_eq!(with.foreign, without.foreign);
    assert!(with.foreign.iter().all(|r| r.premium == 0));
    assert_eq!(with.premium_need, 0);
}

/// Primli istek pazarın derinliğini aşmaz: iki pazar aynı malı alır, her
/// birine giden primli birim o pazarın derinliğinin içindedir ve her pazara
/// prim yalnız orada kârsız olan satış için verilir.
#[test]
fn a_premium_stays_within_each_market_depth() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 90_000, 800);
    let buys = [
        quote(0, Side::Buys, (0, 430), 50),
        quote(1, Side::Buys, (0, 700), 2_000),
    ];
    let premium = Premium {
        rate_bps: 500,
        budget: u64::MAX,
    };
    let settled = backed(&stalls, &buys, Some(premium));
    let to = |partner: usize| {
        let routes = settled.foreign.iter().filter(move |r| r.partner == partner);
        routes.map(|r| (r.units, r.premium)).collect::<Vec<_>>()
    };
    assert_eq!(to(0), vec![(2, 20)]);
    assert_eq!(to(1), vec![(1_000, 0)]);
}

/// Bu ay yurt dışından alan bölge aynı malı yurt dışına satmaz.
#[test]
fn a_region_does_not_import_and_export_the_same_good() {
    let mut stalls = calm_all();
    stalls[0] = stall(400, 9_000, 800);
    let both = [
        quote(0, Side::Sells, (0, 250), 100_000),
        quote(1, Side::Buys, (0, 700), 100_000),
    ];
    let settled = play(&stalls, &both, OFFICE);
    assert!(settled.deals[0].deals[0].abroad.units > 0);
    assert_eq!(settled.deals[0].abroad.units, 0);
}

/// Pazar listesinin sırası gönderileri değiştirmez.
#[test]
fn the_market_order_does_not_matter() {
    let mut stalls = calm_all();
    stalls[3] = stall(400, 200, 800);
    stalls[5] = stall(300, 9_000, 800);
    let quotes = [
        quote(0, Side::Sells, (0, 300), 300),
        quote(1, Side::Sells, (4, 310), 200),
        quote(2, Side::Buys, (5, 900), 2_000),
    ];
    let reversed: Vec<Quote> = quotes.iter().rev().cloned().collect();
    let sorted = |s: Settled| {
        let mut list: Vec<String> = s.foreign.iter().map(|r| format!("{r:?}")).collect();
        list.sort();
        (s.deals, s.routes, list)
    };
    let a = sorted(play(&stalls, &quotes, OFFICE));
    assert!(!a.2.is_empty());
    assert_eq!(a, sorted(play(&stalls, &reversed, OFFICE)));
}

/// İki kapı 1'e aynı varışla ulaşır (0 ve 2, birer adım): seçim tohumlu kuradır,
/// aynı tohum aynı kapıyı verir; tohumlar ikisini de seçer.
#[test]
fn a_gate_tie_is_drawn_from_the_seed() {
    let gate = |region| Gate {
        region,
        price: 300,
        sea: 20,
    };
    let quotes = [Quote {
        partner: 0,
        key: 1_000,
        side: Side::Sells,
        depth: 100_000,
        gates: vec![gate(0), gate(2)],
    }];
    let paths = freights(&rules(), FREIGHT).unwrap();
    let chosen = |seed| {
        let offer = Offer {
            quotes: &quotes,
            tariff: Tariff::default(),
            office: OFFICE,
            draw: (seed, 1),
            premium: None,
        };
        let found = sellers(Kind::RAW, &offer, &paths).unwrap();
        found[0].landing[1].map(|l| l.gate)
    };
    let picks: Vec<Option<usize>> = (0..24).map(chosen).collect();
    assert_eq!(picks, (0..24).map(chosen).collect::<Vec<_>>());
    assert!(picks.contains(&Some(0)) && picks.contains(&Some(2)));
}

/// Bölgeye en ucuz dış varış: pazar fiyatı + dış taşıma 20 + %10 gümrük + iç
/// taşıma, satan pazarların en ucuzu (marjsız). Alan pazar sayılmaz; yolu
/// olmayan bölgeye varış yoktur.
#[test]
fn the_landed_price_is_the_cheapest_selling_market_with_tariff_and_freight() {
    let quotes = [
        quote(0, Side::Sells, (0, 300), 100),
        quote(1, Side::Sells, (3, 280), 100),
        quote(2, Side::Buys, (1, 10), 100),
    ];
    let offer = Offer {
        quotes: &quotes,
        tariff: Tariff {
            import_bps: 1_000,
            export_bps: 0,
        },
        office: OFFICE,
        draw: (7, 1),
        premium: None,
    };
    let paths = freights(&rules(), FREIGHT).unwrap();
    let landed = landed(Kind::RAW, &offer, &paths).unwrap();
    // Kapı 0: 320 + 32 = 352; kapı 3: 300 + 30 = 330.
    assert_eq!(
        landed,
        [
            Some(352),
            Some(350),
            Some(340),
            Some(330),
            Some(340),
            Some(350),
            None
        ]
    );
}
