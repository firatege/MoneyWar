//! Firma başının hamleleri (`docs/firm-moves-plan.md` §3): tek hamle tipi,
//! hamleyi öneren politika ve her kararın geçtiği tek kapı.
//!
//! - [`Move`]: firmanın bir ayda yapabildiği işler. Bugün kapıdan geçenler
//!   satın alma, kurdurma ve yeniden kuruluş; açık artırma teklifi ve kredi
//!   bugünkü yollarında kalır, yalnız kaydedilir (`record`).
//! - `Observation`: başın karar verirken gördüğü (`observe`).
//! - `Policy`: gözlemden öneri; yerleşik politika karakterdir, emir listesi
//!   (`Orders`) aynı yoldan geçer (`policy`).
//! - Kapı: `validate` hamleyi uygulamadan denetler ve bedelini söyler; `apply`
//!   parayı kasadan çıkarır (`gate`). Aynı tesisi isteyenleri bugünkü çözücü
//!   (`choose::select`) ayırır: kısa geri ödeme, komşuluk, az para, tohumlu kura.

use serde::Serialize;

use crate::{Build, Buyer, FirmReport, Kind, Lot, Purchase, character::DealKind};

pub(crate) mod gate;
pub(crate) mod observe;
pub(crate) mod policy;
pub(crate) mod venture_gate;

pub(crate) use observe::{Observation, Terms};
pub(crate) use policy::{CharacterPolicy, Orders, Policy, Script};

/// Firma başının bir hamlesi. Yalnız sayı taşır (firma, bölge, tesis sırası,
/// tür, seviye, para); hiçbir eşitlik numara ya da liste sırasıyla bozulmaz.
/// Sonraki aşamaların hamleleri (girişim, satış, düşmanca alım, fiyat duruşu,
/// yöntem, erken ödeme) yeni kollar olarak eklenir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Move {
    /// Bağımsızlardan ya da devletten seviye satın alma (`purchase`).
    Buy(Purchase),
    /// Tesisin istediği büyüme adımının parasını verme (`growth`).
    Build(Build),
    /// Kapalı tesisi yeniden kurma (`found`).
    Refound(Build),
    /// İflas açık artırmasında kazanılan parti (`failure::auction`). Yalnız
    /// kaydedilir; kapıdan geçmez.
    Bid { firm: usize, lot: Lot },
    /// Kredi sınırından alınan borç (`credit`). Yalnız kaydedilir; kapıdan geçmez.
    Borrow { firm: usize, amount: u64 },
    /// Bu ay hiçbir iş.
    Hold { firm: usize },
    /// Tahmine göre var olan bir tesise seviye kurdurma (`venture`); teklifi
    /// yoktur, kendi kapısından geçer (`gate::validate_venture`).
    Venture(crate::venture::Venture),
}

impl Move {
    /// Hamlenin firması.
    pub fn firm(&self) -> usize {
        match self {
            Self::Buy(p) => p.firm,
            Self::Build(b) | Self::Refound(b) => b.firm,
            Self::Bid { firm, .. } | Self::Borrow { firm, .. } | Self::Hold { firm } => *firm,
            Self::Venture(v) => v.firm,
        }
    }

    /// Kapıdan geçen, tesise bağlı iş (satın alma, kurdurma, yeniden kuruluş).
    pub(crate) fn as_deal(&self) -> Option<&dyn Bid> {
        match self {
            Self::Buy(p) => Some(p),
            Self::Build(b) | Self::Refound(b) => Some(b),
            Self::Bid { .. } | Self::Borrow { .. } | Self::Hold { .. } | Self::Venture(_) => None,
        }
    }

    fn bid(&self) -> &dyn Bid {
        self.as_deal().unwrap_or(&NONE)
    }
}

/// Tesise bağlı olmayan hamlenin seçimdeki boş yüzü (hiç seçilmez: seçim
/// yalnız teklif listesindeki işlere bakar).
const NONE: Build = Build {
    firm: usize::MAX,
    region: usize::MAX,
    plant: usize::MAX,
    kind: Kind::FOOD,
    levels: 0,
    places: 0,
    cost: 0,
    gain: 0,
    payback: u32::MAX,
};

/// Seçimin baktığı: kimin, hangi tesise (bölge, sıra ve tür), kaç ayda döneceği
/// ve ne kadar parayla.
pub(crate) trait Bid {
    fn firm(&self) -> usize;
    fn region(&self) -> usize;
    fn plant(&self) -> usize;
    fn kind(&self) -> Kind;
    fn payback(&self) -> u32;
    fn money(&self) -> u64;
    fn gain(&self) -> u64;
    fn deal(&self) -> DealKind;
}

impl Bid for Purchase {
    fn firm(&self) -> usize {
        self.firm
    }
    fn region(&self) -> usize {
        self.region
    }
    fn plant(&self) -> usize {
        self.plant
    }
    fn kind(&self) -> Kind {
        self.kind
    }
    fn payback(&self) -> u32 {
        self.payback
    }
    fn money(&self) -> u64 {
        self.price
    }
    fn gain(&self) -> u64 {
        self.gain
    }
    fn deal(&self) -> DealKind {
        DealKind::Buy
    }
}

impl Bid for Build {
    fn firm(&self) -> usize {
        self.firm
    }
    fn region(&self) -> usize {
        self.region
    }
    fn plant(&self) -> usize {
        self.plant
    }
    fn kind(&self) -> Kind {
        self.kind
    }
    fn payback(&self) -> u32 {
        self.payback
    }
    fn money(&self) -> u64 {
        self.cost
    }
    fn gain(&self) -> u64 {
        self.gain
    }
    fn deal(&self) -> DealKind {
        DealKind::Build
    }
}

impl Bid for Move {
    fn firm(&self) -> usize {
        Self::firm(self)
    }
    fn region(&self) -> usize {
        self.bid().region()
    }
    fn plant(&self) -> usize {
        self.bid().plant()
    }
    fn kind(&self) -> Kind {
        self.bid().kind()
    }
    fn payback(&self) -> u32 {
        self.bid().payback()
    }
    fn money(&self) -> u64 {
        self.bid().money()
    }
    fn gain(&self) -> u64 {
        self.bid().gain()
    }
    fn deal(&self) -> DealKind {
        self.bid().deal()
    }
}

/// Ayın teklifleri hamle olarak: satın almalar, kurdurmalar, yeniden kuruluşlar.
pub(crate) fn offered(purchases: &[Purchase], builds: &[Build], founds: &[Build]) -> Vec<Move> {
    (purchases.iter().cloned().map(Move::Buy))
        .chain(builds.iter().cloned().map(Move::Build))
        .chain(founds.iter().cloned().map(Move::Refound))
        .collect()
}

/// Ayın hamleleri, oynatılabilir biçimde ve firma sırasıyla: her firmanın
/// kapıdan geçen işi ya da `Hold`, sonra açık artırmada aldığı partiler, sonra
/// borcu. Aynı kapı hamleleri aynı dünyada aynı ayı verir (`Script`); açık
/// artırma ve borç bugünkü yollarında yeniden hesaplanır.
pub(crate) fn record(
    purchases: &[Purchase],
    (builds, founds): (&[Build], &[Build]),
    books: &[FirmReport],
) -> Vec<Move> {
    let lots = |firm: usize| {
        (books.iter().flat_map(|b| &b.failure.lots))
            .filter(move |l| l.buyer == Buyer::Firm(firm))
            .map(move |lot| Move::Bid { firm, lot: *lot })
    };
    (0..books.len())
        .flat_map(|firm| {
            let deal = (purchases
                .iter()
                .find(|p| p.firm == firm)
                .cloned()
                .map(Move::Buy))
            .or_else(|| (builds.iter().find(|b| b.firm == firm).cloned()).map(Move::Build))
            .or_else(|| (founds.iter().find(|b| b.firm == firm).cloned()).map(Move::Refound))
            .unwrap_or(Move::Hold { firm });
            let amount = books[firm].credit.borrowed;
            let borrow = (amount > 0).then_some(Move::Borrow { firm, amount });
            std::iter::once(deal).chain(lots(firm)).chain(borrow)
        })
        .collect()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod replay_tests;
