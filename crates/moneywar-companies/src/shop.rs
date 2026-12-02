//! Aynı bölgedeki gıda tesislerinin müşteri payları, satışı ve ortalama fiyatı.
//!
//! Tesisler malı bölgenin dükkânına, dükkân hanelere satar. Dükkân kâr etmez;
//! yalnız tam bölünmeyen birkaç birimi sonraki aya taşır. Hiçbir hesapta
//! tesislerin listedeki yeri kullanılmaz.

use crate::{
    CompanyError,
    math::{add, mul, ratio, ratio_up, share, sum},
    rules::MarketRules,
};

/// Bir bölgedeki pay puanlarının başlangıçtaki toplamı.
pub(crate) const ALL_POINTS: u64 = 1_000_000_000_000;

/// Fiyat ağırlığı bunun kesridir; her çarpımdan sonra aynı ölçeğe indirilir,
/// böylece kuvvet büyüse de sayı büyümez.
const WEIGHT: u64 = 1 << 32;

/// Karekökten önce iş yeri sayısı bununla çarpılır.
const SIZE_SCALE: u64 = 10_000;

/// Müşterinin ay başında gördüğü tesis.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stand {
    pub points: u64,
    pub price: u64,
    pub stock: u64,
    /// Geçen ay stoğu kendi payına yetmedi.
    pub was_short: bool,
    /// Açık iş yerleri; büyük tesis daha çok müşteri çeker.
    pub capacity: u64,
}

/// Puanların bir kısmı fiyata ve tesisin büyüklüğüne göre yeniden seçer.
/// Seçenler şimdiki paylara bakmaz; yoksa müşterisi olmayan yeni tesis hiç
/// büyüyemezdi.
pub(crate) fn choose(stands: &[Stand], rules: &MarketRules) -> Result<Vec<u64>, CompanyError> {
    let open = || stands.iter().filter(|stand| stand.stock > 0);
    let points = || stands.iter().map(|stand| stand.points);
    let Some(lowest) = open().map(|stand| stand.price.max(1)).min() else {
        return Ok(points().collect());
    };
    let leaving = (stands.iter())
        .map(|stand| {
            let short = if stand.was_short { rules.short_bps } else { 0 };
            share(stand.points, rules.choose_bps + short)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let pool = sum(&leaving)?;
    let weights = (stands.iter())
        .map(|stand| {
            if stand.stock == 0 {
                return Ok(0);
            }
            let price = weight(lowest, stand.price.max(1), rules.price_power)?;
            mul(price, size_weight(stand.capacity)?)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let all = sum(&weights)?;
    (points().zip(leaving).zip(weights))
        .map(|((points, leaving), weight)| add(points - leaving, ratio(pool, weight, all)?))
        .collect()
}

/// Büyüklüğün ağırlığı: açık iş yerlerinin karekökü, yüzde bir duyarlıkla.
/// Tam orantı verimli tesisi tekele götürür; hiç bakmamak küçük tesise bedava
/// müşteri verir (`docs/company-rivals-plan.md`, giriş deneyi).
fn size_weight(capacity: u64) -> Result<u64, CompanyError> {
    Ok(mul(capacity.max(1), SIZE_SCALE)?.isqrt())
}

/// `(lowest / price)^power`; sonuç `WEIGHT`'i aşmaz.
fn weight(lowest: u64, price: u64, power: u32) -> Result<u64, CompanyError> {
    let part = ratio(lowest, WEIGHT, price)?;
    (0..power).try_fold(WEIGHT, |weight, _| ratio(weight, part, WEIGHT))
}

/// Hanelerin ödeyeceği ortalama fiyat: paylara göre fiyat − fiyat hesabının
/// beklenen satışa bölünmüş hâli. Tesis fiyatlarının dışına çıkmaz.
pub(crate) fn average_price(
    prices: &[(u64, u64)],
    units: u64,
    balance: i64,
) -> Result<u64, CompanyError> {
    let (lowest, highest) = prices
        .iter()
        .fold((u64::MAX, 0), |(low, high), (_, price)| {
            (low.min(*price), high.max(*price))
        });
    let all: u128 = prices.iter().map(|(points, _)| u128::from(*points)).sum();
    let units = u128::from(units.max(1));
    let sum = (prices.iter())
        .map(|(points, price)| u128::from(*points) * u128::from(*price))
        .sum::<u128>();
    let due = (sum.checked_mul(units))
        .and_then(|due| due.checked_div(all))
        .and_then(|due| i128::try_from(due).ok())
        .ok_or(CompanyError::Overflow)?;
    let units = i128::try_from(units).map_err(|_| CompanyError::Overflow)?;
    let average = (due - i128::from(balance) + units / 2).div_euclid(units);
    u64::try_from(average.clamp(lowest.into(), highest.into())).map_err(|_| CompanyError::Overflow)
}

/// Bir tesisten istenen ve dükkâna verdiği mal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Delivery {
    /// Kendi payından istenen.
    pub asked: u64,
    /// Başkasının eksiği için ayrıca verilen.
    pub extra: u64,
    pub given: u64,
    /// Stok, tesisin aşağı yuvarlanmış payına yetmedi. Yukarı yuvarlamanın
    /// istediği fazladan bir birim eksik sayılmaz.
    pub is_short: bool,
}

impl Delivery {
    /// Tesisin öğreneceği talep. Başkasından karşılanamayan istek sayılmaz.
    pub(crate) fn demand(&self) -> Result<u64, CompanyError> {
        add(self.asked, self.extra)
    }
}

/// Bir aylık gıda pazarı.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Trade {
    pub deliveries: Vec<Delivery>,
    /// Hanelerin aldığı ve dükkânda kalan.
    pub sold: u64,
    pub left: u64,
}

/// `plants`, tesislerin `(puan, stok)` çiftleridir; `shop`, dükkânda kalandır.
/// Paylar yukarı yuvarlanır, bu yüzden stok yettikçe talep hep karşılanır.
pub(crate) fn deliver(
    demand: u64,
    shop: u64,
    plants: &[(u64, u64)],
) -> Result<Trade, CompanyError> {
    let needed = demand.saturating_sub(shop);
    let all = plants.iter().try_fold(0, |sum, (p, _)| add(sum, *p))?;
    let asked = (plants.iter())
        .map(|(points, _)| ratio_up(needed, *points, all))
        .collect::<Result<Vec<_>, _>>()?;
    let first: Vec<u64> = (asked.iter().zip(plants))
        .map(|(asked, (_, stock))| *asked.min(stock))
        .collect();
    let missing = needed.saturating_sub(sum(&first)?);
    let spare: Vec<u64> = (plants.iter().zip(&first))
        .map(|((_, stock), given)| stock - given)
        .collect();
    let all_spare = sum(&spare)?;
    let deliveries = (asked.into_iter().zip(first).zip(spare).zip(plants))
        .map(|(((asked, first), spare), (points, stock))| {
            let extra = match spare {
                0 => 0,
                _ => ratio_up(missing, spare, all_spare)?.min(spare),
            };
            Ok(Delivery {
                asked,
                extra,
                given: add(first, extra)?,
                is_short: *stock < ratio(needed, *points, all)?,
            })
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let goods = (deliveries.iter()).try_fold(shop, |sum, d| add(sum, d.given))?;
    let sold = demand.min(goods);
    Ok(Trade {
        deliveries,
        sold,
        left: goods - sold,
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const HALF: u64 = ALL_POINTS / 2;

    fn rules() -> MarketRules {
        MarketRules {
            choose_bps: 200,
            short_bps: 1_000,
            price_power: 8,
            plants: Vec::new(),
        }
    }

    const fn stand(points: u64, price: u64) -> Stand {
        Stand {
            points,
            price,
            stock: 100,
            was_short: false,
            capacity: 100,
        }
    }

    /// D2a: seçenler büyüklüğün kareköküyle çekilir; dört kat büyük tesis iki kat.
    #[test]
    fn bigger_plants_draw_more_by_the_square_root() {
        let sized = |capacity| Stand {
            capacity,
            ..stand(HALF, 1_000)
        };
        let points = choose(&[sized(400), sized(100)], &rules()).unwrap();
        let pool = ALL_POINTS / 50;
        assert_eq!(points[0] - HALF * 49 / 50, pool * 2 / 3);
        assert_eq!(points.iter().sum::<u64>(), ALL_POINTS - 1);
        // Eşit tesislerde büyüklük hiçbir şeyi değiştirmez.
        let equal = choose(&[sized(7), sized(7)], &rules()).unwrap();
        assert_eq!(equal, vec![HALF, HALF]);
        // Stoksuz tesis büyük de olsa seçilmez.
        let empty = Stand {
            stock: 0,
            ..sized(10_000)
        };
        let points = choose(&[empty, sized(1)], &rules()).unwrap();
        assert_eq!(points, vec![HALF * 49 / 50, HALF + HALF / 50]);
    }

    /// Plandaki kâğıt örnekler.
    #[test]
    fn the_shop_keeps_only_the_rounding() {
        let trade = |shop, stocks: [u64; 2]| {
            let t = deliver(101, shop, &stocks.map(|stock| (HALF, stock))).unwrap();
            let given: Vec<u64> = t.deliveries.iter().map(|d| d.given).collect();
            (given, t.sold, t.left)
        };
        assert_eq!(trade(0, [150, 150]), (vec![51, 51], 101, 1));
        assert_eq!(trade(1, [150, 150]), (vec![50, 50], 101, 0));
        assert_eq!(trade(0, [30, 100]), (vec![30, 71], 101, 0));
        assert_eq!(trade(0, [30, 30]), (vec![30, 30], 60, 0));
    }

    #[test]
    fn demand_is_the_own_share_plus_what_was_given_for_others() {
        let t = deliver(101, 0, &[(HALF, 30), (HALF, 60)]).unwrap();
        let demand = |i: usize| t.deliveries[i].demand().unwrap();
        // İkincinin karşılayamadığı 11 birim ondan istenmiş sayılmaz.
        assert_eq!((demand(0), demand(1)), (51, 60));
    }

    #[test]
    fn a_cheaper_plant_slowly_gains_customers() {
        let mut points = vec![HALF, HALF];
        for _ in 0..60 {
            let stands = [stand(points[0], 950), stand(points[1], 1_000)];
            let next = choose(&stands, &rules()).unwrap();
            assert!(next[0] - points[0] < ALL_POINTS * 3 / 100);
            points = next;
        }
        // Yalnız kuralla hesaplanan %57,1.
        let part = points[0] * 1_000 / (points[0] + points[1]);
        assert_eq!(part, 571);
    }

    /// 101'in yarısı 50,5'tir: 50 stok yeter sayılır, 49 sayılmaz.
    #[test]
    fn rounding_up_does_not_make_a_plant_short() {
        let short = |demand, stocks: [u64; 2]| {
            let trade = deliver(demand, 0, &stocks.map(|stock| (HALF, stock))).unwrap();
            (trade.sold, [0, 1].map(|i| trade.deliveries[i].is_short))
        };
        assert_eq!(short(101, [51, 50]), (101, [false, false]));
        assert_eq!(short(101, [52, 49]), (101, [false, true]));
        assert_eq!(short(100, [51, 49]), (100, [false, true]));
    }

    #[test]
    fn empty_plants_lose_customers_but_nobody_moves_when_all_are_empty() {
        let mut stands = [stand(HALF, 1_000); 2];
        stands[0].stock = 0;
        stands[0].was_short = true;
        // Birinin %12'si ve diğerinin %2'si, stoğu olana gider.
        let moved = HALF / 100 * 12;
        let next = choose(&stands, &rules()).unwrap();
        assert_eq!(next, [HALF - moved, HALF + moved]);
        stands[1].stock = 0;
        assert_eq!(choose(&stands, &rules()).unwrap(), [HALF, HALF]);
    }

    /// Müşterisi olmayan yeni tesis de seçilir.
    #[test]
    fn a_new_plant_can_get_its_first_customers() {
        let stands = [HALF, HALF, 0].map(|points| stand(points, 1_000));
        let points = choose(&stands, &rules()).unwrap();
        assert_eq!(points[2], ALL_POINTS / 50 / 3);
    }

    #[test]
    fn weights_follow_the_price_and_never_overflow() {
        assert_eq!(weight(1_000, 1_000, 32).unwrap(), WEIGHT);
        assert_eq!(weight(500, 1_000, 8).unwrap(), WEIGHT / 256);
        assert_eq!(weight(1, u64::MAX, 32).unwrap(), 0);
        assert_eq!(weight(u64::MAX, u64::MAX, 32).unwrap(), WEIGHT);
    }

    #[test]
    fn the_price_account_is_closed_by_the_next_average() {
        let price = |balance| average_price(&[(HALF, 900), (HALF, 1_100)], 100, balance).unwrap();
        assert_eq!(price(0), 1_000);
        assert_eq!((price(500), price(-500)), (995, 1_005));
        assert_eq!((price(50_000), price(-50_000)), (900, 1_100));
        assert_eq!(average_price(&[(1, 700)], 0, -9).unwrap(), 700);
        let weighted = average_price(&[(3, 1_000), (1, 2_000)], 10, 0);
        assert_eq!(weighted.unwrap(), 1_250);
    }

    fn any_plants() -> impl Strategy<Value = Vec<(u64, u64)>> {
        prop::collection::vec((0..ALL_POINTS, 0u64..5_000), 1..8)
            .prop_filter("puan olmalı", |plants| plants.iter().any(|p| p.0 > 0))
    }

    proptest! {
        #[test]
        fn goods_are_kept_and_every_order_gives_the_same_result(
            plants in any_plants(), demand in 0u64..20_000, shop in 0u64..7,
        ) {
            let trade = deliver(demand, shop, &plants).unwrap();
            let stock: u64 = plants.iter().map(|p| p.1).sum();
            let given: u64 = trade.deliveries.iter().map(|d| d.given).sum();
            prop_assert_eq!(trade.sold, demand.min(shop + stock));
            prop_assert_eq!(shop + given, trade.sold + trade.left);
            prop_assert!(trade.left < (plants.len() as u64).max(shop + 1));
            for (d, (_, stock)) in trade.deliveries.iter().zip(&plants) {
                prop_assert!(d.given <= *stock && d.given <= d.demand().unwrap());
                prop_assert!(d.extra == 0 || d.given == d.asked + d.extra);
            }
            let reversed: Vec<_> = plants.iter().rev().copied().collect();
            let mut other = deliver(demand, shop, &reversed).unwrap();
            other.deliveries.reverse();
            prop_assert_eq!(trade, other);
        }

        #[test]
        fn points_are_never_created_and_order_does_not_matter(
            plants in any_plants(),
            prices in prop::array::uniform7(0u64..5_000_000),
            short in prop::array::uniform7(any::<bool>()),
            (choose_bps, short_bps) in (1u32..=5_000, 0u32..=5_000),
            price_power in 0u32..=32,
        ) {
            let rules = MarketRules { choose_bps, short_bps, price_power, plants: Vec::new() };
            let mut stands: Vec<Stand> = (plants.iter().zip(prices).zip(short))
                .map(|((&(points, stock), price), was_short)| {
                    Stand { points, price, stock, was_short, capacity: 100 }
                })
                .collect();
            let before: u64 = plants.iter().map(|p| p.0).sum();
            let points = choose(&stands, &rules).unwrap();
            let after: u64 = points.iter().sum();
            prop_assert!(after <= before && before - after < plants.len() as u64);
            stands.reverse();
            let mut other = choose(&stands, &rules).unwrap();
            other.reverse();
            prop_assert_eq!(points, other);
        }
    }
}
