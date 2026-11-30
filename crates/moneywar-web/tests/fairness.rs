//! Adil yarış — firmanın ID'si kazananı belirlememeli.
//!
//! Firmalar aynı sermayeyle başlar; aralarındaki tek sabit fark `PlayerId`.
//! ID ile sezon sonu sırası arasında ilişki varsa motor ya da AI bir yerde
//! "ilk gelen alır" diyor demektir. Bulunduğunda ilk 5 firma sezonların
//! %90'ını kazanıyordu (Spearman +0,52); sebep atıl fabrika devralma
//! kuyruğu ile `ID % 3`'e bağlı ilk üründü.
//!
//! Seed'ler sabit: test deterministik, rastgele kırılmaz.

// İstatistikler için: sayılar f64'ün kesin tuttuğu aralığın çok altında.
#![allow(clippy::cast_precision_loss)]

use std::thread;

use moneywar_domain::{NpcKind, PlayerId, Tick};
use moneywar_engine::{LogEvent, advance_tick, rng_for, score_player};
use moneywar_npc::{BrainPool, decide_all_npcs};
use moneywar_web::world::new_season;
use moneywar_web::{DIFFICULTY, SEASON_TICKS};

/// Hızlı testin sezon sayısı. Sezon başına ρ'nun sapması ~0,28 → 24 sezonda
/// standart hata ~0,06.
const QUICK_SEASONS: u64 = 24;
/// ~4 standart hata: adil oyunda kırılmaz, eski hâli (+0,52) kesin yakalar.
const QUICK_MAX_ABS_RHO: f64 = 0.25;

const FULL_SEASONS: u64 = 240;
/// Kabul ölçütü: ilk 5'in birincilik payı %50 ± 7.
const FULL_MAX_SHARE_GAP: f64 = 0.07;
/// Anlamlılık sınırı (standart hata cinsinden).
const FULL_MAX_Z: f64 = 2.0;

struct Outcome {
    /// Sanayici `PnL`'i, ID sırasında.
    pnl: Vec<i64>,
    household_pnl: f64,
    produced: u32,
    bankruptcies: u32,
}

fn play(seed: u64) -> Outcome {
    let mut state = new_season(seed);
    let mut brains = BrainPool::default();
    let (mut produced, mut bankruptcies) = (0, 0);
    for t in 1..=SEASON_TICKS {
        let tick = Tick::new(t);
        let mut rng = rng_for(state.room_id, tick);
        let cmds = decide_all_npcs(&state, &mut rng, tick, DIFFICULTY, &mut brains);
        let (next, report) = advance_tick(&state, &cmds).expect("tick ilerlemeli");
        state = next;
        for entry in &report.entries {
            match entry.event {
                LogEvent::ProductionCompleted { .. } => produced += 1,
                LogEvent::FirmBankrupt { .. } => bankruptcies += 1,
                _ => {}
            }
        }
    }
    let pnl_of = |kind: NpcKind| -> Vec<i64> {
        let ids: Vec<PlayerId> = state
            .players
            .iter()
            .filter(|(_, p)| p.npc_kind == Some(kind))
            .map(|(id, _)| *id)
            .collect();
        ids.iter()
            .map(|id| score_player(&state, *id).total.as_cents())
            .collect()
    };
    let households = pnl_of(NpcKind::Alici);
    Outcome {
        pnl: pnl_of(NpcKind::Sanayici),
        household_pnl: households.iter().sum::<i64>() as f64 / households.len() as f64 / 100.0,
        produced,
        bankruptcies,
    }
}

fn play_many(first_seed: u64, seasons: u64) -> Vec<Outcome> {
    // Çekirdeklerin yarısı: test koşarken makine kullanılabilir kalsın.
    let workers = thread::available_parallelism().map_or(2, |n| (n.get() as u64 / 2).max(1));
    let handles: Vec<_> = (0..workers)
        .map(|w| {
            thread::spawn(move || {
                (0..seasons)
                    .filter(|i| i % workers == w)
                    .map(|i| play(first_seed + i * 7_919))
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    handles
        .into_iter()
        .flat_map(|h| h.join().expect("sezon paniklememeli"))
        .collect()
}

/// Firmalar `PnL`'e göre (büyükten küçüğe) — değerler ID sırasındaki konum.
fn ranking(pnl: &[i64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..pnl.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse(pnl[*i]));
    order
}

/// ID sırası ile kâr sırası arasındaki Spearman katsayısı (0 = ilişki yok).
fn spearman(pnl: &[i64]) -> f64 {
    let n = pnl.len() as f64;
    let d2: f64 = ranking(pnl)
        .iter()
        .enumerate()
        .map(|(rank, id)| (rank as f64 - *id as f64).powi(2))
        .sum();
    1.0 - 6.0 * d2 / (n * (n * n - 1.0))
}

/// (ortalama, standart hata).
fn mean_and_error(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, (var / n).sqrt())
}

#[test]
fn firm_id_does_not_predict_final_rank() {
    let rhos: Vec<f64> = play_many(0x00FA_1200, QUICK_SEASONS)
        .iter()
        .map(|o| spearman(&o.pnl))
        .collect();
    let (rho, _) = mean_and_error(&rhos);
    assert!(
        rho.abs() < QUICK_MAX_ABS_RHO,
        "firma ID'si sıralamayı belirliyor: ρ = {rho:+.3} (sınır ±{QUICK_MAX_ABS_RHO})"
    );
}

/// Kabul ölçümü: `cargo test -p moneywar-web --release --test fairness -- --ignored --nocapture`
#[test]
#[ignore = "240 sezon — elle, release modda koşulur"]
fn full_fairness_acceptance() {
    let outcomes = play_many(0x0BAD_5EED, FULL_SEASONS);
    let n = outcomes.len() as f64;
    let firms = outcomes[0].pnl.len();

    let mut wins = vec![0u32; firms];
    for o in &outcomes {
        wins[ranking(&o.pnl)[0]] += 1;
    }
    let first_half = f64::from(wins[..firms / 2].iter().sum::<u32>()) / n;
    let rhos: Vec<f64> = outcomes.iter().map(|o| spearman(&o.pnl)).collect();
    let (rho, err) = mean_and_error(&rhos);
    let avg = |f: fn(&Outcome) -> f64| mean_and_error(&outcomes.iter().map(f).collect::<Vec<_>>());

    println!("birincilikler (ID sırası): {wins:?}");
    println!(
        "ilk yarının payı %{:.1} | ρ {rho:+.3} ±{err:.3}",
        first_half * 100.0
    );
    println!("üretim {:.0?}", avg(|o| f64::from(o.produced)));
    println!("iflas {:.2?}", avg(|o| f64::from(o.bankruptcies)));
    println!("hane kârı {:.0?}", avg(|o| o.household_pnl));

    assert!(
        (first_half - 0.5).abs() <= FULL_MAX_SHARE_GAP,
        "pay adil aralık dışında"
    );
    assert!(
        rho.abs() <= FULL_MAX_Z * err,
        "ID ile sıralama arasında anlamlı ilişki var"
    );
}
