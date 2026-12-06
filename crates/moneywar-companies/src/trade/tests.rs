//! Her bölgede tek alıcıyla ve birden çok alıcıyla ticaret testleri.

use proptest::prelude::*;

use super::*;

/// Tek tesisli bölge.
#[derive(Debug, Clone, Copy)]
struct Stall {
    price: u64,
    stock: u64,
    order: Order,
    highest: u64,
}

/// Tek tesisin alımı ve bölgesinin dış satışı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Deal {
    local: Purchase,
    imported: Purchase,
    cheap: u64,
    freight: u64,
    exported: Purchase,
    reason: TradeReason,
}

fn settle(
    stalls: &[Stall; N],
    freights: &Freights,
    rules: Option<&TradeRules>,
) -> Result<([Deal; N], Vec<Route>), CompanyError> {
    let stalls = stalls.map(|s| super::Stall {
        price: s.price,
        stock: s.stock,
        buyers: vec![Buyer {
            plant: 0,
            order: s.order,
            highest: s.highest,
        }],
    });
    let settled = super::settle(Kind::RAW, &stalls, freights, rules, None, false)?;
    let routes = settled.routes;
    let deals = settled.deals.map(|region| {
        let deal = region.deals[0];
        Deal {
            local: deal.local,
            imported: deal.imported,
            cheap: deal.cheap,
            freight: deal.freight,
            exported: region.exported,
            reason: deal.reason,
        }
    });
    Ok((deals, routes))
}

/// Bölgeler bir çizgi üzerindedir: 0–1–2–3–4–5; 6'ya yol yoktur. Taşıma
/// ücreti `FREIGHT`.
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

/// Kimsenin almak ya da satmak istemediği bölge.
const CALM: Stall = Stall {
    price: 400,
    stock: 1_300,
    order: Order {
        units: 1_000,
        budget: 10_000_000,
    },
    highest: 800,
};

fn settled(changes: &[(usize, Stall)]) -> ([Deal; N], Vec<Route>) {
    let mut stalls = [CALM; N];
    for (i, stall) in changes {
        stalls[*i] = *stall;
    }
    settle(
        &stalls,
        &freights(&rules(), FREIGHT).unwrap(),
        Some(&rules()),
    )
    .unwrap()
}

fn seller(price: u64, stock: u64) -> Stall {
    Stall {
        price,
        stock,
        ..CALM
    }
}

#[test]
fn transport_follows_the_shortest_path() {
    let mut rules = rules();
    let before = freights(&rules, FREIGHT).unwrap();
    assert_eq!((before[0][5], before[5][0]), (Some(50), Some(50)));
    assert_eq!((before[2][2], before[0][6]), (Some(0), None));
    rules.neighbors.push((Region::ALL[5], Region::ALL[0]));
    assert_eq!(freights(&rules, FREIGHT).unwrap()[1][5], Some(20));
}

/// Kıtlıkta ucuz alım yalnız yerel stoğun karşıladığı kısmın fark payıdır:
/// 1'in yerel stoğu 100, siparişi 1.000 (900 kıtlık); 0'ın malı 1'e 360'a gelir,
/// yerel fiyat 400, fark payı %20. Eskiden pay bütün siparişten (200) alınıp
/// yerel kısma (100) kırpılıyordu: küçük yerel satıcı %10'luk farkla bütün
/// satışını kaybediyordu (yeniden kurulan küçük tesis böyle batıyordu).
#[test]
fn a_small_local_seller_loses_only_the_gap_share_in_a_shortage() {
    let (deals, _) = settled(&[(0, seller(350, 9_000)), (1, seller(400, 100))]);
    let deal = deals[1];
    assert_eq!(deal.cheap, 20);
    assert_eq!(deal.local.units, 80);
    assert_eq!(deal.imported.units, 920);
    assert_eq!(deal.reason, TradeReason::Shortage);
}

/// 0'ın fiyatı 350; 1'e 360'a, 3'e 380'e gelir. 4'e 390, 5'e 400'dür.
#[test]
fn cheap_purchases_follow_the_price_gap() {
    let (deals, routes) = settled(&[(0, seller(350, 9_000))]);
    let cheap = deals.map(|deal| deal.cheap);
    assert_eq!(cheap, [0, 200, 150, 100, 50, 0, 0]);
    assert_eq!(deals[0].exported.units, 500);
    assert_eq!(deals[0].exported.paid, 500 * 350);
    assert_eq!((deals[1].freight, deals[2].freight), (2_000, 3_000));
    assert!(routes.iter().all(|route| route.kind == RouteKind::Cheap));
    // Kalan sipariş yerelden alınır.
    assert_eq!(deals[1].local.units, 800);
    let reasons = deals.map(|deal| deal.reason);
    assert_eq!(reasons[0], TradeReason::Local);
    assert_eq!(reasons[1], TradeReason::CheaperOutside);
    assert_eq!(reasons[5], TradeReason::TransportTooDear);
    // En çok dörtte biri alınır.
    assert_eq!(settled(&[(0, seller(200, 9_000))]).0[1].cheap, 250);
}

#[test]
fn a_shortage_is_filled_below_the_highest_price() {
    let short = Stall { stock: 400, ..CALM };
    let (deals, _) = settled(&[(1, short), (3, seller(500, 9_000))]);
    assert_eq!(deals[1].imported.units, 600);
    assert_eq!((deals[1].cheap, deals[1].local.units), (0, 400));
    assert_eq!(deals[1].reason, TradeReason::Shortage);
    let poor = |highest| Stall { highest, ..short };
    let units = |highest| {
        let (deals, _) = settled(&[(1, poor(highest)), (3, seller(500, 9_000))]);
        (deals[1].imported.units, deals[1].reason)
    };
    assert_eq!(units(520), (600, TradeReason::Shortage));
    assert_eq!(units(519), (0, TradeReason::NoSurplus));
    assert_eq!(units(405), (0, TradeReason::TransportTooDear));
}

/// Yerel sipariş ve yedek ayrılır; kalan, isteklere orantılı bölünür.
#[test]
fn a_seller_keeps_local_goods_and_shares_the_rest() {
    let short = |stock| Stall { stock, ..CALM };
    let (deals, _) = settled(&[(0, short(0)), (2, short(700)), (1, seller(400, 1_430))]);
    // Satılabilir 130; istekler 1.000 ve 300.
    assert_eq!(deals[0].imported.units, 100);
    assert_eq!(deals[2].imported.units, 30);
    assert_eq!(deals[1].local.units, 1_000);
    assert_eq!(deals[5].reason, TradeReason::Local);
}

/// Orta fiyatlı bölge ucuzdan alırken pahalıya satmaz.
#[test]
fn a_region_does_not_buy_and_sell_in_the_same_month() {
    let (deals, _) = settled(&[
        (0, seller(300, 9_000)),
        (1, seller(360, 9_000)),
        (2, seller(500, 1_300)),
    ]);
    assert!(deals[1].imported.units > 0);
    assert_eq!(deals[1].exported.units, 0);
    assert!(deals[2].imported.units > 0);
}

/// Kıtlığa satabilen bölge küçük bir ucuz alım için satışı bırakmaz (s13, ülke
/// senaryosunda gıdanın düşmesinin sebebi): 1, 0'dan 250 birim ucuz alabilir;
/// satılabilir stoğu 7.700, kıt 2'nin ondan istediği bundan büyük. 1 bu ay net
/// satıcıdır: almaz, 2'ye satar. Eskiden 250 birimlik istek 1'i alıcı yapıyor,
/// kıtlığa giden satışı kesiyordu. Kıtlık yokken 1 eskisi gibi alıcıdır.
#[test]
fn a_net_seller_keeps_selling_into_a_shortage() {
    let short = Stall { stock: 0, ..CALM };
    let (deals, _) = settled(&[(0, seller(300, 9_000)), (1, seller(360, 9_000)), (2, short)]);
    assert_eq!((deals[1].imported.units, deals[1].cheap), (0, 0));
    assert!(deals[1].exported.units > 0);
    // Yuvarlamadan artan bir birim satılmaz.
    assert_eq!(deals[2].imported.units, 999);
    let (calm, _) = settled(&[(0, seller(300, 9_000)), (1, seller(360, 9_000))]);
    assert_eq!((calm[1].cheap, calm[1].exported.units), (250, 0));
}

/// Parası olmayan ya da bir birim bile isteyemeyen bölge alıcı değildir;
/// üreticisinin satışını da durdurmaz. (s13: satılabilir stok 10, ucuz alım
/// isteği 25; eskiden stok 9.000'di, şimdi kıt 2'ye satan net satıcı olurdu.)
#[test]
fn a_region_that_cannot_buy_still_sells() {
    let short = Stall { stock: 0, ..CALM };
    let sold = |units, budget| {
        let middle = Stall {
            stock: 1_310,
            order: Order { units, budget },
            ..CALM
        };
        let (deals, _) = settled(&[(0, seller(385, 1_310)), (1, middle), (2, short)]);
        (
            deals[1].imported.units,
            deals[1].exported.units > 0,
            deals[1].reason,
        )
    };
    assert_eq!(sold(1_000, 0), (0, true, TradeReason::NoCash));
    assert_eq!(sold(10, 10_000), (0, true, TradeReason::TooSmall));
    assert!(!sold(1_000, 1_000_000).1);
}

/// Aynı stokla, varış fiyatı sınırdan uzak olan satıcı daha çok satar.
#[test]
fn cheaper_sellers_get_more_of_an_order() {
    let short = Stall { stock: 0, ..CALM };
    let (_, routes) = settled(&[(1, short), (0, seller(390, 9_000)), (2, seller(405, 9_000))]);
    let from = |i: usize| {
        let units = routes.iter().filter(|r| r.from == Region::ALL[i]);
        units.map(|r| r.units).sum::<u64>()
    };
    // Ağırlıklar 401 ve 386.
    assert_eq!((from(0), from(2)), (509, 490));
}

/// Aynı fiyatta, satılabilir malı çok olan bölge daha çok satar.
#[test]
fn sellers_with_more_goods_get_more_of_an_order() {
    let short = Stall { stock: 0, ..CALM };
    let (_, routes) = settled(&[(1, short), (0, seller(400, 9_000)), (2, seller(400, 5_000))]);
    let from = |i: usize| {
        let units = routes.iter().filter(|r| r.from == Region::ALL[i]);
        units.map(|r| r.units).sum::<u64>()
    };
    assert!(from(0) > from(2) && from(2) > 0, "{} {}", from(0), from(2));
}

/// 2 de alıcı olunca 1'in en pahalı satıcısı ucuzlar ve parası bir birime
/// yeter. Ama 1 bu ay satıcıdır, artık alamaz. (s13: 2'nin satılabilir stoğu
/// 100, ucuz alım isteği 250; net alıcıdır. Eskiden stok 9.000'di.)
#[test]
fn a_region_that_sells_cannot_start_buying() {
    let poor = Stall {
        stock: 9_000,
        order: Order {
            units: 1_000,
            budget: 370,
        },
        ..CALM
    };
    let short = Stall { stock: 0, ..CALM };
    let (deals, _) = settled(&[
        (0, seller(350, 9_000)),
        (1, poor),
        (2, seller(385, 1_400)),
        (3, short),
    ]);
    assert!(deals[2].imported.units > 0 && deals[1].exported.units > 0);
    assert_eq!(deals[1].imported.units, 0);
}

/// 6'ya yol yoktur.
#[test]
fn a_shortage_without_roads_is_not_blamed_on_transport() {
    let short = Stall { stock: 0, ..CALM };
    let (deals, _) = settled(&[(6, short), (0, seller(100, 9_000))]);
    assert_eq!(deals[6].reason, TradeReason::NoTrade);
}

/// Para önce ucuz alıma, sonra yerel alıma, en son kıtlığa gider.
#[test]
fn money_covers_local_goods_before_a_shortage() {
    let with = |budget| Stall {
        stock: 400,
        order: Order {
            units: 1_000,
            budget,
        },
        ..CALM
    };
    let bought = |budget| {
        let (deals, _) = settled(&[(1, with(budget)), (3, seller(500, 9_000))]);
        (
            deals[1].local.units,
            deals[1].imported.units,
            deals[1].reason,
        )
    };
    let (local, landed) = (400 * 400, 520);
    assert_eq!(
        bought(local + 10 * landed),
        (400, 10, TradeReason::Shortage)
    );
    assert_eq!(bought(local + landed - 1).1, 0);
    assert_eq!(bought(399), (0, 0, TradeReason::NoCash));
}

#[test]
fn without_trade_only_local_goods_are_bought() {
    let mut stalls = [CALM; N];
    stalls[0] = seller(1, 1_000_000);
    stalls[1].stock = 10;
    let (deals, routes) = settle(&stalls, &[[None; N]; N], None).unwrap();
    assert!(routes.is_empty());
    assert_eq!((deals[1].local.units, deals[1].imported.units), (10, 0));
}

prop_compose! {
    fn any_stall()(
        price in 0u64..1_000, stock in 0u64..5_000, units in 0u64..2_000,
        budget in 0u64..1_000_000, highest in 0u64..1_500,
    ) -> Stall {
        Stall { price, stock, order: Order { units, budget }, highest }
    }
}

proptest! {
    /// Para, sipariş, stok, fiyat ve tek yön kuralları her durumda tutar.
    #[test]
    fn every_deal_keeps_its_limits(
        stalls in prop::array::uniform7(any_stall()),
        freight in 0u64..200,
        reserve_bps in 0u32..20_000,
    ) {
        let rules = TradeRules { reserve_bps, ..rules() };
        let (deals, routes) =
            settle(&stalls, &freights(&rules, freight).unwrap(), Some(&rules)).unwrap();
        for (deal, stall) in deals.iter().zip(&stalls) {
            let units = deal.local.units + deal.imported.units;
            prop_assert!(units <= stall.order.units);
            let paid = deal.local.paid + deal.imported.paid + deal.freight;
            prop_assert!(paid <= stall.order.budget);
            prop_assert!(deal.local.units + deal.exported.units <= stall.stock);
            prop_assert!(deal.exported.units == 0 || deal.imported.units == 0);
            let kept = stall.order.units
                + stall.order.units * u64::from(reserve_bps) / 10_000;
            prop_assert!(
                deal.exported.units == 0 || stall.stock - deal.exported.units >= kept
            );
        }
        for route in routes {
            let to = &stalls[route.to.index()];
            let landed = route.price + route.freight;
            let is_fair = match route.kind {
                RouteKind::Cheap => landed < to.price,
                RouteKind::Shortage => landed <= to.highest,
            };
            prop_assert!(is_fair);
        }
    }

    /// Bölgeler yer değiştirince gönderiler de aynı şekilde yer değiştirir.
    #[test]
    fn region_order_does_not_matter(
        stalls in prop::array::uniform7(any_stall()),
        (a, b) in (0usize..N, 0usize..N),
    ) {
        let swap = |i: usize| if i == a { b } else if i == b { a } else { i };
        let first = rules();
        let second = TradeRules {
            neighbors: (first.neighbors.iter())
                .map(|(x, y)| (Region::ALL[swap(x.index())], Region::ALL[swap(y.index())]))
                .collect(),
            ..first.clone()
        };
        let swapped = std::array::from_fn(|i| stalls[swap(i)]);
        let left = settle(&stalls, &freights(&first, FREIGHT).unwrap(), Some(&first)).unwrap().0;
        let right = settle(&swapped, &freights(&second, FREIGHT).unwrap(), Some(&second)).unwrap().0;
        prop_assert!((0..N).all(|i| left[i] == right[swap(i)]));
    }
}

/// Yalnız yerel ticaret: `(sipariş, bütçe)` çiftlerine düşen miktarlar.
fn local_units(stock: u64, orders: &[(u64, u64)]) -> Vec<u64> {
    let buyers = (orders.iter().enumerate())
        .map(|(plant, (units, budget))| Buyer {
            plant,
            order: Order {
                units: *units,
                budget: *budget,
            },
            highest: 0,
        })
        .collect();
    let mut stalls: [super::Stall; N] = std::array::from_fn(|_| super::Stall {
        price: 10,
        stock: 0,
        buyers: Vec::new(),
    });
    stalls[0] = super::Stall {
        price: 10,
        stock,
        buyers,
    };
    let regions = (super::settle(Kind::RAW, &stalls, &Freights::default(), None, None, false))
        .unwrap()
        .deals;
    regions[0].deals.iter().map(|d| d.local.units).collect()
}

/// Stok yetmezse istekle orantılı bölünür; bölünemeyen birim satılmaz.
#[test]
fn plants_share_scarce_local_goods() {
    const RICH: u64 = 1_000_000;
    assert_eq!(local_units(500, &[(100, RICH), (300, RICH)]), [100, 300]);
    assert_eq!(local_units(100, &[(100, RICH), (300, RICH)]), [25, 75]);
    assert_eq!(local_units(101, &[(100, RICH), (100, RICH)]), [50, 50]);
    // Parası 20 birime yeten tesis, yalnız o kadarıyla paylaşıma girer.
    assert_eq!(local_units(60, &[(100, 200), (100, RICH)]), [10, 50]);
}

prop_compose! {
    fn any_market()(
        price in 0u64..1_000, stock in 0u64..5_000,
        orders in prop::collection::vec((0u64..2_000, 0u64..1_000_000, 0u64..1_500), 1..5),
    ) -> super::Stall {
        let buyers = (orders.into_iter().enumerate())
            .map(|(plant, (units, budget, highest))| {
                Buyer { plant, order: Order { units, budget }, highest }
            })
            .collect();
        super::Stall { price, stock, buyers }
    }
}

proptest! {
    /// Çok tesisle de para, sipariş ve stok aşılmaz; tesisin sırası sonucu değiştirmez.
    #[test]
    fn plant_order_does_not_matter(stalls in prop::array::uniform7(any_market())) {
        let (rules, freights) = (rules(), freights(&rules(), FREIGHT).unwrap());
        let play = |stalls: &[super::Stall; N]| {
            let settled = super::settle(Kind::RAW, stalls, &freights, Some(&rules), None, false).unwrap();
            (settled.deals, settled.routes)
        };
        let (regions, routes) = play(&stalls);
        for (region, stall) in regions.iter().zip(&stalls) {
            let local: u64 = region.deals.iter().map(|d| d.local.units).sum();
            prop_assert!(local + region.exported.units <= stall.stock);
            let imported: u64 = region.deals.iter().map(|d| d.imported.units).sum();
            prop_assert!(imported == 0 || region.exported.units == 0);
            for (deal, buyer) in region.deals.iter().zip(&stall.buyers) {
                prop_assert!(deal.local.units + deal.imported.units <= buyer.order.units);
                let paid = deal.local.paid + deal.imported.paid + deal.freight;
                prop_assert!(paid <= buyer.order.budget);
            }
        }
        let sent: u64 = routes.iter().map(|route| route.units).sum();
        let sold: u64 = regions.iter().map(|region| region.exported.units).sum();
        prop_assert_eq!(sent, sold);

        let mut reversed = stalls.clone();
        for stall in &mut reversed { stall.buyers.reverse(); }
        let mut other = play(&reversed).0;
        for region in &mut other { region.deals.reverse(); }
        prop_assert_eq!(regions, other);
    }
}

/// Kesilen kıtlık isteği yeri kalan satıcıya gider (`gaps`, pazar fiyatında):
/// 0 ve 2'nin stoğu yok, ikisi de 1.000 ister. 1 yakın ve ucuz ama satılabilir
/// stoğu 300; iki isteğin ondan payı 300'ü aşar, istekler kesilir. 4 pahalı ama
/// 5.000 satabilir. Yeniden dağıtımsız kesilen kısım kaybolur; dağıtımla 4'ten
/// gelir. Hiçbir satıcı satılabilir stoğundan fazla göndermez.
#[test]
fn a_cut_shortage_wish_goes_to_a_seller_with_room() {
    let mut stalls = [CALM; N];
    stalls[0] = seller(400, 0);
    stalls[1] = seller(400, 1_600);
    stalls[2] = seller(400, 0);
    stalls[4] = seller(700, 6_300);
    let stalls = stalls.map(|s| super::Stall {
        price: s.price,
        stock: s.stock,
        buyers: vec![Buyer {
            plant: 0,
            order: s.order,
            highest: s.highest,
        }],
    });
    let paths = freights(&rules(), FREIGHT).unwrap();
    let play = |refill| super::settle(Kind::RAW, &stalls, &paths, Some(&rules()), None, refill);
    let units = |routes: &[Route], pick: &dyn Fn(&Route) -> bool| -> u64 {
        routes.iter().filter(|r| pick(r)).map(|r| r.units).sum()
    };
    let to_buyers = |r: &Route| r.to == Region::ALL[0] || r.to == Region::ALL[2];
    let before = play(false).unwrap().routes;
    let after = play(true).unwrap().routes;
    let first = units(&before, &|r| r.from == Region::ALL[1]);
    assert!(
        (299..=300).contains(&first),
        "1 tükendi (yuvarlama artığı kalır)"
    );
    let (lost, got) = (units(&before, &to_buyers), units(&after, &to_buyers));
    assert!(
        lost < 1_950 && (1_990..=2_000).contains(&got),
        "{lost} → {got}"
    );
    assert!(units(&after, &|r| r.from == Region::ALL[1]) <= 300);
    assert!(units(&after, &|r| r.from == Region::ALL[4]) <= 5_000);
}
