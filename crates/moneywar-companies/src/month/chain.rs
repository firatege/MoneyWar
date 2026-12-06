//! Ayın mal zinciri: katman katman ticaret, satış ve üretim.
//!
//! İş sırası tür tablosundan çıkar (`Types::work_order`): hanelere satan türler
//! (0. katman) ay ortasında satar, üretir ve girdilerini sipariş eder
//! (`Office::serve_households`). Sonra her `k = 1, 2, …` katmanı için önce bu katmanın
//! mallarının ticareti mal başına çözülür (`trade::settle`), sonra bu katmanın
//! tesisleri o satışla üretir ve kendi girdilerini sipariş eder. Bir mal,
//! onu kullanan bütün tesisler sipariş verdikten sonra satılır.
//!
//! **Zamanlama (bugünkü gıda/tarla düzeni):** satıcı ay başındaki stoğundan
//! (ve ay başı fiyatıyla) satar; bu ayın üretimi stoğa ancak satıştan sonra
//! girer, alıcısına en erken gelecek ay satılır. Alıcı da aldığı girdiyi
//! gelecek ay kullanır: bu ay ay başındaki girdi stoğuyla üretir.

use moneywar_society::Region;

use super::{Midmonth, Office, Opening, Stage, cook, trade_sale};
use crate::{
    CompanyError, ForeignRoute, Kind, Route,
    foreign::Offer,
    inputs,
    rules::TradeRules,
    state::Orders,
    trade::{self, Buyer, Deal, Freights, RegionDeal, Stall},
    world::try_regions,
};

const N: usize = Region::COUNT;

/// Bütün bölgelerin, katman katman alım satımı.
#[derive(Debug, Clone)]
pub(crate) struct Traded {
    /// Bölge başına, mal başına alım satım; ticaret sırasıyla (katman, sonra tür
    /// numarası).
    pub deals: [Vec<(Kind, RegionDeal)>; N],
    /// Bütün malların gönderileri, ticaret sırasıyla.
    pub routes: Vec<Route>,
    /// Bütün malların dış gönderileri (ithalat ve ihracat), ticaret sırasıyla.
    pub foreign: Vec<ForeignRoute>,
    /// Mal başına (tür numarasıyla) ihracat primi isteyenlerin bütçeden önceki
    /// prim tutarı.
    pub premium_needs: Vec<(Kind, u64)>,
}

/// Bütün katmanların ticareti ve satıcıların işi. `offices` ve `openings`
/// bölge sırasıyladır; `middles`, 0. katmanın işinden sonraki bölgelerdir.
/// `offers`, mal başına (tür numarasıyla) bu ayın dış ticaretidir; boşsa dış
/// ticaret yoktur. Devlet (`orders`), malın ticaretinden sonra artan stoktan
/// alır.
pub(crate) fn trade(
    offices: &[Office<'_>; N],
    openings: &[Opening; N],
    middles: [Midmonth; N],
    (freights, rules): (&[Freights], Option<&TradeRules>),
    (offers, orders): (&[Option<Offer<'_>>], Option<&Orders>),
) -> Result<([Midmonth; N], Traded), CompanyError> {
    let order = offices[0].types.work_order()?;
    // Kesilen kıtlık isteği yeri kalan satıcıya gider: yalnız pazar fiyatında.
    let refill = offices[0].rules.common.market_price.is_some();
    let mut middles = middles;
    let mut deals: [Vec<(Kind, RegionDeal)>; N] = std::array::from_fn(|_| Vec::new());
    let (mut routes, mut foreign, mut premium_needs) = (Vec::new(), Vec::new(), Vec::new());
    for layer in order.iter().skip(1) {
        for good in layer {
            let stalls = try_regions(|r| stall(&openings[r.index()], &middles[r.index()], *good))?;
            let none = Freights::default();
            let paths = freights.get(good.index()).unwrap_or(&none);
            let offer = offers.get(good.index()).and_then(Option::as_ref);
            let settled = trade::settle(*good, &stalls, paths, rules, offer, refill)?;
            for (list, deal) in deals.iter_mut().zip(settled.deals) {
                list.push((*good, deal));
            }
            routes.extend(settled.routes);
            foreign.extend(settled.foreign);
            premium_needs.push((*good, settled.premium_need));
        }
        let mut each = middles.into_iter();
        middles = try_regions(|region| {
            let i = region.index();
            let middle = (each.next()).ok_or(CompanyError::Inconsistent("bölge eksik"))?;
            offices[i].work_layer(&openings[i], middle, (layer, orders), &deals[i])
        })?;
    }
    Ok((
        middles,
        Traded {
            deals,
            routes,
            foreign,
            premium_needs,
        },
    ))
}

impl Office<'_> {
    /// `kinds` türlerinin tesisleri, mallarının satışıyla üretir ve kendi
    /// girdilerini sipariş eder. Diğer tesisler olduğu gibi kalır.
    fn work_layer(
        &self,
        opening: &Opening,
        middle: Midmonth,
        (kinds, orders): (&[Kind], Option<&Orders>),
        deals: &[(Kind, RegionDeal)],
    ) -> Result<Midmonth, CompanyError> {
        let Midmonth {
            stages, mut state, ..
        } = middle;
        let mut next = Vec::with_capacity(stages.len());
        for (plant, stage) in opening.desks.iter().zip(stages) {
            next.push(match stage {
                Stage::Waiting(staffing) if kinds.contains(&plant.kind) => {
                    let deal = (deals.iter().find(|(good, _)| *good == plant.kind))
                        .ok_or(CompanyError::Inconsistent("malın ticareti yok"))?;
                    let (sale, bought) = self.for_state(plant, trade_sale(&deal.1)?, orders)?;
                    state.extend(bought);
                    Stage::Buyer(cook(plant, staffing, sale, self.rules.of(plant.kind)?)?)
                }
                other => other,
            });
        }
        Ok(Midmonth {
            stages: next,
            state,
            ..middle
        })
    }
}

/// Bölgenin `good` malındaki tezgâhı: üreticinin ay başı fiyatı ve stoğu,
/// malı girdi olarak kullanan tesislerin siparişleri (tesis sırasıyla; her
/// alıcı tesisin bölgedeki sırasını taşır). Alıcılar sipariş vermiş olmalıdır.
/// Bölgede üretici yoksa alıcı da olamaz; tezgâh boştur.
pub(crate) fn stall(
    opening: &Opening,
    middle: &Midmonth,
    good: Kind,
) -> Result<Stall, CompanyError> {
    let mut sellers = opening.desks.iter().filter(|plant| plant.kind == good);
    let (seller, None) = (sellers.next(), sellers.next()) else {
        return Err(CompanyError::Inconsistent("bölgede bir maldan iki üretici"));
    };
    let mut buyers = Vec::new();
    for (at, (plant, stage)) in opening.desks.iter().zip(&middle.stages).enumerate() {
        let Some(i) = plant.inputs.iter().position(|input| input.good == good) else {
            continue;
        };
        let Stage::Buyer(kitchen) = stage else {
            return Err(CompanyError::Inconsistent("alıcı henüz sipariş vermedi"));
        };
        let bin = (kitchen.bins.get(i)).ok_or(CompanyError::Inconsistent("sipariş eksik"))?;
        buyers.push(Buyer {
            plant: at,
            order: bin.order,
            highest: inputs::highest(
                (plant.desk.company.price, plant.desk.now.priced_outside_cost),
                (&plant.inputs, &plant.materials),
                i,
            )?,
        });
    }
    match seller {
        Some(seller) => Ok(Stall {
            price: seller.desk.company.price,
            stock: seller.desk.company.stock,
            buyers,
        }),
        None if buyers.is_empty() => Ok(Stall {
            price: 0,
            stock: 0,
            buyers,
        }),
        None => Err(CompanyError::Inconsistent("bölgede girdinin üreticisi yok")),
    }
}

/// Bölgenin `good` alımlarından `at` sıradaki tesisinki: tam bir tane olmalı.
pub(crate) fn deal_of(
    deals: &[(Kind, RegionDeal)],
    good: Kind,
    at: usize,
) -> Result<&Deal, CompanyError> {
    let mut found = (deals.iter())
        .filter(|(g, _)| *g == good)
        .flat_map(|(_, deal)| deal.deals.iter().filter(|d| d.plant == at));
    match (found.next(), found.next()) {
        (Some(deal), None) => Ok(deal),
        _ => Err(CompanyError::Inconsistent(
            "tesisin alımı yok ya da iki kez",
        )),
    }
}

#[cfg(test)]
mod tests;
