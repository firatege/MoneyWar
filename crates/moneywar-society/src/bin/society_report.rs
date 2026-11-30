//! Toplum raporu: senaryoları oynatır, HTML ve JSON yazar.
//!
//! ```text
//! cargo run -p moneywar-society --bin society-report -- --scenario all --steps 500
//! ```

use std::{env, error::Error, fs, path::Path, process::ExitCode};

use moneywar_society::{Comparison, History, MAX_STEPS, Scenario, render_html, run};

/// Çalıştırılabilen senaryolar derlemeye gömülüdür; dışarıdan dosya okunmaz.
const SCENARIOS: [(&str, &str); 10] = [
    ("crisis", include_str!("../../scenarios/crisis.json")),
    (
        "price-crisis",
        include_str!("../../scenarios/price_crisis.json"),
    ),
    ("baseline", include_str!("../../scenarios/baseline.json")),
    ("growing", include_str!("../../scenarios/growing.json")),
    ("aging", include_str!("../../scenarios/aging.json")),
    ("craft", include_str!("../../scenarios/craft.json")),
    ("mixed", include_str!("../../scenarios/mixed.json")),
    ("away", include_str!("../../scenarios/away.json")),
    ("migration", include_str!("../../scenarios/migration.json")),
    ("together", include_str!("../../scenarios/together.json")),
];

const ALL: &str = "all";
const DEFAULT_STEPS: u32 = 500;
const OUTPUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/society");
const USAGE: &str = "Kullanım: society-report [--scenario all|crisis|price-crisis|baseline|growing|aging|craft|mixed|away|migration|together] [--steps 1-6000]";

#[derive(Debug, PartialEq, Eq)]
struct Options {
    scenario: String,
    steps: u32,
}

fn main() -> ExitCode {
    match parse(env::args().skip(1))
        .and_then(|o| generate(&o, Path::new(OUTPUT_DIR)).map_err(|e| e.to_string()))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Hata: {message}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        scenario: ALL.to_string(),
        steps: DEFAULT_STEPS,
    };
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} için değer yok"))?;
        options = match flag.as_str() {
            "--scenario" if value == ALL || SCENARIOS.iter().any(|(id, _)| *id == value) => {
                Options {
                    scenario: value,
                    ..options
                }
            }
            "--scenario" => return Err(format!("bilinmeyen senaryo: {value}")),
            "--steps" => Options {
                steps: value
                    .parse()
                    .ok()
                    .filter(|n| (1..=MAX_STEPS).contains(n))
                    .ok_or_else(|| format!("adım sayısı 1–{MAX_STEPS} olmalı: {value}"))?,
                ..options
            },
            _ => return Err(format!("bilinmeyen seçenek: {flag}")),
        };
    }
    Ok(options)
}

fn generate(options: &Options, dir: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(dir)?;

    let mut runs: Vec<(Scenario, History)> = Vec::new();
    let mut crises: Vec<Comparison> = Vec::new();
    for (id, json) in SCENARIOS {
        if options.scenario != ALL && options.scenario != id {
            continue;
        }
        let scenario = Scenario::from_json(json)?;
        // Olaylı senaryolar, krizsiz eşleriyle birlikte gösterilir.
        if !scenario.events.is_empty() {
            let comparison = Comparison::run(&scenario, options.steps)?;
            write_history(dir, id, comparison.shock())?;
            write_history(dir, &format!("{id}-control"), comparison.control())?;
            println!(
                "{}: krizli {}, krizsiz {} kişi",
                scenario.name,
                comparison.shock().last().total(),
                comparison.control().last().total()
            );
            crises.push(comparison);
            continue;
        }
        let history = run(&scenario, options.steps)?;
        write_history(dir, id, &history)?;
        println!(
            "{}: {} → {} kişi",
            scenario.name,
            history.first().total(),
            history.last().total()
        );
        runs.push((scenario, history));
    }

    let path = dir.join("report.html");
    fs::write(&path, render_html(&runs, &crises))?;
    println!("Rapor: {}", path.canonicalize()?.display());
    Ok(())
}

fn write_history(dir: &Path, name: &str, history: &History) -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_vec(history)?;
    fs::write(dir.join(format!("{name}.json")), json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Options, String> {
        parse(args.iter().map(ToString::to_string))
    }

    #[test]
    fn defaults_run_every_scenario_for_a_full_season() {
        let o = parse_args(&[]).unwrap();
        assert_eq!((o.scenario.as_str(), o.steps), (ALL, DEFAULT_STEPS));
    }

    #[test]
    fn reads_options() {
        let o = parse_args(&["--steps", "24", "--scenario", "aging"]).unwrap();
        assert_eq!((o.scenario.as_str(), o.steps), ("aging", 24));
    }

    #[test]
    fn writes_only_the_selected_scenario_and_the_report() {
        let dir = env::temp_dir().join(format!("society-report-{}", std::process::id()));
        let options = parse_args(&["--scenario", "aging", "--steps", "12"]).unwrap();
        generate(&options, &dir).unwrap();

        let html = fs::read_to_string(dir.join("report.html")).unwrap();
        let json = fs::read(dir.join("aging.json")).unwrap();
        let has_baseline = dir.join("baseline.json").exists();
        fs::remove_dir_all(&dir).unwrap();

        let history: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert_eq!(history["states"].as_array().unwrap().len(), 13);
        assert_eq!(history["reports"].as_array().unwrap().len(), 12);
        assert!(html.contains("Yaşlanan") && !html.contains("Dengeli"));
        assert!(!has_baseline);
    }

    #[test]
    fn rejects_bad_options() {
        for args in [
            &["--steps"][..],
            &["--steps", "0"],
            &["--steps", "6001"],
            &["--steps", "-1"],
            &["--scenario", "../../etc/passwd"],
            &["--bilinmeyen", "1"],
        ] {
            assert!(parse_args(args).is_err(), "{args:?}");
        }
    }
}
