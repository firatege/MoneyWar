//! Şirket raporu: hazır senaryoları oynatır ve tek bir HTML dosyası yazar.
//!
//! ```text
//! cargo run --release -p moneywar-companies --bin company-report
//! ```

use std::{error::Error, fs, path::Path, process::ExitCode};

use moneywar_companies::{FoodRules, Section, Simulation, render_html};
use moneywar_society::{Event, Job, Region, Scenario, Supply};

const BASELINE: &str = include_str!("../../../moneywar-society/scenarios/baseline.json");
const TOGETHER: &str = include_str!("../../../moneywar-society/scenarios/together.json");
const AGING: &str = include_str!("../../../moneywar-society/scenarios/aging.json");
const RULES: &str = include_str!("../../scenarios/food.json");
const OUTPUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/companies");

const SEASON: u32 = 500;
const CENTURY: u32 = 1_200;

fn main() -> ExitCode {
    match generate(Path::new(OUTPUT_DIR)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Hata: {error}");
            ExitCode::FAILURE
        }
    }
}

fn generate(dir: &Path) -> Result<(), Box<dyn Error>> {
    let sections = [together()?, worker_shortage()?, bad_harvest()?, aging()?];
    fs::create_dir_all(dir)?;
    let path = dir.join("report.html");
    fs::write(&path, render_html(&sections))?;
    println!("Rapor: {}", path.canonicalize()?.display());
    Ok(())
}

fn section(
    title: &'static str,
    text: &'static str,
    regions: &[Region],
    scenario: &Scenario,
    months: u32,
) -> Result<Section, Box<dyn Error>> {
    let simulation = Simulation::new(scenario, &FoodRules::from_json(RULES)?)?;
    Ok(Section {
        title,
        text,
        regions: regions.to_vec(),
        history: simulation.run(months)?,
        control: simulation.control(months)?,
    })
}

fn together() -> Result<Section, Box<dyn Error>> {
    section(
        "Bütün sistemler birlikte, krizsiz",
        "Göç, başka bölgede çalışma, eğitim ve zanaat açık. Yedi bölgenin de kendi şirketi var.",
        &Region::ALL,
        &Scenario::from_json(TOGETHER)?,
        SEASON,
    )
}

fn worker_shortage() -> Result<Section, Box<dyn Error>> {
    let mut event = Event::new("İş artışı", Some(Region::Ege), 61, 84);
    event.posts_bps[Job::General as usize] = 13_000;
    let scenario = Scenario {
        events: vec![event],
        ..Scenario::from_json(BASELINE)?
    };
    section(
        "Ege'de 2 yıl işçi kıtlığı",
        "61–84. aylarda diğer genel işler %30 artıyor. Şirket önce maaşı artırıyor, kıtlık bitince yavaşça geri indiriyor. Bu bölümde göç, eğitim ve zanaat kapalı.",
        &[Region::Ege],
        &scenario,
        240,
    )
}

fn bad_harvest() -> Result<Section, Box<dyn Error>> {
    let mut event = Event::new("Kötü hasat", Some(Region::Ege), 121, 126);
    event.supplies_bps[Supply::Food as usize] = 8_000;
    let scenario = Scenario {
        events: vec![event],
        ..Scenario::from_json(TOGETHER)?
    };
    section(
        "Ege'de 6 ay kötü hasat",
        "121–126. aylarda işçi başına hasat %20 azalıyor. Akdeniz karşılaştırma için gösteriliyor. Şirketsiz oyunda aynı olay gıda arzını azaltıyor.",
        &[Region::Ege, Region::Akdeniz],
        &scenario,
        SEASON,
    )
}

fn aging() -> Result<Section, Box<dyn Error>> {
    section(
        "Yaşlanan nüfus, 100 yıl",
        "Bölgelerin koşulları aynı, bu yüzden biri gösteriliyor. Diğer genel işlerin sayısı azalmazken işçiler azalıyor. Şirket işçi bulmak için maaşı artırıyor; maaş sabitken gıda yetmiyordu.",
        &[Region::Ege],
        &Scenario::from_json(AGING)?,
        CENTURY,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_whole_report() {
        let dir = std::env::temp_dir().join(format!("company-report-{}", std::process::id()));
        generate(&dir).unwrap();
        let html = fs::read_to_string(dir.join("report.html")).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert!(Region::ALL.iter().all(|r| html.contains(r.name())));
        assert_eq!(html.matches("<section>").count(), 5);
        assert_eq!(html.matches("<svg").count(), 4 * (7 + 1 + 2 + 1));
        assert_eq!(html.matches("<svg").count(), html.matches("</svg>").count());
    }
}
