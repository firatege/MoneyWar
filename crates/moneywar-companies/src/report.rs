//! Aylık kayıtlar ve geçmiş.

use moneywar_society::{Region, StepReport};
use serde::Serialize;

use crate::{Decision, PayDecision, World};

/// Bir gıda şirketinin bir ayı. Para kuruştur; her ödemenin alıcısı bellidir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FoodReport {
    pub decision: Decision,
    pub jobs_before: u64,
    pub jobs: u64,
    pub staff: u64,
    /// Üretim hedefi için gereken iş sayısı.
    pub needed_jobs: u64,
    /// Bölgedeki diğer genel işler ve çalışanları.
    pub other_posts: u64,
    pub other_staff: u64,

    /// Gıda: ihtiyaç, paranın yettiği talep ve satış ayrıdır.
    pub needed: u64,
    pub demand: u64,
    pub sold: u64,
    pub opening_stock: u64,
    pub produced: u64,
    pub harvest_bps: u64,

    /// Şirketin, diğer genel işlerin ve toplumun gördüğü ortalama maaş.
    pub wage: u64,
    pub other_wage: u64,
    pub average_wage: u64,
    pub premium_bps: u32,
    pub pay_decision: PayDecision,
    /// Bu ay diğer genel işlerden şirkete geçenler.
    pub moved: u64,
    /// Maaş hesabının ay sonu: hanelere ödenen − işverenlerin borcu.
    pub pay_balance: i64,
    /// Bu ay geçerli fiyat ve gelecek ayın fiyatı.
    pub price: u64,
    pub next_price: u64,
    /// Yeni fiyatın dayandığı, normal üretimdeki birim maliyet.
    pub unit_cost: u64,
    /// Bu ayki fiyatla sepet ve temel ihtiyaçlar.
    pub basket: u64,
    pub essentials: u64,

    /// Hanelerden ve gelen işçilerden.
    pub sales: u64,
    /// Yeni sahipten; dış kaynaktır.
    pub injection: u64,
    /// İşçilere.
    pub wages: u64,
    /// Tedarikçilere (dış hesap).
    pub inputs: u64,
    /// Ustalara (dış hesap).
    pub construction: u64,
    /// Sahiplere (dış hesap).
    pub payout: u64,
    pub closing_cash: u64,

    pub profit: i64,
    pub stock_value: u64,
    pub place_value: u64,
    pub closed_places: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonthReport {
    pub society: StepReport,
    pub food: [FoodReport; Region::COUNT],
}

/// `worlds[0]` başlangıçtır; `reports[i]`, `worlds[i]`'den sonraki aydır.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct History {
    pub(crate) worlds: Vec<World>,
    pub(crate) reports: Vec<MonthReport>,
}

impl History {
    pub fn worlds(&self) -> &[World] {
        &self.worlds
    }

    pub fn reports(&self) -> &[MonthReport] {
        &self.reports
    }

    pub fn first(&self) -> &World {
        &self.worlds[0]
    }

    /// Geçmişte her zaman en az bir dünya vardır.
    pub fn last(&self) -> &World {
        &self.worlds[self.worlds.len() - 1]
    }
}
