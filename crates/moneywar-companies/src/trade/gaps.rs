//! Kıtlıkta kesilen isteğin yeri kalan satıcılara gitmesi (yalnız pazar fiyatı
//! kuralında). Kural koddan önce `docs/company-rivals-plan.md` ("Tomruk açığı")
//! dosyasına yazıldı.
//!
//! İlk dağıtımda bir alıcının kıtlık isteği uygun satıcılara (yurt içi bölgeler
//! ve yurt dışı pazarlar) satılabilir stok × fiyat payıyla bölünür; stoğu
//! isteğe yetmeyen satıcıda istekler orantılı kesilir. Kesilen kısım eskiden
//! kayboluyordu: alıcı girdisiz kalırken başka satıcının (çoğu zaman yurt dışı
//! pazarın) yeri boş duruyordu. Victoria 3'te açık, dünyadan pazar fiyatıyla
//! alınarak kapanır. Burada:
//!
//! - Kesilen kıtlık istekleri, kalan stoğu (yurt dışında kalan derinliği) olan
//!   satıcılar arasında ilk dağıtımın kuralıyla yeniden bölünür: aynı fiyat
//!   sınırı (alıcının zararına almadığı en yüksek varış), aynı ağırlık (kalan
//!   stok × fiyat payı), aynı orantılı kesme. Bedel satıcının fiyatıdır.
//! - Dağıtım, yerleşen birim kalmayana ya da satıcı sayısı kadar tur bitene dek
//!   tekrarlanır. Sıra yoktur: her turda bütün istekler aynı anda bölünür.
//! - Ucuz alım istekleri yeniden dağıtılmaz (alıcı onları yerelden alabilir);
//!   bütçe değişmez: istek, ilk dağıtımda en pahalı uygun satıcıya göre
//!   bütçeyle sınırlanmıştı.

use moneywar_society::Region;

use super::{
    Claim, CompanyError, Direction, ForeignRoute, Kind, Market, N, Route, RouteKind, Wishes,
    abroad, cut,
};
use crate::math::add;

/// Yurt içi gönderiler ve satıcı başına isteklerin toplamı stoğunu aştı mı.
pub(super) fn home_routes(
    market: &Market,
    good: Kind,
    wishes: &[(Claim, Wishes)],
) -> Result<(Vec<Route>, [bool; N]), CompanyError> {
    let mut routes = Vec::new();
    let mut rationed = [false; N];
    for from in 0..N {
        let offer = market.offers[from];
        let total = (wishes.iter()).try_fold(0, |sum, (_, wish)| add(sum, wish.0[from]))?;
        rationed[from] = total > offer;
        for (claim, (wish, _)) in wishes {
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
    Ok((routes, rationed))
}

/// Kesilen kıtlık isteklerini yeri kalan satıcılara dağıtır (yukarıya bakın).
pub(super) fn refill(
    market: &Market,
    good: Kind,
    wishes: &[(Claim, Wishes)],
    (routes, foreign): (Vec<Route>, Vec<ForeignRoute>),
) -> Result<(Vec<Route>, Vec<ForeignRoute>), CompanyError> {
    let claims: Vec<Claim> = (wishes.iter())
        .map(|(claim, _)| *claim)
        .filter(|claim| claim.kind == RouteKind::Shortage)
        .collect();
    let (mut routes, mut foreign) = (routes, foreign);
    for _ in 0..=N + market.abroad.len() {
        let sellers = left_abroad(market.abroad, &foreign)?;
        let again = Market {
            offers: left_home(market, &routes),
            abroad: &sellers,
            ..*market
        };
        let mut more = Vec::new();
        for claim in &claims {
            let left = claim
                .units
                .saturating_sub(received(claim, &routes, &foreign)?);
            let scope = (claim.kind, claim.home);
            let has_room = again.sellers(claim.to, claim.limit, scope).next().is_some();
            if left > 0 && has_room {
                let rest = Claim {
                    units: left,
                    ..*claim
                };
                more.push((rest, again.wishes(&rest)?));
            }
        }
        let (extra, _) = home_routes(&again, good, &more)?;
        let outside = abroad::ship(&sellers, good, &more)?;
        let placed = (extra.iter().map(|r| r.units))
            .chain(outside.iter().map(|r| r.units))
            .try_fold(0, add)?;
        if placed == 0 {
            break;
        }
        routes.extend(extra);
        foreign.extend(outside);
    }
    Ok((routes, foreign))
}

/// Yurt içi satıcıların gönderilerden sonra kalan satılabilir stoğu.
fn left_home(market: &Market, routes: &[Route]) -> [u64; N] {
    std::array::from_fn(|from| {
        let sent: u64 = (routes.iter())
            .filter(|r| r.from.index() == from)
            .map(|r| r.units)
            .sum();
        market.offers[from].saturating_sub(sent)
    })
}

/// Yurt dışı satıcıların ithalattan sonra kalan derinliği.
fn left_abroad(
    sellers: &[abroad::Seller],
    foreign: &[ForeignRoute],
) -> Result<Vec<abroad::Seller>, CompanyError> {
    (sellers.iter())
        .map(|seller| {
            let sold = (foreign.iter())
                .filter(|f| f.direction == Direction::Import && f.partner == seller.partner())
                .try_fold(0, |sum, f| add(sum, f.units))?;
            Ok(seller.with_depth(seller.depth.saturating_sub(sold)))
        })
        .collect()
}

/// Bir isteğe şimdiye dek gelen: yurt içi ve yurt dışı gönderiler.
fn received(
    claim: &Claim,
    routes: &[Route],
    foreign: &[ForeignRoute],
) -> Result<u64, CompanyError> {
    let home = (routes.iter())
        .filter(|r| r.to.index() == claim.to && r.plant == claim.plant && r.kind == claim.kind)
        .try_fold(0, |sum, r| add(sum, r.units))?;
    let away = (foreign.iter())
        .filter(|f| {
            f.direction == Direction::Import
                && f.region.index() == claim.to
                && f.plant == Some(claim.plant)
                && f.kind == Some(claim.kind)
        })
        .try_fold(0, |sum, f| add(sum, f.units))?;
    add(home, away)
}
