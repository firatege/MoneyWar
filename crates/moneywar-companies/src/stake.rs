//! Bir işlemin (seviye satın alma ya da kurdurma) firmaya aylık kazancı.
//!
//! Kurallar `docs/company-rivals-plan.md` ("Çözülen sorular" 1 ve "Önerilen
//! hesaplar") dosyasındadır. Tesisin fiyatı kendi dış girdi bedelinden kurulur;
//! firma verimi yalnız gerçekten ödenen dış girdiyi düşürür ve bu tasarruf tesisin
//! kârıdır. Kazanç, işlemden sonraki kâr payı eksi işlemden önceki kâr payıdır.

use crate::{CompanyError, Plant, company::PROFIT_MONTHS, holdings::Holdings, math::BPS};

/// Defter `held` iken tesisin aylık verim tasarrufu (kuruş):
/// `D × (⌊o × base / 10.000⌋ − ⌊o × karışık / 10.000⌋)`; `D` beklenen aylık
/// satış, `o` dış girdinin bu ayki normal birim bedeli.
pub(crate) fn saving(
    plant: &Plant,
    held: &Holdings,
    efficiency: &[u32],
    outside_cost: u64,
) -> Result<i128, CompanyError> {
    let unit = |bps: u32| i128::from(outside_cost) * i128::from(bps) / i128::from(BPS);
    let blended = held.blended_bps(plant.base_input_bps, efficiency)?;
    let per_unit = unit(plant.base_input_bps) - unit(blended);
    Ok(per_unit * i128::from(plant.company.expected_demand))
}

/// Defter `then` olunca beklenen aylık kâr: son 12 ayın kâr ortalaması (bugünkü
/// defter `now`'ın tasarrufu içinde) − bugünkü tasarruf + `then`'in tasarrufu.
pub(crate) fn profit(
    plant: &Plant,
    (now, then): (&Holdings, &Holdings),
    efficiency: &[u32],
    outside_cost: u64,
) -> Result<i128, CompanyError> {
    let year: i128 = plant.company.profits.iter().map(|p| i128::from(*p)).sum();
    let months = i128::try_from(PROFIT_MONTHS).map_err(|_| CompanyError::Overflow)?;
    let change = saving(plant, then, efficiency, outside_cost)?
        - saving(plant, now, efficiency, outside_cost)?;
    Ok(year / months + change)
}

/// Firmanın `k / L` payı, aşağı (eksi kârda da aşağı).
fn part(profit: i128, held: &Holdings, firm: usize) -> i128 {
    (profit * i128::from(held.levels_of(firm))).div_euclid(i128::from(held.total()))
}

/// Defter `now`'dan `then`'e geçince firmanın aylık kazancı:
/// `⌊P(then) × k_then / L_then⌋ − ⌊P(now) × k_now / L_now⌋`. Sıfır ya da eksiyse yok.
pub(crate) fn gain(
    plant: &Plant,
    (now, then): (&Holdings, &Holdings),
    firm: usize,
    (efficiency, outside_cost): (&[u32], u64),
) -> Result<Option<u64>, CompanyError> {
    let before = part(
        profit(plant, (now, now), efficiency, outside_cost)?,
        now,
        firm,
    );
    let after = part(
        profit(plant, (now, then), efficiency, outside_cost)?,
        then,
        firm,
    );
    Ok(u64::try_from(after - before).ok().filter(|gain| *gain > 0))
}

/// Paranın kaç aylık kazançla döndüğü (yukarı) artı bekleme ayları; sınırı
/// aşıyorsa yoktur.
pub(crate) fn payback(money: u64, gain: u64, wait: u32, limit: u32) -> Option<u32> {
    (gain > 0)
        .then(|| money.div_ceil(gain))
        .and_then(|months| u32::try_from(months).ok())
        .and_then(|months| months.checked_add(wait))
        .filter(|months| *months <= limit)
}

#[cfg(test)]
mod tests;
