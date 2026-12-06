//! Firmanın parasını ödeyerek bir tesisin (gıda ya da ham madde, aynı kurallarla)
//! büyüme adımını kurdurması. Kurallar koddan önce `docs/company-rivals-plan.md`
//! dosyasına ("Seviyeli tek tesis", çözülen soru 4) yazıldı.
//!
//! Tesis ay sonunda büyümek isterse (`Company::wanted`) firmalar o adımı
//! kurdurmayı teklif eder. Seçilen firma bedelin tamamını o ay öder; yapım
//! gelecek ay başlar ve biten seviyeler onundur. Kimse kurdurmazsa tesis gelecek
//! ay kendi kasasıyla büyür ve yeni seviyeler bağımsızdır.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, Firm, FirmRules, Grant, Kind, Plant,
    choose::{DealRules, Site},
    firm::{Grants, Owners},
    holdings::Holdings,
    math::{BPS, mul, share},
    purchase::rebuilt_gain,
    stake::{self, Shortfall},
};

/// Bir kurdurma: karar ve kaydı. Para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Build {
    pub firm: usize,
    /// Bölgenin sırası (`Region::index`), tesisin bölgedeki sırası (gıda
    /// tesisleri, sonra ham madde tesisi) ve türü.
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    /// Kurulacak seviyeler ve iş yerleri.
    pub levels: u32,
    pub places: u64,
    /// Firmanın kasasından çıkıp tesise yapım parası olarak giden.
    pub cost: u64,
    /// Beklenen aylık kazanç (`stake::gain`).
    pub gain: u64,
    /// Yapım ayları dahil geri ödeme.
    pub payback: u32,
}

/// Kurdurma kuralları: firma, geri ödeme sınırları ve yapım süresi.
pub(crate) type Rules<'a> = (&'a FirmRules, &'a DealRules, u32);

/// Tesis bu ay büyümek istiyor, yapımı yok ve durmamış mı? İstediği iş yerleri.
fn wanted(plant: &Plant) -> Option<u64> {
    let c = &plant.company;
    c.wanted
        .filter(|_| c.project.is_none() && c.grant.is_none() && !c.is_stopped())
}

/// Firmanın bu tesis için teklifi; sınırları geçemezse yoktur.
fn offer(
    (firm, region, at, kind): (usize, usize, usize, Kind),
    (plant, held): (&Plant, &Holdings),
    site: &Site,
    (firms, deals, build_months): Rules,
) -> Result<Option<Build>, CompanyError> {
    let Some(places) = wanted(plant) else {
        return Ok(None);
    };
    let level_places = plant.company.level_places;
    let levels = u32::try_from(places / level_places.max(1)).map_err(|_| CompanyError::Overflow)?;
    let cost = mul(places, site.place_value)?;
    let after = held.grown(Some(firm), levels)?;
    let efficiency = (firms.input_bps.as_slice(), site.outside_cost(kind)?);
    let shortfall = site.shortfall(at);
    let Some(gain) = stake::build_gain(plant, (held, &after), firm, efficiency, shortfall)? else {
        return Ok(None);
    };
    let bad = share(gain, deals.bad_demand_bps)?;
    let (normal, worst) = firms.limits(deals, firm);
    let limits = (
        stake::payback(cost, gain, build_months, normal),
        stake::payback(cost, bad, build_months, worst),
    );
    let (Some(payback), Some(_)) = limits else {
        return Ok(None);
    };
    Ok(Some(Build {
        firm,
        region,
        plant: at,
        kind,
        levels,
        places,
        cost,
        gain,
        payback,
    }))
}

/// Herhangi bir firmanın bu tesiste `places` iş yerlik kurdurması eşiği geçer
/// mi (kasaya bakmadan, tesis büyümek istemese de)? Devlet bu yerde bekler
/// (`state::public`).
pub(crate) fn passes(
    (firms, region, at): (usize, usize, usize),
    (plant, held): (&Plant, &Holdings),
    site: &Site,
    places: u64,
    rules: Rules,
) -> Result<bool, CompanyError> {
    let free = Plant {
        company: crate::Company {
            wanted: Some(places),
            ..plant.company.clone()
        },
        ..plant.clone()
    };
    for firm in 0..firms {
        if offer((firm, region, at, plant.kind), (&free, held), site, rules)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Bütün firmaların bu ayki geçerli kurdurma teklifleri (kasasının yedek dışı
/// kısmı bedele yetenler), bölgelerin bütün tesislerinde.
pub(crate) fn offers(
    (firms, owners): (&[Firm], &Owners),
    sites: &[Site; Region::COUNT],
    rules: Rules,
) -> Result<Vec<Build>, CompanyError> {
    let mut found = Vec::new();
    for (firm, state) in firms.iter().enumerate() {
        for region in 0..Region::COUNT {
            let local = sites[region].local;
            if local.facilities().count() != owners[region].len() {
                return Err(CompanyError::Inconsistent("sahipsiz tesis"));
            }
            for (at, pair) in local.facilities().zip(&owners[region]).enumerate() {
                let kind = pair.0.kind;
                let offer = offer((firm, region, at, kind), pair, &sites[region], rules)?;
                let spend = rules.0.spendable(firm, state.fund);
                found.extend(offer.filter(|offer| offer.cost <= spend));
            }
        }
    }
    Ok(found)
}

/// Seçilen kurdurmaların yapım paraları, bölge ve tesis sırasıyla.
pub(crate) fn grants(owners: &Owners, builds: &[Build]) -> Grants {
    std::array::from_fn(|region| {
        (0..owners[region].len())
            .map(|at| {
                (builds.iter())
                    .find(|b| (b.region, b.plant) == (region, at))
                    .map(|b| Grant {
                        places: b.places,
                        money: b.cost,
                        firm: b.firm,
                    })
            })
            .collect()
    })
}

/// Kurdurmaları karar kodunu kullanmadan yeniden kurar: tesis büyümek istiyordu
/// (bir büyüme adımı, tam seviye; `by_need` ise, yani pazar fiyatında, adım
/// istenen işlerin iş yerlerini aşan kısmını karşılayacak kadar büyür) ve yapımı
/// yoktu; bedel o ayın iş yeri değeri ×
/// iş yeri, kazanç ve yapım dahil geri ödeme sınırlar içinde, kasa yetiyordu;
/// tesise geçen yapım parası tam bu bedel ve bu firmanındır.
pub(crate) fn check(
    owners: &Owners,
    (sites, given): (&[Site; Region::COUNT], &Grants),
    (firms, builds): (&[Firm], &[Build]),
    ((firm_rules, deals, build_months), (step_bps, by_need)): (Rules, (u32, bool)),
    month: u32,
) -> Result<(), CompanyError> {
    let fair = builds.iter().all(|deal| {
        let (Some(site), Some(held), Some(firm)) = (
            sites.get(deal.region),
            owners.get(deal.region).and_then(|o| o.get(deal.plant)),
            firms.get(deal.firm),
        ) else {
            return false;
        };
        let Some(plant) = site.local.facility(deal.plant) else {
            return false;
        };
        // Tür, tesisin kendi türüdür (bölgedeki yerinden değil).
        let Ok(outside) = site.outside_cost(plant.kind) else {
            return false;
        };
        let c = &plant.company;
        let lp = c.level_places;
        let total = u64::from(held.total());
        let step = (total * u64::from(step_bps) / u64::from(BPS)).max(1);
        let needed = site.shortfall(deal.plant).needed;
        let short = needed.saturating_sub(c.capacity).div_ceil(lp.max(1));
        let step = if by_need { step.max(short) } else { step };
        let places = step * lp;
        let cost = u128::from(places) * u128::from(site.place_value);
        let firms_before: Vec<(usize, u32)> = held.holders().collect();
        let levels = u32::try_from(step).unwrap_or(u32::MAX);
        let mut firms_after = firms_before.clone();
        match firms_after.iter_mut().find(|(f, _)| *f == deal.firm) {
            Some(entry) => entry.1 += levels,
            None => firms_after.push((deal.firm, levels)),
        }
        let independent = held.base_levels();
        let extra = unmet_profit(c, total, step, site.shortfall(deal.plant));
        let gain = rebuilt_gain(
            plant,
            ((&firms_before, independent), (&firms_after, independent)),
            deal.firm,
            (&firm_rules.input_bps, outside),
            extra,
        );
        let Some(gain) = gain.filter(|g| *g > 0) else {
            return false;
        };
        let bad = gain * i128::from(deals.bad_demand_bps) / i128::from(BPS);
        let months = |gain: i128| {
            u128::from(deal.cost).div_ceil(gain.unsigned_abs().max(1)) + u128::from(build_months)
        };
        let (normal, worst) = firm_rules.limits(deals, deal.firm);
        deal.kind == plant.kind
            && c.wanted == Some(places)
            && c.project.is_none()
            && c.grant.is_none()
            && !(c.capacity > 0 && c.staff == 0 && c.jobs == 0)
            && deal.places == places
            && deal.levels == levels
            && u128::from(deal.cost) == cost
            && i128::from(deal.gain) == gain
            && months(gain) == u128::from(deal.payback)
            && months(gain) <= u128::from(normal)
            && bad > 0
            && months(bad) <= u128::from(worst)
            && deal.cost <= firm_rules.spendable(deal.firm, firm.fund)
            && given
                .get(deal.region)
                .and_then(|g| g.get(deal.plant))
                .copied()
                .flatten()
                == Some(Grant {
                    places,
                    money: deal.cost,
                    firm: deal.firm,
                })
    });
    let others = (0..Region::COUNT).all(|region| {
        (given[region].iter().enumerate()).all(|(at, grant)| {
            grant.is_none() || builds.iter().any(|b| (b.region, b.plant) == (region, at))
        })
    });
    if fair && others {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "seviye kurdurma",
        })
    }
}

/// Denetimin kendi hesabı: `L` seviyeli tesise `k` seviye eklenince yeni
/// seviyelerin karşılanmayan talepten aylık kârı, ort. kâr × min(k × üretim,
/// talep × L) ÷ (L × üretim); kâr, talep ya da üretim yoksa 0.
fn unmet_profit(company: &crate::Company, levels: u64, added: u64, short: Shortfall) -> i128 {
    let year: i128 = company.profits.iter().map(|p| i128::from(*p)).sum();
    let average = year / 12;
    let (l, k) = (u128::from(levels), u128::from(added));
    let (units, output) = (u128::from(short.units), u128::from(short.output));
    if average <= 0 || l == 0 || units == 0 || output == 0 {
        return 0;
    }
    let sold = (k * output).min(units * l);
    let scaled = average.unsigned_abs() * sold / (l * output);
    i128::try_from(scaled).unwrap_or(i128::MAX)
}

#[cfg(test)]
mod tests;
