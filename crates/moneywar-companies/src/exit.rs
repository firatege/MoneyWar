//! Kasası biten tesisin kapanması.
//!
//! Kasası en küçük kadronun maaşına yetmeyen tesis, bölgede ayakta kalan bir
//! rakibi varsa ay sonunda kapanır: malı ve ham maddesi silinir, iş yerleri bir
//! süre satılık kalır (`sale`), işçileri ve müşterileri bölgede kalır. Kalan
//! parası sahibine gider: firmanınsa aynı ay firmanın kasasına girer
//! (`FirmReport::recovered`), bağımsız sahibinse oyundan çıkar (`to_outside`). Bölgenin
//! bütün tesisleri aynı ay batarsa hiçbiri kapanmaz; onları eskisi gibi yeni
//! sahip devralır. Böylece hiçbir bölge tesissiz kalmaz ve sıra ya da numara
//! kullanılmaz.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, Firm, FirmReport, FoodRules,
    company::{Local, Plant},
    firm::Owners,
    math::{add, mul},
};

/// Kapanan bir tesis ve onunla birlikte oyundan çıkanlar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Closed {
    pub region: usize,
    /// Tesisin o ayki sırası.
    pub plant: usize,
    /// Sahibi olan firma; `None`, bağımsız sahip.
    pub firm: Option<usize>,
    /// Tesisin son hâli. Kasası sahibine gider; malı ve ham maddesi silinir, iş
    /// yerleri satılığa çıkar; işçileri bölgede kalır, müşteri puanı rakiplerine
    /// geçer.
    pub state: Plant,
    /// Bağımsız sahibe giden kasa: oyundan çıkar. Firmanın tesisiyse sıfırdır;
    /// kasa firmanın kasasına girer.
    pub to_outside: u64,
}

/// Tesisin kasası en küçük kadronun bu ayki maaşına yetmiyor mu? Yapımı ya da
/// firmadan gelen payı süren tesis kapanmaz; o para kaybolmamalıdır.
fn is_broke(plant: &Plant, wage: u64, rules: &FoodRules) -> Result<bool, CompanyError> {
    let company = &plant.company;
    let is_building = company.project.is_some() || company.grant.is_some();
    Ok(!is_building && company.cash < mul(company.min_crew(rules)?, wage)?)
}

/// Bir bölgede kapanacak tesislerin sıraları. `wages`, tesislerin bu ay ödediği
/// maaşlardır.
fn broke(plants: &[Plant], wages: &[u64], rules: &FoodRules) -> Result<Vec<usize>, CompanyError> {
    if !rules.closes_broke {
        return Ok(Vec::new());
    }
    if plants.len() != wages.len() {
        return Err(CompanyError::Inconsistent("maaşı bilinmeyen tesis"));
    }
    let mut found = Vec::new();
    for (at, (plant, wage)) in plants.iter().zip(wages).enumerate() {
        if is_broke(plant, *wage, rules)? {
            found.push(at);
        }
    }
    // Hepsi battıysa bölge tesissiz kalırdı.
    Ok(if found.len() < plants.len() {
        found
    } else {
        Vec::new()
    })
}

/// Batan tesisleri bölgelerden ve sahiplik listesinden çıkarır.
pub(crate) fn close(
    locals: [Local; Region::COUNT],
    owners: &Owners,
    wages: &[Vec<u64>; Region::COUNT],
    rules: &[&FoodRules; Region::COUNT],
) -> Result<([Local; Region::COUNT], Owners, Vec<Closed>), CompanyError> {
    let mut closed = Vec::new();
    let mut kept_owners = owners.clone();
    let mut kept_locals = Vec::with_capacity(Region::COUNT);
    for (region, local) in locals.into_iter().enumerate() {
        let gone = broke(&local.plants, &wages[region], rules[region])?;
        if owners[region].len() != local.plants.len() {
            return Err(CompanyError::Inconsistent("sahipsiz tesis"));
        }
        let (mut plants, mut firms) = (Vec::new(), Vec::new());
        for (at, (plant, firm)) in local.plants.into_iter().zip(&owners[region]).enumerate() {
            if gone.contains(&at) {
                closed.push(Closed {
                    region,
                    plant: at,
                    firm: *firm,
                    to_outside: if firm.is_some() {
                        0
                    } else {
                        plant.company.cash
                    },
                    state: plant,
                });
            } else {
                plants.push(plant);
                firms.push(*firm);
            }
        }
        kept_owners[region] = firms;
        kept_locals.push(Local { plants, ..local });
    }
    let locals = kept_locals
        .try_into()
        .map_err(|_| CompanyError::Inconsistent("bölge sayısı değişti"))?;
    Ok((locals, kept_owners, closed))
}

/// Firmanın kapanan tesislerinden kasasına dönen para.
fn recovered(firm: usize, closed: &[Closed]) -> Result<u64, CompanyError> {
    (closed.iter())
        .filter(|gone| gone.firm == Some(firm))
        .try_fold(0, |sum, gone| add(sum, gone.state.company.cash))
}

/// Kapanan firma tesislerinin kalan kasası aynı ay firmanın kasasına girer.
pub(crate) fn credit(
    firms: &[Firm],
    reports: &[FirmReport],
    closed: &[Closed],
) -> Result<(Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let stray = (closed.iter()).any(|gone| gone.firm.is_some_and(|firm| firm >= firms.len()));
    if stray || firms.len() != reports.len() {
        return Err(CompanyError::Inconsistent("kapanan tesisin firması yok"));
    }
    let mut funds = Vec::with_capacity(firms.len());
    let mut books = Vec::with_capacity(reports.len());
    for (id, (firm, report)) in firms.iter().zip(reports).enumerate() {
        let back = recovered(id, closed)?;
        funds.push(Firm {
            fund: add(firm.fund, back)?,
        });
        books.push(FirmReport {
            recovered: back,
            closing: add(report.closing, back)?,
            ..report.clone()
        });
    }
    Ok((funds, books))
}

/// Kapanan tesislerin kasası, `credit` kullanılmadan: firmanınsa tamamı o
/// firmanın kasasına ve kaydına girer, bağımsız sahibinse tamamı oyundan çıkar.
pub(crate) fn check(
    (before, after): (&[Firm], &[Firm]),
    reports: &[FirmReport],
    closed: &[Closed],
    month: u32,
) -> Result<(), CompanyError> {
    let back = |firm: usize| -> u128 {
        (closed.iter())
            .filter(|gone| gone.firm == Some(firm))
            .map(|gone| u128::from(gone.state.company.cash))
            .sum()
    };
    let owners = closed.iter().all(|gone| match gone.firm {
        Some(firm) => firm < before.len() && gone.to_outside == 0,
        None => gone.to_outside == gone.state.company.cash,
    });
    let funds = before.len() == after.len()
        && before.len() == reports.len()
        && (before.iter().zip(after).zip(reports).enumerate()).all(|(id, ((old, new), r))| {
            u128::from(old.fund) + back(id) == u128::from(new.fund)
                && u128::from(r.recovered) == back(id)
                && r.closing == new.fund
        });
    if owners && funds {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "kapanan tesisin kasası",
        })
    }
}

#[cfg(test)]
mod tests;
