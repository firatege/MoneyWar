//! Hazinenin hesabı (`docs/state-plan.md` §2.4): dışarı giden kâr payları tesis
//! ve firma kayıtlarından yeniden hesaplanır, vergi oranından; hazine ay sonu =
//! ay başı + gümrük + vergi − harcama; harcama yalnız eldeki paradan.

use crate::{CompanyError, CompanyReport, FirmReport, math::BPS, state::StateReport};

use moneywar_society::Region;

/// `state` kaydı tutuyor mu? `plants` ve `firms` ayın son kayıtlarıdır (kâr payı
/// dağıtıldıktan sonra).
pub(crate) fn check_state(
    r: &StateReport,
    (plants, firms): (&[Vec<CompanyReport>; Region::COUNT], &[FirmReport]),
    tax_bps: u32,
    month: u32,
) -> Result<(), CompanyError> {
    let broken = |book| CompanyError::BooksBroken {
        region: "devlet",
        month,
        book,
    };
    let wide = u128::from;
    let paid: u128 = plants.iter().flatten().map(|c| wide(c.payout)).sum();
    let taken: u128 = firms.iter().map(|f| wide(f.payouts)).sum();
    let owners: u128 = firms.iter().map(|f| wide(f.to_owner)).sum();
    if paid.checked_sub(taken) != Some(wide(r.independents_out)) || owners != wide(r.owners_out) {
        return Err(broken("dışarı giden kâr payı"));
    }
    let part = |amount: u64| wide(amount) * wide(u64::from(tax_bps)) / wide(u64::from(BPS));
    if wide(r.dividend_tax) != part(r.independents_out) + part(r.owners_out) {
        return Err(broken("kâr payı vergisi"));
    }
    let income = wide(r.import_tariffs) + wide(r.export_tariffs) + wide(r.dividend_tax);
    let held = wide(r.opening) + income;
    if wide(r.spending) > held || wide(r.closing) != held - wide(r.spending) {
        return Err(broken("hazine"));
    }
    Ok(())
}
