//! Eğitim seviyesi: her bölgede yavaş değişen tek bir sayı.
//!
//! Öğrenciler ve mezuniyet izlenmez. Seviye yalnız yeni yetişkinlerin eğitim
//! paylarını değiştirir; gelir ancak uygun iş varsa artar.

use crate::{math::BPS, state::EDUCATIONS};

/// Yatırım ve seviye en fazla iki katına çıkabilir.
pub(crate) const MAX_EDUCATION_BPS: u32 = 2 * BPS;

/// Bir ayda en fazla değişim: 50 puan 10 yıl sürer. Oyun değeridir.
const MONTHLY_CHANGE_BPS: u32 = 42;

/// Seviyeyi, yatırım × okul karşılamasına doğru en fazla bir adım götürür.
///
/// Adımlar tam sayıdır ve hedefi aşmaz; bu yüzden taşınacak kesir yoktur.
pub(crate) fn next_level(level: u32, investment_bps: u32, school_deficit_bps: u32) -> u32 {
    let coverage = BPS.saturating_sub(school_deficit_bps);
    let target = share(investment_bps, coverage);
    target.clamp(
        level.saturating_sub(MONTHLY_CHANGE_BPS),
        level.saturating_add(MONTHLY_CHANGE_BPS),
    )
}

/// Yeni yetişkinlerin eğitim payları. `base`, seviye %100 iken geçerlidir.
pub(crate) fn entrant_mix(base: &[u32; EDUCATIONS], level: u32) -> [u32; EDUCATIONS] {
    let [_, secondary, higher] = *base;
    let educated = share(secondary + higher, level).min(BPS);
    let higher = share(higher, level).min(BPS);
    [BPS - educated, educated - higher, higher]
}

/// `value × bps / 10.000`. Girdiler doğrulandığı için sonuç her zaman sığar.
fn share(value: u32, bps: u32) -> u32 {
    let scaled = u64::from(value) * u64::from(bps) / u64::from(BPS);
    u32::try_from(scaled).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const BASE: [u32; EDUCATIONS] = [5_000, 3_000, 2_000];

    #[test]
    fn level_moves_slowly_in_both_directions() {
        assert_eq!(next_level(BPS, 15_000, 0), 10_042);
        assert_eq!(next_level(BPS, 5_000, 0), 9_958);
        assert_eq!(next_level(BPS, BPS, 0), BPS);
        // Yarısı eksik okul, iki kat yatırımla dengelenir.
        assert_eq!(next_level(BPS, 20_000, 5_000), BPS);
        assert_eq!(next_level(BPS, 20_000, BPS), 9_958);
    }

    #[test]
    fn small_gaps_do_not_get_stuck() {
        assert_eq!(next_level(BPS, 10_001, 0), 10_001);
        assert_eq!(next_level(14_990, 15_000, 0), 15_000);
        assert_eq!(next_level(1, 0, 0), 0);
    }

    #[test]
    fn mix_follows_the_level() {
        assert_eq!(entrant_mix(&BASE, BPS), BASE);
        assert_eq!(entrant_mix(&BASE, 10_504), [4_748, 3_152, 2_100]);
        assert_eq!(entrant_mix(&BASE, 12_520), [3_740, 3_756, 2_504]);
        assert_eq!(entrant_mix(&BASE, 15_000), [2_500, 4_500, 3_000]);
        assert_eq!(entrant_mix(&BASE, 0), [BPS, 0, 0]);
        assert_eq!(entrant_mix(&[0, 4_000, 6_000], 20_000), [0, 0, BPS]);
    }

    proptest! {
        #[test]
        fn mix_is_always_a_full_share(
            higher in 0..=BPS,
            rest in 0..=BPS,
            level in 0..=MAX_EDUCATION_BPS,
        ) {
            let secondary = rest.min(BPS - higher);
            let base = [BPS - higher - secondary, secondary, higher];
            let mix = entrant_mix(&base, level);
            prop_assert_eq!(mix.iter().sum::<u32>(), BPS);
            prop_assert_eq!(entrant_mix(&base, BPS), base);
        }

        #[test]
        fn level_reaches_its_target_and_stays(
            start in 0..=MAX_EDUCATION_BPS,
            investment in 0..=MAX_EDUCATION_BPS,
            deficit in 0..=BPS,
        ) {
            let next = |level| next_level(level, investment, deficit);
            let end = (0..480).fold(start, |level, _| next(level));
            prop_assert_eq!(end, investment * (BPS - deficit) / BPS);
            prop_assert!(next(start).abs_diff(start) <= MONTHLY_CHANGE_BPS);
        }
    }
}
