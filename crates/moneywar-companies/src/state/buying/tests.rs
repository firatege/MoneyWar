use moneywar_society::Region;

use super::*;
use crate::state::rules::BuyGood;

const A: Kind = Kind::at(3);
const B: Kind = Kind::at(5);
const DRAW: (u64, u32, bool) = (7, 13, true);

fn goods() -> Vec<BuyGood> {
    vec![
        BuyGood {
            good: "a".into(),
            share_bps: 6_000,
        },
        BuyGood {
            good: "b".into(),
            share_bps: 4_000,
        },
    ]
}

fn kind_of(id: &str) -> Option<Kind> {
    match id {
        "a" => Some(A),
        "b" => Some(B),
        _ => None,
    }
}

fn market(domestic_only: bool) -> Buying {
    let rules = Purchases {
        delivery: Delivery::Unemployed,
        domestic_only,
        goods: goods(),
    };
    Buying::new(Some(&rules), None, kind_of).unwrap().unwrap()
}

fn tender(bid_bps: u32) -> Buying {
    let rules = Tenders {
        delivery: Delivery::Region(Region::Ege),
        bid_bps,
        goods: goods(),
    };
    Buying::new(None, Some(&rules), kind_of).unwrap().unwrap()
}

const fn seller(region: usize, price: u64, freight: u64, expected: u64) -> Seller {
    Seller {
        region,
        price,
        freight,
        expected,
    }
}

#[test]
fn no_rule_means_no_buying_and_two_rules_are_refused() {
    assert_eq!(Buying::new(None, None, kind_of).unwrap(), None);
    let p = Purchases {
        delivery: Delivery::Unemployed,
        domestic_only: true,
        goods: goods(),
    };
    let t = Tenders {
        delivery: Delivery::Unemployed,
        bid_bps: 1,
        goods: goods(),
    };
    assert!(Buying::new(Some(&p), Some(&t), kind_of).is_err());
}

/// Pazardan alım: mal başına en ucuz varışlı satıcı (fiyat + taşıma), istek
/// payın o varışla aldığı; satıcısı olmayan mal satırsız.
#[test]
fn the_market_buys_from_the_cheapest_landed_seller() {
    let buying = market(true);
    let sellers = vec![
        vec![seller(0, 90, 30, 50), seller(2, 100, 0, 50)],
        Vec::new(),
    ];
    let orders = (buying.orders(&Book::default(), (1_000, 2), (&sellers, &[]), DRAW)).unwrap();
    let r = &orders.report;
    assert_eq!(r.form, BuyForm::Market);
    assert_eq!(r.budgets[0].budget, 600);
    assert_eq!(r.budgets[1].budget, 400);
    assert_eq!(r.lines.len(), 1);
    let line = r.lines[0];
    assert_eq!(
        (line.region, line.wanted, line.price, line.freight),
        (Some(2), 6, 100, 0)
    );
    assert_eq!(line.units, 0);
    assert_eq!(orders.line(2, A).unwrap(), Some(line));
    assert_eq!(orders.line(0, A).unwrap(), None);
}

/// Eşit varışta seçim tohumlu kuradır, satıcı sırasından bağımsız.
#[test]
fn equal_sellers_are_drawn_not_listed() {
    let buying = market(true);
    let one = vec![vec![seller(0, 100, 0, 1), seller(4, 90, 10, 1)], Vec::new()];
    let two = vec![vec![seller(4, 90, 10, 1), seller(0, 100, 0, 1)], Vec::new()];
    let pick = |sellers: &[Vec<Seller>], seed| {
        let orders = buying.orders(
            &Book::default(),
            (1_000, 0),
            (sellers, &[]),
            (seed, 2, false),
        );
        orders.unwrap().report.lines[0].region
    };
    let mut regions = Vec::new();
    for seed in 0..40 {
        assert_eq!(pick(&one, seed), pick(&two, seed));
        regions.push(pick(&one, seed));
    }
    assert!(regions.contains(&Some(0)) && regions.contains(&Some(4)));
}

/// Yurt dışından alım yalnız izinliyse ve daha ucuzsa (ya da yerli yoksa);
/// dış satır istendiği anda alınmıştır.
#[test]
fn imports_only_when_allowed_and_cheaper() {
    let sellers = vec![vec![seller(1, 100, 0, 1)], Vec::new()];
    let abroad = [Some(80), Some(50)];
    let home = market(true).orders(&Book::default(), (1_000, 1), (&sellers, &abroad), DRAW);
    assert!(
        home.unwrap()
            .report
            .lines
            .iter()
            .all(|l| l.region.is_some())
    );
    let open = market(false).orders(&Book::default(), (1_000, 1), (&sellers, &abroad), DRAW);
    let lines = open.unwrap().report.lines;
    assert_eq!(lines.len(), 2);
    assert!(
        lines
            .iter()
            .all(|l| l.region.is_none() && l.units == l.wanted)
    );
    assert_eq!((lines[0].wanted, lines[1].wanted), (7, 8));
}

/// Kıtlık kuralı: devlet diğer alıcılardan sonra, yedek payı kalarak alır.
#[test]
fn the_state_takes_only_the_leftover() {
    let line = BuyLine {
        good: A,
        region: Some(0),
        wanted: 30,
        units: 0,
        price: 10,
        freight: 0,
        unfunded: 0,
    };
    // Stok 100, diğerleri 60 istedi 60 aldı, yedek %50 = 30: artan 40 − 30 = 10.
    assert_eq!(sell(&line, 100, (60, 60), 5_000).unwrap().units, 10);
    assert_eq!(sell(&line, 100, (10, 10), 5_000).unwrap().units, 30);
    assert_eq!(sell(&line, 100, (100, 100), 5_000).unwrap().units, 0);
    assert!(sell(&line, 10, (20, 20), 0).is_err());
}

/// İhale: en ucuz tekliften paranın yettiği kadar, teklif tesis talebinin
/// payıyla sınırlı; sözleşme 12 ay sürer ve aylar boyunca aynı satırları verir.
#[test]
fn a_tender_contracts_the_cheapest_bids_for_a_year() {
    let buying = tender(5_000);
    let sellers = vec![
        vec![
            seller(0, 10, 0, 40),
            seller(3, 8, 1, 10),
            seller(5, 30, 0, 100),
        ],
        vec![seller(2, 20, 5, 1_000)],
    ];
    let orders = (buying.orders(&Book::default(), (1_000, 1), (&sellers, &[]), DRAW)).unwrap();
    // A: 600 TL; bölge 3 (9): en çok 5 → 45; bölge 0 (10): en çok 20 → 200;
    // bölge 5 (30): (600 − 245) / 30 = 11. B: 400 / 25 = 16.
    let units: Vec<(Kind, usize, u64)> = orders
        .report
        .tendered
        .iter()
        .map(|c| (c.good, c.region, c.units))
        .collect();
    assert_eq!(units, vec![(A, 3, 5), (A, 0, 20), (A, 5, 11), (B, 2, 16)]);
    assert!(orders.report.lines.iter().all(|l| l.unfunded == 0));
    let mut book = orders.book;
    for month in 2..=12 {
        let next = buying.orders(&book, (1_000, 1), (&[], &[]), (7, 12 + month, false));
        let next = next.unwrap();
        assert_eq!(next.report.lines.len(), 4, "ay {month}");
        assert!(next.report.tendered.is_empty());
        book = next.book;
    }
    assert!(book.contracts.is_empty());
}

/// Sözleşmelerin bedeli ayın parasını aşarsa dilimler aynı oranda kesilir.
#[test]
fn an_unfunded_month_cuts_every_slice() {
    let buying = tender(10_000);
    let sellers = vec![vec![seller(0, 10, 0, 100)], vec![seller(1, 10, 0, 100)]];
    let first = buying
        .orders(&Book::default(), (1_000, 1), (&sellers, &[]), DRAW)
        .unwrap();
    let cut = buying
        .orders(&first.book, (500, 1), (&[], &[]), (7, 14, false))
        .unwrap();
    let lines = &cut.report.lines;
    assert_eq!((lines[0].wanted, lines[0].unfunded), (30, 30));
    assert_eq!((lines[1].wanted, lines[1].unfunded), (20, 20));
}

/// Teslim yeri: en çok işsizli bölge yıl başında seçilir, yıl içinde kalır.
#[test]
fn delivery_follows_unemployment_once_a_year() {
    let buying = market(true);
    let mut unemployed = [5; Region::COUNT];
    unemployed[4] = 9;
    let book = Book::default();
    assert_eq!(buying.delivery(&book, &unemployed, (1, 1, false)), 4);
    let kept = Book {
        delivery: Some(2),
        contracts: Vec::new(),
    };
    assert_eq!(buying.delivery(&kept, &unemployed, (1, 5, false)), 2);
    assert_eq!(buying.delivery(&kept, &unemployed, (1, 13, true)), 4);
    assert_eq!(
        tender(1).delivery(&book, &unemployed, DRAW),
        Region::Ege.index()
    );
}

/// Ay sonu: satışlar siparişlere eşlenir; siparişsiz satış hatadır.
#[test]
fn settling_matches_sales_to_orders() {
    let buying = market(true);
    let sellers = vec![vec![seller(2, 100, 0, 1)], vec![seller(5, 50, 0, 1)]];
    let orders = buying
        .orders(&Book::default(), (1_000, 2), (&sellers, &[]), DRAW)
        .unwrap();
    let sale = BuyLine {
        units: 4,
        ..orders.line(2, A).unwrap().unwrap()
    };
    let mut sales: [&[BuyLine]; Region::COUNT] = [&[]; Region::COUNT];
    let one = [sale];
    sales[2] = &one;
    let report = orders.settle(&sales).unwrap();
    assert_eq!(report.lines[0].units, 4);
    assert_eq!(report.lines[1].units, 0);
    assert_eq!(report.spent(), Some(400));
    sales[3] = &one;
    assert!(orders.settle(&sales).is_err());
}
