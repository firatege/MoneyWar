use super::*;
use crate::finance::tests::ready;

const VIC3: MarketPriceRules = MarketPriceRules {
    price_follow_bps: 2_500,
    market_low_bps: 2_500,
    market_high_bps: 17_500,
};

/// Victoria 3: baz × (1 + 0,75 × clamp((alış − satış) ÷ min, −1, 1)).
#[test]
fn the_target_is_the_victoria_formula() {
    let target = |demand, supply| VIC3.target(1_000, demand, supply).unwrap();
    assert_eq!(target(100, 100), 1_000, "denge: baz");
    assert_eq!(target(150, 100), 1_375, "talep %50 fazla");
    assert_eq!(target(100, 150), 625, "arz %50 fazla");
    assert_eq!(target(300, 100), 1_750, "üst uç");
    assert_eq!(target(100, 300), 250, "alt uç");
    assert_eq!(target(100, 0), 1_750, "satıcı yok");
    assert_eq!(target(0, 100), 250, "alıcı yok");
    assert_eq!(target(0, 0), 1_000, "pazar boş");
}

/// Bant Victoria 3'ün %25–%175'inden farklıysa iki yan ayrı ölçeklenir.
#[test]
fn the_band_sets_each_side() {
    let narrow = MarketPriceRules {
        market_low_bps: 8_000,
        market_high_bps: 11_000,
        ..VIC3
    };
    assert_eq!(narrow.target(1_000, 200, 100).unwrap(), 1_100);
    assert_eq!(narrow.target(1_000, 100, 200).unwrap(), 800);
    assert_eq!(narrow.target(1_000, 150, 100).unwrap(), 1_050);
}

/// Fiyat hedefe her ay farkın `price_follow_bps`'i kadar yaklaşır, bandın
/// içinde kalır.
#[test]
fn the_price_follows_the_target_inside_the_band() {
    assert_eq!(VIC3.next(1_000, 1_000, 1_400).unwrap(), 1_100);
    assert_eq!(VIC3.next(1_000, 1_000, 600).unwrap(), 900);
    assert_eq!(VIC3.next(1_000, 1_000, 1_000).unwrap(), 1_000);
    // Baz düştü: eski fiyat bandın dışında kaldı, üst uca iner.
    assert_eq!(VIC3.next(3_000, 1_000, 1_000).unwrap(), 1_750);
    // Bandın altından: önce yaklaşır (325), banda kırpılmaz.
    assert_eq!(VIC3.next(100, 1_000, 1_000).unwrap(), 325);
    assert_eq!(VIC3.next(100, 1_000, 200).unwrap(), 250);
}

#[test]
fn bad_rules_are_rejected() {
    assert!(VIC3.validate().is_ok());
    let bad = |rules: MarketPriceRules| rules.validate().is_err();
    assert!(bad(MarketPriceRules {
        price_follow_bps: 0,
        ..VIC3
    }));
    assert!(bad(MarketPriceRules {
        market_low_bps: 10_000,
        ..VIC3
    }));
    assert!(bad(MarketPriceRules {
        market_high_bps: 10_000,
        ..VIC3
    }));
    assert!(bad(MarketPriceRules {
        market_high_bps: 40_001,
        ..VIC3
    }));
    let wage = WageResponseRules {
        raise_fill_bps: 9_000,
        step_bps: 200,
    };
    assert!(wage.validate().is_ok());
    assert!(
        WageResponseRules {
            step_bps: 0,
            ..wage
        }
        .validate()
        .is_err()
    );
}

fn flows(local: u64, imported: (u64, u128), supply: u64, demand: u64) -> Flows {
    Flows {
        local,
        imported: imported.0,
        imported_value: imported.1,
        supply,
        demand,
    }
}

fn row(company: &Company, own: u64, flows: Flows) -> Option<PriceReport> {
    price_row((2, Kind::FOOD), (company, own, flows), VIC3).unwrap()
}

/// Baz, bölgeye gelen malın normal bedelinin miktar ağırlıklı ortalamasıdır
/// (yukarı yuvarlanır); arz yerel sunulan + gelendir.
#[test]
fn the_base_blends_local_and_landed_supply() {
    let open = Company {
        price: 1_000,
        ..ready()
    };
    // 300 yerel × 1.000 + 100 gelen × 1.400 → 1.100.
    let r = row(&open, 1_000, flows(300, (100, 140_000), 400, 400)).unwrap();
    assert_eq!((r.base, r.target, r.next_price), (1_100, 1_100, 1_025));
    assert!(!r.closed);
    // Hiç mal gelmedi, satış yok: açık üreticinin kendi bazı.
    let r = row(&open, 1_000, flows(0, (0, 0), 0, 50)).unwrap();
    assert_eq!((r.base, r.target), (1_000, 1_750));
}

/// Kapalı tesisin pazarında arz yalnız gelendir; mal gelmiyorsa fiyat donar.
/// Yapımdaki tesisin fiyatı kuruluş fiyatında kalır.
#[test]
fn a_closed_market_follows_only_what_arrives() {
    let closed = Company {
        capacity: 0,
        project: None,
        price: 2_000,
        ..ready()
    };
    let r = row(&closed, 0, flows(0, (100, 150_000), 999, 200)).unwrap();
    assert_eq!((r.base, r.supply, r.target), (1_500, 100, 2_625));
    assert!(r.closed);
    assert_eq!(row(&closed, 0, flows(0, (0, 0), 0, 200)), None);
    let building = Company {
        project: Some(crate::Project {
            places: 5,
            months_left: 3,
            firm: None,
            public: false,
        }),
        ..closed
    };
    assert_eq!(row(&building, 0, flows(0, (100, 150_000), 100, 200)), None);
}

/// Satıcısı olmayan ama alıcısı olan kapalı pazar (mal hiç gelmiyor): baz
/// kapalı tesisin bugünkü normal fiyatıdır (`month::closed_cost`), hedef bandın
/// üst ucu; fiyat oraya yumuşatmayla yürür ve bandın üstüne çıkmaz. Bazı
/// olmayan (alıcısı yok ya da tür bölgede yok) kapalı pazar donar.
#[test]
fn a_market_with_buyers_and_no_sellers_walks_up_the_band() {
    let closed = Company {
        capacity: 0,
        project: None,
        price: 1_000,
        ..ready()
    };
    let r = row(&closed, 1_200, flows(0, (0, 0), 0, 200)).unwrap();
    assert_eq!((r.base, r.supply, r.target), (1_200, 0, 2_100));
    // 1.000 + (2.100 − 1.000) × %25.
    assert_eq!(r.next_price, 1_275);
    let mut price = 1_000;
    for _ in 0..60 {
        let at = Company {
            price,
            ..closed.clone()
        };
        price = row(&at, 1_200, flows(0, (0, 0), 0, 200))
            .unwrap()
            .next_price;
    }
    assert!((2_090..=2_100).contains(&price), "{price}");
    assert_eq!(row(&closed, 0, flows(0, (0, 0), 0, 200)), None);
}
