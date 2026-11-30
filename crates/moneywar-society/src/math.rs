//! Kalan taşıyan tam sayı oran hesabı ve kişi kaybetmeyen bölüştürme.

/// Baz puan ölçeği: 10.000 = %100.
pub(crate) const BPS: u32 = 10_000;

/// Yıllık baz puan oranlarının aylık paydası.
pub(crate) const YEARLY: u32 = BPS * 12;

/// 2⁶⁴ / altın oran. Ardışık katları aralığa eşit yayılır.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
/// Aynı aydaki farklı bölüştürmelerin kesim noktalarını ayırır.
const STREAM: u64 = 0xD1B5_4A32_D192_ED03;

/// Yuvarlamanın hep aynı grubu korumaması için aydan türeyen kesim noktası.
/// Rastgele değildir ve bölgeye bağlı değildir.
pub(crate) fn cut_point(month: u32, stream: u64) -> u64 {
    u64::from(month)
        .wrapping_mul(GOLDEN)
        .wrapping_add(stream.wrapping_mul(STREAM))
}

/// Sonuçları sabit tutmak için ortadaki kesim noktası (yalnız raporlama).
pub(crate) const MIDDLE: u64 = 1 << 63;

/// `count` kişinin `rate / scale` kadarı ve sonraki hesaba taşınacak kalan.
///
/// Küçük gruplarda kesirler kaybolmaz, birikip tam kişiye dönüşür.
/// Sınır dışı girdi yanlış sayı üretmek yerine release modda da durdurur.
/// `rate ≤ scale` ve `carry < scale` iken sonuç `count`'u aşamaz.
pub(crate) fn take_rate(count: u64, rate: u32, scale: u32, carry: u32) -> (u64, u32) {
    assert!(rate <= scale && carry < scale);
    let scaled = u128::from(count) * u128::from(rate) + u128::from(carry);
    let base = u128::from(scale);
    // İki dönüşüm de yukarıdaki sınırlar sayesinde her zaman sığar.
    let taken = u64::try_from(scaled / base).unwrap_or(count);
    let rest = u32::try_from(scaled % base).unwrap_or(0);
    (taken, rest)
}

/// `count` kişiyi ağırlıklara göre böler; parçaların toplamı tam `count`'tur.
///
/// `count` ağırlıkların toplamını aşmıyorsa hiçbir parça kendi ağırlığını
/// aşmaz, yani bir gruptan içindekinden fazla kişi alınmaz. Kesim noktası
/// her ay değiştiği için küçük gruplar yuvarlamayla sürekli korunmaz.
pub(crate) fn split<const N: usize>(count: u64, weights: &[u64; N], cut: u64) -> [u64; N] {
    let total: u128 = weights.iter().map(|w| u128::from(*w)).sum();
    assert!(total > 0 || count == 0);
    assert!(total <= u128::from(u64::MAX));
    if total == 0 {
        return [0; N];
    }
    let offset = (total * u128::from(cut)) >> 64;
    // Her parça iki ardışık sınırın farkıdır; bu yüzden toplam kaybolmaz.
    let bound = |before: u128| (before * u128::from(count) + offset) / total;
    let mut before = 0u128;
    std::array::from_fn(|i| {
        let start = bound(before);
        before += u128::from(weights[i]);
        u64::try_from(bound(before) - start).unwrap_or(count)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn remainder_is_carried_to_the_next_call() {
        assert_eq!(take_rate(30, 100, BPS, 0), (0, 3_000));
        assert_eq!(take_rate(30, 100, BPS, 9_000), (1, 2_000));
    }

    #[test]
    fn never_takes_more_than_the_group() {
        assert_eq!(take_rate(1, BPS, BPS, BPS - 1).0, 1);
        assert_eq!(take_rate(0, BPS, YEARLY, YEARLY - 1).0, 0);
        assert_eq!(take_rate(u64::MAX, BPS, BPS, BPS - 1).0, u64::MAX);
    }

    #[test]
    fn small_groups_are_not_protected_by_rounding() {
        // Toplam %70 küçülürken 5 kişilik grup da yaklaşık aynı oranda küçülür.
        let mut groups = [5u64, 500, 495];
        for month in 1..=60 {
            let total: u64 = groups.iter().sum();
            let cut = split(total / 50, &groups, cut_point(month, 1));
            groups = std::array::from_fn(|i| groups[i] - cut[i]);
        }
        assert!(groups[0] <= 3, "{groups:?}");
    }

    #[test]
    fn empty_groups_stay_empty() {
        assert_eq!(split(0, &[0, 0], MIDDLE), [0, 0]);
        assert_eq!(split(7, &[0, 3], u64::MAX), [0, 7]);
    }

    proptest! {
        #[test]
        fn split_never_loses_people_or_overdraws(
            weights in proptest::array::uniform6(0u64..1_000_000_000),
            share in 0u64..=10_000,
            cut in any::<u64>(),
        ) {
            let total: u64 = weights.iter().sum();
            let count = total / 10_000 * share;
            let parts = split(count, &weights, cut);
            prop_assert_eq!(parts.iter().sum::<u64>(), count);
            prop_assert!(parts.iter().zip(&weights).all(|(part, w)| part <= w));
        }
    }
}
