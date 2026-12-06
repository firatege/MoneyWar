//! Ayın işlerinden sonra: ölü firmaların açık artırması, gelirin borca ve
//! sahiplere dağılması, bekleyen yuvalara yeni firma (kurallar `failure`
//! modülünde).

use moneywar_society::Region;

use crate::{
    CompanyError, Firm, FirmReport, Kind,
    choose::{Site, draw},
    company::Local,
    firm::{Owners, Reports},
    math::add,
    purchase::Books,
};

use super::{
    Buyer, LossReport, Lot,
    auction::{self, Rules},
    loss::{credit, pay_parts},
};

const N: usize = Region::COUNT;

/// Ayın sonu: bölgeler, tesis kayıtları, defterler, firmalar ve firma kayıtları.
pub(crate) type End = ([Local; N], Reports, Owners, Vec<Firm>, Vec<FirmReport>);

/// Yuvaların durumu (`None`: yaşıyor; `Some(ay)`: o ay battı) ve bu ayın
/// kuralları: hazinenin serbest parası (zarar paylaşımından sonra), devletin
/// alıcı olup olmadığı, başlangıç parası.
pub(crate) type Slots<'a> = (&'a [Option<u32>], u64, bool, u64);

/// Bu ay ölü sayılan firmalar: önceden batmış ya da bu ay batan.
pub(crate) fn dead(fallen: &[Option<u32>], books: &[FirmReport]) -> Vec<bool> {
    (books.iter().enumerate())
        .map(|(f, b)| b.failure.bankrupt || fallen.get(f).copied().flatten().is_some())
        .collect()
}

/// Gelecek ayın yuvaları: bu ay batan bu ayı, yeni kurulan `None` alır.
pub(crate) fn fallen(was: &[Option<u32>], books: &[FirmReport], month: u32) -> Vec<Option<u32>> {
    (was.iter().zip(books))
        .map(
            |(slot, b)| match (b.failure.founded > 0, b.failure.bankrupt) {
                (true, _) => None,
                (false, true) => Some(month),
                (false, false) => *slot,
            },
        )
        .collect()
}

/// Açık artırma, gelirin dağılması ve yeni firmalar.
pub(crate) fn wind_up(
    (locals, reports, owners, firms, books): End,
    market: (&[Site<'_>; N], &Books),
    (fallen, free, state_buys, start_fund): Slots<'_>,
    rules: &Rules<'_>,
) -> Result<End, CompanyError> {
    let dead = dead(fallen, &books);
    let bidders: Vec<bool> = dead.iter().map(|d| !d).collect();
    let funds: Vec<u64> = firms.iter().map(|f| f.fund).collect();
    let stand = (
        &locals,
        &owners,
        funds.as_slice(),
        bidders.as_slice(),
        dead.as_slice(),
    );
    let sold = auction::auction(stand, market, state_buys.then_some(free), rules)?;
    let (books, entries) = proceeds(books, &sold.lots, (&locals, &reports))?;
    let (locals, reports) = credit(locals, reports, &entries)?;
    let state_lots = (sold.lots.iter())
        .filter(|(_, lot)| lot.buyer == Buyer::State)
        .try_fold(0, |sum, (_, lot)| add(sum, lot.price))?;
    let left = free
        .checked_sub(state_lots)
        .ok_or(CompanyError::Inconsistent("açık artırma: hazine yetmedi"))?;
    let books = found(
        books,
        (&locals, &sold.owners),
        (fallen, left, start_fund),
        rules,
    )?;
    let firms = books.iter().map(|b| Firm { fund: b.closing }).collect();
    Ok((locals, reports, sold.owners, firms, books))
}

/// Satılan partilerin parası: alıcının kasasından çıkar; satıcının geliri önce
/// borcuna (tesislere, yetmezse oranında), kalanı sahiplerine. Tesis sırasıyla
/// kasalara giren de döner.
fn proceeds(
    books: Vec<FirmReport>,
    lots: &[(usize, Lot)],
    (locals, reports): (&[Local; N], &Reports),
) -> Result<(Vec<FirmReport>, Vec<LossReport>), CompanyError> {
    let starts: Vec<usize> = (0..N)
        .scan(0, |at, r| {
            let start = *at;
            *at += locals[r].facilities().count();
            Some(start)
        })
        .collect();
    let count: usize = reports.iter().map(Vec::len).sum();
    let mut entries = vec![LossReport::default(); count];
    let mut out = Vec::new();
    for (firm, book) in books.into_iter().enumerate() {
        let mine: Vec<Lot> = (lots.iter())
            .filter(|(seller, _)| *seller == firm)
            .map(|(_, lot)| *lot)
            .collect();
        let earned = mine.iter().try_fold(0, |sum, lot| add(sum, lot.price))?;
        let spent = (lots.iter())
            .filter(|(_, lot)| lot.buyer == Buyer::Firm(firm))
            .try_fold(0, |sum, (_, lot)| add(sum, lot.price))?;
        let debts: Vec<u64> = book.failure.debts.iter().map(|d| d.amount).collect();
        let paid = pay_parts(earned, &debts)?;
        for (debt, part) in book.failure.debts.iter().zip(&paid) {
            let at = (starts.get(debt.region).map(|s| s + debt.plant))
                .filter(|at| *at < count)
                .ok_or(CompanyError::Inconsistent("borç: tesis yok"))?;
            entries[at].recovered = add(entries[at].recovered, *part)?;
        }
        let recovered = paid.iter().try_fold(0, |sum, p| add(sum, *p))?;
        // Sonra devletin kredi alacağı (`credit`), kalanı sahiplere.
        let claim = &book.credit;
        let owed = (claim.claim.checked_sub(add(claim.seized, claim.recovered)?))
            .ok_or(CompanyError::Inconsistent("kredi: alacak"))?;
        let to_state = (earned - recovered).min(owed);
        let remainder = earned - recovered - to_state;
        let closing = (book.closing.checked_sub(spent))
            .ok_or(CompanyError::Inconsistent("açık artırma: kasa yetmedi"))?;
        out.push(FirmReport {
            to_owner: add(book.to_owner, remainder)?,
            closing,
            failure: super::FirmFailure {
                lots_bought: add(book.failure.lots_bought, spent)?,
                lots: mine,
                recovered,
                remainder,
                ..book.failure.clone()
            },
            credit: crate::FirmCredit {
                recovered: add(book.credit.recovered, to_state)?,
                ..book.credit
            },
            ..book
        });
    }
    Ok((out, entries))
}

/// Yolda (gelecek ay başlayacak ya da süren) parası bu firmanın olan bir yapım,
/// kuruluş ya da yapım parası var mı?
fn has_pending(firm: usize, locals: &[Local; N]) -> bool {
    (locals.iter().flat_map(Local::facilities)).any(|p| {
        let c = &p.company;
        c.project.is_some_and(|x| x.firm == Some(firm))
            || c.grant.is_some_and(|g| g.firm == firm)
            || c.founding.is_some_and(|f| f.firm == Some(firm))
    })
}

/// Kurulabilir yuvalar: batışından en az bekleme kadar sonra, seviyesi, parası
/// ve yolda parası yok.
pub(crate) fn ready(
    books: &[FirmReport],
    (locals, owners): (&[Local; N], &Owners),
    fallen: &[Option<u32>],
    (wait, month): (u32, u32),
) -> Vec<usize> {
    (0..books.len())
        .filter(|f| {
            let since = fallen.get(*f).copied().flatten();
            let holds = owners.iter().flatten().any(|h| h.holds(*f));
            since.is_some_and(|m| m.saturating_add(wait) <= month)
                && !books[*f].failure.bankrupt
                && books[*f].closing == 0
                && !holds
                && !has_pending(*f, locals)
        })
        .collect()
}

/// Bekleyen yuvalara yeni firma: önce erken batan, sonra kura; hazinenin
/// serbest parası yettikçe `start_fund`.
fn found(
    books: Vec<FirmReport>,
    at: (&[Local; N], &Owners),
    (fallen, free, start_fund): (&[Option<u32>], u64, u64),
    rules: &Rules<'_>,
) -> Result<Vec<FirmReport>, CompanyError> {
    let wait = rules.bankruptcy.found_wait_months;
    let mut ready = ready(&books, at, fallen, (wait, rules.month));
    let lot = |f: usize| draw(rules.seed, rules.month, (f, usize::MAX, Kind::FOOD));
    ready.sort_unstable_by_key(|f| (fallen.get(*f).copied().flatten(), lot(*f)));
    let mut left = free;
    let mut chosen = Vec::new();
    for f in ready {
        if start_fund > 0 && left >= start_fund {
            left -= start_fund;
            chosen.push(f);
        }
    }
    (books.into_iter().enumerate())
        .map(|(f, book)| {
            if !chosen.contains(&f) {
                return Ok(book);
            }
            Ok(FirmReport {
                closing: add(book.closing, start_fund)?,
                failure: super::FirmFailure {
                    founded: start_fund,
                    ..book.failure.clone()
                },
                ..book
            })
        })
        .collect()
}

/// Ayın sonunun hesabı, `wind_up` kullanılmadan (u128): satılan her parti ölü
/// bir firmanındı, yaşayan bir firmaya, devlete ya da bağımsızlara geçti ve
/// tabandan ucuz değildi (devlet ve bağımsızlar tabanı öder); defterlerde yalnız
/// partiler el değiştirdi ve ölü firmaların seviyesi kalmadı; alıcının kasası
/// ödediği kadar azaldı; satıcının geliri önce borcuna (tesislerin kasasına),
/// kalanı sahiplerine gitti; yeni firma yalnız bekleyen boş yuvaya, başlangıç
/// parasıyla kuruldu; hazineden çıkan serbest parayı aşmadı; para tuttu.
pub(crate) fn check(
    (before, after): (&End, &End),
    (fallen, free, state_buys, start_fund): Slots<'_>,
    rules: &Rules<'_>,
) -> Result<(), CompanyError> {
    let dead = dead(fallen, &before.4);
    let wait = (rules.bankruptcy.found_wait_months, rules.month);
    let fair = lots_fair((before, after), &dead, state_buys)
        && ledgers_fair((&before.2, &after.2), &after.4, &dead)
        && plants_fair((before, after))
        && firms_fair((&before.4, &after.4, &after.3), start_fund)
        && founded_fair((&before.4, &after.4), (&after.0, &after.2), fallen, wait)
        && outlay(&after.4) <= u128::from(free);
    if fair {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month: rules.month,
            book: "iflas açık artırması",
        })
    }
}

fn each_lot(books: &[FirmReport]) -> impl Iterator<Item = (usize, &Lot)> + Clone {
    (books.iter().enumerate()).flat_map(|(f, b)| b.failure.lots.iter().map(move |l| (f, l)))
}

/// Hazineden çıkan: devletin aldığı partiler ve yeni firmaların parası.
fn outlay(books: &[FirmReport]) -> u128 {
    let lots: u128 = (each_lot(books))
        .filter(|(_, l)| l.buyer == Buyer::State)
        .map(|(_, l)| u128::from(l.price))
        .sum();
    lots + books
        .iter()
        .map(|b| u128::from(b.failure.founded))
        .sum::<u128>()
}

fn lots_fair((before, after): (&End, &End), dead: &[bool], state_buys: bool) -> bool {
    let alive = |f: usize| dead.get(f).is_some_and(|d| !d);
    (each_lot(&after.4)).all(|(seller, lot)| {
        let plant = (before.0.get(lot.region)).and_then(|l| l.facility(lot.plant));
        let price_ok = match lot.buyer {
            Buyer::Firm(b) => alive(b) && lot.price >= lot.floor,
            Buyer::State => state_buys && lot.price == lot.floor,
            Buyer::Independent => lot.price == lot.floor,
        };
        dead.get(seller).copied().unwrap_or(false)
            && price_ok
            && lot.levels > 0
            && plant.is_some_and(|p| p.kind == lot.kind)
    })
}

/// Defterlerde yalnız partiler el değiştirdi; ölü firmaların seviyesi kalmadı.
fn ledgers_fair((was, now): (&Owners, &Owners), books: &[FirmReport], dead: &[bool]) -> bool {
    let lots: Vec<(usize, &Lot)> = each_lot(books).collect();
    (0..N).all(|r| {
        was[r].len() == now[r].len()
            && (was[r].iter().zip(&now[r]).enumerate()).all(|(p, (a, b))| {
                let here = || lots.iter().filter(|(_, l)| (l.region, l.plant) == (r, p));
                let moved = |to: Buyer| -> i128 {
                    here()
                        .filter(|(_, l)| l.buyer == to)
                        .map(|(_, l)| i128::from(l.levels))
                        .sum()
                };
                let sold = |f: usize| -> i128 {
                    here()
                        .filter(|(s, _)| *s == f)
                        .map(|(_, l)| i128::from(l.levels))
                        .sum()
                };
                let firm_ok = (0..books.len()).all(|f| {
                    let expect = i128::from(a.levels_of(f)) + moved(Buyer::Firm(f)) - sold(f);
                    i128::from(b.levels_of(f)) == expect && !(dead[f] && b.holds(f))
                });
                b.is_valid()
                    && a.total() == b.total()
                    && i128::from(b.public_levels())
                        == i128::from(a.public_levels()) + moved(Buyer::State)
                    && i128::from(b.independent_levels())
                        == i128::from(a.independent_levels()) + moved(Buyer::Independent)
                    && firm_ok
            })
    })
}

/// Tesislere yalnız borç karşılığı girdi; başka bir şey değişmedi.
fn plants_fair((before, after): (&End, &End)) -> bool {
    let wide = u128::from;
    let old = before
        .0
        .iter()
        .flat_map(Local::facilities)
        .zip(before.1.iter().flatten());
    let new = after
        .0
        .iter()
        .flat_map(Local::facilities)
        .zip(after.1.iter().flatten());
    let paid: u128 = after.4.iter().map(|b| wide(b.failure.recovered)).sum();
    let mut into = 0u128;
    let each = old.clone().count() == new.clone().count()
        && old.zip(new).all(|((p, r), (q, s))| {
            let got = wide(s.losses.recovered) - wide(r.losses.recovered);
            into += got;
            wide(q.company.cash) == wide(p.company.cash) + got
                && s.closing_cash == q.company.cash
                && q.company
                    == crate::Company {
                        cash: q.company.cash,
                        ..p.company.clone()
                    }
                && *s
                    == crate::CompanyReport {
                        losses: LossReport {
                            recovered: s.losses.recovered,
                            ..r.losses
                        },
                        closing_cash: s.closing_cash,
                        ..r.clone()
                    }
        });
    each && into == paid
}

/// Firma kasaları: alıcı ödediği kadar azaldı, satıcının geliri önce borcuna,
/// kalanı sahiplerine; yeni firma başlangıç parasını aldı.
fn firms_fair(
    (books, new_books, firms): (&[FirmReport], &[FirmReport], &[Firm]),
    start: u64,
) -> bool {
    let wide = u128::from;
    books.len() == new_books.len()
        && firms.len() == books.len()
        && (0..books.len()).all(|f| {
            let (old, new) = (&books[f], &new_books[f]);
            let (x, was) = (&new.failure, &old.failure);
            let spent: u128 = (each_lot(new_books))
                .filter(|(_, l)| l.buyer == Buyer::Firm(f))
                .map(|(_, l)| wide(l.price))
                .sum();
            let earned: u128 = x.lots.iter().map(|l| wide(l.price)).sum();
            let owed: u128 = was.debts.iter().map(|d| wide(d.amount)).sum();
            let count = was.debts.len() as u128;
            let recovered = wide(x.recovered);
            let (was_c, now_c) = (&old.credit, &new.credit);
            let to_state = wide(now_c.recovered).checked_sub(wide(was_c.recovered));
            let state_owed =
                wide(was_c.claim).checked_sub(wide(was_c.seized) + wide(was_c.recovered));
            let state_ok = match (to_state, state_owed) {
                (Some(t), Some(o)) => earned.checked_sub(recovered).map(|e| e.min(o)) == Some(t),
                _ => false,
            };
            let recovered_ok = if earned >= owed {
                recovered == owed
            } else {
                recovered <= earned && recovered + count > earned
            };
            recovered_ok
                && state_ok
                && (x.founded == 0 || x.founded == start)
                && spent <= wide(old.closing)
                && wide(x.lots_bought) == wide(was.lots_bought) + spent
                && wide(x.remainder) + recovered + to_state.unwrap_or(0) == earned
                && wide(new.to_owner) == wide(old.to_owner) + wide(x.remainder)
                && wide(new.closing) + spent == wide(old.closing) + wide(x.founded)
                && firms[f].fund == new.closing
                && *new
                    == FirmReport {
                        to_owner: new.to_owner,
                        closing: new.closing,
                        failure: super::FirmFailure {
                            lots_bought: x.lots_bought,
                            lots: x.lots.clone(),
                            recovered: x.recovered,
                            remainder: x.remainder,
                            founded: x.founded,
                            ..was.clone()
                        },
                        credit: crate::FirmCredit {
                            recovered: now_c.recovered,
                            ..*was_c
                        },
                        ..old.clone()
                    }
        })
}

/// Yeni firma yalnız bekleyen, boş, parasız yuvaya kuruldu.
fn founded_fair(
    (books, new_books): (&[FirmReport], &[FirmReport]),
    (locals, owners): (&[Local; N], &Owners),
    fallen: &[Option<u32>],
    (wait, month): (u32, u32),
) -> bool {
    (0..new_books.len()).all(|f| {
        let since = fallen.get(f).copied().flatten();
        new_books[f].failure.founded == 0
            || (since.is_some_and(|m| u64::from(m) + u64::from(wait) <= u64::from(month))
                && books[f].closing == 0
                && !owners.iter().flatten().any(|h| h.holds(f))
                && !has_pending(f, locals))
    })
}
