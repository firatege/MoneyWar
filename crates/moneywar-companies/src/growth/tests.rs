use super::*;
use crate::stake::Shortfall;
use crate::{
    Company, Materials, Project,
    company::{Local, PROFIT_MONTHS},
    finance::tests::{ready, rules as food_rules},
};

/// 40 seviyeli tesis (seviye 1 iş yeri); aylık kârı `profit`; 2 iş yeri istiyor.
fn plant(profit: i64) -> Plant {
    Plant {
        kind: Kind::FOOD,
        company: Company {
            capacity: 40,
            expected_demand: 1_000,
            profits: [profit; PROFIT_MONTHS],
            wanted: Some(2),
            ..ready()
        },
        materials: vec![Materials { stock: 0, cost: 0 }],
        input_bps: 10_000,
        base_input_bps: 10_000,
    }
}

fn firm_rules() -> FirmRules {
    FirmRules {
        input_bps: vec![9_000, 10_000],
        ..food_rules().firms.unwrap()
    }
}

fn deal_rules() -> DealRules {
    food_rules().firms.unwrap().deals.unwrap()
}

/// Büyümek istemeyen ham madde tesisi: hiçbir teklif almaz.
fn quiet(plant: &Plant) -> Plant {
    Plant {
        company: Company {
            wanted: None,
            ..plant.company.clone()
        },
        ..plant.clone()
    }
}

fn local(plant: Plant) -> Local {
    let raw = Plant {
        kind: Kind::RAW,
        ..quiet(&plant)
    };
    Local {
        facilities: vec![plant, raw],
        pay_balance: 0,
    }
}

/// Dış girdinin normal birim bedeli gıdada 400, ham maddede 200.
fn site(local: &Local) -> Site<'_> {
    Site {
        local,
        outside_costs: vec![400, 200],
        place_value: 100,
        shortfalls: vec![Shortfall::default(); 2],
    }
}

fn offer_for(firm: usize, plant: Plant, held: &Holdings) -> Option<Build> {
    let (rules, deals) = (firm_rules(), deal_rules());
    let local = local(plant);
    let pair = (&local.facilities[0], held);
    offer(
        (firm, 1, 0, Kind::FOOD),
        pair,
        &site(&local),
        (&rules, &deals, 6),
    )
    .unwrap()
}

fn free() -> Holdings {
    Holdings::independent(40).unwrap()
}

/// Bedel iş yeri × o ayın değeri; kazanç sulanmadan sonraki pay; geri ödemeye
/// yapım ayları eklenir.
#[test]
fn a_build_costs_the_places_and_pays_back_after_the_build() {
    let deal = offer_for(1, plant(120_000), &free()).unwrap();
    assert_eq!((deal.levels, deal.places, deal.cost), (2, 2, 200));
    // ⌊120.000 × 2 / 42⌋ = 5.714; ⌈200 / 5.714⌉ = 1, yapım 6 ay.
    assert_eq!((deal.gain, deal.payback), (5_714, 7));
    // Kazanç 2: ⌈200/2⌉ + 6 = 106 > 96.
    assert_eq!(offer_for(1, plant(42), &free()), None);
    // Kazanç 3: 67 + 6 = 73; kötü durumda 2: 106 ≤ 120.
    assert_eq!(
        offer_for(1, plant(63), &free()).map(|d| d.payback),
        Some(73)
    );
}

/// Talebi karşılanmayan küçük tesis (2 seviye, ayda 4 kâr): yeni 2 seviye
/// karşılanmayan talebi satacağı için eskiler kadar kazanır (Victoria 3). Kazanç
/// ⌊(4 + 4) × 2 / 4⌋ = 4, geri ödeme 50 + 6 = 56 ≤ 96. Karşılanmayan talep
/// yokken bugünkü gibi ⌊4 × 2 / 4⌋ = 2: 100 + 6 > 96, teklif yok (s13; s12'de
/// yeniden kurulan kuyu böyle hiç büyümüyordu).
#[test]
fn unmet_demand_makes_a_small_plant_worth_growing() {
    let held = Holdings::independent(2).unwrap();
    let with = |shortfall| {
        let (rules, deals) = (firm_rules(), deal_rules());
        let local = local(plant(4));
        let site = Site {
            shortfalls: vec![shortfall, Shortfall::default()],
            ..site(&local)
        };
        let pair = (&local.facilities[0], &held);
        offer((1, 1, 0, Kind::FOOD), pair, &site, (&rules, &deals, 6)).unwrap()
    };
    assert_eq!(with(Shortfall::default()), None);
    let short = Shortfall {
        units: 1_000,
        output: 10,
        ..Shortfall::default()
    };
    let deal = with(short).unwrap();
    assert_eq!((deal.gain, deal.payback), (4, 56));
}

/// Tesis büyümek istemiyorsa ya da yapımı sürüyorsa teklif yok.
#[test]
fn only_a_plant_that_wants_to_grow_is_offered() {
    let quiet = Plant {
        company: Company {
            wanted: None,
            ..plant(120_000).company
        },
        ..plant(120_000)
    };
    assert_eq!(offer_for(1, quiet, &free()), None);
    let building = Plant {
        company: Company {
            project: Some(Project {
                places: 2,
                months_left: 2,
                firm: None,
                public: false,
            }),
            ..plant(120_000).company
        },
        ..plant(120_000)
    };
    assert_eq!(offer_for(1, building, &free()), None);
    // Durmuş tesis (işçisi ve işi yok) kurdurma hedefi değildir.
    let stopped = Plant {
        company: Company {
            staff: 0,
            jobs: 0,
            ..plant(120_000).company
        },
        ..plant(120_000)
    };
    assert_eq!(offer_for(1, stopped, &free()), None);
}

fn market() -> ([Local; Region::COUNT], Owners) {
    let locals = std::array::from_fn(|_| local(plant(120_000)));
    (locals, std::array::from_fn(|_| vec![free(), free()]))
}

fn deal(firm: usize, region: usize) -> Build {
    let build = offer_for(firm, plant(120_000), &free()).unwrap();
    Build { region, ..build }
}

/// Seçilen kurdurmanın parası tesise o firmanın yapım parası olarak geçer.
#[test]
fn a_chosen_build_becomes_the_firms_grant() {
    let (_, owners) = market();
    let given = grants(&owners, &[deal(1, 4)]);
    let grant = Grant {
        places: 2,
        money: 200,
        firm: 1,
    };
    assert_eq!(given[4], vec![Some(grant), None]);
    assert!(
        (0..Region::COUNT)
            .filter(|r| *r != 4)
            .all(|r| given[r] == vec![None, None])
    );
}

fn checked(builds: &[Build], given: &Grants, funds: &[u64]) -> bool {
    checked_in(&market().0, builds, given, funds)
}

fn checked_in(
    locals: &[Local; Region::COUNT],
    builds: &[Build],
    given: &Grants,
    funds: &[u64],
) -> bool {
    let owners = market().1;
    let (rules, deals) = (firm_rules(), deal_rules());
    let firms: Vec<Firm> = funds.iter().map(|fund| Firm { fund: *fund }).collect();
    let sites: [Site; Region::COUNT] = std::array::from_fn(|r| site(&locals[r]));
    let all = ((&rules, &deals, 6), (500, false));
    check(&owners, (&sites, given), (&firms, builds), all, 30).is_ok()
}

/// Denetim karşılanmayan talebi de kendisi hesaplar: talepli kurdurma talepli
/// sitede geçer, talepsiz sitede kazanç tutmaz (6.000 ≠ 5.714).
#[test]
fn the_check_counts_unmet_demand_too() {
    let short = Shortfall {
        units: 1_000_000,
        output: 1_000,
        ..Shortfall::default()
    };
    let (locals, owners) = market();
    let (rules, deals) = (firm_rules(), deal_rules());
    let shorted = |r: usize| Site {
        shortfalls: vec![short, Shortfall::default()],
        ..site(&locals[r])
    };
    let held = free();
    let pair = (&locals[4].facilities[0], &held);
    let build = offer(
        (1, 4, 0, Kind::FOOD),
        pair,
        &shorted(4),
        (&rules, &deals, 6),
    )
    .unwrap()
    .unwrap();
    assert_eq!(build.gain, 6_000);
    let given = grants(&owners, std::slice::from_ref(&build));
    let firms = [Firm { fund: 0 }, Firm { fund: 1_000 }];
    let all = ((&rules, &deals, 6), (500, false));
    let with: [Site; Region::COUNT] = std::array::from_fn(shorted);
    let builds = std::slice::from_ref(&build);
    assert!(check(&owners, (&with, &given), (&firms, builds), all, 30).is_ok());
    let without: [Site; Region::COUNT] = std::array::from_fn(|r| site(&locals[r]));
    assert!(check(&owners, (&without, &given), (&firms, builds), all, 30).is_err());
}

#[test]
fn the_check_rebuilds_the_cost_the_payback_and_the_grant() {
    let (_, owners) = market();
    let good = [deal(1, 4)];
    let given = grants(&owners, &good);
    assert!(checked(&good, &given, &[0, 1_000]));
    assert!(!checked(&good, &given, &[0, 199]), "kasa yetmiyor");
    let cheap = [Build {
        cost: 199,
        ..deal(1, 4)
    }];
    assert!(
        !checked(&cheap, &grants(&owners, &cheap), &[0, 1_000]),
        "bedel"
    );
    let quick = [Build {
        payback: 1,
        ..deal(1, 4)
    }];
    assert!(
        !checked(&quick, &grants(&owners, &quick), &[0, 1_000]),
        "yapım ayları"
    );
    // Yapım parası başka firmanın adına ya da işi olmayan tesise geçti.
    let other = grants(&owners, &[deal(0, 4)]);
    assert!(!checked(&good, &other, &[1_000, 1_000]));
    let stray = grants(&owners, &[deal(1, 4), deal(1, 5)]);
    assert!(!checked(&good, &stray, &[0, 1_000]));
}

/// Yalnız ham madde tesisi büyümek istiyor.
fn raw_market() -> [Local; Region::COUNT] {
    std::array::from_fn(|_| Local {
        facilities: vec![
            quiet(&plant(120_000)),
            Plant {
                kind: Kind::RAW,
                ..plant(120_000)
            },
        ],
        pay_balance: 0,
    })
}

/// Ham madde tesisinin büyüme adımı da firmaya kurdurulur: teklif tesisin sırası
/// ve türüyle gelir, yapım parası ham madde tesisine geçer; kazanç ham maddenin
/// kendi dış girdi bedeliyle (200) hesaplanır.
#[test]
fn a_firm_can_pay_for_a_raw_build() {
    let locals = raw_market();
    let owners = market().1;
    let (rules, deals) = (firm_rules(), deal_rules());
    let firms = [Firm { fund: 1_000 }, Firm { fund: 1_000 }];
    let sites: [Site; Region::COUNT] = std::array::from_fn(|r| site(&locals[r]));
    let found = offers((&firms, &owners), &sites, (&rules, &deals, 6)).unwrap();
    assert_eq!(found.len(), 14);
    assert!(found.iter().all(|b| (b.plant, b.kind) == (1, Kind::RAW)));
    let build = (found.iter())
        .find(|b| (b.firm, b.region) == (0, 4))
        .unwrap()
        .clone();
    // Karışık bedel ⌈10.000 × (40 × 10.000 + 2 × 9.000) / 420.000⌉ = 9.953;
    // birim 200 → 199: tasarruf 1.000; ⌊121.000 × 2 / 42⌋ = 5.761.
    assert_eq!((build.places, build.cost, build.gain), (2, 200, 5_761));
    let given = grants(&owners, std::slice::from_ref(&build));
    let grant = Grant {
        places: 2,
        money: 200,
        firm: 0,
    };
    assert_eq!(given[4], vec![None, Some(grant)]);
    assert!(checked_in(
        &locals,
        std::slice::from_ref(&build),
        &given,
        &[1_000, 0]
    ));
    let food = Build {
        kind: Kind::FOOD,
        ..build.clone()
    };
    assert!(
        !checked_in(&locals, &[food], &given, &[1_000, 0]),
        "yanlış tür"
    );
    let wrong = grants(
        &owners,
        &[Build {
            plant: 0,
            ..build.clone()
        }],
    );
    assert!(
        !checked_in(&locals, std::slice::from_ref(&build), &wrong, &[1_000, 0]),
        "para gıda tesisine geçti"
    );
}

/// Karakterli kurallar: firma 1'in sınırları `limits`, firma 0 ortak kuralla.
fn bold_rules(limits: (u32, u32)) -> FirmRules {
    let plain = crate::CharacterRules {
        name: "bugünkü".into(),
        payback_months: 96,
        bad_payback_months: 120,
        reserve_bps: 0,
        goal: crate::Goal::Payback,
        prefer: crate::Prefer::default(),
        coverage_bps: None,
    };
    let own = crate::CharacterRules {
        payback_months: limits.0,
        bad_payback_months: limits.1,
        ..plain.clone()
    };
    let rules = firm_rules();
    let count = rules.input_bps.len();
    let mut all = vec![plain; count];
    all[1] = own;
    FirmRules {
        characters: Some(all),
        ..rules
    }
}

/// Kurdurmada da karakterin sınırları geçer: 106 ay (kötü durumda 206) ortak
/// sınırı (96 / 120) aşar, 240 / 240 sınırlı karakter kurdurur; temkinli
/// (64 / 80) 73 aylık işi bırakır. Karaktersiz kurallarda aynı firma ortak sınırla.
#[test]
fn a_character_builds_within_its_own_limits() {
    let as_firm = |rules: &FirmRules, firm: usize, plant: Plant| {
        let deals = deal_rules();
        let local = local(plant);
        let pair = (&local.facilities[0], &free());
        offer(
            (firm, 1, 0, Kind::FOOD),
            pair,
            &site(&local),
            (rules, &deals, 6),
        )
        .unwrap()
    };
    let bold = bold_rules((240, 240));
    assert_eq!(as_firm(&bold, 1, plant(42)).map(|d| d.payback), Some(106));
    assert_eq!(as_firm(&firm_rules(), 1, plant(42)), None);
    let careful = bold_rules((64, 80));
    assert_eq!(as_firm(&careful, 1, plant(63)), None);
    assert_eq!(
        as_firm(&firm_rules(), 1, plant(63)).map(|d| d.payback),
        Some(73)
    );
}
