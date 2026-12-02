//! Kapanan tesisin satılık iş yerleri.
//!
//! Tesis kapandığı ay, iş yerleri bölgede `sale_months` ay satılık kalır. Bölgeye
//! giren firma, girişi tam fiyatla da kârlı bulursa bu yerleri hurda fiyatına
//! devralabilir (`entry`). Bir bölgede en çok bir satılık havuz vardır:
//!
//! - Bölgede bir tesis kapanırsa eski havuz silinir, yerine yenisi açılır (en
//!   yeni kapanış geçerlidir).
//! - Aynı ay iki tesis kapanırsa hangisinin satılacağı sırasız seçilemez; eski
//!   havuz da silinir, satılık yer kalmaz.
//! - Devralınan yerler havuzdan düşer; süre bitince satılmayanlar yok olur.
//!
//! `sale_months` sıfırsa hiçbir yer satılık olmaz.

use serde::Serialize;

use crate::{CompanyError, Entry, exit::Closed, math::add};

/// Bir bölgedeki satılık iş yerleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Vacancy {
    /// Bölgenin sırası (`Region::index`).
    pub region: usize,
    /// Satılık iş yerleri.
    pub capacity: u64,
    /// Kapanan tesisin sahibi olan firma; `None`, bağımsız sahip.
    pub seller: Option<usize>,
    /// Bu ay dahil kaç ay daha satılık.
    pub months_left: u32,
}

/// Bölgenin bu ayki satılık yerleri.
pub(crate) fn in_region(pools: &[Vacancy], region: usize) -> Option<Vacancy> {
    pools.iter().copied().find(|pool| pool.region == region)
}

/// Bu ayın havuzları: geçen aydan kalanlar bir ay eskir, sonra bu ayın
/// kapanışları bölgelerinin havuzunu değiştirir.
pub(crate) fn after_closures(old: &[Vacancy], closed: &[Closed], months: u32) -> Vec<Vacancy> {
    if months == 0 {
        return Vec::new();
    }
    let has_closed = |region: usize| closed.iter().any(|c| c.region == region);
    let kept = (old.iter())
        .filter(|pool| pool.months_left > 1 && !has_closed(pool.region))
        .map(|pool| Vacancy {
            months_left: pool.months_left - 1,
            ..*pool
        });
    let fresh = closed.iter().filter_map(|gone| {
        let mut same = closed.iter().filter(|c| c.region == gone.region);
        match (same.next(), same.next()) {
            (Some(_), None) => Some(Vacancy {
                region: gone.region,
                capacity: gone.state.company.capacity,
                seller: gone.firm,
                months_left: months,
            }),
            _ => None,
        }
    });
    kept.chain(fresh).filter(|pool| pool.capacity > 0).collect()
}

/// Girişlerin devraldığı yerler havuzdan düşer; boşalan havuz silinir.
///
/// # Errors
///
/// Havuzda olmayan yer devralındıysa hata döner.
pub(crate) fn after_entries(
    pools: &[Vacancy],
    started: &[Entry],
) -> Result<Vec<Vacancy>, CompanyError> {
    let stray =
        (started.iter()).any(|entry| entry.reused > 0 && in_region(pools, entry.region).is_none());
    if stray {
        return Err(CompanyError::Inconsistent("satılık olmayan yer devralındı"));
    }
    let mut left = Vec::with_capacity(pools.len());
    for pool in pools {
        let reused = (started.iter())
            .filter(|entry| entry.region == pool.region)
            .try_fold(0, |sum, entry| add(sum, entry.reused))?;
        let capacity = (pool.capacity.checked_sub(reused))
            .ok_or(CompanyError::Inconsistent("havuzdan fazla yer devralındı"))?;
        if capacity > 0 {
            left.push(Vacancy { capacity, ..*pool });
        }
    }
    Ok(left)
}

#[cfg(test)]
mod tests;
