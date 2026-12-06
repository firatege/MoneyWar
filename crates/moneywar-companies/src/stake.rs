//! Bir işlemin (seviye satın alma ya da kurdurma) firmaya aylık kazancı.
//!
//! Kurallar `docs/company-rivals-plan.md` ("Çözülen sorular" 1 ve "Önerilen
//! hesaplar") dosyasındadır. Tesisin fiyatı kendi dış girdi bedelinden kurulur;
//! firma verimi yalnız gerçekten ödenen dış girdiyi düşürür ve bu tasarruf tesisin
//! kârıdır. Kazanç, işlemden sonraki kâr payı eksi işlemden önceki kâr payıdır.

use crate::{
    CompanyError, CompanyReport, Plant,
    company::{Local, PROFIT_MONTHS},
    holdings::Holdings,
    math::BPS,
    report::RegionReport,
};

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

/// Tesisin karşılayamadığı yerel talep (birim/ay) ve bu ayki üretimi. Yerel
/// talep: tesisten istenip yerelde alınamayan (kıtlık alımıyla dışarıdan gelen
/// ya da hiç gelmeyen); yurt dışı istekleri ve ucuz alımlar sayılmaz. `needed`,
/// bu ayın siparişlerinin istediği işler (kadro planının `needed`'ı): pazar
/// fiyatında büyüme adımının ölçüsü (`finance::wanted_places`, `growth::check`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Shortfall {
    pub units: u64,
    pub output: u64,
    pub needed: u64,
}

/// Tesis sırasıyla, bu ay karşılanamayan yerel talep, üretim ve istenen işler:
/// talep − satış, yurt dışı pazarların karşılanmayan isteği düşülerek (yalnız
/// yurt içi alıcıların kıtlığı; ucuz alım talep sayılmaz, `month::trade_sale`).
pub(crate) fn shortfalls(
    local: &Local,
    reports: &[CompanyReport],
    region: &RegionReport,
) -> Vec<Shortfall> {
    (local.facilities().zip(reports))
        .map(|(plant, r)| {
            let k = plant.kind.index();
            let wanted = region.abroad_wanted.get(k).copied().unwrap_or(0);
            let sent = region.exported_abroad.get(k).copied().unwrap_or(0);
            let abroad = wanted.saturating_sub(sent);
            Shortfall {
                units: r.demand.saturating_sub(r.sold).saturating_sub(abroad),
                output: r.produced,
                needed: r.needed_jobs,
            }
        })
        .collect()
}

/// Talebi karşılanmayan tesiste yeni seviyelerin aylık kârı (Victoria 3: yatırım
/// yeni seviyeyi o seviyenin satacağıyla tartar). Her seviye bugünkü seviyeler
/// kadar üretir ve kazanır (`P / L`); yeni seviyelerin satabileceği karşılanmayan
/// taleple sınırlıdır: `P × min(k × üretim, talep × L) / (L × üretim)`. Talep,
/// üretim ya da kâr yoksa 0: kâr bugünkü gibi yalnız sulanır.
pub(crate) fn new_levels_profit(
    plant: &Plant,
    (now, then): (&Holdings, &Holdings),
    shortfall: Shortfall,
) -> i128 {
    let year: i128 = plant.company.profits.iter().map(|p| i128::from(*p)).sum();
    let levels = i128::from(now.total());
    let added = i128::from(then.total()) - levels;
    let (units, output) = (i128::from(shortfall.units), i128::from(shortfall.output));
    let months = i128::from(u32::try_from(PROFIT_MONTHS).unwrap_or(u32::MAX));
    if year <= 0 || added <= 0 || units == 0 || output == 0 || levels == 0 {
        return 0;
    }
    year / months * (added * output).min(units * levels) / (levels * output)
}

/// Kurdurmanın kazancı: `gain` gibi, ama sonraki kâra yeni seviyelerin
/// karşılanmayan talepten kârı eklenir (`new_levels_profit`). Karşılanmayan talep
/// yoksa `gain` ile aynıdır.
pub(crate) fn build_gain(
    plant: &Plant,
    (now, then): (&Holdings, &Holdings),
    firm: usize,
    (efficiency, outside_cost): (&[u32], u64),
    shortfall: Shortfall,
) -> Result<Option<u64>, CompanyError> {
    let before = part(
        profit(plant, (now, now), efficiency, outside_cost)?,
        now,
        firm,
    );
    let extra = new_levels_profit(plant, (now, then), shortfall);
    let after = part(
        profit(plant, (now, then), efficiency, outside_cost)? + extra,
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
