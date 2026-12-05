//! Bölgeler arası ham madde ticareti ve dış ticaret.
//!
//! Bütün kararlar ay başındaki aynı fiyat ve stoklarla, aynı anda verilir.
//! Alıcılar gıda tesisleridir; aldıklarını yalnız kullanırlar. Yalnız ham madde
//! şirketleri satar, bu yüzden mal bölgeler arasında dönüp dolaşamaz. Bölgenin
//! ya da tesisin sırası kullanılmaz; yuvarlamadan artan birimler satılmaz.
//!
//! Dış pazarlar (`foreign::Quote`) yurt içi satıcıların yanında ayrı bir listede
//! satıcıdır (`abroad`); yurt içi diziler aynen kalır, liste boşken hiçbir yeni
//! sayı üretilmez. İhracat, bölgeler arası gönderilerden sonra kalan
//! satılabilir stoktandır.

use moneywar_society::Region;
use serde::{Serialize, Serializer};

use crate::{
    CompanyError, Kind,
    foreign::Offer,
    market::{Order, Purchase, buy},
    math::{BPS, add, mul, ratio, share},
    rules::TradeRules,
};

mod abroad;

pub use abroad::{Direction, ForeignRoute};
pub(crate) use abroad::{Premium, landed, untaxed};

const N: usize = Region::COUNT;

/// Bölgeler arasındaki birim taşıma ücreti; yol yoksa `None`.
pub(crate) type Freights = [[Option<u64>; N]; N];

/// Bir alımın istekleri: satıcı bölge başına ve satan dış pazar başına birim.
type Wishes = ([u64; N], Vec<u64>);

/// Ayın gönderileri: yurt içi, yurt dışı ve yurt içi isteği stoğunu aşan
/// (kesilen) satıcı bölgeler.
type Shipped = (Vec<Route>, Vec<ForeignRoute>, [bool; N]);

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
    /// Dışarıdan (yurt içi başka bölgeden) alınan, satıcılara ödenen ve bunun
    /// ucuz alım kısmı.
    pub imported: Purchase,
    pub cheap: u64,
    pub freight: u64,
    /// Yurt dışından alınan (pazar fiyatıyla ödenen), ucuz alım kısmı, dış ve iç
    /// taşıma, ithalat vergisi.
    pub abroad: Purchase,
    pub abroad_cheap: u64,
    pub abroad_freight: u64,
    pub tariff: u64,
    pub reason: TradeReason,
}

/// Bir bölgenin bu ayki, bir malın alım satımı; `deals` alıcıların sırasındadır.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RegionDeal {
    pub deals: Vec<Deal>,
    pub exported: Purchase,
    /// Yurt dışına satılan (üreticinin fiyatıyla) ve pazarların bu bölgeden
    /// istediği (kesilmeden önce; üreticinin talebine girer).
    pub abroad: Purchase,
    pub abroad_wanted: u64,
}

/// Bütün bölgelerin bir maldaki ayı: alım satımlar, yurt içi ve dış gönderiler.
#[derive(Debug, Clone)]
pub(crate) struct Settled {
    pub deals: [RegionDeal; N],
    pub routes: Vec<Route>,
    pub foreign: Vec<ForeignRoute>,
    /// İhracat primi isteyen bölgelerin bütçeden önceki prim tutarı (kuruş).
    pub premium_need: u64,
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

/// Bir alıcının bir nedenle istediği miktar ve kabul ettiği en yüksek varış
/// fiyatı. `home`: yurt içi satıcılardan da alabilir mi (yalnız yurt içi alıcı
/// bölge)?
#[derive(Debug, Clone, Copy)]
struct Claim {
    to: usize,
    plant: usize,
    kind: RouteKind,
    limit: u64,
    units: u64,
    home: bool,
}

/// Bir satıcı: yurt içi bölge ya da yurt dışı pazar (`abroad` listesindeki yeri).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Home(usize),
    Abroad(usize),
}

/// Ay içinde değişmeyen pazar.
struct Market<'a> {
    stalls: &'a [Stall; N],
    freights: &'a Freights,
    /// Yerel sipariş ve yedek ayrıldıktan sonra satılabilecek stok.
    offers: [u64; N],
    /// Yalnız bu bölgeler yurt içinden alabilir; onların `offers` değeri sıfırdır.
    buyers: [bool; N],
    /// Yurt dışı satıcılar (ithalat); boşsa pazar bugünküdür.
    abroad: &'a [abroad::Seller],
}

impl Market<'_> {
    /// Varış fiyatı; satıcı alıcının kendisiyse ya da yol yoksa `None`.
    fn landed(&self, from: usize, to: usize) -> Option<u64> {
        let freight = self.freights[from][to].filter(|_| from != to)?;
        self.stalls[from].price.checked_add(freight)
    }

    /// Fiyatı uygun ve satılabilir stoğu olan satıcılar: `(satıcı, karşılaştırılan
    /// varış, ödenen varış)`. Ucuz ithalatta karşılaştırma marjlıdır
    /// (`Landing.margined`); yurt içinde ikisi aynıdır. `home` değilse yalnız yurt
    /// dışı.
    fn sellers(
        &self,
        to: usize,
        limit: u64,
        (kind, home): (RouteKind, bool),
    ) -> impl Iterator<Item = (Source, u64, u64)> {
        let inside = (0..N)
            .filter(move |from| home && self.offers[*from] > 0)
            .filter_map(move |from| Some((Source::Home(from), self.landed(from, to)?)))
            .map(|(source, landed)| (source, landed, landed));
        let outside = (self.abroad.iter().enumerate())
            .filter(|(_, seller)| seller.depth > 0)
            .filter_map(move |(at, seller)| {
                let landing = seller.landing[to]?;
                let compared = match kind {
                    RouteKind::Cheap => landing.margined,
                    RouteKind::Shortage => landing.landed,
                };
                Some((Source::Abroad(at), compared, landing.landed))
            });
        inside
            .chain(outside)
            .filter(move |(_, compared, _)| *compared <= limit)
    }

    /// Satıcının satılabilir stoğu (pazarda derinliği).
    fn offer(&self, source: Source) -> u64 {
        match source {
            Source::Home(from) => self.offers[from],
            Source::Abroad(at) => self.abroad.get(at).map_or(0, |s| s.depth),
        }
    }

    /// Ucuz alım varış fiyatı yerel fiyattan düşük olmalıdır.
    fn cheap_limit(&self, to: usize) -> Option<u64> {
        self.stalls[to].price.checked_sub(1)
    }

    /// Bölge o ay ya alıcıdır ya satıcı (aynı malı yurt içinde hem alıp hem
    /// satmaz). Yurt içinden en az bir birim isteyebilen bölge alıcıdır; ama
    /// kıtlıktaki bölgelerin ondan istediği (satılabilir stoğuyla sınırlı),
    /// kendi isteğinden büyükse o ay net
    /// satıcıdır: küçük bir ucuz alım kıtlığa giden büyük satışı durdurmaz
    /// (s13). Alıcı olmayan bölge yurt içinden almaz. Yurt dışı alım bu kurala
    /// girmez. Bütün bölgeler aynı açık pazara bakar; sıra yoktur.
    fn buyers(&self, rules: &TradeRules) -> Result<[bool; N], CompanyError> {
        let mut wanted = [0; N];
        let mut relief = [0; N];
        for (to, sum) in wanted.iter_mut().enumerate() {
            for claim in self.region_claims(to, true, rules)? {
                *sum = add(*sum, claim.units)?;
                if claim.kind == RouteKind::Shortage {
                    let (home, _) = self.wishes(&claim)?;
                    for (sum, units) in relief.iter_mut().zip(home) {
                        *sum = add(*sum, units)?;
                    }
                }
            }
        }
        let relief = std::array::from_fn::<u64, N, _>(|i| relief[i].min(self.offers[i]));
        Ok(std::array::from_fn(|i| {
            wanted[i] > 0 && wanted[i] >= relief[i]
        }))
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
        (to, plant, home): (usize, usize, bool),
        buyer: &Buyer,
        rules: &TradeRules,
    ) -> Result<[Option<Claim>; 2], CompanyError> {
        let Buyer { order, highest, .. } = *buyer;
        let shortage = self.shortage(to, buyer)?;
        let wanted = (self.cheap_units(to, buyer, rules, home)?).min(order.units - shortage);
        let limit = self.cheap_limit(to).unwrap_or(0);
        let cheap_scope = (RouteKind::Cheap, home);
        let (cheap, cost) = self.affordable(to, (limit, cheap_scope), wanted, order.budget)?;
        let budget = order.budget - cost;
        let local = mul(order.units - shortage - cheap, self.stalls[to].price)?;
        let budget = budget.saturating_sub(local);
        let short_scope = (RouteKind::Shortage, home);
        let (needed, _) = self.affordable(to, (highest, short_scope), shortage, budget)?;
        let claim = |kind, limit, units| {
            (units > 0).then_some(Claim {
                to,
                plant,
                kind,
                limit,
                units,
                home,
            })
        };
        Ok([
            claim(RouteKind::Cheap, limit, cheap),
            claim(RouteKind::Shortage, highest, needed),
        ])
    }

    /// Bölgedeki bütün tesislerin istekleri.
    fn region_claims(
        &self,
        to: usize,
        home: bool,
        rules: &TradeRules,
    ) -> Result<Vec<Claim>, CompanyError> {
        let buyers = self.stalls[to].buyers.iter();
        let claims = buyers
            .map(|buyer| self.claims((to, buyer.plant, home), buyer, rules))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(claims.into_iter().flatten().flatten().collect())
    }

    /// Siparişin yerel stoğun karşıladığı kısmının, fiyat farkıyla orantılı
    /// payı. Fark küçülünce ticaret de azalır; birden açılıp kapanmaz. Kıtlıkta
    /// pay yalnız yerel kısımdan alınır (bütün siparişten alınırsa küçük yerel
    /// satıcı küçük bir farkla bütün satışını kaybeder). En iyi varış yurt içi ve
    /// yurt dışı satıcıların en ucuzudur: ikisi aynı sınırı paylaşır.
    fn cheap_units(
        &self,
        to: usize,
        buyer: &Buyer,
        rules: &TradeRules,
        home: bool,
    ) -> Result<u64, CompanyError> {
        let price = self.stalls[to].price;
        let scope = (RouteKind::Cheap, home);
        let best = (self.cheap_limit(to))
            .and_then(|limit| self.sellers(to, limit, scope).map(|(_, c, _)| c).min());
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
        (limit, scope): (u64, (RouteKind, bool)),
        units: u64,
        budget: u64,
    ) -> Result<(u64, u64), CompanyError> {
        let sellers = self.sellers(to, limit, scope);
        let Some(dearest) = sellers.map(|(_, _, paid)| paid).max() else {
            return Ok((0, 0));
        };
        let units = units.min(budget.checked_div(dearest).unwrap_or(u64::MAX));
        Ok((units, mul(units, dearest)?))
    }

    /// İsteği, satılabilir stok × (sınır − varış fiyatı + 1) ağırlığıyla böler:
    /// yurt içi bölgeler ve yurt dışı satıcılar (`abroad` sırasıyla).
    fn wishes(&self, claim: &Claim) -> Result<Wishes, CompanyError> {
        let mut home = [0; N];
        let mut outside = vec![0; self.abroad.len()];
        let scope = (claim.kind, claim.home);
        let mut total = 0;
        for (source, compared, _) in self.sellers(claim.to, claim.limit, scope) {
            let weight = mul(self.offer(source), add(claim.limit - compared, 1)?)?;
            total = add(total, weight)?;
            match source {
                Source::Home(from) => home[from] = weight,
                Source::Abroad(at) => outside[at] = weight,
            }
        }
        let share = |weight: u64| ratio(claim.units, weight, total);
        let home = (home.iter())
            .map(|w| share(*w))
            .collect::<Result<Vec<_>, _>>()?;
        let outside = (outside.into_iter())
            .map(share)
            .collect::<Result<Vec<_>, _>>()?;
        let home = (home.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı"))?;
        Ok((home, outside))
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
        let scope = (RouteKind::Shortage, true);
        let has_seller = |limit| self.sellers(to, limit, scope).next().is_some();
        Ok(if buyer.order.units == 0 {
            TradeReason::Local
        } else if has_seller(limit) {
            let wanted = self.cheap_units(to, buyer, rules, true)? > 0
                || (shortage > 0 && has_seller(buyer.highest));
            let claims = self.claims((to, buyer.plant, true), buyer, rules)?;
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

/// Bütün bölgelerin, `good` malının alım satımı; bölgeler arası ve dış
/// gönderileri. `offer` yoksa (ya da teklifsizse) dış ticaret yoktur.
pub(crate) fn settle(
    good: Kind,
    stalls: &[Stall; N],
    freights: &Freights,
    rules: Option<&TradeRules>,
    offer: Option<&Offer<'_>>,
) -> Result<Settled, CompanyError> {
    let Some(rules) = rules else {
        let market = Market {
            stalls,
            freights: &[[None; N]; N],
            offers: [0; N],
            buyers: [false; N],
            abroad: &[],
        };
        let deals = deals(&market, (&[], &[]), [0; N], None)?;
        return Ok(Settled {
            deals,
            routes: Vec::new(),
            foreign: Vec::new(),
            premium_need: 0,
        });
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
        abroad: &[],
    };
    let buyers = open.buyers(rules)?;
    let sellers = match offer {
        Some(offer) => abroad::sellers(good, offer, freights)?,
        None => Vec::new(),
    };
    let market = Market {
        offers: std::array::from_fn(|i| if buyers[i] { 0 } else { offers[i] }),
        buyers,
        abroad: &sellers,
        ..open
    };
    let (routes, mut foreign, rationed) = ship(&market, good, rules)?;
    // Yurt içi isteği kesilen satıcının yuvarlama artığı ihraç edilmez: yurt
    // içi alıcı önce gelir.
    let left = std::array::from_fn(|i| if rationed[i] { 0 } else { market.offers[i] });
    let (exports, wanted, premium_need) = match offer {
        Some(offer) => {
            abroad::exports(good, (&left, stalls), (&routes, &foreign), offer, freights)?
        }
        None => (Vec::new(), [0; N], 0),
    };
    foreign.extend(exports);
    let deals = deals(&market, (&routes, &foreign), wanted, Some(rules))?;
    Ok(Settled {
        deals,
        routes,
        foreign,
        premium_need,
    })
}

/// İstekler bir satıcının stoğunu (pazarın derinliğini) aşarsa hepsi aynı
/// oranda azalır. Yurt içi alıcı olmayan bölge yalnız yurt dışından ister.
fn ship(market: &Market, good: Kind, rules: &TradeRules) -> Result<Shipped, CompanyError> {
    let mut wishes = Vec::new();
    for to in 0..N {
        let home = market.buyers[to];
        if !home && market.abroad.is_empty() {
            continue;
        }
        for claim in market.region_claims(to, home, rules)? {
            wishes.push((claim, market.wishes(&claim)?));
        }
    }
    let mut routes = Vec::new();
    let mut rationed = [false; N];
    for from in 0..N {
        let offer = market.offers[from];
        let total = (wishes.iter()).try_fold(0, |sum, (_, wish)| add(sum, wish.0[from]))?;
        rationed[from] = total > offer;
        for (claim, (wish, _)) in &wishes {
            let units = cut(wish[from], offer, total)?;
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
    let foreign = abroad::ship(market.abroad, good, &wishes)?;
    Ok((routes, foreign, rationed))
}

/// İstek stoğu aşıyorsa orantılı kesilir.
fn cut(wish: u64, offer: u64, total: u64) -> Result<u64, CompanyError> {
    if total > offer {
        ratio(wish, offer, total)
    } else {
        Ok(wish)
    }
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
    routes: (&[Route], &[ForeignRoute]),
    wanted: [u64; N],
    rules: Option<&TradeRules>,
) -> Result<[RegionDeal; N], CompanyError> {
    let result = (0..N)
        .map(|to| region_deal(market, (to, wanted[to]), routes, rules))
        .collect::<Result<Vec<_>, _>>()?;
    (result.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı yanlış"))
}

/// Gönderilerden sonra siparişin kalanı, kalan para ve stokla yerelden alınır.
/// Stok yetmezse paranın yettiği isteklere orantılı bölünür.
fn region_deal(
    market: &Market,
    (to, wanted): (usize, u64),
    (routes, foreign): (&[Route], &[ForeignRoute]),
    rules: Option<&TradeRules>,
) -> Result<RegionDeal, CompanyError> {
    let (stall, region) = (&market.stalls[to], Region::ALL[to]);
    let (units, paid, _) = total(routes.iter().filter(|r| r.from == region))?;
    let exported = Purchase { units, paid };
    let sent = abroad::exported(foreign, region)?;
    let left = (stall.stock.checked_sub(units))
        .and_then(|left| left.checked_sub(sent.units))
        .ok_or(CompanyError::Inconsistent("satış stoktan fazla"))?;
    let mut deals = Vec::with_capacity(stall.buyers.len());
    for buyer in &stall.buyers {
        let plant = buyer.plant;
        let into = || (routes.iter()).filter(move |r| r.to == region && r.plant == plant);
        let (units, paid, freight) = total(into())?;
        let (cheap, ..) = total(into().filter(|r| r.kind == RouteKind::Cheap))?;
        let outside = abroad::bought(foreign, region, plant)?;
        let spent = add(add(paid, freight)?, outside.spent()?)?;
        let budget = (buyer.order.budget.checked_sub(spent)).ok_or(CompanyError::Inconsistent(
            "kasa bölgeler arası alıma yetmiyor",
        ))?;
        let rest = Order {
            units: (buyer
                .order
                .units
                .checked_sub(add(units, outside.purchase.units)?))
            .ok_or(CompanyError::Inconsistent("alım siparişten fazla"))?,
            budget,
        };
        let imports = [
            add(cheap, outside.cheap)?,
            add(units - cheap, outside.purchase.units - outside.cheap)?,
        ];
        deals.push(Deal {
            plant,
            ordered: buyer.order.units,
            local: buy(&rest, stall.price)?,
            imported: Purchase { units, paid },
            cheap,
            freight,
            abroad: outside.purchase,
            abroad_cheap: outside.cheap,
            abroad_freight: outside.freight,
            tariff: outside.tariff,
            reason: market.reason(to, buyer, imports, rules)?,
        });
    }
    let wanted_local = (deals.iter()).try_fold(0, |sum, deal| add(sum, deal.local.units))?;
    if wanted_local > left {
        for deal in &mut deals {
            let units = ratio(left, deal.local.units, wanted_local)?;
            let paid = mul(units, stall.price)?;
            deal.local = Purchase { units, paid };
        }
    }
    Ok(RegionDeal {
        deals,
        exported,
        abroad: sent,
        abroad_wanted: wanted,
    })
}

#[cfg(test)]
mod tests;
