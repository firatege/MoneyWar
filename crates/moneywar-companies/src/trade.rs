//! Bölgeler arası ham madde ticareti.
//!
//! Bütün kararlar ay başındaki aynı fiyat ve stoklarla, aynı anda verilir.
//! Yalnız ham madde şirketleri satar; gıda şirketi aldığını yalnız kullanır.
//! Bu yüzden mal bölgeler arasında dönüp dolaşamaz. Bölgenin sırası ya da
//! kimliği kullanılmaz; yuvarlamadan artan birimler satılmaz.

use moneywar_society::Region;
use serde::{Serialize, Serializer};

use crate::{
    CompanyError,
    market::{Order, Purchase, buy},
    math::{BPS, add, mul, ratio, share},
    rules::TradeRules,
};

const N: usize = Region::COUNT;

/// Bölgeler arasındaki birim taşıma ücreti; yol yoksa `None`.
pub(crate) type Freights = [[Option<u64>; N]; N];

/// Bir gönderinin nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteKind {
    /// Taşıma dahil, yerel ham maddeden ucuz.
    Cheap,
    /// Yerel ham madde siparişe yetmiyor.
    Shortage,
}

/// Bir ayda bir bölgeden diğerine giden ham madde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Route {
    #[serde(serialize_with = "region_name")]
    pub from: Region,
    #[serde(serialize_with = "region_name")]
    pub to: Region,
    pub kind: RouteKind,
    pub units: u64,
    /// Satıcıya ve taşımacıya birim başına ödenen.
    pub price: u64,
    pub freight: u64,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
fn region_name<S: Serializer>(region: &Region, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(region.name())
}

/// Gıda şirketinin bu ayki ham maddesinin nereden geldiği ve nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeReason {
    /// Yerel ham madde yeterli, başka bölgede de daha ucuzu yok.
    Local,
    CheaperOutside,
    Shortage,
    /// Fiyat, taşıma ücretiyle birlikte sınırı aşıyor.
    TransportTooDear,
    /// Uygun fiyatlı bölgelerin satabileceği kadar stoğu yok.
    NoSurplus,
    NoCash,
    /// İstenen ya da pay edilen miktar bir birimi bulmuyor.
    TooSmall,
    /// Kıtlık var ama ticaret kapalı ya da başka bölgeye yol yok.
    NoTrade,
}

impl TradeReason {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Local => "yerel ham madde uygun",
            Self::CheaperOutside => "dışarısı daha ucuz",
            Self::Shortage => "yerel ham madde yetmiyor",
            Self::TransportTooDear => "fark taşımaya yetmiyor",
            Self::NoSurplus => "satılabilir stok yok",
            Self::NoCash => "para yetmiyor",
            Self::TooSmall => "miktar çok küçük",
            Self::NoTrade => "başka bölgeyle ticaret yok",
        }
    }
}

/// Bir bölgenin ay başındaki ham madde fiyatı ve stoğu, gıda şirketinin
/// siparişi ve kıtlıkta ödeyebileceği en yüksek fiyat.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stall {
    pub price: u64,
    pub stock: u64,
    pub order: Order,
    pub highest: u64,
}

/// Bir bölgenin bu ayki bütün alım satımı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deal {
    pub local: Purchase,
    /// Dışarıdan alınan, satıcılara ödenen ve bunun ucuz alım kısmı.
    pub imported: Purchase,
    pub cheap: u64,
    pub freight: u64,
    pub exported: Purchase,
    pub reason: TradeReason,
}

/// Komşular arasında bir adım sayarak en kısa yolların ücreti.
pub(crate) fn freights(rules: &TradeRules) -> Result<Freights, CompanyError> {
    let mut steps = [[None; N]; N];
    for (i, row) in steps.iter_mut().enumerate() {
        row[i] = Some(0);
    }
    for (a, b) in &rules.neighbors {
        steps[a.index()][b.index()] = Some(1);
        steps[b.index()][a.index()] = Some(1);
    }
    for middle in 0..N {
        let last = steps;
        steps = std::array::from_fn(|from| {
            std::array::from_fn(|to| {
                let through = (last[from][middle].zip(last[middle][to])).map(|(a, b)| a + b);
                last[from][to].into_iter().chain(through).min()
            })
        });
    }
    let mut result = [[None; N]; N];
    for (from, row) in steps.iter().enumerate() {
        for (to, count) in row.iter().enumerate() {
            result[from][to] = count.map(|c| mul(c, rules.freight)).transpose()?;
        }
    }
    Ok(result)
}

/// Bir alıcının bir nedenle istediği miktar ve kabul ettiği en yüksek varış fiyatı.
#[derive(Debug, Clone, Copy)]
struct Claim {
    to: usize,
    kind: RouteKind,
    limit: u64,
    units: u64,
}

/// Ay içinde değişmeyen pazar.
struct Market<'a> {
    stalls: &'a [Stall; N],
    freights: &'a Freights,
    /// Yerel sipariş ve yedek ayrıldıktan sonra satılabilecek stok.
    offers: [u64; N],
    /// Yalnız bu bölgeler dışarıdan alabilir; onların `offers` değeri sıfırdır.
    buyers: [bool; N],
}

impl Market<'_> {
    /// Varış fiyatı; satıcı alıcının kendisiyse ya da yol yoksa `None`.
    fn landed(&self, from: usize, to: usize) -> Option<u64> {
        let freight = self.freights[from][to].filter(|_| from != to)?;
        self.stalls[from].price.checked_add(freight)
    }

    /// Fiyatı uygun ve satılabilir stoğu olan satıcılar, varış fiyatıyla.
    fn sellers(&self, to: usize, limit: u64) -> impl Iterator<Item = (usize, u64)> {
        (0..N)
            .filter(|from| self.offers[*from] > 0)
            .filter_map(move |from| Some((from, self.landed(from, to)?)))
            .filter(move |(_, landed)| *landed <= limit)
    }

    /// Ucuz alım varış fiyatı yerel fiyattan düşük olmalıdır.
    fn cheap_limit(&self, to: usize) -> Option<u64> {
        self.stalls[to].price.checked_sub(1)
    }

    fn shortage(&self, to: usize) -> u64 {
        let stall = &self.stalls[to];
        stall.order.units.saturating_sub(stall.stock)
    }

    /// Önce ucuz alıma, sonra yerel alıma, en son kıtlık alımına para ayrılır.
    /// Her istek, uygun satıcıların en pahalısına yetecek kadardır.
    fn claims(&self, to: usize, rules: &TradeRules) -> Result<[Option<Claim>; 2], CompanyError> {
        let Stall {
            price,
            order,
            highest,
            ..
        } = self.stalls[to];
        let shortage = self.shortage(to);
        let wanted = self.cheap_units(to, rules)?.min(order.units - shortage);
        let limit = self.cheap_limit(to).unwrap_or(0);
        let (cheap, cost) = self.affordable(to, limit, wanted, order.budget)?;
        let budget = order.budget - cost;
        let local = mul(order.units - shortage - cheap, price)?;
        let budget = budget.saturating_sub(local);
        let (needed, _) = self.affordable(to, highest, shortage, budget)?;
        let claim = |kind, limit, units| {
            (units > 0).then_some(Claim {
                to,
                kind,
                limit,
                units,
            })
        };
        Ok([
            claim(RouteKind::Cheap, limit, cheap),
            claim(RouteKind::Shortage, highest, needed),
        ])
    }

    /// Siparişin, fiyat farkıyla orantılı kısmı. Fark küçülünce ticaret de
    /// azalır; birden açılıp kapanmaz.
    fn cheap_units(&self, to: usize, rules: &TradeRules) -> Result<u64, CompanyError> {
        let price = self.stalls[to].price;
        let best = (self.cheap_limit(to))
            .and_then(|limit| self.sellers(to, limit).map(|(_, landed)| landed).min());
        let Some(best) = best else {
            return Ok(0);
        };
        let gap = ratio(price - best, rules.gap_use_bps.into(), price)?;
        let part = gap.min(rules.max_cheap_bps.into());
        ratio(self.stalls[to].order.units, part, u64::from(BPS))
    }

    /// Paranın yettiği miktar ve bunun en yüksek bedeli.
    fn affordable(
        &self,
        to: usize,
        limit: u64,
        units: u64,
        budget: u64,
    ) -> Result<(u64, u64), CompanyError> {
        let Some(dearest) = self.sellers(to, limit).map(|(_, landed)| landed).max() else {
            return Ok((0, 0));
        };
        let units = units.min(budget.checked_div(dearest).unwrap_or(u64::MAX));
        Ok((units, mul(units, dearest)?))
    }

    /// İsteği, satılabilir stok × (sınır − varış fiyatı + 1) ağırlığıyla böler.
    fn wishes(&self, claim: &Claim) -> Result<[u64; N], CompanyError> {
        let mut weights = [0; N];
        for (from, landed) in self.sellers(claim.to, claim.limit) {
            weights[from] = mul(self.offers[from], add(claim.limit - landed, 1)?)?;
        }
        let total = (weights.iter()).try_fold(0, |sum, weight| add(sum, *weight))?;
        let mut wishes = [0; N];
        for (wish, weight) in wishes.iter_mut().zip(weights) {
            *wish = ratio(claim.units, weight, total)?;
        }
        Ok(wishes)
    }

    /// `imports`, ucuz olduğu ve yetmediği için gelen miktarlardır.
    fn reason(
        &self,
        to: usize,
        imports: [u64; 2],
        rules: Option<&TradeRules>,
    ) -> Result<TradeReason, CompanyError> {
        let shortage = self.shortage(to);
        Ok(match (imports, rules) {
            ([_, needed], _) if needed > 0 => TradeReason::Shortage,
            ([cheap, _], _) if cheap > 0 => TradeReason::CheaperOutside,
            (_, Some(rules)) => self.obstacle(to, shortage, rules)?,
            (_, None) if shortage > 0 => TradeReason::NoTrade,
            (_, None) => TradeReason::Local,
        })
    }

    /// Dışarıdan neden hiç alınmadı?
    fn obstacle(
        &self,
        to: usize,
        shortage: u64,
        rules: &TradeRules,
    ) -> Result<TradeReason, CompanyError> {
        let limits = [
            self.cheap_limit(to),
            (shortage > 0).then_some(self.stalls[to].highest),
        ];
        let limit = limits.into_iter().flatten().max().unwrap_or(0);
        let others = || (0..N).filter(|from| *from != to);
        let has_seller = |limit| self.sellers(to, limit).next().is_some();
        Ok(if self.stalls[to].order.units == 0 {
            TradeReason::Local
        } else if has_seller(limit) {
            let wanted = self.cheap_units(to, rules)? > 0
                || (shortage > 0 && has_seller(self.stalls[to].highest));
            if wanted && self.claims(to, rules)?.iter().all(Option::is_none) {
                TradeReason::NoCash
            } else {
                TradeReason::TooSmall
            }
        } else if others().any(|from| self.landed(from, to).is_some_and(|l| l <= limit)) {
            TradeReason::NoSurplus
        } else if shortage > 0 && others().all(|from| self.landed(from, to).is_none()) {
            TradeReason::NoTrade
        } else if shortage > 0 || others().any(|from| self.stalls[from].price <= limit) {
            TradeReason::TransportTooDear
        } else {
            TradeReason::Local
        })
    }
}

/// Bütün bölgelerin alım satımı ve bölgeler arası gönderiler.
pub(crate) fn settle(
    stalls: &[Stall; N],
    freights: &Freights,
    rules: Option<&TradeRules>,
) -> Result<([Deal; N], Vec<Route>), CompanyError> {
    let Some(rules) = rules else {
        let market = Market {
            stalls,
            freights: &[[None; N]; N],
            offers: [0; N],
            buyers: [false; N],
        };
        return Ok((deals(&market, &[], None)?, Vec::new()));
    };
    let mut offers = [0; N];
    for (offer, stall) in offers.iter_mut().zip(stalls) {
        let kept = add(
            stall.order.units,
            share(stall.order.units, rules.reserve_bps)?,
        )?;
        *offer = stall.stock.saturating_sub(kept);
    }
    let open = Market {
        stalls,
        freights,
        offers,
        buyers: [true; N],
    };
    // Dışarıdan en az bir birim isteyebilen bölge o ay satmaz, diğerleri almaz.
    let mut buyers = [false; N];
    for (to, is_buyer) in buyers.iter_mut().enumerate() {
        *is_buyer = open.claims(to, rules)?.iter().any(Option::is_some);
    }
    let market = Market {
        offers: std::array::from_fn(|i| if buyers[i] { 0 } else { offers[i] }),
        buyers,
        ..open
    };
    let routes = ship(&market, rules)?;
    Ok((deals(&market, &routes, Some(rules))?, routes))
}

/// İstekler bir satıcının stoğunu aşarsa hepsi aynı oranda azalır.
fn ship(market: &Market, rules: &TradeRules) -> Result<Vec<Route>, CompanyError> {
    let mut wishes = Vec::new();
    for to in (0..N).filter(|to| market.buyers[*to]) {
        for claim in market.claims(to, rules)?.into_iter().flatten() {
            wishes.push((claim, market.wishes(&claim)?));
        }
    }
    let mut routes = Vec::new();
    for from in 0..N {
        let offer = market.offers[from];
        let total = (wishes.iter()).try_fold(0, |sum, (_, wish)| add(sum, wish[from]))?;
        for (claim, wish) in &wishes {
            let units = if total > offer {
                ratio(wish[from], offer, total)?
            } else {
                wish[from]
            };
            if let Some(freight) = market.freights[from][claim.to].filter(|_| units > 0) {
                routes.push(Route {
                    from: Region::ALL[from],
                    to: Region::ALL[claim.to],
                    kind: claim.kind,
                    units,
                    price: market.stalls[from].price,
                    freight,
                });
            }
        }
    }
    Ok(routes)
}

/// Gönderilerin miktarı, satıcılara ve taşımacıya ödenen para.
fn total<'a>(mut routes: impl Iterator<Item = &'a Route>) -> Result<(u64, u64, u64), CompanyError> {
    routes.try_fold((0, 0, 0), |(units, paid, freight), route| {
        Ok((
            add(units, route.units)?,
            add(paid, mul(route.units, route.price)?)?,
            add(freight, mul(route.units, route.freight)?)?,
        ))
    })
}

/// Gönderilerden sonra siparişin kalanı, kalan para ve stokla yerelden alınır.
fn deals(
    market: &Market,
    routes: &[Route],
    rules: Option<&TradeRules>,
) -> Result<[Deal; N], CompanyError> {
    let mut result = Vec::with_capacity(N);
    for (i, stall) in market.stalls.iter().enumerate() {
        let region = Region::ALL[i];
        let into = || routes.iter().filter(move |r| r.to == region);
        let (units, paid, freight) = total(into())?;
        let imported = Purchase { units, paid };
        let (cheap, ..) = total(into().filter(|r| r.kind == RouteKind::Cheap))?;
        let (units, money, _) = total(routes.iter().filter(|r| r.from == region))?;
        let budget = (stall.order.budget.checked_sub(add(paid, freight)?)).ok_or(
            CompanyError::Inconsistent("kasa bölgeler arası alıma yetmiyor"),
        )?;
        let rest = Order {
            units: (stall.order.units.checked_sub(imported.units))
                .ok_or(CompanyError::Inconsistent("alım siparişten fazla"))?,
            budget,
        };
        let left = (stall.stock.checked_sub(units))
            .ok_or(CompanyError::Inconsistent("satış stoktan fazla"))?;
        result.push(Deal {
            local: buy(&rest, stall.price, left)?,
            imported,
            cheap,
            freight,
            exported: Purchase { units, paid: money },
            reason: market.reason(i, [cheap, imported.units - cheap], rules)?,
        });
    }
    (result.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı yanlış"))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Bölgeler bir çizgi üzerindedir: 0–1–2–3–4–5; 6'ya yol yoktur.
    fn rules() -> TradeRules {
        let all = Region::ALL;
        TradeRules {
            neighbors: (0..5).map(|i| (all[i], all[i + 1])).collect(),
            freight: 10,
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
        settle(&stalls, &freights(&rules()).unwrap(), Some(&rules())).unwrap()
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
        let before = freights(&rules).unwrap();
        assert_eq!((before[0][5], before[5][0]), (Some(50), Some(50)));
        assert_eq!((before[2][2], before[0][6]), (Some(0), None));
        rules.neighbors.push((Region::ALL[5], Region::ALL[0]));
        assert_eq!(freights(&rules).unwrap()[1][5], Some(20));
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

    /// Parası olmayan ya da bir birim bile isteyemeyen bölge alıcı değildir;
    /// üreticisinin satışını da durdurmaz.
    #[test]
    fn a_region_that_cannot_buy_still_sells() {
        let short = Stall { stock: 0, ..CALM };
        let sold = |units, budget| {
            let middle = Stall {
                stock: 9_000,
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
    /// yeter. Ama 1 bu ay satıcıdır, artık alamaz.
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
            (2, seller(385, 9_000)),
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
            let rules = TradeRules { freight, reserve_bps, ..rules() };
            let (deals, routes) =
                settle(&stalls, &freights(&rules).unwrap(), Some(&rules)).unwrap();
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
            let left = settle(&stalls, &freights(&first).unwrap(), Some(&first)).unwrap().0;
            let right = settle(&swapped, &freights(&second).unwrap(), Some(&second)).unwrap().0;
            prop_assert!((0..N).all(|i| left[i] == right[swap(i)]));
        }
    }
}
