//! Tesisin (gıda ya da ham madde) sahiplik defteri: kaç seviyesi bağımsızdır, her
//! firma kaç seviye tutar.
//!
//! Kurallar koddan önce `docs/company-rivals-plan.md` dosyasına ("Seviyeli tek
//! tesis") yazıldı. Tesisin kapasitesi her zaman `seviye × seviye_yeri`'dir;
//! defterin toplamı tesisin seviye sayısıdır ve büyüme ile küçülmeyi izler.
//! Firmalar bağımsız seviye satın alır ya da parasını ödeyerek seviye kurdurur;
//! tesisin kendi kasasıyla kurduğu seviyeler bağımsızdır.
//! Değer değişmez; her işlem yeni bir değer döndürür.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::{
    CompanyError, Kind,
    math::{BPS, add, mul, step_size},
};

/// Bir seviyenin iş yeri: tesisin başlangıç kapasitesinin `level_bps`'i, en
/// yakın tam sayıya (yarım yukarı), en az bir. Tesis başına bir kez hesaplanır.
pub(crate) fn level_places(capacity: u64, level_bps: u32) -> Result<u64, CompanyError> {
    let scaled = add(mul(capacity, u64::from(level_bps))?, u64::from(BPS / 2))?;
    Ok((scaled / u64::from(BPS)).max(1))
}

/// Kapasiteye en yakın tam seviye sayısı (yarım yukarı), en az bir.
pub(crate) fn whole_levels(capacity: u64, places: u64) -> Result<u64, CompanyError> {
    match places {
        0 => Err(CompanyError::Inconsistent("seviyesi iş yerisiz")),
        _ => Ok((add(capacity, places / 2)? / places).max(1)),
    }
}

/// Başlangıç kapasitesinden seviye boyu ve tam seviyeye yuvarlanmış kapasite.
pub(crate) fn levelled(capacity: u64, level_bps: u32) -> Result<(u64, u64), CompanyError> {
    let places = level_places(capacity, level_bps)?;
    Ok((places, mul(whole_levels(capacity, places)?, places)?))
}

/// Büyüme ve küçülme adımı, seviye olarak: `max(1, ⌊L × step_bps / 10.000⌋)`.
pub(crate) fn level_step(levels: u64, step_bps: u32) -> Result<u64, CompanyError> {
    step_size(levels, step_bps)
}

/// Bir tesisin sahiplik defteri. Bağımsız seviyeler ile firmaların seviyelerinin
/// toplamı her zaman `total`'dır; sıfır seviyeli firma kaydı tutulmaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Holdings {
    total: u32,
    independent: u32,
    /// Firma numarası → seviye.
    firms: BTreeMap<usize, u32>,
}

impl Holdings {
    /// Bütün seviyeleri bağımsız sahipte olan tesis.
    ///
    /// # Errors
    ///
    /// Seviye sayısı sıfırsa.
    pub fn independent(levels: u32) -> Result<Self, CompanyError> {
        if levels == 0 {
            return Err(CompanyError::Inconsistent("seviyesiz tesis"));
        }
        Ok(Self {
            total: levels,
            independent: levels,
            firms: BTreeMap::new(),
        })
    }

    /// `k` yeni seviye eklenir: ödeyen firma `payer`'ın, yoksa bağımsızdır.
    ///
    /// # Errors
    ///
    /// Sayı sınırı aşılırsa.
    pub(crate) fn grown(&self, payer: Option<usize>, k: u32) -> Result<Self, CompanyError> {
        if k == 0 {
            return Ok(self.clone());
        }
        let total = self.total.checked_add(k).ok_or(CompanyError::Overflow)?;
        let wider = Self {
            total,
            independent: self
                .independent
                .checked_add(k)
                .ok_or(CompanyError::Overflow)?,
            ..self.clone()
        };
        match payer {
            None => Ok(wider),
            Some(firm) => wider.transfer(firm, k),
        }
    }

    /// En çok `n` seviye kaldırılır (karar 4, çözülen soru 2): önce bağımsız
    /// seviyeler; sonra en çok seviyesi olan firma birer seviye kaybeder, en çok
    /// seviyede eşit kalan firmaların her biri birer seviye kaybeder. Eşit kalan
    /// firma sayısı kalan kaldırılacak seviyeden çoksa o ay hiçbir firma seviyesi
    /// kaldırılmaz. Sıra ya da numara kullanılmaz. Yeni defter ve kaldırılan sayı.
    ///
    /// # Errors
    ///
    /// Tesis seviyesiz kalacaksa.
    pub(crate) fn shrunk(&self, n: u32) -> Result<(Self, u32), CompanyError> {
        let from_independent = self.independent.min(n);
        let mut firms = self.firms.clone();
        let mut rest = n - from_independent;
        while rest > 0 {
            let Some(most) = firms.values().copied().max() else {
                break;
            };
            let tied: Vec<usize> = (firms.iter())
                .filter(|(_, levels)| **levels == most)
                .map(|(firm, _)| *firm)
                .collect();
            let count = u32::try_from(tied.len()).map_err(|_| CompanyError::Overflow)?;
            if count > rest {
                break;
            }
            for firm in tied {
                match most {
                    1 => firms.remove(&firm),
                    _ => firms.insert(firm, most - 1),
                };
            }
            rest -= count;
        }
        let removed = n - rest;
        if removed >= self.total {
            return Err(CompanyError::Inconsistent("tesis seviyesiz kalırdı"));
        }
        let next = Self {
            total: self.total - removed,
            independent: self.independent - from_independent,
            firms,
        };
        Ok((next, removed))
    }

    /// Tesisin dış girdi bedeli, seviye ağırlıklı firma verimiyle (yukarı):
    /// `⌈base × (bağımsız × 10.000 + Σ k_f × verim_f) / (L × 10.000)⌉`. Bütün
    /// seviyeler bağımsızken `base`'dir.
    ///
    /// # Errors
    ///
    /// Verimi olmayan bir firma seviye tutuyorsa ya da sayı sınırı aşılırsa.
    pub(crate) fn blended_bps(&self, base: u32, efficiency: &[u32]) -> Result<u32, CompanyError> {
        let firms = (self.holders())
            .map(|(firm, k)| {
                let e = (efficiency.get(firm).copied())
                    .ok_or(CompanyError::Inconsistent("verimi olmayan firma"))?;
                Ok(u128::from(k) * u128::from(e))
            })
            .sum::<Result<u128, CompanyError>>()?;
        let full = u128::from(BPS);
        let weight = u128::from(self.independent) * full + firms;
        let scaled = (u128::from(base) * weight).div_ceil(u128::from(self.total) * full);
        u32::try_from(scaled).map_err(|_| CompanyError::Overflow)
    }

    /// Bütün seviyeler.
    pub fn total(&self) -> u32 {
        self.total
    }

    /// Bağımsız sahipteki seviyeler.
    pub fn independent_levels(&self) -> u32 {
        self.independent
    }

    /// Firma `firm`'nin seviyeleri; yoksa sıfır.
    pub fn levels_of(&self, firm: usize) -> u32 {
        self.firms.get(&firm).copied().unwrap_or(0)
    }

    /// Seviyesi olan firmalar ve seviyeleri (firma numarasıyla sıralı; sıra bir
    /// karar için kullanılmaz).
    pub fn holders(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.firms.iter().map(|(firm, levels)| (*firm, *levels))
    }

    /// Firma `firm` bu tesiste seviye tutuyor mu?
    pub fn holds(&self, firm: usize) -> bool {
        self.levels_of(firm) > 0
    }

    /// Bütün seviyeler bağımsız mı?
    pub fn is_independent(&self) -> bool {
        self.firms.is_empty()
    }

    /// `k` bağımsız seviye firma `firm`'e geçer.
    ///
    /// # Errors
    ///
    /// `k` sıfırsa ya da bağımsız seviyelerden çoksa.
    pub fn transfer(&self, firm: usize, k: u32) -> Result<Self, CompanyError> {
        if k == 0 || k > self.independent {
            return Err(CompanyError::Inconsistent("bağımsız seviye yetmiyor"));
        }
        let levels = (self.levels_of(firm).checked_add(k)).ok_or(CompanyError::Overflow)?;
        let mut firms = self.firms.clone();
        firms.insert(firm, levels);
        Ok(Self {
            total: self.total,
            independent: self.independent - k,
            firms,
        })
    }

    /// Firma `firm`'nin bütün seviyeleri bağımsız sahibe döner.
    ///
    /// # Errors
    ///
    /// Firmanın bu tesiste seviyesi yoksa.
    pub fn release(&self, firm: usize) -> Result<Self, CompanyError> {
        let levels = self.levels_of(firm);
        if levels == 0 {
            return Err(CompanyError::Inconsistent("seviyesi olmayan firma"));
        }
        let firms = (self.holders())
            .filter(|(other, _)| *other != firm)
            .collect();
        Ok(Self {
            total: self.total,
            independent: self.independent + levels,
            firms,
        })
    }

    /// Bütün firmaların seviyeleri bağımsız sahibe döner (dış parayla devir).
    #[must_use]
    pub fn release_all(&self) -> Self {
        Self {
            total: self.total,
            independent: self.total,
            firms: BTreeMap::new(),
        }
    }

    /// Defter tutarlı mı: seviyesi var, parçalar toplamı tutar, sıfır kayıt yok.
    pub fn is_valid(&self) -> bool {
        let firms: Option<u32> = (self.firms.values()).try_fold(0u32, |sum, l| sum.checked_add(*l));
        self.total > 0
            && self.firms.values().all(|levels| *levels > 0)
            && firms.and_then(|f| f.checked_add(self.independent)) == Some(self.total)
    }
}

/// Bir tutarın sahipler arasında seviyeye göre bölünmesi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Split {
    /// Firma → `⌊tutar × k_f / L⌋` (firma numarasıyla sıralı; sıra karar için
    /// kullanılmaz).
    pub firms: Vec<(usize, u64)>,
    /// Bağımsız sahiplere giden: firmaların paylarından kalanın tamamı.
    pub independent: u64,
    /// Bütün seviyeler firmalardayken dağıtılamayan kalan: tesiste kalır.
    pub unpaid: u64,
}

impl Holdings {
    /// Firma `firm`'nin `amount`'taki payı: `⌊amount × k_f / L⌋` (u128'de).
    ///
    /// # Errors
    ///
    /// Sonuç sınırı aşarsa (aşamaz: pay tutardan büyük değildir).
    pub(crate) fn share_of(&self, firm: usize, amount: u64) -> Result<u64, CompanyError> {
        let part = u128::from(amount) * u128::from(self.levels_of(firm)) / u128::from(self.total);
        u64::try_from(part).map_err(|_| CompanyError::Overflow)
    }

    /// `amount`'u seviyelere göre böler. Kural hiçbir sıraya ya da kimliğe bakmaz:
    /// her firma kendi tabanını alır, kalan bağımsız sahiplere gider; bağımsız
    /// seviye yoksa kalan tesiste kalır.
    ///
    /// # Errors
    ///
    /// Sayı sınırı aşılırsa.
    pub(crate) fn split(&self, amount: u64) -> Result<Split, CompanyError> {
        let firms = (self.holders())
            .map(|(firm, _)| Ok((firm, self.share_of(firm, amount)?)))
            .collect::<Result<Vec<_>, CompanyError>>()?;
        let paid = (firms.iter()).try_fold(0, |sum, (_, part)| add(sum, *part))?;
        let rest =
            (amount.checked_sub(paid)).ok_or(CompanyError::Inconsistent("pay tutardan büyük"))?;
        let (independent, unpaid) = match self.independent {
            0 => (0, rest),
            _ => (rest, 0),
        };
        Ok(Split {
            firms,
            independent,
            unpaid,
        })
    }
}

/// Firma bu bölgedeki `kind` türünden bir tesiste seviye tutuyor mu? `ledgers`,
/// bölgenin tesis sırasıyla defterleri; `kinds`, aynı sırayla tesislerin türleridir.
pub(crate) fn holds_kind(ledgers: &[Holdings], kinds: &[Kind], kind: Kind, firm: usize) -> bool {
    (ledgers.iter().zip(kinds)).any(|(holdings, at)| *at == kind && holdings.holds(firm))
}

#[cfg(test)]
mod tests;
