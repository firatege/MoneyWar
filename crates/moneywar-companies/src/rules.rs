//! Şirketlerin kuralları: mallar, tesis türleri, bölgeler ve bütün tesislerin
//! ortak davranış kuralları. Hepsi oyun değeridir, gerçek istatistik değildir.

use moneywar_society::Region;
use serde::Deserialize;

use std::collections::BTreeMap;

pub use crate::catalog::{
    FacilityRules, FeedRules, GoodRules, GoodTrade, InputRules, Local, OrderRules, ResourceRules,
    Shipping, StartRules,
};
use crate::{
    CharacterRules, CompanyError, DealRules, FailureRules, ForeignRules, MarketPriceRules,
    PurchaseRules, StateRules, WageResponseRules, kinds::Types, math::BPS,
};

/// Para ve verim için üst sınır; toplum simülasyonununkiyle aynıdır.
pub(crate) const MAX_VALUE: u64 = 1_000_000;
/// Bölge tablosunun anahtarları, `Region::ALL` sırasıyla.
pub(crate) const REGION_KEYS: [&str; Region::COUNT] = [
    "marmara",
    "ege",
    "akdeniz",
    "ic_anadolu",
    "karadeniz",
    "dogu_anadolu",
    "guneydogu_anadolu",
];
const MAX_MONTHS: u32 = 120;
/// En çok firma sayısı ve bir firmanın en çok başlangıç kasası (kuruş).
const MAX_FIRMS: usize = 16;
const MAX_FUND: u64 = 1_000_000_000_000_000;
/// Satın alma fiyatı, defter değeri payının en çok bu katı.
const MAX_PRICE_BPS: u32 = 3 * BPS;

/// Tesis seviyelerinin sahibi olan firmalar ve yatırım kasaları. Firma sayısı
/// `input_bps` listesinin uzunluğudur. Oyun başında bütün seviyeler bağımsızdır;
/// firmaların yalnız parası vardır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirmRules {
    /// Her firmanın başlangıç kasası (kuruş). Kasa sınırı bunun altına inmez.
    pub start_fund: u64,
    /// Tesisin kâr payından firma kasasında kalan kısım.
    pub keep_bps: u32,
    /// Kasa, tesislerin aylık bütün giderinin bu katını aşarsa fazlası sahibine gider…
    pub cap_months: u32,
    /// …her ay bu kadarda biri.
    pub cap_payout_months: u32,
    /// Firmaların verimi, firma başına bir değer (10.000 = normal): tesisin
    /// gerçekten ödediği dış girdi bedeli seviye ağırlıklı ortalamayla düşer;
    /// fiyat tesisin kendi bedelinden kurulur.
    pub input_bps: Vec<u32>,
    /// Firmalar seviye kurdurur (ve satın alma kuralı varsa satın alır) mı?
    /// Yoksa firmaların hiç işi yoktur.
    pub deals: Option<DealRules>,
    /// Firmalar bağımsız seviye satın alır mı? İşlem kuralı da olmalıdır.
    pub purchase: Option<PurchaseRules>,
    /// Eşitliği bozan kuranın tohumu. Yoksa eşit kalan seçimde kimse seçilmez.
    #[serde(default)]
    pub tie_seed: Option<u64>,
    /// Firmalar tesis zararını paylaşır; içinde iflas kuralı da olabilir
    /// (`failure`). Yoksa ikisi de yoktur.
    #[serde(default)]
    pub failure: Option<FailureRules>,
    /// Firma karakterleri, firma sırasıyla (`character`); yoksa her firma ortak
    /// kuralla (`deals`) çalışır.
    #[serde(default)]
    pub characters: Option<Vec<CharacterRules>>,
    /// Devlet kredisi (`credit`); yoksa firmalar yalnız kendi parasıyla iş yapar.
    #[serde(default)]
    pub credit: Option<crate::CreditRules>,
}

/// Bölgeler arası ticaret; taşıma ücreti malın kuralındadır (`GoodRules.trade`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeRules {
    /// Komşu bölgeler; her komşuluk iki yönlüdür ve bir adımdır.
    pub neighbors: Vec<(Region, Region)>,
    /// Siparişin ucuz alınan kısmı, fiyat farkı yüzdesinin kaç katı (20.000 = 2)
    /// ve en çok ne kadar?
    pub gap_use_bps: u32,
    pub max_cheap_bps: u32,
    /// Satıcının yerel siparişten başka ayırdığı yedek, siparişe göre.
    pub reserve_bps: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanyRules {
    /// Mallar; her malı tek tesis türü üretir.
    pub goods: Vec<GoodRules>,
    /// Tesis türleri. Bir türün numarası bu listedeki yeridir; bölgenin
    /// tesisleri bu sırayla tutulur.
    pub facilities: Vec<FacilityRules>,
    /// Bölge başına (anahtar bölgenin adı, ör. `"ic_anadolu"`) kaynakların verimi.
    pub regions: BTreeMap<String, BTreeMap<String, ResourceRules>>,
    /// Yoksa bölgeler arası ticaret kapalıdır.
    pub trade: Option<TradeRules>,
    /// Yoksa bütün tesisler bağımsız sahiplidir.
    pub firms: Option<FirmRules>,
    /// Dış ticaret (kapılar, gümrük, dış pazarlar); yoksa oyun dış ticaretsizdir.
    #[serde(default)]
    pub foreign: Option<ForeignRules>,
    /// Devlet (vergi, otomatik gümrük); yoksa devletin kararı yoktur.
    #[serde(default)]
    pub state: Option<StateRules>,
    /// Kâr payları birim maliyete göredir. Fiyat `normal` ile başlar, stok
    /// normalken ona döner; hep `min` ile `max` arasına doğru gider.
    pub normal_margin_bps: u32,
    pub min_margin_bps: u32,
    pub max_margin_bps: u32,
    /// Fiyat kaç ayda bir, en çok yüzde kaç değişir?
    pub price_months: u32,
    pub price_step_bps: u32,
    /// Fiyat `min`–`max` aralığının dışındaysa her ay en çok bu kadar yaklaşır.
    pub catch_up_bps: u32,
    /// Satıştan kalan stok, aylık talebe göre: azsa fiyat artar, çoksa düşer.
    pub low_stock_bps: u32,
    pub high_stock_bps: u32,
    /// Beklenen talep ve verimin öğrenilme hızı.
    pub learning_bps: u32,
    /// Beklenen doluluk bundan az sayılmaz; işçi yokken boş iş yığılmaz.
    pub min_fill_bps: u32,
    /// Satıştan sonra kalması istenen stok, aylık talebe göre.
    pub spare_stock_bps: u32,
    /// Stok farkının bir ayda ne kadarı üretimle kapatılır?
    pub stock_speed_bps: u32,
    /// Kadro farkı `band`'dan büyükse şirket harekete geçer; aylık değişim
    /// farkı ve `step`'i aşmaz (ikisi de en az 1 iş).
    pub staff_band_bps: u32,
    pub staff_step_bps: u32,
    pub hire_months: u32,
    pub cut_months: u32,
    /// Kaç ay zarardan sonra, kasası da azalmışsa, kadro küçülür?
    pub loss_months: u32,
    /// Doluluk `low`'un altında kalırsa prim artar, `high`'ın üstünde kalırsa
    /// düşer; arada beklenir. Prim tavanı 0 ise maaş sabittir.
    pub pay_low_fill_bps: u32,
    pub pay_high_fill_bps: u32,
    pub pay_step_bps: u32,
    pub max_premium_bps: u32,
    pub pay_rise_months: u32,
    /// İlk düşüşten önceki bekleme ve sonraki düşüşlerin arası.
    pub pay_fall_wait: u32,
    pub pay_fall_months: u32,
    /// Prim %100 olsaydı diğer işçilerin bir ayda şirkete geçecek kısmı.
    pub move_bps: u32,
    /// Yedek ve başlangıç parası, aylık maaş gideri olarak.
    pub reserve_months: u32,
    pub start_cash_months: u32,
    /// Kârın sahiplere ödenen kısmı.
    pub payout_bps: u32,
    /// Fazla kasa kaç ayda dağıtılır? 0 = dağıtılmaz.
    pub extra_payout_months: u32,
    /// Başlangıçta iş yerlerinin ne kadarı kullanılır?
    pub start_use_bps: u32,
    pub busy_use_bps: u32,
    pub busy_months: u32,
    pub idle_use_bps: u32,
    pub idle_months: u32,
    /// Bir seferde açılan ya da kapanan seviyeler, tesisin seviyelerine göre
    /// (en az bir seviye).
    pub capacity_step_bps: u32,
    /// Bir seviyenin iş yeri, tesisin başlangıç kapasitesine göre. Her tesiste
    /// başlangıçta bir kez hesaplanır ve oyun boyunca sabittir; kapasite her
    /// zaman tam seviyedir.
    pub level_bps: u32,
    pub build_months: u32,
    /// Kapalı tesisin yeniden kurulması kârlı göründükten sonra firmalara
    /// tanınan süre: bu kadar ay üst üste kârlı görünür ve hiçbir firma kurmazsa
    /// bağımsızlar (ülkenin küçük sahipleri) kendi paralarıyla kurar.
    pub found_wait_months: u32,
    /// Yeni iş yerinin bedeli, başlangıçtaki aylık maaş olarak.
    pub place_cost_wages: u32,
    /// Pazar fiyatı (`pricing`); yoksa fiyat maliyet-artı kuralıyla.
    #[serde(default)]
    pub market_price: Option<MarketPriceRules>,
    /// Ücret tepkisi (`pay`); yoksa bugünkü ücret kuralı.
    #[serde(default)]
    pub wage_response: Option<WageResponseRules>,
    /// Gelirle esneyen hane talebi (`extra`); yoksa haneler yalnız temel sepeti
    /// alır.
    #[serde(default)]
    pub household_demand: Option<crate::extra::HouseholdDemandRules>,
    /// Tohumlu şans (`luck`): başlangıçta bölge verimi ve boyu, hasat ve dış
    /// fiyat şokları; yoksa oyun şanssızdır.
    #[serde(default)]
    pub luck: Option<crate::luck::LuckRules>,
    /// Kötü hasatta beklenen talep düşmez (`market::learn`): toprağın tuttuğu
    /// satış alıcının isteği sayılmaz. Yoksa (`false`) bugünkü kural.
    #[serde(default)]
    pub harvest_hold: bool,
    /// Firma girişimi, yaş sırası ve zarar payı gecikmesi (`venture`); yoksa
    /// firmalar tesisin istediği adıma para verir (bugünkü kural).
    #[serde(default)]
    pub ventures: Option<crate::VentureRules>,
}

impl CompanyRules {
    /// JSON'dan okur ve doğrular.
    pub fn from_json(json: &str) -> Result<Self, CompanyError> {
        let rules: Self = serde_json::from_str(json)?;
        rules.validate()?;
        Ok(rules)
    }

    /// Aynı kurallar, `id` türü `change` ile değişmiş (deneme ve testler için;
    /// doğrulama simülasyon kurulurken). Böyle bir tür yoksa kurallar aynıdır.
    #[must_use]
    pub fn with_type(self, id: &str, change: impl Fn(FacilityRules) -> FacilityRules) -> Self {
        let facilities = (self.facilities.into_iter())
            .map(|f| if f.id == id { change(f) } else { f })
            .collect();
        Self { facilities, ..self }
    }

    /// Aynı kurallar, bütün türlerin çekirdek kadrosu `crew`.
    #[must_use]
    pub fn with_core_crew(self, crew: u64) -> Self {
        let facilities = (self.facilities.into_iter())
            .map(|f| FacilityRules {
                core_crew: crew,
                ..f
            })
            .collect();
        Self { facilities, ..self }
    }

    /// Aynı kurallar, `resource` kaynağının bölge sırasıyla verimi `land`. Bölge
    /// anahtarları gönderilen adlardır (`"ic_anadolu"` gibi).
    #[must_use]
    pub fn with_land(self, resource: &str, land: [u32; Region::COUNT]) -> Self {
        let regions = (self.regions.into_iter())
            .map(|(key, resources)| {
                let at = REGION_KEYS.iter().position(|k| *k == key);
                let resources = match at {
                    Some(at) => {
                        let mut next = resources;
                        next.insert(
                            resource.to_owned(),
                            ResourceRules {
                                yield_bps: land[at],
                            },
                        );
                        next
                    }
                    None => resources,
                };
                (key, resources)
            })
            .collect();
        Self { regions, ..self }
    }

    pub(crate) fn validate(&self) -> Result<(), CompanyError> {
        let error = |reason| Err(CompanyError::InvalidRules(reason));
        let margins = [
            self.min_margin_bps,
            self.normal_margin_bps,
            self.max_margin_bps,
        ];
        if !margins.is_sorted() || self.max_margin_bps > BPS {
            return error("kâr payları küçükten büyüğe sıralı ve en çok %100 olmalı");
        }
        if self.low_stock_bps > self.high_stock_bps
            || self.high_stock_bps.max(self.spare_stock_bps) > 12 * BPS
        {
            return error("stok sınırları sıralı ve en çok 12 aylık olmalı");
        }
        if self.payout_bps > BPS || self.idle_use_bps > self.busy_use_bps {
            return error("kâr payı en çok %100 olmalı; küçülme sınırı büyümeyi aşamaz");
        }
        if self.pay_low_fill_bps > self.pay_high_fill_bps
            || self.pay_fall_months > self.pay_fall_wait
            || self.max_premium_bps.max(self.move_bps) > BPS
        {
            return error("maaş sınırları sıralı, prim ve geçiş en çok %100 olmalı");
        }
        let shares = [
            self.pay_low_fill_bps,
            self.pay_high_fill_bps,
            self.pay_step_bps,
            self.learning_bps,
            self.min_fill_bps,
            self.stock_speed_bps,
            self.staff_band_bps,
            self.staff_step_bps,
            self.price_step_bps,
            self.catch_up_bps,
            self.start_use_bps,
            self.busy_use_bps,
            self.capacity_step_bps,
            self.level_bps,
        ];
        if shares.iter().any(|s| !(1..=BPS).contains(s)) {
            return error("hızlar ve oranlar 0'dan büyük, en çok %100 olmalı");
        }
        self.validate_types()?;
        self.validate_trade()?;
        self.validate_firms()?;
        crate::character::validate(self)?;
        crate::credit::validate(self)?;
        if let Some(ventures) = &self.ventures {
            ventures.validate(self)?;
        }
        self.validate_months()?;
        if let Some(market) = &self.market_price {
            market.validate()?;
        }
        if let Some(wage) = &self.wage_response {
            wage.validate()?;
        }
        crate::extra::resolve(self, &Types::new(self)?)?;
        crate::foreign::validate(self)?;
        crate::luck::validate(self)?;
        crate::state::rules::validate(self)
    }

    /// Tür tablosu kurulur (mallar, tesisler ve bölgeler `catalog`'da
    /// doğrulanır) ve her bölgede her türün kural kopyası çıkar.
    fn validate_types(&self) -> Result<(), CompanyError> {
        let types = Types::new(self)?;
        for region in Region::ALL {
            for facility in types.all() {
                facility.rules(self, region)?;
            }
        }
        Ok(())
    }

    fn validate_trade(&self) -> Result<(), CompanyError> {
        let is_valid = self.trade.as_ref().is_none_or(|trade| {
            trade.gap_use_bps <= 100 * BPS
                && trade.max_cheap_bps <= BPS
                && trade.reserve_bps <= 12 * BPS
                && trade.neighbors.iter().all(|(a, b)| a != b)
        });
        if is_valid {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "ticaret sayıları sınırların dışında ya da bölge kendi komşusu",
            ))
        }
    }

    fn validate_firms(&self) -> Result<(), CompanyError> {
        let is_valid = self.firms.as_ref().is_none_or(|firms| {
            let count = firms.input_bps.len();
            (1..=MAX_FIRMS).contains(&count)
                && firms.start_fund <= MAX_FUND
                && firms.keep_bps <= BPS
                && firms.cap_months <= MAX_MONTHS
                && (1..=MAX_MONTHS).contains(&firms.cap_payout_months)
                && (firms.input_bps.iter()).all(|input| (BPS / 2..=2 * BPS).contains(input))
                && firms.deals.is_none_or(|deals| {
                    deals.payback_months.max(deals.bad_payback_months) <= 2 * MAX_MONTHS
                        && deals.bad_demand_bps <= BPS
                })
                && firms.purchase.is_none_or(|purchase| {
                    firms.deals.is_some() && (1..=MAX_PRICE_BPS).contains(&purchase.price_bps)
                })
                && (firms.failure.and_then(|f| f.bankruptcy)).is_none_or(|b| {
                    firms.deals.is_some()
                        && firms.tie_seed.is_some()
                        && (1..=MAX_PRICE_BPS).contains(&b.floor_bps)
                        && b.found_wait_months > self.build_months.saturating_add(1)
                        && b.found_wait_months <= MAX_MONTHS
                })
        });
        if is_valid {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "1–16 firma; kalan pay en çok %100, süreler en çok 120 ay, verim %50–200 olmalı; geri ödeme en çok 240 ay; satın alma ve iflas işlem kuralı ister (iflas kura tohumu da), fiyat ve taban değerin en çok 3 katı, yeni firma beklemesi yapımdan uzun",
            ))
        }
    }

    fn validate_months(&self) -> Result<(), CompanyError> {
        let waits = [
            self.pay_rise_months,
            self.pay_fall_wait,
            self.pay_fall_months,
            self.price_months,
            self.hire_months,
            self.cut_months,
            self.loss_months,
            self.busy_months,
            self.idle_months,
            self.build_months,
            self.found_wait_months,
        ];
        let amounts = [
            self.reserve_months,
            self.start_cash_months,
            self.extra_payout_months,
            self.place_cost_wages,
        ];
        if waits.contains(&0) || waits.iter().chain(&amounts).any(|m| *m > MAX_MONTHS) {
            return Err(CompanyError::InvalidRules(
                "bekleme süreleri 1–120, diğer süreler en çok 120 ay olmalı",
            ));
        }
        Ok(())
    }
}
