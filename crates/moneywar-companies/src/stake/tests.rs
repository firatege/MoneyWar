use super::*;
use crate::{Company, Materials, company::PROFIT_MONTHS, finance::tests::ready};

/// Aylık kârı 120.000 kuruş, beklenen satışı 1.000 olan tesis.
pub(crate) fn plant() -> Plant {
    Plant {
        kind: crate::Kind::FOOD,
        company: Company {
            expected_demand: 1_000,
            profits: [120_000; PROFIT_MONTHS],
            ..ready()
        },
        materials: vec![Materials { stock: 0, cost: 0 }],
        input_bps: 10_000,
        base_input_bps: 10_000,
    }
}

const EFFICIENCY: [u32; 2] = [9_000, 10_000];
const OUTSIDE: u64 = 400;

/// 10 seviye: 6 bağımsız, firma 0'da 4.
fn mixed() -> Holdings {
    Holdings::independent(10).unwrap().transfer(0, 4).unwrap()
}

fn gain_of(then: &Holdings, firm: usize) -> Option<u64> {
    gain(&plant(), (&mixed(), then), firm, (&EFFICIENCY, OUTSIDE)).unwrap()
}

/// Karışık defterde tasarruf: karışık bedel ⌈10.000 × 96.000 / 100.000⌉ = 9.600,
/// birim 400 → 384, ayda 1.000 birim: 16.000 kuruş.
#[test]
fn the_saving_follows_the_level_weighted_efficiency() {
    let saving = |held: &Holdings| saving(&plant(), held, &EFFICIENCY, OUTSIDE).unwrap();
    assert_eq!(saving(&Holdings::independent(10).unwrap()), 0);
    assert_eq!(saving(&mixed()), 16_000);
    let more = mixed().transfer(0, 2).unwrap();
    assert_eq!(saving(&more), 24_000);
}

/// Satın almada kazanç, işlemden sonraki pay eksi önceki pay; kâr tasarruf
/// değişimini içerir.
#[test]
fn a_purchase_gains_the_share_after_minus_the_share_before() {
    // Firma 0, 2 seviye daha: kâr 120.000 − 16.000 + 24.000 = 128.000;
    // ⌊128.000 × 6 / 10⌋ − ⌊120.000 × 4 / 10⌋ = 76.800 − 48.000.
    assert_eq!(gain_of(&mixed().transfer(0, 2).unwrap(), 0), Some(28_800));
    // Firma 1 (verimi normal): tasarruf değişmez, ⌊120.000 × 2 / 10⌋.
    assert_eq!(gain_of(&mixed().transfer(1, 2).unwrap(), 1), Some(24_000));
}

/// Kurdurmada yeni seviyeler diğer sahiplerin payını sulandırır.
#[test]
fn a_build_gains_after_dilution() {
    // Firma 1, 2 yeni seviye: karışık ⌈10.000 × 116.000 / 120.000⌉ = 9.667,
    // birim 386, tasarruf 14.000; kâr 118.000; ⌊118.000 × 2 / 12⌋ = 19.666.
    assert_eq!(
        gain_of(&mixed().grown(Some(1), 2).unwrap(), 1),
        Some(19_666)
    );
    // Firma 0: karışık 9.500, tasarruf 20.000; kâr 124.000; 62.000 − 48.000.
    assert_eq!(
        gain_of(&mixed().grown(Some(0), 2).unwrap(), 0),
        Some(14_000)
    );
}

#[test]
fn a_loss_or_no_change_is_no_gain() {
    assert_eq!(gain_of(&mixed(), 0), None);
    let losing = Plant {
        company: Company {
            profits: [-120_000; PROFIT_MONTHS],
            ..plant().company
        },
        ..plant()
    };
    let then = mixed().transfer(1, 2).unwrap();
    let lost = gain(&losing, (&mixed(), &then), 1, (&EFFICIENCY, OUTSIDE)).unwrap();
    assert_eq!(lost, None);
}

#[test]
fn the_payback_rounds_up_and_counts_the_wait() {
    assert_eq!(payback(1_000, 300, 0, 4), Some(4));
    assert_eq!(payback(1_000, 300, 0, 3), None);
    assert_eq!(payback(1_000, 300, 6, 10), Some(10));
    assert_eq!(payback(1_000, 300, 6, 9), None);
    assert_eq!(payback(1_000, 0, 0, 100), None);
}

/// Karşılanmayan talep yokken kurdurmanın kazancı bugünküyle aynıdır (s13).
#[test]
fn without_unmet_demand_a_build_gains_as_before() {
    let then = mixed().grown(Some(1), 2).unwrap();
    let none = Shortfall::default();
    let built = build_gain(&plant(), (&mixed(), &then), 1, (&EFFICIENCY, OUTSIDE), none);
    assert_eq!(built.unwrap(), gain_of(&then, 1));
    let idle = Shortfall {
        units: 0,
        output: 1_000,
        ..Shortfall::default()
    };
    let built = build_gain(&plant(), (&mixed(), &then), 1, (&EFFICIENCY, OUTSIDE), idle);
    assert_eq!(built.unwrap(), gain_of(&then, 1));
}

/// Victoria 3: talebi karşılanmayan binanın yeni seviyesi eskiler kadar kazanır.
/// 10 seviye 1.000 birim yapıyor (seviye başı 100), ayda 120.000 kâr (seviye
/// başı 12.000). Firma 1, 2 seviye kurduruyor: karşılanmayan talep 500 birim ≥
/// 200 → kâr 118.000 + 2 × 12.000 = 142.000; ⌊142.000 × 2 / 12⌋ = 23.666.
/// Karşılanmayan talep 100 birim (bir seviyelik) → 118.000 + 12.000; 21.666.
#[test]
fn a_build_with_unmet_demand_counts_the_new_levels_sales() {
    let then = mixed().grown(Some(1), 2).unwrap();
    let built = |units| {
        let short = Shortfall {
            units,
            output: 1_000,
            ..Shortfall::default()
        };
        build_gain(
            &plant(),
            (&mixed(), &then),
            1,
            (&EFFICIENCY, OUTSIDE),
            short,
        )
        .unwrap()
    };
    assert_eq!(built(500), Some(23_666));
    assert_eq!(built(200), Some(23_666));
    assert_eq!(built(100), Some(21_666));
    // Zarardaki tesisin yeni seviyesi kazanç getirmez.
    let losing = Plant {
        company: Company {
            profits: [-120_000; PROFIT_MONTHS],
            ..plant().company
        },
        ..plant()
    };
    let short = Shortfall {
        units: 500,
        output: 1_000,
        ..Shortfall::default()
    };
    let lost = build_gain(&losing, (&mixed(), &then), 1, (&EFFICIENCY, OUTSIDE), short);
    assert_eq!(lost.unwrap(), None);
}
