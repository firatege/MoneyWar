//! Girişim adımının gecikme hesabı ve bağımsız denetimi (`world::venture`).

use moneywar_society::Region;

use super::{Simulation, World, venture::Open};
use crate::{
    CompanyError, Plant,
    credit::month::assets,
    math::add,
    moves::Move,
    venture::{VentureRules, arrears},
};

const N: usize = Region::COUNT;

impl Simulation {
    /// Zarar payı gecikmesi (`venture::arrears`): ödemeler firmanın kasasından
    /// tesisin kasasına geçer; kayıtta firmanın zarar payına (`failure.loss`) ve
    /// tesisin firmalardan giren zarar payına (`losses.firms`) eklenir.
    pub(super) fn arrears(
        &self,
        mut open: Open,
        (fallen, rules): (&[Option<u32>], &VentureRules),
    ) -> Result<Open, CompanyError> {
        let n = open.firms.len();
        let alive: Vec<bool> = (0..n)
            .map(|f| {
                let bankrupt = open.report.firms.get(f).is_some_and(|b| b.failure.bankrupt);
                !bankrupt && fallen.get(f).copied().flatten().is_none()
            })
            .collect();
        let worth = self.books(&open.locals)?;
        let mut held = assets((&open.locals, &open.owners), &worth, n)?;
        for v in &open.book.ventures {
            if let Some(slot) = held.get_mut(v.firm) {
                *slot = add(*slot, v.cost)?;
            }
        }
        let (next, payments, reports) = arrears::settle(
            &open.book.arrears,
            &open.report.firms,
            (&alive, &held),
            rules.missed_months,
        )?;
        for p in &payments {
            let firm = (open.firms.get_mut(p.firm)).ok_or(CompanyError::Inconsistent("gecikme"))?;
            firm.fund = (firm.fund.checked_sub(p.amount))
                .ok_or(CompanyError::Inconsistent("gecikme: kasa"))?;
            let book =
                (open.report.firms.get_mut(p.firm)).ok_or(CompanyError::Inconsistent("gecikme"))?;
            book.closing = firm.fund;
            book.failure.loss = add(book.failure.loss, p.amount)?;
            let row = (open.report.facilities[p.region].get_mut(p.plant))
                .ok_or(CompanyError::Inconsistent("gecikme: tesis"))?;
            row.company.losses.firms = add(row.company.losses.firms, p.amount)?;
            row.company.closing_cash = add(row.company.closing_cash, p.amount)?;
            let amount = p.amount;
            open.locals = super::venture::edit(open.locals, (p.region, p.plant), |plant| Plant {
                company: crate::Company {
                    cash: plant.company.cash.saturating_add(amount),
                    ..plant.company
                },
                ..plant
            })?;
        }
        open.book.arrears = next;
        open.log.arrears = reports;
        Ok(open)
    }
}

/// Adımın hesabı, adımın kodunu kullanmadan: her firmanın kasası tam olarak
/// girişim bedelleri ve gecikme ödemeleri kadar azaldı; her tesisin kasası
/// kendisine ödenen gecikme kadar, iş yeri biten girişimlerin iş yeri kadar
/// arttı; defterde yalnız biten girişimlerin seviyeleri sahiplerine eklendi;
/// kohortlar sahiplerinin seviyelerine sığıyor; süren girişimler önceki
/// süren − biten − iptal + yeni; yeni girişimler hamle kaydında.
pub(super) fn check_ventures(
    (world, next): (&World, &World),
    done: &Open,
    month: u32,
) -> Result<(), CompanyError> {
    if is_right((world, next), done) {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "girişim",
        })
    }
}

fn firms_right(next: &World, done: &Open) -> bool {
    let log = &done.log;
    (0..next.firms.len()).all(|f| {
        let spent: u128 = (log.committed.iter())
            .filter(|v| v.firm == f)
            .map(|v| u128::from(v.cost))
            .sum();
        let paid: u128 = (log.arrears.iter())
            .filter(|a| a.firm == f)
            .map(|a| u128::from(a.paid))
            .sum();
        let before = next.firms.get(f).map_or(0, |x| u128::from(x.fund));
        let after = done.firms.get(f).map_or(0, |x| u128::from(x.fund));
        let closing = done.report.firms.get(f).map(|b| b.closing);
        before == after + spent + paid && closing == done.firms.get(f).map(|x| x.fund)
    }) && done.firms.len() == next.firms.len()
}

fn plants_right(next: &World, done: &Open) -> bool {
    let log = &done.log;
    let paid_total: u128 = log.arrears.iter().map(|a| u128::from(a.paid)).sum();
    let mut cash_in = 0u128;
    let each = (0..N).all(|r| {
        let old = next.locals[r].facilities().enumerate();
        let pairs = old
            .zip(done.locals[r].facilities())
            .zip(&next.owners[r])
            .zip(&done.owners[r]);
        let counts = next.locals[r].facilities().count() == done.locals[r].facilities().count();
        counts
            && pairs.into_iter().all(|((((at, a), b), was), now)| {
                let built = (log.completed.iter()).filter(|v| (v.region, v.plant) == (r, at));
                let places: u64 = built.clone().map(|v| v.places).sum();
                let levels: u32 = built.clone().map(|v| v.levels).sum();
                let added = b.company.cash.checked_sub(a.company.cash);
                cash_in += added.map_or(0, u128::from);
                let firms_ok = (0..next.firms.len()).all(|f| {
                    let k: u32 = built
                        .clone()
                        .filter(|v| v.firm == f)
                        .map(|v| v.levels)
                        .sum();
                    now.levels_of(f) == was.levels_of(f) + k
                });
                added.is_some()
                    && b.company.capacity == a.company.capacity + places
                    && now.total() == was.total() + levels
                    && now.independent_levels() == was.independent_levels()
                    && now.public_levels() == was.public_levels()
                    && firms_ok
            })
    });
    each && cash_in == paid_total
}

fn book_right(world: &World, done: &Open) -> bool {
    let log = &done.log;
    let fits = done.book.cohorts.iter().all(|c| {
        let mine: u32 = (done.book.cohorts.iter())
            .filter(|d| (d.region, d.plant, d.firm) == (c.region, c.plant, c.firm))
            .map(|d| d.levels)
            .sum();
        done.owners[c.region]
            .get(c.plant)
            .is_some_and(|h| h.levels_of(c.firm) >= mine)
    });
    let before = world.ventures.ventures.len();
    let after = done.book.ventures.len();
    let moved = (done.report.moves.iter())
        .filter(|m| matches!(m, Move::Venture(_)))
        .count();
    fits && before + log.committed.len() == after + log.completed.len() + log.cancelled.len()
        && moved == log.committed.len()
}

fn is_right((world, next): (&World, &World), done: &Open) -> bool {
    firms_right(next, done) && plants_right(next, done) && book_right(world, done)
}
