use super::*;
use crate::{Grant, Materials, Project, entry::empty_company, finance::tests::rules as food_rules};

const BOOK: Book = Book {
    stock: 50,
    material: 5,
    place: 100,
};

/// Kasa 1.000, mal 10, ham madde 20, iş yeri 30: değer 1.000 + 500 + 100 + 3.000.
fn plant(profit: i64) -> Plant {
    Plant {
        company: Company {
            cash: 1_000,
            stock: 10,
            capacity: 30,
            expected_demand: 3,
            profits: [profit; PROFIT_MONTHS],
            by_firm: false,
            ..empty_company()
        },
        materials: Materials { stock: 20, cost: 7 },
        points: 11,
        input_bps: 10_000,
        base_input_bps: 10_000,
        was_short: false,
    }
}

fn firm_rules(input_bps: Vec<u32>) -> FirmRules {
    FirmRules {
        shift: None,
        start_fund: 0,
        input_bps,
        purchase: Some(PurchaseRules { price_bps: 10_000 }),
        ..food_rules().firms.unwrap()
    }
}

fn entry_rules() -> EntryRules {
    food_rules().firms.unwrap().entry.unwrap()
}

fn local(plants: Vec<Plant>) -> Local {
    Local {
        plants,
        raw: empty_company(),
        shop: 0,
        price_balance: 0,
        pay_balance: 0,
    }
}

fn site(local: &Local) -> Site<'_> {
    Site {
        local,
        demand: 0,
        wage: 0,
        outside_cost: 1_000,
        place_value: BOOK.place,
        idle: 0,
        sale: None,
    }
}

#[test]
fn the_price_is_the_book_worth_times_the_premium() {
    assert_eq!(worth(&plant(0), &BOOK).unwrap(), 4_600);
    // Yapımdaki iş yerleri de tesisin değerindedir.
    let building = Plant {
        company: Company {
            project: Some(Project {
                places: 5,
                months_left: 2,
            }),
            ..plant(0).company
        },
        ..plant(0)
    };
    assert_eq!(worth(&building, &BOOK).unwrap(), 5_100);
    let local = local(vec![plant(120)]);
    let site = site(&local);
    let firms = firm_rules(vec![10_000]);
    let dear = PurchaseRules { price_bps: 12_500 };
    let offer = offer(
        (0, 2, 0),
        &plant(120),
        (&site, &BOOK),
        (&firms, &entry_rules(), &dear),
    );
    let offer = offer.unwrap().unwrap();
    assert_eq!((offer.worth, offer.price), (4_600, 5_750));
    assert_eq!((offer.firm, offer.region, offer.plant), (0, 2, 0));
}

#[test]
fn the_gain_is_the_average_profit_and_the_efficiency_saving() {
    // Kâr ortalaması 120; birim dış girdi 1.000 → 900, beklenen satış 3: +300.
    assert_eq!(gain(&plant(120), 9_000, 1_000).unwrap(), Some(420));
    assert_eq!(gain(&plant(120), 10_000, 1_000).unwrap(), Some(120));
    // Verimsiz alıcı için tasarruf eksidir; kazanç kalmazsa alınmaz.
    assert_eq!(gain(&plant(120), 11_000, 1_000).unwrap(), None);
    assert_eq!(gain(&plant(0), 10_000, 1_000).unwrap(), None);
    let mut losses = plant(0);
    losses.company.profits[0] = -1_200;
    assert_eq!(gain(&losses, 9_000, 1_000).unwrap(), Some(200));
    // Verim, tesisin kendi bedeline bir kez uygulanır: eski firmanın verimi
    // tesiste kalmışsa aynı verimli alıcı hiçbir şey kazanmaz.
    let kept = Plant {
        input_bps: 9_000,
        ..plant(120)
    };
    assert_eq!(gain(&kept, 9_000, 1_000).unwrap(), Some(120));
}

#[test]
fn a_purchase_pays_back_within_both_limits_or_not_at_all() {
    assert_eq!(months(4_600, 120, 96), Some(39));
    assert_eq!(months(4_600, 120, 38), None);
    assert_eq!(months(4_600, 0, 96), None);
    let local = local(vec![plant(120)]);
    let site = site(&local);
    let firms = firm_rules(vec![10_000]);
    let rules = PurchaseRules { price_bps: 10_000 };
    let at = |entry: EntryRules| {
        offer(
            (0, 0, 0),
            &plant(120),
            (&site, &BOOK),
            (&firms, &entry, &rules),
        )
        .unwrap()
    };
    let offer = at(entry_rules()).unwrap();
    assert_eq!((offer.gain, offer.payback), (120, 39));
    // Kötü durumda kazanç %90'a iner: 4.600 / 108 → 43 ay.
    let tight = |bad| EntryRules {
        payback_months: 39,
        bad_payback_months: bad,
        bad_demand_bps: 9_000,
        ..entry_rules()
    };
    assert!(at(tight(43)).is_some());
    assert!(at(tight(42)).is_none());
    assert!(
        at(EntryRules {
            payback_months: 38,
            ..entry_rules()
        })
        .is_none()
    );
}

/// Bölge 0'da bağımsız iki tesis, bölge 1'de firma 1'in tesisi ve bağımsız bir
/// tesis; diğer bölgeler boş.
fn market() -> ([Local; Region::COUNT], Owners) {
    let mut locals: [Local; Region::COUNT] = std::array::from_fn(|_| local(Vec::new()));
    let mut owners: Owners = std::array::from_fn(|_| Vec::new());
    locals[0] = local(vec![plant(120), plant(240)]);
    owners[0] = vec![None, None];
    locals[1] = local(vec![plant(120), plant(120)]);
    locals[1].plants[0].company.by_firm = true;
    owners[1] = vec![Some(1), None];
    (locals, owners)
}

fn sites(locals: &[Local; Region::COUNT]) -> [Site<'_>; Region::COUNT] {
    std::array::from_fn(|region| site(&locals[region]))
}

const BOOKS: [Book; Region::COUNT] = [BOOK; Region::COUNT];

#[test]
fn only_independent_plants_in_new_regions_are_offered() {
    let (locals, owners) = market();
    let sites = sites(&locals);
    let firms = firm_rules(vec![10_000, 10_000]);
    let (entry, buying) = (entry_rules(), firms.purchase.unwrap());
    let rules = (&firms, &entry, &buying);
    let rich = [Firm { fund: 1_000_000 }, Firm { fund: 1_000_000 }];
    let found = |funds: &[Firm], building: &[Entry], month| {
        let all = offers((funds, building), &owners, (&sites, &BOOKS), rules, month).unwrap();
        (all.iter())
            .map(|p| (p.firm, p.region, p.plant))
            .collect::<Vec<_>>()
    };
    // Firma 1, tesisi olan bölge 1'de almaz; firmanın tesisi hiç satılık değildir.
    assert_eq!(
        found(&rich, &[], 12),
        vec![(0, 0, 0), (0, 0, 1), (0, 1, 1), (1, 0, 0), (1, 0, 1)]
    );
    // Kâr geçmişi dolmadan kimse almaz.
    assert!(found(&rich, &[], 11).is_empty());
    // Kasası fiyata yetmeyen almaz.
    let poor = [Firm { fund: 4_599 }, Firm { fund: 4_600 }];
    assert_eq!(found(&poor, &[], 12), vec![(1, 0, 0), (1, 0, 1)]);
    // Yapımı süren firma almaz.
    let building = crate::entry::tests::entry(0, 5, 40);
    assert_eq!(found(&rich, &[building], 12).len(), 2);
}

#[test]
fn a_plant_with_a_build_or_grant_is_not_for_sale() {
    let project = Some(Project {
        places: 1,
        months_left: 1,
    });
    let grant = Some(Grant {
        places: 1,
        money: 100,
    });
    assert!(is_for_sale(&plant(0), None));
    assert!(!is_for_sale(&plant(0), Some(0)));
    let mut building = plant(0);
    building.company.project = project;
    assert!(!is_for_sale(&building, None));
    let mut granted = plant(0);
    granted.company.grant = grant;
    assert!(!is_for_sale(&granted, None));
}

fn deal(firm: usize, region: usize, at: usize) -> Purchase {
    let (locals, _) = market();
    let gain = u64::try_from(locals[region].plants[at].company.profits[0]).unwrap();
    Purchase {
        firm,
        region,
        plant: at,
        worth: 4_600,
        price: 4_600,
        gain,
        payback: u32::try_from(4_600_u64.div_ceil(gain)).unwrap(),
    }
}

#[test]
fn a_bought_plant_joins_its_buyer_with_the_buyers_efficiency() {
    let (locals, owners) = market();
    let firms = firm_rules(vec![9_000, 10_000]);
    let (after, owned) = apply(locals.clone(), &owners, &[deal(0, 0, 1)], &firms).unwrap();
    assert_eq!(owned[0], vec![None, Some(0)]);
    let plant = &after[0].plants[1];
    assert!(plant.company.by_firm);
    assert_eq!((plant.input_bps, plant.base_input_bps), (9_000, 10_000));
    // Müşterileri, kasası, malı ve geçmişi aynı kalır.
    assert_eq!(plant.company.cash, locals[0].plants[1].company.cash);
    assert_eq!(plant.points, locals[0].plants[1].points);
    assert_eq!(plant.company.profits, locals[0].plants[1].company.profits);
    assert_eq!(after[0].plants[0], locals[0].plants[0]);
    assert_eq!(after[1..], locals[1..]);
    let stray = Purchase {
        plant: 2,
        ..deal(0, 0, 1)
    };
    assert!(apply(locals, &owners, &[stray], &firms).is_err());
}

/// Bölge 0'daki ikinci tesisin (kâr 240) doğru satın alınması.
fn good() -> Purchase {
    Purchase {
        gain: 240,
        payback: 20,
        ..deal(0, 0, 1)
    }
}

/// Satın almalar uygulandıktan sonraki dünya.
type After = ([Local; Region::COUNT], Owners);

fn applied(bought: &[Purchase]) -> After {
    let (locals, owners) = market();
    apply(locals, &owners, bought, &firm_rules(vec![10_000; 3])).unwrap()
}

/// Kasalar, yapımı süren ve bu ay başlayan girişler, satın almalar ve sonrası.
fn is_checked(
    funds: &[Firm],
    (building, started): (&[Entry], &[Entry]),
    bought: &[Purchase],
    after: &After,
) -> bool {
    let (locals, owners) = market();
    let sites = sites(&locals);
    let firms = firm_rules(vec![10_000; 3]);
    let (entry, buying) = (entry_rules(), firms.purchase.unwrap());
    let before = Sides {
        locals: &locals,
        owners: &owners,
    };
    let after = Sides {
        locals: &after.0,
        owners: &after.1,
    };
    check(
        (before, after),
        (funds, building, started),
        bought,
        (&sites, &BOOKS),
        ((&firms, &entry, &buying), 12),
    )
    .is_ok()
}

fn rich() -> Vec<Firm> {
    vec![Firm { fund: 10_000 }; 3]
}

#[test]
fn the_check_rebuilds_the_price_and_the_payback() {
    let ok = |bought: &[Purchase]| is_checked(&rich(), (&[], &[]), bought, &applied(bought));
    assert!(ok(&[good()]));
    assert!(ok(&[]));
    for wrong in [
        Purchase {
            price: 4_599,
            ..good()
        },
        Purchase {
            worth: 4_601,
            ..good()
        },
        Purchase {
            gain: 241,
            ..good()
        },
        Purchase {
            payback: 19,
            ..good()
        },
    ] {
        assert!(!ok(&[wrong]));
    }
    // Kasası fiyata yetmeyen alamaz.
    let poor = [Firm { fund: 4_599 }, Firm { fund: 0 }, Firm { fund: 0 }];
    assert!(!is_checked(
        &poor,
        (&[], &[]),
        &[good()],
        &applied(&[good()])
    ));
}

#[test]
fn the_check_finds_a_second_plant_a_firm_plant_or_a_busy_firm() {
    let ok = |bought: &[Purchase], moves: (&[Entry], &[Entry])| {
        is_checked(&rich(), moves, bought, &applied(bought))
    };
    // Firmanın tesisi olan bölgede ya da firmanın tesisini alamaz.
    assert!(!ok(&[deal(1, 1, 1)], (&[], &[])));
    assert!(!ok(&[deal(2, 1, 0)], (&[], &[])));
    // Yapımı süren ya da bu ay giren firma almaz; bölgede ayda tek iş olur.
    let elsewhere = crate::entry::tests::entry(0, 5, 40);
    let rival = crate::entry::tests::entry(2, 0, 40);
    assert!(!ok(&[good()], (std::slice::from_ref(&elsewhere), &[])));
    assert!(!ok(&[good()], (&[], std::slice::from_ref(&elsewhere))));
    assert!(!ok(&[good()], (&[], std::slice::from_ref(&rival))));
    // Aynı firma ya da aynı bölge iki kez.
    assert!(!ok(&[good(), deal(0, 1, 1)], (&[], &[])));
    assert!(!ok(&[good(), deal(2, 0, 0)], (&[], &[])));
    // Ayrı firmalar ayrı bölgelerde aynı ay alabilir.
    assert!(ok(&[good(), deal(2, 1, 1)], (&[], &[])));
}

#[test]
fn the_check_finds_a_wrong_hand_over() {
    let ok = |after: &After| is_checked(&rich(), (&[], &[]), &[good()], after);
    let right = applied(&[good()]);
    assert!(ok(&right));
    // Alıcının verimi uygulanmadı, sahibi yazılmadı ya da başka bir şey değişti.
    let mut slack = right.clone();
    slack.0[0].plants[1].input_bps = 9_999;
    assert!(!ok(&slack));
    let mut ownerless = right.clone();
    ownerless.1[0][1] = None;
    assert!(!ok(&ownerless));
    let mut touched = right.clone();
    touched.0[0].plants[1].company.cash += 1;
    assert!(!ok(&touched));
    let mut other = right;
    other.0[0].plants[0].company.by_firm = true;
    assert!(!ok(&other));
    // Hiç devredilmedi.
    assert!(!ok(&market()));
}
