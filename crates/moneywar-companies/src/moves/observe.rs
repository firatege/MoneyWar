//! Başın karar verirken gördüğü (`Observation`) ve kapının denetlediği kurallar
//! (`Terms`). Ay sonunda, kâr payları dağıtıldıktan sonra kurulur; bugün
//! `world.rs::deal`'a gelen her şey buradan geçer.
//!
//! Görünürlük sınırı (kasalar gizli, süren yapımlar açık) henüz uygulanmıyor:
//! yerleşik politika yalnız kendi kasasına bakar, çözücü kasaya hiç bakmaz.

use moneywar_society::Region;

use super::{Bid, Move};
use crate::{
    Firm, FirmRules,
    choose::{DealRules, draw, is_near},
    company::Local,
    firm::{Kinds, Owners},
};

const N: usize = Region::COUNT;

/// Ayın sonunda bir firma başının gördüğü: kasalar, sahiplik defterleri,
/// tesis türleri, komşuluklar, kura tohumu ve ayın yapılabilir işleri (bugünkü
/// `*::offers` sonuçları; `OpenTTD`'nin "test modu" sonucu gibi, bedel ve geri
/// ödemesiyle).
#[derive(Debug)]
pub(crate) struct Observation<'a> {
    pub month: u32,
    pub firms: &'a [Firm],
    pub owners: &'a Owners,
    pub kinds: &'a Kinds,
    pub neighbors: &'a [(Region, Region)],
    pub tie_seed: Option<u64>,
    pub offers: Vec<Move>,
}

impl Observation<'_> {
    fn at(offer: &Move) -> (usize, usize, crate::Kind) {
        (offer.firm(), offer.region(), offer.kind())
    }

    /// Firmanın komşu bölgede aynı türden tesiste seviyesi var mı (çözücünün
    /// ikinci ölçütü)?
    pub(crate) fn is_near(&self, offer: &Move) -> bool {
        is_near(Self::at(offer), (self.owners, self.kinds), self.neighbors)
    }

    /// Eşitliği bozan kura; tohum yoksa yok.
    pub(crate) fn lot(&self, offer: &Move) -> Option<u64> {
        (self.tie_seed).map(|seed| draw(seed, self.month, Self::at(offer)))
    }
}

/// Kapının kuralları: firmanın geri ödeme sınırı ve yedeği, tesislerin
/// süren yapımı (bölge ve tesis sırasıyla).
#[derive(Debug)]
pub(crate) struct Terms<'a> {
    pub rules: &'a FirmRules,
    pub deals: &'a DealRules,
    pub busy: [Vec<bool>; N],
}

impl<'a> Terms<'a> {
    /// Tesis meşgul: yapımı sürüyor ya da gelecek ay başlayacak yapımın (firma
    /// parası ya da yeniden kuruluş) parası ödenmiş.
    pub(crate) fn new(rules: &'a FirmRules, deals: &'a DealRules, locals: &[Local; N]) -> Self {
        let busy = locals.each_ref().map(|local| {
            (local.facilities())
                .map(|p| {
                    let c = &p.company;
                    c.project.is_some() || c.grant.is_some() || c.founding.is_some()
                })
                .collect()
        });
        Self { rules, deals, busy }
    }

    pub(crate) fn is_busy(&self, region: usize, plant: usize) -> bool {
        (self.busy.get(region)).is_some_and(|r| r.get(plant).copied().unwrap_or(false))
    }
}
