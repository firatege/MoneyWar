use super::*;

const N_SEEDS: u64 = 200;

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../../scenarios/country.json")).unwrap()
}

fn shocks(bad_bps: u32, good_bps: u32) -> ShockRules {
    ShockRules {
        period_months: 12,
        bad_bps,
        good_bps,
        min_bps: 1_000,
        max_bps: 3_000,
        min_months: 6,
        max_months: 12,
    }
}

/// Ülke kuralları, bütün şansla.
pub(crate) fn lucky(seed: u64) -> CompanyRules {
    let luck = LuckRules {
        start: Some(StartLuck {
            yield_bps: 2_000,
            size_bps: 2_000,
        }),
        harvest: Some(HarvestLuck {
            facilities: vec!["grain_farm".into(), "orchard".into(), "cotton_farm".into()],
            shocks: shocks(1_500, 1_500),
        }),
        foreign: Some(shocks(1_000, 1_000)),
    };
    CompanyRules {
        luck: Some(luck),
        ..country()
    }
    .with_seed(seed)
}

/// Eşleme: olan bölgelerin çarpanları sınırda ve toplamı korunur; olmayan
/// bölge 10.000; aynı tohum aynı, farklı tohumlar farklı çarpan verir.
#[test]
fn paired_factors_keep_their_sum_and_bounds() {
    let present = [true, true, false, true, true, true, true];
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..N_SEEDS {
        let f = paired(seed, 1, 7, (present, 2_000));
        assert_eq!(f, paired(seed, 1, 7, (present, 2_000)));
        assert_eq!(f[2], BPS);
        assert_eq!(
            f.iter().map(|x| u64::from(*x)).sum::<u64>(),
            7 * u64::from(BPS)
        );
        assert!(f.iter().all(|x| (8_000..=12_000).contains(x)));
        seen.insert(f);
    }
    assert!(seen.len() > 100, "tohum çarpanı değiştirmiyor");
}

/// Şok dönem içinde kalır, boyu ve süresi sınırda; olasılığı yaklaşık kuraldaki
/// kadar; olasılık sıfırsa şok yok.
#[test]
fn spells_stay_in_bounds() {
    let rules = shocks(1_500, 1_500);
    let (mut bad, mut good, mut blocks) = (0, 0, 0);
    for key in 0..N_SEEDS {
        for block in 0..20u32 {
            blocks += 1;
            let months = (block * 12 + 1)..=(block * 12 + 12);
            let found: Vec<Spell> = months.clone().filter_map(|m| rules.spell(key, m)).collect();
            let Some(first) = found.first() else {
                continue;
            };
            assert!(found.iter().all(|s| s == first), "dönemde tek şok");
            assert!(months.contains(&first.from) && months.contains(&first.to));
            let length = first.to - first.from + 1;
            assert_eq!(found.len(), length as usize);
            assert!((6..=12).contains(&length));
            let off = first.bps.abs_diff(BPS);
            assert!((1_000..=3_000).contains(&off));
            if first.bps < BPS { bad += 1 } else { good += 1 }
        }
    }
    let expected = blocks * 1_500 / 10_000;
    for n in [bad, good] {
        assert!(
            n * 10 > expected * 8 && n * 10 < expected * 12,
            "{n} / {expected}"
        );
    }
    let none = shocks(0, 0);
    assert!((1..=500).all(|m| none.spell(3, m).is_none()));
    assert!(rules.spell(3, 0).is_none());
}

/// Kural yokken kurallar ve tür tablosu aynı; kuralla her kaynağın bölge
/// verimlerinin toplamı en çok yuvarlama kadar değişir, sıfır sıfır kalır,
/// her verim ±%20 içinde; boylar da öyle.
#[test]
fn the_start_deal_keeps_totals() {
    let plain = country();
    assert_eq!(dealt(&plain).unwrap(), plain);
    let types = Types::new(&plain).unwrap();
    assert_eq!(sized(&types, &plain, Region::Ege).unwrap(), types);
    for seed in 0..20 {
        let rules = lucky(seed);
        let after = dealt(&rules).unwrap();
        assert_eq!(after.luck, rules.luck);
        let mut names: Vec<&String> = plain.regions.values().flat_map(|r| r.keys()).collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let of = |r: &CompanyRules| {
                REGION_KEYS.map(|k| r.regions[k].get(name).map_or(0, |x| x.yield_bps))
            };
            let (old, new) = (of(&plain), of(&after));
            for (o, n) in old.iter().zip(&new) {
                assert_eq!(*o == 0, *n == 0);
                assert!(
                    u64::from(*n) * 10 >= u64::from(*o) * 8
                        && u64::from(*n) * 10 <= u64::from(*o) * 12
                );
            }
        }
        let types = Types::new(&after).unwrap();
        let sizes: Vec<Vec<u32>> = (Region::ALL.iter())
            .map(|r| {
                sized(&types, &after, *r)
                    .unwrap()
                    .all()
                    .map(|t| t.start.size_bps)
                    .collect()
            })
            .collect();
        for t in types.all() {
            let k = t.kind.index();
            let present: Vec<u32> = (Region::ALL.iter())
                .filter(|r| t.is_present(**r))
                .map(|r| sizes[r.index()][k])
                .collect();
            let total: u32 = present.iter().sum();
            assert_eq!(total, BPS * u32::try_from(present.len()).unwrap());
            assert!(present.iter().all(|s| (8_000..=12_000).contains(s)));
        }
    }
}

/// Bozuk şans kuralları reddedilir.
#[test]
fn bad_luck_rules_are_rejected() {
    let with = |change: &dyn Fn(&mut LuckRules)| {
        let mut rules = lucky(1);
        change(rules.luck.as_mut().unwrap());
        rules.validate().is_err()
    };
    assert!(!with(&|_| ()));
    assert!(with(&|l| l.start.as_mut().unwrap().size_bps = 6_000));
    assert!(with(
        &|l| l.harvest.as_mut().unwrap().facilities = vec!["food_plant".into()]
    ));
    assert!(with(&|l| l.harvest.as_mut().unwrap().facilities.clear()));
    assert!(with(&|l| l.foreign.as_mut().unwrap().max_months = 13));
    assert!(with(&|l| l.foreign.as_mut().unwrap().bad_bps = 9_500));
    assert!(with(&|l| l.foreign.as_mut().unwrap().max_bps = 9_500));
    assert!(with(&|l| l.foreign.as_mut().unwrap().min_months = 0));
}

/// Tohum firma kuralına yazılır; firmasız kurallar aynı kalır.
#[test]
fn the_seed_goes_into_the_firm_rules() {
    assert_eq!(seed_of(&country()), 47);
    assert_eq!(seed_of(&country().with_seed(9)), 9);
    let firm_less = CompanyRules {
        firms: None,
        ..country()
    };
    assert_eq!(firm_less.clone().with_seed(9), firm_less);
}
