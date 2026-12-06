use std::{collections::BTreeSet, sync::OnceLock};

use moneywar_society::Scenario;

use super::*;
use crate::{Build, CompanyRules, Purchase, Refound, Simulation};

const COUNTRY: &str = include_str!("../../scenarios/country.json");
const TOGETHER: &str = include_str!("../../../moneywar-society/scenarios/together.json");
const MONTHS: u32 = 120;

/// Ülke senaryosunun kısa bir oyunu (`together`), testler arasında paylaşılır.
fn reports() -> &'static [MonthReport] {
    static REPORTS: OnceLock<Vec<MonthReport>> = OnceLock::new();
    REPORTS.get_or_init(|| play(&CompanyRules::from_json(COUNTRY).unwrap()))
}

/// Aynı oyun maliyet-artı fiyatla (pazar fiyatı ve ücret tepkisi yok): tesisin
/// kendi fiyat olayı (`facility.price`) yalnız bu kuralda çıkar.
fn cost_plus_reports() -> &'static [MonthReport] {
    static REPORTS: OnceLock<Vec<MonthReport>> = OnceLock::new();
    REPORTS.get_or_init(|| {
        play(&CompanyRules {
            market_price: None,
            wage_response: None,
            ..CompanyRules::from_json(COUNTRY).unwrap()
        })
    })
}

fn play(rules: &CompanyRules) -> Vec<MonthReport> {
    let scenario = Scenario::from_json(TOGETHER).unwrap();
    let history = Simulation::new(&scenario, rules)
        .unwrap()
        .run(MONTHS)
        .unwrap();
    history.reports().to_vec()
}

fn all_events() -> Vec<Vec<Event>> {
    let reports = reports();
    (0..reports.len())
        .map(|i| events(i.checked_sub(1).map(|p| &reports[p]), &reports[i]).unwrap())
        .collect()
}

fn of(list: &[Event], kind: EventKind) -> Vec<&Event> {
    list.iter().filter(|e| e.kind == kind).collect()
}

/// Kodlar eşsiz ve hepsi `grup.ad` biçiminde.
#[test]
fn kind_codes_are_unique() {
    let codes: BTreeSet<&str> = EventKind::ALL.iter().map(|k| k.code()).collect();
    assert_eq!(codes.len(), EventKind::ALL.len());
    assert!(codes.iter().all(|c| c.split('.').count() == 2));
}

/// Aynı kayıtlar aynı olayları aynı sırayla verir.
#[test]
fn events_are_deterministic() {
    assert_eq!(all_events(), all_events());
}

/// Her `Purchase`, `Build`, `Refound` ve gönderi tam bir olaydır.
#[test]
fn every_deal_and_route_is_one_event() {
    let reports = reports();
    for (report, list) in reports.iter().zip(all_events()) {
        assert!(list.iter().all(|e| e.month == report.society.month));
        assert_eq!(
            of(&list, EventKind::FirmPurchase).len(),
            report.purchases.len()
        );
        assert_eq!(of(&list, EventKind::FirmBuild).len(), report.builds.len());
        assert_eq!(of(&list, EventKind::Refound).len(), report.refounds.len());
        assert_eq!(of(&list, EventKind::Shipment).len(), report.routes.len());
        let foreign = report.foreign.as_ref().map_or(0, |f| f.routes.len());
        let abroad = of(&list, EventKind::Import).len() + of(&list, EventKind::Export).len();
        assert_eq!(abroad, foreign);
    }
}

fn sum(list: &[Event], kind: EventKind, field: impl Fn(&Event) -> Option<i64>) -> i128 {
    of(list, kind)
        .iter()
        .map(|e| i128::from(field(e).unwrap()))
        .sum()
}

/// Defter: gönderilerin, kâr paylarının ve gümrüğün toplamı ayın kaydıyla tutar.
#[test]
fn event_totals_match_the_books() {
    let reports = reports();
    let mut shipped = 0;
    for (i, (report, list)) in reports.iter().zip(all_events()).enumerate() {
        let facilities = report.facilities.iter().flatten();
        let materials: Vec<_> = facilities.clone().flat_map(|f| &f.materials).collect();
        let units: u64 = materials.iter().map(|m| m.imported).sum();
        let paid: u64 = materials.iter().map(|m| m.import_cost + m.freight).sum();
        assert_eq!(
            sum(&list, EventKind::Shipment, |e| e.units),
            i128::from(units)
        );
        assert_eq!(
            sum(&list, EventKind::Shipment, |e| e.amount),
            i128::from(paid)
        );
        shipped += units;

        let payouts: u64 = facilities.map(|f| f.company.payout).sum();
        assert_eq!(
            sum(&list, EventKind::Dividend, |e| e.amount),
            i128::from(payouts)
        );
        let firms: u64 = report.firms.iter().map(|f| f.payouts).sum();
        assert_eq!(
            sum(&list, EventKind::FirmDividend, |e| e.amount),
            i128::from(firms)
        );

        let trade = report.foreign.as_ref().unwrap();
        let tariffs = |kind| sum(&list, kind, |e| e.amount);
        assert_eq!(
            tariffs(EventKind::Import) + tariffs(EventKind::Export),
            i128::from(trade.import_tariffs + trade.export_tariffs)
        );
        let before = i
            .checked_sub(1)
            .map_or(0, |p| reports[p].foreign.as_ref().unwrap().treasury);
        let change = i128::from(trade.treasury) - i128::from(before);
        assert_eq!(sum(&list, EventKind::Treasury, |e| e.amount), change);
    }
    assert!(
        shipped > 0,
        "oyunda hiç gönderi yok; test bir şey denetlemiyor"
    );
}

/// Elle değiştirilmiş bir tesis kaydı (41. → 42. ay, bölge 1, girdili ilk
/// tesis) ve o tesisin olayları (gönderi, dış alım ve pazar fiyatı hariç).
fn edited_plant(reports: &[MonthReport]) -> (Vec<Event>, Kind) {
    let (prev, mut now) = (reports[40].clone(), reports[41].clone());
    let plant = (now.facilities[1].iter())
        .position(|f| !f.materials.is_empty())
        .unwrap();
    let mut before = prev.clone();
    let kind = now.facilities[1][plant].kind;
    let at = |r: &MonthReport| r.facilities[1].iter().position(|f| f.kind == kind).unwrap();
    let pb = at(&before);
    before.facilities[1][pb].company.decision = Decision::Steady;
    before.facilities[1][pb].company.wage = 1_000;
    before.facilities[1][pb].company.premium_bps = 500;
    let f = &mut now.facilities[1][plant];
    f.company = CompanyReport {
        decision: Decision::InputLimited,
        jobs_before: 40,
        jobs: 0,
        staff: 0,
        pay_decision: PayDecision::Raised,
        wage: 1_100,
        premium_bps: 900,
        price: 500,
        next_price: 540,
        unit_cost: 480,
        founding: 7_000,
        founding_firm: None,
        opened_places: 12,
        opened_for: Some(2),
        grant: 9_000,
        returned: 300,
        grant_firm: Some(2),
        closed_places: 4,
        scrapped: 11,
        payout: 0,
        profit: -5,
        closing_cash: 100,
        ..f.company.clone()
    };
    f.materials[0].missing = 6;
    f.materials[0].scrapped = 3;
    let good = f.materials[0].good;
    let skipped = [
        EventKind::Shipment,
        EventKind::Import,
        EventKind::MarketPrice,
    ];
    let here = (events(Some(&before), &now).unwrap().into_iter())
        .filter(|e| e.region == Some(1) && e.facility == Some(kind))
        .filter(|e| !skipped.contains(&e.kind))
        .collect();
    (here, good)
}

/// Fiyat olayından önceki ve sonraki olaylar, iki fiyat kuralında aynı.
const BEFORE_PRICE: [EventKind; 7] = [
    EventKind::Founded,
    EventKind::Grow,
    EventKind::GrantReturn,
    EventKind::InputLimited,
    EventKind::Fire,
    EventKind::Stop,
    EventKind::PayRaise,
];
const AFTER_PRICE: [EventKind; 5] = [
    EventKind::Shortage,
    EventKind::Shrink,
    EventKind::Scrap,
    EventKind::Scrap,
    EventKind::DividendWithheld,
];

/// Fiyattan önceki olayların alanları (iki kuralda aynı).
fn check_before_price(here: &[Event]) {
    assert_eq!(here[0].actor, Actor::Independent);
    assert_eq!(here[1].actor, Actor::Firm(2));
    assert_eq!((here[1].units, here[1].amount), (Some(12), Some(9_000)));
    assert_eq!(here[3].previous, Some("steady"));
    assert_eq!(
        (here[4].before, here[4].after, here[4].units),
        (Some(40), Some(0), Some(40))
    );
    assert_eq!(here[4].reason, Some("input_limited"));
    let raise = &here[6];
    assert_eq!((raise.price, raise.amount), (Some(1_000), Some(1_100)));
    assert_eq!((raise.before, raise.after), (Some(500), Some(900)));
}

/// Fiyattan sonraki olayların alanları; `after` fiyat olayından sonraki ilk
/// olayın sırası.
fn check_after_price(here: &[Event], after: usize, good: Kind) {
    assert_eq!((here[after].good, here[after].units), (Some(good), Some(6)));
    let scrap = &here[after + 3];
    assert_eq!((scrap.good, scrap.units), (Some(good), Some(3)));
    assert_eq!(here[after + 4].before, Some(-5));
}

/// Bir tesisin kadro, maaş, fiyat, büyüme ve kâr payı olayları elle değiştirilmiş
/// bir kayıttan; maliyet-artı fiyatta tesisin fiyatı `facility.price` olur.
#[test]
fn facility_changes_become_events() {
    let (here, good) = edited_plant(cost_plus_reports());
    let kinds: Vec<EventKind> = here.iter().map(|e| e.kind).collect();
    let expected = [&BEFORE_PRICE[..], &[EventKind::Price], &AFTER_PRICE[..]].concat();
    assert_eq!(kinds, expected);
    check_before_price(&here);
    assert_eq!(
        (here[7].before, here[7].after, here[7].extra),
        (Some(500), Some(540), Some(480))
    );
    check_after_price(&here, 8, good);
}

/// Aynı değişiklik pazar fiyatında: fiyatı pazar koyar, tesisin fiyatı olay
/// olmaz; pazarın fiyatı değişince `market.price` olayı önceki ve yeni fiyatı,
/// hedefi, bazı, arzı ve talebi taşır.
#[test]
fn facility_changes_become_events_under_market_price() {
    let reports = reports();
    assert!(!reports[41].prices.is_empty(), "pazar fiyatı kapalı");
    let (here, good) = edited_plant(reports);
    let kinds: Vec<EventKind> = here.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [&BEFORE_PRICE[..], &AFTER_PRICE[..]].concat());
    check_before_price(&here);
    check_after_price(&here, 7, good);

    let mut now = reports[41].clone();
    let p = &mut now.prices[0];
    p.next_price = p.price + 40;
    let p = now.prices[0];
    let list = events(Some(&reports[40]), &now).unwrap();
    let market = (of(&list, EventKind::MarketPrice).into_iter())
        .find(|e| e.region == Some(p.region) && e.good == Some(p.good))
        .unwrap();
    assert_eq!(
        (market.actor, market.facility),
        (Actor::Facility, Some(p.good))
    );
    let price = |v: u64| Some(i64::try_from(v).unwrap());
    assert_eq!(
        (market.before, market.after),
        (price(p.price), price(p.next_price))
    );
    assert_eq!(
        (market.price, market.extra),
        (price(p.target), price(p.base))
    );
    assert_eq!(
        (market.units, market.amount),
        (price(p.supply), price(p.demand))
    );
}

#[test]
fn decision_states_have_their_own_kinds() {
    let reports = reports();
    let (prev, now) = (&reports[40], &reports[41]);
    let kind = now.facilities[2][0].kind;
    let with = |decision, pay| {
        let mut next = now.clone();
        next.facilities[2][0].company.decision = decision;
        next.facilities[2][0].company.pay_decision = pay;
        let mut before = prev.clone();
        let at = before.facilities[2]
            .iter()
            .position(|f| f.kind == kind)
            .unwrap();
        before.facilities[2][at].company.decision = Decision::Steady;
        let list = events(Some(&before), &next).unwrap();
        (list.into_iter())
            .filter(|e| e.region == Some(2) && e.facility == Some(kind))
            .map(|e| e.kind)
            .collect::<Vec<_>>()
    };
    let steady = PayDecision::Steady;
    assert!(with(Decision::Closed, steady).contains(&EventKind::Close));
    assert!(with(Decision::Idle, steady).contains(&EventKind::Idle));
    assert!(with(Decision::Hiring, steady).contains(&EventKind::Decision));
    assert!(!with(Decision::Steady, steady).contains(&EventKind::Decision));
    assert!(with(Decision::Steady, PayDecision::LoweredForLosses).contains(&EventKind::PayCut));
    assert!(with(Decision::Steady, PayDecision::Restored).contains(&EventKind::PayRestore));
    assert!(!with(Decision::Steady, PayDecision::AtLimit).contains(&EventKind::PayCut));
}

/// Firmaların anlaşmaları alanlarıyla yazılır; yeniden kuruluşta parayı
/// getiren firma ya da bağımsızlardır.
#[test]
fn deals_become_events() {
    let mut now = reports()[41].clone();
    let kind = now.facilities[3][0].kind;
    now.purchases = vec![Purchase {
        firm: 1,
        region: 3,
        plant: 0,
        kind,
        levels: 2,
        total: 6,
        worth: 50_000,
        price: 20_000,
        gain: 900,
        payback: 23,
        from_state: false,
    }];
    now.builds = vec![Build {
        firm: 4,
        region: 3,
        plant: 0,
        kind,
        levels: 1,
        places: 10,
        cost: 30_000,
        gain: 800,
        payback: 40,
    }];
    let refound = Refound {
        firm: None,
        region: 3,
        plant: 0,
        kind,
        levels: 1,
        places: 10,
        sales: 70,
        price: 400,
        jobs: 9,
        profit: 600,
        construction: 8_000,
        start_cash: 2_000,
        money: 10_000,
        waited: 3,
    };
    now.refounds = vec![
        refound.clone(),
        Refound {
            firm: Some(0),
            ..refound
        },
    ];
    let list = events(None, &now).unwrap();
    let firsts: Vec<(EventKind, Actor, Option<i64>)> = (list.iter().take(4))
        .map(|e| (e.kind, e.actor, e.amount))
        .collect();
    assert_eq!(
        firsts,
        [
            (EventKind::FirmPurchase, Actor::Firm(1), Some(20_000)),
            (EventKind::FirmBuild, Actor::Firm(4), Some(30_000)),
            (EventKind::Refound, Actor::Independent, Some(10_000)),
            (EventKind::Refound, Actor::Firm(0), Some(10_000)),
        ]
    );
    assert_eq!(
        (list[0].units, list[0].after, list[0].before),
        (Some(2), Some(6), Some(50_000))
    );
    assert_eq!(list[1].units, Some(10));
}

/// Kayıtların gerçek oyunda çıkan olay kodları.
fn seen_codes(reports: &[MonthReport]) -> BTreeSet<&'static str> {
    (0..reports.len())
        .flat_map(|i| events(i.checked_sub(1).map(|p| &reports[p]), &reports[i]).unwrap())
        .map(|e| e.kind.code())
        .collect()
}

/// Her iki fiyat kuralında çıkması beklenen kodlar.
const COMMON_CODES: [&str; 6] = [
    "facility.hire",
    "facility.fire",
    "trade.shipment",
    "foreign.import",
    "state.treasury",
    "facility.dividend",
];

/// Kısa gerçek oyunda kadro, fiyat, gönderi, dış ticaret ve hazine olayları
/// gerçekten çıkar; maliyet-artı fiyatta fiyat olayı tesisten gelir.
#[test]
fn a_real_game_produces_the_common_kinds() {
    let seen = seen_codes(cost_plus_reports());
    for code in COMMON_CODES.iter().chain(&["facility.price"]) {
        assert!(seen.contains(code), "{code} yok: {seen:?}");
    }
    assert!(!seen.contains("market.price"), "{seen:?}");
}

/// Aynı oyun pazar fiyatında: fiyat olayı pazardan gelir (`market.price`),
/// tesisin kendi fiyat olayı çıkmaz.
#[test]
fn a_real_game_produces_the_common_kinds_under_market_price() {
    let seen = seen_codes(reports());
    for code in COMMON_CODES.iter().chain(&["market.price"]) {
        assert!(seen.contains(code), "{code} yok: {seen:?}");
    }
    assert!(!seen.contains("facility.price"), "{seen:?}");
}

/// İlk ayda karar değişimi yazılmaz: kapalı başlayan tesis kapanmış sayılmaz.
#[test]
fn the_first_month_has_no_decision_changes() {
    let first = &all_events()[0];
    let closed_at_start = (reports()[0].facilities.iter().flatten())
        .filter(|f| f.company.decision == Decision::Closed)
        .count();
    assert!(
        closed_at_start > 0,
        "ülke senaryosunda kapalı başlayan tesis yok"
    );
    let changes = [
        EventKind::Close,
        EventKind::Decision,
        EventKind::Idle,
        EventKind::InputLimited,
    ];
    assert!(first.iter().all(|e| !changes.contains(&e.kind)));
}
