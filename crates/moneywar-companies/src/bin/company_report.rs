//! Şirket raporu: hazır senaryoları oynatır ve tek bir HTML dosyası yazar.
//!
//! ```text
//! cargo run --release -p moneywar-companies --bin company-report            # gıda (varsayılan)
//! cargo run --release -p moneywar-companies --bin company-report -- country # ülke
//! ```
//!
//! - `food` (varsayılan): gönderilen oyun (`scenarios/food.json`), `report.html`.
//! - `country`: tam mal ağacı, bölge kaynakları ve beş dış pazar
//!   (`scenarios/country.json`), `country.html`.

use std::{error::Error, fs, path::Path, process::ExitCode};

use moneywar_companies::{CompanyRules, Section, Shock, Simulation, render_html};
use moneywar_society::{Event, Job, Region, Scenario, Supply};

const BASELINE: &str = include_str!("../../../moneywar-society/scenarios/baseline.json");
const TOGETHER: &str = include_str!("../../../moneywar-society/scenarios/together.json");
const AGING: &str = include_str!("../../../moneywar-society/scenarios/aging.json");
const RULES: &str = include_str!("../../scenarios/food.json");
const COUNTRY: &str = include_str!("../../scenarios/country.json");
const OUTPUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/companies");

const SEASON: u32 = 500;
const CENTURY: u32 = 1_200;

fn main() -> ExitCode {
    let which: Vec<String> = std::env::args().skip(1).collect();
    let dir = Path::new(OUTPUT_DIR);
    let result = match which.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] | ["food"] => generate(dir),
        ["country"] => generate_country(dir),
        _ => Err("kullanım: company-report [food | country]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Hata: {error}");
            ExitCode::FAILURE
        }
    }
}

fn generate(dir: &Path) -> Result<(), Box<dyn Error>> {
    let sections = [
        together()?,
        different_land()?,
        no_harvest(false)?,
        no_harvest(true)?,
        worker_shortage()?,
        bad_harvest()?,
        aging()?,
    ];
    fs::create_dir_all(dir)?;
    let path = dir.join("report.html");
    fs::write(&path, render_html(&sections))?;
    println!("Rapor: {}", path.canonicalize()?.display());
    Ok(())
}

/// Ülke senaryosunun sayfası (`country.html`).
fn generate_country(dir: &Path) -> Result<(), Box<dyn Error>> {
    let sections = [country()?, dear_oil()?];
    fs::create_dir_all(dir)?;
    let path = dir.join("country.html");
    fs::write(&path, render_html(&sections))?;
    println!("Rapor: {}", path.canonicalize()?.display());
    Ok(())
}

fn country_rules() -> Result<CompanyRules, Box<dyn Error>> {
    Ok(CompanyRules::from_json(COUNTRY)?)
}

fn country() -> Result<Section, Box<dyn Error>> {
    section(
        "Ülke: mal ağacı, bölge kaynakları ve dış ticaret",
        "Yirmi mal; her kaynak her bölgede yok (kömür Karadeniz'de, demir Doğu ve İç Anadolu'da, petrol Güneydoğu'da ve biraz Doğu'da, …). Beş dış pazar; ticareti devletin ofisi yapar, gümrük hazineye gider.",
        &Region::ALL,
        (&Scenario::from_json(TOGETHER)?, &country_rules()?),
        SEASON,
    )
}

/// Ham petrol satan pazarlarda 121. aydan sonra fiyat dört katı.
fn dear_oil() -> Result<Section, Box<dyn Error>> {
    let mut rules = country_rules()?;
    for market in rules.foreign.iter_mut().flat_map(|f| f.markets.iter_mut()) {
        if market.sells.contains_key("crude_oil") {
            market.moves.shocks = vec![Shock {
                from: 121,
                to: SEASON,
                bps: 40_000,
            }];
        }
    }
    section(
        "Ülke: 121. aydan sonra dış petrol dört kat pahalı",
        "Asya, Afrika ve Rusya'nın bütün fiyatları 121. aydan sonra dört katına çıkıyor (ham petrol, demir, tomruk, çelik). İthalata yenilen tesis, ithalat pahalanınca kârlıysa yeniden kurulur.",
        &[Region::DoguAnadolu, Region::GuneydoguAnadolu],
        (&Scenario::from_json(BASELINE)?, &rules),
        SEASON,
    )
}

fn section(
    title: &'static str,
    text: &'static str,
    regions: &[Region],
    (scenario, rules): (&Scenario, &CompanyRules),
    months: u32,
) -> Result<Section, Box<dyn Error>> {
    let simulation = Simulation::new(scenario, rules)?;
    Ok(Section {
        title,
        text,
        regions: regions.to_vec(),
        names: rules.names(),
        history: simulation.run(months)?,
        control: simulation.control(months)?,
    })
}

fn together() -> Result<Section, Box<dyn Error>> {
    section(
        "Bütün sistemler birlikte, krizsiz",
        "Göç, başka bölgede çalışma, eğitim ve zanaat açık. Her bölgede iki gıda tesisi ve bir ham madde şirketi var, toprak her yerde eşit.",
        &Region::ALL,
        (&Scenario::from_json(TOGETHER)?, &rules()?),
        SEASON,
    )
}

/// Plandaki deneme toprağı; gerçek verim değildir.
const LAND: [u32; Region::COUNT] = [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500];

fn rules() -> Result<CompanyRules, Box<dyn Error>> {
    Ok(CompanyRules::from_json(RULES)?)
}

fn different_land() -> Result<Section, Box<dyn Error>> {
    let rules = rules()?.with_land("grain", LAND);
    section(
        "Toprak bölgeye göre farklı",
        "Aynı oyun, deneme amaçlı farklı toprakla: Akdeniz'de verim %120, Doğu Anadolu'da %80. Ham madde verimli bölgelerden diğerlerine gidiyor.",
        &[Region::Akdeniz, Region::DoguAnadolu],
        (&Scenario::from_json(TOGETHER)?, &rules),
        SEASON,
    )
}

fn no_harvest(has_trade: bool) -> Result<Section, Box<dyn Error>> {
    let mut event = Event::new("Hasat yok", Some(Region::Ege), 61, 72);
    event.supplies_bps[Supply::Food as usize] = 0;
    let scenario = Scenario {
        events: vec![event],
        ..Scenario::from_json(BASELINE)?
    };
    let open = rules()?;
    let (title, text, rules) = if has_trade {
        let text = "Aynı kriz. Ege ham maddeyi diğer bölgelerden alıyor; taşınan mal açığın bir kısmını kapatıyor.";
        ("Ege'de 12 ay hiç hasat yok: ticaret açık", text, open)
    } else {
        let text = "61–72. aylarda Ege'de hiç ham madde üretilmiyor ve başka bölgeden alınamıyor. Göç, eğitim ve zanaat kapalı.";
        let closed = CompanyRules {
            trade: None,
            ..open
        };
        ("Ege'de 12 ay hiç hasat yok: ticaret kapalı", text, closed)
    };
    let regions = [Region::Ege, Region::Akdeniz];
    section(title, text, &regions, (&scenario, &rules), 240)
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
        "61–84. aylarda diğer genel işler %30 artıyor. Şirketler önce maaşı artırıyor, kıtlık bitince yavaşça geri indiriyor. Bu bölümde göç, eğitim ve zanaat kapalı.",
        &[Region::Ege],
        (&scenario, &rules()?),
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
        "121–126. aylarda ham maddede işçi başına hasat %20 azalıyor. Akdeniz karşılaştırma için gösteriliyor. Şirketsiz oyunda aynı olay gıda arzını azaltıyor.",
        &[Region::Ege, Region::Akdeniz],
        (&scenario, &rules()?),
        SEASON,
    )
}

fn aging() -> Result<Section, Box<dyn Error>> {
    section(
        "Yaşlanan nüfus, 100 yıl",
        "Bölgelerin koşulları aynı, bu yüzden biri gösteriliyor. Diğer genel işlerin sayısı azalmazken işçiler azalıyor. Şirketler işçi bulmak için maaşı artırıyor.",
        &[Region::Ege],
        (&Scenario::from_json(AGING)?, &rules()?),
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
        assert_eq!(html.matches("<section>").count(), 8);
        // Bölge başına 6 grafik.
        assert_eq!(
            html.matches("<svg").count(),
            6 * (7 + 2 + 2 + 2 + 1 + 2 + 1)
        );
        assert_eq!(html.matches("<svg").count(), html.matches("</svg>").count());
    }

    #[test]
    fn writes_the_country_report() {
        let dir = std::env::temp_dir().join(format!("country-report-{}", std::process::id()));
        generate_country(&dir).unwrap();
        let html = fs::read_to_string(dir.join("country.html")).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert!(Region::ALL.iter().all(|r| html.contains(r.name())));
        assert!(html.contains("Dış ticaret") && html.contains("ham petrol"));
        assert_eq!(html.matches("<svg").count(), html.matches("</svg>").count());
    }
}
