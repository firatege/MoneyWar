//! Sahiplerin ay sonu ödemeleri (`Simulation::pay_owners`, `world.rs`'ten
//! ayrıldı): sermaye çağrısı (`capital`), sonra zarar paylaşımı (`failure`).

use moneywar_society::Region;

use super::{Dealt, Simulation, World};
use crate::{
    CompanyError, Firm, FirmReport, capital,
    choose::Site,
    company::Local,
    failure::{self, auction, loss, wind},
    firm::{Owners, Reports},
    math::add,
};

/// Sahiplerin ödemelerinden sonra: bölgeler, firmalar, firma kayıtları ve tesis kayıtları.
pub(super) type Paid = (
    ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>),
    Reports,
);

/// Kâr paylarının bölündüğü defterler, dünya ve hazinenin bütçe sınırları
/// (aylık tavan, kasada kalacak), ay.
pub(super) type Payers<'a> = (&'a Owners, (&'a World, (u64, u64)), u32);

impl Simulation {
    /// Firma kuralları (testler için).
    #[cfg(test)]
    pub(crate) fn firm_rules(&self) -> Option<&crate::FirmRules> {
        self.firms.as_ref()
    }

    /// Sermaye çağrısı, sonra (kural varsa) zarar paylaşımı; ikisi de kendi
    /// bağımsız denetiminden geçer.
    pub(super) fn pay_owners(
        &self,
        (locals, firms, books): ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>),
        reports: Reports,
        (paying, (world, limits), month): Payers<'_>,
    ) -> Result<Paid, CompanyError> {
        let ((locals, firms, books), reports) =
            self.call_capital((locals, firms, books), reports, paying, month)?;
        let Some(rules) = self.firms.as_ref().and_then(|f| f.failure) else {
            return Ok(((locals, firms, books), reports));
        };
        let dead = wind::dead(&world.fallen, &books);
        let free = failure::free_treasury(world.treasury, limits);
        let terms = (dead.as_slice(), free, rules.bankruptcy.is_some());
        let before = (locals, reports, firms, books);
        let spare = self.rules[0]
            .common
            .ventures
            .as_ref()
            .map(|_| world.ventures.doomed(dead.len()));
        let after = loss::share_with(before.clone(), paying, terms, spare.as_deref())?;
        loss::check_with((&before, &after), paying, (terms, spare.as_deref()), month)?;
        let (locals, reports, firms, books) = after;
        Ok(((locals, firms, books), reports))
    }

    /// Ayın işlerinden sonra (iflas kuralı varsa): ölü firmaların açık artırması,
    /// gelirin borca ve sahiplere dağılması, bekleyen yuvalara yeni firma; bağımsız
    /// denetimiyle (`failure::wind::check`). `reports`, tesislerin kayıtlarıdır;
    /// `lent`, hazinenin bu ay kredi sınırlarına ayrılan parasıdır.
    pub(super) fn wind_up(
        &self,
        dealt: Dealt,
        (world, sites, reports): (&World, &[Site<'_>; Region::COUNT], Reports),
        (limits, lent, month): ((u64, u64), u64, u32),
    ) -> Result<(Dealt, Reports), CompanyError> {
        let firm_rules = self.firms.as_ref();
        let bankruptcy = firm_rules
            .and_then(|f| f.failure)
            .and_then(|f| f.bankruptcy);
        let deals = firm_rules.and_then(|f| f.deals.as_ref());
        let (Some(firm_rules), Some(bankruptcy), Some(deals)) = (firm_rules, bankruptcy, deals)
        else {
            return Ok((dealt, reports));
        };
        let ((locals, firms, books, owners), purchases, builds, ties) = dealt;
        let rules = auction::Rules {
            firms: firm_rules,
            deals,
            bankruptcy,
            step_bps: self.rules[0].common.capacity_step_bps,
            seed: (firm_rules.tie_seed).ok_or(CompanyError::Inconsistent("iflas: kura tohumu"))?,
            month,
        };
        let used = (reports.iter().flatten()).try_fold(0, |sum, c| add(sum, c.losses.public))?;
        let free = (failure::free_treasury(world.treasury, limits).checked_sub(used))
            .and_then(|free| free.checked_sub(lent))
            .ok_or(CompanyError::Inconsistent("iflas: hazine"))?;
        let state_buys = self.government.public().is_some();
        let slots = (
            world.fallen.as_slice(),
            free,
            state_buys,
            firm_rules.start_fund,
        );
        let worth = self.books(&locals)?;
        let end = (locals, reports, owners, firms, books);
        let after = wind::wind_up(end.clone(), (sites, &worth), slots, &rules)?;
        wind::check((&end, &after), slots, &rules)?;
        let (locals, reports, owners, firms, books) = after;
        Ok((
            ((locals, firms, books, owners), purchases, builds, ties),
            reports,
        ))
    }

    /// Sermaye çağrısı (`capital`): kasası bitmiş ama fiyatı maliyetini
    /// karşılayan tesise sahipleri para koyar; kural yoksa hiçbir şey değişmez.
    fn call_capital(
        &self,
        (locals, firms, books): ([Local; Region::COUNT], Vec<Firm>, Vec<FirmReport>),
        reports: Reports,
        paying: &Owners,
        month: u32,
    ) -> Result<Paid, CompanyError> {
        let common = &self.rules[0].common;
        if common.market_price.is_none() {
            return Ok(((locals, firms, books), reports));
        }
        let calls = capital::calls(&locals, &reports, common)?;
        let (new_firms, new_books, answers) =
            capital::answer((firms.clone(), books.clone()), paying, &calls)?;
        let (new_locals, new_reports) = capital::apply(locals.clone(), reports.clone(), &answers)?;
        let before = (&locals, &reports, firms.as_slice(), books.as_slice());
        let after = (
            &new_locals,
            &new_reports,
            new_firms.as_slice(),
            new_books.as_slice(),
        );
        capital::check((before, after), paying, common, month)?;
        Ok(((new_locals, new_firms, new_books), new_reports))
    }
}

/// Testler için: firmanın kasası.
#[cfg(test)]
impl World {
    pub(crate) fn set_fund(&mut self, firm: usize, fund: u64) {
        if let Some(f) = self.firms.get_mut(firm) {
            f.fund = fund;
        }
    }
}
