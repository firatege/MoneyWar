//! Otomatik gümrüğün değerleri (`docs/state-plan.md` §3). Bu aşamada kural yok:
//! sinyaller planın önerdiği değerlerle yalnız sayılır (`DRY_RUN`).

use std::collections::BTreeMap;

use serde::Deserialize;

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

/// Malın sınırları: kendi sınırı ya da genel sınır.
pub(crate) fn bounds(p: &TariffPolicy, id: &str) -> (u32, u32) {
    p.goods
        .get(id)
        .map_or((p.min_bps, p.max_bps), |b| (b.min_bps, b.max_bps))
}
