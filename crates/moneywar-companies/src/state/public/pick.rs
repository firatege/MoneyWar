//! Kamu yatırımının yeri: hangi mal, hangi bölge.
//!
//! - **Mal:** ülkede `scarce_months` ay üst üste karşılanmayan yerel talebi
//!   (`world::shortfalls`, bölgeler toplamı) ya da dışarıdan alımı olan mal.
//! - **Yer:** o malın açık, durmamış, girdisi kısılmamış (girdiye ulaşan),
//!   yapımı ve ödenmiş yapım parası olmayan tesisi. Kapalı tesis kurulmaz.
//! - **Bekleme:** bir firmanın aynı adımlık kurdurması eşiği geçiyorsa
//!   (`growth::passes`, kasaya bakmadan) devlet orada beklemiş sayılır.
//! - **Sıra:** en çok işsizi olan bölge, sonra malın ülkedeki açığı (karşılanmayan
//!   + ithal), sonra kura.

use moneywar_society::Region;

use crate::{
    CompanyError, Plant,
    choose::Site,
    company::{Company, Local},
    firm::Owners,
    growth,
    holdings::{Holdings, level_step},
    math::{add, mul},
};

use super::{Book, PublicBuild, Scan, lot};
use crate::state::{budget::MONTHS_PER_YEAR, rules::PublicPlants};

const N: usize = Region::COUNT;

/// Ayın taramasına giren dış sayılar.
pub(crate) struct Signals<'a> {
    /// Mal başına (tür numarasıyla) bu ay dışarıdan alınan birim.
    pub imported: Vec<u64>,
    /// Bölge başına işsiz.
    pub unemployed: [u64; N],
    /// Firma sayısı ve kurdurma kuralları (firma yoksa bekleme de yok).
    pub firms: usize,
    pub building: Option<growth::Rules<'a>>,
    /// Büyüme adımı (`capacity_step_bps`).
    pub step_bps: u32,
}

/// Kamu tesisi sayılan: kamu seviyesi, kamu yapımı ya da ödenmiş kamu parası.
fn is_public(plant: &Plant, held: &Holdings) -> bool {
    held.public_levels() > 0 || is_building(&plant.company)
}

fn is_building(c: &Company) -> bool {
    c.public_grant.is_some() || c.project.is_some_and(|p| p.public)
}

/// Tesis devletin büyütebileceği durumda mı: açık, çalışıyor, girdisine
/// ulaşıyor, yapımı ve ödenmiş parası yok.
fn is_free(c: &Company) -> bool {
    !c.is_closed()
        && !c.is_stopped()
        && c.streaks.limited == 0
        && c.project.is_none()
        && c.grant.is_none()
        && c.public_grant.is_none()
}

/// Mal başına ülkenin açığı: bölgelerin karşılanmayan yerel talebi + ithalat.
fn gaps(
    locals: &[Local; N],
    sites: &[Site; N],
    imported: &[u64],
) -> Result<Vec<u64>, CompanyError> {
    let mut gaps = imported.to_vec();
    for (local, site) in locals.iter().zip(sites) {
        for (at, plant) in local.facilities().enumerate() {
            let k = plant.kind.index();
            if gaps.len() <= k {
                gaps.resize(k + 1, 0);
            }
            gaps[k] = add(gaps[k], site.shortfall(at).units)?;
        }
    }
    Ok(gaps)
}

/// Ayın taraması, firmaların kararlarından sonra: malların sayaçları, devletin
/// beklediği yerler ve sınırlar izin veriyorsa en iyi aday.
pub(crate) fn scan(
    (rules, book): (PublicPlants, &Book),
    (locals, owners): (&[Local; N], &Owners),
    sites: &[Site; N],
    signals: &Signals,
    (seed, month): (u64, u32),
) -> Result<Scan, CompanyError> {
    let gaps = gaps(locals, sites, &signals.imported)?;
    let scarce: Vec<u32> = (gaps.iter().enumerate())
        .map(|(k, gap)| match gap {
            0 => 0,
            _ => book.scarce.get(k).copied().unwrap_or(0).saturating_add(1),
        })
        .collect();
    let mut waits = 0;
    let mut best: Option<(PublicBuild, u64)> = None;
    for (r, (local, ledgers)) in locals.iter().zip(owners).enumerate() {
        for (at, (plant, held)) in local.facilities().zip(ledgers).enumerate() {
            let k = plant.kind.index();
            let is_due = scarce.get(k).is_some_and(|m| *m >= rules.scarce_months);
            if !is_due || !is_free(&plant.company) {
                continue;
            }
            let places = step_places(&plant.company, signals.step_bps)?;
            if waits_for_firms(signals, (r, at), (plant, held), &sites[r], places)? {
                waits += 1;
                continue;
            }
            let build = PublicBuild {
                region: r,
                plant: at,
                kind: plant.kind,
                places,
                cost: mul(places, sites[r].place_value)?,
                unemployed: signals.unemployed[r],
                unmet: gaps.get(k).copied().unwrap_or(0),
            };
            let key = |b: &PublicBuild, l: u64| (b.unemployed, b.unmet, l);
            let draw = lot(seed, month, (r, at));
            if best.is_none_or(|(b, l)| key(&build, draw) > key(&b, l)) {
                best = Some((build, draw));
            }
        }
    }
    let is_open = is_allowed(rules, book, (locals, owners), month);
    Ok(Scan {
        scarce,
        waits,
        candidate: best.filter(|_| is_open).map(|(b, _)| b),
    })
}

/// Bir büyüme adımının iş yerleri: `level_step(L) × seviye boyu`.
fn step_places(c: &Company, step_bps: u32) -> Result<u64, CompanyError> {
    mul(level_step(c.levels()?, step_bps)?, c.level_places)
}

/// Bir firmanın aynı kurdurması eşiği geçiyor mu? Firma kuralı yoksa hayır.
fn waits_for_firms(
    signals: &Signals,
    (region, at): (usize, usize),
    pair: (&Plant, &Holdings),
    site: &Site,
    places: u64,
) -> Result<bool, CompanyError> {
    match signals.building {
        Some(rules) => growth::passes((signals.firms, region, at), pair, site, places, rules),
        None => Ok(false),
    }
}

/// Sınırlar: ilk yıl geçti (§2.3: ilk 12 ay devlet harcamaz); aynı anda en çok
/// `max` kamu tesisi ve bir kamu yapımı; son yatırımdan en az `every_months` ay
/// geçti.
fn is_allowed(
    rules: PublicPlants,
    book: &Book,
    (locals, owners): (&[Local; N], &Owners),
    month: u32,
) -> bool {
    let plants = (locals.iter().zip(owners)).flat_map(|(l, o)| l.facilities().zip(o));
    let held = plants.clone().filter(|(p, h)| is_public(p, h)).count();
    let building = plants.clone().any(|(p, _)| is_building(&p.company));
    let is_due = (book.last_build).is_none_or(|m| month.saturating_sub(m) >= rules.every_months);
    let is_first_year = month <= MONTHS_PER_YEAR;
    is_due && !is_first_year && !building && u32::try_from(held).is_ok_and(|n| n < rules.max)
}
