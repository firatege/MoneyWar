//! Gıda şirketinin kuralları. Hepsi oyun değeridir, gerçek istatistik değildir.

use moneywar_society::Region;
use serde::Deserialize;

use crate::{
    CompanyError, EntryRules, PurchaseRules,
    math::{BPS, share},
};

/// Para ve verim için üst sınır; toplum simülasyonununkiyle aynıdır.
pub(crate) const MAX_VALUE: u64 = 1_000_000;
const MAX_MONTHS: u32 = 120;
/// En verimli toprak normalin 10 katıdır.
const MAX_LAND_BPS: u32 = 10 * BPS;
pub(crate) const MAX_PLANTS: usize = 7;
/// Tesislerin başlangıçtaki toplam boyu, tek şirketin en çok 1,5 katıdır.
const MAX_TOTAL_SIZE_BPS: u32 = BPS + BPS / 2;
const MAX_POWER: u32 = 32;
const MAX_CORE_CREW: u64 = 1_000;
/// Firma kayması bölge sayısından küçük olmalıdır. Bölge sayısı (7) asal
/// olduğundan bir firmanın tesisleri hep ayrı bölgelere düşer.
const MAX_SHIFT: u32 = 6;
const _: () = assert!(MAX_SHIFT as usize + 1 == Region::COUNT);
/// En çok firma sayısı ve bir firmanın en çok başlangıç kasası (kuruş).
const MAX_FIRMS: usize = 16;
const MAX_FUND: u64 = 1_000_000_000_000_000;
/// Satın alma fiyatı, defter değerinin en çok bu katı.
const MAX_PRICE_BPS: u32 = 3 * BPS;

/// Ham madde şirketinin gıda şirketinden farkı ve ham madde siparişi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawRules {
    /// Bir işçinin normal toprakta bir ayda ürettiği ham madde.
    pub output_per_worker: u64,
    /// Üretilen ham madde başına dış girdi (kuruş).
    pub input_cost: u64,
    /// Üretimden sonra gıda şirketinde kalması istenen ham madde, aylık talebe
    /// göre; farkın bir ayda ne kadarı sipariş edilir?
    pub spare_bps: u32,
    pub speed_bps: u32,
}

/// Tesislerin sahibi olan firmalar ve yatırım kasaları. Firma sayısı
/// `input_bps` listesinin uzunluğudur.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirmRules {
    /// Eski başlangıç: firma `i`, her bölgenin `k` numaralı tesislerinden
    /// `(i + k × kayma) mod 7` numaralı bölgedekinin sahibidir (tam 7 firma).
    /// `None`: ilk tesislerin hepsi bağımsızdır.
    pub shift: Option<u32>,
    /// Her firmanın başlangıç kasası (kuruş). Kasa sınırı bunun altına inmez.
    pub start_fund: u64,
    /// Tesisin kâr payından firma kasasında kalan kısım.
    pub keep_bps: u32,
    /// Kasa, tesislerin aylık bütün giderinin bu katını aşarsa fazlası sahibine gider…
    pub cap_months: u32,
    /// …her ay bu kadarda biri.
    pub cap_payout_months: u32,
    /// Firmaların verimi, firma başına bir değer: tesislerinin dış girdi bedeli
    /// bununla çarpılır (10.000 = normal). Bağımsız sahibin devraldığı tesiste
    /// verim kalır; firmanın satın aldığı tesis alıcının verimine geçer.
    pub input_bps: Vec<u32>,
    /// Firmalar olmadıkları bölgelere girer mi?
    pub entry: Option<EntryRules>,
    /// Firmalar bağımsız tesis satın alır mı? Giriş kuralı da olmalıdır.
    pub purchase: Option<PurchaseRules>,
}

/// Bölgeler arası ham madde ticareti.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeRules {
    /// Komşu bölgeler; her komşuluk iki yönlüdür ve bir adımdır.
    pub neighbors: Vec<(Region, Region)>,
    /// Bir birimin bir adım taşınma ücreti (kuruş).
    pub freight: u64,
    /// Siparişin ucuz alınan kısmı, fiyat farkı yüzdesinin kaç katı (20.000 = 2)
    /// ve en çok ne kadar?
    pub gap_use_bps: u32,
    pub max_cheap_bps: u32,
    /// Satıcının yerel siparişten başka ayırdığı yedek, siparişe göre.
    pub reserve_bps: u32,
}

/// Bir bölgedeki gıda tesisleri ve müşterilerin seçimi.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketRules {
    /// Her bölgede aynı tesisler kurulur.
    pub plants: Vec<PlantRules>,
    /// Müşteri payının her ay yeniden seçen kısmı.
    pub choose_bps: u32,
    /// Stoğu kendi payına yetmeyen tesiste ertesi ay ek olarak seçen kısım.
    pub short_bps: u32,
    /// Seçimin ağırlığı: `(en düşük fiyat / tesisin fiyatı)`'nın kuvveti.
    pub price_power: u32,
}

/// Başlangıçtaki bir gıda tesisi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantRules {
    /// Büyüklüğü, bölgenin bütün talebini karşılayan bir tesise göre.
    pub size_bps: u32,
    /// Başlangıçtaki müşterilerden aldığı payın ağırlığı.
    pub customers_bps: u32,
    /// Dış girdisinin bedeli, normale göre.
    pub input_bps: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoodRules {
    /// Bir işçinin normal bir ayda ürettiği gıda.
    pub output_per_worker: u64,
    /// Üretilen gıda başına, ham madde dışındaki girdi (kuruş).
    pub input_cost: u64,
    pub raw: RawRules,
    /// Bölgelerin toprak verimi; işçi başına tam birime yuvarlanır.
    pub land_bps: [u32; Region::COUNT],
    pub market: MarketRules,
    /// Yoksa bölgeler arası ticaret kapalıdır.
    pub trade: Option<TradeRules>,
    /// Yoksa bütün tesisler bağımsız sahiplidir.
    pub firms: Option<FirmRules>,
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
    /// Bir seferde açılan ya da kapanan iş yerleri.
    pub capacity_step_bps: u32,
    pub build_months: u32,
    /// Yeni iş yerinin bedeli, başlangıçtaki aylık maaş olarak.
    pub place_cost_wages: u32,
    /// Kasası bu kadroya yetmeyen şirket el değiştirir.
    pub min_crew_bps: u32,
    pub takeover_months: u32,
    /// Her tesisi ayakta tutan çekirdek kadro (bakım, depo, yönetim). Tesisin
    /// boyundan bağımsızdır; önce bu kadro dolar, üretimi kalan işçiler yapar.
    pub core_crew: u64,
    /// Kasası biten tesis, bölgede rakibi varsa kapanır mı? Yoksa el değiştirir.
    pub closes_broke: bool,
}

impl FoodRules {
    /// JSON'dan okur ve doğrular.
    pub fn from_json(json: &str) -> Result<Self, CompanyError> {
        let rules: Self = serde_json::from_str(json)?;
        rules.validate()?;
        Ok(rules)
    }

    pub(crate) fn validate(&self) -> Result<(), CompanyError> {
        let error = |reason| Err(CompanyError::InvalidRules(reason));
        if !(1..=MAX_VALUE).contains(&self.output_per_worker) || self.input_cost > MAX_VALUE {
            return error("verim 1–1.000.000, girdi en çok 1.000.000 olmalı");
        }
        if self.core_crew > MAX_CORE_CREW {
            return error("çekirdek kadro en çok 1.000 kişi olmalı");
        }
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
            self.min_crew_bps,
        ];
        if shares.iter().any(|s| !(1..=BPS).contains(s)) {
            return error("hızlar ve oranlar 0'dan büyük, en çok %100 olmalı");
        }
        self.validate_raw()?;
        self.validate_market()?;
        self.validate_trade()?;
        self.validate_firms()?;
        self.validate_months()
    }

    /// Bölgedeki ham madde şirketinin kuralları.
    pub(crate) fn for_raw(&self, region: Region) -> Result<Self, CompanyError> {
        let output = share(self.raw.output_per_worker, self.land_bps[region.index()])?;
        if output == 0 {
            return Err(CompanyError::InvalidRules(
                "toprak, işçi başına en az bir birim ham madde vermeli",
            ));
        }
        Ok(Self {
            output_per_worker: output,
            input_cost: self.raw.input_cost,
            // Çekirdek kadro yalnız gıda tesisindedir.
            core_crew: 0,
            ..self.clone()
        })
    }

    fn validate_raw(&self) -> Result<(), CompanyError> {
        let raw = &self.raw;
        let is_valid = (1..=MAX_VALUE).contains(&raw.output_per_worker)
            && raw.input_cost <= MAX_VALUE
            && raw.spare_bps <= 12 * BPS
            && (1..=BPS).contains(&raw.speed_bps)
            && (self.land_bps.iter()).all(|land| (1..=MAX_LAND_BPS).contains(land));
        for region in Region::ALL.into_iter().filter(|_| is_valid) {
            self.for_raw(region)?;
        }
        if is_valid {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "ham madde, sipariş ya da toprak sayıları sınırların dışında",
            ))
        }
    }

    fn validate_market(&self) -> Result<(), CompanyError> {
        let market = &self.market;
        let is_plant_valid = |plant: &PlantRules| {
            (1..=BPS).contains(&plant.size_bps)
                && plant.customers_bps <= BPS
                && plant.input_bps <= 2 * BPS
        };
        let is_valid = (1..=MAX_PLANTS).contains(&market.plants.len())
            && market.plants.iter().all(is_plant_valid)
            && market.plants.iter().map(|p| p.size_bps).sum::<u32>() <= MAX_TOTAL_SIZE_BPS
            && market.plants.iter().any(|plant| plant.customers_bps > 0)
            && (1..=BPS).contains(&market.choose_bps)
            && market.short_bps <= BPS - market.choose_bps
            && market.price_power <= MAX_POWER;
        if is_valid {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "bölgede toplam boyu en çok %150 olan 1–7 tesis olmalı; tesis ya da müşteri sayıları sınırların dışında",
            ))
        }
    }

    fn validate_trade(&self) -> Result<(), CompanyError> {
        let is_valid = self.trade.as_ref().is_none_or(|trade| {
            trade.freight <= MAX_VALUE
                && trade.gap_use_bps <= 100 * BPS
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
                && firms
                    .shift
                    .is_none_or(|shift| (1..=MAX_SHIFT).contains(&shift) && count == Region::COUNT)
                && firms.start_fund <= MAX_FUND
                && firms.keep_bps <= BPS
                && firms.cap_months <= MAX_MONTHS
                && (1..=MAX_MONTHS).contains(&firms.cap_payout_months)
                && (firms.input_bps.iter()).all(|input| (BPS / 2..=2 * BPS).contains(input))
                && firms.entry.is_none_or(|entry| {
                    (1..=BPS).contains(&entry.size_bps)
                        && (1..=MAX_MONTHS).contains(&entry.build_months)
                        && (1..=MAX_MONTHS).contains(&entry.forecast_months)
                        && entry.payback_months.max(entry.bad_payback_months) <= 2 * MAX_MONTHS
                        && entry.bad_demand_bps <= BPS
                        && (BPS..=2 * BPS).contains(&entry.bad_place_bps)
                        && entry.scrap_bps <= BPS
                        && (1..=MAX_MONTHS).contains(&entry.handover_months)
                        && entry.sale_months <= MAX_MONTHS
                })
                && firms.purchase.is_none_or(|purchase| {
                    firms.entry.is_some() && (1..=MAX_PRICE_BPS).contains(&purchase.price_bps)
                })
        });
        if is_valid {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "1–16 firma; eski başlangıçta kayma 1–6 ve tam 7 firma; kalan pay en çok %100, süreler en çok 120 ay, verim %50–200 olmalı; giriş: büyüklük %0–100, yapım ve tahmin 1–120 ay, satış en çok 120 ay; satın alma giriş kuralı ister, fiyat değerin en çok 3 katı",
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
            self.takeover_months,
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
