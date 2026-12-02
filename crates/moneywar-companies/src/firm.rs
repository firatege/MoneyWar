//! Firmalar: tesislerin sahibi ve yatırım kasası.
//!
//! D0'da kasa yalnız birikir; hiçbir şeye harcanmaz. Kâr payı bugün de
//! ekonomiden çıktığı için firmalar oyunu değiştirmez.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, PlantReport,
    math::{BPS, add, mul, share},
    rules::FirmRules,
    world::try_regions,
};

/// Bir firmanın yatırım kasası.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Firm {
    /// Yatırım kasası (kuruş).
    pub fund: u64,
}

/// Bölge başına, tesis sırasıyla sahibi olan firma; `None`, bağımsız sahip.
pub(crate) type Owners = [Vec<Option<usize>>; Region::COUNT];

/// Firmanın bir ayı. `opening + kept = excess + closing`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FirmReport {
    /// Ay başındaki kasa.
    pub opening: u64,
    /// Ay sonunda sahip olduğu tesisler.
    pub plants: u32,
    /// Tesislerinin kâr payı.
    pub payouts: u64,
    /// Kâr payından kasada kalan.
    pub kept: u64,
    /// Tesislerinin bu ayki bütün giderleri: maaş, girdi ve ham madde.
    pub costs: u64,
    /// Sınırı aşan kasadan sahibine giden.
    pub excess: u64,
    /// Sahibine giden bütün para: kâr payının kalmayan kısmı ve `excess`.
    pub to_owner: u64,
    /// Ay sonundaki kasa.
    pub closing: u64,
}

/// Firma hesabının bir tesisten gördüğü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlantPay {
    pub payout: u64,
    /// Maaş, dış girdi ve ham madde alımı.
    pub costs: u64,
    /// Bu ay bağımsız sahip dış parayla devraldı.
    pub taken_over: bool,
}

pub(crate) type Pays = [Vec<PlantPay>; Region::COUNT];

/// Tesis kayıtlarından firma hesabının gördükleri.
pub(crate) fn pays(plants: &[Vec<PlantReport>; Region::COUNT]) -> Result<Pays, CompanyError> {
    let pay = |plant: &PlantReport| -> Result<PlantPay, CompanyError> {
        let company = &plant.company;
        Ok(PlantPay {
            payout: company.payout,
            costs: add(add(company.wages, company.inputs)?, company.purchases)?,
            taken_over: company.injection > 0,
        })
    };
    try_regions(|region| plants[region.index()].iter().map(pay).collect())
}

/// İlk sahipler: firma `i`, `k`. tesislerden `(i + k × kayma) mod 7`. bölgedekinin.
pub(crate) fn first_owners(rules: Option<&FirmRules>, plants: usize) -> Owners {
    const N: usize = Region::COUNT;
    std::array::from_fn(|region| {
        (0..plants)
            .map(|k| {
                // Kayma 1–6 ve 7 asal olduğundan bir firmanın tesisleri ayrı bölgelerdedir.
                rules.map(|r| (region + N - (k * r.shift as usize) % N) % N)
            })
            .collect()
    })
}

/// Bu ay bağımsız sahibin devraldığı tesisler firmanın olmaktan çıkar.
pub(crate) fn after_takeovers(owners: &Owners, plants: &Pays) -> Result<Owners, CompanyError> {
    if owners.iter().zip(plants).any(|(o, p)| o.len() != p.len()) {
        return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
    }
    Ok(std::array::from_fn(|region| {
        (owners[region].iter().zip(&plants[region]))
            .map(|(owner, plant)| owner.filter(|_| !plant.taken_over))
            .collect()
    }))
}

/// Firmanın tesislerinden gelen: tesis sayısı, kâr payı, kalan ve gider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Income {
    plants: u32,
    payouts: u64,
    kept: u64,
    costs: u64,
}

fn incomes(
    count: usize,
    owners: &Owners,
    plants: &Pays,
    keep_bps: u32,
) -> Result<Vec<Income>, CompanyError> {
    let owned = || {
        (owners.iter().zip(plants))
            .flat_map(|(owners, pays)| owners.iter().zip(pays))
            .filter_map(|(owner, pay)| owner.map(|firm| (firm, pay)))
    };
    if owners.iter().zip(plants).any(|(o, p)| o.len() != p.len()) {
        return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
    }
    if owned().any(|(firm, _)| firm >= count) {
        return Err(CompanyError::Inconsistent(
            "tesisin sahibi olmayan bir firma",
        ));
    }
    (0..count)
        .map(|firm| {
            (owned().filter(|(owner, _)| *owner == firm)).try_fold(
                Income::default(),
                |sum, (_, pay)| {
                    Ok(Income {
                        plants: sum.plants + 1,
                        payouts: add(sum.payouts, pay.payout)?,
                        kept: add(sum.kept, share(pay.payout, keep_bps)?)?,
                        costs: add(sum.costs, pay.costs)?,
                    })
                },
            )
        })
        .collect()
}

/// Ayın kâr paylarını firmalara ve sahiplerine dağıtır.
pub(crate) fn settle(
    firms: &[Firm],
    owners: &Owners,
    plants: &Pays,
    rules: &FirmRules,
) -> Result<(Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let incomes = incomes(firms.len(), owners, plants, rules.keep_bps)?;
    let reports = (firms.iter().zip(&incomes))
        .map(|(firm, income)| {
            let fund = add(firm.fund, income.kept)?;
            let cap = mul(income.costs, u64::from(rules.cap_months))?;
            let excess = fund.saturating_sub(cap) / u64::from(rules.cap_payout_months);
            Ok(FirmReport {
                opening: firm.fund,
                plants: income.plants,
                payouts: income.payouts,
                kept: income.kept,
                costs: income.costs,
                excess,
                to_owner: add(income.payouts - income.kept, excess)?,
                closing: fund - excess,
            })
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let next = reports.iter().map(|r| Firm { fund: r.closing }).collect();
    Ok((next, reports))
}

/// Firma hesabı. Sahiplik ve her sayı, `settle`'ın yardımcıları kullanılmadan
/// geçen ayın sahiplerinden ve tesis kayıtlarından yeniden hesaplanır.
pub(crate) fn check(
    firms: &[Firm],
    (before, owners): (&Owners, &Owners),
    plants: &Pays,
    reports: &[FirmReport],
    rules: Option<&FirmRules>,
    month: u32,
) -> Result<(), CompanyError> {
    let broken = |book| CompanyError::BooksBroken {
        region: "firmalar",
        month,
        book,
    };
    let lengths = (before.iter().zip(owners).zip(plants))
        .all(|((a, b), c)| a.len() == c.len() && b.len() == c.len());
    if !lengths || reports.len() != firms.len() {
        return Err(broken("firma ve tesis sayısı"));
    }
    let plants_of =
        |region: usize| (before[region].iter().zip(&owners[region])).zip(&plants[region]);
    let owners_ok = (0..Region::COUNT)
        .flat_map(plants_of)
        .all(|((old, new), pay)| *new == if pay.taken_over { None } else { *old });
    if !owners_ok {
        return Err(broken("tesislerin sahibi"));
    }
    let Some(rules) = rules else {
        return if firms.is_empty() {
            Ok(())
        } else {
            Err(broken("firma kuralı"))
        };
    };
    for (id, (firm, r)) in firms.iter().zip(reports).enumerate() {
        let mine: Vec<&PlantPay> = (0..Region::COUNT)
            .flat_map(plants_of)
            .filter(|((_, owner), _)| **owner == Some(id))
            .map(|(_, pay)| pay)
            .collect();
        let total = |of: fn(&PlantPay) -> u64| mine.iter().map(|p| u128::from(of(p))).sum::<u128>();
        let kept: u128 = (mine.iter())
            .map(|p| u128::from(p.payout) * u128::from(rules.keep_bps) / u128::from(BPS))
            .sum();
        let fund = u128::from(firm.fund) + kept;
        let cap = total(|p| p.costs) * u128::from(rules.cap_months);
        let excess = fund.saturating_sub(cap) / u128::from(rules.cap_payout_months);
        let expected = (
            u128::from(firm.fund),
            mine.len() as u128,
            total(|p| p.payout),
            kept,
            total(|p| p.costs),
            excess,
            total(|p| p.payout) - kept + excess,
            fund - excess,
        );
        let seen = (
            u128::from(r.opening),
            u128::from(r.plants),
            u128::from(r.payouts),
            u128::from(r.kept),
            u128::from(r.costs),
            u128::from(r.excess),
            u128::from(r.to_owner),
            u128::from(r.closing),
        );
        if seen != expected {
            return Err(broken("firma kasası"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
