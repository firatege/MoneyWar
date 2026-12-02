//! Firmanın çalışan bağımsız tesisi satın alması. Kurallar koddan önce
//! `docs/company-rivals-plan.md` dosyasına ("Bağımsız tesisler ve tesis satın
//! alan firmalar") yazıldı.
//!
//! Fiyat tesisin defter değeri × primdir; bağımsız sahip bu fiyata her zaman
//! satar ve para oyundan çıkar. Firmanın beklediği aylık kazanç, tesisin son 12
//! aylık kâr ortalaması ile alıcının veriminden gelen girdi tasarrufudur. Geri
//! ödeme girişin sınırlarını geçmelidir. Hangi işin (giriş ya da satın alma)
//! seçileceğine `entry::decide` karar verir.

use moneywar_society::Region;
use serde::{Deserialize, Serialize};

use crate::{
    Company, CompanyError, Entry, EntryRules, Firm, FirmRules, Plant,
    company::{Local, PROFIT_MONTHS},
    entry::Site,
    firm::{self, Owners},
    math::{BPS, add, mul, share},
};

/// Satın alma kuralları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PurchaseRules {
    /// Fiyat, tesisin defter değerine göre (10.000 = değeri kadar).
    pub price_bps: u32,
}

/// Bir satın alma: karar ve kaydı. Para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Purchase {
    pub firm: usize,
    /// Bölgenin sırası (`Region::index`).
    pub region: usize,
    /// Tesisin bölgedeki sırası: ay sonunda, açılan tesisler eklendikten sonra.
    pub plant: usize,
    /// Tesisin defter değeri.
    pub worth: u64,
    /// Firmanın kasasından çıkıp eski sahibine giden: oyundan çıkar.
    pub price: u64,
    /// Beklenen aylık kazanç: kâr ortalaması ve verim kazancı.
    pub gain: u64,
    /// Fiyatın kaç aylık kazançla döndüğü.
    pub payback: u32,
}

/// Defter değerinin, bölgenin hesaplarında kullanılan birim değerleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Book {
    pub stock: u64,
    pub material: u64,
    pub place: u64,
}

/// Satın almanın kuralları: firma, giriş (sınırlar) ve satın alma.
pub(crate) type Rules<'a> = (&'a FirmRules, &'a EntryRules, &'a PurchaseRules);

/// Tesisin defter değeri: kasa, mal, ham madde ve (yapımdakiler dahil) iş yerleri.
pub(crate) fn worth(plant: &Plant, book: &Book) -> Result<u64, CompanyError> {
    let company = &plant.company;
    let goods = add(
        mul(company.stock, book.stock)?,
        mul(plant.materials.stock, book.material)?,
    )?;
    let places = mul(company.planned_capacity()?, book.place)?;
    add(add(company.cash, goods)?, places)
}

/// Verimi `efficiency` olan firmanın bu tesisten beklediği aylık kazanç:
/// son 12 ayın kâr ortalaması + (bugünkü − alıcının verimiyle) birim dış girdi
/// bedeli × beklenen aylık satış. Sıfır ya da eksiyse yoktur.
pub(crate) fn gain(
    plant: &Plant,
    efficiency: u32,
    outside_cost: u64,
) -> Result<Option<u64>, CompanyError> {
    let year: i128 = plant.company.profits.iter().map(|p| i128::from(*p)).sum();
    let months = i128::try_from(PROFIT_MONTHS).map_err(|_| CompanyError::Overflow)?;
    let now = share(outside_cost, plant.input_bps)?;
    let input_bps = u32::try_from(share(u64::from(plant.base_input_bps), efficiency)?)
        .map_err(|_| CompanyError::Overflow)?;
    let then = share(outside_cost, input_bps)?;
    let saving = (i128::from(now) - i128::from(then)) * i128::from(plant.company.expected_demand);
    let gain = year / months + saving;
    Ok(u64::try_from(gain).ok().filter(|gain| *gain > 0))
}

/// Fiyatın kaç ayda döndüğü (yukarı yuvarlanır); sınırı aşıyorsa yoktur.
fn months(price: u64, gain: u64, limit: u32) -> Option<u32> {
    (gain > 0)
        .then(|| price.div_ceil(gain))
        .and_then(|months| u32::try_from(months).ok())
        .filter(|months| *months <= limit)
}

/// Satılabilir mi? Bağımsızdır; yapımı ya da firma payı sürmez.
fn is_for_sale(plant: &Plant, owner: Option<usize>) -> bool {
    owner.is_none() && plant.company.project.is_none() && plant.company.grant.is_none()
}

/// Firmanın bu tesis için teklifi; sınırları geçemezse yoktur.
fn offer(
    (firm, region, at): (usize, usize, usize),
    plant: &Plant,
    (site, book): (&Site, &Book),
    (firms, entry, rules): Rules,
) -> Result<Option<Purchase>, CompanyError> {
    let efficiency = (firms.input_bps.get(firm).copied())
        .ok_or(CompanyError::Inconsistent("verimi olmayan firma"))?;
    let worth = worth(plant, book)?;
    let price = share(worth, rules.price_bps)?;
    let Some(gain) = gain(plant, efficiency, site.outside_cost)? else {
        return Ok(None);
    };
    let bad = share(gain, entry.bad_demand_bps)?;
    let limits = (
        months(price, gain, entry.payback_months),
        months(price, bad, entry.bad_payback_months),
    );
    let (Some(payback), Some(_)) = limits else {
        return Ok(None);
    };
    Ok(Some(Purchase {
        firm,
        region,
        plant: at,
        worth,
        price,
        gain,
        payback,
    }))
}

/// Bütün firmaların bu ayki geçerli satın alma teklifleri. Yapımı süren firma
/// almaz; firma tesisi olan bölgede almaz; kasası fiyata yetmeli. İlk 12 ayda
/// kâr geçmişi dolmadığı için kimse almaz.
pub(crate) fn offers(
    (firms, building): (&[Firm], &[Entry]),
    owners: &Owners,
    (sites, books): (&[Site; Region::COUNT], &[Book; Region::COUNT]),
    rules: Rules,
    month: u32,
) -> Result<Vec<Purchase>, CompanyError> {
    if usize::try_from(month).is_ok_and(|month| month < PROFIT_MONTHS) {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for (firm, state) in firms.iter().enumerate() {
        if building.iter().any(|entry| entry.firm == firm) {
            continue;
        }
        for region in (0..Region::COUNT).filter(|r| !owners[*r].contains(&Some(firm))) {
            let plants = &sites[region].local.plants;
            if plants.len() != owners[region].len() {
                return Err(CompanyError::Inconsistent("sahipsiz tesis"));
            }
            for (at, (plant, owner)) in plants.iter().zip(&owners[region]).enumerate() {
                if !is_for_sale(plant, *owner) {
                    continue;
                }
                let place = (&sites[region], &books[region]);
                let offer = offer((firm, region, at), plant, place, rules)?;
                found.extend(offer.filter(|offer| offer.price <= state.fund));
            }
        }
    }
    Ok(found)
}

/// Satın alınan tesisler alıcının olur; sahip listesi ve verim birlikte değişir.
pub(crate) fn apply(
    locals: [Local; Region::COUNT],
    owners: &Owners,
    bought: &[Purchase],
    rules: &FirmRules,
) -> Result<([Local; Region::COUNT], Owners), CompanyError> {
    let mut owners = owners.clone();
    let mut changed = Vec::with_capacity(Region::COUNT);
    for (region, local) in locals.into_iter().enumerate() {
        let mut plants = Vec::with_capacity(local.plants.len());
        for (at, plant) in local.plants.into_iter().enumerate() {
            let buyer = (bought.iter()).find(|p| (p.region, p.plant) == (region, at));
            plants.push(match buyer {
                Some(purchase) => {
                    let owner = (owners[region].get_mut(at))
                        .ok_or(CompanyError::Inconsistent("sahipsiz tesis"))?;
                    *owner = Some(purchase.firm);
                    firm::owned_by(&plant, Some(purchase.firm), Some(rules))?
                }
                None => plant,
            });
        }
        changed.push(Local { plants, ..local });
    }
    let stray = bought
        .iter()
        .any(|p| (changed.get(p.region)).is_none_or(|local: &Local| p.plant >= local.plants.len()));
    if stray {
        return Err(CompanyError::Inconsistent("olmayan tesis satın alındı"));
    }
    let locals = (changed.try_into()).map_err(|_| CompanyError::Inconsistent("bölge sayısı"))?;
    Ok((locals, owners))
}

/// Satın almanın yeniden kurulması için ay sonundaki durum.
pub(crate) struct Sides<'a> {
    pub locals: &'a [Local; Region::COUNT],
    pub owners: &'a Owners,
}

/// Satın almaları karar kodunu kullanmadan yeniden kurar: tesis bağımsızdı ve
/// yapımsızdı; firmanın o bölgede tesisi ve hiç yapımı yoktu, bu ay başka işi
/// yok; bölgede ayda tek yeni iş var; fiyat = değer × prim, kazanç ve geri ödeme
/// sınırlar içinde, kasa yetiyordu; tesis artık alıcınındır, verimi alıcınınkidir
/// ve başka hiçbir şeyi değişmedi. Paranın kasadan çıkışını `entry::check` sınar.
pub(crate) fn check(
    (before, after): (Sides, Sides),
    (firms, building, started): (&[Firm], &[Entry], &[Entry]),
    bought: &[Purchase],
    (sites, books): (&[Site; Region::COUNT], &[Book; Region::COUNT]),
    (rules, month): (Rules, u32),
) -> Result<(), CompanyError> {
    let early = usize::try_from(month).is_ok_and(|month| month < PROFIT_MONTHS);
    let deals = bought.iter().enumerate().all(|(at, deal)| {
        let alone = !(bought[at + 1..].iter())
            .any(|other| other.firm == deal.firm || other.region == deal.region)
            && !(started.iter()).any(|e| e.firm == deal.firm || e.region == deal.region);
        let free = !building.iter().any(|entry| entry.firm == deal.firm);
        alone && free && !early && is_fair(deal, &before, firms, (sites, books), rules)
    });
    let others = (0..Region::COUNT).all(|region| {
        let (old, new) = (&before.locals[region].plants, &after.locals[region].plants);
        let (was, now) = (&before.owners[region], &after.owners[region]);
        old.len() == new.len()
            && was.len() == now.len()
            && (0..old.len()).all(|at| {
                let deal = (bought.iter()).find(|d| (d.region, d.plant) == (region, at));
                match deal {
                    None => old[at] == new[at] && was[at] == now[at],
                    Some(deal) => is_handed_over(deal, (&old[at], &new[at]), now[at], rules.0),
                }
            })
    });
    if deals && others {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "tesis satın alma",
        })
    }
}

/// Teklif, eski durumdan bağımsız olarak yeniden hesaplanır.
fn is_fair(
    deal: &Purchase,
    before: &Sides,
    firms: &[Firm],
    (sites, books): (&[Site; Region::COUNT], &[Book; Region::COUNT]),
    (firm_rules, entry, rules): Rules,
) -> bool {
    let (Some(local), Some(owners), Some(site), Some(book)) = (
        before.locals.get(deal.region),
        before.owners.get(deal.region),
        sites.get(deal.region),
        books.get(deal.region),
    ) else {
        return false;
    };
    let (Some(plant), Some(None), Some(firm), Some(efficiency)) = (
        local.plants.get(deal.plant),
        owners.get(deal.plant),
        firms.get(deal.firm),
        firm_rules.input_bps.get(deal.firm),
    ) else {
        return false;
    };
    let c = &plant.company;
    let wide = u128::from;
    let places = wide(c.capacity) + c.project.map_or(0, |p| wide(p.places));
    let worth = wide(c.cash)
        + wide(c.stock) * wide(book.stock)
        + wide(plant.materials.stock) * wide(book.material)
        + places * wide(book.place);
    let price = worth * wide(u64::from(rules.price_bps)) / wide(u64::from(BPS));
    let year: i128 = c.profits.iter().map(|p| i128::from(*p)).sum();
    let unit = |bps: u128| wide(site.outside_cost) * bps / wide(u64::from(BPS));
    let then =
        wide(u64::from(plant.base_input_bps)) * wide(u64::from(*efficiency)) / wide(u64::from(BPS));
    let saving = i128::try_from(unit(wide(u64::from(plant.input_bps)))).unwrap_or(i128::MAX)
        - i128::try_from(unit(then)).unwrap_or(i128::MAX);
    let gain = year / 12 + saving * i128::from(c.expected_demand);
    let bad = gain * i128::from(entry.bad_demand_bps) / i128::from(BPS);
    let within = |gain: i128, limit: u32| {
        gain > 0 && wide(deal.price).div_ceil(gain.unsigned_abs()) <= u128::from(limit)
    };
    c.project.is_none()
        && c.grant.is_none()
        && !owners.contains(&Some(deal.firm))
        && worth == wide(deal.worth)
        && price == wide(deal.price)
        && gain == i128::from(deal.gain)
        && wide(deal.price).div_ceil(wide(deal.gain).max(1)) == u128::from(deal.payback)
        && within(gain, entry.payback_months)
        && within(bad, entry.bad_payback_months)
        && deal.price <= firm.fund
}

/// Satın alınan tesis yalnız sahibini, `by_firm` işaretini ve verimini değiştirir.
fn is_handed_over(
    deal: &Purchase,
    (old, new): (&Plant, &Plant),
    owner: Option<usize>,
    rules: &FirmRules,
) -> bool {
    let efficiency = rules.input_bps.get(deal.firm).copied().map(u64::from);
    let input = efficiency.map(|e| u64::from(old.base_input_bps) * e / u64::from(BPS));
    let expected = Plant {
        input_bps: new.input_bps,
        company: Company {
            by_firm: true,
            ..old.company.clone()
        },
        ..old.clone()
    };
    owner == Some(deal.firm) && input == Some(u64::from(new.input_bps)) && *new == expected
}

#[cfg(test)]
mod tests;
