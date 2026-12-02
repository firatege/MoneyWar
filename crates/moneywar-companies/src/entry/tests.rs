use super::*;
use crate::finance::tests::rules;

/// Satın almadan önce gönderilen verimler (eski başlangıcın 7 firması); giriş
/// testleri bu verimlerle ölçüldü.
fn old_firms(food: &FoodRules) -> FirmRules {
    FirmRules {
        input_bps: vec![9_100, 9_400, 9_700, 10_000, 10_300, 10_600, 10_900],
        ..food.firms.clone().unwrap()
    }
}

pub(crate) fn entry(firm: usize, region: usize, payback: u32) -> Entry {
    Entry {
        firm,
        region,
        months_left: 2,
        paid: 1_000,
        place: 700,
        goods: 300,
        reused: 0,
        to_seller: 0,
        seller: None,
        full_paid: 1_000,
        payback,
        plant: Plant {
            company: Company {
                capacity: 10,
                price: 1_000,
                ..empty_company()
            },
            materials: Materials { stock: 0, cost: 0 },
            points: 0,
            input_bps: 10_000,
            base_input_bps: 10_000,
            was_short: false,
        },
    }
}

fn rival(price: u64) -> Stand {
    Stand {
        points: shop::ALL_POINTS,
        price,
        stock: 1,
        was_short: false,
        capacity: 100,
    }
}

const fn newcomer(price: u64) -> Stand {
    Stand {
        points: 0,
        price,
        stock: 1,
        was_short: false,
        capacity: 50,
    }
}

#[test]
fn a_build_opens_after_its_last_month() {
    let building = [
        entry(0, 1, 50),
        Entry {
            months_left: 1,
            ..entry(1, 2, 50)
        },
    ];
    let (waiting, ready) = advance(&building);
    assert_eq!(waiting.len(), 1);
    assert_eq!((waiting[0].firm, waiting[0].months_left), (0, 1));
    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].firm, 1);
    let (waiting, ready) = advance(&waiting);
    assert!(waiting.is_empty());
    assert_eq!(ready[0].firm, 0);
}

#[test]
fn the_shortest_payback_wins_and_only_a_neighbor_breaks_a_tie() {
    let (a, b, c) = (entry(0, 3, 40), entry(1, 3, 40), entry(2, 3, 60));
    let nobody = |_: &Entry| false;
    assert_eq!(best(&[], nobody), Ok(None));
    assert_eq!(best(&[&a, &c], nobody).unwrap().unwrap().firm, 0);
    assert_eq!(best(&[&c, &a], nobody).unwrap().unwrap().firm, 0);
    // Eşitlikte sıra karar vermez.
    assert_eq!(best(&[&a, &b, &c], nobody), Err(()));
    assert_eq!(best(&[&b, &a, &c], nobody), Err(()));
    let near_b = |e: &Entry| e.firm == 1;
    assert_eq!(best(&[&a, &b, &c], near_b).unwrap().unwrap().firm, 1);
    assert_eq!(best(&[&a, &b], |_| true), Err(()));
    // Komşuluk da eşitse en az parayla giren seçilir.
    let cheap = Entry {
        paid: 900,
        full_paid: 900,
        ..entry(5, 3, 40)
    };
    assert_eq!(best(&[&a, &cheap, &b], nobody).unwrap().unwrap().firm, 5);
    assert_eq!(best(&[&a, &cheap, &b], near_b).unwrap().unwrap().firm, 1);
    // Komşuluk, daha uzun geri ödemeyi öne geçirmez.
    assert_eq!(best(&[&a, &c], |e| e.firm == 2).unwrap().unwrap().firm, 0);
}

#[test]
fn a_cheaper_newcomer_pays_back_sooner() {
    let rules = rules();
    let run = |price: u64, start: Option<u64>| {
        let stands = [rival(1_200), newcomer(price)];
        let newcomer = Newcomer {
            output: 2_000,
            margin: 100,
            start,
            fixed: 0,
        };
        forecast(&stands, 10_000, newcomer, 3_000_000, (120, &rules)).unwrap()
    };
    let (cheap, same) = (run(1_100, None), run(1_200, None));
    assert!(cheap.payback.unwrap() < same.payback.unwrap());
    assert!(cheap.first_year > same.first_year && cheap.first_year <= 2_000);
    // Küçük açılan tesisin malı tükenir, müşteri kaybeder ve daha geç öder.
    let small = run(1_100, Some(100));
    assert!(
        small
            .payback
            .is_none_or(|months| months > cheap.payback.unwrap())
    );
    // Kazancı olmayan tesis hiç ödemez.
    let stands = [rival(1_200), newcomer(1_100)];
    let free = Newcomer {
        output: 2_000,
        margin: 0,
        start: None,
        fixed: 0,
    };
    let none = forecast(&stands, 10_000, free, 1, (120, &rules)).unwrap();
    assert_eq!(none.payback, None);
}

#[test]
fn a_firm_near_the_region_is_found_through_either_side() {
    let mut owners: Owners = std::array::from_fn(|_| Vec::new());
    owners[Region::Ege.index()] = vec![Some(4), None];
    let pairs = [
        (Region::Ege, Region::Marmara),
        (Region::Akdeniz, Region::Ege),
    ];
    assert!(is_near(4, Region::Marmara.index(), &owners, &pairs));
    assert!(is_near(4, Region::Akdeniz.index(), &owners, &pairs));
    assert!(!is_near(4, Region::Karadeniz.index(), &owners, &pairs));
    assert!(!is_near(3, Region::Marmara.index(), &owners, &pairs));
}

fn local() -> Local {
    Local {
        plants: Vec::new(),
        raw: empty_company(),
        shop: 0,
        price_balance: 0,
        pay_balance: 0,
    }
}

#[test]
fn opened_plants_join_their_own_region_and_owner_list() {
    let old = Plant {
        points: 7,
        ..entry(0, 0, 1).plant
    };
    let locals: [Local; Region::COUNT] = std::array::from_fn(|_| Local {
        plants: vec![old.clone(), old.clone()],
        ..local()
    });
    let owners: Owners = std::array::from_fn(|region| vec![Some(region), None]);
    let ready = [entry(6, 5, 40), entry(4, 2, 40)];
    let (opened, owned) = open(locals.clone(), &owners, &ready).unwrap();
    for region in 0..Region::COUNT {
        let new: Vec<&Entry> = ready.iter().filter(|e| e.region == region).collect();
        assert_eq!(opened[region].plants.len(), 2 + new.len());
        assert_eq!(opened[region].plants.len(), owned[region].len());
        assert_eq!(opened[region].plants[..2], locals[region].plants[..]);
        assert_eq!(owned[region][..2], owners[region][..]);
        for (at, entry) in new.iter().enumerate() {
            assert_eq!(opened[region].plants[2 + at], entry.plant);
            assert_eq!(owned[region][2 + at], Some(entry.firm));
        }
    }
    assert_eq!(opened[5].plants.len(), 3);
    assert_eq!(opened[2].plants.len(), 3);
}

const fn report(closing: u64, entered: u64) -> FirmReport {
    FirmReport {
        opening: 0,
        plants: 0,
        payouts: 0,
        kept: 0,
        costs: 0,
        returned: 0,
        invested: 0,
        projects: 0,
        entered,
        bought: 0,
        sold: 0,
        recovered: 0,
        excess: 0,
        to_owner: 0,
        closing,
    }
}

#[test]
fn the_check_catches_lost_money_and_double_entries() {
    let owners: Owners = std::array::from_fn(|_| vec![Some(6)]);
    let before = [Firm { fund: 5_000 }, Firm { fund: 5_000 }];
    let paid = [Firm { fund: 4_000 }, Firm { fund: 5_000 }];
    let local = local();
    let sites: [Site; Region::COUNT] = std::array::from_fn(|_| Site {
        local: &local,
        demand: 0,
        wage: 0,
        outside_cost: 0,
        place_value: 70,
        idle: 0,
        sale: None,
    });
    let rules = rules().firms.unwrap().entry.unwrap();
    let fresh = |firm, region| Entry {
        months_left: rules.build_months,
        ..entry(firm, region, 40)
    };
    let ok = |after: &[Firm], building: &[Entry], started: &[Entry], owners: &Owners| {
        let reports: Vec<FirmReport> = (after.iter().enumerate())
            .map(|(firm, state)| {
                let entered = started.iter().filter(|e| e.firm == firm).map(|e| e.paid);
                report(state.fund, entered.sum())
            })
            .collect();
        let chosen = (building, started, &[][..]);
        check(
            (&before, after),
            (&reports, 0),
            owners,
            chosen,
            (&sites, &rules),
            7,
        )
        .is_ok()
    };
    let started = [fresh(0, 3)];
    assert!(ok(&paid, &[], &started, &owners));
    assert!(ok(&before, &[], &[], &owners));
    // Para kasadan çıkmadı ya da fazla çıktı.
    assert!(!ok(&before, &[], &started, &owners));
    let more = [Firm { fund: 3_999 }, Firm { fund: 5_000 }];
    assert!(!ok(&more, &[], &started, &owners));
    // Yapımı süren firma yeniden giremez.
    assert!(!ok(&paid, &[fresh(0, 5)], &started, &owners));
    // Aynı bölgeye bir ayda iki giriş olmaz.
    let both = [Firm { fund: 4_000 }, Firm { fund: 4_000 }];
    assert!(!ok(&both, &[], &[fresh(0, 3), fresh(1, 3)], &owners));
    // Firma zaten olduğu bölgeye giremez.
    let mine: Owners = std::array::from_fn(|_| vec![Some(0)]);
    assert!(!ok(&paid, &[], &started, &mine));
    // Ödenen, parçalarının toplamıdır; iş yeri bedeli kapasiteden gelir; yapım
    // tam süreyle başlar; firma vardır.
    let wrong = [
        Entry {
            goods: 299,
            ..fresh(0, 3)
        },
        Entry {
            place: 699,
            goods: 301,
            ..fresh(0, 3)
        },
        Entry {
            months_left: rules.build_months - 1,
            ..fresh(0, 3)
        },
        fresh(9, 3),
    ];
    for entry in wrong {
        assert!(!ok(&paid, &[], &[entry], &owners));
    }
    // Rapor kasayla aynı olmalı.
    let reports = [report(4_000, 999), report(5_000, 0)];
    let chosen: (&[Entry], &[Entry], &[Purchase]) = (&[], &started, &[]);
    assert!(
        check(
            (&before, &paid),
            (&reports, 0),
            &owners,
            chosen,
            (&sites, &rules),
            7
        )
        .is_err()
    );
}

#[test]
fn the_build_months_count_in_the_payback() {
    assert_eq!(with_build(Some(90), 6, 96), Some(96));
    assert_eq!(with_build(Some(91), 6, 96), None);
    assert_eq!(with_build(None, 6, 96), None);
    assert_eq!(with_build(Some(u32::MAX), 6, u32::MAX), None);
}

fn pool(capacity: u64, seller: Option<usize>) -> Vacancy {
    Vacancy {
        region: 3,
        capacity,
        seller,
        months_left: 5,
    }
}

fn site_with(local: &Local, place_value: u64, sale: Option<Vacancy>) -> Site<'_> {
    Site {
        local,
        demand: 20_000,
        wage: 5_600,
        outside_cost: 1_000,
        place_value,
        idle: 1_000_000,
        sale,
    }
}

#[test]
fn reused_places_come_from_the_pool_at_scrap_price() {
    // Arrange
    let local = local();
    let rules = rules().firms.unwrap().entry.unwrap();
    let site = site_with(&local, 100, Some(pool(30, Some(2))));
    // Act
    let small = places(0, 20, &site, &rules).unwrap();
    let large = places(0, 50, &site, &rules).unwrap();
    // Assert: tesisin boyunu ve havuzu aşmaz; devralınan hurda fiyatına.
    let scrap = 100 * u64::from(rules.scrap_bps) / 10_000;
    assert_eq!((small.reused, small.to_seller), (20, 20 * scrap));
    assert_eq!((large.reused, large.to_seller), (30, 30 * scrap));
    assert_eq!(large.cost, 30 * scrap + 20 * 100);
    assert_eq!(
        (large.seller, large.months),
        (Some(2), rules.handover_months)
    );
}

#[test]
fn a_firm_never_buys_its_own_places_and_builds_without_a_pool() {
    // Arrange
    let local = local();
    let rules = rules().firms.unwrap().entry.unwrap();
    let own = site_with(&local, 100, Some(pool(30, Some(4))));
    let none = site_with(&local, 100, None);
    // Act
    let deals = [
        places(4, 50, &own, &rules).unwrap(),
        places(1, 50, &none, &rules).unwrap(),
    ];
    // Assert
    for deal in deals {
        assert_eq!((deal.reused, deal.to_seller, deal.seller), (0, 0, None));
        assert_eq!((deal.cost, deal.months), (50 * 100, rules.build_months));
    }
}

/// İki rakip tesisli bölgede, verilen iş yeri bedeli ve satılık yerle teklif.
fn offer_at(local: &Local, place_value: u64, sale: Option<Vacancy>) -> Option<Entry> {
    let food = rules();
    let firms = old_firms(&food);
    let entry = firms.entry.unwrap();
    let foods = [&food; Region::COUNT];
    let site = site_with(local, place_value, sale);
    offer((0, 3), &site, &[], (&foods, &firms, &entry)).unwrap()
}

fn rivals() -> Local {
    let rival = Plant {
        company: Company {
            capacity: 200,
            jobs: 170,
            price: 2_200,
            expected_fill_bps: 9_000,
            ..empty_company()
        },
        points: shop::ALL_POINTS / 2,
        ..entry(1, 3, 1).plant
    };
    Local {
        plants: vec![rival.clone(), rival],
        raw: Company {
            price: 900,
            ..empty_company()
        },
        ..local()
    }
}

#[test]
fn a_sale_never_makes_an_entry_acceptable_nor_changes_its_payback() {
    // Arrange: iş yeri bedeli, girişin kabul sınırını iki yandan geçecek kadar
    // küçükten büyüğe taranır.
    let local = rivals();
    let values: Vec<u64> = std::iter::successors(Some(1_000_u64), |v| Some(v + v / 10))
        .take_while(|v| *v < 100_000_000)
        .collect();
    let (mut accepted, mut rejected) = (0, 0);
    for value in values {
        // Act
        let full = offer_at(&local, value, None);
        let cheap = offer_at(&local, value, Some(pool(1_000, Some(2))));
        // Assert
        assert_eq!(full.is_some(), cheap.is_some(), "iş yeri bedeli {value}");
        let (Some(full), Some(cheap)) = (full, cheap) else {
            rejected += 1;
            continue;
        };
        accepted += 1;
        assert_eq!(cheap.payback, full.payback);
        assert_eq!(cheap.full_paid, full.paid);
        assert_eq!(cheap.full_paid, full.full_paid);
        assert_eq!(cheap.reused, cheap.plant.company.capacity);
        assert!(cheap.paid < full.paid);
        assert_eq!(cheap.months_left, 1);
        assert_eq!(full.months_left, 6);
    }
    assert!(accepted > 0 && rejected > 0, "{accepted} / {rejected}");
}

#[test]
fn a_cheaper_sale_does_not_pick_the_winner() {
    // Arrange: aynı geri ödeme, ikisi de komşu değil; biri satılık yerle ucuz.
    let a = entry(0, 3, 40);
    let b = Entry {
        paid: 600,
        reused: 10,
        ..entry(1, 3, 40)
    };
    // Act
    let chosen = best(&[&a, &b], |_| false);
    // Assert: tam bedeller eşit olduğundan eşitlik bozulamaz.
    assert_eq!(chosen, Err(()));
}

#[test]
fn a_fair_sale_stays_within_the_pool_and_pays_the_seller() {
    // Arrange
    let local = local();
    let rules = rules().firms.unwrap().entry.unwrap();
    let site = site_with(&local, 100, Some(pool(30, Some(2))));
    let scrap = 100 * u64::from(rules.scrap_bps) / 10_000;
    let bought = |firm, reused: u64| Entry {
        reused,
        to_seller: reused * scrap,
        seller: Some(2),
        months_left: rules.handover_months,
        ..entry(firm, 3, 40)
    };
    // Act & Assert
    assert!(is_fair_sale(&bought(0, 10), &site, &rules));
    assert!(
        !is_fair_sale(&bought(0, 31), &site, &rules),
        "havuzdan fazla"
    );
    assert!(
        !is_fair_sale(&bought(0, 11), &site, &rules),
        "tesisten büyük"
    );
    assert!(!is_fair_sale(&bought(2, 10), &site, &rules), "kendi yeri");
    let wrong = [
        Entry {
            to_seller: 10 * scrap - 1,
            ..bought(0, 10)
        },
        Entry {
            seller: Some(5),
            ..bought(0, 10)
        },
        Entry {
            seller: None,
            ..bought(0, 10)
        },
        Entry {
            months_left: rules.build_months,
            ..bought(0, 10)
        },
        Entry {
            region: 4,
            ..bought(0, 10)
        },
    ];
    for entry in wrong {
        assert!(!is_fair_sale(&entry, &site, &rules), "{entry:?}");
    }
    let none = site_with(&local, 100, None);
    assert!(!is_fair_sale(&bought(0, 10), &none, &rules), "havuz yok");
    let plain = Entry {
        months_left: rules.build_months,
        ..entry(0, 3, 40)
    };
    assert!(is_fair_sale(&plain, &none, &rules));
    assert!(is_fair_sale(&plain, &site, &rules));
}

#[test]
fn the_check_follows_sale_money_to_its_seller() {
    // Arrange: 0. firma, 1. firmanın ya da bağımsız sahibin 10 yerini devralır.
    let owners: Owners = std::array::from_fn(|_| vec![Some(6)]);
    let local = local();
    let rules = rules().firms.unwrap().entry.unwrap();
    let scrap = 70 * u64::from(rules.scrap_bps) / 10_000;
    let bought = |seller| Entry {
        reused: 10,
        to_seller: 10 * scrap,
        seller,
        place: 10 * scrap,
        paid: 10 * scrap + 300,
        months_left: rules.handover_months,
        ..entry(0, 3, 40)
    };
    let before = [Firm { fund: 5_000 }, Firm { fund: 5_000 }];
    let run = |seller: Option<usize>, after: [u64; 2], to_outside: u64| {
        let sites: [Site; Region::COUNT] = std::array::from_fn(|_| Site {
            sale: Some(Vacancy {
                seller,
                ..pool(30, None)
            }),
            ..site_with(&local, 70, None)
        });
        let entry = bought(seller);
        let after = after.map(|fund| Firm { fund });
        let reports: Vec<FirmReport> = (after.iter().enumerate())
            .map(|(firm, state)| FirmReport {
                sold: if seller == Some(firm) {
                    entry.to_seller
                } else {
                    0
                },
                ..report(state.fund, if firm == 0 { entry.paid } else { 0 })
            })
            .collect();
        let started = [entry];
        let chosen: (&[Entry], &[Entry], &[Purchase]) = (&[], &started, &[]);
        check(
            (&before, &after),
            (&reports, to_outside),
            &owners,
            chosen,
            (&sites, &rules),
            7,
        )
        .is_ok()
    };
    let paid = 10 * scrap + 300;
    // Act & Assert
    assert!(run(Some(1), [5_000 - paid, 5_000 + 10 * scrap], 0));
    assert!(run(None, [5_000 - paid, 5_000], 10 * scrap));
    // Para yanlış firmaya ya da hiçbir yere gitmedi.
    assert!(!run(Some(1), [5_000 - paid + 10 * scrap, 5_000], 0));
    assert!(!run(Some(1), [5_000 - paid, 5_000], 0));
    assert!(!run(None, [5_000 - paid, 5_000], 0));
    assert!(!run(None, [5_000 - paid, 5_000 + 10 * scrap], 0));
}

#[test]
fn a_chosen_entry_pays_the_seller_firm_for_reused_places() {
    // Arrange: yalnız 3. bölgede tesis var; yerleri 2. firmanın kapanan tesisinin.
    let food = rules();
    let firm_rules = old_firms(&food);
    let entry_rules = firm_rules.entry.unwrap();
    let foods = [&food; Region::COUNT];
    let (busy, empty) = (rivals(), local());
    let sites: [Site; Region::COUNT] = std::array::from_fn(|region| match region {
        3 => site_with(&busy, 1_000, Some(pool(1_000, Some(2)))),
        _ => site_with(&empty, 1_000, None),
    });
    let mut owners: Owners = std::array::from_fn(|_| Vec::new());
    owners[3] = vec![None, None];
    let firms = vec![Firm { fund: u64::MAX / 4 }; 3];
    let reports = vec![report(u64::MAX / 4, 0); 3];
    let rules = (&foods, &firm_rules, &entry_rules);
    // Act
    let decided = decide((&firms, &reports), &owners, (&[], &[]), &sites, rules, &[]).unwrap();
    // Assert
    let [chosen] = decided.started.as_slice() else {
        panic!("tek giriş beklenirdi: {:?}", decided.started);
    };
    assert_ne!(chosen.firm, 2);
    assert_eq!(chosen.seller, Some(2));
    assert!(chosen.reused > 0 && chosen.to_seller > 0);
    let funds: Vec<u64> = decided.firms.iter().map(|f| f.fund).collect();
    let start = u64::MAX / 4;
    let expected: Vec<u64> = (0..3)
        .map(|firm| match firm {
            2 => start + chosen.to_seller,
            f if f == chosen.firm => start - chosen.paid,
            _ => start,
        })
        .collect();
    assert_eq!(funds, expected);
    assert_eq!(decided.reports[2].sold, chosen.to_seller);
    assert_eq!(decided.to_outside, 0);
    let chosen = (&[][..], decided.started.as_slice(), &[][..]);
    let pair = (firms.as_slice(), decided.firms.as_slice());
    let books = (decided.reports.as_slice(), decided.to_outside);
    assert!(check(pair, books, &owners, chosen, (&sites, &entry_rules), 1).is_ok());
}

fn purchase(firm: usize, region: usize, payback: u32, price: u64) -> Purchase {
    Purchase {
        firm,
        region,
        plant: 0,
        worth: price,
        price,
        gain: price.div_ceil(u64::from(payback)),
        payback,
    }
}

#[test]
fn a_purchase_and_an_entry_compete_by_payback_then_neighbor_then_money() {
    let nobody = |_: &Move| false;
    let enter = Move::Enter(Box::new(entry(0, 3, 40)));
    let buy = Move::Buy(purchase(0, 2, 39, 5_000));
    assert_eq!(best(&[&enter, &buy], nobody), Ok(Some(&buy)));
    let slow = Move::Buy(purchase(0, 2, 41, 500));
    assert_eq!(best(&[&slow, &enter], nobody), Ok(Some(&enter)));
    // Eşit geri ödemede komşu, sonra az para; yine eşitse kimse.
    let even = Move::Buy(purchase(0, 2, 40, 5_000));
    let near = |m: &Move| m.region() == 2;
    assert_eq!(best(&[&enter, &even], near), Ok(Some(&even)));
    assert_eq!(best(&[&enter, &even], nobody), Ok(Some(&enter)));
    let same = Move::Buy(purchase(0, 2, 40, 1_000));
    assert_eq!(best(&[&enter, &same], nobody), Err(()));
}

#[test]
fn the_best_buyer_takes_the_plant_and_pays_only_from_its_fund() {
    let food = rules();
    let firm_rules = old_firms(&food);
    let entry_rules = firm_rules.entry.unwrap();
    let foods = [&food; Region::COUNT];
    let empty = local();
    let sites: [Site; Region::COUNT] = std::array::from_fn(|_| site_with(&empty, 1_000, None));
    let owners: Owners = std::array::from_fn(|_| Vec::new());
    let firms = vec![Firm { fund: 10_000 }; 4];
    let reports = vec![report(10_000, 0); 4];
    let rules = (&foods, &firm_rules, &entry_rules);
    let offers = [
        purchase(0, 1, 30, 4_000),
        purchase(1, 1, 20, 6_000),
        purchase(2, 4, 50, 3_000),
        purchase(3, 4, 50, 3_000),
    ];
    let decided = decide(
        (&firms, &reports),
        &owners,
        (&[], &offers),
        &sites,
        rules,
        &[],
    )
    .unwrap();
    // Bölge 1'i kısa geri ödemeli firma 1 alır; bölge 4'te eşitlik: kimse almaz.
    assert_eq!(decided.bought, vec![offers[1].clone()]);
    assert!(decided.started.is_empty());
    assert_eq!(decided.ties, 1);
    let funds: Vec<u64> = decided.firms.iter().map(|f| f.fund).collect();
    assert_eq!(funds, vec![10_000, 4_000, 10_000, 10_000]);
    assert_eq!(decided.reports[1].bought, 6_000);
    assert_eq!(decided.reports[1].closing, 4_000);
    // Motorun kontrolü: para alıcının kasasından tam fiyatla çıkmalı.
    let pair = (firms.as_slice(), decided.firms.as_slice());
    let books = (decided.reports.as_slice(), 0);
    let chosen = (&[][..], &[][..], decided.bought.as_slice());
    assert!(check(pair, books, &owners, chosen, (&sites, &entry_rules), 13).is_ok());
    let unpaid = (firms.as_slice(), firms.as_slice());
    let free: Vec<FirmReport> = (decided.reports.iter())
        .map(|r| FirmReport {
            bought: 0,
            closing: 10_000,
            ..r.clone()
        })
        .collect();
    let books = (free.as_slice(), 0);
    assert!(check(unpaid, books, &owners, chosen, (&sites, &entry_rules), 13).is_err());
    // Bağımsız sahibe giden para hiçbir firmaya girmez.
    let elsewhere: Vec<Firm> = (decided.firms.iter().enumerate())
        .map(|(id, f)| Firm {
            fund: if id == 0 { f.fund + 6_000 } else { f.fund },
        })
        .collect();
    let books = (decided.reports.as_slice(), 0);
    let pair = (firms.as_slice(), elsewhere.as_slice());
    assert!(check(pair, books, &owners, chosen, (&sites, &entry_rules), 13).is_err());
}
