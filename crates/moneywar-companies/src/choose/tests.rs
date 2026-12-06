use super::*;
use crate::{Holdings, firm::FirmReport};
use proptest::prelude::*;

fn purchase(firm: usize, region: usize, payback: u32, price: u64) -> Purchase {
    Purchase {
        firm,
        region,
        plant: 0,
        kind: Kind::FOOD,
        levels: 2,
        total: 40,
        worth: 1_000,
        price,
        gain: 10,
        payback,
        from_state: false,
    }
}

fn build(firm: usize, region: usize, payback: u32, cost: u64) -> Build {
    Build {
        firm,
        region,
        plant: 0,
        kind: Kind::FOOD,
        levels: 2,
        places: 2,
        cost,
        gain: 10,
        payback,
    }
}

/// Aynı teklif, bölgenin ham madde tesisinde (sıra 1).
fn raw(purchase: &Purchase) -> Purchase {
    Purchase {
        plant: 1,
        kind: Kind::RAW,
        ..purchase.clone()
    }
}

fn no_lot(_: &Purchase) -> Option<u64> {
    None
}

fn food(firm: usize, region: usize) -> (usize, usize, Kind) {
    (firm, region, Kind::FOOD)
}

/// Kısa geri ödeme kazanır; eşitlikte komşu, sonra az para; yine eşitse kimse.
#[test]
#[allow(clippy::many_single_char_names)]
fn the_shortest_payback_wins_then_a_neighbor_then_less_money_else_nobody() {
    let far = |_: &Purchase| false;
    let (a, b) = (purchase(0, 1, 50, 100), purchase(0, 2, 60, 10));
    assert_eq!(best(&[&a, &b], far, no_lot), Pick::One(Some(&a)));
    let (c, d) = (purchase(0, 1, 50, 100), purchase(0, 2, 50, 100));
    assert_eq!(
        best(&[&c, &d], far, no_lot),
        Pick::Tied,
        "eşit kalan seçilmez"
    );
    let near = |p: &Purchase| p.region == 2;
    assert_eq!(best(&[&c, &d], near, no_lot), Pick::One(Some(&d)));
    let e = purchase(0, 3, 50, 90);
    assert_eq!(best(&[&c, &d, &e], far, no_lot), Pick::One(Some(&e)));
    assert_eq!(best::<Purchase>(&[], far, no_lot), Pick::One(None));
    // Sıra sonucu değiştirmez.
    assert_eq!(best(&[&e, &d, &c], far, no_lot), Pick::One(Some(&e)));
    assert_eq!(best(&[&d, &c], far, no_lot), Pick::Tied);
}

/// Kura yalnız (tohum, ay, firma, bölge, tür)'e bağlıdır: aynı girdiyle hep aynı,
/// listedeki sıra sonucu değiştirmez; farklı tohum başka seçimler yapar. Kura da
/// eşitse kimse seçilmez.
#[test]
fn a_seeded_draw_breaks_ties_deterministically_and_depends_on_the_seed() {
    assert_eq!(draw(7, 30, food(2, 4)), draw(7, 30, food(2, 4)));
    assert_ne!(
        draw(7, 30, food(2, 4)),
        draw(7, 30, food(4, 2)),
        "firma ve bölge yer değiştiremez"
    );
    assert_ne!(draw(7, 30, food(2, 4)), draw(7, 31, food(2, 4)));
    let far = |_: &Purchase| false;
    let offers: Vec<Purchase> = (0..7).map(|r| purchase(0, r, 50, 100)).collect();
    let refs: Vec<&Purchase> = offers.iter().collect();
    let reversed: Vec<&Purchase> = offers.iter().rev().collect();
    let pick = |seed: u64, month: u32, list: &[&Purchase]| match best(list, far, |p: &Purchase| {
        Some(draw(seed, month, food(p.firm, p.region)))
    }) {
        Pick::Drawn(p) => p.region,
        other => panic!("{other:?}"),
    };
    for month in 1..50 {
        assert_eq!(pick(1, month, &refs), pick(1, month, &reversed));
    }
    let picks = |seed| {
        (1..50)
            .map(|month| pick(seed, month, &refs))
            .collect::<Vec<_>>()
    };
    assert_eq!(picks(1), picks(1));
    assert_ne!(picks(1), picks(2));
    let regions: std::collections::BTreeSet<usize> = picks(1).into_iter().collect();
    assert!(regions.len() >= 5, "kura bir bölgeye yığılmaz: {regions:?}");
    // Aynı kura (aynı firma ve bölge, iki ayrı iş) yine kimseyi seçmez.
    let twin = [purchase(0, 1, 50, 100), purchase(0, 1, 50, 100)];
    let same = best(&[&twin[0], &twin[1]], far, |p: &Purchase| {
        Some(draw(1, 1, food(p.firm, p.region)))
    });
    assert_eq!(same, Pick::Tied);
    // Kura yalnız eşitlikte kullanılır.
    let (short, long) = (purchase(0, 1, 49, 100), purchase(0, 2, 50, 100));
    let lot = |p: &Purchase| Some(draw(1, 1, food(p.firm, p.region)));
    assert_eq!(best(&[&long, &short], far, lot), Pick::One(Some(&short)));
}

fn report(closing: u64) -> FirmReport {
    FirmReport {
        opening: closing,
        levels: 0,
        type_levels: vec![0, 0],
        payouts: 0,
        kept: 0,
        costs: 0,
        returned: 0,
        invested: 0,
        projects: 0,
        bought: 0,
        excess: 0,
        called: 0,
        to_owner: 0,
        closing,
        failure: crate::FirmFailure::default(),
        credit: crate::FirmCredit::default(),
    }
}

/// Her bölgede 40 seviyeli bağımsız gıda ve ham madde tesisi.
fn owners() -> Owners {
    std::array::from_fn(|_| vec![Holdings::independent(40).unwrap(); 2])
}

/// Her bölgede gıda tesisi, sonra ham madde tesisi.
fn kinds() -> Kinds {
    std::array::from_fn(|_| vec![Kind::FOOD, Kind::RAW])
}

fn decided(funds: &[u64], purchases: &[Purchase], builds: &[Build]) -> Decided {
    let firms: Vec<Firm> = funds.iter().map(|fund| Firm { fund: *fund }).collect();
    let reports: Vec<FirmReport> = funds.iter().map(|fund| report(*fund)).collect();
    decide(
        (&firms, &reports),
        (&owners(), &kinds()),
        (purchases, builds),
        &[],
        (None, 30, &Tastes::default()),
    )
    .unwrap()
}

/// Her firma bir iş seçer; bir bölgede firmaların seçimlerinden en iyisi yapılır;
/// kaybeden sıradaki teklifine geçer; para yalnız işi yapan firmanın kasasından
/// çıkar.
#[test]
fn one_move_per_firm_and_per_region_paid_from_the_fund() {
    let offers = [purchase(0, 1, 40, 300), purchase(1, 1, 50, 200)];
    let builds = [build(0, 2, 45, 100), build(1, 3, 60, 100)];
    let d = decided(&[1_000, 1_000], &offers, &builds);
    // Firma 0: 40 ay (bölge 1); firma 1: 50 ay (bölge 1) ve 60 ay (bölge 3) → 50.
    // Bölge 1: firma 0 kazanır; firma 1 ikinci turda bölge 3'ü kurdurur.
    assert_eq!(d.bought, vec![offers[0].clone()]);
    assert_eq!(d.builds, vec![builds[1].clone()]);
    assert_eq!(d.firms[0].fund, 700);
    assert_eq!((d.firms[1].fund, d.reports[1].invested), (900, 100));
    assert_eq!((d.reports[0].bought, d.reports[0].closing), (300, 700));
    // İki firma bölge 1'i istedi: bir yarış, eşitlik yok.
    assert_eq!(
        d.ties,
        Ties {
            contested: 1,
            ..Ties::default()
        }
    );
    // Kasası yetmeyenin teklifi sayılmaz.
    let poor = decided(&[299, 1_000], &offers, &builds);
    assert_eq!(poor.bought, vec![offers[1].clone()]);
    let built = decided(&[1_000, 1_000], &[], &builds);
    assert_eq!(built.builds.len(), 2);
    assert_eq!(
        (built.reports[0].invested, built.reports[0].projects),
        (100, 1)
    );
}

/// Eşitlikler sayılır: firmanın iki eşit teklifi ve bir bölgede iki eşit firma.
#[test]
fn ties_between_offers_and_between_firms_are_counted_and_nobody_is_chosen() {
    let mine = [purchase(0, 1, 40, 300), purchase(0, 2, 40, 300)];
    let d = decided(&[1_000], &mine, &[]);
    assert!(d.bought.is_empty());
    assert_eq!(
        d.ties,
        Ties {
            firms: 1,
            regions: 0,
            drawn: 0,
            contested: 0,
        }
    );
    let rivals = [purchase(0, 1, 40, 300), purchase(1, 1, 40, 300)];
    let d = decided(&[1_000, 1_000], &rivals, &[]);
    assert!(d.bought.is_empty());
    assert_eq!(
        d.ties,
        Ties {
            firms: 0,
            regions: 1,
            drawn: 0,
            contested: 1,
        }
    );
    assert_eq!((d.firms[0].fund, d.firms[1].fund), (1_000, 1_000));
    // Kura tohumuyla iki eşitlik de çözülür: firma 0 bir bölge seçer, bölge 1'de bir firma kazanır.
    let firms = [Firm { fund: 1_000 }, Firm { fund: 1_000 }];
    let reports = [report(1_000), report(1_000)];
    let seeded = |offers: &[Purchase]| {
        decide(
            (&firms, &reports),
            (&owners(), &kinds()),
            (offers, &[]),
            &[],
            (Some(5), 30, &Tastes::default()),
        )
        .unwrap()
    };
    let d = seeded(&mine);
    assert_eq!(
        (d.bought.len(), d.ties),
        (
            1,
            Ties {
                firms: 0,
                regions: 0,
                drawn: 1,
                contested: 0,
            }
        )
    );
    let lowest = if draw(5, 30, food(0, 1)) < draw(5, 30, food(0, 2)) {
        1
    } else {
        2
    };
    assert_eq!(d.bought[0].region, lowest);
    let d = seeded(&rivals);
    assert_eq!((d.bought.len(), d.ties.drawn), (1, 1));
    let winner = usize::from(draw(5, 30, food(0, 1)) > draw(5, 30, food(1, 1)));
    assert_eq!(d.bought[0].firm, winner);
}

#[test]
fn the_check_finds_lost_money_and_double_moves() {
    let firms = [Firm { fund: 1_000 }, Firm { fund: 1_000 }];
    let settled = [report(1_000), report(1_000)];
    let offers = [purchase(0, 1, 40, 300)];
    let builds = [build(1, 2, 45, 100)];
    let d = decided(&[1_000, 1_000], &offers, &builds);
    let ok = |after: &[Firm], reports: &[FirmReport], b: &[Purchase], g: &[Build]| {
        check((&firms, after), (&settled, reports), (b, g), 30).is_ok()
    };
    assert!(ok(&d.firms, &d.reports, &d.bought, &d.builds));
    let lost = [Firm { fund: 699 }, d.firms[1].clone()];
    assert!(!ok(&lost, &d.reports, &d.bought, &d.builds));
    let twice = [purchase(0, 1, 40, 300), purchase(0, 3, 40, 0)];
    assert!(!ok(&d.firms, &d.reports, &twice, &d.builds), "firma iki iş");
    let same_region = [build(1, 1, 45, 100)];
    assert!(
        !ok(&d.firms, &d.reports, &d.bought, &same_region),
        "bölgede iki iş"
    );
    let dear = [purchase(0, 1, 40, 1_001)];
    assert!(!ok(&d.firms, &d.reports, &dear, &d.builds), "kasa yetmiyor");
}

/// Kura bölgenin iki tesisini türüyle ayırır: aynı firmanın aynı bölgedeki eşit
/// gıda ve ham madde teklifi kurayla çözülür (tür karmaya girmeseydi ikisinin
/// kurası aynı olur, kimse seçilmezdi).
#[test]
fn the_draw_separates_the_two_facilities_of_a_region() {
    assert_ne!(
        draw(47, 30, (2, 4, Kind::FOOD)),
        draw(47, 30, (2, 4, Kind::RAW))
    );
    let far = |_: &Purchase| false;
    let (meal, grain) = (purchase(0, 1, 50, 100), raw(&purchase(0, 1, 50, 100)));
    let lot = |p: &Purchase| Some(draw(47, 30, (p.firm, p.region, p.kind)));
    let picked = best(&[&meal, &grain], far, lot);
    let lower = if lot(&meal) < lot(&grain) {
        &meal
    } else {
        &grain
    };
    assert_eq!(picked, Pick::Drawn(lower));
    assert_eq!(best(&[&grain, &meal], far, lot), Pick::Drawn(lower));
}

/// Bir bölgenin gıda ve ham madde tesisinde aynı ay iki ayrı firmanın işi olur;
/// aynı tesiste yine tek iş. Kontrol de tesis başına bir işe bakar.
#[test]
fn one_move_per_facility_lets_food_and_raw_deals_share_a_month() {
    let offers = [purchase(0, 1, 40, 300), raw(&purchase(1, 1, 50, 200))];
    let d = decided(&[1_000, 1_000], &offers, &[]);
    assert_eq!(d.bought, offers.to_vec());
    assert_eq!((d.firms[0].fund, d.firms[1].fund), (700, 800));
    let firms = [Firm { fund: 1_000 }, Firm { fund: 1_000 }];
    let settled = [report(1_000), report(1_000)];
    let ok = |b: &[Purchase]| check((&firms, &d.firms), (&settled, &d.reports), (b, &[]), 30);
    assert!(ok(&d.bought).is_ok());
    let same = [raw(&purchase(0, 1, 40, 300)), raw(&purchase(1, 1, 50, 200))];
    let d = decided(&[1_000, 1_000], &same, &[]);
    assert_eq!(d.bought, vec![same[0].clone()], "aynı tesiste tek iş");
    let twice = [same[0].clone(), same[1].clone()];
    let funds = [Firm { fund: 700 }, Firm { fund: 800 }];
    let reports = [
        FirmReport {
            bought: 300,
            closing: 700,
            ..report(1_000)
        },
        FirmReport {
            bought: 200,
            closing: 800,
            ..report(1_000)
        },
    ];
    let double = check((&firms, &funds), (&settled, &reports), (&twice, &[]), 30);
    assert!(double.is_err(), "ham madde tesisinde iki iş");
}

/// Komşu kuralı türe bakar: komşu bölgede ham madde seviyesi olan firma ham
/// madde teklifinde yakındır, gıda teklifinde değil.
#[test]
fn the_neighbor_rule_looks_at_the_same_kind() {
    let mut owners = owners();
    owners[2][1] = owners[2][1].transfer(0, 4).unwrap();
    let neighbors = [(Region::ALL[1], Region::ALL[2])];
    assert!(is_near((0, 1, Kind::RAW), (&owners, &kinds()), &neighbors));
    assert!(!is_near(
        (0, 1, Kind::FOOD),
        (&owners, &kinds()),
        &neighbors
    ));
    assert!(!is_near((1, 1, Kind::RAW), (&owners, &kinds()), &neighbors));
    owners[2][0] = owners[2][0].transfer(1, 4).unwrap();
    assert!(is_near((1, 1, Kind::FOOD), (&owners, &kinds()), &neighbors));
    assert!(!is_near((1, 1, Kind::RAW), (&owners, &kinds()), &neighbors));
}

/// Kaybeden sıradaki teklifine geçer (Victoria 3: yatırım yalnız para ve
/// satılık olanla sınırlı): turlar, işi olmayan firmanın alınmamış bir tesiste
/// kasasına yeten teklifi kalmayana dek sürer. Firma ayda bir iş, tesis ayda bir
/// iş görür; bu ay alınan tesis kaybeden için de kapanır.
#[test]
fn a_firm_that_loses_moves_on_to_its_next_offer() {
    let offers = [
        purchase(0, 1, 40, 100),
        purchase(0, 4, 90, 100),
        purchase(1, 1, 50, 100),
        purchase(1, 2, 60, 100),
        purchase(1, 3, 70, 100),
        purchase(1, 5, 65, 2_000),
        purchase(2, 2, 50, 100),
    ];
    let d = decided(&[1_000, 1_000, 1_000], &offers, &[]);
    // 1. tur: bölge 1 → firma 0, bölge 2 → firma 2. 2. tur: firma 1'in kalan
    // bölgesi 3 (bölge 5'e kasası yetmez); firma 0'ın bölge 4 teklifi kullanılmaz.
    let mut got: Vec<(usize, usize)> = d.bought.iter().map(|p| (p.firm, p.region)).collect();
    got.sort_unstable();
    assert_eq!(got, [(0, 1), (1, 3), (2, 2)]);
    // Bölge 1'de firma 0 ve 1 yarıştı.
    assert_eq!(
        d.ties,
        Ties {
            contested: 1,
            ..Ties::default()
        }
    );
    // Üç tur: 1. turda bölge 1 → firma 0, bölge 5 → firma 3; 2. turda firma 1
    // ve 2 bölge 2'de karşılaşır, firma 2 kazanır; 3. turda firma 1 bölge 3'ü alır.
    let chain = [
        purchase(0, 1, 40, 100),
        purchase(1, 1, 50, 100),
        purchase(1, 2, 60, 100),
        purchase(1, 3, 70, 100),
        purchase(2, 5, 41, 100),
        purchase(2, 2, 45, 100),
        purchase(3, 5, 40, 100),
    ];
    let d = decided(&[1_000; 4], &chain, &[]);
    let mut got: Vec<(usize, usize)> = d.bought.iter().map(|p| (p.firm, p.region)).collect();
    got.sort_unstable();
    assert_eq!(got, [(0, 1), (1, 3), (2, 2), (3, 5)]);
}

/// Bir tesiste eşit kalan (kurasız) iki firma o tesisi alamaz; tesis bu ay
/// kapanır ve ikisi de sıradaki teklifine geçer.
#[test]
fn a_tied_facility_closes_for_the_month_and_both_firms_move_on() {
    let offers = [
        purchase(0, 1, 40, 300),
        purchase(1, 1, 40, 300),
        purchase(0, 2, 60, 100),
        purchase(1, 3, 60, 100),
    ];
    let d = decided(&[1_000, 1_000], &offers, &[]);
    let mut got: Vec<(usize, usize)> = d.bought.iter().map(|p| (p.firm, p.region)).collect();
    got.sort_unstable();
    assert_eq!(got, [(0, 2), (1, 3)]);
    assert_eq!(d.ties.regions, 1);
}

/// Bir firmanın bütün teklifleri: firma, bölge, sıra (0 gıda, 1 ham madde),
/// geri ödeme, fiyat; kasası.
type Case = (Vec<(usize, usize, usize, u32, u64, bool)>, Vec<u64>);

fn case() -> impl Strategy<Value = Case> {
    let offer = (
        0..4usize,
        0..Region::COUNT,
        0..2usize,
        40..44u32,
        1..4u64,
        any::<bool>(),
    );
    (
        prop::collection::vec(offer, 0..24),
        prop::collection::vec(0..5u64, 4),
    )
}

/// Teklifleri satın alma ya da kurdurma olarak kurar; `relabel` firma numarasını
/// değiştirir.
fn moves(case: &Case, relabel: &[usize]) -> (Vec<Purchase>, Vec<Build>, Vec<u64>) {
    let (offers, funds) = case;
    let at = |plant: usize| if plant == 0 { Kind::FOOD } else { Kind::RAW };
    let (mut bought, mut built) = (Vec::new(), Vec::new());
    // Firmanın bir tesiste tek teklifi olur (oyunda da öyle).
    let mut seen = Vec::new();
    for (firm, region, plant, payback, money, is_build) in offers {
        if seen.contains(&(*firm, *region, *plant)) {
            continue;
        }
        seen.push((*firm, *region, *plant));
        let firm = relabel[*firm];
        if *is_build {
            built.push(Build {
                plant: *plant,
                kind: at(*plant),
                ..build(firm, *region, *payback, *money)
            });
        } else {
            bought.push(Purchase {
                plant: *plant,
                kind: at(*plant),
                ..purchase(firm, *region, *payback, *money)
            });
        }
    }
    let mut new_funds = vec![0; funds.len()];
    for (firm, fund) in funds.iter().enumerate() {
        new_funds[relabel[firm]] = *fund;
    }
    (bought, built, new_funds)
}

fn deals(d: &Decided, back: &[usize]) -> Vec<(usize, usize, usize, bool)> {
    let mut all: Vec<_> = (d.bought.iter())
        .map(|p| (back[p.firm], p.region, p.plant, false))
        .chain(
            d.builds
                .iter()
                .map(|b| (back[b.firm], b.region, b.plant, true)),
        )
        .collect();
    all.sort_unstable();
    all
}

fn decide_with(
    (bought, built, funds): &(Vec<Purchase>, Vec<Build>, Vec<u64>),
    seed: Option<u64>,
) -> Decided {
    let firms: Vec<Firm> = funds.iter().map(|fund| Firm { fund: *fund }).collect();
    let reports: Vec<FirmReport> = funds.iter().map(|fund| report(*fund)).collect();
    decide(
        (&firms, &reports),
        (&owners(), &kinds()),
        (bought, built),
        &[],
        (seed, 30, &Tastes::default()),
    )
    .unwrap()
}

proptest! {
    /// Sonuç firma numarasına ve listelerin sırasına bağlı değildir (kurasız;
    /// kura firma numarasını karıştırdığından kuralı oyunda numara yine sonucu
    /// değiştirmez ama başka bir kura çeker). Kurayla da liste sırası sonucu
    /// değiştirmez. Her firma ve her tesis en çok bir iş görür; kurayla, işi
    /// olmayan firmanın işi olmayan bir tesiste kasasına yeten teklifi kalmaz.
    #[test]
    fn rounds_do_not_depend_on_firm_numbers_or_list_order(
        case in case(),
        relabel in Just(vec![0usize, 1, 2, 3]).prop_shuffle(),
    ) {
        let same: Vec<usize> = (0..4).collect();
        let plain = moves(&case, &same);
        let mut back = vec![0; 4];
        for (old, new) in relabel.iter().enumerate() {
            back[*new] = old;
        }
        let renamed = moves(&case, &relabel);
        let reversed = (
            plain.0.iter().rev().cloned().collect(),
            plain.1.iter().rev().cloned().collect(),
            plain.2.clone(),
        );
        let a = decide_with(&plain, None);
        prop_assert_eq!(deals(&a, &same), deals(&decide_with(&renamed, None), &back));
        prop_assert_eq!(deals(&a, &same), deals(&decide_with(&reversed, None), &same));
        let seeded = decide_with(&plain, Some(47));
        prop_assert_eq!(
            deals(&seeded, &same),
            deals(&decide_with(&reversed, Some(47)), &same)
        );
        let firms: Vec<Firm> = plain.2.iter().map(|fund| Firm { fund: *fund }).collect();
        let settled: Vec<FirmReport> = plain.2.iter().map(|fund| report(*fund)).collect();
        for d in [&a, &seeded] {
            let books = check(
                (&firms, &d.firms),
                (&settled, &d.reports),
                (&d.bought, &d.builds),
                30,
            );
            prop_assert!(books.is_ok());
        }
        let done = deals(&seeded, &same);
        let left = (plain.0.iter().map(|p| (p.firm, p.region, p.plant, p.price)))
            .chain(plain.1.iter().map(|b| (b.firm, b.region, b.plant, b.cost)))
            .filter(|(firm, region, plant, money)| {
                !done.iter().any(|d| d.0 == *firm)
                    && !done.iter().any(|d| (d.1, d.2) == (*region, *plant))
                    && *money <= plain.2[*firm]
            })
            .count();
        prop_assert_eq!(left, 0, "kurayla işi olmayan firmanın teklifi kalmaz");
    }
}

/// Karakterli karar: `tastes` firma sırasıyla.
fn decided_as(
    funds: &[u64],
    (bought, built): (&[Purchase], &[Build]),
    tastes: Vec<Taste>,
) -> Decided {
    let firms: Vec<Firm> = funds.iter().map(|fund| Firm { fund: *fund }).collect();
    let reports: Vec<FirmReport> = funds.iter().map(|fund| report(*fund)).collect();
    decide(
        (&firms, &reports),
        (&owners(), &kinds()),
        (bought, built),
        &[],
        (Some(47), 30, &Tastes::new(tastes)),
    )
    .unwrap()
}

fn gained(p: &Purchase, gain: u64) -> Purchase {
    Purchase { gain, ..p.clone() }
}

fn taste(goal: Goal) -> Taste {
    Taste {
        goal,
        ..Taste::default()
    }
}

/// Amaç: `payback` en kısa geri ödemeyi (bugünkü kural), `gain` en büyük
/// kazancı seçer; karaktersiz firma bugünkü gibi.
#[test]
fn the_goal_decides_between_quick_and_big() {
    let quick = gained(&purchase(0, 1, 40, 100), 10);
    let big = gained(&purchase(0, 2, 80, 100), 30);
    let offers = [quick.clone(), big.clone()];
    let pick = |tastes| decided_as(&[1_000], (&offers, &[]), tastes).bought;
    assert_eq!(pick(vec![taste(Goal::Payback)]), vec![quick.clone()]);
    assert_eq!(pick(vec![taste(Goal::Gain)]), vec![big]);
    assert_eq!(pick(Vec::new()), vec![quick]);
}

/// Tercih önce gelir: kurdurma isteyen daha kısa geri ödemeli satın almayı
/// bırakır; tür ve bölge tercihi de öyle; tercihe uyan yoksa diğerlerine bakar.
#[test]
fn a_preference_comes_before_the_goal() {
    let buy = purchase(0, 1, 40, 100);
    let make = build(0, 2, 70, 100);
    let builder = Taste {
        deal: Some(DealKind::Build),
        ..Taste::default()
    };
    let d = decided_as(
        &[1_000],
        (std::slice::from_ref(&buy), std::slice::from_ref(&make)),
        vec![builder.clone()],
    );
    assert_eq!((d.bought.len(), d.builds), (0, vec![make]));
    let d = decided_as(&[1_000], (std::slice::from_ref(&buy), &[]), vec![builder]);
    assert_eq!(d.bought, vec![buy.clone()]);
    let grain = raw(&purchase(0, 3, 60, 100));
    let farmer = Taste {
        kinds: vec![Kind::RAW.index()],
        ..Taste::default()
    };
    let d = decided_as(&[1_000], (&[buy.clone(), grain.clone()], &[]), vec![farmer]);
    assert_eq!(d.bought, vec![grain]);
    let local = Taste {
        regions: vec![5],
        ..Taste::default()
    };
    let home = purchase(0, 5, 90, 100);
    let d = decided_as(&[1_000], (&[buy, home.clone()], &[]), vec![local]);
    assert_eq!(d.bought, vec![home]);
}

/// Yedek isteğe bağlı işe harcanmaz: kasa 1.000, yedek 800 → 200'ü aşan teklif
/// sayılmaz; firma ucuz teklife geçer.
#[test]
fn the_reserve_is_not_spent() {
    let dear = purchase(0, 1, 40, 300);
    let cheap = purchase(0, 2, 60, 200);
    let careful = Taste {
        reserve: 800,
        ..Taste::default()
    };
    let d = decided_as(
        &[1_000],
        (&[dear.clone(), cheap.clone()], &[]),
        vec![careful],
    );
    assert_eq!(d.bought, vec![cheap]);
    assert_eq!(d.firms[0].fund, 800);
    let d = decided_as(
        &[1_000],
        (std::slice::from_ref(&dear), &[]),
        vec![Taste::default()],
    );
    assert_eq!(d.bought, vec![dear]);
}

/// Bir tesiste yarışan firmalardan bugünkü kuralla (en kısa geri ödeme) biri
/// kazanır: kazanç peşindeki firma kaybeder ve sıradakine geçer.
#[test]
fn rivals_at_a_facility_are_still_judged_by_payback() {
    let wanted = gained(&purchase(0, 1, 80, 100), 30);
    let fallback = gained(&purchase(0, 2, 90, 100), 5);
    let rival = purchase(1, 1, 50, 100);
    let offers = [wanted, fallback.clone(), rival.clone()];
    let tastes = vec![taste(Goal::Gain), taste(Goal::Payback)];
    let d = decided_as(&[1_000, 1_000], (&offers, &[]), tastes);
    let mut got = d.bought.clone();
    got.sort_by_key(|p| p.firm);
    assert_eq!(got, vec![fallback, rival]);
    assert_eq!(d.ties.contested, 1);
}

proptest! {
    /// Bugünkü kuralın karakteri (en kısa geri ödeme, yedeksiz, tercihsiz) ile
    /// karaktersiz karar aynıdır; karakterli karar da liste sırasına bakmaz.
    #[test]
    fn a_plain_character_decides_like_no_character(case in case()) {
        let same: Vec<usize> = (0..4).collect();
        let plain = moves(&case, &same);
        let (bought, built, funds) = &plain;
        let a = decided_as(funds, (bought, built), Vec::new());
        let b = decided_as(funds, (bought, built), vec![Taste::default(); 4]);
        prop_assert_eq!(deals(&a, &same), deals(&b, &same));
        let mixed = vec![taste(Goal::Gain), Taste { reserve: 1, ..Taste::default() },
            Taste { deal: Some(DealKind::Build), ..Taste::default() }, Taste::default()];
        let c = decided_as(funds, (bought, built), mixed.clone());
        let rev: Vec<Purchase> = bought.iter().rev().cloned().collect();
        let rev_b: Vec<Build> = built.iter().rev().cloned().collect();
        let d = decided_as(funds, (&rev, &rev_b), mixed);
        prop_assert_eq!(deals(&c, &same), deals(&d, &same));
    }
}
