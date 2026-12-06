//! Kapının, politikanın ve çözücünün testleri.

use moneywar_society::Region;
use proptest::prelude::*;

use super::gate::{Reason, admit, apply, validate};
use super::*;
use crate::{
    CompanyRules, Firm, FirmRules, Holdings, Kind, Lot,
    character::Tastes,
    choose::{self, DealRules, Pick, best, best_by, rank},
    firm::{Kinds, Owners},
    report::Ties,
};

const N: usize = Region::COUNT;

fn rules() -> (FirmRules, DealRules) {
    let all = CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
    let firms = all.firms.unwrap();
    let deals = firms.deals.unwrap();
    (firms, deals)
}

/// Her bölgede 40 seviyeli bağımsız gıda ve ham madde tesisi.
fn owners() -> Owners {
    std::array::from_fn(|_| vec![Holdings::independent(40).unwrap(); 2])
}

fn kinds() -> Kinds {
    std::array::from_fn(|_| vec![Kind::FOOD, Kind::RAW])
}

fn purchase(firm: usize, region: usize, payback: u32, price: u64) -> Move {
    Move::Buy(crate::Purchase {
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
    })
}

fn build(firm: usize, region: usize, payback: u32, cost: u64) -> crate::Build {
    crate::Build {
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

fn firms(funds: &[u64]) -> Vec<Firm> {
    funds.iter().map(|fund| Firm { fund: *fund }).collect()
}

fn seen<'a>(
    firms: &'a [Firm],
    (owners, kinds): (&'a Owners, &'a Kinds),
    offers: Vec<Move>,
    tie_seed: Option<u64>,
) -> Observation<'a> {
    Observation {
        month: 30,
        firms,
        owners,
        kinds,
        neighbors: &[],
        tie_seed,
        offers,
    }
}

fn terms(rules: &(FirmRules, DealRules), busy: Option<(usize, usize)>) -> Terms<'_> {
    let busy = std::array::from_fn(|r| (0..2).map(|p| busy == Some((r, p))).collect());
    Terms {
        rules: &rules.0,
        deals: &rules.1,
        busy,
    }
}

fn report(closing: u64) -> crate::FirmReport {
    crate::FirmReport {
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

/// Kapı her geçersiz hamleyi sebebiyle reddeder; geçerli olanın önizlemesi
/// `apply`'ın kasadan çıkardığına eşittir.
#[test]
fn the_gate_rejects_each_kind_of_illegal_move_with_a_reason() {
    let rules = rules();
    let (owners, kinds) = (owners(), kinds());
    let funds = firms(&[1_000, 1_000]);
    let ok = purchase(0, 1, 50, 600);
    let grow = Move::Build(build(1, 2, 60, 300));
    let offers = vec![ok.clone(), grow.clone()];
    let seen = seen(&funds, (&owners, &kinds), offers, Some(1));
    let free = terms(&rules, None);
    let at = (&seen, &free);
    let preview = validate(&ok, at, &[]).unwrap();
    assert_eq!((preview.firm, preview.money, preview.levels), (0, 600, 2));
    // Kasa yetmez.
    let dear = purchase(0, 1, 50, 1_001);
    assert_eq!(validate(&dear, at, &[]), Err(Reason::CannotAfford));
    // Tesiste bu ay başka iş var, ya da yapımı sürüyor.
    let rival = purchase(1, 1, 50, 600);
    assert_eq!(
        validate(&rival, at, std::slice::from_ref(&ok)),
        Err(Reason::FacilityBusy)
    );
    let building = terms(&rules, Some((1, 0)));
    assert_eq!(
        validate(&ok, (&seen, &building), &[]),
        Err(Reason::FacilityBusy)
    );
    // Satılık değil: bu tesiste bu firmaya teklif yok.
    let elsewhere = purchase(0, 3, 50, 600);
    assert_eq!(validate(&elsewhere, at, &[]), Err(Reason::NotForSale));
    // Teklif var ama sayıları farklı.
    let cheaper = purchase(0, 1, 50, 500);
    assert_eq!(validate(&cheaper, at, &[]), Err(Reason::StaleTerms));
    // Kendi sınırlarının ötesi: geri ödeme sınırı ve ayda tek iş.
    let long = purchase(0, 1, rules.1.payback_months + 1, 600);
    assert_eq!(validate(&long, at, &[]), Err(Reason::BeyondLimits));
    let second = Move::Build(build(0, 2, 60, 300));
    assert_eq!(
        validate(&second, at, std::slice::from_ref(&ok)),
        Err(Reason::AlreadyMoved)
    );
    // Olmayan tesis ya da firma; kapıdan geçmeyen hamleler.
    let raw = Move::Build(crate::Build {
        kind: Kind::RAW,
        ..build(1, 2, 60, 300)
    });
    assert_eq!(validate(&raw, at, &[]), Err(Reason::NoSuchFacility));
    assert_eq!(
        validate(&purchase(5, 1, 50, 1), at, &[]),
        Err(Reason::NoSuchFirm)
    );
    let borrow = Move::Borrow { firm: 0, amount: 1 };
    assert_eq!(validate(&borrow, at, &[]), Err(Reason::Automatic));
    let hold = validate(&Move::Hold { firm: 1 }, at, &[]).unwrap();
    assert_eq!((hold.firm, hold.money), (1, 0));
    // İki geçerli hamle birlikte; önizlemeler kasadan çıkana eşit.
    let both = [ok, grow];
    let previews = admit(&both, at).unwrap();
    let reports = [report(1_000), report(1_000)];
    let (after, books) = apply((&funds, &reports), &both).unwrap();
    for p in &previews {
        assert_eq!(funds[p.firm].fund - after[p.firm].fund, p.money);
        assert_eq!(books[p.firm].projects, p.projects);
    }
    assert_eq!(previews[1].projects, 1);
}

/// Aynı tesisi isteyen emirler bugünkü kuralla ayrılır: kısa geri ödeme, sonra
/// tohumlu kura; emirlerin ve firmaların sırası sonucu değiştirmez.
#[test]
fn conflicting_orders_are_resolved_by_payback_then_the_seeded_draw() {
    let (owners, kinds) = (owners(), kinds());
    let funds = firms(&[1_000, 1_000, 1_000]);
    let (a, b) = (purchase(0, 1, 50, 600), purchase(1, 1, 40, 600));
    let offers = vec![a.clone(), b.clone()];
    let seen = seen(&funds, (&owners, &kinds), offers, Some(1));
    let orders = [a.clone(), b.clone()];
    let (deals, _) = choose::select(&Orders { moves: &orders }, &seen);
    assert_eq!(deals, vec![b.clone()], "kısa geri ödeme kazanır");
    // Eşit geri ödeme ve para: kura, sıradan bağımsız.
    let (c, d) = (purchase(0, 2, 50, 600), purchase(2, 2, 50, 600));
    let pair = |list: Vec<Move>| {
        let offers = list.clone();
        let seen = self::seen(&funds, (&owners, &kinds), offers, Some(1));
        choose::select(&Orders { moves: &list }, &seen)
    };
    let (one, ties) = pair(vec![c.clone(), d.clone()]);
    let (two, _) = pair(vec![d.clone(), c.clone()]);
    assert_eq!(one, two);
    assert_eq!(one.len(), 1);
    assert_eq!(ties.drawn, 1);
    let lot = |m: &Move| choose::draw(1, 30, (m.firm(), 2, Kind::FOOD));
    let expected = if lot(&c) < lot(&d) { &c } else { &d };
    assert_eq!(&one[0], expected);
    // Teklif olmayan emir seçilmez; kapı sebebini söyler.
    let ghost = [purchase(0, 4, 10, 600)];
    let (none, _) = choose::select(&Orders { moves: &ghost }, &seen);
    assert!(none.is_empty());
    let rules = rules();
    let free = terms(&rules, None);
    assert_eq!(
        validate(&ghost[0], (&seen, &free), &[]),
        Err(Reason::NotForSale)
    );
}

/// Kayıt, firma sırasıyla: kapı işi ya da `Hold`, sonra partiler, sonra borç.
#[test]
fn the_record_lists_each_firm_once_with_its_lots_and_loan() {
    let Move::Buy(bought) = purchase(1, 1, 50, 600) else {
        unreachable!()
    };
    let lot = Lot {
        region: 0,
        plant: 0,
        kind: Kind::FOOD,
        levels: 1,
        total: 40,
        floor: 10,
        price: 12,
        buyer: crate::Buyer::Firm(2),
    };
    let mut seller = report(0);
    seller.failure.lots = vec![lot];
    let mut borrower = report(0);
    borrower.credit.borrowed = 77;
    let books = [seller, report(0), borrower];
    let refound = build(0, 3, 60, 300);
    let moves = record(
        std::slice::from_ref(&bought),
        (&[], std::slice::from_ref(&refound)),
        &books,
    );
    assert_eq!(
        moves,
        vec![
            Move::Refound(refound),
            Move::Buy(bought),
            Move::Hold { firm: 2 },
            Move::Bid { firm: 2, lot },
            Move::Borrow {
                firm: 2,
                amount: 77
            },
        ]
    );
}

/// `HEAD 0532822`'deki seçimin kopyası (`choose::decide` içindeki turlar):
/// yerleşik politika bunun seçimlerini aynen vermeli.
type Ranking<'a> = (&'a dyn Fn(&Move) -> bool, &'a dyn Fn(&Move) -> Option<u64>);

fn old_select(funds: &[Firm], offers: &[Move], (near, lot): Ranking<'_>) -> (Vec<Move>, Ties) {
    let tastes = Tastes::default();
    let (mut deals, mut closed, mut ties): (Vec<Move>, Vec<(usize, usize)>, Ties) =
        (Vec::new(), Vec::new(), Ties::default());
    loop {
        let mut choices: Vec<&Move> = Vec::new();
        for (firm, state) in funds.iter().enumerate() {
            if deals.iter().any(|d| d.firm() == firm) {
                continue;
            }
            let taste = tastes.of(firm);
            let spend = taste.map_or(state.fund, |t| t.spendable(state.fund));
            let taken = |f: (usize, usize)| {
                closed.contains(&f) || deals.iter().any(|d| (d.region(), d.plant()) == f)
            };
            let mine: Vec<&Move> = (offers.iter())
                .filter(|o| o.firm() == firm && o.money() <= spend)
                .filter(|o| !taken((o.region(), o.plant())))
                .collect();
            match best_by(&mine, |o| rank(o, taste), near, lot) {
                Pick::One(c) => choices.extend(c),
                Pick::Drawn(c) => {
                    ties.drawn += 1;
                    choices.push(c);
                }
                Pick::Tied => ties.firms += 1,
            }
        }
        let mut facilities: Vec<(usize, usize)> =
            choices.iter().map(|m| (m.region(), m.plant())).collect();
        facilities.sort_unstable();
        facilities.dedup();
        for facility in facilities {
            let rivals: Vec<&Move> = (choices.iter().copied())
                .filter(|m| (m.region(), m.plant()) == facility)
                .collect();
            ties.contested += u32::from(rivals.len() > 1);
            match best(&rivals, near, lot) {
                Pick::One(c) => deals.extend(c.cloned()),
                Pick::Drawn(c) => {
                    ties.drawn += 1;
                    deals.push(c.clone());
                }
                Pick::Tied => {
                    ties.regions += 1;
                    closed.push(facility);
                }
            }
        }
        if choices.is_empty() {
            return (deals, ties);
        }
    }
}

fn arb_offer() -> impl Strategy<Value = Move> {
    (
        0..4_usize,
        0..N,
        0..2_usize,
        1..6_u32,
        1..4_u64,
        any::<bool>(),
    )
        .prop_map(|(firm, region, plant, payback, money, is_buy)| {
            let kind = if plant == 0 { Kind::FOOD } else { Kind::RAW };
            let money = money * 100;
            if is_buy {
                match purchase(firm, region, payback, money) {
                    Move::Buy(p) => Move::Buy(crate::Purchase { plant, kind, ..p }),
                    _ => unreachable!(),
                }
            } else {
                Move::Build(crate::Build {
                    plant,
                    kind,
                    ..build(firm, region, payback, money)
                })
            }
        })
}

proptest! {
    /// Yerleşik politika bugünkü seçimleri aynen verir; seçtiği hamleler emir
    /// olarak verilince aynı işler çıkar ve hepsi kapıdan geçer.
    #[test]
    fn the_plain_policy_makes_todays_choices_and_replays_as_orders(
        offers in prop::collection::vec(arb_offer(), 0..24),
        funds in prop::collection::vec(0..500_u64, 4),
        seed in prop::option::of(0..4_u64),
    ) {
        let (owners, kinds) = (owners(), kinds());
        let funds = firms(&funds);
        let seen = seen(&funds, (&owners, &kinds), offers.clone(), seed);
        let tastes = Tastes::default();
        let (new, new_ties) = choose::select(&CharacterPolicy { tastes: &tastes }, &seen);
        let near = |m: &Move| seen.is_near(m);
        let lot = |m: &Move| seen.lot(m);
        let (old, old_ties) = old_select(&funds, &offers, (&near, &lot));
        prop_assert_eq!(&new, &old);
        prop_assert_eq!(new_ties, old_ties);
        let rules = rules();
        let free = terms(&rules, None);
        prop_assert!(admit(&new, (&seen, &free)).is_ok());
        let (again, _) = choose::select(&Orders { moves: &new }, &seen);
        let sorted = |mut list: Vec<Move>| {
            list.sort_by_key(|m| (m.firm(), m.region(), m.plant()));
            list
        };
        prop_assert_eq!(sorted(again), sorted(new));
    }
}
