//! Pazarın ve dünyanın olayları: pazar fiyatı değişimi ve şans şoklarının
//! başlangıcı (`luck`).

use super::{Actor, Event, EventKind, some};
use crate::{CompanyError, MonthReport, math::BPS};

/// Pazar fiyatı değişen bölge × mallar: önceki ve yeni fiyat, baz (`extra`),
/// arz (`units`) ve talep (`amount`).
pub(super) fn markets(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let moved = report.prices.iter().filter(|p| p.next_price != p.price);
    moved
        .map(|p| {
            Ok(Event {
                region: Some(p.region),
                facility: Some(p.good),
                good: Some(p.good),
                amount: some(p.demand)?,
                units: some(p.supply)?,
                price: some(p.target)?,
                extra: some(p.base)?,
                before: some(p.price)?,
                after: some(p.next_price)?,
                ..Event::new(month, EventKind::MarketPrice, Actor::Facility)
            })
        })
        .collect()
}

/// Bu ay başlayan şans şokları: bölgede kuraklık ya da bereketli yıl
/// (`facility` tür, `before` 10.000, `after` verim çarpanı, `extra` son ay) ve dış
/// pazarda fiyat şoku (`partner`, `good`, `reason` `crash`/`boom`, `after`
/// fiyat çarpanı, `extra` son ay).
pub(super) fn luck(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let mut out = Vec::new();
    for h in report
        .luck
        .harvests
        .iter()
        .filter(|h| h.spell.from == month)
    {
        let kind = if h.spell.bps < BPS {
            EventKind::Drought
        } else {
            EventKind::Bumper
        };
        out.push(Event {
            region: Some(h.region),
            facility: Some(h.kind),
            good: Some(h.kind),
            extra: some(h.spell.to)?,
            before: some(BPS)?,
            after: some(h.spell.bps)?,
            ..Event::new(month, kind, Actor::World)
        });
    }
    for f in report.luck.foreign.iter().filter(|f| f.spell.from == month) {
        out.push(Event {
            partner: Some(f.partner),
            good: Some(f.good),
            reason: Some(if f.spell.bps < BPS { "crash" } else { "boom" }),
            extra: some(f.spell.to)?,
            before: some(BPS)?,
            after: some(f.spell.bps)?,
            ..Event::new(month, EventKind::ForeignShock, Actor::World)
        });
    }
    Ok(out)
}
