//! Dış ticaretin ülke düzeyindeki hesabı (`docs/foreign-trade-plan.md`, §3.2):
//! her dış gönderinin fiyatı ayın teklifine, taşıması adıma ve yollara, vergisi
//! orana eşit; derinlik aşılmaz; ihracat yalnız yedeğin üstünden; tesislerin yurt
//! dışı alım kayıtları gönderileriyle tutar; hazine yalnız gümrükle büyür
//! (ihracat primi `check_state`'te harcamadır).

use moneywar_society::Region;

use super::{broken, product, sum};
use crate::{
    CompanyError, ForeignRoute, Kind, Route,
    company::Local,
    foreign::{Foreign, Quote, Side},
    kinds::Types,
    math::{BPS, ratio, share},
    month::Closing,
    trade::{Direction, Freights, RouteKind},
};

/// Ayın dış ticareti: kurallar, mal başına gümrük ve teklifler (tür numarasıyla),
/// hazine (ay başı, gümrükten sonra) ve satıcının yedeği.
pub(crate) struct Outside<'a> {
    pub foreign: &'a Foreign,
    /// Mal başına bu ayın gümrüğü (ithalat oranı otomatik gümrükle değişebilir).
    pub tariffs: &'a [crate::Tariff],
    pub quotes: &'a [Vec<Quote>],
    pub treasury: (u64, u64),
    pub reserve_bps: u32,
    /// İhracat priminin oranı (kural yoksa 0).
    pub premium_bps: u32,
}

/// Ülkenin bütün dış gönderileri ve hazinesi.
pub(crate) fn check_foreign(
    (olds, closings): (&[&Local; Region::COUNT], &[Closing; Region::COUNT]),
    (routes, foreign): (&[Route], &[ForeignRoute]),
    (freights, types): (&[Freights], &Types),
    outside: &Outside,
    month: u32,
) -> Result<(), CompanyError> {
    let unpriced = (foreign.iter())
        .find(|r| !is_priced(r, olds, freights, outside))
        .map(|r| r.region);
    let deep = (!are_depths_kept(foreign, outside.quotes)).then_some(Region::Marmara);
    let wrong = unpriced.or(deep).or_else(|| {
        let pair = (olds, closings);
        (Region::ALL.into_iter())
            .find(|r| !is_region_right(*r, pair, (routes, foreign), (types, outside)))
    });
    let tariffs =
        (foreign.iter()).try_fold(0_u128, |sum, r| r.tariffs().map(|t| sum + u128::from(t)));
    let (old, new) = outside.treasury;
    let is_kept = tariffs.is_some_and(|t| u128::from(old) + t == u128::from(new));
    match (wrong, is_kept) {
        (Some(region), _) => Err(broken(region, month, "dış ticaret")),
        (None, false) => Err(broken(Region::Marmara, month, "hazine")),
        (None, true) => Ok(()),
    }
}

fn freight_of(freights: &[Freights], good: Kind, (from, to): (Region, Region)) -> Option<u64> {
    freights
        .get(good.index())
        .and_then(|f| f[from.index()][to.index()])
}

/// Gönderinin fiyatı, taşıması ve vergisi ayın teklifinden; ucuz ithalatta marjlı
/// varış yerel fiyattan küçük; ihracatta üreticinin fiyatı ve vergisi marjlı net
/// fiyattan küçük. Primli ihracatta prim fiyatın oranıdır; primsiz satış kârsız,
/// primden sonra kârlıdır.
fn is_priced(
    r: &ForeignRoute,
    olds: &[&Local; Region::COUNT],
    freights: &[Freights],
    outside: &Outside,
) -> bool {
    let side = match r.direction {
        Direction::Import => Side::Sells,
        Direction::Export => Side::Buys,
    };
    let quote = (outside.quotes.get(r.good.index()))
        .and_then(|qs| qs.iter().find(|q| q.partner == r.partner && q.side == side));
    let gate = quote.and_then(|q| q.gates.iter().find(|g| g.region == r.gateway.index()));
    let Some(gate) = gate else {
        return false;
    };
    let Some(local) = olds[r.region.index()].of(r.good) else {
        return false;
    };
    let Some(tariff) = outside.tariffs.get(r.good.index()).copied() else {
        return false;
    };
    let office = outside.foreign.office;
    let priced = r.units > 0 && r.market_price == gate.price && r.sea_freight == gate.sea;
    match r.direction {
        Direction::Import => {
            let border = gate.price.saturating_add(gate.sea);
            let landed = sum(&[border, r.tariff, r.inland_freight]);
            let margin = u128::from(BPS - office.import_margin_bps.min(BPS - 1));
            let margined = landed * u128::from(BPS) / margin;
            let uses = (r.plant)
                .and_then(|at| olds[r.region.index()].facility(at))
                .is_some();
            priced
                && uses
                && r.price == gate.price
                && Some(r.inland_freight) == freight_of(freights, r.good, (r.gateway, r.region))
                && share(border, tariff.import_bps).ok() == Some(r.tariff)
                && match r.kind {
                    Some(RouteKind::Cheap) => margined < u128::from(local.company.price),
                    Some(RouteKind::Shortage) => true,
                    None => false,
                }
        }
        Direction::Export => {
            let net = gate
                .price
                .checked_sub(gate.sea)
                .and_then(|n| n.checked_sub(r.inland_freight));
            let own = sum(&[r.price, r.tariff]);
            let margined = net.and_then(|n| {
                ratio(n, u64::from(BPS - office.export_margin_bps), u64::from(BPS)).ok()
            });
            let is_backed = |m: u128| {
                share(r.price, outside.premium_bps).ok() == Some(r.premium)
                    && own >= m
                    && own < m + u128::from(r.premium)
            };
            priced
                && r.plant.is_none()
                && r.kind.is_none()
                && r.price == local.company.price
                && Some(r.inland_freight) == freight_of(freights, r.good, (r.region, r.gateway))
                && share(r.price, tariff.export_bps).ok() == Some(r.tariff)
                && margined.is_some_and(|m| match r.premium {
                    0 => own < u128::from(m),
                    _ => is_backed(u128::from(m)),
                })
        }
    }
}

/// Bir pazarın bir maldaki bütün gönderileri, ayın derinliğini aşmaz.
fn are_depths_kept(foreign: &[ForeignRoute], quotes: &[Vec<Quote>]) -> bool {
    (quotes.iter().enumerate()).all(|(good, list)| {
        list.iter().all(|quote| {
            let direction = match quote.side {
                Side::Sells => Direction::Import,
                Side::Buys => Direction::Export,
            };
            let sent: u128 = (foreign.iter())
                .filter(|r| r.good.index() == good && r.partner == quote.partner)
                .filter(|r| r.direction == direction)
                .map(|r| u128::from(r.units))
                .sum();
            sent <= u128::from(quote.depth)
        })
    })
}

/// Bölgenin her malının yurt dışı satışı gönderileridir; ihraç eden bölge o
/// malı bu ay yurt içinden ya da yurt dışından almaz ve yalnız yerel siparişin
/// ve yedeğin üstünü satar; tesislerin yurt dışı alım kayıtları gönderilerle tutar.
fn is_region_right(
    region: Region,
    (olds, closings): (&[&Local; Region::COUNT], &[Closing; Region::COUNT]),
    (routes, foreign): (&[Route], &[ForeignRoute]),
    (types, outside): (&Types, &Outside),
) -> bool {
    let (local, closing) = (olds[region.index()], &closings[region.index()]);
    let is_sale_right = types.all().all(|t| {
        let good = t.kind;
        let out = (foreign.iter())
            .filter(|r| r.region == region && r.good == good && r.direction == Direction::Export);
        let sent: u128 = out.map(|r| u128::from(r.units)).sum();
        let recorded = closing.region.exported_abroad.get(good.index()).copied();
        if recorded.map(u128::from) != Some(sent) {
            return false;
        }
        if sent == 0 {
            return true;
        }
        let buys = routes.iter().any(|r| r.to == region && r.good == good)
            || (foreign.iter())
                .any(|r| r.region == region && r.good == good && r.direction == Direction::Import);
        let ordered: u128 = (local.facilities().zip(&closing.materials))
            .filter_map(|(plant, bins)| {
                let k = types.get(plant.kind).ok()?.input_of(good)?;
                bins.get(k).map(|m| u128::from(m.ordered))
            })
            .sum();
        let kept = ordered + ordered * u128::from(outside.reserve_bps) / u128::from(BPS);
        let domestic = closing
            .region
            .exported
            .get(good.index())
            .copied()
            .unwrap_or(u64::MAX);
        let stock = local.of(good).map_or(0, |p| p.company.stock);
        !buys && kept + sent + u128::from(domestic) <= u128::from(stock)
    });
    is_sale_right && are_purchases_recorded(region, local, closing, foreign, types)
}

/// Tesis başına, girdi başına yurt dışı alım kayıtları gönderilerinin toplamıdır.
fn are_purchases_recorded(
    region: Region,
    local: &Local,
    closing: &Closing,
    foreign: &[ForeignRoute],
    types: &Types,
) -> bool {
    let facilities = local.facilities().zip(&closing.materials).enumerate();
    let inward =
        || (foreign.iter()).filter(|r| r.region == region && r.direction == Direction::Import);
    let all_used = inward().all(|r| {
        (r.plant.and_then(|at| local.facility(at)))
            .and_then(|plant| types.get(plant.kind).ok())
            .is_some_and(|t| t.input_of(r.good).is_some())
    });
    all_used
        && facilities.into_iter().all(|(at, (plant, bins))| {
            let Ok(kind) = types.get(plant.kind) else {
                return false;
            };
            (kind.inputs.iter().zip(bins)).all(|(input, m)| {
                let (mut units, mut cheap, mut cost, mut freight, mut tariff) = (0, 0, 0, 0, 0);
                for r in inward().filter(|r| r.plant == Some(at) && r.good == input.good) {
                    units += u128::from(r.units);
                    if r.kind == Some(RouteKind::Cheap) {
                        cheap += u128::from(r.units);
                    }
                    cost += product(r.units, r.price);
                    freight += product(r.units, r.sea_freight) + product(r.units, r.inland_freight);
                    tariff += product(r.units, r.tariff);
                }
                let recorded = [
                    m.abroad,
                    m.abroad_cheap,
                    m.abroad_cost,
                    m.abroad_freight,
                    m.tariff,
                ];
                recorded.map(u128::from) == [units, cheap, cost, freight, tariff]
            })
        })
}
