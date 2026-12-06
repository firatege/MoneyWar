//! Dış ticaret ofisinin bir maldaki ayı: ithalatın satıcıları (pazarlar),
//! gönderileri ve ihracat. Ofis devletindir: kâr etmez, stok tutmaz, yalnız
//! gümrüğü toplar (`docs/foreign-trade-plan.md`, §2.4).

use moneywar_society::Region;
use serde::Serialize;

use super::{Claim, N, Route, RouteKind, Stall, Wishes, cut, region_name};
use crate::{
    CompanyError, Kind,
    foreign::{Gate, Offer, Side},
    market::Purchase,
    math::{BPS, add, mul, ratio, share},
    trace::fnv1a,
    trade::Freights,
};

/// Dış gönderinin yönü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Import,
    Export,
}

/// Bir ayda bir dış pazarla bir bölge arasında giden mal. İthalatta alıcı tesis
/// birim başına `price` (pazar fiyatı) + `sea_freight` + `inland_freight` +
/// `tariff` öder; ihracatta üretici `price`'ını (kendi fiyatı) alır, vergiyi ve
/// taşımayı dış alıcı öder. İhracat primi varsa (`premium`) üreticinin
/// fiyatının o kadarını hazine öder, dış alıcı `price − premium` öder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ForeignRoute {
    /// Pazarın numarası (verideki sırası).
    pub partner: usize,
    pub good: Kind,
    #[serde(serialize_with = "region_name")]
    pub gateway: Region,
    #[serde(serialize_with = "region_name")]
    pub region: Region,
    /// İthalatta alan tesisin bölgedeki sırası.
    pub plant: Option<usize>,
    pub direction: Direction,
    /// İthalatın nedeni; ihracatta yok.
    pub kind: Option<RouteKind>,
    pub units: u64,
    /// Bizim tarafın birim fiyatı: ithalatta kapıdaki pazar fiyatı, ihracatta
    /// üreticinin fiyatı.
    pub price: u64,
    /// Kapıdaki pazar fiyatı (ithalatta `price` ile aynı).
    pub market_price: u64,
    pub sea_freight: u64,
    pub inland_freight: u64,
    /// Birim başına gümrük (hazineye).
    pub tariff: u64,
    /// İhracatta birim başına hazinenin ödediği prim (yoksa 0).
    #[serde(skip_serializing_if = "is_zero")]
    pub premium: u64,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

impl ForeignRoute {
    /// Gümrüğün toplamı.
    pub fn tariffs(&self) -> Option<u64> {
        self.units.checked_mul(self.tariff)
    }

    /// Hazinenin bu gönderiye ödediği prim.
    pub fn premiums(&self) -> Option<u64> {
        self.units.checked_mul(self.premium)
    }
}

/// Bir pazarın bir bölgeye en ucuz yolu (ithalat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Landing {
    gate: usize,
    price: u64,
    sea: u64,
    inland: u64,
    tariff: u64,
    /// Pazar fiyatı + taşımalar + gümrük ve bunun ofis marjıyla büyütülmüşü
    /// (ucuz ithalat kararında ve ağırlıkta).
    pub landed: u64,
    pub margined: u64,
}

/// Bir yurt dışı satıcı: pazar, derinliği ve bölge başına en iyi varış.
#[derive(Debug, Clone)]
pub(super) struct Seller {
    partner: usize,
    pub depth: u64,
    pub landing: [Option<Landing>; N],
}

impl Seller {
    pub(super) const fn partner(&self) -> usize {
        self.partner
    }

    /// Aynı satıcı, başka bir derinlikle (yeniden dağıtımda kalan derinlik).
    pub(super) fn with_depth(&self, depth: u64) -> Self {
        Self {
            depth,
            ..self.clone()
        }
    }
}

/// Eşit seçenekler arasında tohumlu kura (liste sırası kullanılmaz).
fn draw(offer: &Offer<'_>, keys: &[u64], count: usize) -> usize {
    let (seed, month) = offer.draw;
    let mut hash = fnv1a(0xcbf2_9ce4_8422_2325, &seed.to_le_bytes());
    hash = fnv1a(hash, &month.to_le_bytes());
    for key in keys {
        hash = fnv1a(hash, &key.to_le_bytes());
    }
    let count = u64::try_from(count.max(1)).unwrap_or(1);
    usize::try_from(hash % count).unwrap_or(0)
}

fn wide(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

/// Malı satan pazarlar ve her bölgeye en ucuz varışları.
pub(super) fn sellers(
    good: Kind,
    offer: &Offer<'_>,
    freights: &Freights,
) -> Result<Vec<Seller>, CompanyError> {
    let margin = u64::from(BPS - offer.office.import_margin_bps.min(BPS - 1));
    let mut sellers = Vec::new();
    for quote in offer.quotes.iter().filter(|q| q.side == Side::Sells) {
        let mut landing = [None; N];
        for (to, slot) in landing.iter_mut().enumerate() {
            let mut options = Vec::new();
            for gate in &quote.gates {
                let Some(inland) = freights[gate.region][to] else {
                    continue;
                };
                let border = add(gate.price, gate.sea)?;
                let tariff = share(border, offer.tariff.import_bps)?;
                let landed = add(add(border, tariff)?, inland)?;
                options.push(Landing {
                    gate: gate.region,
                    price: gate.price,
                    sea: gate.sea,
                    inland,
                    tariff,
                    landed,
                    margined: ratio(landed, u64::from(BPS), margin)?,
                });
            }
            let best = options.iter().map(|o| o.landed).min();
            let ties: Vec<Landing> = options
                .into_iter()
                .filter(|o| Some(o.landed) == best)
                .collect();
            let keys = [quote.key, good.number(), wide(to), 0];
            *slot = ties.get(draw(offer, &keys, ties.len())).copied();
        }
        sellers.push(Seller {
            partner: quote.partner,
            depth: quote.depth,
            landing,
        });
    }
    Ok(sellers)
}

/// Malın bu ay her bölgeye yurt dışından en ucuz varış fiyatı (pazar fiyatı +
/// dış taşıma + gümrük + iç taşıma; marjsız); hiçbir pazar satmıyorsa ya da
/// bölgeye yol yoksa `None`.
pub(crate) fn landed(
    good: Kind,
    offer: &Offer<'_>,
    freights: &Freights,
) -> Result<[Option<u64>; N], CompanyError> {
    let sellers = sellers(good, offer, freights)?;
    Ok(std::array::from_fn(|to| {
        (sellers.iter())
            .filter_map(|s| s.landing[to].map(|l| l.landed))
            .min()
    }))
}

/// Malın bu ay her bölgeye gümrüksüz en ucuz dış varışı (pazar fiyatı + dış ve
/// iç taşıma): devletin kendi ithalatı (kendine gümrük ödemez).
pub(crate) fn untaxed(
    good: Kind,
    offer: &Offer<'_>,
    freights: &Freights,
) -> Result<[Option<u64>; N], CompanyError> {
    let sellers = sellers(good, offer, freights)?;
    Ok(std::array::from_fn(|to| {
        (sellers.iter())
            .filter_map(|s| s.landing[to].map(|l| l.landed - l.tariff))
            .min()
    }))
}

/// İthalat gönderileri: bir pazarın derinliğini aşan istekler orantılı kesilir.
pub(super) fn ship(
    sellers: &[Seller],
    good: Kind,
    wishes: &[(Claim, Wishes)],
) -> Result<Vec<ForeignRoute>, CompanyError> {
    let mut routes = Vec::new();
    for (at, seller) in sellers.iter().enumerate() {
        let wish = |w: &Wishes| w.1.get(at).copied().unwrap_or(0);
        let total = (wishes.iter()).try_fold(0, |sum, (_, w)| add(sum, wish(w)))?;
        for (claim, w) in wishes {
            let units = cut(wish(w), seller.depth, total)?;
            let Some(landing) = seller.landing[claim.to].filter(|_| units > 0) else {
                continue;
            };
            routes.push(ForeignRoute {
                partner: seller.partner,
                good,
                gateway: Region::ALL[landing.gate],
                region: Region::ALL[claim.to],
                plant: Some(claim.plant),
                direction: Direction::Import,
                kind: Some(claim.kind),
                units,
                price: landing.price,
                market_price: landing.price,
                sea_freight: landing.sea,
                inland_freight: landing.inland,
                tariff: landing.tariff,
                premium: 0,
            });
        }
    }
    Ok(routes)
}

/// Bir pazarın bir bölgeden en iyi alışı (ihracat): kapı, kapıdaki fiyat, dış ve
/// iç taşıma, net (fiyat − taşımalar) ve marjlı net.
#[derive(Debug, Clone, Copy)]
struct Outlet {
    gate: Gate,
    inland: u64,
    net: u64,
}

/// Bir bölgenin bir pazara ihracat isteği.
#[derive(Debug, Clone, Copy)]
struct Wish {
    partner: usize,
    region: usize,
    outlet: Outlet,
    units: u64,
    /// Birim başına prim (primsiz istekte 0).
    premium: u64,
}

/// Bir malın bu ayki ihracat primi: üreticinin fiyatının payı ve hazinenin bu
/// mala ayırdığı en çok para (kuruş).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Premium {
    pub rate_bps: u32,
    pub budget: u64,
}

/// İhracat: yurt içi gönderilerden sonra kalan satılabilir stoktan (yedeğin
/// üstü). `offers` bölgelerin satılabilir stoğu (yurt içi alıcı bölgede sıfır),
/// `(routes, imports)` bu malın yurt içi gönderileri ve ithalatıdır; bu ay
/// yurt dışından alan bölge yurt dışına satmaz. Dönen: gönderiler, bölge
/// başına pazarların isteği (kesilmeden önce) ve primli isteklerin bütçeden
/// önceki prim tutarı (gelecek ayın bütçe payı için).
pub(super) fn exports(
    good: Kind,
    (offers, stalls): (&[u64; N], &[Stall; N]),
    (routes, imports): (&[Route], &[ForeignRoute]),
    offer: &Offer<'_>,
    freights: &Freights,
) -> Result<(Vec<ForeignRoute>, [u64; N], u64), CompanyError> {
    let mut left = [0; N];
    for (r, slot) in left.iter_mut().enumerate() {
        let region = Region::ALL[r];
        let sent =
            (routes.iter().filter(|x| x.from == region)).try_fold(0, |s, x| add(s, x.units))?;
        let buys = imports.iter().any(|x| x.region == region);
        *slot = if buys {
            0
        } else {
            offers[r].saturating_sub(sent)
        };
    }
    let (wishes, need) = all_wishes(good, (&left, stalls), offer, freights)?;
    let mut wanted = [0; N];
    for wish in &wishes {
        wanted[wish.region] = add(wanted[wish.region], wish.units)?;
    }
    let mut sent = Vec::new();
    for region in 0..N {
        for wish in wishes.iter().filter(|w| w.region == region) {
            let units = cut(wish.units, left[region], wanted[region])?;
            if units == 0 {
                continue;
            }
            let price = stalls[region].price;
            sent.push(ForeignRoute {
                partner: wish.partner,
                good,
                gateway: Region::ALL[wish.outlet.gate.region],
                region: Region::ALL[region],
                plant: None,
                direction: Direction::Export,
                kind: None,
                units,
                price,
                market_price: wish.outlet.gate.price,
                sea_freight: wish.outlet.gate.sea,
                inland_freight: wish.outlet.inland,
                tariff: share(price, offer.tariff.export_bps)?,
                premium: wish.premium,
            });
        }
    }
    Ok((sent, wanted, need))
}

/// Bütün pazarların istekleri: primsizler ve (prim varsa) primliler. Primli
/// istekler bütçeye sığacak kadar orantılı kesilir. Dönen ikinci değer
/// primlilerin kesilmeden önceki prim tutarıdır.
fn all_wishes(
    good: Kind,
    (left, stalls): (&[u64; N], &[Stall; N]),
    offer: &Offer<'_>,
    freights: &Freights,
) -> Result<(Vec<Wish>, u64), CompanyError> {
    let mut wishes = Vec::new();
    let mut backed = Vec::new();
    for quote in (offer.quotes.iter()).filter(|q| q.side == Side::Buys && q.depth > 0) {
        let plain = market_wishes(good, quote, (left, stalls), (offer, None), freights)?;
        if let Some(premium) = offer.premium {
            let used = (plain.iter()).try_fold(0, |s, w| add(s, w.units))?;
            let room = quote.depth.saturating_sub(used);
            let extra = (premium.rate_bps, room);
            backed.extend(market_wishes(
                good,
                quote,
                (left, stalls),
                (offer, Some(extra)),
                freights,
            )?);
        }
        wishes.extend(plain);
    }
    let need = (backed.iter()).try_fold(0, |s, w| add(s, mul(w.units, w.premium)?))?;
    let budget = offer.premium.map_or(0, |p| p.budget);
    for wish in backed {
        let units = if need > budget {
            ratio(wish.units, budget, need)?
        } else {
            wish.units
        };
        wishes.push(Wish { units, ..wish });
    }
    Ok((wishes, need))
}

/// Üreticinin ihracatta karşılaştırdığı: kendi fiyatı + ihracat vergisi.
fn own_price(price: u64, offer: &Offer<'_>) -> Result<u64, CompanyError> {
    add(price, share(price, offer.tariff.export_bps)?)
}

/// Marjlı net fiyat: net × (1 − ihracat marjı).
fn margined_net(net: u64, offer: &Offer<'_>) -> Result<u64, CompanyError> {
    let margin = offer.office.export_margin_bps.min(BPS);
    ratio(net, u64::from(BPS - margin), u64::from(BPS))
}

/// Bölgenin bir pazardaki en iyi kapısı (net fiyatı en yüksek); eşitlerde kura.
fn outlet(
    good: Kind,
    (key, region): (u64, usize),
    gates: &[Gate],
    offer: &Offer<'_>,
    freights: &Freights,
) -> Option<Outlet> {
    let options: Vec<Outlet> = (gates.iter())
        .filter_map(|gate| {
            let inland = freights[region][gate.region]?;
            let net = gate.price.checked_sub(gate.sea)?.checked_sub(inland)?;
            Some(Outlet {
                gate: *gate,
                inland,
                net,
            })
        })
        .collect();
    let best = options.iter().map(|o| o.net).max()?;
    let ties: Vec<Outlet> = options.into_iter().filter(|o| o.net == best).collect();
    let keys = [key, good.number(), wide(region), 1];
    ties.get(draw(offer, &keys, ties.len())).copied()
}

/// Bir pazarın bu ayki ihracat talebi (`derinlik × min(fark × çarpan, tavan)`,
/// fark en avantajlı bölgeninki) ve bölgelere bölünmesi: kalan satılabilir ×
/// (marjlı net − kendi fiyatı + 1) ağırlığıyla.
///
/// `backing` verilirse (prim oranı, pazarda kalan derinlik) yalnız primsiz
/// kârsız olan ama primle kârlı olan bölgeler sayılır: kendi fiyatından birim
/// başına prim (`fiyat × oran`) düşülür; talep kalan derinliği aşmaz.
fn market_wishes(
    good: Kind,
    quote: &crate::foreign::Quote,
    (left, stalls): (&[u64; N], &[Stall; N]),
    (offer, backing): (&Offer<'_>, Option<(u32, u64)>),
    freights: &Freights,
) -> Result<Vec<Wish>, CompanyError> {
    let mut able = Vec::new();
    for region in (0..N).filter(|r| left[*r] > 0 && stalls[*r].price > 0) {
        let Some(found) = outlet(good, (quote.key, region), &quote.gates, offer, freights) else {
            continue;
        };
        let own = own_price(stalls[region].price, offer)?;
        let net = margined_net(found.net, offer)?;
        let (own, premium) = match backing {
            None => (own, 0),
            Some(_) if own < net => continue,
            Some((rate, _)) => {
                let premium = share(stalls[region].price, rate)?;
                (own.saturating_sub(premium), premium)
            }
        };
        if own < net && own > 0 {
            let gap = ratio(net - own, u64::from(offer.office.gap_use_bps), own)?;
            let weight = mul(left[region], add(net - own, 1)?)?;
            able.push((region, found, gap, weight, premium));
        }
    }
    let Some(gap) = able.iter().map(|(_, _, gap, ..)| *gap).max() else {
        return Ok(Vec::new());
    };
    let part = gap.min(u64::from(offer.office.max_export_bps));
    let demand = ratio(quote.depth, part, u64::from(BPS))?;
    let demand = backing.map_or(demand, |(_, room)| demand.min(room));
    let total = (able.iter()).try_fold(0, |s, (.., w, _)| add(s, *w))?;
    (able.into_iter())
        .map(|(region, found, _, weight, premium)| {
            Ok(Wish {
                partner: quote.partner,
                region,
                outlet: found,
                units: ratio(demand, weight, total)?,
                premium,
            })
        })
        .collect()
}

/// Bölgenin yurt dışına sattığı (üreticinin fiyatıyla).
pub(super) fn exported(foreign: &[ForeignRoute], region: Region) -> Result<Purchase, CompanyError> {
    let out = foreign
        .iter()
        .filter(|r| r.region == region && r.direction == Direction::Export);
    out.into_iter()
        .try_fold(Purchase { units: 0, paid: 0 }, |sum, r| {
            Ok(Purchase {
                units: add(sum.units, r.units)?,
                paid: add(sum.paid, mul(r.units, r.price)?)?,
            })
        })
}

/// Bir tesisin yurt dışından alımı.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Bought {
    pub purchase: Purchase,
    pub cheap: u64,
    pub freight: u64,
    pub tariff: u64,
}

impl Bought {
    /// Pazar bedeli + taşımalar + gümrük.
    pub fn spent(&self) -> Result<u64, CompanyError> {
        add(add(self.purchase.paid, self.freight)?, self.tariff)
    }
}

pub(super) fn bought(
    foreign: &[ForeignRoute],
    region: Region,
    plant: usize,
) -> Result<Bought, CompanyError> {
    let into = foreign.iter().filter(|r| {
        r.direction == Direction::Import && r.region == region && r.plant == Some(plant)
    });
    into.into_iter().try_fold(Bought::default(), |sum, r| {
        let cheap = if r.kind == Some(RouteKind::Cheap) {
            r.units
        } else {
            0
        };
        Ok(Bought {
            purchase: Purchase {
                units: add(sum.purchase.units, r.units)?,
                paid: add(sum.purchase.paid, mul(r.units, r.price)?)?,
            },
            cheap: add(sum.cheap, cheap)?,
            freight: add(
                sum.freight,
                mul(r.units, add(r.sea_freight, r.inland_freight)?)?,
            )?,
            tariff: add(sum.tariff, mul(r.units, r.tariff)?)?,
        })
    })
}

#[cfg(test)]
mod tests;
