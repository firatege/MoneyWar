//! Firmaların zararı ve batması: zarar paylaşımı (`loss`), iflas ve açık
//! artırma (`auction`), yerine kurulan firma (`founding`). Kurallar koddan önce
//! `docs/company-rivals-plan.md` ("Firmalar zarar eder ve batar") dosyasına
//! yazıldı. Kural (`firms.failure`) yokken hiçbir şey değişmez.

use serde::{Deserialize, Serialize};

use crate::{CompanyError, FirmReport, Kind, firm::Reports, math::add};

pub(crate) mod auction;
pub(crate) mod loss;
pub(crate) mod wind;

/// Zarar paylaşımı; `bankruptcy` varsa iflas, açık artırma ve yeni firma da.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FailureRules {
    #[serde(default)]
    pub bankruptcy: Option<BankruptcyRules>,
}

/// İflas: açık artırmanın taban fiyatı (defter değeri payına göre; 10.000 =
/// payı kadar) ve batan yuvaya yeni firmanın kurulmasından önceki en az bekleme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BankruptcyRules {
    pub floor_bps: u32,
    pub found_wait_months: u32,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// Bir tesisin ayın zarar paylaşımı: sahiplerinden kasasına giren (firmalar,
/// hazineden devlet), firmaların ödeyemediği ve bunun açık artırma gelirinden
/// karşılanan kısmı. Bağımsızlar zarar payı ödemez: onların payını (Vic3'teki
/// gibi) tesis kendi kasasından yer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct LossReport {
    #[serde(skip_serializing_if = "is_zero")]
    pub firms: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub public: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub unpaid: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub recovered: u64,
}

impl LossReport {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Bu ay kasaya giren bütün para.
    pub(crate) fn paid_in(&self) -> Result<u64, CompanyError> {
        add(add(self.firms, self.public)?, self.recovered)
    }
}

/// Batan firmanın bir tesisteki ödenmemiş zarar payı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Debt {
    pub region: usize,
    pub plant: usize,
    pub amount: u64,
}

/// Açık artırmada partiyi alan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Buyer {
    Firm(usize),
    State,
    Independent,
}

/// Açık artırmada satılan bir parti: tesis, seviyeler, taban ve ödenen fiyat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Lot {
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    pub levels: u32,
    pub total: u32,
    pub floor: u64,
    pub price: u64,
    pub buyer: Buyer,
}

/// Firmanın ayın zarar ve iflas hesabı.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FirmFailure {
    /// Kasasından ödediği zarar payı ve ödeyemediği.
    #[serde(skip_serializing_if = "is_zero")]
    pub loss: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub debt: u64,
    /// Bu ay battı; borcu tesis başına.
    #[serde(skip_serializing_if = "crate::company::is_false")]
    pub bankrupt: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub debts: Vec<Debt>,
    /// Ölü firmanın kasasından sahiplerine giden (tasfiye).
    #[serde(skip_serializing_if = "is_zero")]
    pub liquidated: u64,
    /// Açık artırmada aldığı partilere ödediği.
    #[serde(skip_serializing_if = "is_zero")]
    pub lots_bought: u64,
    /// Açık artırmada satılan partileri; gelirin borca giden kısmı ve sahiplere
    /// giden kalanı.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lots: Vec<Lot>,
    #[serde(skip_serializing_if = "is_zero")]
    pub recovered: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub remainder: u64,
    /// Yeni kurulan firmanın hazineden aldığı başlangıç parası.
    #[serde(skip_serializing_if = "is_zero")]
    pub founded: u64,
}

impl FirmFailure {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Oyun başındaki yuvalar: iflas kuralı varsa her firma için yaşayan bir yuva,
/// yoksa boş.
pub(crate) fn slots(rules: Option<&crate::FirmRules>) -> Vec<Option<u32>> {
    match rules {
        Some(r) if r.failure.and_then(|f| f.bankruptcy).is_some() => vec![None; r.input_bps.len()],
        _ => Vec::new(),
    }
}

/// Bu ay hazineden firmalar için çıkan: kamu seviyelerinin zarar payı, devletin
/// açık artırmada aldığı partiler, yeni firmaların başlangıç parası ve kredi.
pub(crate) fn state_outlay(plants: &Reports, firms: &[FirmReport]) -> Result<u64, CompanyError> {
    let losses = (plants.iter().flatten()).try_fold(0, |sum, c| add(sum, c.losses.public))?;
    let lots = (firms.iter().flat_map(|f| &f.failure.lots))
        .filter(|lot| lot.buyer == Buyer::State)
        .try_fold(0, |sum, lot| add(sum, lot.price))?;
    let founded = (firms.iter()).try_fold(0, |sum, f| add(sum, f.failure.founded))?;
    let lent = (firms.iter()).try_fold(0, |sum, f| add(sum, f.credit.borrowed))?;
    add(add(add(losses, lots)?, founded)?, lent)
}

/// Bu ay firmalardan hazineye giren (`credit`) ve bunun faiz kısmı.
pub(crate) fn state_income(firms: &[FirmReport]) -> Result<(u64, u64), CompanyError> {
    let all = (firms.iter()).try_fold(0, |sum, f| add(sum, f.credit.paid_in()?))?;
    let interest = (firms.iter()).try_fold(0, |sum, f| add(sum, f.credit.interest))?;
    Ok((all, interest))
}

/// Hazinenin bu ay firmalar için harcayabileceği: bütçenin bu ay harcayamayacağı
/// kısım, `hazine − min(aylık tavan, hazine − kasada kalacak)`. Eğitim ve öbür
/// harcamalar tavanı aşamadığı için hazine bu ödemelerle eksiye inmez.
pub(crate) const fn free_treasury(treasury: u64, (allowance, reserve): (u64, u64)) -> u64 {
    let cap = match treasury.checked_sub(reserve) {
        Some(above) if above < allowance => above,
        Some(_) => allowance,
        None => 0,
    };
    treasury - cap
}

#[cfg(test)]
mod game_tests;
#[cfg(test)]
mod tests;
