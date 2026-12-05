//! Bütçe ve eğitim kalitesi (`docs/state-plan.md` §2.3, §6.7): devletin ilk
//! harcaması.
//!
//! - **Bütçe:** her yılın başında (13., 25., … ay) geçen yılın gelirinden yıllık
//!   tavan; ayda en çok tavanın 12'de biri. Hazine hiçbir ay geçen yılın
//!   gelirinin `reserve_bps`'inin altına harcanmaz; borç yok.
//! - **Eğitim:** para bölgelerin eğitim yatırımını (kalite) artırır. Bölge başına
//!   kalite düzeyi her ay baştan dağıtılır: her adım, eğitimi (seviye + bu ay
//!   verilen kalite) en geride olan bölgeye gider; eşitlikte tohumlu kura.
//!   Bedel öğrenci sayısıyla ve bölgenin genel maaşıyla orantılıdır; para o
//!   bölgenin hanelerine genel maaş olarak gider (maaş hesabı, `pay`).

use moneywar_society::{MonthInput, People, Region};
use serde::Serialize;

use crate::{
    CompanyError,
    math::{BPS, add, share},
};

use super::rules::{BudgetRules, EducationRules};

const N: usize = Region::COUNT;

/// Toplumun eğitim yatırımının üst sınırı (`moneywar_society` doğrular).
const MAX_INVESTMENT_BPS: u32 = 2 * BPS;

/// Okula giden ilk yaş: toplumun öğrenci sayımıyla aynı (`needs.rs`).
const FIRST_SCHOOL_AGE: usize = 7;

pub(crate) const MONTHS_PER_YEAR: u32 = 12;

/// Hazinenin yıllık hesabı (dünyada tutulur).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Purse {
    /// Bu yılın şimdiye kadarki ve geçen yılın bütün geliri.
    pub this_year: u64,
    pub last_year: u64,
    /// Aylık harcama tavanı (yıllık bütçe ÷ 12) ve hazinede kalacak en az para.
    pub allowance: u64,
    pub reserve: u64,
}

impl Purse {
    /// Ay başı: yeni yıl başlıyorsa geçen yılın gelirinden bütçe kurulur.
    /// Kural yoksa ya da ilk yılsa tavan sıfırdır.
    pub(crate) fn roll(
        self,
        rules: Option<BudgetRules>,
        treasury: u64,
        month: u32,
    ) -> Result<Self, CompanyError> {
        let is_new_year = month > 1 && (month - 1).is_multiple_of(MONTHS_PER_YEAR);
        if !is_new_year {
            return Ok(self);
        }
        let last_year = self.this_year;
        let (allowance, reserve) = match rules {
            Some(r) => {
                let reserve = share(last_year, r.reserve_bps)?;
                let surplus = treasury.saturating_sub(reserve);
                let yearly = if r.spend_surplus {
                    surplus
                } else {
                    share(last_year, r.spend_bps)?.min(surplus)
                };
                (yearly / u64::from(MONTHS_PER_YEAR), reserve)
            }
            None => (0, 0),
        };
        Ok(Self {
            this_year: 0,
            last_year,
            allowance,
            reserve,
        })
    }

    /// Ay sonu: ayın geliri bu yıla eklenir.
    pub(crate) fn earn(self, income: u64) -> Result<Self, CompanyError> {
        Ok(Self {
            this_year: add(self.this_year, income)?,
            ..self
        })
    }

    /// Bu ay harcanabilecek en çok para: tavan, hazine kasada kalacak paranın
    /// altına inmeyecek kadar.
    pub(crate) fn cap(&self, treasury: u64) -> u64 {
        self.allowance.min(treasury.saturating_sub(self.reserve))
    }
}

/// Bir bölgenin bu ayki eğitim harcaması.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SchoolReport {
    /// Ay başında okul çağındaki çocuklar.
    pub students: u64,
    /// Devletin senaryonun eğitim yatırımına eklediği kalite (bps).
    pub quality_bps: u32,
    /// Eğitim talebiyle açılan okullar (§6.12): yeni yetişkinlerin lise ve
    /// yükseköğretim payına bu ay eklenen (temel eğitimden). Kural yoksa yok.
    #[serde(skip_serializing_if = "is_zero")]
    pub lise_bps: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub higher_bps: u32,
    /// Bu ayki bedel (kuruş); bölgenin hanelerine maaş olarak gider.
    pub spent: u64,
    /// Ay başında hanelere henüz ödenmemiş devlet parası, bu ay ortalama maaşın
    /// devlet payıyla ödenen (pay × işçi) ve ay sonunda kalan:
    /// `owed = carried + spent − paid`. Kalan, aşağı yuvarlamanın kuruşları ve
    /// işçi sayısının değişimidir; sonraki ay ödenir. Sahip geliri kuralı
    /// varsa bölgeye bu ay yazılan sahip geliri (`owners`) de hesaba girer
    /// (gelecek ay ödenir): `owed = carried + spent + owners − paid`.
    pub carried: i64,
    pub paid: u64,
    pub owed: i64,
    #[serde(skip_serializing_if = "is_nothing")]
    pub owners: u64,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_nothing(value: &u64) -> bool {
    *value == 0
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// Bir bölgenin dağıtıma girenleri: öğrenci, genel maaş ve eğitim seviyesi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Need {
    pub students: u64,
    pub wage: u64,
    pub level_bps: u32,
}

/// Okul çağındaki çocuklar (7–14 yaş ve bu yıl 15'ine girenler).
pub(crate) fn students(people: &People) -> u64 {
    (people.children.iter().skip(FIRST_SCHOOL_AGE))
        .fold(people.turning_15, |sum, n| sum.saturating_add(*n))
}

/// `quality` kalitenin aylık bedeli: öğrenci × maaş × `cost_bps` × kalite.
fn cost(need: &Need, cost_bps: u32, quality: u32) -> Result<u64, CompanyError> {
    let wide = u128::from(need.students)
        * u128::from(need.wage)
        * u128::from(cost_bps)
        * u128::from(quality)
        / (u128::from(BPS) * u128::from(BPS));
    u64::try_from(wide).map_err(|_| CompanyError::Overflow)
}

/// Bu ayın kalite düzeyleri ve bedelleri; toplam bedel `cap`'i aşmaz. Her adım,
/// adımın bedeline parası yeten bölgeler arasında eğitimi (seviye + verilen
/// kalite) en düşük olana gider; eşitlikte `(tohum, ay, bölge)` kurası.
pub(crate) fn allocate(
    rules: &EducationRules,
    cap: u64,
    needs: &[Need; N],
    (seed, month): (u64, u32),
) -> Result<[SchoolReport; N], CompanyError> {
    let mut quality = [0_u32; N];
    let mut left = cap;
    loop {
        let mut best: Option<((u32, u64), usize, u64)> = None;
        for (r, need) in needs.iter().enumerate() {
            let next = quality[r].saturating_add(rules.step_bps);
            if need.students == 0 || next > rules.max_bps {
                continue;
            }
            let step = cost(need, rules.cost_wage_bps, next)?
                - cost(need, rules.cost_wage_bps, quality[r])?;
            let key = (
                need.level_bps.saturating_add(quality[r]),
                lot(seed, month, r),
            );
            if step <= left && best.is_none_or(|(k, ..)| key < k) {
                best = Some((key, r, step));
            }
        }
        let Some((_, r, step)) = best else {
            break;
        };
        quality[r] += rules.step_bps;
        left -= step;
    }
    let mut out = [SchoolReport::default(); N];
    for (r, slot) in out.iter_mut().enumerate() {
        *slot = SchoolReport {
            students: needs[r].students,
            quality_bps: quality[r],
            spent: cost(&needs[r], rules.cost_wage_bps, quality[r])?,
            ..SchoolReport::default()
        };
    }
    Ok(out)
}

/// Eşitliği bozan kura: yalnız tohuma, aya ve bölgeye bağlı.
pub(super) fn lot(seed: u64, month: u32, region: usize) -> u64 {
    let region = u64::try_from(region).unwrap_or(u64::MAX);
    [u64::from(month), region]
        .into_iter()
        .fold(crate::choose::mix(seed ^ SALT), |acc, part| {
            crate::choose::mix(acc ^ part)
        })
}

/// Firmaların kurasından ayrı bir dizi.
const SALT: u64 = 0x5C40_01ED_0CA7_1000;

/// Ayın toplum girdisi, kalite eklenmiş eğitim yatırımıyla (en çok iki kat).
/// Kalitesi sıfır olan bölgeye dokunulmaz.
pub(crate) fn educate(input: MonthInput, schools: &[SchoolReport; N]) -> MonthInput {
    let mut out = input;
    for (region, school) in out.regions.iter_mut().zip(schools) {
        if school.quality_bps > 0 {
            let economy = &mut region.economy;
            economy.education_investment_bps = (economy.education_investment_bps)
                .saturating_add(school.quality_bps)
                .min(MAX_INVESTMENT_BPS);
        }
    }
    out
}
