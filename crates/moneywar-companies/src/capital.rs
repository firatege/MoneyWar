//! Sermaye çağrısı: kasası bitmiş ama fiyatı maliyetini karşılayan tesisi
//! sahipleri yeniden işletir. Yalnız pazar fiyatı kuralında (`market_price`);
//! kural yokken hiçbir şey değişmez. Kural koddan önce
//! `docs/company-rivals-plan.md` ("Kasa tuzağı ve pazar fiyatının açılması")
//! dosyasına yazıldı.
//!
//! Ay sonunda, kâr paylarından sonra:
//!
//! - **Çağrı:** açık tesis bu ay kasa sınırındaydı (`CashLimit`), ay zarar
//!   etmedi, gelecek ayın pazar fiyatı birim maliyetini (çekirdek kadro dahil)
//!   karşılıyor. Çağrı, talebin istediği işlerin (en çok iş yerleri kadar)
//!   `start_cash_months` aylık maaşının kasadan eksiği: yeniden kurulan tesisin
//!   açılış kasasıyla aynı ölçü.
//! - **Bölüşüm:** kâr payıyla aynı defter ve aynı kural (`Holdings::split`):
//!   her firma kendi tabanını, bağımsız sahipler kalanı. Firma, bütün
//!   çağrılardaki payının toplamı ay sonu kasasına yetiyorsa hepsini öder,
//!   yetmiyorsa hiçbirini (sıraya bakmayan kural). Bağımsız pay dışarıdan gelir
//!   (bağımsız kuruluş gibi). Devletin payı ödenmez (devlet sahibi olarak çağrıya
//!   katılmaz); bütün seviyeleri firmalarda olan tesiste bölünmeyen kalan da
//!   gelmez.
//! - Para yoktan var olmaz: tesisin kasasına girenin her kuruşu bir firmanın
//!   kasasından ya da bağımsız sahiplerin dış hesabından çıkar (`check`).

use moneywar_society::Region;

use crate::{
    Company, CompanyError, CompanyReport, CompanyRules, Decision, Firm, FirmReport,
    company::Local,
    firm::{Owners, Reports},
    math::{add, mul},
    world::try_regions,
};

const N: usize = Region::COUNT;

/// Bölge başına, tesis sırasıyla çağrılar (kuruş; çağrı yoksa 0).
pub(crate) type Calls = [Vec<u64>; N];

/// Bir tesise gelen: firmalardan ve dışarıdan (bağımsız sahipler).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Answer {
    pub firms: u64,
    pub outside: u64,
}

/// Bölge başına, tesis sırasıyla gelenler.
pub(crate) type Answers = [Vec<Answer>; N];

/// Tesisin çağrısı (yukarıya bakın). `company`, kâr paylarından sonraki ay sonu
/// hâlidir; `report` aynı ayın kaydı.
pub(crate) fn call(
    company: &Company,
    report: &CompanyReport,
    rules: &CompanyRules,
) -> Result<u64, CompanyError> {
    let is_stuck = rules.market_price.is_some()
        && company.capacity > 0
        && report.decision == Decision::CashLimit
        && report.profit >= 0
        && report.unit_cost > 0
        && report.next_price >= report.unit_cost;
    if !is_stuck {
        return Ok(0);
    }
    let jobs = report.needed_jobs.min(company.capacity);
    let target = mul(mul(jobs, report.wage)?, u64::from(rules.start_cash_months))?;
    Ok(target.saturating_sub(company.cash))
}

/// Bütün tesislerin çağrıları.
pub(crate) fn calls(
    locals: &[Local; N],
    reports: &Reports,
    rules: &CompanyRules,
) -> Result<Calls, CompanyError> {
    try_regions(|region| {
        let i = region.index();
        if locals[i].facilities().count() != reports[i].len() {
            return Err(CompanyError::Inconsistent("çağrı: tesis sayısı"));
        }
        (locals[i].facilities().zip(&reports[i]))
            .map(|(plant, report)| call(&plant.company, report, rules))
            .collect()
    })
}

/// Firmaların çağrıları karşılaması ve tesislere gelenler. `firms` ve
/// `reports`, kâr paylarından sonraki firma kasaları ve kayıtlarıdır.
pub(crate) fn answer(
    (firms, reports): (Vec<Firm>, Vec<FirmReport>),
    owners: &Owners,
    calls: &Calls,
) -> Result<(Vec<Firm>, Vec<FirmReport>, Answers), CompanyError> {
    if firms.len() != reports.len() {
        return Err(CompanyError::Inconsistent("çağrı: firma sayısı"));
    }
    let mut owed = vec![0; firms.len()];
    for (held, call) in owners.iter().flatten().zip(calls.iter().flatten()) {
        for (firm, part) in held.split(*call)?.firms {
            let slot = owed
                .get_mut(firm)
                .ok_or(CompanyError::Inconsistent("çağrı: firma"))?;
            *slot = add(*slot, part)?;
        }
    }
    let pays: Vec<bool> = (reports.iter().zip(&owed))
        .map(|(r, o)| *o <= r.closing)
        .collect();
    let answers = try_regions(|region| {
        let i = region.index();
        if owners[i].len() != calls[i].len() {
            return Err(CompanyError::Inconsistent("çağrı: defter sayısı"));
        }
        (owners[i].iter().zip(&calls[i]))
            .map(|(held, call)| {
                let split = held.split(*call)?;
                let firms = (split.firms.iter())
                    .filter(|(firm, _)| pays.get(*firm).copied().unwrap_or(false))
                    .try_fold(0, |sum, (_, part)| add(sum, *part))?;
                Ok(Answer {
                    firms,
                    outside: split.independent,
                })
            })
            .collect::<Result<Vec<_>, CompanyError>>()
    })?;
    let reports = (reports.into_iter().zip(owed).zip(&pays))
        .map(|((r, owed), pays)| {
            let called = if *pays { owed } else { 0 };
            FirmReport {
                called,
                closing: r.closing - called,
                ..r
            }
        })
        .collect::<Vec<_>>();
    let firms = reports.iter().map(|r| Firm { fund: r.closing }).collect();
    Ok((firms, reports, answers))
}

/// Gelenler tesislerin kasasına ve kayıtlarına girer.
pub(crate) fn apply(
    locals: [Local; N],
    reports: Reports,
    answers: &Answers,
) -> Result<([Local; N], Reports), CompanyError> {
    if answers.iter().flatten().all(|a| *a == Answer::default()) {
        return Ok((locals, reports));
    }
    let mut pairs = locals.into_iter().zip(reports).zip(answers);
    let applied = try_regions(|_| {
        let ((local, reports), answers) =
            (pairs.next()).ok_or(CompanyError::Inconsistent("çağrı: bölge sayısı"))?;
        let mut plants = Vec::new();
        let mut rows = Vec::new();
        for ((plant, report), got) in local.facilities().zip(reports).zip(answers) {
            let money = add(got.firms, got.outside)?;
            let mut plant = plant.clone();
            plant.company.cash = add(plant.company.cash, money)?;
            rows.push(CompanyReport {
                capital: money,
                capital_outside: got.outside,
                closing_cash: plant.company.cash,
                ..report
            });
            plants.push(plant);
        }
        if rows.len() != answers.len() {
            return Err(CompanyError::Inconsistent("çağrı: tesis sayısı"));
        }
        Ok((local.with_facilities(plants)?, rows))
    })?;
    let (locals, reports): (Vec<_>, Vec<_>) = applied.into_iter().unzip();
    let wrong = || CompanyError::Inconsistent("çağrı: bölge sayısı");
    Ok((
        locals.try_into().map_err(|_| wrong())?,
        reports.try_into().map_err(|_| wrong())?,
    ))
}

/// Ay sonu durumu: tesisler, kayıtları, firmalar ve firma kayıtları.
pub(crate) type Side<'a> = (&'a [Local; N], &'a Reports, &'a [Firm], &'a [FirmReport]);

/// Çağrıların hesabı, `call`/`answer`/`apply` kullanılmadan (u128):
/// tesisin kasasına giren, firmaların payı ile bağımsız payın toplamıdır; firma
/// kasasından çıkan, ödediği payların toplamıdır ve kasası yetiyordu; başka
/// hiçbir sayı değişmedi.
pub(crate) fn check(
    (before, after): (Side<'_>, Side<'_>),
    owners: &Owners,
    rules: &CompanyRules,
    month: u32,
) -> Result<(), CompanyError> {
    let broken = CompanyError::BooksBroken {
        region: "firmalar",
        month,
        book: "sermaye çağrısı",
    };
    if is_fair((before, after), owners, rules) {
        Ok(())
    } else {
        Err(broken)
    }
}

/// Bir tesisin çağrısı, yeniden yazıldı.
fn wanted(company: &Company, report: &CompanyReport, rules: &CompanyRules) -> u128 {
    let stuck = rules.market_price.is_some()
        && company.capacity > 0
        && matches!(report.decision, Decision::CashLimit)
        && report.profit >= 0
        && report.unit_cost > 0
        && report.next_price >= report.unit_cost;
    if !stuck {
        return 0;
    }
    let target = u128::from(report.needed_jobs.min(company.capacity))
        * u128::from(report.wage)
        * u128::from(rules.start_cash_months);
    target.saturating_sub(u128::from(company.cash))
}

fn is_fair(
    ((locals, reports, firms, books), (new_locals, new_reports, new_firms, new_books)): (
        Side<'_>,
        Side<'_>,
    ),
    owners: &Owners,
    rules: &CompanyRules,
) -> bool {
    let n = firms.len();
    if [new_firms.len(), books.len(), new_books.len()] != [n; 3] {
        return false;
    }
    // Her tesisin çağrısı ve firma başına payların toplamı.
    let mut rows = Vec::new();
    let mut owed = vec![0u128; n];
    for i in 0..N {
        let plants = locals[i].facilities().zip(&reports[i]).zip(&owners[i]);
        if locals[i].facilities().count() != reports[i].len() || reports[i].len() != owners[i].len()
        {
            return false;
        }
        for ((plant, report), held) in plants {
            let call = wanted(&plant.company, report, rules);
            let total = u128::from(held.total());
            let part = |k: u32| (call * u128::from(k)).checked_div(total).unwrap_or(0);
            let mut taken = part(held.public_levels());
            let mut parts = Vec::new();
            for (firm, k) in held.holders() {
                let Some(slot) = owed.get_mut(firm) else {
                    return false;
                };
                *slot += part(k);
                taken += part(k);
                parts.push((firm, part(k)));
            }
            let outside = if held.independent_levels() > 0 {
                call - taken
            } else {
                0
            };
            rows.push((parts, outside));
        }
    }
    let pays: Vec<bool> = (0..n)
        .map(|f| owed[f] <= u128::from(books[f].closing))
        .collect();
    let firms_ok = (0..n).all(|f| {
        let called = if pays[f] { owed[f] } else { 0 };
        let (old, new) = (&books[f], &new_books[f]);
        u128::from(new.called) == called
            && u128::from(new.closing) + called == u128::from(old.closing)
            && new_firms[f].fund == new.closing
            && *new
                == FirmReport {
                    called: new.called,
                    closing: new.closing,
                    ..old.clone()
                }
    });
    let flat = |r: &Reports| r.iter().flatten().cloned().collect::<Vec<_>>();
    let (old_rows, new_rows) = (flat(reports), flat(new_reports));
    let old_plants: Vec<_> = locals.iter().flat_map(Local::facilities).collect();
    let new_plants: Vec<_> = new_locals.iter().flat_map(Local::facilities).collect();
    if [old_rows.len(), new_rows.len(), new_plants.len()] != [rows.len(); 3]
        || old_plants.len() != rows.len()
    {
        return false;
    }
    let plants_ok = (rows.iter().enumerate()).all(|(at, (parts, outside))| {
        let firms: u128 = (parts.iter())
            .filter(|(f, _)| pays.get(*f).copied().unwrap_or(false))
            .map(|(_, p)| *p)
            .sum();
        let money = firms + outside;
        let (old, new) = (&old_rows[at], &new_rows[at]);
        let (was, now) = (&old_plants[at].company, &new_plants[at].company);
        u128::from(new.capital) == money
            && u128::from(new.capital_outside) == *outside
            && u128::from(now.cash) == u128::from(was.cash) + money
            && new.closing_cash == now.cash
            && *now
                == Company {
                    cash: now.cash,
                    ..was.clone()
                }
            && *new
                == CompanyReport {
                    capital: new.capital,
                    capital_outside: new.capital_outside,
                    closing_cash: new.closing_cash,
                    ..old.clone()
                }
    });
    firms_ok && plants_ok
}

#[cfg(test)]
mod tests;
