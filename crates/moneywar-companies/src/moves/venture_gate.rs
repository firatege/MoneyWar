//! Girişimin kapısı (`docs/firm-moves-plan.md` §4.1, §4.4). Girişimin tesis
//! tarafında teklifi yoktur; kapı hamleyi ay sonunun sayılarıyla yeniden
//! denetler: firma yaşıyor, tesis var ve açık, firma bu tesise bu ay başka
//! girişim yapmadı, sayılar (iş yeri, bedel, süre) kuralın verdiği, geri ödeme
//! sınırı, kasa (yedek dışı) yeter ve işten sonra nakit kuralının eşiği kalır.
//! Karakterin tercihi (tür, bölge) seçimdir, kapı onu sınamaz.

use super::gate::{Preview, Reason};
use crate::venture::{
    Venture,
    forecast::{Desk, Site, required},
};

/// Kapının ay sonu sayıları: ay, tesisler, firma masaları, yapım süresi,
/// normal marj ve firmanın tesisteki geri ödeme sınırı (sepet zincirinde
/// temkinli sınır dahil).
pub(crate) struct Terms<'a> {
    pub month: u32,
    pub sites: &'a [Site],
    pub desks: &'a [Desk],
    pub build_months: u32,
    pub margin_bps: u32,
    pub limit: &'a dyn Fn(usize, &Site) -> u32,
}

/// Girişimi uygulamadan denetler; `done`, bu ay önce kabul edilen girişimlerdir.
pub(crate) fn validate_venture(
    v: &Venture,
    terms: &Terms<'_>,
    done: &[Venture],
) -> Result<Preview, Reason> {
    let desk = terms
        .desks
        .get(v.firm)
        .filter(|d| d.alive)
        .ok_or(Reason::NoSuchFirm)?;
    let site = (terms.sites.iter())
        .find(|s| (s.region, s.at) == (v.region, v.plant) && s.kind == v.kind)
        .ok_or(Reason::NoSuchFacility)?;
    if site.capacity == 0 || site.level_places == 0 {
        return Err(Reason::Closed);
    }
    let mine = || done.iter().filter(|d| d.firm == v.firm);
    if mine().any(|d| (d.region, d.plant) == (v.region, v.plant)) {
        return Err(Reason::AlreadyMoved);
    }
    let places = u64::from(v.levels).checked_mul(site.level_places);
    let cost = u64::from(v.levels).checked_mul(site.level_cost);
    if v.levels == 0
        || places != Some(v.places)
        || cost != Some(v.cost)
        || v.left != terms.build_months
        || v.month != terms.month
    {
        return Err(Reason::StaleTerms);
    }
    let limit = (terms.limit)(v.firm, site);
    if site.payback(terms.build_months).is_none_or(|p| p > limit) {
        return Err(Reason::BeyondLimits);
    }
    let spent: u128 = mine().map(|d| u128::from(d.cost)).sum::<u128>() + u128::from(v.cost);
    let spend_of = |d: &Venture| {
        let s = terms
            .sites
            .iter()
            .find(|s| (s.region, s.at) == (d.region, d.plant));
        u128::from(d.levels) * u128::from(s.map_or(0, |s| s.level_spend))
    };
    let extra: u128 = mine().map(spend_of).sum::<u128>() + spend_of(v);
    let room = u128::from(desk.spendable);
    if spent > room {
        return Err(Reason::CannotAfford);
    }
    let extra = u64::try_from(extra).unwrap_or(u64::MAX);
    if room - spent < required(desk, extra, terms.margin_bps) {
        return Err(Reason::CashRule);
    }
    Ok(Preview {
        firm: v.firm,
        money: v.cost,
        levels: v.levels,
        projects: 1,
    })
}

/// Girişimleri sırayla denetler; her biri öncekilerle birlikte geçmelidir.
pub(crate) fn admit_ventures(
    ventures: &[Venture],
    terms: &Terms<'_>,
) -> Result<Vec<Preview>, (Venture, Reason)> {
    (ventures.iter().enumerate())
        .map(|(i, v)| validate_venture(v, terms, &ventures[..i]).map_err(|r| (v.clone(), r)))
        .collect()
}
