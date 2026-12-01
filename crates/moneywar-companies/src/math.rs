//! Taşmayı hata olarak bildiren tam sayı hesapları.

use crate::CompanyError;

/// Baz puan ölçeği: 10.000 = %100.
pub(crate) const BPS: u32 = 10_000;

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

/// `value × part / whole`, yukarı yuvarlanır. `whole` sıfırsa hata döner.
pub(crate) fn ratio_up(value: u64, part: u64, whole: u64) -> Result<u64, CompanyError> {
    let exact = u128::from(value) * u128::from(part);
    match whole {
        0 => Err(CompanyError::Overflow),
        _ => u64::try_from(exact.div_ceil(whole.into())).map_err(|_| CompanyError::Overflow),
    }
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

pub(crate) fn sum(values: &[u64]) -> Result<u64, CompanyError> {
    values.iter().try_fold(0, |total, value| add(total, *value))
}

/// Ağırlıklara göre, hepsi aşağı yuvarlanan paylar. Artan kişiler tarafların
/// listedeki yerine göre dağıtılmaz.
pub(crate) fn portions(count: u64, weights: &[u64]) -> Result<Vec<u64>, CompanyError> {
    match sum(weights)? {
        0 => Ok(vec![0; weights.len()]),
        all => (weights.iter())
            .map(|weight| ratio(count, *weight, all))
            .collect(),
    }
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
        assert!(ratio_up(1, 1, 0).is_err());
        assert!(ratio_up(u64::MAX, 2, 1).is_err());
    }

    proptest! {
        /// Artan, grup sayısından azdır; `count` toplamı aşmıyorsa hiçbir pay
        /// kendi grubunu aşmaz.
        #[test]
        fn portions_fit_their_groups(
            groups in prop::collection::vec(0u64..1_000_000, 1..9), part in 0u64..=10_000,
        ) {
            let all = groups.iter().sum::<u64>();
            let count = all * part / 10_000;
            let parts = portions(count, &groups).unwrap();
            let rest = count - parts.iter().sum::<u64>();
            prop_assert!(rest < groups.len() as u64);
            prop_assert!(parts.iter().zip(&groups).all(|(part, group)| part <= group));
        }
    }
}
