//! Zarar paylaşımı: ay sonunda açık ve zarar etmiş tesisin zararını sahipleri
//! seviyelerine göre kasasına öder (kurallar `failure` modülünde).

use moneywar_society::Region;

use crate::{
    Company, CompanyError, CompanyReport, Firm, FirmReport,
    company::Local,
    firm::{Owners, Reports},
    math::{add, portions, sum},
    world::try_regions,
};

use super::{Debt, FirmFailure, LossReport};

const N: usize = Region::COUNT;

/// Tesisin zararı: ay sonunda açıksa ve ayın kârı eksiyse `−kâr`, yoksa 0.
pub(crate) fn loss(company: &Company, report: &CompanyReport) -> u64 {
    if company.capacity == 0 || report.profit >= 0 {
        0
    } else {
        report.profit.unsigned_abs()
    }
}

/// Bir bütçeyle ödenen paylar: hepsine yetiyorsa tamamı, yetmiyorsa bütçenin
/// paylarla orantılı, aşağı yuvarlanmış parçaları (artan kuruş ödenmez).
pub(crate) fn pay_parts(budget: u64, parts: &[u64]) -> Result<Vec<u64>, CompanyError> {
    if sum(parts)? <= budget {
        Ok(parts.to_vec())
    } else {
        portions(budget, parts)
    }
}

/// Bir tesisin paylaşımı: yeri, firmaların payları ve kamu payı. Bağımsızların
/// payı (ve bölünmeyen kuruşlar) paylaşılmaz; tesis kendi kasasından yer.
struct Row {
    region: usize,
    plant: usize,
    firms: Vec<(usize, u64)>,
    public: u64,
}

fn rows(locals: &[Local; N], reports: &Reports, paying: &Owners) -> Result<Vec<Row>, CompanyError> {
    let mut rows = Vec::new();
    for region in 0..N {
        let plants = locals[region].facilities();
        let count = locals[region].facilities().count();
        if count != reports[region].len() || count != paying[region].len() {
            return Err(CompanyError::Inconsistent("zarar: tesis sayısı"));
        }
        for (plant, ((p, r), held)) in plants
            .zip(&reports[region])
            .zip(&paying[region])
            .enumerate()
        {
            let split = held.split(loss(&p.company, r))?;
            rows.push(Row {
                region,
                plant,
                firms: split.firms,
                public: split.public,
            });
        }
    }
    Ok(rows)
}

/// Ayın hâli: bölgeler, tesis kayıtları, firmalar ve firma kayıtları.
pub(crate) type Books = ([Local; N], Reports, Vec<Firm>, Vec<FirmReport>);

/// Ölü firmalar, hazinenin serbest parası ve iflas kuralının varlığı.
pub(crate) type Terms<'a> = (&'a [bool], u64, bool);

/// Firmanın ödemesi: tesis (satır) başına ödenen ve ödenmeyen.
fn firm_parts(
    firm: usize,
    fund: u64,
    rows: &[Row],
) -> Result<Vec<(usize, u64, u64)>, CompanyError> {
    let mine: Vec<(usize, u64)> = (rows.iter().enumerate())
        .filter_map(|(at, row)| {
            let part = row.firms.iter().find(|(f, _)| *f == firm)?.1;
            (part > 0).then_some((at, part))
        })
        .collect();
    let parts: Vec<u64> = mine.iter().map(|(_, part)| *part).collect();
    let paid = pay_parts(fund, &parts)?;
    Ok((mine.iter().zip(paid))
        .map(|((at, part), paid)| (*at, paid, part - paid))
        .collect())
}

/// Firmanın kaydı ve kasası, ödemesinden sonra; satırlara ödenen ve ödenmeyen eklenir.
fn settle_firm(
    (firm, book): (usize, &FirmReport),
    rows: &[Row],
    (firms_in, unpaid): (&mut [u64], &mut [u64]),
    (dead, bankruptcy, spare): (bool, bool, Option<bool>),
) -> Result<FirmReport, CompanyError> {
    let fund = book.closing;
    let parts = firm_parts(firm, fund, rows)?;
    let mut debts = Vec::new();
    let (mut loss, mut debt) = (0, 0);
    for (at, paid, left) in parts {
        firms_in[at] = add(firms_in[at], paid)?;
        unpaid[at] = add(unpaid[at], left)?;
        (loss, debt) = (add(loss, paid)?, add(debt, left)?);
        let row = &rows[at];
        if bankruptcy && left > 0 {
            debts.push(Debt {
                region: row.region,
                plant: row.plant,
                amount: left,
            });
        }
    }
    let bankrupt = bankruptcy && !dead && spare.unwrap_or(debt > 0);
    let left = fund - loss;
    let liquidated = if bankruptcy && (dead || bankrupt) {
        left
    } else {
        0
    };
    Ok(FirmReport {
        to_owner: add(book.to_owner, liquidated)?,
        closing: left - liquidated,
        failure: FirmFailure {
            loss,
            debt,
            bankrupt,
            debts,
            liquidated,
            ..book.failure.clone()
        },
        ..book.clone()
    })
}

/// Ayın zarar paylaşımı (kâr payları ve sermaye çağrısından sonra). `paying`,
/// kâr paylarının bölündüğü defterlerdir.
#[cfg(test)]
pub(crate) fn share(
    books: Books,
    paying: &Owners,
    terms: Terms<'_>,
) -> Result<Books, CompanyError> {
    share_with(books, paying, terms, None)
}

/// `share`; `spare` varken (girişim kuralı, §4.4) ödenemeyen pay firmayı
/// batırmaz, yalnız `spare[f]` (gecikmesi dolan firma) batar.
pub(crate) fn share_with(
    (locals, reports, firms, books): Books,
    paying: &Owners,
    (dead, free, bankruptcy): Terms<'_>,
    spare: Option<&[bool]>,
) -> Result<Books, CompanyError> {
    if firms.len() != books.len() || dead.len() != firms.len() {
        return Err(CompanyError::Inconsistent("zarar: firma sayısı"));
    }
    if (firms.iter().zip(&books)).any(|(f, b)| f.fund != b.closing) {
        return Err(CompanyError::Inconsistent("zarar: firma kasası"));
    }
    let rows = rows(&locals, &reports, paying)?;
    let (mut firms_in, mut unpaid) = (vec![0; rows.len()], vec![0; rows.len()]);
    let books = (books.iter().enumerate())
        .map(|(firm, book)| {
            let side = (firms_in.as_mut_slice(), unpaid.as_mut_slice());
            let forced = spare.map(|s| s.get(firm).copied().unwrap_or(false));
            settle_firm((firm, book), &rows, side, (dead[firm], bankruptcy, forced))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let public: Vec<u64> = rows.iter().map(|row| row.public).collect();
    let public = pay_parts(free, &public)?;
    let entries: Vec<LossReport> = (firms_in.iter().zip(&public).zip(&unpaid))
        .map(|((firms, public), unpaid)| LossReport {
            firms: *firms,
            public: *public,
            unpaid: *unpaid,
            recovered: 0,
        })
        .collect();
    let (locals, reports) = credit(locals, reports, &entries)?;
    let firms = books.iter().map(|b| Firm { fund: b.closing }).collect();
    Ok((locals, reports, firms, books))
}

/// Tesis sırasıyla (bölgeler art arda) kayıtlar: kasaya giren eklenir, kayda
/// yazılır (önceki zarar kaydıyla birleşerek).
pub(crate) fn credit(
    locals: [Local; N],
    reports: Reports,
    entries: &[LossReport],
) -> Result<([Local; N], Reports), CompanyError> {
    let mut rest = entries.iter();
    let mut pairs = locals.into_iter().zip(reports);
    let done = try_regions(|_| {
        let (local, reports) = (pairs.next()).ok_or(CompanyError::Inconsistent("zarar: bölge"))?;
        let mut plants = Vec::new();
        let mut rows = Vec::new();
        for (plant, report) in local.facilities().zip(reports) {
            let entry = rest
                .next()
                .ok_or(CompanyError::Inconsistent("zarar: kayıt"))?;
            let losses = merged(&report.losses, entry)?;
            let mut plant = plant.clone();
            plant.company.cash = add(plant.company.cash, entry.paid_in()?)?;
            rows.push(CompanyReport {
                losses,
                closing_cash: plant.company.cash,
                ..report
            });
            plants.push(plant);
        }
        Ok((local.with_facilities(plants)?, rows))
    })?;
    if rest.next().is_some() {
        return Err(CompanyError::Inconsistent("zarar: fazla kayıt"));
    }
    let (locals, reports): (Vec<_>, Vec<_>) = done.into_iter().unzip();
    let wrong = || CompanyError::Inconsistent("zarar: bölge sayısı");
    Ok((
        locals.try_into().map_err(|_| wrong())?,
        reports.try_into().map_err(|_| wrong())?,
    ))
}

fn merged(a: &LossReport, b: &LossReport) -> Result<LossReport, CompanyError> {
    Ok(LossReport {
        firms: add(a.firms, b.firms)?,
        public: add(a.public, b.public)?,
        unpaid: add(a.unpaid, b.unpaid)?,
        recovered: add(a.recovered, b.recovered)?,
    })
}

/// Paylaşımın hesabı, `share` kullanılmadan (u128): her tesise giren, kendi
/// zararının firma ve kamu paylarından fazla değil (bağımsızlar ödemez); firma kasası yetiyorsa
/// payının tamamını, yetmiyorsa (kuruş artığı dışında) bütün kasasını öder;
/// ödenmeyen borçtur ve iflas kuralında yaşayan firmayı batırır; batan ya da ölü
/// firmanın kalan kasası sahiplerine gider; kasalardan çıkan, tesislere girenle
/// eşittir; hazine serbest parasını aşmaz. Başka hiçbir sayı değişmez.
#[cfg(test)]
pub(crate) fn check(
    books: (&Books, &Books),
    paying: &Owners,
    terms: Terms<'_>,
    month: u32,
) -> Result<(), CompanyError> {
    check_with(books, paying, (terms, None), month)
}

/// `check`, `share_with`'in kuralıyla.
pub(crate) fn check_with(
    (before, after): (&Books, &Books),
    paying: &Owners,
    (terms, spare): (Terms<'_>, Option<&[bool]>),
    month: u32,
) -> Result<(), CompanyError> {
    if is_fair((before, after), paying, terms, spare) {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "zarar paylaşımı",
        })
    }
}

/// Tesislerden toplanan: firma başına pay ve pay sayısı; tesislere firmalardan
/// giren, hazineden giren, ödenmeyen.
#[derive(Default)]
struct Tally {
    owed: Vec<u128>,
    parts: Vec<u128>,
    into_plants: u128,
    public_paid: u128,
    unpaid: u128,
}

fn is_fair(
    (before, after): (&Books, &Books),
    paying: &Owners,
    (dead, free, bankruptcy): Terms<'_>,
    spare: Option<&[bool]>,
) -> bool {
    let n = before.2.len();
    if [after.2.len(), before.3.len(), after.3.len(), dead.len()] != [n; 4] {
        return false;
    }
    let Some(tally) = plants_fair((before, after), paying, n) else {
        return false;
    };
    let firms = (before.3.as_slice(), after.3.as_slice(), after.2.as_slice());
    firms_fair(firms, &tally, (dead, bankruptcy, spare)) && tally.public_paid <= u128::from(free)
}

/// Her tesise giren, kendi zararının paylarıyla uyuşur; tesiste başka hiçbir şey
/// değişmez. Firma başına paylar toplanır.
fn plants_fair(
    ((locals, reports, ..), (new_locals, new_reports, ..)): (&Books, &Books),
    paying: &Owners,
    n: usize,
) -> Option<Tally> {
    let wide = u128::from;
    let mut tally = Tally {
        owed: vec![0; n],
        parts: vec![0; n],
        ..Tally::default()
    };
    for region in 0..N {
        let old = (locals[region].facilities())
            .zip(&reports[region])
            .zip(&paying[region]);
        let new = new_locals[region].facilities().zip(&new_reports[region]);
        let count = reports[region].len();
        if old.clone().count() != count
            || paying[region].len() != count
            || new.clone().count() != count
            || new_reports[region].len() != count
        {
            return None;
        }
        for (((plant, report), held), (new_plant, new_report)) in old.zip(new) {
            let total = wide(u64::from(held.total()));
            let lost = if plant.company.capacity > 0 && report.profit < 0 {
                u128::from(report.profit.unsigned_abs())
            } else {
                0
            };
            let part = |k: u32| (lost * u128::from(k)).checked_div(total).unwrap_or(0);
            let mut taken = part(held.public_levels());
            let mut firms_part = 0u128;
            for (firm, k) in held.holders() {
                *tally.owed.get_mut(firm)? += part(k);
                *tally.parts.get_mut(firm)? += u128::from(part(k) > 0);
                taken += part(k);
                firms_part += part(k);
            }
            let entry = &new_report.losses;
            let added = wide(entry.firms) + wide(entry.public);
            tally.into_plants += wide(entry.firms);
            tally.public_paid += wide(entry.public);
            tally.unpaid += wide(entry.unpaid);
            let is_right = taken <= lost
                && wide(entry.public) <= part(held.public_levels())
                && wide(entry.firms) + wide(entry.unpaid) == firms_part
                && report.losses.is_empty()
                && wide(new_plant.company.cash) == wide(plant.company.cash) + added
                && new_report.closing_cash == new_plant.company.cash
                && new_plant.company
                    == Company {
                        cash: new_plant.company.cash,
                        ..plant.company.clone()
                    }
                && *new_report
                    == CompanyReport {
                        losses: *entry,
                        closing_cash: new_report.closing_cash,
                        ..report.clone()
                    };
            if !is_right {
                return None;
            }
        }
    }
    Some(tally)
}

/// Her firma payını kasası yettiği kadar öder; ödenmeyen borçtur, iflas
/// kuralında yaşayan firmayı batırır; batan ya da ölü firmanın kalanı tasfiye
/// edilir; kasalardan çıkan tesislere girenle, borçlar ödenmeyenle aynıdır.
fn firms_fair(
    (books, new_books, new_firms): (&[FirmReport], &[FirmReport], &[Firm]),
    tally: &Tally,
    (dead, bankruptcy, spare): (&[bool], bool, Option<&[bool]>),
) -> bool {
    let wide = u128::from;
    let each = |f: usize| {
        let (old, new) = (&books[f], &new_books[f]);
        let fund = wide(old.closing);
        let x = &new.failure;
        let (paid, debt, liquidated) = (wide(x.loss), wide(x.debt), wide(x.liquidated));
        let paid_ok = if tally.owed[f] <= fund {
            paid == tally.owed[f]
        } else {
            paid <= fund && paid + tally.parts[f] >= fund
        };
        let forced = spare.map(|s| s.get(f).copied().unwrap_or(false));
        let bankrupt = bankruptcy && !dead[f] && forced.unwrap_or(debt > 0);
        let liquidates = bankruptcy && (dead[f] || bankrupt);
        let debts: u128 = x.debts.iter().map(|d| wide(d.amount)).sum();
        paid_ok
            && paid + debt == tally.owed[f]
            && x.bankrupt == bankrupt
            && liquidated == if liquidates { fund - paid } else { 0 }
            && wide(new.closing) + paid + liquidated == fund
            && wide(new.to_owner) == wide(old.to_owner) + liquidated
            && new_firms[f].fund == new.closing
            && debts == if bankruptcy { debt } else { 0 }
            && *new
                == FirmReport {
                    to_owner: new.to_owner,
                    closing: new.closing,
                    failure: FirmFailure {
                        loss: x.loss,
                        debt: x.debt,
                        bankrupt: x.bankrupt,
                        debts: x.debts.clone(),
                        liquidated: x.liquidated,
                        ..old.failure.clone()
                    },
                    ..old.clone()
                }
    };
    let paid: u128 = new_books.iter().map(|b| wide(b.failure.loss)).sum();
    let debts: u128 = new_books.iter().map(|b| wide(b.failure.debt)).sum();
    (0..books.len()).all(each) && paid == tally.into_plants && debts == tally.unpaid
}
