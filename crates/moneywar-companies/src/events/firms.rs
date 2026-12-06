//! Firmaların olayları: kâr payı, sahibe ödeme, zarar payı, iflas, açık artırma
//! ve yeni firma (`failure`).

use super::{Actor, Event, EventKind, some};
use crate::{Buyer, CompanyError, MonthReport};

/// Açık artırmada alanın kodu (`reason`).
const fn buyer_code(buyer: Buyer) -> &'static str {
    match buyer {
        Buyer::Firm(_) => "firm",
        Buyer::State => "state",
        Buyer::Independent => "independent",
    }
}

/// Firmaların aldığı kâr payı ve sahibine gönderdiği para; zarar payı, iflas,
/// sattığı partiler (`firm.auction`: satan firma; `reason` alan, `extra` alan
/// firmanın numarası, `amount` fiyat, `price` taban, `units` seviye, `after`
/// tesisin seviyesi) ve yeni firma.
pub(super) fn firms(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let mut out = Vec::new();
    for (id, f) in report.firms.iter().enumerate() {
        let x = &f.failure;
        let firm = |kind| Event::new(month, kind, Actor::Firm(id));
        if x.loss > 0 || x.debt > 0 {
            out.push(Event {
                amount: some(x.loss)?,
                extra: some(x.debt)?,
                before: some(f.opening)?,
                ..firm(EventKind::FirmLossShare)
            });
        }
        if x.bankrupt {
            out.push(Event {
                amount: some(x.debt)?,
                units: some(x.debts.len())?,
                extra: some(x.liquidated)?,
                ..firm(EventKind::FirmBankrupt)
            });
        }
        for lot in &x.lots {
            let buyer = match lot.buyer {
                Buyer::Firm(b) => some(b)?,
                Buyer::State | Buyer::Independent => None,
            };
            out.push(Event {
                region: Some(lot.region),
                facility: Some(lot.kind),
                good: Some(lot.kind),
                reason: Some(buyer_code(lot.buyer)),
                amount: some(lot.price)?,
                units: some(lot.levels)?,
                price: some(lot.floor)?,
                extra: buyer,
                after: some(lot.total)?,
                ..firm(EventKind::FirmAuction)
            });
        }
        if x.founded > 0 {
            out.push(Event {
                amount: some(x.founded)?,
                ..firm(EventKind::FirmFounded)
            });
        }
        if f.payouts > 0 {
            out.push(Event {
                amount: some(f.payouts)?,
                units: some(f.levels)?,
                before: some(f.opening)?,
                after: some(f.kept)?,
                ..firm(EventKind::FirmDividend)
            });
        }
        if f.to_owner > 0 {
            out.push(Event {
                amount: some(f.to_owner)?,
                extra: some(f.excess)?,
                after: some(f.closing)?,
                ..firm(EventKind::FirmToOwner)
            });
        }
    }
    Ok(out)
}
