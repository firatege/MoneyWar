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

/// `count` kişiyi ağırlıklarına göre gruplara böler. Kesim noktası her ay
/// değişir; yuvarlama hep aynı grubu korumaz. `count` ağırlıkların toplamını
/// aşmıyorsa hiçbir pay kendi ağırlığını aşmaz. Toplam sıfırsa kimse paylaştırılmaz.
pub(crate) fn split<const N: usize>(
    count: u64,
    weights: [u64; N],
    month: u32,
) -> Result<[u64; N], CompanyError> {
    let total: u128 = weights.iter().map(|w| u128::from(*w)).sum();
    if total == 0 {
        return Ok([0; N]);
    }
    let cut = u64::from(month).wrapping_mul(GOLDEN);
    let offset = (total * u128::from(cut)) >> 64;
    let (mut sum, mut last) = (0_u128, 0);
    let mut parts = [0; N];
    for (part, weight) in parts.iter_mut().zip(weights) {
        sum += u128::from(weight);
        let end = (sum.checked_mul(u128::from(count)))
            .and_then(|v| v.checked_add(offset))
            .and_then(|v| u64::try_from(v / total).ok())
            .ok_or(CompanyError::Overflow)?;
        *part = end - last;
        last = end;
    }
    Ok(parts)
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
        let kept: u64 = (1..=100).map(|m| split(90, [1, 99], m).unwrap()[0]).sum();
        assert!((85..=95).contains(&kept), "{kept}");
    }

    proptest! {
        #[test]
        fn shares_fit_their_groups(
            groups in prop::array::uniform3(0u64..1_000_000), part in 0u64..=10_000, month: u32,
        ) {
            let count = groups.iter().sum::<u64>() * part / 10_000;
            let parts = split(count, groups, month).unwrap();
            prop_assert_eq!(parts.iter().sum::<u64>(), count);
            prop_assert!(parts.iter().zip(groups).all(|(part, group)| *part <= group));
        }
    }
}
