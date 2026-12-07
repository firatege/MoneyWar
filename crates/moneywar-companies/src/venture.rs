//! Firma girişimi (`docs/firm-moves-plan.md` §4, aşama 1c): firma tahmine göre
//! var olan bir tesise seviye kurdurur, parası baştan, iptal yok; biten
//! seviyeler yaş sırasıyla (`vintage`) tutulur; nakit kuralı ve zarar payı
//! gecikmesi (`arrears`). Kural (`ventures`) yokken oyun bit bit aynıdır.
//!
//! - **Girişim:** ay sonunda (`world::venture`) tahmin (`forecast`) ve kapı
//!   (`moves::gate::validate_venture`); yapım `build_months` ay, sonra seviyeler
//!   ödeyenindir ve kohortu yazılır.
//! - **Yaş sırası:** işler en eski seviyelerden dolar; kâr payı çalışan
//!   seviyelere, zarar payı bütün seviyelere bölünür; kaldırma en yeni
//!   kohorttan başlar.
//! - **Gecikme:** ödenemeyen zarar payı hemen batırmaz; firmanın tesise borcu
//!   olur, ay sonunda kasasından ödenir; `missed_months` ay üst üste kalırsa ya
//!   da borç varlığı aşarsa firma gelecek ay batar.

use std::collections::BTreeMap;

use moneywar_society::Region;
use serde::{Deserialize, Serialize};

use crate::{CompanyError, CompanyRules, Debt, Kind, kinds::Types, math::BPS};

pub(crate) mod arrears;
pub(crate) mod forecast;
pub(crate) mod policy;
pub(crate) mod vintage;

const N: usize = Region::COUNT;

/// Girişim kuralları (`ventures`). Karakterin geri ödeme sınırı ve tercihi
/// (`firms.characters`) aynen kullanılır; tahminin sayıları karakterin adıyla
/// (`characters`), yoksa `common`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VentureRules {
    /// Yapım süresi (ay), parası ödendikten sonra.
    pub build_months: u32,
    /// Ödenmeyen zarar payı bu kadar ay üst üste kalırsa firma batar.
    pub missed_months: u32,
    /// Karakteri olmayan ya da adı listede olmayan firmanın tahmini.
    pub common: ForecastRules,
    /// Sepet zincirinde herkesin tahmini (karar 2) ve geri ödeme sınırı.
    pub careful: ForecastRules,
    pub careful_payback_months: u32,
    /// Karakter adıyla tahminler.
    #[serde(default)]
    pub characters: BTreeMap<String, ForecastRules>,
}

/// Tahminin sayıları: talep eğiliminin ne kadarı sayılır, açığın ne kadarı
/// kurulur ve rakiplerin girişimleri kaç ay gecikmeyle görülür (`None`:
/// yalnız kendi girişimleri).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastRules {
    pub trend_bps: u32,
    pub share_bps: u32,
    #[serde(default)]
    pub see_months: Option<u32>,
}

impl VentureRules {
    /// Firmanın tahmini: sepet zincirinde `careful`, yoksa karakterin adıyla,
    /// yoksa `common`.
    pub(crate) fn forecast(&self, name: Option<&str>, basket: bool) -> ForecastRules {
        if basket {
            return self.careful;
        }
        (name.and_then(|n| self.characters.get(n)).copied()).unwrap_or(self.common)
    }

    /// Kuralların sınırları.
    pub(crate) fn validate(&self, rules: &CompanyRules) -> Result<(), CompanyError> {
        let error = |reason| Err(CompanyError::InvalidRules(reason));
        let firms = rules.firms.as_ref();
        if firms.and_then(|f| f.deals.as_ref()).is_none() {
            return error("girişim işlem kuralı (firms.deals) ister");
        }
        if firms.and_then(|f| f.failure).is_none() {
            return error("girişim zarar paylaşımı (firms.failure) ister");
        }
        let all = [self.common, self.careful].into_iter();
        let all = all
            .chain(self.characters.values().copied())
            .collect::<Vec<_>>();
        let fits = all.iter().all(|f| {
            f.trend_bps <= 2 * BPS && (1..=BPS).contains(&f.share_bps) && f.see_months <= Some(60)
        });
        if !fits
            || !(1..=60).contains(&self.build_months)
            || !(1..=24).contains(&self.missed_months)
            || !(1..=240).contains(&self.careful_payback_months)
        {
            return error("girişim sayıları sınır dışında");
        }
        Ok(())
    }
}

/// Bir girişim: firma, tesis (bölge, sıra, tür), kurulacak seviye ve iş yeri,
/// ödenen bedel, kurulduğu ay ve kalan yapım ayı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Venture {
    pub firm: usize,
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    pub levels: u32,
    pub places: u64,
    pub cost: u64,
    pub month: u32,
    pub left: u32,
}

/// Girişimle biten seviyelerin kohortu (yaş sırası): tesis, sahibi, seviye ve
/// bittiği ay. Kitapta eskiden yeniye sıralıdır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Cohort {
    pub region: usize,
    pub plant: usize,
    pub firm: usize,
    pub levels: u32,
    pub month: u32,
}

/// Firmanın zarar payı gecikmesi: tesis başına borcu ve borçlu kaldığı ardışık
/// ay sayısı.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Arrear {
    pub owed: Vec<Debt>,
    pub missed: u32,
    /// Gelecek ay batacak (`missed_months` doldu ya da borç varlığı aştı).
    pub doomed: bool,
}

/// Girişimlerin dünyadaki defteri: süren girişimler, kohortlar, gecikmeler ve
/// tahminin geçmişi (firma başına son 12 ayın zarar payı, tesis başına son 13
/// ayın talebi; en yeni başta).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Book {
    pub ventures: Vec<Venture>,
    pub cohorts: Vec<Cohort>,
    pub arrears: Vec<Arrear>,
    pub losses: Vec<Vec<u64>>,
    pub demand: [Vec<Vec<u64>>; N],
}

impl Book {
    /// Firmanın gelecek ay batması gerekiyor mu (gecikme kuralı)?
    pub(crate) fn doomed(&self, count: usize) -> Vec<bool> {
        (0..count)
            .map(|f| self.arrears.get(f).is_some_and(|a| a.doomed))
            .collect()
    }

    /// Bir tesisin kohortları, eskiden yeniye.
    pub(crate) fn cohorts_at(&self, region: usize, plant: usize) -> Vec<Cohort> {
        (self.cohorts.iter())
            .filter(|c| (c.region, c.plant) == (region, plant))
            .copied()
            .collect()
    }
}

/// Seviye kaldırmanın ya da girişim iptalinin sebebi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// Tesis durdu (işçisi ve işi yok) ya da kapandı: rakibe yenildi.
    Beaten,
    /// Uzun süre boş kalan seviyeler (en yeni kohorttan).
    IdleVintage,
    /// Girişimin sahibi battı.
    OwnerBankrupt,
}

impl Cause {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Beaten => "beaten",
            Self::IdleVintage => "idle_vintage",
            Self::OwnerBankrupt => "owner_bankrupt",
        }
    }
}

/// Bir tesisin bu ay kaldırılan seviyeleri: kaçı girişim kohortundan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Removal {
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    pub levels: u32,
    pub vintage: u32,
    pub cause: Cause,
}

/// İptal edilen girişim ve sebebi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cancelled {
    pub venture: Venture,
    pub cause: Cause,
}

/// Firmanın ayın gecikme hesabı: yeni borç, ödenen, kalan, ardışık ay, gelecek
/// ay batacak mı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ArrearReport {
    pub firm: usize,
    pub new: u64,
    pub paid: u64,
    pub owed: u64,
    pub missed: u32,
    pub doomed: bool,
}

/// Ayın girişim kaydı; kural yokken boş, yazılmaz.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct VentureReport {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub committed: Vec<Venture>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub completed: Vec<Venture>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cancelled: Vec<Cancelled>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<Removal>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arrears: Vec<ArrearReport>,
    /// Ay sonunda süren girişimler (herkese açık).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub running: Vec<Venture>,
}

impl VentureReport {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Sepet zinciri (karar 2), girdi ağından: hanelerin zorunlu malları (gelir
/// esnekliği en çok 1 olan hane malları; esneklik kuralı yoksa arz besleyen
/// mallar) ve onların doğrudan girdileri. Tür numarasıyla işaret.
pub(crate) fn basket_chain(types: &Types, rules: &CompanyRules) -> Vec<bool> {
    let ids: Vec<&str> = rules.facilities.iter().map(|f| f.id.as_str()).collect();
    let good_of = |kind: Kind| -> Option<&str> {
        let output = &rules.facilities.get(kind.index())?.output;
        Some(output.as_str())
    };
    let is_root = |t: &crate::kinds::FacilityType| match &rules.household_demand {
        Some(demand) => {
            t.households() != crate::kinds::Households::Nobody
                && good_of(t.kind)
                    .and_then(|g| demand.elasticity.get(g))
                    .is_some_and(|e| *e <= BPS)
        }
        None => t.feeds.is_some(),
    };
    let mut chain = vec![false; ids.len()];
    for t in types.all().filter(|t| is_root(t)) {
        for kind in std::iter::once(t.kind).chain(t.inputs.iter().map(|i| i.good)) {
            if let Some(slot) = chain.get_mut(kind.index()) {
                *slot = true;
            }
        }
    }
    chain
}

#[cfg(test)]
mod game_tests;
#[cfg(test)]
mod tests;
