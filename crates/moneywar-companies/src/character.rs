//! Firma karakterleri (`firms.characters`): her firmanın kendi geri ödeme
//! sınırları, yatırıma dokunmadığı yedeği ve seçimde neye baktığı. Kurallar
//! koddan önce `docs/company-rivals-plan.md` ("Firma karakterleri") dosyasına
//! yazıldı. Anahtar yokken her firma bugünkü ortak kuralla (`deals`) çalışır ve
//! oyun bit bit aynıdır.
//!
//! - **Sınırlar:** firmanın satın alma, kurdurma, yeniden kuruluş ve açık
//!   artırma teklifleri `deals` yerine karakterin iki geri ödeme sınırıyla
//!   sınanır (kötü durum oranı `deals.bad_demand_bps` ortaktır).
//! - **Yedek:** başlangıç kasasının `reserve_bps` payı isteğe bağlı işlere
//!   (satın alma, kurdurma, yeniden kuruluş, açık artırma) harcanmaz; zarar
//!   payı ve sermaye çağrısı gibi yükümlülükler yedekten de ödenir.
//! - **Seçim:** firma kendi teklifleri arasında önce tercih ettiği işlere
//!   (`prefer`: iş türü, tesis türleri, bölgeler; hepsi birden tutmalı), sonra
//!   amacına bakar: `payback` en kısa geri ödeme (bugünkü kural), `gain` en
//!   büyük aylık kazanç. Bir tesiste firmalar yarışınca kazanan bugünkü kuralla
//!   (en kısa geri ödeme) seçilir; karakter yalnız firmanın ne istediğini
//!   değiştirir.

use serde::Deserialize;

use crate::{
    CompanyError, CompanyRules, FirmRules, Kind, choose::DealRules, math::BPS, rules::REGION_KEYS,
};

/// En uzun geri ödeme sınırı (ay); ortak `deals` sınırıyla aynı.
const MAX_PAYBACK: u32 = 240;

/// Bir firmanın karakteri.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterRules {
    /// Sayfalarda görünen ad.
    pub name: String,
    /// Geri ödeme sınırları (kurdurmada yapım ayları dahil): normalde ve kötü
    /// durumda.
    pub payback_months: u32,
    pub bad_payback_months: u32,
    /// İsteğe bağlı işlere harcanmayan yedek, başlangıç kasasının payı.
    pub reserve_bps: u32,
    pub goal: Goal,
    #[serde(default)]
    pub prefer: Prefer,
    /// Kredide karşılaması (`credit`); yoksa kredi kuralınınki.
    #[serde(default)]
    pub coverage_bps: Option<u32>,
}

/// Firmanın kendi teklifleri arasında neye baktığı.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// En kısa geri ödeme (bugünkü kural).
    #[default]
    Payback,
    /// En büyük aylık kazanç.
    Gain,
}

/// İşin türü: seviye kurdurma (yeniden kuruluş dahil) ya da satın alma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DealKind {
    Build,
    Buy,
}

/// Tercih edilen işler; boş alan her işi tutar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prefer {
    #[serde(default)]
    pub deal: Option<DealKind>,
    /// Tesis türlerinin kimlikleri (ör. `"orchard"`).
    #[serde(default)]
    pub facilities: Vec<String>,
    /// Bölge anahtarları (ör. `"marmara"`).
    #[serde(default)]
    pub regions: Vec<String>,
}

/// Seçimin kullandığı, kurallardan çözülmüş karakter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Taste {
    pub goal: Goal,
    /// Harcanmayan yedek (kuruş).
    pub reserve: u64,
    pub deal: Option<DealKind>,
    /// Tür numaraları ve bölge sıraları.
    pub kinds: Vec<usize>,
    pub regions: Vec<usize>,
}

impl Taste {
    /// İş tercihe uyuyor mu? Boş alan her işi tutar.
    pub(crate) fn likes(&self, deal: DealKind, region: usize, kind: Kind) -> bool {
        self.deal.is_none_or(|d| d == deal)
            && (self.kinds.is_empty() || self.kinds.contains(&kind.index()))
            && (self.regions.is_empty() || self.regions.contains(&region))
    }

    /// Kasanın isteğe bağlı işlere harcanabilecek kısmı.
    pub(crate) const fn spendable(&self, fund: u64) -> u64 {
        fund.saturating_sub(self.reserve)
    }
}

/// Firma sırasıyla karakterler; anahtar yokken boş (herkes bugünkü kuralla).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Tastes(Vec<Taste>);

impl Tastes {
    #[cfg(test)]
    pub(crate) const fn new(tastes: Vec<Taste>) -> Self {
        Self(tastes)
    }

    pub(crate) fn of(&self, firm: usize) -> Option<&Taste> {
        self.0.get(firm)
    }
}

impl FirmRules {
    fn character(&self, firm: usize) -> Option<&CharacterRules> {
        self.characters.as_ref().and_then(|all| all.get(firm))
    }

    /// Firmanın geri ödeme sınırları: karakterininki, yoksa ortak `deals`.
    pub(crate) fn limits(&self, deals: &DealRules, firm: usize) -> (u32, u32) {
        self.character(firm)
            .map_or((deals.payback_months, deals.bad_payback_months), |c| {
                (c.payback_months, c.bad_payback_months)
            })
    }

    /// Firmanın yedeği (kuruş, aşağı); karakter yoksa 0.
    pub(crate) fn reserve(&self, firm: usize) -> u64 {
        self.character(firm).map_or(0, |c| {
            let wide = u128::from(self.start_fund) * u128::from(c.reserve_bps) / u128::from(BPS);
            u64::try_from(wide).unwrap_or(u64::MAX)
        })
    }

    /// Kasanın isteğe bağlı işlere harcanabilecek kısmı.
    pub(crate) fn spendable(&self, firm: usize, fund: u64) -> u64 {
        fund.saturating_sub(self.reserve(firm))
    }
}

fn facility_at(rules: &CompanyRules, id: &str) -> Option<usize> {
    rules.facilities.iter().position(|f| f.id == id)
}

fn region_at(key: &str) -> Option<usize> {
    REGION_KEYS.iter().position(|k| *k == key)
}

/// Kurallardaki karakterler, firma sırasıyla, çözülmüş; anahtar yoksa boş.
pub(crate) fn tastes(rules: &CompanyRules) -> Result<Tastes, CompanyError> {
    let Some(firms) = &rules.firms else {
        return Ok(Tastes::default());
    };
    let Some(all) = &firms.characters else {
        return Ok(Tastes::default());
    };
    let unknown = || CompanyError::InvalidRules("karakterin bilinmeyen türü ya da bölgesi");
    (all.iter().enumerate())
        .map(|(firm, c)| {
            let kinds = (c.prefer.facilities.iter())
                .map(|id| facility_at(rules, id).ok_or_else(unknown))
                .collect::<Result<_, _>>()?;
            let regions = (c.prefer.regions.iter())
                .map(|key| region_at(key).ok_or_else(unknown))
                .collect::<Result<_, _>>()?;
            Ok(Taste {
                goal: c.goal,
                reserve: firms.reserve(firm),
                deal: c.prefer.deal,
                kinds,
                regions,
            })
        })
        .collect::<Result<_, _>>()
        .map(Tastes)
}

fn has_duplicate(ids: &[String]) -> bool {
    (ids.iter().enumerate()).any(|(at, id)| ids[..at].contains(id))
}

fn is_valid(rules: &CompanyRules, c: &CharacterRules) -> bool {
    !c.name.trim().is_empty()
        && (1..=MAX_PAYBACK).contains(&c.payback_months)
        && (1..=MAX_PAYBACK).contains(&c.bad_payback_months)
        && c.reserve_bps <= BPS
        && !has_duplicate(&c.prefer.facilities)
        && !has_duplicate(&c.prefer.regions)
        && (c.prefer.facilities.iter()).all(|id| facility_at(rules, id).is_some())
        && (c.prefer.regions.iter()).all(|key| region_at(key).is_some())
}

/// Karakterler firma sayısı kadar olmalı ve işlem kuralı (`deals`) istemeli;
/// sınırlar 1–240 ay, yedek en çok %100, tercihler bilinen ve tekil.
pub(crate) fn validate(rules: &CompanyRules) -> Result<(), CompanyError> {
    let Some(firms) = &rules.firms else {
        return Ok(());
    };
    let Some(all) = &firms.characters else {
        return Ok(());
    };
    if all.len() == firms.input_bps.len()
        && firms.deals.is_some()
        && all.iter().all(|c| is_valid(rules, c))
    {
        Ok(())
    } else {
        Err(CompanyError::InvalidRules(
            "karakterler: firma sayısı kadar, işlem kuralıyla; sınırlar 1–240 ay, yedek en çok %100, tercihler bilinen ve tekil olmalı",
        ))
    }
}

#[cfg(test)]
mod tests;
