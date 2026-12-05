//! Devletin kuralları (JSON şeması, `docs/state-plan.md` §2–§3): kâr payı vergisi
//! ve otomatik gümrük. Anahtar yoksa yetki yoktur; oyun bayt bayt aynıdır.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::{CompanyError, CompanyRules, math::BPS};

/// Devlet: her parça isteğe bağlıdır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateRules {
    #[serde(default)]
    pub taxes: Option<TaxRules>,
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
    /// İthalata yenilen yerli: son dönemde alıcıların aldığının en az bu kadarı
    /// yurt dışından.
    pub import_share_bps: u32,
    /// Yön değiştiren adımdan önce, son adımdan beri geçmesi gereken ay.
    pub wait_months: u32,
    /// Aynı yöne art arda en çok bu kadar adım.
    pub max_run: u32,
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

/// Anahtar yokken sinyallerin yalnız sayıldığı (kuru) değerler: planın önerisi.
pub(crate) const DRY_RUN: TariffPolicy = TariffPolicy {
    review_months: 6,
    step_bps: 500,
    min_bps: 0,
    max_bps: 5_000,
    scarce_bps: 500,
    import_share_bps: 2_000,
    wait_months: 12,
    max_run: 4,
    goods: BTreeMap::new(),
};

fn bad<T>(reason: &'static str) -> Result<T, CompanyError> {
    Err(CompanyError::InvalidRules(reason))
}

/// Doğrulama; kural yoksa geçer.
pub(crate) fn validate(rules: &CompanyRules) -> Result<(), CompanyError> {
    let Some(state) = &rules.state else {
        return Ok(());
    };
    if state.taxes.is_some_and(|t| t.dividend_bps > BPS) {
        return bad("kâr payı vergisi en çok %100 olmalı");
    }
    Ok(())
}

/// Malın sınırları: kendi sınırı ya da genel sınır.
pub(crate) fn bounds(p: &TariffPolicy, id: &str) -> (u32, u32) {
    p.goods
        .get(id)
        .map_or((p.min_bps, p.max_bps), |b| (b.min_bps, b.max_bps))
}
