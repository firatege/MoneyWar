//! Dış ticaretin kuralları (JSON şeması): kapılar, ofis, gümrük ve dış pazarlar.
//! Bütün sayılar oyun değeridir, gerçek istatistik değildir. Tasarım:
//! `docs/foreign-trade-plan.md`, §5.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Dış ticaret: yoksa (ya da pazar listesi boşsa) oyun dış ticaretsizdir.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForeignRules {
    /// Dış malın girip çıktığı bölgeler (liman ya da kara sınırı), bölge adıyla
    /// (`"marmara"` gibi).
    pub gateways: Vec<String>,
    pub office: OfficeRules,
    pub tariffs: TariffRules,
    #[serde(default)]
    pub markets: Vec<MarketRules>,
}

/// Devletin dış ticaret ofisinin sabit kuralları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfficeRules {
    /// Ucuz ithalat varış fiyatının yerel fiyattan en az bu pay kadar ucuz
    /// olmasını ister; ihracat net fiyatın bu pay kadar altında kalmalıdır.
    pub import_margin_bps: u32,
    pub export_margin_bps: u32,
    /// İhracat talebi, fark yüzdesinin kaç katı (20.000 = 2) ve en çok
    /// derinliğin ne kadarı?
    pub gap_use_bps: u32,
    pub max_export_bps: u32,
}

/// Gümrük oranları: varsayılan ve mal başına istisnalar (mal kimliğiyle).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TariffRules {
    pub default: Tariff,
    #[serde(default)]
    pub goods: BTreeMap<String, Tariff>,
}

/// İthalat vergisi sınırdaki değerin (pazar fiyatı + dış taşıma), ihracat
/// vergisi üreticinin fiyatının payıdır.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tariff {
    pub import_bps: u32,
    pub export_bps: u32,
}

/// Bir dış pazar.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketRules {
    pub id: String,
    pub name: String,
    /// Kapı bölgesi → pazardan kaç taşıma adımı.
    pub steps: BTreeMap<String, u32>,
    /// Pazarın sattığı (ithalatımız) ve aldığı (ihracatımız) mallar.
    #[serde(default)]
    pub sells: BTreeMap<String, QuoteRules>,
    #[serde(default)]
    pub buys: BTreeMap<String, QuoteRules>,
    #[serde(default)]
    pub moves: MoveRules,
}

/// Fiyat, malın yurt içi dayanağına göre; derinlik, malın ülkedeki başlangıç
/// kullanımına göre (aylık en çok satılan ya da alınan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuoteRules {
    pub price_bps: u32,
    pub depth_bps: u32,
}

/// Fiyatın zamanla değişimi; hiçbiri yoksa sabit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRules {
    /// Her 12 ayda bileşik, basamaklı.
    #[serde(default)]
    pub trend_yearly_bps: i32,
    #[serde(default)]
    pub cycle: Option<Cycle>,
    #[serde(default)]
    pub shocks: Vec<Shock>,
}

/// Üçgen dalga; evresi tohumdan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cycle {
    pub amplitude_bps: u32,
    pub period_months: u32,
}

/// `from`–`to` aylarında (ikisi dahil) fiyat çarpanı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shock {
    pub from: u32,
    pub to: u32,
    pub bps: u32,
}
