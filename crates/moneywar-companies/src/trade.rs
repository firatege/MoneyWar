//! Bölgeler arası ham madde ticareti.
//!
//! Bütün kararlar ay başındaki aynı fiyat ve stoklarla, aynı anda verilir.
//! Alıcılar gıda tesisleridir; aldıklarını yalnız kullanırlar. Yalnız ham madde
//! şirketleri satar, bu yüzden mal bölgeler arasında dönüp dolaşamaz. Bölgenin
//! ya da tesisin sırası kullanılmaz; yuvarlamadan artan birimler satılmaz.

use moneywar_society::Region;
use serde::{Serialize, Serializer};

use crate::{
    CompanyError, Kind,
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

/// Bir ayda bir bölgeden diğerine giden mal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Route {
    /// Giden mal: onu üreten türün numarası.
    pub good: Kind,
    #[serde(serialize_with = "region_name")]
    pub from: Region,
    #[serde(serialize_with = "region_name")]
    pub to: Region,
    /// Alan tesisin bölgesindeki sırası (`Local.facilities` ve ayın tesis
    /// kayıtlarındaki yeri). Alınan girdi, bu tesisin türünün `good` girdisidir;
    /// bir tür bir malı en çok bir girdisinde kullanır.
    pub plant: usize,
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

/// Bir tesisin bu ayki ham maddesinin nereden geldiği ve nedeni.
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

/// Malı girdi olarak kullanan bir tesisin siparişi ve kıtlıkta ödeyebileceği en
/// yüksek fiyat. `plant`, tesisin bölgesindeki sırasıdır; gönderiler ve alım bu
/// sırayla tesise bağlanır (alıcıların listedeki yeri kullanılmaz).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Buyer {
    pub plant: usize,
    pub order: Order,
    pub highest: u64,
}

/// Bir bölgenin ay başındaki ham madde fiyatı ve stoğu, tesislerinin siparişleri.
#[derive(Debug, Clone)]
pub(crate) struct Stall {
    pub price: u64,
    pub stock: u64,
    pub buyers: Vec<Buyer>,
}

impl Stall {
    fn ordered(&self) -> Result<u64, CompanyError> {
        (self.buyers.iter()).try_fold(0, |sum, buyer| add(sum, buyer.order.units))
    }
}

/// Bir tesisin bu ayki, bir malın bütün alımı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deal {
    /// Alan tesisin bölgesindeki sırası (`Buyer.plant`) ve sipariş ettiği.
    pub plant: usize,
    pub ordered: u64,
    pub local: Purchase,
    /// Dışarıdan alınan, satıcılara ödenen ve bunun ucuz alım kısmı.
    pub imported: Purchase,
    pub cheap: u64,
    pub freight: u64,
    pub reason: TradeReason,
}

/// Bir bölgenin bu ayki, bir malın alım satımı; `deals` alıcıların sırasındadır.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RegionDeal {
    pub deals: Vec<Deal>,
    pub exported: Purchase,
}

/// Komşular arasında bir adım sayarak en kısa yolların ücreti; `freight`, malın
/// bir adım taşınma ücreti.
pub(crate) fn freights(rules: &TradeRules, freight: u64) -> Result<Freights, CompanyError> {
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
            result[from][to] = count.map(|c| mul(c, freight)).transpose()?;
        }
    }
    Ok(result)
}

/// Bir alıcının bir nedenle istediği miktar ve kabul ettiği en yüksek varış fiyatı.
#[derive(Debug, Clone, Copy)]
struct Claim {
    to: usize,
    plant: usize,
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

    /// Siparişin, yerel stoktan düşen payla karşılanamayan kısmı. Stok,
    /// siparişlerle orantılı bölünür.
    fn shortage(&self, to: usize, buyer: &Buyer) -> Result<u64, CompanyError> {
        let stall = &self.stalls[to];
        let (units, ordered) = (buyer.order.units, stall.ordered()?);
        if ordered <= stall.stock {
            return Ok(0);
        }
        Ok(units - ratio(stall.stock, units, ordered)?)
    }

    /// Önce ucuz alıma, sonra yerel alıma, en son kıtlık alımına para ayrılır.
    /// Her istek, uygun satıcıların en pahalısına yetecek kadardır.
    fn claims(
        &self,
        (to, plant): (usize, usize),
        buyer: &Buyer,
        rules: &TradeRules,
    ) -> Result<[Option<Claim>; 2], CompanyError> {
        let Buyer { order, highest, .. } = *buyer;
        let shortage = self.shortage(to, buyer)?;
        let wanted = (self.cheap_units(to, buyer, rules)?).min(order.units - shortage);
        let limit = self.cheap_limit(to).unwrap_or(0);
        let (cheap, cost) = self.affordable(to, limit, wanted, order.budget)?;
        let budget = order.budget - cost;
        let local = mul(order.units - shortage - cheap, self.stalls[to].price)?;
        let budget = budget.saturating_sub(local);
        let (needed, _) = self.affordable(to, highest, shortage, budget)?;
        let claim = |kind, limit, units| {
            (units > 0).then_some(Claim {
                to,
                plant,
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

    /// Bölgedeki bütün tesislerin istekleri.
    fn region_claims(&self, to: usize, rules: &TradeRules) -> Result<Vec<Claim>, CompanyError> {
        let buyers = self.stalls[to].buyers.iter();
        let claims = buyers
            .map(|buyer| self.claims((to, buyer.plant), buyer, rules))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(claims.into_iter().flatten().flatten().collect())
    }

    /// Siparişin yerel stoğun karşıladığı kısmının, fiyat farkıyla orantılı
    /// payı. Fark küçülünce ticaret de azalır; birden açılıp kapanmaz. Kıtlıkta
    /// pay yalnız yerel kısımdan alınır (bütün siparişten alınırsa küçük yerel
    /// satıcı küçük bir farkla bütün satışını kaybeder).
    fn cheap_units(
        &self,
        to: usize,
        buyer: &Buyer,
        rules: &TradeRules,
    ) -> Result<u64, CompanyError> {
        let price = self.stalls[to].price;
        let best = (self.cheap_limit(to))
            .and_then(|limit| self.sellers(to, limit).map(|(_, landed)| landed).min());
        let Some(best) = best else {
            return Ok(0);
        };
        let gap = ratio(price - best, rules.gap_use_bps.into(), price)?;
        let part = gap.min(rules.max_cheap_bps.into());
        let local = buyer.order.units - self.shortage(to, buyer)?;
        ratio(local, part, u64::from(BPS))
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
        buyer: &Buyer,
        imports: [u64; 2],
        rules: Option<&TradeRules>,
    ) -> Result<TradeReason, CompanyError> {
        let shortage = self.shortage(to, buyer)?;
        Ok(match (imports, rules) {
            ([_, needed], _) if needed > 0 => TradeReason::Shortage,
            ([cheap, _], _) if cheap > 0 => TradeReason::CheaperOutside,
            (_, Some(rules)) => self.obstacle(to, buyer, shortage, rules)?,
            (_, None) if shortage > 0 => TradeReason::NoTrade,
            (_, None) => TradeReason::Local,
        })
    }

    /// Dışarıdan neden hiç alınmadı?
    fn obstacle(
        &self,
        to: usize,
        buyer: &Buyer,
        shortage: u64,
        rules: &TradeRules,
    ) -> Result<TradeReason, CompanyError> {
        let limits = [
            self.cheap_limit(to),
            (shortage > 0).then_some(buyer.highest),
        ];
        let limit = limits.into_iter().flatten().max().unwrap_or(0);
        let others = || (0..N).filter(|from| *from != to);
        let has_seller = |limit| self.sellers(to, limit).next().is_some();
        Ok(if buyer.order.units == 0 {
            TradeReason::Local
        } else if has_seller(limit) {
            let wanted = self.cheap_units(to, buyer, rules)? > 0
                || (shortage > 0 && has_seller(buyer.highest));
            let claims = self.claims((to, buyer.plant), buyer, rules)?;
            if wanted && claims.iter().all(Option::is_none) {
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

/// Bütün bölgelerin, `good` malının alım satımı ve bölgeler arası gönderileri.
pub(crate) fn settle(
    good: Kind,
    stalls: &[Stall; N],
    freights: &Freights,
    rules: Option<&TradeRules>,
) -> Result<([RegionDeal; N], Vec<Route>), CompanyError> {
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
        let ordered = stall.ordered()?;
        let kept = add(ordered, share(ordered, rules.reserve_bps)?)?;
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
        *is_buyer = !open.region_claims(to, rules)?.is_empty();
    }
    let market = Market {
        offers: std::array::from_fn(|i| if buyers[i] { 0 } else { offers[i] }),
        buyers,
        ..open
    };
    let routes = ship(&market, good, rules)?;
    Ok((deals(&market, &routes, Some(rules))?, routes))
}

/// İstekler bir satıcının stoğunu aşarsa hepsi aynı oranda azalır.
fn ship(market: &Market, good: Kind, rules: &TradeRules) -> Result<Vec<Route>, CompanyError> {
    let mut wishes = Vec::new();
    for to in (0..N).filter(|to| market.buyers[*to]) {
        for claim in market.region_claims(to, rules)? {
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
                    good,
                    from: Region::ALL[from],
                    to: Region::ALL[claim.to],
                    plant: claim.plant,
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

fn deals(
    market: &Market,
    routes: &[Route],
    rules: Option<&TradeRules>,
) -> Result<[RegionDeal; N], CompanyError> {
    let result = (0..N)
        .map(|to| region_deal(market, to, routes, rules))
        .collect::<Result<Vec<_>, _>>()?;
    (result.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı yanlış"))
}

/// Gönderilerden sonra siparişin kalanı, kalan para ve stokla yerelden alınır.
/// Stok yetmezse paranın yettiği isteklere orantılı bölünür.
fn region_deal(
    market: &Market,
    to: usize,
    routes: &[Route],
    rules: Option<&TradeRules>,
) -> Result<RegionDeal, CompanyError> {
    let (stall, region) = (&market.stalls[to], Region::ALL[to]);
    let (units, paid, _) = total(routes.iter().filter(|r| r.from == region))?;
    let exported = Purchase { units, paid };
    let left = (stall.stock.checked_sub(units))
        .ok_or(CompanyError::Inconsistent("satış stoktan fazla"))?;
    let mut deals = Vec::with_capacity(stall.buyers.len());
    for buyer in &stall.buyers {
        let plant = buyer.plant;
        let into = || (routes.iter()).filter(move |r| r.to == region && r.plant == plant);
        let (units, paid, freight) = total(into())?;
        let (cheap, ..) = total(into().filter(|r| r.kind == RouteKind::Cheap))?;
        let budget = (buyer.order.budget.checked_sub(add(paid, freight)?)).ok_or(
            CompanyError::Inconsistent("kasa bölgeler arası alıma yetmiyor"),
        )?;
        let rest = Order {
            units: (buyer.order.units.checked_sub(units))
                .ok_or(CompanyError::Inconsistent("alım siparişten fazla"))?,
            budget,
        };
        deals.push(Deal {
            plant,
            ordered: buyer.order.units,
            local: buy(&rest, stall.price)?,
            imported: Purchase { units, paid },
            cheap,
            freight,
            reason: market.reason(to, buyer, [cheap, units - cheap], rules)?,
        });
    }
    let wanted = (deals.iter()).try_fold(0, |sum, deal| add(sum, deal.local.units))?;
    if wanted > left {
        for deal in &mut deals {
            let units = ratio(left, deal.local.units, wanted)?;
            let paid = mul(units, stall.price)?;
            deal.local = Purchase { units, paid };
        }
    }
    Ok(RegionDeal { deals, exported })
}

#[cfg(test)]
mod tests;
