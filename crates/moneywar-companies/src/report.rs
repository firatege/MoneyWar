//! Aylık kayıtlar ve geçmiş.

use moneywar_society::{Region, StepReport};
use serde::Serialize;

use crate::{
    Closed, Decision, EntryReport, FirmReport, PayDecision, Purchase, Route, TradeReason, World,
};

/// Bir gıda ya da ham madde şirketinin bir ayı. Para kuruştur; her ödemenin
/// alıcısı bellidir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompanyReport {
    pub decision: Decision,
    pub jobs_before: u64,
    pub jobs: u64,
    pub staff: u64,
    /// Üretim hedefi için gereken iş sayısı.
    pub needed_jobs: u64,

    /// Gıda tesisinde `needed`, bölgenin ihtiyacından kendi payıdır. `demand`,
    /// kendi payından istenen ve başkasının eksiği için verilen mal; `sold`,
    /// dükkâna verdiğidir. Ham maddede ihtiyaç ve talep; yerel sipariş − ucuz dış alım + dış satıştır.
    pub needed: u64,
    pub demand: u64,
    pub sold: u64,
    pub opening_stock: u64,
    pub produced: u64,
    pub harvest_bps: u64,

    pub wage: u64,
    pub premium_bps: u32,
    pub pay_decision: PayDecision,
    /// Bu ay diğer genel işlerden şirkete geçenler.
    pub moved: u64,
    /// Bu ay geçerli fiyat ve gelecek ayın fiyatı.
    pub price: u64,
    pub next_price: u64,
    /// Yeni fiyatın dayandığı, normal üretimdeki birim maliyet.
    pub unit_cost: u64,

    /// Gıda: bölgenin dükkânından. Ham madde: gıda tesislerinden.
    pub sales: u64,
    /// Yeni sahipten; dış kaynaktır.
    pub injection: u64,
    /// İşçilere.
    pub wages: u64,
    /// Tedarikçilere (dış hesap).
    pub inputs: u64,
    /// Ham madde şirketlerine ve taşımacıya; ham madde şirketinde sıfırdır.
    pub purchases: u64,
    /// Ustalara (dış hesap).
    pub construction: u64,
    /// Firmanın yatırım kasasından gelen ve kullanılan yapım payı.
    pub grant: u64,
    /// Yapım başlamadığı için firmaya geri dönen pay; tesisin kasasına girmez.
    pub returned: u64,
    /// Sahiplere (dış hesap).
    pub payout: u64,
    pub closing_cash: u64,

    pub profit: i64,
    pub stock_value: u64,
    pub place_value: u64,
    pub closed_places: u64,
}

/// Bir gıda tesisinin bir aylık ham maddesi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaterialsReport {
    pub opening: u64,
    pub used: u64,
    /// Yalnız ham madde yetmediği için yapılamayan gıda.
    pub missing: u64,
    pub ordered: u64,
    /// Yerel ve dışarıdan alınan.
    pub bought: u64,
    pub imported: u64,
    /// Dışarıdan alınanın, daha ucuz olduğu için alınan kısmı.
    pub cheap: u64,
    /// Diğer bölgelerin ham madde şirketlerine ve taşımacıya ödenen.
    pub import_cost: u64,
    pub freight: u64,
    pub reason: TradeReason,
    pub closing: u64,
    /// En son alımın, taşıma dahil birim maliyeti.
    pub cost: u64,
    /// Kâr hesabındaki sabit birim değer.
    pub value: u64,
}

/// Bir gıda tesisinin bir ayı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlantReport {
    pub company: CompanyReport,
    pub materials: MaterialsReport,
    /// Bu ayki müşteri payı puanı.
    pub points: u64,
}

/// Bir bölgenin bir aylık gıda pazarı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MarketReport {
    /// Hanelerin ihtiyacı, bunun paralarının yettiği kısmı ve aldıkları.
    pub needed: u64,
    pub demand: u64,
    pub sold: u64,
    /// Ay başında satılabilecek gıda: dükkândaki ve bütün tesislerdeki.
    pub available: u64,
    /// Dükkânda ay sonunda kalan.
    pub left: u64,
    /// Hanelerin gördüğü ortalama fiyat ve toplam ödedikleri.
    pub price: u64,
    pub paid: u64,
    /// Fiyat hesabının ay sonu: hanelerin ödediği − tesislere ödenen.
    pub balance: i64,
}

/// Bir bölgenin, şirketlerin ortak kullandığı kayıtları.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegionReport {
    /// Şirketlerin dışındaki genel işler ve çalışanları.
    pub other_posts: u64,
    pub other_staff: u64,
    pub other_wage: u64,
    /// Toplumun gördüğü ortalama maaş.
    pub average_wage: u64,
    /// Maaş hesabının ay sonu: hanelere ödenen − işverenlerin borcu.
    pub pay_balance: i64,
    /// Bu ayki gıda fiyatıyla sepet ve temel ihtiyaçlar.
    pub basket: u64,
    pub essentials: u64,
    /// Bölgenin ham madde şirketinin dışarıya sattığı.
    pub exported: u64,
    pub market: MarketReport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonthReport {
    pub society: StepReport,
    pub plants: [Vec<PlantReport>; Region::COUNT],
    pub firms: Vec<FirmReport>,
    pub entries: EntryReport,
    /// Bu ay firmaların satın aldığı bağımsız tesisler; para eski sahiplerine,
    /// oyun dışına gider.
    pub purchases: Vec<Purchase>,
    /// Ay sonunda kapanan tesisler; `plants` içindeki sıralarıyla.
    pub closed: Vec<Closed>,
    pub raw: [CompanyReport; Region::COUNT],
    pub regions: [RegionReport; Region::COUNT],
    pub routes: Vec<Route>,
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
