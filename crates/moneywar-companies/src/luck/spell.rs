//! Tohumlu şok: zaman dönemlere (`period_months`) bölünür; her dönemde bir
//! karma, kötü ya da iyi bir şok çeker (olasılıklarıyla) ve şokun boyunu,
//! süresini ve dönem içindeki başlangıcını seçer. Şok dönemin dışına taşmaz;
//! bir ayda en çok bir şok sürer. Durum tutulmaz: her ay yalnız tohumdan,
//! anahtardan ve aydan hesaplanır.

use serde::{Deserialize, Serialize};

use crate::{CompanyError, math::BPS};

/// Şok kuralı. Olasılıklar dönem başına (bps); boy, normalden sapma (bps);
/// süre ay olarak, en çok dönem kadar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShockRules {
    pub period_months: u32,
    pub bad_bps: u32,
    pub good_bps: u32,
    pub min_bps: u32,
    pub max_bps: u32,
    pub min_months: u32,
    pub max_months: u32,
}

/// Sürmekte olan bir şok: ilk ve son ayı (ikisi dahil) ve çarpanı (bps; 10.000
/// normal, altı kötü, üstü iyi).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Spell {
    pub from: u32,
    pub to: u32,
    pub bps: u32,
}

/// Şokun en çok sapması: kötü şok çarpanı en az %10 bırakır.
const MAX_SHOCK_BPS: u32 = 9_000;

impl ShockRules {
    /// `key` karmalı dizinin `month` ayında süren şoku (ay 1'den başlar).
    pub(crate) fn spell(&self, key: u64, month: u32) -> Option<Spell> {
        let period = self.period_months.max(1);
        let block = month.checked_sub(1)? / period;
        let draw = |n: u64| super::hash(key, n, &[u64::from(block)]);
        let pick = |n: u64, low: u32, high: u32| {
            let span = u64::from(high.saturating_sub(low)) + 1;
            low + u32::try_from(draw(n) % span).unwrap_or(0)
        };
        let roll = u32::try_from(draw(1) % u64::from(BPS)).unwrap_or(BPS);
        let bad = roll < self.bad_bps;
        if !bad && roll >= self.bad_bps.saturating_add(self.good_bps) {
            return None;
        }
        let size = pick(2, self.min_bps, self.max_bps);
        let length = pick(3, self.min_months, self.max_months).clamp(1, period);
        let from = block * period + 1 + pick(4, 0, period - length);
        let to = from + length - 1;
        let bps = if bad { BPS - size } else { BPS + size };
        (from..=to)
            .contains(&month)
            .then_some(Spell { from, to, bps })
    }

    pub(crate) fn validate(&self) -> Result<(), CompanyError> {
        let ok = (1..=120).contains(&self.period_months)
            && self.bad_bps.saturating_add(self.good_bps) <= BPS
            && self.min_bps <= self.max_bps
            && self.max_bps <= MAX_SHOCK_BPS
            && (1..=self.max_months).contains(&self.min_months)
            && self.max_months <= self.period_months;
        if ok {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "şans: şokun dönemi 1–120 ay, olasılıkları toplamı en çok %100, boyu sıralı ve \
                 en çok %90, süresi 1 ay ile dönem arasında olmalı",
            ))
        }
    }
}
