//! Sahiplerin ay sonu ödemeleri (`Simulation::pay_owners`, `world.rs`'ten
//! ayrıldı): sermaye çağrısı (`capital`), sonra zarar paylaşımı (`failure`).

use moneywar_society::Region;

use super::{Simulation, World};
use crate::{
    CompanyError, Firm, FirmReport, capital,
    company::Local,
    failure::{self, loss},
    firm::{Owners, Reports},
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
        let dead = vec![false; firms.len()];
        let free = failure::free_treasury(world.treasury, limits);
        let terms = (dead.as_slice(), free, rules.bankruptcy.is_some());
        let before = (locals, reports, firms, books);
        let after = loss::share(before.clone(), paying, terms)?;
        loss::check((&before, &after), paying, terms, month)?;
        let (locals, reports, firms, books) = after;
        Ok(((locals, firms, books), reports))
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
