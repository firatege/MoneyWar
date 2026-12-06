//! Politika: gözlemden firmanın önerisi. Yerleşik politika karakterdir
//! (`CharacterPolicy`, bugünkü seçim kuralı); emir listesi (`Orders`) aynı
//! çözücüden ve aynı kapıdan geçer. Çözücü (`choose::select`) kaynağa bakmaz.

use super::{Bid, Move, Observation};
use crate::{
    character::Tastes,
    choose::{Pick, best_by, rank},
};

/// Firmanın bir turdaki seçimi. `open`, firmanın bu ay kimsenin almadığı ve
/// kapanmamış tesislerdeki teklifleridir; `fund` kasasıdır.
pub(crate) trait Policy {
    fn choose<'a>(
        &self,
        firm: usize,
        fund: u64,
        open: &[&'a Move],
        seen: &Observation<'_>,
    ) -> Pick<'a, Move>;
}

/// Bugünkü seçim: kasanın yedek dışı kısmına yeten tekliflerden tercihe uyan
/// önce, sonra amaç (karakter yoksa yalnız geri ödeme); eşitlikte komşuluk, az
/// para, tohumlu kura.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CharacterPolicy<'a> {
    pub tastes: &'a Tastes,
}

impl Policy for CharacterPolicy<'_> {
    fn choose<'a>(
        &self,
        firm: usize,
        fund: u64,
        open: &[&'a Move],
        seen: &Observation<'_>,
    ) -> Pick<'a, Move> {
        let taste = self.tastes.of(firm);
        let spend = taste.map_or(fund, |t| t.spendable(fund));
        let mine: Vec<&Move> = (open.iter().copied())
            .filter(|offer| offer.money() <= spend)
            .collect();
        best_by(
            &mine,
            |offer| rank(offer, taste),
            |offer| seen.is_near(offer),
            |offer| seen.lot(offer),
        )
    }
}

/// Emir listesi: her firma için, listedeki sırasıyla, hâlâ açık olan ilk
/// emri. Açık olmayan (ayın teklifleri arasında bulunmayan) emir seçilmez;
/// sebebini `gate::validate` söyler.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Orders<'a> {
    pub moves: &'a [Move],
}

impl Policy for Orders<'_> {
    fn choose<'a>(
        &self,
        firm: usize,
        _fund: u64,
        open: &[&'a Move],
        _seen: &Observation<'_>,
    ) -> Pick<'a, Move> {
        let pick = (self.moves.iter())
            .filter(|order| order.firm() == firm)
            .find_map(|order| open.iter().copied().find(|offer| *offer == order));
        Pick::One(pick)
    }
}

/// Ay ay emir listeleri (1. ay başta): kaydedilmiş bir oyunun hamleleri
/// (`MonthReport::moves`) yeniden oynatılır.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Script(Vec<Vec<Move>>);

impl Script {
    #[cfg(test)]
    pub(crate) const fn new(months: Vec<Vec<Move>>) -> Self {
        Self(months)
    }

    /// `month` ayının emirleri; listede yoksa boş.
    pub(crate) fn month(&self, month: u32) -> &[Move] {
        (usize::try_from(month).ok())
            .and_then(|m| m.checked_sub(1))
            .and_then(|m| self.0.get(m))
            .map_or(&[], Vec::as_slice)
    }
}
