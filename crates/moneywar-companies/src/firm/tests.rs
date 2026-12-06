use super::*;
use crate::{Materials, finance::tests::ready, kinds::Types};

/// Her bölgede bir gıda ve bir ham madde tesisi: 40 iş yeri, seviyesi 1 (40 seviye).
fn locals() -> [Local; Region::COUNT] {
    let plant = Plant {
        kind: Kind::FOOD,
        company: Company {
            capacity: 40,
            ..ready()
        },
        materials: vec![Materials { stock: 0, cost: 0 }],
        input_bps: 10_000,
        base_input_bps: 10_000,
    };
    std::array::from_fn(|_| Local {
        facilities: vec![
            plant.clone(),
            Plant {
                kind: Kind::RAW,
                materials: Vec::new(),
                ..plant.clone()
            },
        ],
        pay_balance: 0,
    })
}

/// Gıda tesisi sıra 0, ham madde tesisi sıra 1.
const FOOD: usize = 0;
const RAW: usize = 1;

/// 7 firma, kâr payının yarısı kasada kalır, sınır 24 aylık gider.
fn rules() -> FirmRules {
    FirmRules {
        start_fund: 0,
        keep_bps: 5_000,
        cap_months: 24,
        cap_payout_months: 12,
        input_bps: vec![9_100, 9_325, 9_550, 9_775, 10_000, 10_000, 10_000],
        deals: None,
        purchase: None,
        tie_seed: None,
        failure: None,
        characters: None,
        credit: None,
    }
}

fn pay(payout: u64, costs: u64) -> PlantPay {
    PlantPay {
        kind: Kind::FOOD,
        payout,
        costs,
        returned: 0,
        returned_to: None,
        closes: false,
    }
}

fn funds(funds: [u64; 7]) -> Vec<Firm> {
    funds.iter().map(|fund| Firm { fund: *fund }).collect()
}

fn free() -> Owners {
    first_owners(&locals()).unwrap()
}

/// 40 seviye: 25 bağımsız, 10 firma 1, 5 firma 3.
fn forty() -> Holdings {
    Holdings::independent(40)
        .unwrap()
        .transfer(1, 10)
        .unwrap()
        .transfer(3, 5)
        .unwrap()
}

/// Ham madde tesisinin kaydı.
fn raw_pay(payout: u64, costs: u64) -> PlantPay {
    PlantPay {
        kind: Kind::RAW,
        ..pay(payout, costs)
    }
}

/// Her bölgede iki tesisin de payı sıfır, bütün seviyeler bağımsız.
fn quiet() -> (Owners, Pays) {
    (
        free(),
        std::array::from_fn(|_| vec![pay(0, 0), raw_pay(0, 0)]),
    )
}

/// Bir bölgenin gıda tesisi elle kurulmuş defterli; diğerleri bağımsız, payı sıfır.
fn mixed_month(ledger: Holdings, payout: u64, costs: u64) -> (Owners, Pays) {
    let (mut owners, mut pays) = quiet();
    owners[0][FOOD] = ledger;
    pays[0][FOOD] = pay(payout, costs);
    (owners, pays)
}

fn checks(
    start: &[Firm],
    owners: &Owners,
    pays: &Pays,
    left: &Unpaid,
    reports: &[FirmReport],
) -> bool {
    check(start, owners, (pays, left), reports, Some(&rules()), 1).is_ok()
}

#[test]
fn every_level_starts_independent() {
    let owners = free();
    assert!(
        owners
            .iter()
            .flatten()
            .all(|h| h.is_independent() && h.total() == 40)
    );
}

/// Kâr payı ve gider seviyeye göre bölünür; kalan bağımsız sahiplerindir.
#[test]
fn a_mixed_plant_pays_each_firm_by_its_levels() {
    let (owners, pays) = mixed_month(forty(), 1_003, 803);
    let start = funds([0, 10, 0, 20, 0, 0, 0]);
    let (next, reports, unpaid) = settle(&start, &owners, &pays, &rules()).unwrap();
    let a = &reports[1];
    // 1.003 × 10 / 40 = 250,75 → 250; gider 803 × 10 / 40 = 200,75 → 200.
    assert_eq!((a.levels, a.payouts, a.kept, a.costs), (10, 250, 125, 200));
    let b = &reports[3];
    assert_eq!((b.levels, b.payouts, b.kept, b.costs), (5, 125, 62, 100));
    assert_eq!(reports.iter().map(|r| r.payouts).sum::<u64>(), 375);
    assert!(unpaid.iter().flatten().all(|u| *u == 0));
    for (firm, (r, after)) in start.iter().zip(reports.iter().zip(&next)) {
        assert_eq!(firm.fund + r.kept + r.returned, r.excess + r.closing);
        assert_eq!(after.fund, r.closing);
    }
    assert!(checks(&start, &owners, &pays, &unpaid, &reports));
    let mut whole = reports.clone();
    (whole[1].payouts, whole[1].kept, whole[1].closing) = (1_003, 501, 10 + 501);
    whole[1].to_owner = 502;
    assert!(
        !checks(&start, &owners, &pays, &unpaid, &whole),
        "tesise göre bölme"
    );
    let mut levels = reports;
    levels[3].levels = 1;
    assert!(!checks(&start, &owners, &pays, &unpaid, &levels));
}

#[test]
fn a_fund_above_24_months_of_costs_pays_out_a_twelfth_of_the_excess() {
    let (owners, pays) = mixed_month(
        Holdings::independent(40)
            .and_then(|h| h.transfer(1, 40))
            .unwrap(),
        0,
        200,
    );
    let start = funds([0, 4_830, 0, 0, 0, 0, 0]);
    let (next, reports, _) = settle(&start, &owners, &pays, &rules()).unwrap();
    assert_eq!((reports[1].excess, next[1].fund), (2, 4_828));
    // Seviyesiz firmanın sınırı başlangıç parasıdır.
    let floor = FirmRules {
        start_fund: 1_000,
        ..rules()
    };
    let (next, ..) = settle(&funds([1_120, 0, 0, 0, 0, 0, 0]), &owners, &pays, &floor).unwrap();
    assert_eq!(next[0].fund, 1_110);
}

/// Kullanılmayan yapım parası, tesiste seviyesi olanlara değil bütünüyle onu
/// ödeyen firmaya döner.
#[test]
fn an_unused_grant_returns_wholly_to_its_payer() {
    let (owners, mut pays) = mixed_month(forty(), 0, 0);
    pays[0][0].returned = 90;
    pays[0][0].returned_to = Some(5);
    let start = funds([0; 7]);
    let (_, reports, unpaid) = settle(&start, &owners, &pays, &rules()).unwrap();
    assert_eq!(
        reports.iter().map(|r| r.returned).collect::<Vec<_>>(),
        [0, 0, 0, 0, 0, 90, 0]
    );
    assert!(checks(&start, &owners, &pays, &unpaid, &reports));
    let mut wrong = reports.clone();
    (wrong[5].returned, wrong[5].closing) = (0, 0);
    (wrong[1].returned, wrong[1].closing) = (90, 90);
    assert!(
        !checks(&start, &owners, &pays, &unpaid, &wrong),
        "yanlış firmaya döndü"
    );
    pays[0][0].returned_to = None;
    assert!(
        settle(&start, &owners, &pays, &rules()).is_err(),
        "sahipsiz pay"
    );
}

/// Eski kural: dış parayla kurtarılan tesiste firmalar seviyelerini kaybederdi.
/// Yeni kural: kurtarma yok; durmuş tesis küçülür, son seviyesi de gidince kapanır.
/// Kapanan tesisin son kâr payı (bütün kasası) ay başındaki defterle bölünür:
/// firmalar son seviyelerinin payını alır. Diğer tesisler ay sonu defterini kullanır.
#[test]
fn a_closing_payout_is_split_by_the_month_start_ledger() {
    let last = Holdings::independent(3)
        .and_then(|h| h.transfer(1, 2))
        .unwrap();
    let mut start = free();
    start[0][FOOD] = last.clone();
    let mut now = locals();
    now[0].facilities[FOOD].company.capacity = 0;
    let mut plants = calm();
    plants[0][FOOD] = report((0, None), 3, 0);
    let after = resized(&start, (&plants, &now)).unwrap();
    assert_eq!(after[0][FOOD], Holdings::closed());
    assert!(check_ledgers((&start, &after), (&plants, &now), 1).is_ok());
    let paying = paying_ledgers(&start, &after, &plants).unwrap();
    assert_eq!(paying[0][FOOD], last);
    assert_eq!(paying[0][RAW], after[0][RAW]);
    assert!((1..Region::COUNT).all(|r| paying[r] == after[r]));
    // Aynı ay biten yapım olan tesis kapanamaz (adım hep seviyeden küçük).
    plants[0][FOOD] = report((1, None), 4, 0);
    assert!(paying_ledgers(&start, &after, &plants).is_err());
}

/// Bir tesisin ay kaydı: biten yapım ve kaldırılan iş yerleri.
fn report(opened: (u64, Option<usize>), closed: u64, scrapped: u64) -> CompanyReport {
    let world = crate::Simulation::new(
        &moneywar_society::Scenario::from_json(include_str!(
            "../../../moneywar-society/scenarios/baseline.json"
        ))
        .unwrap(),
        &crate::CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap(),
    )
    .unwrap();
    let (_, month) = world.step(&world.start()).unwrap();
    CompanyReport {
        opened_places: opened.0,
        opened_for: opened.1,
        closed_places: closed,
        scrapped,
        ..month.facilities[0][0].company.clone()
    }
}

/// Her bölgede iki tesisin de olaysız kaydı.
fn calm() -> Reports {
    std::array::from_fn(|_| vec![report((0, None), 0, 0); 2])
}

/// Ay sonunda: biten seviyeler ödeyenin, kaldırılan seviyeler kaldırma sırasıyla.
#[test]
fn ledgers_follow_builds_and_removals() {
    let resize = |held: Holdings, r: CompanyReport, capacity: u64| {
        let mut owners = free();
        owners[0][0] = held;
        let mut now = locals();
        now[0].facilities[0].company.capacity = capacity;
        let mut plants = calm();
        plants[0][0] = r;
        let after = resized(&owners, (&plants, &now));
        let checked = (after.as_ref().ok())
            .map(|after| check_ledgers((&owners, after), (&plants, &now), 1).is_ok());
        (after.map(|a| a[0][0].clone()), checked)
    };
    let (paid, ok) = resize(forty(), report((2, Some(3)), 0, 0), 42);
    assert_eq!(paid.unwrap().levels_of(3), 7);
    assert_eq!(ok, Some(true));
    let (own, _) = resize(forty(), report((2, None), 0, 0), 42);
    assert_eq!(own.unwrap().independent_levels(), 27);
    let all = Holdings::independent(40)
        .unwrap()
        .transfer(1, 30)
        .unwrap()
        .transfer(3, 10)
        .unwrap();
    let (shrunk, ok) = resize(all, report((0, None), 2, 0), 38);
    assert_eq!(shrunk.unwrap().levels_of(1), 28);
    assert_eq!(ok, Some(true));
    // Kaldırma sırası izin vermeyen kaldırma hatadır.
    let tied = Holdings::independent(20)
        .and_then(|h| h.transfer(1, 20))
        .unwrap()
        .grown(Some(3), 20)
        .unwrap();
    assert!(resize(tied, report((0, None), 1, 0), 39).0.is_err());
}

/// Defter kontrolü, kodun değişimini bağımsız olarak yeniden kurar.
#[test]
fn the_ledger_check_finds_a_wrong_owner_or_order() {
    let mut owners = free();
    owners[0][0] = forty();
    let now = locals();
    let mut plants = calm();
    let ok = |after: &Owners, plants: &Reports| {
        check_ledgers((&owners, after), (plants, &now), 1).is_ok()
    };
    assert!(ok(&owners, &plants));
    // Yeni seviyeler bağımsıza yazıldı ama parayı firma 3 ödemişti.
    plants[0][0] = report((2, Some(3)), 0, 0);
    let mut wrong = owners.clone();
    wrong[0][0] = forty().grown(None, 2).unwrap();
    assert!(!ok(&wrong, &plants));
    let mut right = owners.clone();
    right[0][0] = forty().grown(Some(3), 2).unwrap();
    assert!(ok(&right, &plants));
    // Bağımsızlar dururken firma seviyesi kaldırıldı.
    plants[0][0] = report((0, None), 1, 0);
    let mut early = owners.clone();
    early[0][0] = Holdings::independent(39)
        .unwrap()
        .transfer(1, 9)
        .unwrap()
        .transfer(3, 5)
        .unwrap();
    assert!(!ok(&early, &plants));
    // Eski: kurtarılan tesiste firma seviyesi kalmamalıydı. Yeni: kapanan
    // tesiste (40 seviyenin hepsi kaldırıldı) hiçbir seviye kalmaz.
    plants[0][0] = report((0, None), 40, 0);
    assert!(!ok(&owners, &plants));
    let mut shut = owners.clone();
    shut[0][0] = Holdings::closed();
    assert!(ok(&shut, &plants));
}

/// Ödenen dış girdi bedeli defterden kurulur; kontrol yanlış bedeli bulur.
#[test]
fn the_paid_input_follows_the_ledger() {
    let mut owners = free();
    owners[0][0] = forty();
    let rules = rules();
    let fresh = refresh(locals(), &owners, Some(&rules)).unwrap();
    // 25 × 10.000 + 10 × 9.325 + 5 × 9.775 = 392.125 → 9.804.
    assert_eq!(fresh[0].facilities[0].input_bps, 9_804);
    assert_eq!(fresh[1].facilities[0].input_bps, 10_000);
    assert!(check_owned(&fresh, &owners, Some(&rules), &Types::shipped()).is_ok());
    let mut leaked = fresh.clone();
    leaked[0].facilities[0].input_bps = 9_803;
    assert!(check_owned(&leaked, &owners, Some(&rules), &Types::shipped()).is_err());
    let mut uneven = fresh;
    uneven[3].facilities[0].company.capacity = 41;
    assert!(check_owned(&uneven, &owners, Some(&rules), &Types::shipped()).is_err());
}

/// Yapım parası tesise geçer; ikinci bir para hatadır.
#[test]
fn a_grant_reaches_its_plant_once() {
    let grant = Grant {
        places: 2,
        money: 20,
        firm: 1,
    };
    let mut grants: Grants = std::array::from_fn(|_| vec![None; 2]);
    grants[2][0] = Some(grant);
    let given = give(locals(), &grants).unwrap();
    assert_eq!(given[2].facilities[0].company.grant, Some(grant));
    assert!(give(given, &grants).is_err());
}

/// Bütün seviyeleri firmalardayken bölünemeyen kalan tesiste kalır.
#[test]
fn without_independents_the_remainder_stays_in_the_plant() {
    let all_firms = Holdings::independent(40)
        .unwrap()
        .transfer(1, 25)
        .unwrap()
        .transfer(3, 15)
        .unwrap();
    let (owners, pays) = mixed_month(all_firms, 1_001, 0);
    let start = funds([0; 7]);
    let (_, reports, unpaid) = settle(&start, &owners, &pays, &rules()).unwrap();
    assert_eq!((reports[1].payouts, reports[3].payouts), (625, 375));
    assert_eq!(unpaid[0], vec![1, 0]);
    assert!(checks(&start, &owners, &pays, &unpaid, &reports));
    let zero: Unpaid = pays.each_ref().map(|r| vec![0; r.len()]);
    assert!(!checks(&start, &owners, &pays, &zero, &reports));
}

/// Kapanan tesis kasa tutamaz: bölünemeyen kalan (1 kuruş) bağımsız payı gibi
/// dışarıdaki sahiplere gider; firmaların payı değişmez.
#[test]
fn a_closing_plant_keeps_no_remainder() {
    let all_firms = Holdings::independent(40)
        .unwrap()
        .transfer(1, 25)
        .unwrap()
        .transfer(3, 15)
        .unwrap();
    let (owners, mut pays) = mixed_month(all_firms, 1_001, 0);
    pays[0][FOOD] = PlantPay {
        closes: true,
        ..pays[0][FOOD]
    };
    let start = funds([0; 7]);
    let (_, reports, unpaid) = settle(&start, &owners, &pays, &rules()).unwrap();
    assert_eq!((reports[1].payouts, reports[3].payouts), (625, 375));
    assert!(unpaid.iter().flatten().all(|u| *u == 0));
    assert!(checks(&start, &owners, &pays, &unpaid, &reports));
    let kept: Unpaid = std::array::from_fn(|r| vec![u64::from(r == 0), 0]);
    assert!(!checks(&start, &owners, &pays, &kept, &reports));
}

/// Kalan, tesisin kasasına ve kaydına geri yazılır; kalan yoksa hiçbir şey değişmez.
#[test]
fn the_unpaid_remainder_goes_back_to_the_plants_cash() {
    let json = include_str!("../../../moneywar-society/scenarios/baseline.json");
    let food = crate::CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
    let scenario = moneywar_society::Scenario::from_json(json).unwrap();
    let history = crate::Simulation::new(&scenario, &food)
        .unwrap()
        .run(24)
        .unwrap();
    let world = history.last();
    let locals: [Local; Region::COUNT] = Region::ALL.map(|region| Local {
        facilities: world.facilities(region).to_vec(),
        pay_balance: 0,
    });
    let month = &history.reports()[23];
    let reports = facility_reports(&month.facilities);
    let none: Unpaid = reports.each_ref().map(|r| vec![0; r.len()]);
    let same = retain(locals.clone(), reports.clone(), &none).unwrap();
    assert_eq!(same, (locals.clone(), reports.clone()));
    let at = (0..Region::COUNT)
        .find(|r| reports[*r][0].payout >= 3)
        .expect("kâr payı ödeyen tesis");
    let mut left = none.clone();
    left[at][0] = 3;
    let (kept, told) = retain(locals.clone(), reports.clone(), &left).unwrap();
    let (old, new) = (&reports[at][0], &told[at][0]);
    assert_eq!(
        kept[at].facilities[0].company.cash,
        locals[at].facilities[0].company.cash + 3
    );
    assert_eq!(
        (new.payout, new.closing_cash),
        (old.payout - 3, old.closing_cash + 3)
    );
    let other = (at + 1) % Region::COUNT;
    assert_eq!(
        (&told[other], &kept[other]),
        (&reports[other], &locals[other])
    );
    left[at][0] = old.payout + 1;
    assert!(retain(locals, reports, &left).is_err());
}

/// Firma iki türden tesiste seviye tutunca kâr payı ve gider her tesiste kendi
/// defterine göre bölünür, toplanır; seviyeler toplamdır, tür başına dağılımı
/// ayrıca yazılır. Kontrol yanlış ham madde seviyesini ve yanlış payı bulur.
#[test]
fn firm_money_adds_food_and_raw_levels() {
    let (mut owners, mut pays) = quiet();
    owners[0][FOOD] = forty();
    owners[2][RAW] = Holdings::independent(40).unwrap().transfer(1, 8).unwrap();
    pays[0][FOOD] = pay(1_003, 803);
    pays[2][RAW] = raw_pay(2_000, 400);
    let start = funds([0; 7]);
    let (_, reports, unpaid) = settle(&start, &owners, &pays, &rules()).unwrap();
    let a = &reports[1];
    // Gıda: 1.003 × 10 / 40 = 250; ham madde: 2.000 × 8 / 40 = 400.
    assert_eq!((a.levels, a.type_levels.clone()), (18, vec![10, 8]));
    assert_eq!((a.payouts, a.kept, a.costs), (650, 125 + 200, 200 + 80));
    assert_eq!(
        (reports[3].levels, reports[3].type_levels.clone()),
        (5, vec![5, 0])
    );
    assert!(checks(&start, &owners, &pays, &unpaid, &reports));
    let mut wrong = reports.clone();
    wrong[1].type_levels[1] = 0;
    assert!(
        !checks(&start, &owners, &pays, &unpaid, &wrong),
        "ham madde seviyesi"
    );
    let mut half = reports;
    (half[1].payouts, half[1].to_owner) = (250, 125);
    assert!(
        !checks(&start, &owners, &pays, &unpaid, &half),
        "ham madde payı"
    );
}

/// Ham madde tesisinin defteri de büyümeyi ve küçülmeyi izler: biten yapımın
/// seviyeleri ödeyenindir, kaldırma sırası aynıdır; gıda defteri değişmez.
#[test]
fn the_raw_ledger_follows_builds_and_removals() {
    let resize = |held: Holdings, r: CompanyReport, capacity: u64| {
        let mut owners = free();
        owners[0][RAW] = held;
        let mut now = locals();
        now[0].facilities[1].company.capacity = capacity;
        let mut reports = calm();
        reports[0][RAW] = r;
        let after = resized(&owners, (&reports, &now)).unwrap();
        assert!(check_ledgers((&owners, &after), (&reports, &now), 1).is_ok());
        assert_eq!(after[0][FOOD], owners[0][FOOD]);
        after[0][RAW].clone()
    };
    let paid = resize(forty(), report((2, Some(3)), 0, 0), 42);
    assert_eq!((paid.levels_of(3), paid.independent_levels()), (7, 25));
    let own = resize(forty(), report((2, None), 0, 0), 42);
    assert_eq!((own.levels_of(3), own.independent_levels()), (5, 27));
    let all = Holdings::independent(40)
        .unwrap()
        .transfer(1, 30)
        .unwrap()
        .transfer(3, 10)
        .unwrap();
    let shrunk = resize(all, report((0, None), 2, 0), 38);
    assert_eq!((shrunk.levels_of(1), shrunk.levels_of(3)), (28, 10));
    // Bağımsız seviye varken kaldırma önce bağımsızlardan.
    let first = resize(forty(), report((0, None), 2, 0), 38);
    let kept = (
        first.independent_levels(),
        first.levels_of(1),
        first.levels_of(3),
    );
    assert_eq!(kept, (23, 10, 5));
}

/// Ham madde tesisinin ödediği dış girdi de defterinden kurulur; kontrol sızan
/// verimi ve ham madde tutan ham madde tesisini bulur. Yapım parası ve
/// dağıtılamayan kalan ham madde tesisine gider.
#[test]
fn the_raw_facility_uses_the_same_money_paths() {
    let mut owners = free();
    owners[0][RAW] = forty();
    let rules = rules();
    let fresh = refresh(locals(), &owners, Some(&rules)).unwrap();
    assert_eq!(fresh[0].facilities[1].input_bps, 9_804);
    assert_eq!(fresh[0].facilities[0].input_bps, 10_000);
    assert!(check_owned(&fresh, &owners, Some(&rules), &Types::shipped()).is_ok());
    let mut leaked = fresh.clone();
    leaked[0].facilities[1].input_bps = 10_000;
    assert!(check_owned(&leaked, &owners, Some(&rules), &Types::shipped()).is_err());
    let mut stocked = fresh.clone();
    stocked[0].facilities[1].materials = vec![Materials { stock: 1, cost: 0 }];
    assert!(check_owned(&stocked, &owners, Some(&rules), &Types::shipped()).is_err());
    let grant = Grant {
        places: 2,
        money: 20,
        firm: 1,
    };
    let mut grants: Grants = std::array::from_fn(|_| vec![None; 2]);
    grants[2][RAW] = Some(grant);
    let given = give(locals(), &grants).unwrap();
    assert_eq!(given[2].facilities[1].company.grant, Some(grant));
    assert_eq!(given[2].facilities[0].company.grant, None);
    let reports: Reports = std::array::from_fn(|_| {
        vec![
            CompanyReport {
                payout: 10,
                ..report((0, None), 0, 0)
            };
            2
        ]
    });
    let mut left: Unpaid = std::array::from_fn(|_| vec![0; 2]);
    left[4][RAW] = 3;
    let (kept, told) = retain(locals(), reports, &left).unwrap();
    assert_eq!(
        kept[4].facilities[1].company.cash,
        locals()[4].facilities[1].company.cash + 3
    );
    assert_eq!((told[4][RAW].payout, told[4][FOOD].payout), (7, 10));
}

/// Devletin parasıyla biten seviyeler kamunundur; kaldırmada devlet, bağımsızlardan
/// sonra bir sahip olarak sıraya girer; kontrol bunu `Holdings` kullanmadan kurar.
#[test]
fn public_levels_follow_builds_and_removals() {
    let resize = |held: Holdings, r: CompanyReport, capacity: u64| {
        let mut owners = free();
        owners[0][0] = held;
        let mut now = locals();
        now[0].facilities[0].company.capacity = capacity;
        let mut plants = calm();
        plants[0][0] = r;
        let after = resized(&owners, (&plants, &now)).unwrap();
        let checked = check_ledgers((&owners, &after), (&plants, &now), 1).is_ok();
        (after[0][0].clone(), checked)
    };
    let public = CompanyReport {
        opened_public: true,
        ..report((2, None), 0, 0)
    };
    let (built, ok) = resize(forty(), public, 42);
    assert_eq!((built.public_levels(), built.independent_levels()), (2, 25));
    assert!(ok);
    // 1 bağımsız + firma 1: 10 + firma 3: 5 + kamu 10 → 3 kaldırma: bağımsız,
    // sonra en çok seviyeli iki sahip (firma 1 ve devlet) birer.
    let held = Holdings::independent(16)
        .and_then(|h| h.transfer(1, 10))
        .and_then(|h| h.transfer(3, 5))
        .and_then(|h| h.grown_public(10))
        .unwrap();
    let (shrunk, ok) = resize(held, report((0, None), 3, 0), 23);
    assert_eq!(
        (
            shrunk.levels_of(1),
            shrunk.public_levels(),
            shrunk.levels_of(3)
        ),
        (9, 9, 5)
    );
    assert!(ok);
}
