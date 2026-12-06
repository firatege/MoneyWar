//! Kredinin ayı (kurallar `credit` modülünde): taksitler ve batma, kredi
//! sınırları, işler için sınırın kasaya eklenmesi ve işlerden sonra borcun
//! yazılması.

use moneywar_society::Region;

use crate::{
    CompanyError, CompanyRules, Firm, FirmReport, FirmRules,
    company::Local,
    firm::Owners,
    math::{add, mul, portions},
    purchase::Books,
};

use super::{Account, CreditRules, DefaultCause, FirmCredit, Ledger, Loan, coverage, line};

const N: usize = Region::COUNT;

/// Her firmanın varlığı: tuttuğu seviyelerin defter değerindeki payı (tesis
/// kasası, mal, ham madde, var olan iş yerleri; aşağı), yolda yapımlarının iş
/// yerleri değeri ve ödenmiş ama başlamamış yapım ve kuruluş parası.
pub(crate) fn assets(
    (locals, owners): (&[Local; N], &Owners),
    books: &Books,
    count: usize,
) -> Result<Vec<u64>, CompanyError> {
    let mut worth = vec![0u128; count];
    for r in 0..N {
        let plants = locals[r].facilities().zip(&owners[r]).zip(&books[r]);
        for ((plant, held), book) in plants {
            let c = &plant.company;
            let goods = add(mul(c.stock, book.stock)?, book.materials(plant)?)?;
            let value = u128::from(add(add(c.cash, goods)?, mul(c.capacity, book.place)?)?);
            let total = u128::from(held.total());
            for (firm, slot) in worth.iter_mut().enumerate() {
                let k = u128::from(held.levels_of(firm));
                if let Some(part) = (value * k).checked_div(total) {
                    *slot += part;
                }
                let project = c.project.filter(|p| p.firm == Some(firm));
                *slot += project.map_or(0, |p| u128::from(p.places) * u128::from(book.place));
                *slot += c
                    .grant
                    .filter(|g| g.firm == firm)
                    .map_or(0, |g| u128::from(g.money));
                let founding = c.founding.filter(|f| f.firm == Some(firm));
                *slot += founding.map_or(0, |f| u128::from(f.money));
            }
        }
    }
    Ok(worth
        .into_iter()
        .map(|w| u64::try_from(w).unwrap_or(u64::MAX))
        .collect())
}

/// Taksitin dağılımı: önce en eski kredi, kredide önce faiz. Dönen: kalan
/// krediler (bitenler düşer), ödenen anapara ve faiz.
pub(crate) fn allot(loans: &[Loan], budget: u64) -> Result<(Vec<Loan>, u64, u64), CompanyError> {
    let mut sorted = loans.to_vec();
    sorted.sort_by_key(|loan| loan.month);
    let (mut left, mut principal, mut interest) = (budget, 0, 0);
    let mut kept = Vec::new();
    for loan in sorted {
        let (p, i) = loan.installment();
        let paid_i = i.min(left);
        left -= paid_i;
        let paid_p = p.min(left);
        left -= paid_p;
        (principal, interest) = (add(principal, paid_p)?, add(interest, paid_i)?);
        let next =
            (loan.after(paid_p, paid_i)).ok_or(CompanyError::Inconsistent("kredi: taksit"))?;
        if !next.is_paid() {
            kept.push(next);
        }
    }
    Ok((kept, principal, interest))
}

/// Ödemeden ve batmadan önceki firma: kaydı, hesabı, varlığı ve ölü mü.
pub(crate) struct Payer<'a> {
    pub book: &'a FirmReport,
    pub account: &'a Account,
    pub assets: u64,
    pub dead: bool,
}

/// Bir firmanın taksiti ve (gerekirse) batışı. Dönen: yeni kayıt ve hesap.
pub(crate) fn pay_one(
    payer: &Payer<'_>,
    rules: &CreditRules,
) -> Result<(FirmReport, Account), CompanyError> {
    let Payer {
        book,
        account,
        assets,
        dead,
    } = *payer;
    if dead {
        return Ok((book.clone(), Account::default()));
    }
    let mut income = account.income.clone();
    income.push(book.kept);
    let window = usize::try_from(rules.income_months).map_err(|_| CompanyError::Overflow)?;
    let income = income.split_off(income.len().saturating_sub(window));
    let due = account.due()?;
    let (loans, principal, interest) = allot(&account.loans, due.min(book.closing))?;
    let paid = add(principal, interest)?;
    let missed = if paid < due { account.missed + 1 } else { 0 };
    let account = Account {
        loans,
        income,
        missed,
    };
    let closing = book.closing - paid;
    let left = account.principal()?;
    let cause = if account.loans.is_empty() {
        None
    } else if book.failure.bankrupt {
        Some(DefaultCause::Bankrupt)
    } else if missed >= rules.missed_months {
        Some(DefaultCause::Missed)
    } else if left > assets {
        Some(DefaultCause::Insolvent)
    } else {
        None
    };
    let credit = FirmCredit {
        due,
        principal,
        interest,
        missed,
        ..FirmCredit::default()
    };
    let Some(cause) = cause else {
        let book = FirmReport {
            closing,
            credit,
            ..book.clone()
        };
        return Ok((book, account));
    };
    let seized = closing.min(left);
    let liquidated = closing - seized;
    let book = FirmReport {
        closing: 0,
        to_owner: add(book.to_owner, liquidated)?,
        failure: crate::FirmFailure {
            bankrupt: true,
            liquidated: add(book.failure.liquidated, liquidated)?,
            ..book.failure.clone()
        },
        credit: FirmCredit {
            missed: 0,
            defaulted: Some(cause),
            claim: left,
            seized,
            ..credit
        },
        ..book.clone()
    };
    let income = account.income;
    Ok((
        book,
        Account {
            income,
            ..Account::default()
        },
    ))
}

/// Ayın taksitleri ve batışlar; firmalar kayıtların kasasını alır.
pub(crate) fn pay(
    (ledger, books): (&Ledger, Vec<FirmReport>),
    (assets, dead): (&[u64], &[bool]),
    (rules, month): (&CreditRules, u32),
) -> Result<(Ledger, Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let empty = Account::default();
    let mut next = Ledger {
        accounts: Vec::new(),
        ..ledger.clone()
    };
    let mut out = Vec::new();
    for (f, book) in books.iter().enumerate() {
        let payer = Payer {
            book,
            account: ledger.accounts.get(f).unwrap_or(&empty),
            assets: assets.get(f).copied().unwrap_or(0),
            dead: dead.get(f).copied().unwrap_or(false),
        };
        let (book, account) = pay_one(&payer, rules)?;
        let c = &book.credit;
        next.repaid = add(next.repaid, c.principal)?;
        next.interest = add(next.interest, c.interest)?;
        next.claimed = add(next.claimed, c.claim)?;
        if c.defaulted.is_some() {
            next.last_default = Some(month);
        }
        next.accounts.push(account);
        out.push(book);
    }
    let firms = out.iter().map(|b| Firm { fund: b.closing }).collect();
    Ok((next, firms, out))
}

/// Ayın kredi sınırları: yaşayan, batmamış, gecikmesiz firmaya karşılama
/// kuralının izin verdiği; iflastan sonraki beklemede hiç. Toplamları
/// `pool`'u aşarsa orantılı (aşağı) küçülür.
pub(crate) fn lines(
    (ledger, books, dead): (&Ledger, &[FirmReport], &[bool]),
    (rules, credit): (&CompanyRules, &CreditRules),
    (pool, month): (u64, u32),
) -> Result<Vec<u64>, CompanyError> {
    let paused = (ledger.last_default)
        .is_some_and(|m| u64::from(month) < u64::from(m) + u64::from(credit.pause_months));
    let wanted = (books.iter().enumerate())
        .map(|(f, book)| {
            let account = ledger.accounts.get(f);
            let able = !paused
                && !dead.get(f).copied().unwrap_or(true)
                && !book.failure.bankrupt
                && account.is_some_and(|a| a.missed == 0);
            match account {
                Some(a) if able => line(
                    a.average(credit.income_months),
                    a.due()?,
                    coverage(rules, credit, f),
                    credit,
                ),
                _ => Ok(0),
            }
        })
        .collect::<Result<Vec<u64>, CompanyError>>()?;
    if wanted.iter().map(|l| u128::from(*l)).sum::<u128>() <= u128::from(pool) {
        Ok(wanted)
    } else {
        portions(pool, &wanted)
    }
}

/// İşler için kasa: sınırı olan firmanın kasası `max(kasa, yedek) + sınır`
/// (harcanabilir kısmı kendi harcanabilir parası + sınır); kayıt da öyle.
pub(crate) fn lend(
    (firms, books): (&[Firm], &[FirmReport]),
    lines: &[u64],
    rules: &FirmRules,
) -> Result<(Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let mut funds = Vec::new();
    let mut out = Vec::new();
    for (f, (firm, book)) in firms.iter().zip(books).enumerate() {
        let line = lines.get(f).copied().unwrap_or(0);
        let fund = match line {
            0 => firm.fund,
            line => add(firm.fund.max(rules.reserve(f)), line)?,
        };
        funds.push(Firm { fund });
        out.push(FirmReport {
            closing: fund,
            ..book.clone()
        });
    }
    Ok((funds, out))
}

/// İşlerden sonra (açık artırma ve yeni firma dahil): sınırı olan firmanın
/// harcaması `s = sınırlı kasa − son kasa`; önce kendi harcanabilir parası
/// (`kasa − yedek`), kalanı borç. Kasası yalnız kendi harcadığı kadar azalır.
/// Batanın silinen alacağı, yeni kurulanın boş hesabı, kalan ve gelecek taksit
/// yazılır.
pub(crate) fn book(
    (ledger, paid): (Ledger, &[Firm]),
    (lines, ends): (&[u64], Vec<FirmReport>),
    (firm_rules, credit): (&FirmRules, &CreditRules),
    month: u32,
) -> Result<(Ledger, Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let mut ledger = ledger;
    let mut out = Vec::new();
    for (f, end) in ends.into_iter().enumerate() {
        let line = lines.get(f).copied().unwrap_or(0);
        let fund = paid
            .get(f)
            .ok_or(CompanyError::Inconsistent("kredi: firma"))?
            .fund;
        let reserve = firm_rules.reserve(f);
        let mut account = ledger.accounts.get(f).cloned().unwrap_or_default();
        let (closing, borrowed) = if line == 0 {
            (end.closing, 0)
        } else {
            let start = add(fund.max(reserve), line)?;
            let spent = (start.checked_sub(end.closing))
                .ok_or(CompanyError::Inconsistent("kredi: kasa büyüdü"))?;
            let own = spent.min(fund.saturating_sub(reserve));
            (fund - own, spent - own)
        };
        if borrowed > 0 {
            account.loans.push(Loan::new(month, borrowed, credit)?);
            ledger.lent = add(ledger.lent, borrowed)?;
        }
        if end.failure.founded > 0 {
            account = Account::default();
        }
        let c = end.credit;
        let written_off = (c.claim.checked_sub(add(c.seized, c.recovered)?)).ok_or(
            CompanyError::Inconsistent("kredi: alacaktan çok geri geldi"),
        )?;
        let credit = FirmCredit {
            line,
            borrowed,
            written_off,
            outstanding: account.principal()?,
            payment: account.due()?,
            ..c
        };
        if let Some(slot) = ledger.accounts.get_mut(f) {
            *slot = account;
        }
        out.push(FirmReport {
            closing,
            credit,
            ..end
        });
    }
    let firms = out.iter().map(|b| Firm { fund: b.closing }).collect();
    Ok((ledger, firms, out))
}
