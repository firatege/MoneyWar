//! Bir tesisin girdileri: girdi başına harcama, sipariş, kıtlık sınırı ve alımdan
//! sonraki stok ve maliyet.
//!
//! Üretim sabit oranlıdır: bir birim çıktı her girdiden türün miktarı kadar
//! kullanır, en kıt girdi üretimi sınırlar (`market::allowed`), yerine geçme yok.
//! Tek birimlik (10.000 bps) tek girdide her hesap 1.3. adımdan önceki tek ham
//! madde hesabıyla aynı sayıyı, aynı yuvarlamayla verir.

use crate::{
    CompanyError, Kind, Materials, MaterialsReport,
    kinds::Input,
    kinds::TypeRules,
    market::{self, Order},
    math::{BPS, add, ratio},
    trade::Deal,
};

/// Bir girdinin ay ortası: harcanan, kalan, eksiği ve siparişi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bin {
    pub order: Order,
    pub used: u64,
    /// Üretimden kalan.
    pub left: u64,
    /// Bu girdi üretimi sınırladıysa yapılamayan çıktı; yoksa sıfır.
    pub missing: u64,
}

/// Üretimden sonra girdi başına harcama ve sipariş. `(made, missing)` ayın
/// üretimi ve yalnız girdiler yetmediği için yapılamayan kısmıdır; `expected`
/// beklenen talep, `budget` girdilere ayrılabilen para, `prices` her girdinin
/// yerel fiyatıdır. Sipariş girdinin kendi kalan stoğuna göredir; para
/// girdilere sipariş değeriyle bölünür (`market::budgets`).
pub(crate) fn bins(
    (inputs, materials): (&[Input], &[Materials]),
    (made, missing): (u64, u64),
    (expected, budget, prices): (u64, u64, &[u64]),
    rules: &TypeRules,
) -> Result<Vec<Bin>, CompanyError> {
    let allowed = market::allowed(inputs, materials)?;
    let bins = (inputs.iter().zip(materials))
        .map(|(input, m)| {
            let used = market::used(*input, made, m.stock)?;
            let left = m.stock - used;
            let is_limit = input.allows(m.stock)? == allowed;
            let units = market::order(input.scale(expected)?, left, 0, rules)?.units;
            Ok(Bin {
                order: Order { units, budget: 0 },
                used,
                left,
                missing: if is_limit { missing } else { 0 },
            })
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let units: Vec<u64> = bins.iter().map(|bin| bin.order.units).collect();
    let budgets = market::budgets(budget, &units, prices)?;
    Ok((bins.into_iter().zip(budgets))
        .map(|(bin, budget)| Bin {
            order: Order {
                budget,
                ..bin.order
            },
            ..bin
        })
        .collect())
}

/// Kıtlıkta `i`. girdinin bir birimine ödenebilecek en yüksek fiyat: tesisin
/// fiyatından (`price`) dış girdi (`outside`) ve öbür girdilerin son
/// maliyetleriyle payı çıkınca kalan, girdinin miktarına bölünür. Tek birimlik
/// tek girdide fiyat − dış girdi.
pub(crate) fn highest(
    (price, outside): (u64, u64),
    (inputs, materials): (&[Input], &[Materials]),
    i: usize,
) -> Result<u64, CompanyError> {
    let mut rest = price.saturating_sub(outside);
    let others = (inputs.iter().zip(materials).enumerate()).filter(|(j, _)| *j != i);
    for (_, (input, m)) in others {
        rest = rest.saturating_sub(input.scale(m.cost)?);
    }
    let input = (inputs.get(i)).ok_or(CompanyError::Inconsistent("girdi yok"))?;
    match input.amount_bps {
        0 => Err(CompanyError::Inconsistent("girdi miktarı sıfır")),
        amount => ratio(rest, u64::from(BPS), amount),
    }
}

/// Alımdan sonraki girdiler ve kayıtları.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Restocked {
    pub materials: Vec<Materials>,
    pub reports: Vec<MaterialsReport>,
    /// Girdi başına `(önce, sonra, birim değeri)`: kâr ve net değer için.
    pub changes: Vec<(u64, u64, u64)>,
    /// Bütün girdilere ödenen (satıcılar ve taşıma).
    pub paid: u64,
    /// Gelecek fiyatın dayandığı birim girdi: `outside + Σ miktar_i × maliyet_i`.
    pub input_cost: u64,
}

impl Restocked {
    /// Kapanan tesisin kalan girdileri hurdaya çıkar: stok sıfırlanır, son
    /// maliyet kalır; değer kaybı kâra (zarar olarak) girer.
    pub(crate) fn scrapped(self) -> Self {
        let materials = (self.materials.iter())
            .map(|m| Materials { stock: 0, ..*m })
            .collect();
        let reports = (self.reports.iter())
            .map(|r| MaterialsReport {
                scrapped: r.closing,
                closing: 0,
                ..r.clone()
            })
            .collect();
        let changes = (self.changes.iter())
            .map(|(opening, _, value)| (*opening, 0, *value))
            .collect();
        Self {
            materials,
            reports,
            changes,
            ..self
        }
    }
}

/// Girdi başına alım stoğa eklenir; birim maliyet o girdiye ödenenden çıkar.
/// `values` girdi başına sabit birim değer, `outside` tesisin kendi dış girdi
/// bedelidir. Bütün listeler türün girdi sırasıyladır.
pub(crate) fn restock(
    (inputs, materials): (&[Input], &[Materials]),
    (bins, deals): (&[Bin], &[&Deal]),
    values: &[u64],
    outside: u64,
) -> Result<Restocked, CompanyError> {
    let count = inputs.len();
    let lengths = (materials.len(), bins.len(), deals.len(), values.len());
    if lengths != (count, count, count, count) {
        return Err(CompanyError::Inconsistent("girdi sayısı farklı"));
    }
    let mut done = Restocked {
        materials: Vec::with_capacity(count),
        reports: Vec::with_capacity(count),
        changes: Vec::with_capacity(count),
        paid: 0,
        input_cost: outside,
    };
    let each = (inputs.iter().zip(materials)).zip(bins.iter().zip(deals).zip(values));
    for ((input, opening), ((bin, deal), value)) in each {
        let spent = add(add(deal.local.paid, deal.imported.paid)?, deal.freight)?;
        let abroad = add(add(deal.abroad.paid, deal.abroad_freight)?, deal.tariff)?;
        let spent = add(spent, abroad)?;
        let bought = add(
            add(deal.local.units, deal.imported.units)?,
            deal.abroad.units,
        )?;
        let closing = restocked(opening, bin.left, bought, spent)?;
        done.reports.push(describe(
            input.good,
            opening,
            (bin, deal),
            &closing,
            *value,
        )?);
        done.paid = add(done.paid, spent)?;
        done.input_cost = add(done.input_cost, input.scale(closing.cost)?)?;
        done.changes.push((opening.stock, closing.stock, *value));
        done.materials.push(closing);
    }
    Ok(done)
}

/// Alımdan sonraki girdi. Hiç alınmadıysa son maliyet geçerli kalır.
fn restocked(
    opening: &Materials,
    left: u64,
    units: u64,
    paid: u64,
) -> Result<Materials, CompanyError> {
    Ok(Materials {
        stock: add(left, units)?,
        cost: match units {
            0 => opening.cost,
            _ => paid.div_ceil(units),
        },
    })
}

fn describe(
    good: Kind,
    opening: &Materials,
    (bin, deal): (&Bin, &Deal),
    closing: &Materials,
    value: u64,
) -> Result<MaterialsReport, CompanyError> {
    Ok(MaterialsReport {
        good,
        opening: opening.stock,
        used: bin.used,
        missing: bin.missing,
        ordered: bin.order.units,
        bought: add(
            add(deal.local.units, deal.imported.units)?,
            deal.abroad.units,
        )?,
        imported: deal.imported.units,
        cheap: deal.cheap,
        import_cost: deal.imported.paid,
        freight: deal.freight,
        abroad: deal.abroad.units,
        abroad_cheap: deal.abroad_cheap,
        abroad_cost: deal.abroad.paid,
        abroad_freight: deal.abroad_freight,
        tariff: deal.tariff,
        reason: deal.reason,
        closing: closing.stock,
        scrapped: 0,
        cost: closing.cost,
        value,
    })
}

#[cfg(test)]
mod tests;
