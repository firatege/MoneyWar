//! Yaş sırası (`docs/firm-moves-plan.md` §4.3). Tesisin seviyeleri girişimden
//! önce kurulanlar (eski; bugünkü kurallar) ve girişim kohortlarıdır. İşler
//! önce eski seviyeleri, sonra kohortları eskiden yeniye doldurur; boş kalan en
//! yeni kohortlardır. Kâr payı yalnız çalışan seviyelere (`working`), zarar
//! payı bütün seviyelere bölünür. Tesis seviye kaldırınca önce en yeni
//! kohortlar gider (`relabel`): kaldırılan seviye sahibinin varlığıdır, borç
//! kalır.
//!
//! Defter (`Holdings`) kohortu bilmez; kohortlar girişim kitabındadır ve her
//! kohortun seviyeleri sahibinin defterdeki seviyelerinin içindedir.

use crate::{CompanyError, Holdings};

use super::Cohort;

/// Çalışan seviye: `W = min(L, ⌈iş ÷ seviye_yeri⌉)`.
pub(crate) fn working_levels(total: u32, jobs: u64, level_places: u64) -> u32 {
    let full = jobs.div_ceil(level_places.max(1));
    u32::try_from(full).map_or(total, |w| w.min(total))
}

/// Kohortlardan en yeniden `n` seviye düşülür: kalan kohortlar (eskiden yeniye)
/// ve firma başına düşülen seviye.
pub(crate) fn trim(cohorts: &[Cohort], n: u32) -> (Vec<Cohort>, Vec<(usize, u32)>) {
    let mut rest = n;
    let mut kept = Vec::with_capacity(cohorts.len());
    let mut lost: Vec<(usize, u32)> = Vec::new();
    for cohort in cohorts.iter().rev() {
        let take = cohort.levels.min(rest);
        rest -= take;
        if take > 0 {
            match lost.iter_mut().find(|(f, _)| *f == cohort.firm) {
                Some(entry) => entry.1 += take,
                None => lost.push((cohort.firm, take)),
            }
        }
        if cohort.levels > take {
            kept.push(Cohort {
                levels: cohort.levels - take,
                ..*cohort
            });
        }
    }
    kept.reverse();
    lost.sort_unstable();
    (kept, lost)
}

/// Defterden firmaların `lost` seviyeleri düşülür (toplam da); bağımsız ve kamu
/// seviyeleri aynı kalır.
pub(crate) fn without(held: &Holdings, lost: &[(usize, u32)]) -> Result<Holdings, CompanyError> {
    let gone: u32 = lost.iter().map(|(_, k)| *k).sum();
    let total = (held.total().checked_sub(gone)).ok_or(CompanyError::Inconsistent("yaş sırası"))?;
    if total == 0 {
        return Ok(Holdings::closed());
    }
    let start = Holdings::independent(total)?;
    let firms = (held.holders()).map(|(f, k)| {
        let minus = lost.iter().find(|(g, _)| *g == f).map_or(0, |(_, m)| *m);
        k.checked_sub(minus).map(|k| (f, k))
    });
    let mut next = if held.public_levels() > 0 {
        start.nationalized(held.public_levels())
    } else {
        Some(start)
    }
    .ok_or(CompanyError::Inconsistent("yaş sırası: kamu"))?;
    for pair in firms {
        let (f, k) = pair.ok_or(CompanyError::Inconsistent(
            "yaş sırası: kohort sahibinden büyük",
        ))?;
        if k > 0 {
            next = next.transfer(f, k)?;
        }
    }
    if next.independent_levels() != held.independent_levels() {
        return Err(CompanyError::Inconsistent("yaş sırası: bağımsız"));
    }
    Ok(next)
}

/// Kâr payının bölündüğü defter: boş kalan en yeni kohort seviyeleri düşülmüş
/// defter. Hiç çalışan seviye yoksa (kapanış ya da durma) bütün defter.
pub(crate) fn working(
    held: &Holdings,
    cohorts: &[Cohort],
    working: u32,
) -> Result<Holdings, CompanyError> {
    let idle = held.total().saturating_sub(working);
    if working == 0 || idle == 0 || cohorts.is_empty() {
        return Ok(held.clone());
    }
    let (_, lost) = trim(cohorts, idle);
    without(held, &lost)
}

/// Tesisin bu ay kaldırdığı `closed` seviye, önce en yeni kohortlardan:
/// `legacy`, bugünkü kaldırma sırasının sonucudur (önce bağımsızlar, sonra en
/// çok seviyeli sahip). Kohortların hepsi gitse de kalan kaldırma bugünkü sırayla
/// yapılabiliyorsa yeni defter; yapılamıyorsa (eşit sahipler) bugünkü defter.
pub(crate) fn relabel(
    was: &Holdings,
    legacy: &Holdings,
    cohorts: &[Cohort],
    closed: u32,
) -> Result<Holdings, CompanyError> {
    let in_cohorts: u32 = cohorts.iter().map(|c| c.levels).sum();
    if closed == 0 || in_cohorts == 0 {
        return Ok(legacy.clone());
    }
    let (_, lost) = trim(cohorts, closed);
    let first = without(was, &lost)?;
    let from_cohorts = closed.min(in_cohorts);
    let rest = closed - from_cohorts;
    let (next, removed) = first.shrunk(rest)?;
    if removed != rest || next.total() != legacy.total() {
        return Ok(legacy.clone());
    }
    Ok(next)
}

/// `relabel`'in hesabı, onu kullanmadan: toplam bugünkü kaldırmayla aynı,
/// defter geçerli; yeni defter bugünkünden farklıysa kohort sahipleri en yeni
/// kohortlardan kaldırılan kadar (ya da daha çok) seviye kaybetmiştir ve hiçbir
/// sahip seviye kazanmamıştır.
pub(crate) fn is_relabel_right(
    was: &Holdings,
    (legacy, next): (&Holdings, &Holdings),
    cohorts: &[Cohort],
    closed: u32,
) -> bool {
    if next == legacy {
        return true;
    }
    let mut owed: Vec<(usize, u32)> = Vec::new();
    let mut rest = closed;
    for c in cohorts.iter().rev() {
        let take = c.levels.min(rest);
        rest -= take;
        match owed.iter_mut().find(|(f, _)| *f == c.firm) {
            Some(e) => e.1 += take,
            None => owed.push((c.firm, take)),
        }
    }
    let firms_ok = owed.iter().all(|(f, k)| {
        let before = was.levels_of(*f);
        next.levels_of(*f) + k <= before
    });
    let none_gain = (next.holders()).all(|(f, k)| k <= was.levels_of(f))
        && next.public_levels() <= was.public_levels()
        && next.independent_levels() <= was.independent_levels();
    next.is_valid() && next.total() == legacy.total() && firms_ok && none_gain
}

/// Kohortlar sahiplerinin defterdeki seviyelerine sığdırılır (açık artırmada
/// el değiştiren ya da başka yolla düşen seviyeler): sığmayan en yeni kohortlar
/// kısalır.
pub(crate) fn fit(cohorts: &[Cohort], held: &Holdings) -> Vec<Cohort> {
    let mut room: Vec<(usize, u32)> = held.holders().collect();
    let mut kept: Vec<Cohort> = Vec::with_capacity(cohorts.len());
    for c in cohorts {
        let slot = room.iter_mut().find(|(f, _)| *f == c.firm);
        let have = slot.as_ref().map_or(0, |(_, k)| *k);
        let take = c.levels.min(have);
        if let Some(entry) = slot {
            entry.1 -= take;
        }
        if take > 0 {
            kept.push(Cohort { levels: take, ..*c });
        }
    }
    kept
}
