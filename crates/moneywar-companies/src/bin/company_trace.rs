//! Kanonik iz denetimi, iki kayıtlı takım:
//!
//! - **gıda** (`worlds/trace.json`): gönderilen oyun (`scenarios/food.json`), 50 oyun
//!   (10 senaryo + 40 geliştirme dünyası) × 2 kural takımı (firmalı, firmasız) × 500 ay.
//! - **ülke** (`worlds/trace-country.json`): ülke senaryosu (`scenarios/country.json`),
//!   10 senaryo × 2 kural takımı × 500 ay.
//!
//! ```text
//! nice -n 19 cargo run --release -j 6 -p moneywar-companies --bin company-trace -- check
//! ```
//!
//! - `check`: iki takımı da yeniden oynatır ve kayıtlarla karşılaştırır (en çok 6 iş
//!   parçacığı); önce gıda, sonra ülke.
//! - `record` / `record-country`: o takımın kaydını yazar. Yalnız iz biçimi ya da
//!   davranış bilerek değişince ve sebebi kanıtlanmışken kullanılır.
//! - `dump <oyun> <firms|firm_less|country-firms|country-firm_less> <ay> <dosya>`: bir
//!   oyunun iz metnini yazar (iki ağacın izini satır satır karşılaştırmak için).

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

use moneywar_companies::{
    CompanyRules,
    trace::{Game, RULE_SETS, country_games, country_rule_sets, games, rule_sets, trace_game},
};
use serde_json::{Value, json};

const RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/worlds/trace.json");
const COUNTRY_RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/worlds/trace-country.json");
const MONTHS: u32 = 500;
/// Hızlı alt küme (normal test): 10 senaryo, firmalı, 120 ay.
const QUICK_GAMES: usize = 10;
const QUICK_MONTHS: u32 = 120;
const THREADS: usize = 6;

/// Kayıtlı bir takım: adı, kayıt dosyası, oyunları ve kural takımları.
struct Set {
    name: &'static str,
    record: &'static str,
    games: Vec<Game>,
    rules: [CompanyRules; 2],
}

fn food_set() -> Result<Set, Box<dyn Error>> {
    Ok(Set {
        name: "İz",
        record: RECORD,
        games: games()?,
        rules: rule_sets()?,
    })
}

fn country_set() -> Result<Set, Box<dyn Error>> {
    Ok(Set {
        name: "Ülke izi",
        record: COUNTRY_RECORD,
        games: country_games()?,
        rules: country_rule_sets()?,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check") => check_all(),
        Some("record") => food_set().and_then(|set| record(&set)),
        Some("record-country") => country_set().and_then(|set| record(&set)),
        Some("dump") => dump(&args[1..]),
        _ => Err("kullanım: company-trace check | record | record-country | \
                  dump <oyun> <kurallar> <ay> <dosya>"
            .into()),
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
fn run(set: &Set, jobs: &[Job]) -> Result<Vec<String>, Box<dyn Error>> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![String::new(); jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(game, rules, months)) = jobs.get(at) else {
                        break;
                    };
                    let scenario = &set.games[game].scenario;
                    let hash = match trace_game(scenario, &set.rules[rules], months, false) {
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

fn quick_jobs(count: usize) -> Vec<Job> {
    (0..QUICK_GAMES.min(count))
        .map(|game| (game, 0, QUICK_MONTHS))
        .collect()
}

fn record(set: &Set) -> Result<bool, Box<dyn Error>> {
    let names: Vec<&str> = set.games.iter().map(|g| g.name.as_str()).collect();
    let start = Instant::now();
    let full = run(set, &full_jobs(names.len()))?;
    let quick = run(set, &quick_jobs(names.len()))?;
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
    fs::write(set.record, serde_json::to_string_pretty(&record)? + "\n")?;
    println!(
        "Kaydedildi: {} ({:.1} s)",
        set.record,
        start.elapsed().as_secs_f64()
    );
    Ok(true)
}

/// İki takım da; biri farklıysa başarısız.
fn check_all() -> Result<bool, Box<dyn Error>> {
    let food = check(&food_set()?)?;
    let country = check(&country_set()?)?;
    Ok(food && country)
}

fn check(set: &Set) -> Result<bool, Box<dyn Error>> {
    let record: Value = serde_json::from_str(&fs::read_to_string(set.record)?)?;
    let expected = record["games"].as_array().ok_or("kayıtta oyun yok")?;
    let names: Vec<&str> = set.games.iter().map(|g| g.name.as_str()).collect();
    if expected.len() != names.len() || record["months"] != MONTHS {
        return Err("kayıt bu oyun listesine ya da ay sayısına ait değil".into());
    }
    let start = Instant::now();
    let found = run(set, &full_jobs(names.len()))?;
    let mut same = 0;
    for (i, name) in names.iter().enumerate() {
        if expected[i]["name"] != *name {
            return Err(format!("kayıttaki {i}. oyun {name} değil").into());
        }
        for (at, rules) in RULE_SETS.iter().enumerate() {
            let (want, got) = (&expected[i][rules], &found[2 * i + at]);
            if want == got.as_str() {
                same += 1;
            } else {
                println!("FARKLI {name} {rules}: beklenen {want} bulunan {got}");
            }
        }
    }
    let total = found.len();
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "{}: {same}/{total} aynı ({MONTHS} ay, {seconds:.1} s)",
        set.name
    );
    Ok(same == total)
}

fn dump(args: &[String]) -> Result<bool, Box<dyn Error>> {
    let [game, rules, months, path] = args else {
        return Err(
            "dump <oyun> <firms|firm_less|country-firms|country-firm_less> <ay> <dosya>".into(),
        );
    };
    let (set, rules) = match rules.strip_prefix("country-") {
        Some(rules) => (country_set()?, rules),
        None => (food_set()?, rules.as_str()),
    };
    let game = (set.games.iter().find(|g| g.name == *game)).ok_or("böyle bir oyun yok")?;
    let at = (RULE_SETS.iter().position(|r| *r == rules)).ok_or("kurallar: firms | firm_less")?;
    let trace = trace_game(&game.scenario, &set.rules[at], months.parse()?, true)?;
    fs::write(path, trace.text().unwrap_or_default())?;
    println!("{:016x} {path}", trace.hash());
    Ok(true)
}
