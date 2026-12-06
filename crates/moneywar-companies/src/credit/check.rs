//! Kredinin ayı, `credit::month` kullanılmadan (u128): taksit, borç, batış ve
//! kasa eşitliği yeniden hesaplanır.

use crate::{CompanyError, FirmReport, math::BPS};

use super::{Account, CreditRules, Ledger, Loan};

/// Bir kredinin bu ayki taksiti, `Loan::installment` kullanılmadan.
fn installment(loan: &Loan) -> u128 {
    let (p, i) = (u128::from(loan.principal), u128::from(loan.interest));
    if loan.months <= 1 {
        p + i
    } else {
        let m = u128::from(loan.months);
        p.div_ceil(m) + i.div_ceil(m)
    }
}

fn due(account: &Account) -> u128 {
    account.loans.iter().map(installment).sum()
}

fn principal(account: &Account) -> u128 {
    account.loans.iter().map(|l| u128::from(l.principal)).sum()
}

/// Firma kasasının ay boyunca eşitliği: `açılış + kalan pay + dönen + kuruluş +
/// borç = çağrı + zarar + açık artırma alımı + kurdurma + satın alma + fazla +
/// tasfiye + taksit + el konan + kapanış`.
pub(crate) fn balances(r: &FirmReport) -> bool {
    let w = u128::from;
    let (x, c) = (&r.failure, &r.credit);
    let into = w(r.opening) + w(r.kept) + w(r.returned) + w(x.founded) + w(c.borrowed);
    let out = w(r.called)
        + w(x.loss)
        + w(x.lots_bought)
        + w(r.invested)
        + w(r.bought)
        + w(r.excess)
        + w(x.liquidated)
        + w(c.principal)
        + w(c.interest)
        + w(c.seized)
        + w(r.closing);
    into == out
}

/// Bir firmanın ayı: önceki hesap, sonraki hesap, taksitten önceki kasa ve son kayıt.
fn firm_fair(
    (was, now): (&Account, &Account),
    (cash, report): (u64, &FirmReport),
    (rules, month): (&CreditRules, u32),
    coverage_bps: u32,
) -> bool {
    let w = u128::from;
    let c = &report.credit;
    let paid = w(c.principal) + w(c.interest);
    let owed = due(was);
    let paid_ok = w(c.due) == owed && paid == owed.min(w(cash));
    let claim_ok = w(c.claim) == w(c.seized) + w(c.recovered) + w(c.written_off)
        && (c.defaulted.is_none() || (now.loans.is_empty() && report.failure.bankrupt));
    let kept_ok = principal(now) + w(c.principal) + w(c.claim) == principal(was) + w(c.borrowed);
    let new: Vec<&Loan> = now.loans.iter().filter(|l| l.month == month).collect();
    let interest =
        (w(c.borrowed) * w(u64::from(rules.rate_bps)) * w(u64::from(rules.term_months) + 1))
            .div_ceil(24 * w(u64::from(BPS)));
    let loan_ok = match new.as_slice() {
        [] => c.borrowed == 0,
        [loan] => {
            loan.principal == c.borrowed
                && w(loan.interest) == interest
                && loan.months == rules.term_months
                && c.borrowed > 0
        }
        _ => false,
    };
    let older = due(now) - new.iter().map(|loan| installment(loan)).sum::<u128>();
    let income: u128 =
        now.income.iter().map(|k| w(*k)).sum::<u128>() / w(u64::from(rules.income_months));
    let first = if c.line == 0 {
        0
    } else {
        let line = w(c.line);
        let all = (line * w(u64::from(rules.rate_bps)) * w(u64::from(rules.term_months) + 1))
            .div_ceil(24 * w(u64::from(BPS)));
        let term = w(u64::from(rules.term_months));
        line.div_ceil(term) + all.div_ceil(term)
    };
    let covered =
        c.line == 0 || (older + first) * w(u64::from(coverage_bps)) <= income * w(u64::from(BPS));
    paid_ok
        && claim_ok
        && kept_ok
        && loan_ok
        && covered
        && c.borrowed <= c.line
        && w(c.outstanding) == principal(now)
        && w(c.payment) == due(now)
        && balances(report)
}

/// Kredinin ayı tutuyor mu? `cash`, taksitten önceki kasalardır; `coverages`
/// firmaların karşılaması; `pool`, sınırların aşamayacağı hazine parası.
pub(crate) fn check(
    (was, now): (&Ledger, &Ledger),
    (cash, books): (&[u64], &[FirmReport]),
    (rules, coverages): (&CreditRules, &[u32]),
    (pool, month): (u64, u32),
) -> Result<(), CompanyError> {
    let w = u128::from;
    let empty = Account::default();
    let count = books.len();
    let lengths = cash.len() == count && coverages.len() == count && now.accounts.len() == count;
    let firms_ok = lengths
        && (0..count).all(|f| {
            let pair = (was.accounts.get(f).unwrap_or(&empty), &now.accounts[f]);
            firm_fair(pair, (cash[f], &books[f]), (rules, month), coverages[f])
        });
    let sum = |of: fn(&FirmReport) -> u64| books.iter().map(|b| w(of(b))).sum::<u128>();
    let lines = sum(|b| b.credit.line);
    let outstanding: u128 = now.accounts.iter().map(principal).sum();
    let totals_ok = w(now.lent) == w(was.lent) + sum(|b| b.credit.borrowed)
        && w(now.repaid) == w(was.repaid) + sum(|b| b.credit.principal)
        && w(now.interest) == w(was.interest) + sum(|b| b.credit.interest)
        && w(now.claimed) == w(was.claimed) + sum(|b| b.credit.claim)
        && w(now.lent) == w(now.repaid) + w(now.claimed) + outstanding
        && lines <= w(pool);
    if firms_ok && totals_ok {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "devlet kredisi",
        })
    }
}
