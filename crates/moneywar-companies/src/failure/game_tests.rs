//! İflasın oyundaki yolu: firma 0'a baştan yenilen bir tesisin bütün seviyeleri
//! verilir; tesis zarar ettikçe payını ödeyemeyen firma batar, seviyeleri satılır,
//! bekleme sonunda yuvasına yeni firma kurulur.

use moneywar_society::Scenario;

use super::*;
use crate::{
    CompanyRules, FirmRules, History, MonthReport, Simulation, World, firm, holdings::Holdings,
};

const BANKRUPTCY: BankruptcyRules = BankruptcyRules {
    floor_bps: 10_000,
    found_wait_months: 12,
};

fn scenario() -> Scenario {
    Scenario::from_json(include_str!(
        "../../../moneywar-society/scenarios/baseline.json"
    ))
    .unwrap()
}

/// Ülke kuralları (pazar fiyatıyla), iflas kuralıyla ve verilen kura tohumuyla.
fn rules(seed: u64) -> CompanyRules {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/country.json")).unwrap();
    let firms = rules.firms.clone().map(|f| FirmRules {
        failure: Some(FailureRules {
            bankruptcy: Some(BANKRUPTCY),
        }),
        tie_seed: Some(seed),
        ..f
    });
    CompanyRules { firms, ..rules }
}

/// İlk altı ayda Marmara'nın en çok zarar eden tesisi.
fn loser(sim: &Simulation) -> usize {
    let h = sim.run(6).unwrap();
    let loss = |at: usize| -> i64 {
        (h.reports.iter())
            .map(|r| r.facilities[0][at].company.profit.min(0))
            .sum()
    };
    let count = h.reports[0].facilities[0].len();
    (0..count).min_by_key(|at| loss(*at)).unwrap()
}

/// Başlangıç dünyası; Marmara'nın `at` tesisinin bütün seviyeleri firma 0'ın ve
/// kasası 1.000 TL (zarar ayda 800–2.900 TL; tam kasayla 60 ayda batmıyor).
fn handed(sim: &Simulation, at: usize) -> World {
    let mut world = sim.start();
    let held = &world.owners[0][at];
    let all = held.independent_levels();
    world.owners[0][at] = held.transfer(0, all).unwrap();
    world.locals = firm::refresh(world.locals.clone(), &world.owners, sim.firm_rules()).unwrap();
    world.set_fund(0, 100_000);
    world
}

fn play(seed: u64, months: u32) -> (History, usize) {
    let sim = Simulation::new(&scenario(), &rules(seed)).unwrap();
    let at = loser(&sim);
    let mut worlds = vec![handed(&sim, at)];
    let mut reports = Vec::new();
    for _ in 0..months {
        let (next, report) = sim.step(worlds.last().unwrap()).unwrap();
        worlds.push(next);
        reports.push(report);
    }
    (History { worlds, reports }, at)
}

fn bankrupt_month(h: &History) -> Option<usize> {
    (h.reports.iter()).position(|r| r.firms[0].failure.bankrupt)
}

/// Firma kasasının ayı tutar ve bir ayın kapanışı sonrakinin açılışıdır.
fn check_books(h: &History) {
    for (m, r) in h.reports.iter().enumerate() {
        for f in &r.firms {
            let x = &f.failure;
            let into = [f.opening, f.kept, f.returned, x.founded];
            let out = [
                f.called,
                x.loss,
                x.lots_bought,
                f.invested,
                f.bought,
                f.excess,
                x.liquidated,
                f.closing,
            ];
            let sum = |v: &[u64]| v.iter().map(|n| u128::from(*n)).sum::<u128>();
            assert_eq!(sum(&into), sum(&out), "ay {}", m + 1);
        }
        let money = |r: &MonthReport| -> (u128, u128) {
            let plants = r.facilities.iter().flatten().map(|f| f.company.losses);
            let into: u128 = plants.clone().map(|l| u128::from(l.firms)).sum();
            let back: u128 = plants.map(|l| u128::from(l.recovered)).sum();
            let paid: u128 = r.firms.iter().map(|f| u128::from(f.failure.loss)).sum();
            let got: u128 = r
                .firms
                .iter()
                .map(|f| u128::from(f.failure.recovered))
                .sum();
            (into + back, paid + got)
        };
        let (a, b) = money(r);
        assert_eq!(a, b, "ay {}", m + 1);
    }
}

/// Yenilen tesisin bütün seviyelerini tutan firma payını ödeyemeyince batar; aynı
/// ay seviyeleri kalmaz, borcu açık artırma gelirinden ödenir, kalanı sahiplerine
/// gider; 12 ay sonra yuvasına başlangıç parasıyla yeni firma kurulur. Hesaplar
/// her ay tutar.
#[test]
fn a_firm_that_cannot_pay_goes_bankrupt_and_is_replaced() {
    let (h, at) = play(47, 60);
    let month = bankrupt_month(&h).expect("firma batmadı");
    let r = &h.reports[month];
    let f = &r.firms[0].failure;
    assert!(f.debt > 0 && !f.debts.is_empty());
    assert_eq!(r.firms[0].closing, 0);
    assert!(!f.lots.is_empty(), "seviyeleri satılmadı");
    let total: u32 = f.lots.iter().map(|l| l.levels).sum();
    assert_eq!(total, h.worlds[month].owners[0][at].levels_of(0));
    assert!(
        h.worlds[month + 1]
            .owners
            .iter()
            .flatten()
            .all(|l| !l.holds(0))
    );
    assert_eq!(
        f.lots.iter().map(|l| l.price).sum::<u64>(),
        f.recovered + f.remainder
    );
    assert_eq!(
        h.worlds[month + 1].fallen[0],
        Some(u32::try_from(month + 1).unwrap())
    );
    let founded = (h.reports.iter()).position(|r| r.firms[0].failure.founded > 0);
    let founded = founded.expect("yeni firma kurulmadı");
    assert!(founded >= month + 12);
    let start = rules(47).firms.unwrap().start_fund;
    assert_eq!(h.reports[founded].firms[0].failure.founded, start);
    assert_eq!(h.worlds[founded + 1].fallen[0], None);
    assert!((h.reports.iter()).all(|r| r.firms.iter().skip(1).all(|f| !f.failure.bankrupt)));
    check_books(&h);
    let codes = |m: usize| -> Vec<&str> {
        let prev = m.checked_sub(1).map(|p| &h.reports[p]);
        let events = crate::events(prev, &h.reports[m]).unwrap();
        events.iter().map(|e| e.kind.code()).collect()
    };
    let fell = codes(month);
    for code in ["firm.loss_share", "firm.bankrupt", "firm.auction"] {
        assert!(fell.contains(&code), "{code} yok");
    }
    assert!(codes(founded).contains(&"firm.founded"));
}

/// Aynı girdi aynı oyunu verir.
#[test]
fn the_same_game_is_played_the_same_way() {
    let (a, _) = play(47, 40);
    let (b, _) = play(47, 40);
    assert_eq!(a.reports, b.reports);
    assert_eq!(a.worlds, b.worlds);
}

/// Satıcının seviyeleri, alanın açık artırmadaki hâlinin dışında değişmez.
#[test]
fn handed_levels_keep_the_total() {
    let held = Holdings::independent(40).unwrap().transfer(3, 10).unwrap();
    let to_firm = held.handed(3, Buyer::Firm(1), 4).unwrap();
    assert_eq!((to_firm.levels_of(3), to_firm.levels_of(1)), (6, 4));
    let to_state = held.handed(3, Buyer::State, 10).unwrap();
    assert_eq!((to_state.public_levels(), to_state.holds(3)), (10, false));
    let back = held.handed(3, Buyer::Independent, 10).unwrap();
    assert!(back.is_independent() && back.total() == 40);
    assert!(held.handed(3, Buyer::Firm(3), 1).is_err());
    assert!(held.handed(3, Buyer::State, 11).is_err());
    assert!(held.handed(2, Buyer::State, 1).is_err());
}

/// Eşit teklifte kazananı tohumlu kura seçer: dört eşit verimli, eşit kasalı
/// firma, ölü firmanın Marmara'daki bir tesisteki seviyelerine aynı teklifi verir; ilk
/// partiyi kurası (`choose::draw`) en küçük olan alır ve ikinci teklifi (aynı
/// tutarı) öder. Tohum değişince kazanan değişebilir; numara sırası karar vermez.
#[test]
fn a_tie_at_the_auction_is_broken_by_the_seeded_draw() {
    let mut winners = Vec::new();
    for seed in [3, 47, 1_000] {
        let base = rules(seed);
        let firms = base.firms.clone().map(|f| FirmRules {
            input_bps: vec![9_100; 5],
            ..f
        });
        let sim = Simulation::new(&scenario(), &CompanyRules { firms, ..base }).unwrap();
        let mut world = sim.run(24).unwrap().worlds.pop().unwrap();
        let at = (0..world.owners[0].len())
            .find(|at| world.owners[0][*at].independent_levels() >= 8)
            .unwrap();
        let held = &world.owners[0][at];
        world.owners[0][at] = held.transfer(2, 8).unwrap();
        world.locals =
            firm::refresh(world.locals.clone(), &world.owners, sim.firm_rules()).unwrap();
        world.fallen[2] = Some(24);
        world.set_fund(2, 0);
        let (_, report) = sim.step(&world).unwrap();
        let lots = &report.firms[2].failure.lots;
        let here = lots.iter().find(|l| (l.region, l.plant) == (0, at));
        let first = here.expect("parti satılmadı");
        let kind = report.facilities[0][at].kind;
        let expected = [0, 1, 3, 4]
            .into_iter()
            .min_by_key(|f| crate::choose::draw(seed, 25, (*f, 0, kind)))
            .unwrap();
        assert_eq!(first.buyer, Buyer::Firm(expected), "tohum {seed}");
        assert!(first.price >= first.floor);
        winners.push(expected);
    }
    winners.dedup();
    assert!(
        winners.len() > 1,
        "tohum kazananı değiştirmedi: {winners:?}"
    );
}
