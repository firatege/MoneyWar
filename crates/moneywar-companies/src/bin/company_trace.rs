//! Kanonik iz denetimi: 50 oyun (10 senaryo + 40 geliştirme dünyası) × 2 kural
//! takımı (firmalı, firmasız) × 500 ay. Beklenen karmalar `worlds/trace.json`'dadır.
//!
//! ```text
//! nice -n 19 cargo run --release -j 6 -p moneywar-companies --bin company-trace -- check
//! ```
//!
//! - `check`: 100 geçmişi yeniden oynatır ve kayıtla karşılaştırır (en çok 6 iş parçacığı).
//! - `record`: kaydı yazar. Yalnız iz biçimi değişince ve davranışın aynı
//!   olduğu başka yoldan kanıtlanmışken kullanılır.
//! - `dump <oyun> <firms|firm_less> <ay> <dosya>`: bir oyunun iz metnini yazar
//!   (iki ağacın izini satır satır karşılaştırmak için).

use std::{
    error::Error,
    fs,
    process::ExitCode,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

use moneywar_companies::trace::{RULE_SETS, games, rule_sets, trace_game};
use serde_json::{Value, json};

const RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/worlds/trace.json");
const MONTHS: u32 = 500;
/// Hızlı alt küme (normal test): 10 senaryo, firmalı, 120 ay.
const QUICK_GAMES: usize = 10;
const QUICK_MONTHS: u32 = 120;
const THREADS: usize = 6;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check") => check(),
        Some("record") => record(),
        Some("dump") => dump(&args[1..]),
        _ => Err(
            "kullanım: company-trace check | record | dump <oyun> <kurallar> <ay> <dosya>".into(),
        ),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Hata: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Bir iş: oyun sırası, kural takımı sırası, ay sayısı.
type Job = (usize, usize, u32);

/// İşleri en çok `THREADS` iş parçacığında çalıştırır; sonuçlar iş sırasıyla.
fn run(jobs: &[Job]) -> Result<Vec<String>, Box<dyn Error>> {
    let games = games()?;
    let rules = rule_sets()?;
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![String::new(); jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(game, set, months)) = jobs.get(at) else {
                        break;
                    };
                    let hash = match trace_game(&games[game].scenario, &rules[set], months, false) {
                        Ok(trace) => format!("{:016x}", trace.hash()),
                        Err(error) => format!("ERR {error}"),
                    };
                    if let Ok(mut all) = results.lock() {
                        all[at] = hash;
                    }
                }
            });
        }
    });
    Ok(results.into_inner().map_err(|_| "iş parçacığı çöktü")?)
}

fn full_jobs(count: usize) -> Vec<Job> {
    (0..count)
        .flat_map(|game| (0..RULE_SETS.len()).map(move |set| (game, set, MONTHS)))
        .collect()
}

fn quick_jobs() -> Vec<Job> {
    (0..QUICK_GAMES)
        .map(|game| (game, 0, QUICK_MONTHS))
        .collect()
}

fn record() -> Result<bool, Box<dyn Error>> {
    let names: Vec<String> = games()?.into_iter().map(|g| g.name).collect();
    let start = Instant::now();
    let full = run(&full_jobs(names.len()))?;
    let quick = run(&quick_jobs())?;
    if let Some(bad) = full.iter().chain(&quick).find(|h| h.starts_with("ERR")) {
        return Err(format!("oyun hata verdi: {bad}").into());
    }
    let games: Vec<Value> = (names.iter().enumerate())
        .map(
            |(i, name)| json!({ "name": name, "firms": full[2 * i], "firm_less": full[2 * i + 1] }),
        )
        .collect();
    let quick: Vec<Value> = (names.iter().zip(&quick))
        .map(|(name, hash)| json!({ "name": name, "firms": hash }))
        .collect();
    let record = json!({
        "months": MONTHS,
        "games": games,
        "quick_months": QUICK_MONTHS,
        "quick": quick,
    });
    fs::write(RECORD, serde_json::to_string_pretty(&record)? + "\n")?;
    println!(
        "Kaydedildi: {RECORD} ({:.1} s)",
        start.elapsed().as_secs_f64()
    );
    Ok(true)
}

fn check() -> Result<bool, Box<dyn Error>> {
    let record: Value = serde_json::from_str(&fs::read_to_string(RECORD)?)?;
    let expected = record["games"].as_array().ok_or("kayıtta oyun yok")?;
    let names: Vec<String> = games()?.into_iter().map(|g| g.name).collect();
    if expected.len() != names.len() || record["months"] != MONTHS {
        return Err("kayıt bu oyun listesine ya da ay sayısına ait değil".into());
    }
    let start = Instant::now();
    let found = run(&full_jobs(names.len()))?;
    let mut same = 0;
    for (i, name) in names.iter().enumerate() {
        if expected[i]["name"] != name.as_str() {
            return Err(format!("kayıttaki {i}. oyun {name} değil").into());
        }
        for (set, rules) in RULE_SETS.iter().enumerate() {
            let (want, got) = (&expected[i][rules], &found[2 * i + set]);
            if want == got.as_str() {
                same += 1;
            } else {
                println!("FARKLI {name} {rules}: beklenen {want} bulunan {got}");
            }
        }
    }
    let total = found.len();
    let seconds = start.elapsed().as_secs_f64();
    println!("İz: {same}/{total} aynı ({MONTHS} ay, {seconds:.1} s)");
    Ok(same == total)
}

fn dump(args: &[String]) -> Result<bool, Box<dyn Error>> {
    let [game, rules, months, path] = args else {
        return Err("dump <oyun> <firms|firm_less> <ay> <dosya>".into());
    };
    let games = games()?;
    let game = (games.iter().find(|g| g.name == *game)).ok_or("böyle bir oyun yok")?;
    let set = (RULE_SETS.iter().position(|r| r == rules)).ok_or("kurallar: firms | firm_less")?;
    let trace = trace_game(&game.scenario, &rule_sets()?[set], months.parse()?, true)?;
    fs::write(path, trace.text().unwrap_or_default())?;
    println!("{:016x} {path}", trace.hash());
    Ok(true)
}
