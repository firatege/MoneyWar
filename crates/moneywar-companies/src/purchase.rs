//! Firmanın bağımsız seviye satın alması, gıda ya da ham madde tesisinden (aynı
//! kurallarla). Kurallar koddan önce `docs/company-rivals-plan.md` dosyasına
//! ("Seviyeli tek tesis") yazıldı.
//!
//! Firma bir tesisin bağımsız sahiplerinden bir büyüme adımı kadar seviye
//! (`level_step(L)`, bağımsız seviye daha azsa o kadar) satın alabilir; seviyesi
//! olduğu tesiste de. Fiyat `⌈değer × k × prim / (L × 10.000)⌉`'dir, bağımsız
//! sahip bu fiyata her zaman satar ve para oyundan çıkar. Hangi işin seçileceğine
//! `choose::decide` karar verir.
//!
//! Özelleştirme (`docs/state-plan.md` §3.3): devletin satılık işaretlediği
//! tesiste firmalar bağımsız seviye yerine kamu seviyesi alır, aynı fiyat
//! formülüyle; para hazineye girer (`from_state`).

use moneywar_society::Region;
use serde::{Deserialize, Serialize};

use crate::{
    CompanyError, Firm, FirmRules, Kind, Plant,
    choose::{DealRules, Site},
    company::PROFIT_MONTHS,
    firm::Owners,
    holdings::{Holdings, level_step},
    math::{BPS, add, mul, share},
    stake,
};

/// Satın alma kuralları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PurchaseRules {
    /// Fiyat, seviyelerin defter değerindeki payına göre (10.000 = payı kadar).
    pub price_bps: u32,
}

/// Bir satın alma: karar ve kaydı. Para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Purchase {
    pub firm: usize,
    /// Bölgenin sırası (`Region::index`), tesisin bölgedeki sırası (gıda
    /// tesisleri, sonra ham madde tesisi) ve türü.
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    /// Satın alınan seviyeler ve tesisin o andaki bütün seviyeleri.
    pub levels: u32,
    pub total: u32,
    /// Tesisin defter değeri.
    pub worth: u64,
    /// Firmanın kasasından çıkıp bağımsız sahiplere giden: oyundan çıkar.
    pub price: u64,
    /// Beklenen aylık kazanç (`stake::gain`).
    pub gain: u64,
    /// Fiyatın kaç aylık kazançla döndüğü.
    pub payback: u32,
    /// Satılan seviyeler kamunundu; fiyat hazineye girer.
    #[serde(skip_serializing_if = "crate::company::is_false")]
    pub from_state: bool,
}

/// Bu ay devletin kamu seviyelerini satışa çıkardığı tesisler: `(bölge, sıra)`.
pub(crate) type Selling = [(usize, usize)];

/// Satıcı: bağımsız sahipler ya da (satılık işaretli tesiste) devlet. Dönen,
/// satılabilecek seviye sayısıdır.
fn seller(held: &Holdings, from_state: bool) -> u32 {
    if from_state {
        held.public_levels()
    } else {
        held.independent_levels()
    }
}

/// Defter değerinin, tesisin hesaplarında kullanılan birim değerleri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Book {
    pub stock: u64,
    /// Girdi başına bir birimin değeri, türün girdi sırasıyla (`Plant.materials`).
    pub materials: Vec<u64>,
    pub place: u64,
}

impl Book {
    /// Tesisin girdi stoklarının değeri: `Σ stok_i × değer_i`.
    pub(crate) fn materials(&self, plant: &Plant) -> Result<u64, CompanyError> {
        if plant.materials.len() != self.materials.len() {
            return Err(CompanyError::Inconsistent("defterin girdi sayısı farklı"));
        }
        (plant.materials.iter().zip(&self.materials))
            .try_fold(0, |sum, (m, value)| add(sum, mul(m.stock, *value)?))
    }
}

/// Bölge başına, tesis sırasıyla (`Owners` gibi) birim değerler.
pub(crate) type Books = [Vec<Book>; Region::COUNT];

/// İşlemlerin kuralları: firma, geri ödeme sınırları ve satın alma.
pub(crate) type Rules<'a> = (&'a FirmRules, &'a DealRules, &'a PurchaseRules);

/// Tesisin defter değeri: kasa, mal, ham madde ve (yapımdakiler dahil) iş yerleri.
pub(crate) fn worth(plant: &Plant, book: &Book) -> Result<u64, CompanyError> {
    let company = &plant.company;
    let goods = add(mul(company.stock, book.stock)?, book.materials(plant)?)?;
    let places = mul(company.planned_capacity()?, book.place)?;
    add(add(company.cash, goods)?, places)
}

/// `k` seviyenin fiyatı: `⌈değer × k × prim / (L × 10.000)⌉` (u128, yukarı).
pub(crate) fn price(
    worth: u64,
    (k, total): (u32, u32),
    price_bps: u32,
) -> Result<u64, CompanyError> {
    let top = u128::from(worth) * u128::from(k) * u128::from(price_bps);
    let bottom = u128::from(total) * u128::from(BPS);
    match bottom {
        0 => Err(CompanyError::Inconsistent("seviyesiz tesis")),
        _ => u64::try_from(top.div_ceil(bottom)).map_err(|_| CompanyError::Overflow),
    }
}

/// Satılabilir mi? Satıcının seviyesi var; yapımı ya da ödenmiş yapım parası
/// yok; durmuş değil (durmuş tesis küçülüp kapanıyor).
fn is_for_sale(plant: &Plant, held: &Holdings, from_state: bool) -> bool {
    seller(held, from_state) > 0
        && plant.company.project.is_none()
        && plant.company.grant.is_none()
        && plant.company.public_grant.is_none()
        && !plant.company.is_stopped()
}

/// Firmanın bu tesis için teklifi; sınırları geçemezse yoktur.
fn offer(
    (firm, region, at, kind): (usize, usize, usize, Kind),
    (plant, held, from_state): (&Plant, &Holdings, bool),
    (site, book): (&Site, &Book),
    (firms, deals, rules): Rules,
    step_bps: u32,
) -> Result<Option<Purchase>, CompanyError> {
    let total = held.total();
    let step = level_step(u64::from(total), step_bps)?;
    let levels = u32::try_from(step)
        .map_err(|_| CompanyError::Overflow)?
        .min(seller(held, from_state));
    let worth = worth(plant, book)?;
    let price = price(worth, (levels, total), rules.price_bps)?;
    let after = if from_state {
        held.sold_public(firm, levels)?
    } else {
        held.transfer(firm, levels)?
    };
    let efficiency = (firms.input_bps.as_slice(), site.outside_cost(kind)?);
    let Some(gain) = stake::gain(plant, (held, &after), firm, efficiency)? else {
        return Ok(None);
    };
    let bad = share(gain, deals.bad_demand_bps)?;
    let (normal, worst) = firms.limits(deals, firm);
    let limits = (
        stake::payback(price, gain, 0, normal),
        stake::payback(price, bad, 0, worst),
    );
    let (Some(payback), Some(_)) = limits else {
        return Ok(None);
    };
    Ok(Some(Purchase {
        firm,
        region,
        plant: at,
        kind,
        levels,
        total,
        worth,
        price,
        gain,
        payback,
        from_state,
    }))
}

/// Oyunun ilk 12 ayında kâr geçmişi dolmadığı için satın alma yoktur.
fn is_early(month: u32) -> bool {
    usize::try_from(month).is_ok_and(|month| month < PROFIT_MONTHS)
}

/// Bütün firmaların bu ayki geçerli satın alma teklifleri (kasası fiyata yetenler),
/// bölgelerin bütün tesislerinde.
pub(crate) fn offers(
    (firms, owners, selling): (&[Firm], &Owners, &Selling),
    (sites, books): (&[Site; Region::COUNT], &Books),
    rules: Rules,
    (step_bps, month): (u32, u32),
) -> Result<Vec<Purchase>, CompanyError> {
    if is_early(month) {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for (firm, state) in firms.iter().enumerate() {
        for region in 0..Region::COUNT {
            let local = sites[region].local;
            let count = local.facilities().count();
            if count != owners[region].len() || count != books[region].len() {
                return Err(CompanyError::Inconsistent("sahipsiz tesis"));
            }
            let each = local.facilities().zip(&owners[region]).zip(&books[region]);
            for (at, (pair, book)) in each.enumerate() {
                let kind = pair.0.kind;
                let from_state = selling.contains(&(region, at));
                if !is_for_sale(pair.0, pair.1, from_state) {
                    continue;
                }
                let (place, sold) = ((&sites[region], book), (pair.0, pair.1, from_state));
                let offer = offer((firm, region, at, kind), sold, place, rules, step_bps)?;
                let spend = rules.0.spendable(firm, state.fund);
                found.extend(offer.filter(|offer| offer.price <= spend));
            }
        }
    }
    Ok(found)
}

/// Satın alınan seviyeler bağımsız sahiplerden alıcıya geçer.
pub(crate) fn apply(owners: &Owners, bought: &[Purchase]) -> Result<Owners, CompanyError> {
    let stray = bought
        .iter()
        .any(|p| (owners.get(p.region)).is_none_or(|plants| p.plant >= plants.len()));
    if stray {
        return Err(CompanyError::Inconsistent("olmayan tesisten satın alındı"));
    }
    crate::world::try_regions(|region| {
        let r = region.index();
        (owners[r].iter().enumerate())
            .map(
                |(at, held)| match (bought.iter()).find(|p| (p.region, p.plant) == (r, at)) {
                    Some(deal) if deal.from_state => held.sold_public(deal.firm, deal.levels),
                    Some(deal) => held.transfer(deal.firm, deal.levels),
                    None => Ok(held.clone()),
                },
            )
            .collect()
    })
}

/// Bir defterin bağımsız gösterimi: `(firma, seviye)` listesi ve bağımsız seviye.
pub(crate) type Ledger<'a> = (&'a [(usize, u32)], u32);

/// İşlemden önce ve sonra firmaların kazancı, `stake` kullanılmadan:
/// `⌊(P' + E) × k' / L'⌋ − ⌊P × k / L⌋`, `P = ort. kâr − T(önce) + T(sonra)`, `T`
/// tasarruf; `E` kurdurmada yeni seviyelerin karşılanmayan talepten kârı
/// (satın almada 0).
pub(crate) fn rebuilt_gain(
    plant: &Plant,
    ((before, independent_before), (after, independent_after)): (Ledger, Ledger),
    firm: usize,
    (efficiency, outside_cost): (&[u32], u64),
    extra: i128,
) -> Option<i128> {
    let full = i128::from(BPS);
    let saving = |firms: &[(usize, u32)], independent: u32| -> Option<i128> {
        let levels: i128 =
            firms.iter().map(|(_, k)| i128::from(*k)).sum::<i128>() + i128::from(independent);
        let mut weight = i128::from(independent) * full;
        for (f, k) in firms {
            weight += i128::from(*k) * i128::from(*efficiency.get(*f)?);
        }
        let base = i128::from(plant.base_input_bps);
        let blended = (base * weight + levels * full - 1) / (levels * full);
        let unit = |bps: i128| i128::from(outside_cost) * bps / full;
        Some((unit(base) - unit(blended)) * i128::from(plant.company.expected_demand))
    };
    let average = plant
        .company
        .profits
        .iter()
        .map(|p| i128::from(*p))
        .sum::<i128>()
        / 12;
    let now = saving(before, independent_before)?;
    let then = saving(after, independent_after)?;
    let part = |profit: i128, firms: &[(usize, u32)], independent: u32| {
        let total: i128 =
            firms.iter().map(|(_, k)| i128::from(*k)).sum::<i128>() + i128::from(independent);
        let k = firms
            .iter()
            .find(|(f, _)| *f == firm)
            .map_or(0, |(_, k)| i128::from(*k));
        (profit * k).div_euclid(total)
    };
    let gain = part(average - now + then + extra, after, independent_after)
        - part(average, before, independent_before);
    Some(gain)
}

/// Satın almaları karar kodunu kullanmadan yeniden kurar: tesisin bağımsız
/// seviyesi vardı, yapımı ve ödenmiş yapım parası yoktu, ilk 12 ay geçti; seviye
/// sayısı bir büyüme adımı (bağımsız daha azsa o kadar), fiyat, kazanç ve geri
/// ödeme sınırlar içinde, kasa yetiyordu; defterde yalnız satın alınan seviyeler
/// bağımsızdan alıcıya geçti, başka hiçbir defter değişmedi.
pub(crate) fn check(
    (before, after, selling): (&Owners, &Owners, &Selling),
    (sites, books): (&[Site; Region::COUNT], &Books),
    (firms, bought): (&[Firm], &[Purchase]),
    (rules, step_bps): (Rules, u32),
    month: u32,
) -> Result<(), CompanyError> {
    let fair = (bought.is_empty() || !is_early(month))
        && bought.iter().all(|deal| {
            deal.from_state == selling.contains(&(deal.region, deal.plant))
                && is_fair(deal, before, (sites, books), firms, (rules, step_bps))
        });
    let ledgers = (0..Region::COUNT).all(|region| {
        let (was, now) = (&before[region], &after[region]);
        was.len() == now.len()
            && (was.iter().zip(now).enumerate()).all(|(at, (was, now))| {
                match (bought.iter()).find(|d| (d.region, d.plant) == (region, at)) {
                    None => was == now,
                    Some(deal) => is_handed_over(deal, was, now),
                }
            })
    });
    if fair && ledgers {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "seviye satın alma",
        })
    }
}

/// Teklif, eski durumdan bağımsız olarak yeniden hesaplanır.
fn is_fair(
    deal: &Purchase,
    before: &Owners,
    (sites, books): (&[Site; Region::COUNT], &Books),
    firms: &[Firm],
    ((firm_rules, deals, rules), step_bps): (Rules, u32),
) -> bool {
    let (Some(site), Some(books), Some(owners), Some(firm)) = (
        sites.get(deal.region),
        books.get(deal.region),
        before.get(deal.region),
        firms.get(deal.firm),
    ) else {
        return false;
    };
    let (Some(plant), Some(held), Some(book)) = (
        site.local.facility(deal.plant),
        owners.get(deal.plant),
        books.get(deal.plant),
    ) else {
        return false;
    };
    // Tür, tesisin kendi türüdür (bölgedeki yerinden değil).
    let Ok(outside) = site.outside_cost(plant.kind) else {
        return false;
    };
    let c = &plant.company;
    let wide = u128::from;
    let total = held.total();
    let step = (u64::from(total) * u64::from(step_bps) / u64::from(BPS)).max(1);
    let levels = u32::try_from(step)
        .unwrap_or(u32::MAX)
        .min(seller(held, deal.from_state));
    let places = wide(c.capacity) + c.project.map_or(0, |p| wide(p.places));
    let worth = wide(c.cash)
        + wide(c.stock) * wide(book.stock)
        + (plant.materials.iter().zip(&book.materials))
            .map(|(m, value)| wide(m.stock) * wide(*value))
            .sum::<u128>()
        + places * wide(book.place);
    let price = (worth * wide(u64::from(levels)) * wide(u64::from(rules.price_bps)))
        .div_ceil(wide(u64::from(total)) * wide(u64::from(BPS)));
    let firms_before: Vec<(usize, u32)> = held.holders().collect();
    let mut firms_after = firms_before.clone();
    match firms_after.iter_mut().find(|(f, _)| *f == deal.firm) {
        Some(entry) => entry.1 += levels,
        None => firms_after.push((deal.firm, levels)),
    }
    // Kamu seviyeleri bağımsızlar gibi verimsizdir: kazanç hesabında aynı yerdedir.
    let independent = held.base_levels();
    let gain = rebuilt_gain(
        plant,
        (
            (&firms_before, independent),
            (&firms_after, independent.saturating_sub(levels)),
        ),
        deal.firm,
        (&firm_rules.input_bps, outside),
        0,
    );
    let Some(gain) = gain.filter(|g| *g > 0) else {
        return false;
    };
    let bad = gain * i128::from(deals.bad_demand_bps) / i128::from(BPS);
    let months = |gain: i128| wide(deal.price).div_ceil(gain.unsigned_abs().max(1));
    let (normal, worst) = firm_rules.limits(deals, deal.firm);
    deal.kind == plant.kind
        && c.project.is_none()
        && c.grant.is_none()
        && c.public_grant.is_none()
        && !(c.capacity > 0 && c.staff == 0 && c.jobs == 0)
        && levels > 0
        && levels == deal.levels
        && total == deal.total
        && worth == wide(deal.worth)
        && price == wide(deal.price)
        && gain == i128::from(deal.gain)
        && months(gain) == u128::from(deal.payback)
        && months(gain) <= u128::from(normal)
        && bad > 0
        && months(bad) <= u128::from(worst)
        && deal.price <= firm_rules.spendable(deal.firm, firm.fund)
}

/// Yalnız satın alınan seviyeler satıcıdan (bağımsızlar ya da devlet) alıcıya
/// geçti; diğer firmaların ve öbür satıcının seviyesi ve toplam aynı.
fn is_handed_over(deal: &Purchase, was: &Holdings, now: &Holdings) -> bool {
    let sellers = |h: &Holdings| (seller(h, deal.from_state), seller(h, !deal.from_state));
    let ((sold_was, other_was), (sold_now, other_now)) = (sellers(was), sellers(now));
    let others_same = (was.holders().chain(now.holders()))
        .filter(|(firm, _)| *firm != deal.firm)
        .all(|(firm, _)| was.levels_of(firm) == now.levels_of(firm));
    now.is_valid()
        && now.total() == was.total()
        && Some(now.levels_of(deal.firm)) == was.levels_of(deal.firm).checked_add(deal.levels)
        && Some(sold_now) == sold_was.checked_sub(deal.levels)
        && other_now == other_was
        && others_same
}

#[cfg(test)]
mod tests;
