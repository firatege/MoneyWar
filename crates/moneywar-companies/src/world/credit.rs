//! Ayın işleri (`Simulation::deal_on_credit`, `world.rs`'ten ayrıldı): kredi
//! kuralı varsa taksitler ve batma, kredi sınırları, işler, açık artırma ve
//! borçların yazılması; sonra kapalı tesislerin yeniden kuruluşu.

use moneywar_society::Region;

use super::{Dealt, Settled, Simulation, World};
use crate::{
    CompanyError, Firm,
    choose::Site,
    company::Local,
    credit::{self, Ledger},
    failure::{self, wind},
    firm::Reports,
    found,
    growth::Build,
    math::add,
    purchase::Selling,
};

const N: usize = Region::COUNT;

/// Ayın işlerinin sonucu: işler (açık artırma dahil), tesis kayıtları, işlerden
/// önceki firma kasaları (kredi sınırıyla) ve kredi defteri.
pub(super) type OnCredit = (Dealt, Reports, Vec<Firm>, Ledger);

impl Simulation {
    /// Ayın işleri ve açık artırması; kredi kuralı varsa önce taksitler ve
    /// batma, kasaya kredi sınırı eklenir, sonra borç yazılır ve bağımsız
    /// denetimden (`credit::check`) geçer. Kural yokken bugünkü yol.
    pub(super) fn deal_on_credit(
        &self,
        world: &World,
        settled: &Settled,
        market: (&[Site<'_>; N], &found::Prospects, &Selling),
        (reports, limits, month): (Reports, (u64, u64), u32),
    ) -> Result<OnCredit, CompanyError> {
        let firm_rules = self.firms.as_ref();
        let terms = firm_rules.and_then(|f| f.credit.map(|c| (f, c)));
        let Some((firm_rules, rules)) = terms else {
            let dealt = self.deal(settled, market, month)?;
            let at = (world, market.0, reports);
            let (dealt, reports) = self.wind_up(dealt, at, (limits, 0, month))?;
            return Ok((dealt, reports, settled.1.clone(), world.credit.clone()));
        };
        let (locals, _, books, owners) = settled;
        let worth = self.books(locals)?;
        let assets = credit::month::assets((locals, owners), &worth, books.len())?;
        let fallen: Vec<bool> = (0..books.len())
            .map(|f| world.fallen.get(f).copied().flatten().is_some())
            .collect();
        let cash: Vec<u64> = books.iter().map(|b| b.closing).collect();
        let (ledger, paid, paid_books) = credit::month::pay(
            (&world.credit, books.clone()),
            (&assets, &fallen),
            (&rules, month),
        )?;
        let dead = wind::dead(&world.fallen, &paid_books);
        let used = (reports.iter().flatten()).try_fold(0, |sum, c| add(sum, c.losses.public))?;
        let free = (failure::free_treasury(world.treasury, limits).checked_sub(used))
            .ok_or(CompanyError::Inconsistent("kredi: hazine"))?;
        let pool = free.saturating_sub(ledger.outstanding()?);
        let common = &self.rules[0].common;
        let lines = credit::month::lines(
            (&ledger, &paid_books, &dead),
            (common, &rules),
            (pool, month),
        )?;
        let (funds, lent_books) = credit::month::lend((&paid, &paid_books), &lines, firm_rules)?;
        let ready = (locals.clone(), funds.clone(), lent_books, owners.clone());
        let dealt = self.deal(&ready, market, month)?;
        let lent = lines.iter().try_fold(0, |sum, l| add(sum, *l))?;
        let (dealt, reports) =
            self.wind_up(dealt, (world, market.0, reports), (limits, lent, month))?;
        let ((locals, _, ends, owners), purchases, builds, ties) = dealt;
        let (ledger, firms, books) =
            credit::month::book((ledger, &paid), (&lines, ends), (firm_rules, &rules), month)?;
        let coverages: Vec<u32> = (0..books.len())
            .map(|f| credit::coverage(common, &rules, f))
            .collect();
        credit::check::check(
            (&world.credit, &ledger),
            (&cash, &books),
            (&rules, &coverages),
            (pool, month),
        )?;
        let dealt = ((locals, firms, books, owners), purchases, builds, ties);
        Ok((dealt, reports, funds, ledger))
    }

    /// Kapalı tesislerin bekleme sayaçları ve yeniden kuruluşları (`found`),
    /// karar kodundan bağımsız denetimiyle. `firms`, ayın kararlarından önceki
    /// firma kasalarıdır.
    pub(super) fn refound(
        &self,
        locals: [Local; N],
        (prospects, seens): (&found::Prospects, &found::Seens),
        (taken, firms): (&[Build], &[Firm]),
        month: u32,
    ) -> Result<([Local; N], Vec<found::Refound>), CompanyError> {
        let wait = self.rules[0].common.found_wait_months;
        let efficiency = self.firms.as_ref().map_or(&[][..], |f| &f.input_bps[..]);
        let dealt = locals.clone();
        let (locals, refounds) = found::settle(locals, prospects, taken, (efficiency, wait))?;
        found::check(
            (&dealt, &locals),
            (seens, &self.types, &self.rules),
            (firms, &refounds),
            (self.firms.as_ref(), wait),
            month,
        )?;
        Ok((locals, refounds))
    }
}
