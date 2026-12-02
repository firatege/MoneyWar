use super::*;
use crate::{Company, Grant, Materials, entry::empty_company, finance::tests::rules};

const WAGE: u64 = 1_000;

/// 100 iş yerli tesis; en küçük kadrosu 10 kişidir.
fn plant(cash: u64) -> Plant {
    Plant {
        company: Company {
            cash,
            capacity: 100,
            stock: 7,
            staff: 6,
            ..empty_company()
        },
        materials: Materials { stock: 5, cost: 1 },
        points: 40,
        input_bps: 10_000,
        base_input_bps: 10_000,
        was_short: false,
    }
}

fn local(plants: Vec<Plant>) -> Local {
    Local {
        plants,
        raw: empty_company(),
        shop: 3,
        price_balance: -2,
        pay_balance: 4,
    }
}

fn closing() -> FoodRules {
    FoodRules {
        closes_broke: true,
        ..rules()
    }
}

/// Yalnız ilk bölgede tesis vardır.
fn run(plants: Vec<Plant>, rules: &FoodRules) -> (Vec<Plant>, Vec<Option<usize>>, Vec<Closed>) {
    let count = plants.len();
    let mut locals: [Local; Region::COUNT] = std::array::from_fn(|_| local(Vec::new()));
    locals[0] = local(plants);
    let mut owners: Owners = Default::default();
    owners[0] = (0..count).map(Some).collect();
    let mut wages: [Vec<u64>; Region::COUNT] = Default::default();
    wages[0] = vec![WAGE; count];
    let (locals, owners, closed) = close(locals, &owners, &wages, &[rules; Region::COUNT]).unwrap();
    let [first, ..] = locals;
    assert_eq!(
        (first.shop, first.price_balance, first.pay_balance),
        (3, -2, 4)
    );
    let [kept, ..] = owners;
    (first.plants, kept, closed)
}

#[test]
fn a_broke_plant_closes_and_leaves_its_rivals_in_order() {
    let min = 10 * WAGE;
    let plants = vec![plant(min), plant(min - 1), plant(min + 5)];
    let (kept, owners, closed) = run(plants, &closing());
    assert_eq!(kept, vec![plant(min), plant(min + 5)]);
    assert_eq!(owners, vec![Some(0), Some(2)]);
    assert_eq!(closed.len(), 1);
    let gone = &closed[0];
    assert_eq!((gone.region, gone.plant, gone.firm), (0, 1, Some(1)));
    assert_eq!(gone.state, plant(min - 1));
}

#[test]
fn nothing_closes_when_the_rule_is_off() {
    let off = FoodRules {
        closes_broke: false,
        ..rules()
    };
    let (kept, owners, closed) = run(vec![plant(0), plant(50_000)], &off);
    assert_eq!((kept.len(), owners.len(), closed.len()), (2, 2, 0));
}

#[test]
fn a_region_never_loses_its_last_plants() {
    // Hepsi battıysa hiçbiri kapanmaz; yeni sahip devralır.
    let (kept, _, closed) = run(vec![plant(0), plant(1)], &closing());
    assert_eq!((kept.len(), closed.len()), (2, 0));
    let (kept, _, closed) = run(vec![plant(0)], &closing());
    assert_eq!((kept.len(), closed.len()), (1, 0));
}

#[test]
fn a_plant_with_running_money_from_its_firm_stays_open() {
    let granted = Plant {
        company: Company {
            grant: Some(Grant {
                places: 5,
                money: 900,
            }),
            ..plant(0).company
        },
        ..plant(0)
    };
    let (kept, _, closed) = run(vec![granted, plant(50_000)], &closing());
    assert_eq!((kept.len(), closed.len()), (2, 0));
}

#[test]
fn a_missing_wage_is_an_error() {
    let mut locals: [Local; Region::COUNT] = std::array::from_fn(|_| local(Vec::new()));
    locals[0] = local(vec![plant(0), plant(50_000)]);
    let mut owners: Owners = Default::default();
    owners[0] = vec![None, None];
    let wages: [Vec<u64>; Region::COUNT] = Default::default();
    let rules = closing();
    assert!(close(locals, &owners, &wages, &[&rules; Region::COUNT]).is_err());
}

const fn book(closing: u64) -> FirmReport {
    FirmReport {
        opening: 0,
        plants: 0,
        payouts: 0,
        kept: 0,
        costs: 0,
        returned: 0,
        invested: 0,
        projects: 0,
        entered: 0,
        bought: 0,
        sold: 0,
        recovered: 0,
        excess: 0,
        to_owner: 0,
        closing,
    }
}

#[test]
fn a_closed_plants_cash_goes_to_its_firm_or_leaves_with_its_owner() {
    // Arrange: 1. firmanın ve bağımsız sahibin tesisi batar.
    let mut owners: Owners = Default::default();
    owners[0] = vec![Some(1), None, Some(0)];
    let mut locals: [Local; Region::COUNT] = std::array::from_fn(|_| local(Vec::new()));
    locals[0] = local(vec![plant(700), plant(300), plant(50_000)]);
    let mut wages: [Vec<u64>; Region::COUNT] = Default::default();
    wages[0] = vec![WAGE; 3];
    let rules = closing();
    let (_, _, closed) = close(locals, &owners, &wages, &[&rules; Region::COUNT]).unwrap();
    let firms = [Firm { fund: 100 }, Firm { fund: 200 }];
    let reports = [book(100), book(200)];
    // Act
    let (funds, books) = credit(&firms, &reports, &closed).unwrap();
    // Assert
    assert_eq!(closed.len(), 2);
    assert_eq!((closed[0].firm, closed[0].to_outside), (Some(1), 0));
    assert_eq!((closed[1].firm, closed[1].to_outside), (None, 300));
    assert_eq!(funds, vec![Firm { fund: 100 }, Firm { fund: 900 }]);
    assert_eq!((books[1].recovered, books[1].closing), (700, 900));
    assert_eq!((books[0].recovered, books[0].closing), (0, 100));
    assert!(check((&firms, &funds), &books, &closed, 3).is_ok());
    // Kaybolan, yanlış firmaya ya da kayda geçmeden giden para yakalanır.
    let lost = [Firm { fund: 100 }, Firm { fund: 200 }];
    assert!(check((&firms, &lost), &reports, &closed, 3).is_err());
    let wrong = [Firm { fund: 800 }, Firm { fund: 200 }];
    let wrong_books = [book(800), book(200)];
    assert!(check((&firms, &wrong), &wrong_books, &closed, 3).is_err());
    assert!(check((&firms, &funds), &[book(100), book(900)], &closed, 3).is_err());
    let hidden = [
        Closed {
            to_outside: 0,
            ..closed[1].clone()
        },
        closed[0].clone(),
    ];
    assert!(check((&firms, &funds), &books, &hidden, 3).is_err());
}

#[test]
fn a_closed_plant_of_a_missing_firm_is_an_error() {
    let gone = Closed {
        region: 0,
        plant: 0,
        firm: Some(5),
        state: plant(10),
        to_outside: 0,
    };
    assert!(credit(&[Firm { fund: 0 }], &[book(0)], &[gone]).is_err());
}
