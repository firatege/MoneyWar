//! Aylık kayıtlar ve geçmiş.

use moneywar_society::{Region, StepReport};
use serde::Serialize;

use crate::{
    Build, Decision, Direction, FirmReport, ForeignRoute, Kind, LossReport, PayDecision, Purchase,
    Refound, Route, StateReport, TradeReason, World,
};

/// Bir tesisin şirket olarak bir ayı. Para kuruştur; her ödemenin alıcısı
/// bellidir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompanyReport {
    pub decision: Decision,
    pub jobs_before: u64,
    pub jobs: u64,
    /// Genel işçiler.
    pub staff: u64,
    /// Nitelikli işler (`skills`): teknik, uzmanlık; işlerin payı ve dolu
    /// olanlar. İşleri hep genel olan türde yok.
    #[serde(skip_serializing_if = "is_none_pair")]
    pub skilled_posts: [u64; 2],
    #[serde(skip_serializing_if = "is_none_pair")]
    pub skilled: [u64; 2],
    /// Nitelikli işçiye ödenen, toplumun teknik ve uzmanlık maaşı (karışımsız
    /// türde yok).
    #[serde(skip_serializing_if = "is_none_pair")]
    pub skilled_wages: [u64; 2],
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
    /// Devletin hazineden gelen ve yapıma giden parası, kullanılmayıp hazineye
    /// dönen kısmı ve bu ay biten yapımın kamunun olması (`state::public`).
    #[serde(skip_serializing_if = "is_zero")]
    pub public_grant: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub public_returned: u64,
    #[serde(skip_serializing_if = "crate::company::is_false")]
    pub opened_public: bool,
    /// Sahiplere (dış hesap).
    pub payout: u64,
    /// `payout`'un kamu seviyelerine düşen, hazineye giden payı.
    #[serde(skip_serializing_if = "is_zero")]
    pub public_payout: u64,
    /// Sermaye çağrısıyla ay sonunda kasaya giren (`capital`; yalnız pazar
    /// fiyatı kuralında): sahiplerin seviyelerine düşen; `capital_outside`
    /// bunun bağımsız sahiplerden (dışarıdan) gelen kısmı, kalanı firmalardan.
    #[serde(skip_serializing_if = "is_zero")]
    pub capital: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub capital_outside: u64,
    /// Zarar paylaşımı (`failure`); kural yokken boş, yazılmaz.
    #[serde(skip_serializing_if = "LossReport::is_empty")]
    pub losses: LossReport,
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
    /// Girdinin malı: onu üreten türün numarası.
    pub good: Kind,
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
    /// Yurt dışından alınan, bunun ucuz alım kısmı, pazara ödenen, dış ve iç
    /// taşıma, ithalat vergisi. `imported`, `cheap`, `import_cost` ve `freight`
    /// yalnız yurt içidir; `bought` hepsini içerir.
    pub abroad: u64,
    pub abroad_cheap: u64,
    pub abroad_cost: u64,
    pub abroad_freight: u64,
    pub tariff: u64,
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
    /// Gelirle esneyen ek tüketim (`extra`): istenen, alınan (temel alımdan
    /// artan stoktan) ve ödenen. Temel sepete (`needed`, `demand`, `sold`,
    /// `paid`) dahil değildir; kural yoksa sıfır.
    #[serde(skip_serializing_if = "is_zero")]
    pub extra_demand: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub extra_sold: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub extra_paid: u64,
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
    /// Maaş hesabının ay sonu: hanelere ödenen (devlet payı hariç) − işverenlerin
    /// borcu.
    pub pay_balance: i64,
    /// Devletin bu ay bölgenin hanelerine maaş olarak verdiği (eğitim bedeli) ve
    /// ortalama maaşın içindeki devlet payı (genel işçi başına).
    #[serde(skip_serializing_if = "is_zero")]
    pub state_pay: u64,
    #[serde(skip_serializing_if = "is_zero")]
    pub wage_bonus: u64,
    /// Arz besleyen malların bu ayki fiyatıyla sepet ve temel ihtiyaçlar.
    pub basket: u64,
    pub essentials: u64,
    /// Hanelerin bu ayki ek harcama bütçesi: sepeti aşan gelirin
    /// `spend_extra_bps`'i. Harcanmayan kısmı yok olur; kural yoksa sıfır.
    #[serde(skip_serializing_if = "is_zero")]
    pub extra_budget: u64,
    /// Mal başına (malı üreten türün numarasıyla) başka bölgelere satılan.
    pub exported: Vec<u64>,
    /// Mal başına yurt dışına satılan ve pazarların istediği (dış ticaret
    /// yokken sıfır).
    pub exported_abroad: Vec<u64>,
    pub abroad_wanted: Vec<u64>,
    /// Hanelere satan tesislerin pazarları, tesis sırasıyla.
    pub markets: Vec<MarketReport>,
    /// Devlete satışlar (devlet alımı yoksa boş): mal başına en çok bir satır.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub state_sales: Vec<crate::state::BuyLine>,
}

const fn is_none_pair(value: &[u64; 2]) -> bool {
    value[0] == 0 && value[1] == 0
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonthReport {
    /// Ayın hamleleri, firma sırasıyla (`moves::record`): kapıdan geçen iş ya da
    /// `Hold`, açık artırma partileri, borç. Yalnız bellekte; kayda yazılmaz.
    #[serde(skip)]
    pub moves: Vec<crate::Move>,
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
    /// Pazar fiyatları, bölge sonra tesis sırasıyla (pazar fiyatı kuralı yoksa
    /// boş).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prices: Vec<crate::PriceReport>,
    /// Dış ticaret; kurallarda dış pazar yoksa `None`.
    pub foreign: Option<ForeignReport>,
    /// Sürmekte olan şans şokları (`luck`); yoksa yazılmaz.
    #[serde(skip_serializing_if = "crate::LuckReport::is_empty")]
    pub luck: crate::LuckReport,
    /// Devlet: hazinenin satırları, dışarı giden kâr payı, okul açığı, gümrük
    /// incelemeleri.
    pub state: StateReport,
    /// Girişimler, yaş sırası ve gecikme (`venture`); kural yokken boş, yazılmaz.
    #[serde(skip_serializing_if = "crate::VentureReport::is_empty")]
    pub ventures: crate::VentureReport,
}

/// Bir ayın dış ticareti: gönderiler, gümrük, ay sonu hazine ve teklifler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ForeignReport {
    /// İthalat ve ihracat, ticaret sırasıyla (mal başına).
    pub routes: Vec<ForeignRoute>,
    pub import_tariffs: u64,
    pub export_tariffs: u64,
    /// Ay sonundaki hazine (yalnız gümrükle birikir).
    pub treasury: u64,
    /// Ayın teklifleri: pazar × mal.
    pub quotes: Vec<QuoteReport>,
}

impl ForeignReport {
    /// Aynı kayıt, ay sonu hazinesiyle.
    pub(crate) fn with_treasury(self, treasury: u64) -> Self {
        Self { treasury, ..self }
    }

    /// Yöne göre gönderilen birim ve değer (ithalatta sınırdaki değer: pazar
    /// fiyatı + dış taşıma; ihracatta dış alıcının ödediği: üreticinin fiyatı −
    /// ihracat primi).
    #[must_use]
    pub fn value(&self, direction: Direction) -> (u128, u128) {
        (self.routes.iter().filter(|r| r.direction == direction)).fold((0, 0), |(u, v), r| {
            let unit = match direction {
                Direction::Import => u128::from(r.price) + u128::from(r.sea_freight),
                Direction::Export => u128::from(r.price.saturating_sub(r.premium)),
            };
            (u + u128::from(r.units), v + u128::from(r.units) * unit)
        })
    }
}

/// Bir pazarın bir maldaki aylık teklifi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuoteReport {
    pub partner: usize,
    pub good: Kind,
    /// `Import`: pazar satar; `Export`: pazar alır.
    pub direction: Direction,
    pub depth: u64,
    pub gates: Vec<GateReport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GateReport {
    pub gateway: usize,
    pub price: u64,
    pub sea_freight: u64,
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
    /// Birden çok firmanın aynı tesisi seçtiği yarışlar (ölçüm için; kayda
    /// yazılmaz).
    #[serde(skip)]
    pub contested: u32,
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
