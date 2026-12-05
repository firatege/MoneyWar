//! Nitelikli işler (`docs/state-plan.md` §6.12): tesis türünün işlerinin bir
//! kısmı lise (teknik) ya da yükseköğretim (uzmanlık) ister.
//!
//! - Tesisin toplam işi bugünkü gibi talepten çıkar; türün karışımı (`skills`)
//!   onu böler: teknik ve uzmanlık payları toplumun o işlerine (`posts[1]`,
//!   `posts[2]`), kalanı genel işlere yazılır. Tesisin nitelikli işleri
//!   senaryonun sabit nitelikli işlerinin üstüne biner.
//! - Toplum işçiyi işverene göre saymaz: bölgenin o işte çalışanları, işlerin
//!   payına göre tesislere bölünür (aşağı yuvarlanır; kalan senaryonun
//!   işlerindedir).
//! - Dolmayan nitelikli iş üretmez (orantılı kesinti): tesisin çalışanı, genel
//!   işçileri + dolu nitelikli işleridir; boş nitelikli işi genel işçi tutamaz.
//! - Tesis nitelikli işçiye toplumun o işteki maaşını öder (Victoria 3: bina
//!   her işçisinin maaşını kendisi öder); hanelerin aldığı nitelikli maaşın
//!   tesislere düşen kısmı tesislerin kasasındandır, dışarıdan para gelmez.
//!   Kadro, kasa sınırı ve birim maliyet karışımın maaşıyla (`labor_wage`).
//!
//! Karışımı yazılmayan tür bütünüyle genel iştir: oyun anahtarsız oyunla aynıdır.

use moneywar_society::{Job, MonthInput, Region, State};
use serde::Deserialize;

use crate::{
    CompanyError, CompanyReport,
    math::{BPS, add, mul, ratio, share},
};

/// Nitelikli iş türleri, sırasıyla: teknik (lise), uzmanlık (yükseköğretim).
pub(crate) const SKILLED: [Job; 2] = [Job::Technical, Job::Professional];

/// Nitelikli payların toplamı en çok bu kadar; tesisin en az yarısı genel iştir.
const MAX_SKILLED_BPS: u32 = BPS / 2;

/// Veri anahtarı (tesis türünde): `skills { technical_bps, professional_bps }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillRules {
    pub technical_bps: u32,
    pub professional_bps: u32,
}

/// Türün iş karışımı: teknik ve uzmanlık payları (bps).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Skills(pub [u32; 2]);

impl Skills {
    /// Veriden; payların toplamı en çok %50.
    pub(crate) fn new(rules: Option<SkillRules>) -> Result<Self, CompanyError> {
        let Some(r) = rules else {
            return Ok(Self::default());
        };
        let total = r.technical_bps.saturating_add(r.professional_bps);
        if total > MAX_SKILLED_BPS {
            return Err(CompanyError::InvalidRules(
                "nitelikli işlerin payı toplamı en çok %50 olmalı",
            ));
        }
        Ok(Self([r.technical_bps, r.professional_bps]))
    }

    /// `jobs` işin nitelikli olanları (aşağı yuvarlanır).
    pub(crate) fn posts(self, jobs: u64) -> Result<[u64; 2], CompanyError> {
        Ok([share(jobs, self.0[0])?, share(jobs, self.0[1])?])
    }

    /// `jobs` işin genel olanları.
    pub(crate) fn general(self, jobs: u64) -> Result<u64, CompanyError> {
        let [t, p] = self.posts(jobs)?;
        Ok(jobs - t - p)
    }

    /// Bir işin maaşı: genel işler `wage`, nitelikli işler toplumun o işteki
    /// maaşı (en az `wage`), payların ağırlığıyla, yukarı yuvarlanır. İşlerin
    /// maaşı hiçbir zaman `jobs × bu`'yu aşmaz (nitelikli işler aşağı
    /// yuvarlanır). Karışımsız türde `wage`.
    pub(crate) fn labor_wage(
        self,
        wage: u64,
        skilled_wages: [u64; 2],
    ) -> Result<u64, CompanyError> {
        if self.0 == [0, 0] {
            return Ok(wage);
        }
        let [t, p] = self.0.map(u64::from);
        let general = mul(wage, u64::from(BPS) - t - p)?;
        let technical = mul(skilled_wages[0].max(wage), t)?;
        let professional = mul(skilled_wages[1].max(wage), p)?;
        Ok(add(add(general, technical)?, professional)?.div_ceil(u64::from(BPS)))
    }

    /// Dolu nitelikli işlerin maaşı: toplumun o işteki maaşı.
    pub(crate) fn skilled_pay(
        filled: [u64; 2],
        skilled_wages: [u64; 2],
    ) -> Result<u64, CompanyError> {
        add(
            mul(filled[0], skilled_wages[0])?,
            mul(filled[1], skilled_wages[1])?,
        )
    }
}

/// Bir bölgenin nitelikli iş pazarı, toplum adımından sonra: iş türü başına
/// bölgede çalışanlar (başka bölgeden gelenler dahil) ve bütün işler.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SkillMarket {
    pub employed: [u64; 2],
    pub posts: [u64; 2],
}

impl SkillMarket {
    /// `input`, bu ayın (tesislerin işleri yazılmış) toplum girdisidir.
    pub(crate) fn new(society: &State, input: &MonthInput, region: Region) -> Self {
        let guests = |job: Job| -> u64 {
            (Region::ALL.iter())
                .map(|home| society.labor(*home).away_to(region)[job as usize])
                .sum()
        };
        let labor = society.labor(region);
        let economy = &input.regions[region.index()].economy;
        Self {
            employed: SKILLED.map(|job| labor.employed_in(job).saturating_add(guests(job))),
            posts: SKILLED.map(|job| economy.posts[job as usize]),
        }
    }

    /// Tesisin `posts` nitelikli işinden dolu olanlar: bölgenin çalışanlarının
    /// işlerin payına düşeni (aşağı yuvarlanır, işi aşmaz).
    pub(crate) fn filled(&self, posts: [u64; 2]) -> Result<[u64; 2], CompanyError> {
        let one = |j: usize| -> Result<u64, CompanyError> {
            match self.posts[j] {
                0 => Ok(0),
                all => Ok(ratio(self.employed[j], posts[j], all)?.min(posts[j])),
            }
        };
        Ok([one(0)?, one(1)?])
    }
}

/// Defter denetimi: her tesisin dolu nitelikli işi bölgenin çalışanlarından
/// işlerinin payıdır; toplamları çalışanları aşmaz.
pub(crate) fn check(reports: &[CompanyReport], market: &SkillMarket) -> Result<(), CompanyError> {
    let mut total = [0_u64; 2];
    for r in reports {
        if r.skilled != market.filled(r.skilled_posts)? {
            return Err(CompanyError::Inconsistent("nitelikli işlerin payı yanlış"));
        }
        total = [add(total[0], r.skilled[0])?, add(total[1], r.skilled[1])?];
    }
    if total[0] > market.employed[0] || total[1] > market.employed[1] {
        return Err(CompanyError::Inconsistent(
            "tesislerin nitelikli işçisi çalışanlardan fazla",
        ));
    }
    Ok(())
}

/// Bütün bölgelerin defter denetimi (`check`).
pub(crate) fn check_all(
    closings: &[crate::month::Closing; Region::COUNT],
    markets: &[SkillMarket; Region::COUNT],
) -> Result<(), CompanyError> {
    (closings.iter().zip(markets)).try_for_each(|(c, m)| check(&c.facilities, m))
}

#[cfg(test)]
mod tests;
