//! Tek kapı: her firma kararı buradan geçer. `validate` hamleyi uygulamadan
//! denetler ve bedelini söyler (`OpenTTD`'nin "test modu"); `apply` aynı bedeli
//! kasadan çıkarır. Yerleşik politikanın reddedilen hamlesi bir hata, emrinki
//! yalnız bir red sebebidir.

use super::{Bid, Move, Observation, Terms};
use crate::{Build, CompanyError, Firm, FirmReport, Purchase, character::DealKind, choose};

/// Hamlenin neden yapılamadığı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    /// Böyle bir firma yok.
    NoSuchFirm,
    /// Bölgede o sırada o türden tesis yok.
    NoSuchFacility,
    /// Firmanın bu ay zaten bir işi var (ayda en çok bir iş).
    AlreadyMoved,
    /// Tesiste bu ay başka bir iş var ya da yapımı sürüyor.
    FacilityBusy,
    /// Geri ödeme firmanın sınırını aşıyor.
    BeyondLimits,
    /// Bedel kasanın harcanabilir kısmını aşıyor.
    CannotAfford,
    /// Bu tesiste bu firmaya bu türden iş açık değil (satılık seviye yok,
    /// tesis büyümek istemiyor ya da kapalı tesis kurulamıyor).
    NotForSale,
    /// İş açık ama sayıları (seviye, bedel, kazanç) ayın teklifinden farklı.
    StaleTerms,
    /// Açık artırma ve borç bugünkü yollarında karar verilir; kapıdan geçmez.
    /// Girişim de bu kapıdan değil kendi kapısından (`validate_venture`) geçer.
    Automatic,
    /// Tesis kapalı (seviyesi yok): girişim yalnız açık tesise kurulur.
    Closed,
    /// İşten sonra harcanabilir para nakit kuralının eşiğinin altında kalır.
    CashRule,
}

/// Uygulanırsa ne olur: firma, kasasından çıkacak para, alınan ya da kurulan
/// seviyeler ve kurdurma sayısı (kaydın `projects`'i).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Preview {
    pub firm: usize,
    pub money: u64,
    pub levels: u32,
    pub projects: u32,
}

fn same_facility(a: &dyn Bid, b: &dyn Bid) -> bool {
    (a.region(), a.plant()) == (b.region(), b.plant())
}

fn same_kind_of_move(a: &Move, b: &Move) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

/// Hamleyi uygulamadan denetler; `done`, bu ay önce kabul edilen hamlelerdir.
pub(crate) fn validate(
    candidate: &Move,
    (seen, terms): (&Observation<'_>, &Terms<'_>),
    done: &[Move],
) -> Result<Preview, Reason> {
    let firm = candidate.firm();
    let fund = (seen.firms.get(firm).map(|f| f.fund)).ok_or(Reason::NoSuchFirm)?;
    let Some(deal) = candidate.as_deal() else {
        return match candidate {
            Move::Hold { .. } => Ok(Preview {
                firm,
                ..Preview::default()
            }),
            _ => Err(Reason::Automatic),
        };
    };
    let kind = (seen.kinds.get(deal.region())).and_then(|k| k.get(deal.plant()));
    if kind != Some(&deal.kind()) {
        return Err(Reason::NoSuchFacility);
    }
    let earlier = || done.iter().filter_map(Move::as_deal);
    if earlier().any(|d| d.firm() == firm) {
        return Err(Reason::AlreadyMoved);
    }
    if earlier().any(|d| same_facility(d, deal)) || terms.is_busy(deal.region(), deal.plant()) {
        return Err(Reason::FacilityBusy);
    }
    let (normal, _) = terms.rules.limits(terms.deals, firm);
    if deal.payback() > normal {
        return Err(Reason::BeyondLimits);
    }
    if deal.money() > terms.rules.spendable(firm, fund) {
        return Err(Reason::CannotAfford);
    }
    if seen.offers.contains(candidate) {
        return Ok(preview(candidate, deal));
    }
    let open = (seen.offers.iter()).any(|o| {
        same_kind_of_move(o, candidate)
            && o.firm() == firm
            && o.as_deal().is_some_and(|o| same_facility(o, deal))
    });
    Err(if open {
        Reason::StaleTerms
    } else {
        Reason::NotForSale
    })
}

fn preview(candidate: &Move, deal: &dyn Bid) -> Preview {
    let levels = match candidate {
        Move::Buy(p) => p.levels,
        Move::Build(b) | Move::Refound(b) => b.levels,
        Move::Bid { .. } | Move::Borrow { .. } | Move::Hold { .. } | Move::Venture(_) => 0,
    };
    Preview {
        firm: deal.firm(),
        money: deal.money(),
        levels,
        projects: u32::from(deal.deal() == DealKind::Build),
    }
}

/// Hamleleri sırayla denetler; her biri öncekilerle birlikte geçmelidir.
/// Reddedilen ilk hamle ve sebebi döner.
pub(crate) fn admit(
    moves: &[Move],
    at: (&Observation<'_>, &Terms<'_>),
) -> Result<Vec<Preview>, (Move, Reason)> {
    (moves.iter().enumerate())
        .map(|(i, m)| validate(m, at, &moves[..i]).map_err(|reason| (m.clone(), reason)))
        .collect()
}

/// Kapıdan geçen işler, satın almalar ve kurdurmalar (yeniden kuruluş dahil)
/// olarak, sıralarıyla.
pub(crate) fn split(moves: &[Move]) -> (Vec<Purchase>, Vec<Build>) {
    let bought = (moves.iter())
        .filter_map(|m| match m {
            Move::Buy(p) => Some(p.clone()),
            _ => None,
        })
        .collect();
    let built = (moves.iter())
        .filter_map(|m| match m {
            Move::Build(b) | Move::Refound(b) => Some(b.clone()),
            _ => None,
        })
        .collect();
    (bought, built)
}

/// Kabul edilen hamlelerin parası kasalardan çıkar (`validate`'in bedeli kadar).
pub(crate) fn apply(
    (firms, reports): (&[Firm], &[FirmReport]),
    moves: &[Move],
) -> Result<(Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let (bought, built) = split(moves);
    choose::pay(firms, reports, &bought, &built)
}
