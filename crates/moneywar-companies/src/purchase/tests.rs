use super::*;
use crate::{
    Company, Grant, Materials, Project, company::Local, finance::tests::ready,
    finance::tests::rules as food_rules,
};

fn book() -> Book {
    Book {
        stock: 50,
        materials: vec![5],
        place: 100,
    }
}

/// 40 seviyeli (seviye 1 iş yeri) tesis; kasa 1.001, mal 10, ham madde 20:
/// değer 1.001 + 500 + 100 + 4.000 = 5.601. Aylık kârı `profit`, satışı 1.000.
fn plant(profit: i64) -> Plant {
    Plant {
        kind: Kind::FOOD,
        company: Company {
            cash: 1_001,
            stock: 10,
            capacity: 40,
            expected_demand: 1_000,
            profits: [profit; PROFIT_MONTHS],
            ..ready()
        },
        materials: vec![Materials { stock: 20, cost: 7 }],
        input_bps: 10_000,
        base_input_bps: 10_000,
    }
}

fn firm_rules() -> FirmRules {
    FirmRules {
        input_bps: vec![9_000, 10_000],
        purchase: Some(PurchaseRules { price_bps: 10_000 }),
        ..food_rules().firms.unwrap()
    }
}

fn deal_rules() -> DealRules {
    food_rules().firms.unwrap().deals.unwrap()
}

/// Zarar eden tesis: verim tasarrufuyla da kimse teklif vermez.
fn losing() -> Plant {
    plant(-500_000)
}

/// Zarar eden ham madde tesisi: hiçbir teklif almaz.
fn local(plants: Vec<Plant>) -> Local {
    let raw = Plant {
        kind: Kind::RAW,
        ..losing()
    };
    Local {
        facilities: plants.into_iter().chain([raw]).collect(),
        pay_balance: 0,
    }
}

/// Dış girdinin normal birim bedeli gıdada 400, ham maddede 200.
fn site(local: &Local) -> Site<'_> {
    Site {
        local,
        outside_costs: vec![400, 200],
        place_value: 100,
        shortfalls: Vec::new(),
    }
}

fn offer_for(firm: usize, plant: &Plant, held: &Holdings) -> Option<Purchase> {
    let (rules, deals) = (firm_rules(), deal_rules());
    let buying = rules.purchase.unwrap();
    let local = local(vec![plant.clone()]);
    let place = (&site(&local), &book());
    offer(
        (firm, 2, 0, Kind::FOOD),
        (plant, held, false),
        place,
        (&rules, &deals, &buying),
        500,
    )
    .unwrap()
}

fn free() -> Holdings {
    Holdings::independent(40).unwrap()
}

/// Fiyat, seviyelerin değerdeki payı × prim, yukarı yuvarlanır.
#[test]
fn the_price_is_the_levels_share_of_the_worth_times_the_premium() {
    assert_eq!(worth(&plant(0), &book()).unwrap(), 5_601);
    // 5.601 × 2 / 40 = 280,05 → 281.
    assert_eq!(price(5_601, (2, 40), 10_000).unwrap(), 281);
    assert_eq!(price(5_600, (2, 40), 10_000).unwrap(), 280);
    // × %110 = 308,055 → 309; × %125 = 350,06 → 351.
    assert_eq!(price(5_601, (2, 40), 11_000).unwrap(), 309);
    assert_eq!(price(5_601, (2, 40), 12_500).unwrap(), 351);
    assert!(price(5_601, (2, 0), 10_000).is_err());
    let deal = offer_for(1, &plant(120_000), &free()).unwrap();
    assert_eq!(
        (deal.levels, deal.total, deal.worth, deal.price),
        (2, 40, 5_601, 281)
    );
    // Kazanç ⌊120.000 × 2 / 40⌋ = 6.000; geri ödeme ⌈281 / 6.000⌉ = 1.
    assert_eq!((deal.gain, deal.payback), (6_000, 1));
}

/// Bir satın alma bir büyüme adımıdır; bağımsız seviye daha azsa o kadar.
/// Firma seviyesi olduğu tesiste de alır.
#[test]
fn a_purchase_is_one_growth_step_or_the_remaining_independents() {
    let few = Holdings::independent(40).unwrap().transfer(0, 39).unwrap();
    assert_eq!(
        offer_for(1, &plant(120_000), &few).map(|d| d.levels),
        Some(1)
    );
    let held = free().transfer(1, 5).unwrap();
    let again = offer_for(1, &plant(120_000), &held).unwrap();
    assert_eq!((again.levels, again.gain), (2, 6_000));
}

/// Durmuş tesisin (işçisi ve işi yok) seviyeleri satılmaz: küçülüp kapanıyor.
#[test]
fn a_stopped_plant_offers_no_levels() {
    let stopped = Plant {
        company: Company {
            staff: 0,
            jobs: 0,
            ..plant(120_000).company
        },
        ..plant(120_000)
    };
    assert!(is_for_sale(&plant(120_000), &free(), false));
    assert!(!is_for_sale(&stopped, &free(), false));
    let working = Plant {
        company: Company {
            staff: 0,
            jobs: 1,
            ..plant(120_000).company
        },
        ..plant(120_000)
    };
    assert!(is_for_sale(&working, &free(), false));
}

/// Kazanç 4 → 71 ay, kötü durumda 3 → 94 ay: geçer. Kazanç 3 → kötü durum 2 →
/// 141 ay: geçmez. Kâr yoksa teklif yok.
#[test]
fn a_purchase_pays_back_within_both_limits_or_not_at_all() {
    let deal = offer_for(1, &plant(80), &free()).unwrap();
    assert_eq!((deal.gain, deal.payback), (4, 71));
    assert_eq!(offer_for(1, &plant(60), &free()), None);
    assert_eq!(offer_for(1, &plant(0), &free()), None);
    assert_eq!(offer_for(1, &plant(-500), &free()), None);
}

fn market() -> ([Local; Region::COUNT], Owners) {
    let locals = std::array::from_fn(|_| local(vec![plant(120_000)]));
    (locals, std::array::from_fn(|_| vec![free(), free()]))
}

fn books() -> Books {
    std::array::from_fn(|_| vec![book(); 2])
}

fn sites(locals: &[Local; Region::COUNT]) -> [Site<'_>; Region::COUNT] {
    std::array::from_fn(|r| site(&locals[r]))
}

fn all_offers(
    locals: &[Local; Region::COUNT],
    owners: &Owners,
    funds: &[u64],
    month: u32,
) -> Vec<Purchase> {
    let (rules, deals) = (firm_rules(), deal_rules());
    let buying = rules.purchase.unwrap();
    let firms: Vec<Firm> = funds.iter().map(|fund| Firm { fund: *fund }).collect();
    let books = books();
    let place = (&sites(locals), &books);
    offers(
        (&firms, owners, &[]),
        place,
        (&rules, &deals, &buying),
        (500, month),
    )
    .unwrap()
}

/// İlk 12 ayda satın alma yok; yapımı ya da yapım parası süren, bağımsız
/// seviyesi kalmamış tesis satılmaz; kasası fiyata yetmeyen almaz.
#[test]
fn only_free_independent_levels_are_offered_after_the_first_year() {
    let (locals, owners) = market();
    assert!(all_offers(&locals, &owners, &[1_000, 1_000], 11).is_empty());
    assert_eq!(all_offers(&locals, &owners, &[1_000, 1_000], 12).len(), 14);
    assert_eq!(all_offers(&locals, &owners, &[1_000, 280], 12).len(), 7);
    let mut busy = locals.clone();
    busy[0].facilities[0].company.project = Some(Project {
        places: 2,
        months_left: 3,
        firm: None,
        public: false,
    });
    busy[1].facilities[0].company.grant = Some(Grant {
        places: 2,
        money: 200,
        firm: 0,
    });
    let mut taken = owners.clone();
    taken[2][0] = Holdings::independent(40)
        .and_then(|h| h.transfer(0, 40))
        .unwrap();
    let left = all_offers(&busy, &taken, &[1_000, 1_000], 12);
    assert!(left.iter().all(|d| d.region > 2), "{left:?}");
    assert_eq!(left.len(), 8);
}

fn deal(firm: usize, region: usize) -> Purchase {
    offer_for(firm, &plant(120_000), &free())
        .map(|d| Purchase { region, ..d })
        .unwrap()
}

/// Satın alınan seviyeler bağımsızdan alıcıya geçer; başka hiçbir defter değişmez.
#[test]
fn bought_levels_move_from_independents_to_the_buyer() {
    let (_, owners) = market();
    let after = apply(&owners, &[deal(1, 3)]).unwrap();
    assert_eq!(after[3][0].levels_of(1), 2);
    assert_eq!(after[3][0].independent_levels(), 38);
    assert!(
        (0..Region::COUNT)
            .filter(|r| *r != 3)
            .all(|r| after[r] == owners[r])
    );
    let stray = Purchase {
        plant: 2,
        ..deal(1, 3)
    };
    assert!(apply(&owners, &[stray]).is_err());
}

fn checked(bought: &[Purchase], after: &Owners, funds: &[u64], month: u32) -> bool {
    let (locals, _) = market();
    checked_in(&locals, (bought, after), funds, month)
}

fn checked_in(
    locals: &[Local; Region::COUNT],
    (bought, after): (&[Purchase], &Owners),
    funds: &[u64],
    month: u32,
) -> bool {
    let owners = market().1;
    let (rules, deals) = (firm_rules(), deal_rules());
    let buying = rules.purchase.unwrap();
    let firms: Vec<Firm> = funds.iter().map(|fund| Firm { fund: *fund }).collect();
    let books = books();
    let place = (&sites(locals), &books);
    let all = ((&rules, &deals, &buying), 500);
    check((&owners, after, &[]), place, (&firms, bought), all, month).is_ok()
}

/// Kontrol fiyatı, seviyeyi, kazancı ve defteri karar kodundan bağımsız kurar.
#[test]
fn the_check_rebuilds_the_price_the_gain_and_the_ledger() {
    let (_, owners) = market();
    let good = [deal(1, 3)];
    let after = apply(&owners, &good).unwrap();
    assert!(checked(&good, &after, &[1_000, 1_000], 12));
    assert!(!checked(&good, &after, &[1_000, 1_000], 11), "ilk yıl");
    assert!(!checked(&good, &after, &[1_000, 280], 12), "kasa yetmiyor");
    let cheap = [Purchase {
        price: 280,
        ..deal(1, 3)
    }];
    assert!(!checked(&cheap, &after, &[1_000, 1_000], 12), "fiyat");
    let big = [Purchase {
        levels: 3,
        ..deal(1, 3)
    }];
    assert!(!checked(
        &big,
        &apply(&owners, &big).unwrap(),
        &[1_000, 1_000],
        12
    ));
    let rich = [Purchase {
        gain: 6_001,
        ..deal(1, 3)
    }];
    assert!(!checked(&rich, &after, &[1_000, 1_000], 12), "kazanç");
    // Seviyeler başka firmaya geçti ya da başka bir defter değişti.
    let wrong = apply(&owners, &[deal(0, 3)]).unwrap();
    assert!(!checked(&good, &wrong, &[1_000, 1_000], 12));
    let mut moved = after.clone();
    moved[4][0] = moved[4][0].transfer(0, 1).unwrap();
    assert!(!checked(&good, &moved, &[1_000, 1_000], 12));
}

/// Yalnız ham madde tesisi kârlı pazar: gıda tesisi zararda.
fn raw_market() -> [Local; Region::COUNT] {
    std::array::from_fn(|_| Local {
        facilities: vec![
            losing(),
            Plant {
                kind: Kind::RAW,
                ..plant(120_000)
            },
        ],
        pay_balance: 0,
    })
}

/// Ham madde seviyesi aynı kurallarla satılır: fiyat değerin payı, teklif
/// tesisin sırası ve türüyle gelir, defterde yalnız ham madde tesisinin
/// seviyeleri alıcıya geçer.
#[test]
fn raw_levels_are_bought_by_the_same_rule() {
    let locals = raw_market();
    let owners = market().1;
    let found = all_offers(&locals, &owners, &[1_000, 1_000], 12);
    assert_eq!(found.len(), 14);
    assert!(found.iter().all(|d| (d.plant, d.kind) == (1, Kind::RAW)));
    let deal = (found.iter())
        .find(|d| (d.firm, d.region) == (1, 3))
        .unwrap()
        .clone();
    // Değer ve fiyat gıda tesisindeki gibi: ⌈5.601 × 2 × 1,0 / 40⌉ = 281.
    assert_eq!((deal.levels, deal.worth, deal.price), (2, 5_601, 281));
    let after = apply(&owners, std::slice::from_ref(&deal)).unwrap();
    assert_eq!(after[3][1].levels_of(1), 2);
    assert_eq!(after[3][0], owners[3][0], "gıda defteri değişmez");
    assert!(checked_in(
        &locals,
        (std::slice::from_ref(&deal), &after),
        &[1_000, 1_000],
        12
    ));
    let food = Purchase {
        kind: Kind::FOOD,
        ..deal.clone()
    };
    assert!(
        !checked_in(&locals, (&[food], &after), &[1_000, 1_000], 12),
        "yanlış tür"
    );
    let cheap = Purchase {
        price: 280,
        ..deal.clone()
    };
    assert!(
        !checked_in(&locals, (&[cheap], &after), &[1_000, 1_000], 12),
        "fiyat"
    );
    let wrong = apply(
        &owners,
        &[Purchase {
            firm: 0,
            ..deal.clone()
        }],
    )
    .unwrap();
    assert!(
        !checked_in(&locals, (&[deal], &wrong), &[1_000, 1_000], 12),
        "başka firmaya geçti"
    );
}

/// Ham madde tesisinde verim tasarrufu ham maddenin kendi dış girdi bedeliyle
/// hesaplanır (200): verimi %90 olan firmanın 40 seviyeden 2'si ile karışık bedel
/// 9.950, birim 200 → 199, ayda 1.000 birim: 1.000 kuruş kâr. Kazanç
/// ⌊121.000 × 2 / 40⌋ = 6.050 (gıdanın bedeli 400 olsaydı 6.100).
#[test]
fn the_raw_saving_uses_the_raw_input_cost() {
    let locals = raw_market();
    let found = all_offers(&locals, &market().1, &[1_000, 1_000], 12);
    let gain = |firm: usize| {
        (found.iter())
            .find(|d| d.firm == firm && d.region == 0)
            .map(|d| d.gain)
    };
    assert_eq!((gain(0), gain(1)), (Some(6_050), Some(6_000)));
}

/// Özelleştirme: satılık işaretli tesiste firma bağımsız yerine kamu seviyesi
/// alır (aynı fiyat formülü); işaretsiz tesiste kamu seviyesi satılmaz; kontrol
/// satılık listesini ve defterdeki kamu düşüşünü yeniden kurar.
#[test]
fn public_levels_are_sold_only_where_the_state_sells() {
    let (locals, mut owners) = market();
    let mixed = free().nationalized(5).unwrap();
    owners[3][0] = mixed.clone();
    let (rules, deals) = (firm_rules(), deal_rules());
    let buying = rules.purchase.unwrap();
    let firms = vec![Firm { fund: 1_000 }, Firm { fund: 1_000 }];
    let books = books();
    let place = (&sites(&locals), &books);
    let selling = [(3, 0)];
    let all = |selling: &Selling| {
        let firms = (&firms[..], &owners, selling);
        offers(firms, place, (&rules, &deals, &buying), (500, 12)).unwrap()
    };
    let sold: Vec<Purchase> = all(&selling).into_iter().filter(|d| d.from_state).collect();
    assert_eq!(sold.len(), 2, "iki firma da teklif verir");
    assert!(
        sold.iter()
            .all(|d| (d.region, d.plant, d.levels) == (3, 0, 2))
    );
    assert!(all(&[]).iter().all(|d| !d.from_state));
    let deal = sold[1].clone();
    let after = apply(&owners, std::slice::from_ref(&deal)).unwrap();
    let now = &after[3][0];
    assert_eq!((now.public_levels(), now.levels_of(1)), (3, 2));
    assert_eq!(now.independent_levels(), mixed.independent_levels());
    let rules_of = ((&rules, &deals, &buying), 500);
    let bought = std::slice::from_ref(&deal);
    let check_with = |selling: &Selling| {
        let ledgers = (&owners, &after, selling);
        check(ledgers, place, (&firms, bought), rules_of, 12).is_ok()
    };
    assert!(check_with(&selling));
    assert!(!check_with(&[]), "satılık olmayan tesisten kamu satışı");
}

/// Firma 1'in karakteri: sınırlar `limits`, yedek başlangıç kasasının tamamı.
fn with_character(limits: (u32, u32), reserve_bps: u32) -> FirmRules {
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
        name: "karakter".into(),
        payback_months: limits.0,
        bad_payback_months: limits.1,
        reserve_bps,
        ..plain.clone()
    };
    FirmRules {
        characters: Some(vec![plain, own]),
        ..firm_rules()
    }
}

fn offer_as(rules: &FirmRules, firm: usize, plant: &Plant) -> Option<Purchase> {
    let deals = deal_rules();
    let buying = rules.purchase.unwrap();
    let local = local(vec![plant.clone()]);
    offer(
        (firm, 2, 0, Kind::FOOD),
        (plant, &free(), false),
        (&site(&local), &book()),
        (rules, &deals, &buying),
        500,
    )
    .unwrap()
}

/// Karakterin sınırları ortak sınırın yerine geçer: 71 aylık iş temkinliye (64)
/// uzun; 94 / 141 aylık iş ortak sınırı (96 / 120) geçemez, atılgan (144 / 180)
/// alır. Karaktersiz kurallarda aynı firma ortak sınırla kalır.
#[test]
fn a_character_judges_with_its_own_limits() {
    let careful = with_character((64, 80), 0);
    assert_eq!(offer_as(&careful, 1, &plant(80)), None);
    assert_eq!(
        offer_as(&firm_rules(), 1, &plant(80)).map(|d| d.payback),
        Some(71)
    );
    let bold = with_character((144, 180), 0);
    assert_eq!(offer_as(&bold, 1, &plant(60)).map(|d| d.payback), Some(94));
    assert_eq!(offer_as(&firm_rules(), 1, &plant(60)), None);
}

/// Yedek isteğe bağlı işe harcanmaz: teklif yalnız kasanın yedek dışı kısmı
/// fiyata yetiyorsa verilir; kontrol de aynı sınırı sınar.
#[test]
fn the_reserve_limits_offers_and_the_check() {
    let rules = with_character((96, 120), 10_000);
    let reserve = rules.reserve(1);
    assert!(reserve > 0);
    let (locals, owners) = market();
    let firms = |fund: u64| vec![Firm { fund: 1_000 }, Firm { fund }];
    let count = |fund: u64| {
        let (deals, buying) = (deal_rules(), rules.purchase.unwrap());
        let books = books();
        let found = offers(
            (&firms(fund), &owners, &[]),
            (&sites(&locals), &books),
            (&rules, &deals, &buying),
            (500, 12),
        )
        .unwrap();
        found.iter().filter(|d| d.firm == 1).count()
    };
    assert_eq!(count(reserve + 280), 0);
    assert_eq!(count(reserve + 281), 7);
    let good = [deal(1, 3)];
    let after = apply(&owners, &good).unwrap();
    let check_with = |fund: u64| {
        let (deals, buying) = (deal_rules(), rules.purchase.unwrap());
        let books = books();
        let all = ((&rules, &deals, &buying), 500);
        let place = (&sites(&locals), &books);
        check(
            (&owners, &after, &[]),
            place,
            (&firms(fund), &good),
            all,
            12,
        )
        .is_ok()
    };
    assert!(check_with(reserve + 281));
    assert!(!check_with(reserve + 280), "yedeğe dokunuldu");
}
