//! Devlet kredisi (`firms.credit`): firmalar işlerini kendi paraları
//! yetmeyince hazinenin serbest parasından borçla öder, borcu sabit taksitle
//! geri öder; taksiti üst üste ödeyemeyen ya da borcu varlığını aşan firma
//! batar. Kurallar koddan önce `docs/company-rivals-plan.md` ("Devlet kredisi")
//! dosyasına yazıldı. Anahtar yokken hiçbir şey değişmez.
//!
//! Para tamsayı kuruştur; her kredi kuruşu kuruşuna kapanır.

use serde::{Deserialize, Serialize};

use crate::{
    CompanyError, CompanyRules,
    math::{BPS, add},
};

pub(crate) mod check;
pub(crate) mod month;

/// En uzun vade, gelir penceresi, gecikme ve bekleme (ay).
const MAX_MONTHS: u32 = 240;
/// En büyük karşılama (10×) ve yıllık faiz (%100).
const MAX_COVERAGE_BPS: u32 = 10 * BPS;

/// Kredinin kuralları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreditRules {
    /// Yıllık faiz; kredinin bütün faizi baştan hesaplanır.
    pub rate_bps: u32,
    /// Vade (ay).
    pub term_months: u32,
    /// Karakteri olmayan firmanın karşılaması: gelir ≥ bu × taksitler.
    pub coverage_bps: u32,
    /// Gelirin ortalandığı son aylar.
    pub income_months: u32,
    /// Üst üste bu kadar ay taksit tam ödenmezse firma batar.
    pub missed_months: u32,
    /// Bir iflastan sonra bu kadar ay kimse yeni kredi alamaz.
    pub pause_months: u32,
}

/// Bir kredi: alındığı ay, kalan anapara, kalan faiz, kalan ay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Loan {
    pub month: u32,
    pub principal: u64,
    pub interest: u64,
    pub months: u32,
}

/// Bir kredinin bütün faizi, kalan borç üzerinden: anapara eşit taksitle
/// inerken ayların ortalama borcu `P × (vade + 1) / (2 × vade)`, faiz
/// `⌈P × faiz × (vade + 1) / (24 × 10.000)⌉`. Baştan hesaplanır, taksitlere eşit
/// yayılır.
pub(crate) fn interest_of(principal: u64, rules: &CreditRules) -> Result<u64, CompanyError> {
    let months = u128::from(rules.term_months) + 1;
    let top = u128::from(principal) * u128::from(rules.rate_bps) * months;
    u64::try_from(top.div_ceil(24 * u128::from(BPS))).map_err(|_| CompanyError::Overflow)
}

impl Loan {
    pub(crate) fn new(
        month: u32,
        principal: u64,
        rules: &CreditRules,
    ) -> Result<Self, CompanyError> {
        Ok(Self {
            month,
            principal,
            interest: interest_of(principal, rules)?,
            months: rules.term_months,
        })
    }

    /// Bu ayın taksiti (anapara, faiz): kalanın kalan aya bölümü, yukarı; son
    /// ayda (ya da vade geçmişse) kalanın hepsi.
    pub(crate) fn installment(&self) -> (u64, u64) {
        match self.months {
            0 | 1 => (self.principal, self.interest),
            m => {
                let m = u64::from(m);
                (self.principal.div_ceil(m), self.interest.div_ceil(m))
            }
        }
    }

    /// Ödenenden sonra: kalanlar azalır, kalan ay bir azalır.
    pub(crate) fn after(self, principal: u64, interest: u64) -> Option<Self> {
        Some(Self {
            principal: self.principal.checked_sub(principal)?,
            interest: self.interest.checked_sub(interest)?,
            months: self.months.saturating_sub(1),
            ..self
        })
    }

    pub(crate) const fn is_paid(&self) -> bool {
        self.principal == 0 && self.interest == 0
    }
}

/// Bir firmanın kredi hesabı: kredileri, son ayların kasada kalan kâr payı
/// (eskiden yeniye) ve üst üste gecikme ayı.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Account {
    pub loans: Vec<Loan>,
    pub income: Vec<u64>,
    pub missed: u32,
}

impl Account {
    /// Kalan anapara.
    pub(crate) fn principal(&self) -> Result<u64, CompanyError> {
        (self.loans.iter()).try_fold(0, |sum, loan| add(sum, loan.principal))
    }

    /// Bu ayın (ya da gelecek ayın) bütün taksiti.
    pub(crate) fn due(&self) -> Result<u64, CompanyError> {
        (self.loans.iter()).try_fold(0, |sum, loan| {
            let (p, i) = loan.installment();
            add(add(sum, p)?, i)
        })
    }

    /// Gelir: son `months` ayın toplamı ÷ `months`, aşağı (eksik aylar 0).
    pub(crate) fn average(&self, months: u32) -> u64 {
        let total: u128 = self.income.iter().map(|k| u128::from(*k)).sum();
        u64::try_from(total / u128::from(months.max(1))).unwrap_or(u64::MAX)
    }
}

/// Bütün kredi defteri: firma sırasıyla hesaplar, son iflasın ayı ve
/// birikimli sayılar (verilen, ödenen anapara, faiz, batışta alacak).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Ledger {
    pub accounts: Vec<Account>,
    pub last_default: Option<u32>,
    pub lent: u64,
    pub repaid: u64,
    pub interest: u64,
    pub claimed: u64,
}

impl Ledger {
    /// Bütün firmaların kalan anaparası.
    pub(crate) fn outstanding(&self) -> Result<u64, CompanyError> {
        (self.accounts.iter()).try_fold(0, |sum, a| add(sum, a.principal()?))
    }
}

/// Batışın sebebi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DefaultCause {
    /// Taksit üst üste ödenmedi.
    Missed,
    /// Kalan anapara varlığını aştı.
    Insolvent,
    /// Firma bu ay zarar payını ödeyemeyip battı; kredisi de düştü.
    Bankrupt,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_none(value: &u32) -> bool {
    *value == 0
}

/// Firmanın ayın kredi hesabı; kural yokken boş, yazılmaz.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct FirmCredit {
    /// Bu ayın taksiti ve ödenen anapara ve faiz.
    #[serde(skip_serializing_if = "is_zero")]
    pub due: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub principal: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub interest: u64,
    /// Ödemeden sonra üst üste gecikme ayı.
    #[serde(skip_serializing_if = "is_none")]
    pub missed: u32,
    /// Bu ayın kredi sınırı ve alınan borç.
    #[serde(skip_serializing_if = "is_zero")]
    pub line: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub borrowed: u64,
    /// Batış: sebebi, devletin alacağı (kalan anapara), kasadan el konan,
    /// açık artırmadan gelen ve silinen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defaulted: Option<DefaultCause>,
    #[serde(skip_serializing_if = "is_zero")]
    pub claim: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub seized: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub recovered: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub written_off: u64,
    /// Ay sonunda kalan anapara ve gelecek ayın taksiti.
    #[serde(skip_serializing_if = "is_zero")]
    pub outstanding: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub payment: u64,
}

impl FirmCredit {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Bu ay firmadan hazineye giren: taksit, el konan ve açık artırmadan gelen.
    pub fn paid_in(&self) -> Result<u64, CompanyError> {
        add(
            add(add(self.principal, self.interest)?, self.seized)?,
            self.recovered,
        )
    }
}

/// Bir kredinin ilk (en büyük) taksiti, anapara `principal` için.
pub(crate) fn first_installment(principal: u64, rules: &CreditRules) -> Result<u64, CompanyError> {
    let (p, i) = Loan::new(0, principal, rules)?.installment();
    add(p, i)
}

/// Karşılama kuralının izin verdiği en büyük anapara: `gelir × 10.000 ≥
/// karşılama × (taksitler + yeni ilk taksit)`. Taksit anaparayla artar; ikili
/// arama tamsayıdır.
pub(crate) fn line(
    income: u64,
    payments: u64,
    coverage_bps: u32,
    rules: &CreditRules,
) -> Result<u64, CompanyError> {
    let coverage = u128::from(coverage_bps.max(1));
    let room = u128::from(income) * u128::from(BPS) / coverage;
    let Some(room) = room.checked_sub(u128::from(payments)) else {
        return Ok(0);
    };
    let fits = |p: u64| first_installment(p, rules).map(|i| u128::from(i) <= room);
    let top = room.saturating_mul(u128::from(rules.term_months)) + 1;
    let (mut low, mut high) = (0u64, u64::try_from(top).unwrap_or(u64::MAX));
    // `low` sığar, `high` sığmaz (ya da sınır).
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if fits(mid)? {
            low = mid;
        } else {
            high = mid;
        }
    }
    Ok(if fits(high)? { high } else { low })
}

/// Firmanın karşılaması: karakterininki, yoksa kuralınki.
pub(crate) fn coverage(rules: &CompanyRules, credit: &CreditRules, firm: usize) -> u32 {
    (rules.firms.as_ref())
        .and_then(|f| f.characters.as_ref())
        .and_then(|all| all.get(firm))
        .and_then(|c| c.coverage_bps)
        .unwrap_or(credit.coverage_bps)
}

fn months_ok(months: u32) -> bool {
    (1..=MAX_MONTHS).contains(&months)
}

/// Kredi iflas kuralı ve işlem kuralı ister; faiz en çok %100, vade, pencere
/// ve gecikme 1–240 ay, bekleme en çok 240 ay, karşılama 1–10×.
pub(crate) fn validate(rules: &CompanyRules) -> Result<(), CompanyError> {
    let Some(firms) = &rules.firms else {
        return Ok(());
    };
    let coverage_ok = |c: u32| (1..=MAX_COVERAGE_BPS).contains(&c);
    let characters_ok =
        (firms.characters.iter().flatten()).all(|c| c.coverage_bps.is_none_or(coverage_ok));
    let credit_ok = firms.credit.is_none_or(|c| {
        firms.failure.and_then(|f| f.bankruptcy).is_some()
            && firms.deals.is_some()
            && c.rate_bps <= BPS
            && months_ok(c.term_months)
            && months_ok(c.income_months)
            && months_ok(c.missed_months)
            && c.pause_months <= MAX_MONTHS
            && coverage_ok(c.coverage_bps)
    });
    if credit_ok && characters_ok {
        Ok(())
    } else {
        Err(CompanyError::InvalidRules(
            "kredi: iflas ve işlem kuralı ister; faiz en çok %100, süreler 1–240 ay, karşılama 1–10×",
        ))
    }
}

#[cfg(test)]
mod game_tests;
#[cfg(test)]
mod tests;
