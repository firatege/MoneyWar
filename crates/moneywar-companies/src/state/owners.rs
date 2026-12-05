//! Sahip geliri (`state.owner_income`): oyundan çıkan kâr payı (bağımsız
//! sahiplerin payı ve firmaların sahibine verdiği), vergiden sonra, hanelere
//! döner. Victoria 3'te sahipler bölgede yaşayan halktır; kâr payı onların
//! geliridir ve hanelerin harcama kuralından geçer.
//!
//! - Para ulusal bir hesapta toplanır; her ay bölgelere, o bölgenin
//!   tesislerinin bu ay ödediği özel kâr payıyla (kamu payı hariç) orantılı,
//!   aşağı yuvarlanmış paylarla dağıtılır. Artan kuruşlar hesapta kalır; hiç
//!   kâr payı ödenmeyen ayda dağıtılmaz. Para yoktan çıkmaz: dağıtılan +
//!   kalan = ay başı + ayın geliri.
//! - Bölgenin payı devletin hane hesabına (`SchoolReport.owners`) eklenir;
//!   gelecek ay genel işçi başına ortalama maaşa eklenerek ödenir (eğitim
//!   parasının yolu). Toplum crate'i değişmez.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, CompanyReport,
    math::{portions, sum},
};

const N: usize = Region::COUNT;

/// Ayın sahip geliri hesabı.
/// `opening + income = given + closing`; `given` bölgelerin payları toplamı.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct OwnerReport {
    pub opening: u64,
    /// Oyundan çıkan kâr payı, vergiden sonra.
    pub income: u64,
    pub given: u64,
    pub closing: u64,
}

/// Bölgelerin ağırlığı: tesislerinin bu ay ödediği özel kâr payı.
pub(crate) fn weights(plants: &[Vec<CompanyReport>; N]) -> Result<[u64; N], CompanyError> {
    let mut out = [0_u64; N];
    for (slot, list) in out.iter_mut().zip(plants) {
        for c in list {
            let private = (c.payout.checked_sub(c.public_payout))
                .ok_or(CompanyError::Inconsistent("kamu payı kâr payından büyük"))?;
            *slot = (slot.checked_add(private)).ok_or(CompanyError::Overflow)?;
        }
    }
    Ok(out)
}

/// Ayın dağıtımı: `opening` hesapta kalan, `income` ayın geliri.
pub(crate) fn share(
    opening: u64,
    income: u64,
    plants: &[Vec<CompanyReport>; N],
) -> Result<(OwnerReport, [u64; N]), CompanyError> {
    let total = (opening.checked_add(income)).ok_or(CompanyError::Overflow)?;
    let parts = portions(total, &weights(plants)?)?;
    let given = sum(&parts)?;
    let shares =
        <[u64; N]>::try_from(parts).map_err(|_| CompanyError::Inconsistent("bölge sayısı"))?;
    let report = OwnerReport {
        opening,
        income,
        given,
        closing: total - given,
    };
    Ok((report, shares))
}

#[cfg(test)]
mod tests;
