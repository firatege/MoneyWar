//! Aylık kayıtlar ve geçmiş.

use moneywar_society::{Region, StepReport};
use serde::Serialize;

use crate::{
    Build, Decision, FirmReport, Kind, PayDecision, Purchase, Refound, Route, TradeReason, World,
};

/// Bir tesisin şirket olarak bir ayı. Para kuruştur; her ödemenin alıcısı
/// bellidir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompanyReport {
    pub decision: Decision,
    pub jobs_before: u64,
    pub jobs: u64,
    pub staff: u64,
    /// Üretim hedefi için gereken iş sayısı.
    pub needed_jobs: u64,

    /// Hanelere satan tesiste malın beslediği ihtiyaç, bunun paranın yettiği
    /// kısmı ve hanelere satılan. Malını tesislere satanda ihtiyaç ve talep;
    /// yerel sipariş − ucuz dış alım + dış satıştır.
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

    /// Hanelerden ya da malı girdi olarak kullanan tesislerden.
    pub sales: u64,
    /// İşçilere.
    pub wages: u64,
    /// Tedarikçilere (dış hesap).
    pub inputs: u64,
    /// Girdilerin üreticilerine ve taşımacıya; girdisiz tesiste sıfırdır.
    pub purchases: u64,
    /// Ustalara (dış hesap).
    pub construction: u64,
    /// Firmanın yatırım kasasından gelen ve kullanılan yapım payı.
    pub grant: u64,
    /// Firmanın parasından yapıma gitmeyen kısım; tesisin kasasına girmez,
    /// bütünüyle parayı ödeyen firmaya (`grant_firm`) döner.
    pub returned: u64,
    /// Bu ay kullanılan ya da geri dönen yapım parasını ödeyen firma.
    pub grant_firm: Option<usize>,
    /// Kapalı tesisi yeniden kuranların getirip kasaya giren parası (yapım ve
    /// açılış kasası) ve kuran firma (`None`: bağımsızlar; para dışarıdan gelir).
    pub founding: u64,
    pub founding_firm: Option<usize>,
    /// Bu ay biten yapımın iş yerleri ve parasını ödeyen firma (`None`: tesisin
    /// kendi kasası; yeni seviyeler bağımsızdır).
    pub opened_places: u64,
    pub opened_for: Option<usize>,
    /// Sahiplere (dış hesap).
    pub payout: u64,
    pub closing_cash: u64,

    pub profit: i64,
    pub stock_value: u64,
    pub place_value: u64,
    pub closed_places: u64,
    /// Tesis kapanırken hurdaya çıkan mal (birim); değeri kâra zarar olarak girer.
    pub scrapped: u64,
}

/// Bir tesisin bir girdisinin bir ayı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaterialsReport {
    pub opening: u64,
    pub used: u64,
    /// Yalnız girdiler yetmediği için yapılamayan çıktı; yalnız üretimi
    /// sınırlayan (en kıt) girdide yazılır, diğerlerinde sıfırdır.
    pub missing: u64,
    pub ordered: u64,
    /// Yerel ve dışarıdan alınan.
    pub bought: u64,
    pub imported: u64,
    /// Dışarıdan alınanın, daha ucuz olduğu için alınan kısmı.
    pub cheap: u64,
    /// Diğer bölgelerin üreticilerine ve taşımacıya ödenen.
    pub import_cost: u64,
    pub freight: u64,
    pub reason: TradeReason,
    pub closing: u64,
    /// Tesis kapanırken hurdaya çıkan girdi; `closing` ondan sonraki stoktur.
    pub scrapped: u64,
    /// En son alımın, taşıma dahil birim maliyeti.
    pub cost: u64,
    /// Kâr hesabındaki sabit birim değer.
    pub value: u64,
}

/// Bir tesisin bir ayı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FacilityReport {
    /// Tesisin türü (malı da bu numarayla anılır).
    pub kind: Kind,
    pub company: CompanyReport,
    /// Girdi başına, türün girdi sırasıyla; girdisiz türde boş.
    pub materials: Vec<MaterialsReport>,
}

/// Bir bölgede hanelere satılan bir malın bir aylık pazarı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MarketReport {
    /// Mal: onu üreten türün numarası.
    pub good: Kind,
    /// Hanelerin ihtiyacı, bunun paralarının yettiği kısmı ve aldıkları. Arz
    /// beslemeyen malda hepsi sıfırdır.
    pub needed: u64,
    pub demand: u64,
    pub sold: u64,
    /// Ay başında satılabilecek: tesisin stoğu.
    pub available: u64,
    /// Hanelerin ödediği fiyat (tesisin fiyatı) ve toplam ödedikleri.
    pub price: u64,
    pub paid: u64,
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
    /// Arz besleyen malların bu ayki fiyatıyla sepet ve temel ihtiyaçlar.
    pub basket: u64,
    pub essentials: u64,
    /// Mal başına (malı üreten türün numarasıyla) dışarıya satılan.
    pub exported: Vec<u64>,
    /// Hanelere satan tesislerin pazarları, tesis sırasıyla.
    pub markets: Vec<MarketReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonthReport {
    pub society: StepReport,
    /// Bölge başına bütün tesisler, tesis sırasıyla (tür numarasıyla artan).
    pub facilities: [Vec<FacilityReport>; Region::COUNT],
    pub firms: Vec<FirmReport>,
    /// Bu ay firmaların satın aldığı bağımsız seviyeler; para bağımsız
    /// sahiplere, oyun dışına gider.
    pub purchases: Vec<Purchase>,
    /// Bu ay firmaların parasını ödediği büyüme adımları; yapım gelecek ay başlar.
    pub builds: Vec<Build>,
    /// Bu ay yeniden kurulan kapalı tesisler (firma ya da bağımsızlar); ilk adımın
    /// yapımı gelecek ay başlar.
    pub refounds: Vec<Refound>,
    /// Çözülemeyen eşitlik yüzünden kimsenin yapmadığı işler.
    pub ties: Ties,
    pub regions: [RegionReport; Region::COUNT],
    pub routes: Vec<Route>,
}

/// Eşitlik bozulamadığı için vazgeçilen seçimler.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Ties {
    /// Bir firmanın en iyi teklifleri eşit kaldı (bölgeler ya da tesisler arasında).
    pub firms: u32,
    /// Bir tesiste iki firmanın teklifi eşit kaldı.
    pub regions: u32,
    /// Kurallardaki kura tohumuyla çözülen eşitlikler (firma ve tesis seçimleri).
    pub drawn: u32,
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
