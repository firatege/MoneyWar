//! Devletin kuralları (JSON şeması, `docs/state-plan.md` §2–§3, §6): kâr payı
//! vergisi, otomatik gümrük, bütçe, eğitim kalitesi ve ihracat primi. Anahtar
//! yoksa yetki yoktur; oyun bayt bayt aynıdır.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::{CompanyError, CompanyRules, Kind, math::BPS};

/// Devlet: her parça isteğe bağlıdır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateRules {
    #[serde(default)]
    pub taxes: Option<TaxRules>,
    #[serde(default)]
    pub tariff_policy: Option<TariffPolicy>,
    #[serde(default)]
    pub budget: Option<BudgetRules>,
    #[serde(default)]
    pub education: Option<EducationRules>,
    /// Eğitimin arzı ve talebi (§6.12); varsa kalite kuralı (`education`)
    /// harcamaz.
    #[serde(default)]
    pub education_demand: Option<EducationDemand>,
    #[serde(default)]
    pub export_support: Option<ExportSupport>,
    #[serde(default)]
    pub public_plants: Option<PublicPlants>,
    #[serde(default)]
    pub purchases: Option<Purchases>,
    #[serde(default)]
    pub tenders: Option<Tenders>,
    /// Sahip geliri (`state::owners`): oyundan çıkan kâr payı, vergiden sonra,
    /// tesislerin bölgesindeki hanelere maaş olarak döner. Yoksa oyundan çıkar.
    #[serde(default)]
    pub owner_income: Option<OwnerIncome>,
}

/// Sahip geliri: ayarı yok; anahtarın varlığı kuralı açar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerIncome {}

/// Devletin aldığı bir mal ve bütçeden payı (`share_bps`; malların payları
/// toplamı en çok %100).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuyGood {
    pub good: String,
    pub share_bps: u32,
}

/// Teslim yeri: en çok işsizi olan bölge (yıl başında seçilir) ya da sabit bölge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Delivery {
    Unemployed,
    Region(moneywar_society::Region),
}

/// Pazardan alım (`docs/state-plan.md` §6.11, biçim 1): devlet her ay, eğitimden
/// kalan tavanla, listedeki malları teslim yerine en ucuz varış fiyatlı yerli
/// satıcıdan, hane ve tesis alıcılarından sonra artan stoktan alır. Mal
/// tüketilir (oyundan çıkar). `domestic_only` değilse yerli satıcı yoksa ya da
/// dış varış daha ucuzsa yurt dışından alır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Purchases {
    pub delivery: Delivery,
    #[serde(default = "yes")]
    pub domestic_only: bool,
    pub goods: Vec<BuyGood>,
}

const fn yes() -> bool {
    true
}

/// İhale (biçim 2): devlet yılda bir, mal başına bir yıllık miktar ilan eder;
/// açık yerli tesisler o ayki varış fiyatıyla, beklenen talebinin en çok
/// `bid_bps`'i kadar aylık dilime teklif vermiş sayılır. En ucuzdan başlayarak
/// paylaştırılır; kazanan 12 ay boyunca dilimi sözleşme fiyatından teslim eder,
/// teslim edemediği dilim yanar ve ödenmez.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tenders {
    pub delivery: Delivery,
    pub bid_bps: u32,
    pub goods: Vec<BuyGood>,
}

/// Kamu tesisleri (§3.3, aşama 5): devlet, büyümek isteyen ama kimsenin
/// kurdurmadığı, yerel talebi karşılanmayan tesiste bir büyüme adımının parasını
/// hazineden öder; yeni seviyeler kamunundur. Aynı anda en çok `max` kamu
/// tesisi; yeni yatırım en çok `every_months` ayda bir; aday `scarce_months` ay
/// üst üste beklemiş olmalı. `sell_after_profit_months` ay üst üste kâr eden
/// kamu tesisinin seviyeleri firmalara satılık olur; en çok
/// `sell_every_months` ayda bir adım satılır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicPlants {
    pub max: u32,
    pub every_months: u32,
    pub scarce_months: u32,
    pub sell_after_profit_months: u32,
    pub sell_every_months: u32,
}

/// İhracat primi (§3.2, aşama 4): yurt içinde artan ama primsiz ihracatı
/// kârsız kalan mala, ihraç edilen birim başına üreticinin fiyatının
/// `max_bps`'i kadar prim. Para cari bütçeden, eğitimden kalanla ödenir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportSupport {
    pub max_bps: u32,
}

/// Bütçe kuralı (§2.3): her yılın başında (13., 25., … ay) yıllık bütçe
/// `min(geçen yılın geliri × spend_bps, hazine − geçen yılın geliri ×
/// reserve_bps)`; ayda en çok bütçenin 12'de biri harcanır. Borç yok; ilk yıl
/// harcama yok.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BudgetRules {
    pub spend_bps: u32,
    pub reserve_bps: u32,
    /// Fazlayı harca: yıllık bütçe, `spend_bps` tavanı yerine hazinenin kasada
    /// kalacak paranın üstündeki bütün kısmıdır (devlet alımı ister). Yoksa
    /// `false`.
    #[serde(default)]
    pub spend_surplus: bool,
}

/// Eğitim kalitesi: devlet bölgenin eğitim yatırımını (toplumun
/// `education_investment_bps`'i) `step_bps` adımlarla en çok `max_bps` artırır.
/// Bir öğrencinin aylık bedeli, bölgenin genel maaşının `cost_wage_bps`'i ×
/// eklenen kalite ÷ %100'dür. Para bölgenin hanelerine maaş olarak gider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(
    clippy::struct_field_names,
    reason = "JSON anahtarları birimini taşır (bps)"
)]
pub struct EducationRules {
    pub step_bps: u32,
    pub max_bps: u32,
    pub cost_wage_bps: u32,
}

/// Eğitimin arzı ve talebi (§6.12): bir bölgede bir eğitim düzeyinin (lise,
/// yükseköğretim) açığı — o düzeyi isteyen boş işler − o düzeyde işsizler, 12
/// aylık ortalama — `need_months` ay üst üste artıysa devlet okul açar: yeni
/// yetişkinlerin o düzeydeki payı `step_bps` artar (temel eğitimden), düzey başına
/// en çok `max_bps`. Açılan okul kapanmaz; bedeli her ay ödenir: öğrenci × genel
/// maaş × `cost_wage_bps` × pay ÷ %100 (yükseköğretim iki kat). Para bölgenin
/// hanelerine maaş olarak gider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EducationDemand {
    pub need_months: u32,
    pub step_bps: u32,
    pub max_bps: u32,
    pub cost_wage_bps: u32,
}

/// Vergiler. Yalnız oyundan zaten çıkan paradan alınır: bağımsız sahiplerin kâr
/// payı ve firmaların sahibine gönderdiği para.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaxRules {
    pub dividend_bps: u32,
}

/// Otomatik gümrük (§3.2): her mal `review_months` ayda bir gözden geçirilir.
/// Yalnız ithalat gümrüğü değişir; başlangıç değeri `foreign.tariffs`'tir.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TariffPolicy {
    pub review_months: u32,
    pub step_bps: u32,
    pub min_bps: u32,
    pub max_bps: u32,
    /// Kıtlık: son dönemde karşılanmayan talep ÷ talep en az bu kadar.
    pub scarce_bps: u32,
    /// Erken sinyal: yurt dışı varışı açık yerli üreticinin fiyatının altında ve
    /// son dönemde bölgenin alıcılarının aldığının en az bu kadarı yurt dışından.
    pub import_share_bps: u32,
    /// Yön değiştiren adımdan önce, son adımdan beri geçmesi gereken ay.
    pub wait_months: u32,
    /// Aynı yöne art arda en çok bu kadar adım.
    pub max_run: u32,
    /// Son "ithalata yenilen yerli" sinyalinden sonra korumanın tutulduğu ay:
    /// bu süre içinde gümrük yalnız kıtlıkla iner.
    pub hold_months: u32,
    /// Mal başına daha dar sınırlar (mal kimliğiyle).
    #[serde(default)]
    pub goods: BTreeMap<String, Bounds>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    pub min_bps: u32,
    pub max_bps: u32,
}

/// Anahtar yokken sinyallerin yalnız sayıldığı (kuru) değerler: planın önerisi
/// ve sahip adına seçilen erken sinyal eşiği ile tutma süresi (§6).
pub(crate) const DRY_RUN: TariffPolicy = TariffPolicy {
    review_months: 6,
    step_bps: 500,
    min_bps: 0,
    max_bps: 5_000,
    scarce_bps: 500,
    import_share_bps: 1_000,
    wait_months: 12,
    max_run: 4,
    hold_months: 60,
    goods: BTreeMap::new(),
};

fn bad<T>(reason: &'static str) -> Result<T, CompanyError> {
    Err(CompanyError::InvalidRules(reason))
}

/// `goods[].id` → malı üreten türün numarası.
pub(crate) fn kind_of(rules: &CompanyRules, id: &str) -> Option<Kind> {
    let at = rules.facilities.iter().position(|f| f.output == id)?;
    Kind::new(at).ok()
}

/// Doğrulama; kural yoksa geçer.
pub(crate) fn validate(rules: &CompanyRules) -> Result<(), CompanyError> {
    let Some(state) = &rules.state else {
        return Ok(());
    };
    if state.taxes.is_some_and(|t| t.dividend_bps > BPS) {
        return bad("kâr payı vergisi en çok %100 olmalı");
    }
    validate_spending(state)?;
    validate_public(state)?;
    validate_buying(rules, state)?;
    if state.export_support.is_some() && rules.foreign.is_none() {
        return bad("ihracat primi dış ticaret ister");
    }
    match &state.tariff_policy {
        Some(policy) => validate_policy(rules, policy),
        None => Ok(()),
    }
}

fn validate_spending(state: &StateRules) -> Result<(), CompanyError> {
    if state
        .budget
        .is_some_and(|b| b.spend_bps > BPS || b.reserve_bps > 10 * BPS)
    {
        return bad("bütçe: harcama en çok gelirin %100'ü, kasa en çok 10 yıllık gelir");
    }
    let buys = state.purchases.is_some() || state.tenders.is_some();
    if state.budget.is_some_and(|b| b.spend_surplus) && !buys {
        return bad("bütçe: fazlayı harcamak devlet alımı ister");
    }
    if state.export_support.is_some() && state.budget.is_none() {
        return bad("ihracat primi bütçe kuralı ister");
    }
    if state.export_support.is_some_and(|e| e.max_bps > BPS) {
        return bad("ihracat primi en çok fiyatın %100'ü");
    }
    match state.education {
        Some(_) if state.budget.is_none() => bad("eğitim harcaması bütçe kuralı ister"),
        Some(e)
            if !(1..=MAX_QUALITY_BPS).contains(&e.step_bps)
                || e.max_bps > MAX_QUALITY_BPS
                || e.cost_wage_bps > BPS =>
        {
            bad("eğitim: adım 1–10.000, en çok 10.000, bedel en çok maaşın %100'ü")
        }
        _ => Ok(()),
    }?;
    match state.education_demand {
        Some(_) if state.budget.is_none() => bad("eğitim talebi bütçe kuralı ister"),
        Some(e)
            if !(1..=MAX_NEED_MONTHS).contains(&e.need_months)
                || !(1..=MAX_SHIFT_BPS).contains(&e.step_bps)
                || e.max_bps > MAX_SHIFT_BPS
                || e.cost_wage_bps > BPS =>
        {
            bad("eğitim talebi: 1–120 ay, adım ve tavan en çok %50, bedel en çok maaşın %100'ü")
        }
        _ => Ok(()),
    }
}

/// Eğitim talebinin bekleme süresi ve pay kayması için sınırlar.
const MAX_NEED_MONTHS: u32 = 120;
const MAX_SHIFT_BPS: u32 = BPS / 2;

fn validate_public(state: &StateRules) -> Result<(), CompanyError> {
    let Some(p) = state.public_plants else {
        return Ok(());
    };
    // Firmasız oyunda devlet beklemez ve satamaz; yalnız kurar.
    if state.budget.is_none() {
        return bad("kamu tesisi bütçe kuralı ister");
    }
    let months = [
        p.every_months,
        p.scarce_months,
        p.sell_after_profit_months,
        p.sell_every_months,
    ];
    if p.max > 100 || months.iter().any(|m| !(1..=600).contains(m)) {
        return bad("kamu tesisi: en çok 100 tesis, süreler 1–600 ay");
    }
    Ok(())
}

fn validate_buying(rules: &CompanyRules, state: &StateRules) -> Result<(), CompanyError> {
    let (goods, bid_bps) = match (&state.purchases, &state.tenders) {
        (None, None) => return Ok(()),
        (Some(_), Some(_)) => return bad("devlet alımı: senaryo pazardan alım ya da ihale seçer"),
        (Some(p), None) => {
            if !p.domestic_only && rules.foreign.is_none() {
                return bad("devlet alımı: yurt dışından alım dış ticaret ister");
            }
            (&p.goods, 1)
        }
        (None, Some(t)) => (&t.goods, t.bid_bps),
    };
    if state.budget.is_none() {
        return bad("devlet alımı bütçe kuralı ister");
    }
    if !(1..=BPS).contains(&bid_bps) {
        return bad("ihale: teklif payı 1–10.000");
    }
    let mut seen = Vec::new();
    let mut total = 0_u64;
    for g in goods {
        let Some(kind) = kind_of(rules, &g.good) else {
            return bad("devlet alımı: mal bilinmeli");
        };
        if seen.contains(&kind) || !(1..=BPS).contains(&g.share_bps) {
            return bad("devlet alımı: her mal bir kez, payı 1–10.000");
        }
        seen.push(kind);
        total += u64::from(g.share_bps);
    }
    if goods.is_empty() || total > u64::from(BPS) {
        return bad("devlet alımı: en az bir mal, paylar toplamı en çok %100");
    }
    Ok(())
}

/// Devletin ekleyebileceği en büyük kalite: toplumun yatırımı en çok iki kat
/// (20.000) olabilir; normali 10.000'dir.
pub(crate) const MAX_QUALITY_BPS: u32 = BPS;

fn validate_policy(rules: &CompanyRules, p: &TariffPolicy) -> Result<(), CompanyError> {
    let Some(foreign) = &rules.foreign else {
        return bad("otomatik gümrük dış ticaret ister");
    };
    if !(1..=120).contains(&p.review_months)
        || !(1..=BPS).contains(&p.step_bps)
        || p.min_bps > p.max_bps
        || p.max_bps > 10 * BPS
        || p.scarce_bps.max(p.import_share_bps) > BPS
        || p.wait_months.max(p.hold_months) > 600
        || p.max_run == 0
    {
        return bad(
            "otomatik gümrük: süre 1–120, bekleme en çok 600, adım 1–10.000, sınırlar sıralı ve en çok %1.000",
        );
    }
    for (id, b) in &p.goods {
        if kind_of(rules, id).is_none() || b.min_bps > b.max_bps {
            return bad("otomatik gümrük: mal bilinmeli, sınırları sıralı olmalı");
        }
        if b.min_bps < p.min_bps || b.max_bps > p.max_bps {
            return bad("otomatik gümrük: malın sınırları genel sınırların içinde olmalı");
        }
    }
    for f in &rules.facilities {
        let start = foreign
            .tariffs
            .goods
            .get(&f.output)
            .unwrap_or(&foreign.tariffs.default)
            .import_bps;
        let (lo, hi) = bounds(p, &f.output);
        if !(lo..=hi).contains(&start) {
            return bad("otomatik gümrük: başlangıç gümrüğü sınırların dışında");
        }
    }
    Ok(())
}

/// Malın sınırları: kendi sınırı ya da genel sınır.
pub(crate) fn bounds(p: &TariffPolicy, id: &str) -> (u32, u32) {
    p.goods
        .get(id)
        .map_or((p.min_bps, p.max_bps), |b| (b.min_bps, b.max_bps))
}
