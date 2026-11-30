//! Taşmayı hata olarak bildiren tam sayı hesapları.

use crate::CompanyError;

/// Baz puan ölçeği: 10.000 = %100.
pub(crate) const BPS: u32 = 10_000;

/// 2⁶⁴ / altın oran; ardışık katları aralığa eşit yayılır.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

pub(crate) fn add(a: u64, b: u64) -> Result<u64, CompanyError> {
    a.checked_add(b).ok_or(CompanyError::Overflow)
}

pub(crate) fn mul(a: u64, b: u64) -> Result<u64, CompanyError> {
    a.checked_mul(b).ok_or(CompanyError::Overflow)
}

/// `value × part / whole`, aşağı yuvarlanır. `whole` sıfırsa hata döner.
pub(crate) fn ratio(value: u64, part: u64, whole: u64) -> Result<u64, CompanyError> {
    (u128::from(value) * u128::from(part))
        .checked_div(u128::from(whole))
        .and_then(|v| u64::try_from(v).ok())
        .ok_or(CompanyError::Overflow)
}

pub(crate) fn share(value: u64, bps: u32) -> Result<u64, CompanyError> {
    ratio(value, u64::from(bps), u64::from(BPS))
}

/// Yüzde kadar adım; küçük sayılarda da en az 1.
pub(crate) fn step_size(value: u64, bps: u32) -> Result<u64, CompanyError> {
    Ok(share(value, bps)?.max(1))
}

/// Hedefe farkın `bps` kadarı yaklaşır; küçük fark yuvarlamada takılmaz.
pub(crate) fn approach(value: u64, target: u64, bps: u32) -> Result<u64, CompanyError> {
    let gap = value.abs_diff(target);
    let step = step_size(gap, bps)?.min(gap);
    if target > value {
        add(value, step)
    } else {
        Ok(value - step)
    }
}

/// `count` kişiyi iki gruba böler ve ilkinin payını verir. Kesim noktası her ay
/// değişir; yuvarlama hep aynı grubu korumaz. `count` toplamı aşmıyorsa
/// hiçbir pay kendi grubunu aşmaz.
pub(crate) fn first_share(count: u64, first: u64, second: u64, month: u32) -> u64 {
    let total = u128::from(first) + u128::from(second);
    if total == 0 {
        return 0;
    }
    let cut = u64::from(month).wrapping_mul(GOLDEN);
    let offset = (total * u128::from(cut)) >> 64;
    let part = (u128::from(first) * u128::from(count) + offset) / total;
    u64::try_from(part).unwrap_or(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn approach_always_arrives() {
        for (from, to) in [(0, 7), (7, 0), (1_000, 3), (5, 5)] {
            let end = (0..60).fold(from, |v, _| approach(v, to, 2_500).unwrap());
            assert_eq!(end, to);
        }
    }

    #[test]
    fn overflow_is_an_error() {
        assert!(add(u64::MAX, 1).is_err());
        assert!(mul(u64::MAX, 2).is_err());
        assert!(ratio(u64::MAX, 2, 1).is_err());
        assert!(ratio(1, 1, 0).is_err());
    }

    /// Tek kişilik grup yuvarlamayla sonsuza kadar korunmaz.
    #[test]
    fn rounding_does_not_always_favour_the_same_group() {
        let kept: u64 = (1..=100).map(|m| first_share(90, 1, 99, m)).sum();
        assert!((85..=95).contains(&kept), "{kept}");
    }

    proptest! {
        #[test]
        fn shares_fit_their_groups(
            a in 0u64..1_000_000, b in 0u64..1_000_000, part in 0u64..=10_000, month: u32,
        ) {
            let count = (a + b) * part / 10_000;
            let first = first_share(count, a, b, month);
            prop_assert!(first <= a && count - first <= b);
        }
    }
}
