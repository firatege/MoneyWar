//! Gelirle esneyen hane talebi (`household_demand`).
//!
//! Geliri sepetini aşan gelir grupları, fazlanın bir kısmını (`spend_extra_bps`)
//! hanelere satılan mallara harcar. Bütçe mallara gelir esnekliklerine
//! (`elasticity`) göre bölünür; her malda para fiyata bölünerek birime çevrilir
//! ve temel ihtiyacın `max_extra_bps` katıyla sınırlanır. Stok kıtsa önce temel
//! sepet alınır; ek tüketim yalnız temel alımdan ve temel sepetin yedeğinden
//! (temel talebin `spare_stock_bps`'i, gelecek ayın temel alımına) artan
//! stoktan. Tesisin üretim ve stok hedefi temel + ek talebe göredir. Geliri sepetin altındaki gruplar ek
//! almaz; refah ve sepet karşılama oranları temel sepete göre kalır (toplum
//! değişmez, girdisi de). Ek harcamanın parası, bugün harcanmadan ay sonunda yok
//! olan hane gelirindendir; harcanmayan kısmı yine yok olur.

use std::collections::BTreeMap;

use moneywar_society::IncomeGroup;
use serde::Deserialize;

use crate::{
    CompanyError, CompanyRules, Kind, RegionReport,
    kinds::{Households, Types},
    math::{BPS, mul, ratio, share},
};

/// Ek tüketimin tavanı en çok temel ihtiyacın bu katı (bps).
const MAX_EXTRA_BPS: u32 = 10 * BPS;

/// Veri anahtarı: `household_demand { spend_extra_bps, max_extra_bps,
/// elasticity: { mal: bps } }`. Yoksa haneler yalnız temel sepeti alır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseholdDemandRules {
    /// Sepeti aşan gelirin en çok ne kadarı mallara harcanır?
    pub spend_extra_bps: u32,
    /// Bir malın ek tüketimi en çok temel ihtiyacının bu kadarı.
    pub max_extra_bps: u32,
    /// Mal başına (malın adıyla) gelir esnekliği: ek bütçe bunlara göre
    /// paylaşılır. Yazılmayan mal ek almaz; yalnız hanelere satılan mal olur.
    pub elasticity: BTreeMap<String, u32>,
}

/// Kuralın tür numarasıyla çözülmüş hâli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Extra {
    spend_bps: u32,
    max_bps: u32,
    /// Tür sırasıyla esneklik (ek almayan türde 0) ve toplamı.
    weights: Vec<u32>,
    total: u64,
    /// Temel sepet için tutulan yedek, temel talebe göre (`spare_stock_bps`).
    spare_bps: u32,
}

/// Bir malın bu ayki ek alımı.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ExtraSale {
    pub demand: u64,
    pub sold: u64,
    pub paid: u64,
}

impl HouseholdDemandRules {
    fn validate(&self) -> Result<(), CompanyError> {
        let bad = CompanyError::InvalidRules;
        if self.spend_extra_bps > BPS || self.max_extra_bps > MAX_EXTRA_BPS {
            return Err(bad(
                "ek harcama payı en çok %100, ek tüketim tavanı en çok temel ihtiyacın 10 katı",
            ));
        }
        if self
            .elasticity
            .values()
            .any(|w| !(1..=MAX_EXTRA_BPS).contains(w))
        {
            return Err(bad("gelir esnekliği 1–100.000 bps olmalı"));
        }
        Ok(())
    }
}

/// Kural yoksa `None`. Esnekliği yazılan her mal hanelere satılan bir maldır.
pub(crate) fn resolve(rules: &CompanyRules, types: &Types) -> Result<Option<Extra>, CompanyError> {
    let Some(demand) = &rules.household_demand else {
        return Ok(None);
    };
    demand.validate()?;
    let sold = |output: &str| {
        (rules.facilities.iter().zip(types.all()))
            .any(|(f, t)| f.output == output && t.households() != Households::Nobody)
    };
    if !demand.elasticity.keys().all(|good| sold(good)) {
        return Err(CompanyError::InvalidRules(
            "gelir esnekliği yalnız hanelere satılan malda olur",
        ));
    }
    let weights: Vec<u32> = (rules.facilities.iter())
        .map(|f| demand.elasticity.get(&f.output).copied().unwrap_or(0))
        .collect();
    Ok(Some(Extra {
        spend_bps: demand.spend_extra_bps,
        max_bps: demand.max_extra_bps,
        total: weights.iter().map(|w| u64::from(*w)).sum(),
        weights,
        spare_bps: rules.spare_stock_bps,
    }))
}

/// Grupların sepeti aşan gelirlerinin toplamı: `gelir − kişi × sepet`, artıysa.
pub(crate) fn excess(groups: &[IncomeGroup], basket: u64) -> u128 {
    (groups.iter())
        .map(|g| u128::from(g.income).saturating_sub(u128::from(g.people) * u128::from(basket)))
        .sum()
}

impl Extra {
    /// Bölgenin bu ayki ek harcama bütçesi.
    pub(crate) fn budget(&self, groups: &[IncomeGroup], basket: u64) -> Result<u64, CompanyError> {
        let spent = excess(groups, basket) * u128::from(self.spend_bps) / u128::from(BPS);
        u64::try_from(spent).map_err(|_| CompanyError::Overflow)
    }

    /// `kind` malının ek alımı: bütçenin malın esneklik payı fiyata bölünür,
    /// temel ihtiyacın `max_extra_bps` katını aşmaz; temel alımdan ve temel
    /// sepetin yedeğinden artan stoktan satılır (`(stock, (temel talep, temel
    /// alım))`).
    pub(crate) fn sale(
        &self,
        (kind, budget): (usize, u64),
        (needed, price): (u64, u64),
        (stock, basic): (u64, (u64, u64)),
    ) -> Result<ExtraSale, CompanyError> {
        let demand = self.wanted((kind, budget), (needed, price))?;
        if demand == 0 {
            return Ok(ExtraSale::default());
        }
        let free = (stock.saturating_sub(basic.1)).saturating_sub(self.reserve(basic.0)?);
        let sold = demand.min(free);
        Ok(ExtraSale {
            demand,
            sold,
            paid: mul(sold, price)?,
        })
    }

    /// `kind` malının ek isteği: bütçenin malın esneklik payı fiyata bölünür,
    /// temel ihtiyacın `max_extra_bps` katını aşmaz. Esnekliksiz ya da fiyatsız
    /// malda sıfır.
    pub(crate) fn wanted(
        &self,
        (kind, budget): (usize, u64),
        (needed, price): (u64, u64),
    ) -> Result<u64, CompanyError> {
        let weight = u64::from(self.weights.get(kind).copied().unwrap_or(0));
        if weight == 0 || price == 0 {
            return Ok(0);
        }
        let money = ratio(budget, weight, self.total)?;
        Ok((money / price).min(share(needed, self.max_bps)?))
    }

    /// Temel sepet için ayrılan yedek: temel talebin `spare_stock_bps`'i.
    fn reserve(&self, basic_demand: u64) -> Result<u64, CompanyError> {
        share(basic_demand, self.spare_bps)
    }
}

/// Defter denetimi: bütçe sepeti aşan gelirin payıdır; her malın ek alımı kendi
/// bütçe payını ve tavanını aşmaz, temel alımdan ve temel sepetin yedeğinden
/// artan stoktan satılır ve fiyatla ödenir; toplam ödenen bütçeyi aşmaz. Kural
/// yoksa hepsi sıfırdır.
pub(crate) fn is_right(
    extra: Option<&Extra>,
    region: &RegionReport,
    (groups, kinds): (&[IncomeGroup], &[Kind]),
) -> bool {
    let Some(extra) = extra else {
        return region.extra_budget == 0
            && (region.markets.iter())
                .all(|m| m.extra_demand == 0 && m.extra_sold == 0 && m.extra_paid == 0);
    };
    let budget = u128::from(region.extra_budget);
    let wanted = excess(groups, region.basket) * u128::from(extra.spend_bps);
    let is_budget = budget * u128::from(BPS) <= wanted && wanted < (budget + 1) * u128::from(BPS);
    let paid: u128 = region
        .markets
        .iter()
        .map(|m| u128::from(m.extra_paid))
        .sum();
    is_budget
        && paid <= budget
        && kinds.len() == region.markets.len()
        && (region.markets.iter().zip(kinds)).all(|(m, kind)| {
            let weight = extra
                .weights
                .get(kind.index())
                .map_or(0, |w| u128::from(*w));
            let (demand, price) = (u128::from(m.extra_demand), u128::from(m.price));
            let reserve = extra.reserve(m.demand).unwrap_or(u64::MAX);
            let left = (m.available.saturating_sub(m.sold)).saturating_sub(reserve);
            m.good == *kind
                && u128::from(m.extra_paid) == u128::from(m.extra_sold) * price
                && m.extra_sold == m.extra_demand.min(left)
                && demand * u128::from(BPS) <= u128::from(m.needed) * u128::from(extra.max_bps)
                && demand * price * u128::from(extra.total) <= budget * weight
        })
}

#[cfg(test)]
mod tests;
