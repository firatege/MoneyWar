//! Devletin kuralları (JSON şeması, `docs/state-plan.md` §2–§3): kâr payı vergisi
//! ve otomatik gümrük. Anahtar yoksa yetki yoktur; oyun bayt bayt aynıdır.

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
    match &state.tariff_policy {
        Some(policy) => validate_policy(rules, policy),
        None => Ok(()),
    }
}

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
