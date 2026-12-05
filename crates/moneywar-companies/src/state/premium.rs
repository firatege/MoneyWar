//! İhracat primi (`docs/state-plan.md` §3.2, aşama 4): devlet yurt içinde artan
//! malın dışarı akmasını ucuzlatır (Vic3'te ihracat teşviki).
//!
//! - **Hangi mal:** bir dış pazarın aldığı mal; geçen ay ülkenin hiçbir
//!   bölgesinde karşılanmayan talebi yoktu (kıtlıkta prim yok); ithalat
//!   gümrüğü başlangıcının altında değil (kıtlık indirimiyle aynı anda prim yok).
//! - **Hangi bölge:** yerel siparişin, yedeğin ve yurt içi gönderilerin üstünde
//!   stoğu kalan, ama o pazara primsiz satışı kârsız olan bölge
//!   (`trade::abroad`). Prim birim başına üreticinin fiyatının `max_bps`'idir;
//!   dış alıcı fiyattan primi düşülmüş öder, üretici kendi fiyatını alır.
//! - **Para:** cari bütçeden, eğitimden kalan (eğitim önce). Kalan para mallara
//!   geçen ayın prim isteğiyle orantılı bölünür (aşağı yuvarlanmış); kullanılmayan
//!   hazinede kalır.

use serde::Serialize;

use crate::{
    CompanyError, ForeignRoute, Kind,
    math::{add, ratio},
    trade::{Direction, Premium},
};

use super::rules::ExportSupport;

/// Bir malın bu ayki ihracat primi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PremiumReport {
    pub good: Kind,
    /// Geçen ayın prim isteği (bütçeden önce) ve bu ay mala ayrılan en çok para.
    pub need: u64,
    pub budget: u64,
    /// Primle ihraç edilen birim ve hazinenin ödediği prim (kuruş).
    pub units: u64,
    pub paid: u64,
}

/// Bir malın prime girip girmediği: dış pazar alıyor, geçen ay kıtlık yoktu ve
/// ithalat gümrüğü başlangıcının altında değil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Candidate {
    pub good: Kind,
    pub is_exported: bool,
    pub was_short: bool,
    pub is_discounted: bool,
    /// Geçen ayın prim isteği.
    pub need: u64,
}

impl Candidate {
    const fn is_eligible(&self) -> bool {
        self.is_exported && !self.was_short && !self.is_discounted
    }
}

/// Ayın prim bütçeleri, aday sırasıyla: `left` (eğitimden kalan aylık tavan)
/// uygun mallara geçen ayın isteğiyle orantılı, aşağı yuvarlanmış. Toplam
/// `left`'i aşmaz. Dış pazarın almadığı malda prim yoktur (`None`).
pub(crate) fn budgets(
    support: ExportSupport,
    left: u64,
    candidates: &[Candidate],
) -> Result<Vec<Option<Premium>>, CompanyError> {
    let needs = (candidates.iter()).map(|c| if c.is_eligible() { c.need } else { 0 });
    let total = needs.clone().try_fold(0, add)?;
    (candidates.iter().zip(needs))
        .map(|(c, need)| {
            if !c.is_exported {
                return Ok(None);
            }
            let budget = if total == 0 {
                0
            } else {
                ratio(left, need, total)?
            };
            Ok(Some(Premium {
                rate_bps: support.max_bps,
                budget,
            }))
        })
        .collect()
}

/// Ayın kaydı: bütçesi ya da ödemesi olan mallar, aday sırasıyla.
pub(crate) fn reports(
    candidates: &[Candidate],
    premiums: &[Option<Premium>],
    routes: &[ForeignRoute],
) -> Result<Vec<PremiumReport>, CompanyError> {
    let mut out = Vec::new();
    for (c, premium) in candidates.iter().zip(premiums) {
        let Some(premium) = premium else {
            continue;
        };
        let backed = (routes.iter())
            .filter(|r| r.good == c.good && r.direction == Direction::Export && r.premium > 0);
        let (mut units, mut paid) = (0, 0);
        for r in backed {
            units = add(units, r.units)?;
            paid = add(paid, r.premiums().ok_or(CompanyError::Overflow)?)?;
        }
        if premium.budget > 0 || paid > 0 {
            out.push(PremiumReport {
                good: c.good,
                need: c.need,
                budget: premium.budget,
                units,
                paid,
            });
        }
    }
    Ok(out)
}
