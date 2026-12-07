//! Girişimin parçaları: tahminin aritmetiği ve karakter farkları, aynı açığa
//! koşan iki firma, yaş sırası (kâr payı çalışan seviyelere, kaldırma en
//! yeniden), nakit kuralı, zarar payı gecikmesi (s37 P3 iflası).

use super::{
    Arrear, Book, Cohort, ForecastRules, Venture, arrears,
    forecast::{Desk, Site, gap, levels, required},
    policy::{Mind, propose},
    vintage,
};
use crate::{
    Debt, FirmReport, Holdings, Kind,
    moves::{
        gate::Reason,
        venture_gate::{Terms, validate_venture},
    },
};

const BOLD: ForecastRules = ForecastRules {
    trend_bps: 10_000,
    share_bps: 10_000,
    see_months: None,
};
const CAREFUL: ForecastRules = ForecastRules {
    trend_bps: 0,
    share_bps: 5_000,
    see_months: Some(0),
};
const PLAIN: ForecastRules = ForecastRules {
    trend_bps: 5_000,
    share_bps: 7_500,
    see_months: Some(3),
};

/// Bir tesis: 10 iş yerli seviye, 100 iş, 200 birim üretim (iş yeri başına 2
/// birim), açık 100 birim, talep 12 ayda +40.
fn site() -> Site {
    Site {
        region: 2,
        at: 0,
        kind: Kind::new(3).unwrap(),
        open: true,
        capacity: 120,
        level_places: 10,
        produced: 200,
        jobs: 100,
        level_cost: 50_000,
        level_profit: 5_000,
        level_spend: 4_000,
        chain: false,
        fixed: 100,
        delta: 40,
        reach: vec![(2, 0)],
    }
}

fn venture(firm: usize, levels: u32, month: u32) -> Venture {
    let s = site();
    Venture {
        firm,
        region: s.region,
        plant: s.at,
        kind: s.kind,
        levels,
        places: u64::from(levels) * s.level_places,
        cost: u64::from(levels) * s.level_cost,
        month,
        left: 12,
    }
}

#[test]
fn the_forecast_counts_the_gap_the_trend_and_the_seen_builds() {
    let s = site();
    let sites = [s.clone()];
    // A = 100 + 40 × 1 = 140 birim; seviye 20 birim → 7 seviye.
    assert_eq!(gap((&s, &sites), (0, BOLD, 20), &[]), 140);
    assert_eq!(levels(&s, 140, BOLD), 7);
    // Temkinli: eğilim yok, yarısı → ⌈100 × 0,5 ÷ 20⌉ = 3 seviye.
    assert_eq!(gap((&s, &sites), (0, CAREFUL, 20), &[]), 100);
    assert_eq!(levels(&s, 100, CAREFUL), 3);
    // Öbürü: 100 + 20 = 120, × 0,75 = 90 → ⌈4,5⌉ = 5.
    assert_eq!(levels(&s, gap((&s, &sites), (0, PLAIN, 20), &[]), PLAIN), 5);
    // Açık yoksa ya da üretim yoksa kurulmaz.
    assert_eq!(levels(&s, 0, BOLD), 0);
    assert_eq!(levels(&s, -5, BOLD), 0);
    let idle = Site { produced: 0, ..s };
    assert_eq!(levels(&idle, 100, BOLD), 0);
}

#[test]
fn characters_see_rival_builds_differently() {
    let s = site();
    let sites = [s.clone()];
    // Rakibin (firma 1) 19. ayda 3 seviyelik girişimi = 60 birim.
    let rival = [venture(1, 3, 19)];
    assert_eq!(
        gap((&s, &sites), (0, BOLD, 20), &rival),
        140,
        "atılgan görmez"
    );
    assert_eq!(
        gap((&s, &sites), (0, CAREFUL, 20), &rival),
        40,
        "temkinli hemen görür"
    );
    assert_eq!(
        gap((&s, &sites), (0, PLAIN, 20), &rival),
        120,
        "öbürü 3 ay sonra"
    );
    assert_eq!(gap((&s, &sites), (0, PLAIN, 22), &rival), 60);
    // Kendi girişimini herkes görür.
    let own = [venture(0, 3, 19)];
    assert_eq!(gap((&s, &sites), (0, BOLD, 20), &own), 80);
}

#[test]
fn payback_adds_the_build_months() {
    let s = site();
    assert_eq!(s.payback(12), Some(10 + 12));
    let loss = Site {
        level_profit: 0,
        ..s
    };
    assert_eq!(loss.payback(12), None);
}

fn desk(fund: u64) -> Desk {
    Desk {
        alive: true,
        fund,
        spendable: fund,
        installments: 0,
        worst_loss: 0,
        spend_share: 0,
    }
}

fn terms<'a>(
    sites: &'a [Site],
    desks: &'a [Desk],
    limit: &'a dyn Fn(usize, &Site) -> u32,
) -> Terms<'a> {
    Terms {
        month: 20,
        sites,
        desks,
        build_months: 12,
        margin_bps: 875,
        limit,
    }
}

#[test]
fn two_firms_chasing_one_gap_both_build() {
    let sites = [site()];
    let desks = [desk(10_000_000), desk(10_000_000)];
    let limit = |_: usize, _: &Site| 144;
    let t = terms(&sites, &desks, &limit);
    let book = Book::default();
    let mind = |plain| Mind {
        plain,
        careful: CAREFUL,
        taste: None,
        seed: 47,
    };
    // Aynı aydan: ikisi de ayın başındaki kitaba bakar, birbirini görmez.
    let first = propose(0, &mind(BOLD), (&book, &t), &[]);
    let second = propose(1, &mind(BOLD), (&book, &t), &first);
    assert_eq!(first.iter().map(|v| v.levels).sum::<u32>(), 7);
    assert_eq!(second.iter().map(|v| v.levels).sum::<u32>(), 7);
    // Gelecek ay temkinli rakiplerin süren girişimlerini görür ve kurmaz.
    let book = Book {
        ventures: first.iter().chain(&second).cloned().collect(),
        ..Book::default()
    };
    assert!(propose(1, &mind(CAREFUL), (&book, &t), &[]).is_empty());
    // Atılgan kendi girişimini görür, rakibinkini görmez: kalan açığı yine kurar.
    let again = propose(1, &mind(BOLD), (&book, &t), &[]);
    assert!(again.is_empty(), "kendi 7 seviyesi açığın tamamı");
    let only_rival = Book {
        ventures: first,
        ..Book::default()
    };
    assert_eq!(propose(1, &mind(BOLD), (&only_rival, &t), &[]).len(), 1);
}

#[test]
fn the_cash_rule_blocks_an_over_committed_venture() {
    let sites = [site()];
    let limit = |_: usize, _: &Site| 144;
    // Kasa 200.000: 3 seviye (150.000) kalan 50.000; gider payı 3 × 4.000,
    // en kötü zarar 20.000 → eşik 3 × max(20.000, 1.050) = 60.000 > 50.000.
    let tight = [Desk {
        worst_loss: 20_000,
        ..desk(200_000)
    }];
    let t = terms(&sites, &tight, &limit);
    assert_eq!(
        validate_venture(&venture(0, 3, 20), &t, &[]),
        Err(Reason::CashRule)
    );
    assert!(validate_venture(&venture(0, 2, 20), &t, &[]).is_ok());
    assert_eq!(
        validate_venture(&venture(0, 5, 20), &t, &[]),
        Err(Reason::CannotAfford)
    );
    let e = required(&tight[0], 12_000, 875);
    assert_eq!(e, 60_000);
    // Politika kuralı tutan en büyük sayıya iner.
    let mind = Mind {
        plain: BOLD,
        careful: CAREFUL,
        taste: None,
        seed: 1,
    };
    let chosen = propose(0, &mind, (&Book::default(), &t), &[]);
    assert_eq!(chosen.iter().map(|v| v.levels).collect::<Vec<_>>(), vec![2]);
}

#[test]
fn the_gate_rejects_wrong_ventures() {
    let sites = [site()];
    let desks = [desk(10_000_000)];
    let limit = |_: usize, _: &Site| 144;
    let t = terms(&sites, &desks, &limit);
    let ok = venture(0, 2, 20);
    assert!(validate_venture(&ok, &t, &[]).is_ok());
    assert_eq!(
        validate_venture(&ok, &t, std::slice::from_ref(&ok)),
        Err(Reason::AlreadyMoved)
    );
    let wrong_cost = Venture {
        cost: 1,
        ..ok.clone()
    };
    assert_eq!(
        validate_venture(&wrong_cost, &t, &[]),
        Err(Reason::StaleTerms)
    );
    let no_firm = Venture {
        firm: 3,
        ..ok.clone()
    };
    assert_eq!(validate_venture(&no_firm, &t, &[]), Err(Reason::NoSuchFirm));
    let short = |_: usize, _: &Site| 20;
    let t2 = terms(&sites, &desks, &short);
    assert_eq!(validate_venture(&ok, &t2, &[]), Err(Reason::BeyondLimits));
    let closed = [Site {
        capacity: 0,
        ..site()
    }];
    let t3 = terms(&closed, &desks, &limit);
    assert_eq!(validate_venture(&ok, &t3, &[]), Err(Reason::Closed));
}

fn cohort(firm: usize, levels: u32, month: u32) -> Cohort {
    Cohort {
        region: 2,
        plant: 0,
        firm,
        levels,
        month,
    }
}

/// 10 seviye: 4 bağımsız, firma 0'ın 2 eski + 2 girişim (ay 30), firma 1'in 2
/// girişimi (ay 40).
fn ledger() -> Holdings {
    Holdings::independent(10)
        .unwrap()
        .transfer(0, 4)
        .unwrap()
        .transfer(1, 2)
        .unwrap()
}

#[test]
fn profit_goes_to_working_levels_newest_idle_first() {
    let held = ledger();
    let cohorts = [cohort(0, 2, 30), cohort(1, 2, 40)];
    // 75 iş, seviye 10 yer → 8 çalışan seviye; boş 2 = firma 1'in kohortu.
    assert_eq!(vintage::working_levels(10, 75, 10), 8);
    let working = vintage::working(&held, &cohorts, 8).unwrap();
    assert_eq!(working.total(), 8);
    assert_eq!(working.levels_of(1), 0);
    assert_eq!(working.levels_of(0), 4);
    assert_eq!(working.independent_levels(), 4);
    // 55 iş → 6 çalışan: firma 1'in 2'si ve firma 0'ın girişiminin 2'si boş.
    let six = vintage::working(&held, &cohorts, 6).unwrap();
    assert_eq!((six.levels_of(0), six.levels_of(1)), (2, 0));
    // Hiç iş yoksa ya da kohort yoksa bütün defter (zarar bütün seviyelere).
    assert_eq!(vintage::working(&held, &cohorts, 0).unwrap(), held);
    assert_eq!(vintage::working(&held, &[], 6).unwrap(), held);
}

#[test]
fn removal_takes_the_newest_cohorts_first() {
    let was = ledger();
    let cohorts = [cohort(0, 2, 30), cohort(1, 2, 40)];
    // Bugünkü sıra 3 seviyeyi bağımsızlardan alırdı.
    let (legacy, _) = was.shrunk(3).unwrap();
    assert_eq!(legacy.independent_levels(), 1);
    let next = vintage::relabel(&was, &legacy, &cohorts, 3).unwrap();
    assert_eq!(next.levels_of(1), 0, "en yeni kohort önce gider");
    assert_eq!(next.levels_of(0), 3, "sonra firma 0'ın kohortundan 1");
    assert_eq!(next.independent_levels(), 4);
    assert!(vintage::is_relabel_right(
        &was,
        (&legacy, &next),
        &cohorts,
        3
    ));
    let (left, lost) = vintage::trim(&cohorts, 3);
    assert_eq!(left, vec![cohort(0, 1, 30)]);
    assert_eq!(lost, vec![(0, 1), (1, 2)]);
    // Kohortlardan fazlası bugünkü sırayla: 6 seviye → kohortlar 4, sonra 2 bağımsız.
    let (legacy6, _) = was.shrunk(6).unwrap();
    let next6 = vintage::relabel(&was, &legacy6, &cohorts, 6).unwrap();
    assert_eq!((next6.levels_of(0), next6.levels_of(1)), (2, 0));
    assert_eq!(next6.independent_levels(), 2);
    // Sahip kohortundan az seviyesi kalırsa kohort kısalır (açık artırma).
    let sold = Holdings::independent(10)
        .unwrap()
        .transfer(0, 4)
        .unwrap()
        .transfer(1, 1)
        .unwrap();
    assert_eq!(
        vintage::fit(&cohorts, &sold),
        vec![cohort(0, 2, 30), cohort(1, 1, 40)]
    );
}

fn book(closing: u64, debts: Vec<Debt>) -> FirmReport {
    FirmReport {
        opening: closing,
        levels: 0,
        type_levels: Vec::new(),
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
        failure: crate::FirmFailure {
            debts,
            ..crate::FirmFailure::default()
        },
        credit: crate::FirmCredit::default(),
    }
}

/// s37 P3, tohum 18 (atılgan): 17. ayda kasası 85 TL, zarar payı 164 TL; 79
/// TL ödenemedi ve firma battı. Gecikme kuralında borç olarak bekler; sonraki ay
/// kâr payıyla ödenir; `missed_months` ay ödenmezse batar.
#[test]
fn an_unpaid_loss_share_waits_as_an_arrear() {
    let debt = |amount| Debt {
        region: 6,
        plant: 4,
        amount,
    };
    let (next, paid, reports) =
        arrears::settle(&[], &[book(0, vec![debt(79)])], (&[true], &[1_000_000]), 3).unwrap();
    assert!(paid.is_empty());
    assert_eq!(next[0].owed, vec![debt(79)]);
    assert_eq!((next[0].missed, next[0].doomed), (1, false));
    assert_eq!(reports[0].owed, 79);
    // Gelecek ay 4.000 TL kâr payı geldi: borç ödenir, sayaç sıfırlanır.
    let (after, paid, _) =
        arrears::settle(&next, &[book(4_000, vec![])], (&[true], &[1_000_000]), 3).unwrap();
    assert_eq!(paid.iter().map(|p| p.amount).sum::<u64>(), 79);
    assert_eq!(after[0], Arrear::default());
    // Üç ay üst üste ödenmezse gelecek ay batar; borç varlığı aşarsa hemen.
    let mut state = next;
    for _ in 0..2 {
        state = arrears::settle(&state, &[book(0, vec![])], (&[true], &[1_000_000]), 3)
            .unwrap()
            .0;
    }
    assert_eq!((state[0].missed, state[0].doomed), (3, true));
    let poor = arrears::settle(&[], &[book(0, vec![debt(79)])], (&[true], &[50]), 3).unwrap();
    assert!(poor.0[0].doomed);
    // Batan firmanın gecikmesi silinir.
    let dead = arrears::settle(&state, &[book(0, vec![])], (&[false], &[0]), 3).unwrap();
    assert_eq!(dead.0[0], Arrear::default());
}
