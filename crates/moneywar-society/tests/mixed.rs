//! Farklı başlayan bölgeler: başka bölgede çalışmanın sebebi burada oluşur.

use moneywar_society::{History, Job, Region, Scenario, run};

const STEPS: u32 = 500;
/// En yüksek ve en düşük işsizlik arasındaki en küçük fark.
const MIN_UNEMPLOYMENT_GAP_BPS: u64 = 500;

fn mixed() -> Scenario {
    Scenario::from_json(include_str!("../scenarios/mixed.json")).unwrap()
}

fn unemployment(h: &History, month: usize) -> [u64; Region::COUNT] {
    Region::ALL.map(|r| h.states()[month].labor(r).unemployment_bps())
}

#[test]
fn every_region_starts_differently() {
    let s = mixed();
    for (i, a) in s.regions.iter().enumerate() {
        for b in &s.regions[i + 1..] {
            assert_ne!(a, b);
        }
    }
    assert!(s.events.is_empty());
}

#[test]
fn job_gap_between_regions_lasts() {
    let h = run(&mixed(), STEPS).unwrap();
    for month in 12..=STEPS as usize {
        let all = unemployment(&h, month);
        let (low, high) = (all.iter().min().unwrap(), all.iter().max().unwrap());
        assert!(
            high - low >= MIN_UNEMPLOYMENT_GAP_BPS,
            "ay {month}: {all:?}"
        );
    }
}

/// Fark, çökmüş bir bölgeden gelmemeli.
#[test]
fn no_region_collapses() {
    let h = run(&mixed(), STEPS).unwrap();
    for month in 12..=STEPS as usize {
        let all = unemployment(&h, month);
        assert!(
            all.iter().all(|u| (200..=2_500).contains(u)),
            "ay {month}: {all:?}"
        );
    }
    for region in Region::ALL {
        let people = |m: usize| h.states()[m].region(region).total();
        let (start, end) = (people(0), people(STEPS as usize));
        assert!(
            start.abs_diff(end) * 100 <= start * 30,
            "{}: {start} → {end}",
            region.name()
        );
    }
}

/// Gidilecek bölgede yüksek ücretli boş iş, kalınan yerde işsiz olmalı.
#[test]
fn best_paid_region_has_open_jobs_for_the_worst_hit_one() {
    let s = mixed();
    let h = run(&s, STEPS).unwrap();
    let general = Job::General as usize;
    for month in [12, 120, 240, 500] {
        let all = unemployment(&h, month);
        let worst = (0..Region::COUNT).max_by_key(|i| all[*i]).unwrap();
        let best = (0..Region::COUNT).min_by_key(|i| all[*i]).unwrap();
        let wages = |i: usize| s.regions[i].economy.wages[general];
        assert!(wages(best) > wages(worst));
        let labor = &h.reports()[month - 1].labor;
        assert!(labor[best].vacancies[general] > labor[worst].vacancies[general]);
        assert!(h.states()[month].labor(Region::ALL[worst]).unemployed[0] > 0);
    }
}
