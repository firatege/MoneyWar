//! Elle kurulmuş iki girdili tesisle girdi hesapları; tek girdide bugünkü hesap.

use super::*;
use crate::{
    Kind, Materials,
    kinds::TypeRules,
    market::Purchase,
    trade::{Deal, TradeReason},
};

/// Bir birim tahıl ve yarım birim tuz kullanan tür (tuz: tür 2).
fn two() -> [Input; 2] {
    [
        Input {
            good: Kind::RAW,
            amount_bps: 10_000,
        },
        Input {
            good: Kind::FOOD,
            amount_bps: 5_000,
        },
    ]
}

fn stock(stock: u64, cost: u64) -> Materials {
    Materials { stock, cost }
}

/// `units` birim yerelden, `price`'tan alım.
fn bought(units: u64, price: u64) -> Deal {
    Deal {
        plant: 0,
        ordered: units,
        local: Purchase {
            units,
            paid: units * price,
        },
        imported: Purchase { units: 0, paid: 0 },
        cheap: 0,
        freight: 0,
        abroad: Purchase::default(),
        abroad_cheap: 0,
        abroad_freight: 0,
        tariff: 0,
        reason: TradeReason::Local,
    }
}

/// En kıt girdi üretimi sınırlar; eksik yalnız onda yazılır, diğerinden yalnız
/// gerekeni harcanır.
#[test]
fn production_is_limited_by_the_scarcer_input() {
    let inputs = two();
    // Tahıl 100 birime, tuz 30 / 0,5 = 60 birime yeter.
    let materials = [stock(100, 0), stock(30, 0)];
    assert_eq!(market::allowed(&inputs, &materials).unwrap(), 60);
    let bins = super::bins((&inputs, &materials), (60, 40), (0, 0, &[1, 1]), &rules()).unwrap();
    let parts: Vec<_> = bins.iter().map(|b| (b.used, b.left, b.missing)).collect();
    assert_eq!(parts, [(60, 40, 0), (30, 0, 40)]);
    // Tahıl azalınca sınırlayan tahıl olur.
    let materials = [stock(50, 0), stock(30, 0)];
    assert_eq!(market::allowed(&inputs, &materials).unwrap(), 50);
    let bins = super::bins((&inputs, &materials), (50, 10), (0, 0, &[1, 1]), &rules()).unwrap();
    let parts: Vec<_> = bins.iter().map(|b| (b.used, b.left, b.missing)).collect();
    assert_eq!(parts, [(50, 0, 10), (25, 5, 0)]);
    // Yarım birimlik girdide tek birim çıktı bir birim harcar (yukarı yuvarlanır).
    let odd = [stock(10, 0), stock(1, 0)];
    assert_eq!(market::allowed(&inputs, &odd).unwrap(), 2);
    let bins = super::bins((&inputs, &odd), (1, 0), (0, 0, &[1, 1]), &rules()).unwrap();
    assert_eq!((bins[0].used, bins[1].used), (1, 1));
    // Girdisiz tür sınırsızdır.
    assert_eq!(market::allowed(&[], &[]).unwrap(), u64::MAX);
}

/// Her girdi kendi stoğuna ve beklenen talebin kendine düşen kısmına göre
/// sipariş eder; para sipariş değeriyle bölünür.
#[test]
fn each_input_orders_from_its_own_stock() {
    let inputs = two();
    let materials = [stock(100, 0), stock(30, 0)];
    let made = (60, 0);
    let bins = super::bins(
        (&inputs, &materials),
        made,
        (100, 9_000, &[4, 10]),
        &rules(),
    )
    .unwrap();
    let grain = market::order(100, 40, 0, &rules()).unwrap().units;
    let salt = market::order(50, 0, 0, &rules()).unwrap().units;
    assert_eq!((bins[0].order.units, bins[1].order.units), (grain, salt));
    assert_ne!(grain, 2 * salt, "her girdi kendi stoğuna bakar");
    let (a, b) = (grain * 4, salt * 10);
    let budgets = (9_000 * a / (a + b), 9_000 * b / (a + b));
    assert_eq!((bins[0].order.budget, bins[1].order.budget), budgets);
}

#[test]
fn budgets_follow_order_value() {
    assert_eq!(
        market::budgets(300, &[10, 20], &[5, 5]).unwrap(),
        [100, 200]
    );
    assert_eq!(
        market::budgets(301, &[10, 20], &[5, 5]).unwrap(),
        [100, 200]
    );
    assert_eq!(
        market::budgets(300, &[10, 20], &[0, 0]).unwrap(),
        [150, 150]
    );
    // Tek girdide bütün para ona gider; değeri sıfır olsa da.
    assert_eq!(market::budgets(301, &[10], &[5]).unwrap(), [301]);
    assert_eq!(market::budgets(301, &[0], &[5]).unwrap(), [301]);
    assert!(market::budgets(1, &[1], &[]).is_err());
}

/// Kıtlık sınırı: fiyattan dış girdi ve öbür girdilerin payı düşülür, kalan
/// girdinin miktarına bölünür.
#[test]
fn the_bid_cap_leaves_room_for_the_other_inputs() {
    let inputs = two();
    let materials = [stock(0, 200), stock(0, 100)];
    let cap = |i| highest((1_000, 300), (&inputs, &materials), i).unwrap();
    // Tahıl: 1.000 − 300 − 100 × 0,5 = 650. Tuz: (1.000 − 300 − 200) / 0,5.
    assert_eq!((cap(0), cap(1)), (650, 1_000));
    assert_eq!(highest((200, 300), (&inputs, &materials), 0).unwrap(), 0);
    assert!(highest((1_000, 300), (&inputs, &materials), 2).is_err());
}

/// Her girdinin stoğu ve maliyeti ayrı tutulur; ödeme ve fiyatın dayandığı
/// birim girdi girdilerin toplamıdır.
#[test]
fn each_input_keeps_its_own_stock_and_cost() {
    let inputs = two();
    let materials = [stock(100, 200), stock(30, 90)];
    let bins = super::bins((&inputs, &materials), (60, 0), (0, 0, &[1, 1]), &rules()).unwrap();
    let (grain, salt) = (bought(7, 210), bought(3, 101));
    let done = restock(
        (&inputs, &materials),
        (&bins, &[&grain, &salt]),
        &[11, 13],
        300,
    )
    .unwrap();
    assert_eq!(done.materials, [stock(47, 210), stock(3, 101)]);
    assert_eq!(done.paid, 7 * 210 + 3 * 101);
    // 300 + 210 + ⌈101 × 0,5⌉.
    assert_eq!(done.input_cost, 300 + 210 + 51);
    assert_eq!(done.changes, [(100, 47, 11), (30, 3, 13)]);
    let report = &done.reports[1];
    assert_eq!((report.opening, report.used, report.bought), (30, 30, 3));
    assert_eq!((report.closing, report.cost, report.value), (3, 101, 13));
    // Bu ay alınmayan girdinin maliyeti değişmez.
    let none = bought(0, 0);
    let done = restock(
        (&inputs, &materials),
        (&bins, &[&grain, &none]),
        &[11, 13],
        300,
    )
    .unwrap();
    assert_eq!(done.materials[1], stock(0, 90));
    assert!(restock((&inputs, &materials), (&bins, &[&grain]), &[11, 13], 300).is_err());
}

/// Kapanan tesisin kalan girdileri hurdaya çıkar: stok sıfır, hurda kalan
/// stoktur, son maliyet ve ödeme aynı kalır; değer değişimi sıfıra iner.
#[test]
fn a_closing_facility_scraps_its_materials() {
    let inputs = two();
    let materials = [stock(100, 200), stock(30, 90)];
    let bins = super::bins((&inputs, &materials), (60, 0), (0, 0, &[1, 1]), &rules()).unwrap();
    let (grain, salt) = (bought(7, 210), bought(3, 101));
    let done = restock(
        (&inputs, &materials),
        (&bins, &[&grain, &salt]),
        &[11, 13],
        300,
    )
    .unwrap()
    .scrapped();
    assert_eq!(done.materials, [stock(0, 210), stock(0, 101)]);
    assert_eq!(done.paid, 7 * 210 + 3 * 101);
    assert_eq!(done.changes, [(100, 0, 11), (30, 0, 13)]);
    let scrapped: Vec<(u64, u64)> = (done.reports.iter())
        .map(|r| (r.scrapped, r.closing))
        .collect();
    assert_eq!(scrapped, [(47, 0), (3, 0)]);
}

/// Tek birimlik tek girdide bugünkü (1.3'ten önceki) hesap: kullanım üretim,
/// kalan stok − üretim, bütün para siparişe, kıtlık sınırı fiyat − dış girdi,
/// maliyet ödenen / alınan, fiyat dayanağı dış girdi + maliyet.
#[test]
fn one_unit_input_is_the_single_material_arithmetic() {
    let grain = [two()[0]];
    let materials = [stock(5_000, 402)];
    let bins = super::bins(
        (&grain, &materials),
        (2_800, 7),
        (2_900, 123_456, &[0]),
        &rules(),
    )
    .unwrap();
    let units = market::order(2_900, 2_200, 0, &rules()).unwrap().units;
    let order = Order {
        units,
        budget: 123_456,
    };
    let expected = Bin {
        order,
        used: 2_800,
        left: 2_200,
        missing: 7,
    };
    assert_eq!(bins, [expected]);
    assert_eq!(highest((1_163, 328), (&grain, &materials), 0).unwrap(), 835);
    let deal = bought(1_001, 403);
    let done = restock((&grain, &materials), (&bins, &[&deal]), &[400], 328).unwrap();
    assert_eq!(done.materials, [stock(3_201, 403)]);
    assert_eq!(done.input_cost, 328 + 403);
}

/// Gönderilen kuralların gıda tesisi.
fn rules() -> TypeRules {
    TypeRules::shipped(Kind::FOOD)
}
