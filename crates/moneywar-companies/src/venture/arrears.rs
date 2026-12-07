//! Zarar payı gecikmesi (`docs/firm-moves-plan.md` §4.4, karar 7). Kural
//! varken ödenemeyen zarar payı firmayı o ay batırmaz (`failure::loss`, `spare`);
//! firmanın tesise borcu olur. Ay sonunda firma borçlarını kasasından (yedek
//! dahil; yükümlülüktür) en eskiden başlayarak öder. Borç `missed_months` ay
//! üst üste kalırsa ya da varlığını aşarsa firma gelecek ay batar (`doomed`).

use crate::{CompanyError, Debt, FirmReport, math::add};

use super::{Arrear, ArrearReport};

/// Bir tesise ödenen gecikmiş zarar payı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Payment {
    pub firm: usize,
    pub region: usize,
    pub plant: usize,
    pub amount: u64,
}

/// Ayın gecikme hesabının sonucu: firma başına yeni defter, ödemeler ve kayıt.
pub(crate) type Settled = (Vec<Arrear>, Vec<Payment>, Vec<ArrearReport>);

fn total(debts: &[Debt]) -> Result<u64, CompanyError> {
    debts.iter().try_fold(0, |sum, d| add(sum, d.amount))
}

/// Bir firmanın ayı: eski borçlar, bu ayın ödenmeyen payları (`books`'taki
/// `failure.debts`), ödeme ve sayaç. Ölü ya da bu ay batan firmanın gecikmesi
/// silinir (alacak açık artırmaya kalır).
fn one(
    firm: usize,
    (was, book): (Option<&Arrear>, &FirmReport),
    (alive, assets, missed_months): (bool, u64, u32),
) -> Result<(Arrear, Vec<Payment>, Option<ArrearReport>), CompanyError> {
    if !alive || book.failure.bankrupt {
        return Ok((Arrear::default(), Vec::new(), None));
    }
    let old = was.map_or(&[][..], |a| a.owed.as_slice());
    let new = total(&book.failure.debts)?;
    let mut fund = book.closing;
    let mut owed = Vec::new();
    let mut payments = Vec::new();
    for debt in old.iter().chain(&book.failure.debts) {
        let pay = debt.amount.min(fund);
        fund -= pay;
        if pay > 0 {
            payments.push(Payment {
                firm,
                region: debt.region,
                plant: debt.plant,
                amount: pay,
            });
        }
        if debt.amount > pay {
            owed.push(Debt {
                amount: debt.amount - pay,
                ..*debt
            });
        }
    }
    let left = total(&owed)?;
    let missed = if left > 0 {
        was.map_or(0, |a| a.missed).saturating_add(1)
    } else {
        0
    };
    let doomed = left > 0 && (missed >= missed_months || left > assets);
    let paid = book.closing - fund;
    let report = (new > 0 || paid > 0 || left > 0).then_some(ArrearReport {
        firm,
        new,
        paid,
        owed: left,
        missed,
        doomed,
    });
    let next = Arrear {
        owed,
        missed,
        doomed,
    };
    Ok((next, payments, report))
}

/// Bütün firmaların ayı (`one`), firma sırasıyla. `alive`: ay sonunda yaşayan
/// firma; `assets`: firmanın varlığı (`credit::month::assets` gibi).
pub(crate) fn settle(
    arrears: &[Arrear],
    books: &[FirmReport],
    (alive, assets): (&[bool], &[u64]),
    missed_months: u32,
) -> Result<Settled, CompanyError> {
    let mut next = Vec::with_capacity(books.len());
    let mut payments = Vec::new();
    let mut reports = Vec::new();
    for (firm, book) in books.iter().enumerate() {
        let is_alive = alive.get(firm).copied().unwrap_or(false);
        let worth = assets.get(firm).copied().unwrap_or(0);
        let at = (arrears.get(firm), book);
        let (arrear, paid, report) = one(firm, at, (is_alive, worth, missed_months))?;
        next.push(arrear);
        payments.extend(paid);
        reports.extend(report);
    }
    Ok((next, payments, reports))
}
