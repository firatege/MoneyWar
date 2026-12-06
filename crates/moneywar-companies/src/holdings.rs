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
    Buyer, CompanyError, Kind,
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

/// Bir tesisin sahiplik defteri. Bağımsız seviyeler, devletin (kamu) seviyeleri
/// ve firmaların seviyelerinin toplamı her zaman `total`'dır; sıfır seviyeli
/// firma kaydı tutulmaz. Kamu seviyeleri (`state::public`) firmalardan ayrı bir
/// sayaçtır: devlet firma numarası almaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Holdings {
    total: u32,
    independent: u32,
    /// Firma numarası → seviye.
    firms: BTreeMap<usize, u32>,
    /// Devletin seviyeleri; sıfırken yazılmaz (eski kayıtlar aynı kalır).
    #[serde(skip_serializing_if = "is_zero")]
    public: u32,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
const fn is_zero(value: &u32) -> bool {
    *value == 0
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
            public: 0,
        })
    }

    /// Kapanmış (ya da hiç kurulmamış) tesisin defteri: seviyesi yok.
    #[must_use]
    pub fn closed() -> Self {
        Self {
            total: 0,
            independent: 0,
            firms: BTreeMap::new(),
            public: 0,
        }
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
    /// seviyeler; sonra en çok seviyesi olan sahip (firma ya da devlet) birer
    /// seviye kaybeder, en çok seviyede eşit kalan sahiplerin her biri birer
    /// seviye kaybeder. Eşit kalan sahip sayısı kalan kaldırılacak seviyeden
    /// çoksa o ay hiçbir sahibin seviyesi kaldırılmaz. Sıra ya da numara
    /// kullanılmaz. Son seviye de kaldırılabilir: defter seviyesiz kalır (tesis
    /// kapanır). Yeni defter ve kaldırılan sayı.
    ///
    /// # Errors
    ///
    /// Sayı sınırı aşılırsa.
    pub(crate) fn shrunk(&self, n: u32) -> Result<(Self, u32), CompanyError> {
        let from_independent = self.independent.min(n);
        let mut firms = self.firms.clone();
        let mut public = self.public;
        let mut rest = n - from_independent;
        while rest > 0 {
            let Some(most) = firms.values().copied().chain([public]).max() else {
                break;
            };
            if most == 0 {
                break;
            }
            let tied: Vec<usize> = (firms.iter())
                .filter(|(_, levels)| **levels == most)
                .map(|(firm, _)| *firm)
                .collect();
            let state = u32::from(public == most);
            let count = u32::try_from(tied.len())
                .map_err(|_| CompanyError::Overflow)?
                .checked_add(state)
                .ok_or(CompanyError::Overflow)?;
            if count > rest {
                break;
            }
            for firm in tied {
                match most {
                    1 => firms.remove(&firm),
                    _ => firms.insert(firm, most - 1),
                };
            }
            public -= state;
            rest -= count;
        }
        let removed = n - rest;
        let next = Self {
            total: self.total - removed,
            independent: self.independent - from_independent,
            firms,
            public,
        };
        Ok((next, removed))
    }

    /// Tesisin dış girdi bedeli, seviye ağırlıklı firma verimiyle (yukarı):
    /// `⌈base × ((bağımsız + kamu) × 10.000 + Σ k_f × verim_f) / (L × 10.000)⌉`.
    /// Kamu seviyeleri bağımsızlar gibi verimsizdir (ayrıcalık yok). Bütün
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
        if self.total == 0 {
            return Ok(base);
        }
        let weight = u128::from(self.base_levels()) * full + firms;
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

    /// Devletin (kamu) seviyeleri.
    pub fn public_levels(&self) -> u32 {
        self.public
    }

    /// Verimi tesisin kendi bedeli olan seviyeler: bağımsız ve kamu.
    pub(crate) fn base_levels(&self) -> u32 {
        self.independent.saturating_add(self.public)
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
            ..self.clone()
        })
    }

    /// `k` yeni kamu seviyesi eklenir (devletin parasıyla biten yapım).
    ///
    /// # Errors
    ///
    /// Sayı sınırı aşılırsa.
    pub(crate) fn grown_public(&self, k: u32) -> Result<Self, CompanyError> {
        Ok(Self {
            total: self.total.checked_add(k).ok_or(CompanyError::Overflow)?,
            public: self.public.checked_add(k).ok_or(CompanyError::Overflow)?,
            ..self.clone()
        })
    }

    /// `k` kamu seviyesi firma `firm`'e satılır (özelleştirme).
    ///
    /// # Errors
    ///
    /// `k` sıfırsa ya da kamu seviyelerinden çoksa.
    pub(crate) fn sold_public(&self, firm: usize, k: u32) -> Result<Self, CompanyError> {
        if k == 0 || k > self.public {
            return Err(CompanyError::Inconsistent("kamu seviyesi yetmiyor"));
        }
        let levels = (self.levels_of(firm).checked_add(k)).ok_or(CompanyError::Overflow)?;
        let mut firms = self.firms.clone();
        firms.insert(firm, levels);
        Ok(Self {
            public: self.public - k,
            firms,
            ..self.clone()
        })
    }

    /// Batan firma `from`'un `k` seviyesi açık artırmada alana geçer: başka bir
    /// firmaya, devlete (kamu seviyesi) ya da bağımsızlara. Toplam değişmez.
    ///
    /// # Errors
    ///
    /// `k` sıfırsa, `from`'un seviyesinden çoksa ya da alan `from`'un kendisiyse.
    pub(crate) fn handed(&self, from: usize, to: Buyer, k: u32) -> Result<Self, CompanyError> {
        let held = self.levels_of(from);
        if k == 0 || k > held || to == Buyer::Firm(from) {
            return Err(CompanyError::Inconsistent("satılan seviye yok"));
        }
        let mut firms = self.firms.clone();
        match held - k {
            0 => firms.remove(&from),
            left => firms.insert(from, left),
        };
        let (mut independent, mut public) = (self.independent, self.public);
        let grow = |n: u32| n.checked_add(k).ok_or(CompanyError::Overflow);
        match to {
            Buyer::Firm(firm) => {
                let levels = grow(self.levels_of(firm))?;
                firms.insert(firm, levels);
            }
            Buyer::State => public = grow(public)?,
            Buyer::Independent => independent = grow(independent)?,
        }
        Ok(Self {
            total: self.total,
            independent,
            firms,
            public,
        })
    }

    /// `k` bağımsız seviye devlete geçer (yalnız denetimin yeniden kuruluşu
    /// için: oyunda devlet seviye satın almaz).
    pub(crate) fn nationalized(&self, k: u32) -> Option<Self> {
        Some(Self {
            independent: self.independent.checked_sub(k)?,
            public: self.public.checked_add(k)?,
            ..self.clone()
        })
    }

    /// Defter tutarlı mı: parçalar toplamı tutar, sıfır kayıt yok. Seviyesiz
    /// defter (kapalı tesis) geçerlidir; onda kimsenin seviyesi yoktur.
    pub fn is_valid(&self) -> bool {
        let firms: Option<u32> = (self.firms.values()).try_fold(0u32, |sum, l| sum.checked_add(*l));
        self.firms.values().all(|levels| *levels > 0)
            && firms.and_then(|f| f.checked_add(self.base_levels())) == Some(self.total)
    }
}

/// Bir tutarın sahipler arasında seviyeye göre bölünmesi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Split {
    /// Firma → `⌊tutar × k_f / L⌋` (firma numarasıyla sıralı; sıra karar için
    /// kullanılmaz).
    pub firms: Vec<(usize, u64)>,
    /// Devlete (hazineye) giden: `⌊tutar × kamu / L⌋`.
    pub public: u64,
    /// Bağımsız sahiplere giden: firmaların paylarından kalanın tamamı.
    pub independent: u64,
    /// Bütün seviyeler firmalardayken dağıtılamayan kalan: tesiste kalır.
    pub unpaid: u64,
}

impl Holdings {
    /// Firma `firm`'nin `amount`'taki payı: `⌊amount × k_f / L⌋` (u128'de);
    /// seviyesiz defterde sıfır.
    ///
    /// # Errors
    ///
    /// Sonuç sınırı aşarsa (aşamaz: pay tutardan büyük değildir).
    pub(crate) fn share_of(&self, firm: usize, amount: u64) -> Result<u64, CompanyError> {
        let levels = u128::from(self.levels_of(firm));
        let part = (u128::from(amount) * levels)
            .checked_div(u128::from(self.total))
            .unwrap_or(0);
        u64::try_from(part).map_err(|_| CompanyError::Overflow)
    }

    /// `amount`'u seviyelere göre böler. Kural hiçbir sıraya ya da kimliğe bakmaz:
    /// her firma ve devlet kendi tabanını alır, kalan bağımsız sahiplere gider;
    /// bağımsız seviye yoksa kalan tesiste kalır.
    ///
    /// # Errors
    ///
    /// Sayı sınırı aşılırsa.
    pub(crate) fn split(&self, amount: u64) -> Result<Split, CompanyError> {
        let firms = (self.holders())
            .map(|(firm, _)| Ok((firm, self.share_of(firm, amount)?)))
            .collect::<Result<Vec<_>, CompanyError>>()?;
        let public = self.public_share(amount)?;
        let paid = (firms.iter()).try_fold(public, |sum, (_, part)| add(sum, *part))?;
        let rest =
            (amount.checked_sub(paid)).ok_or(CompanyError::Inconsistent("pay tutardan büyük"))?;
        let (independent, unpaid) = match self.independent {
            0 => (0, rest),
            _ => (rest, 0),
        };
        Ok(Split {
            firms,
            public,
            independent,
            unpaid,
        })
    }

    /// Devletin `amount`'taki payı: `⌊amount × kamu / L⌋`; seviyesiz defterde
    /// sıfır.
    ///
    /// # Errors
    ///
    /// Sonuç sınırı aşarsa (aşamaz).
    pub(crate) fn public_share(&self, amount: u64) -> Result<u64, CompanyError> {
        let part = (u128::from(amount) * u128::from(self.public))
            .checked_div(u128::from(self.total))
            .unwrap_or(0);
        u64::try_from(part).map_err(|_| CompanyError::Overflow)
    }
}

/// Firma bu bölgedeki `kind` türünden bir tesiste seviye tutuyor mu? `ledgers`,
/// bölgenin tesis sırasıyla defterleri; `kinds`, aynı sırayla tesislerin türleridir.
pub(crate) fn holds_kind(ledgers: &[Holdings], kinds: &[Kind], kind: Kind, firm: usize) -> bool {
    (ledgers.iter().zip(kinds)).any(|(holdings, at)| *at == kind && holdings.holds(firm))
}

#[cfg(test)]
mod tests;
