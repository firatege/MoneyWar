use moneywar_society::{Region, Scenario};

use super::render_government;
use crate::{
    CompanyRules, EducationDemand, Kind, MonthReport, PremiumReport, PublicBuild, PublicPlant,
    PublicReport, Simulation, StateRules,
    state::{EducationRules, SchoolReport},
};

const BASELINE: &str = include_str!("../../../../moneywar-society/scenarios/baseline.json");
const COUNTRY: &str = include_str!("../../../scenarios/country.json");
const FOOD: &str = include_str!("../../../scenarios/food.json");

fn play(rules: &CompanyRules, months: u32) -> Vec<MonthReport> {
    let scenario = Scenario::from_json(BASELINE).unwrap();
    let simulation = Simulation::new(&scenario, rules).unwrap();
    simulation.run(months).unwrap().reports().to_vec()
}

/// Gerçek bir ayın kaydı, devletin kalemleri sıfırlanmış ve ayı verilmiş.
fn blank(template: &MonthReport, month: u32) -> MonthReport {
    let mut r = template.clone();
    r.society.month = month;
    let s = &mut r.state;
    (s.import_tariffs, s.export_tariffs, s.dividend_tax) = (0, 0, 0);
    (s.allowance, s.reserve) = (0, 0);
    s.schools = [SchoolReport::default(); Region::COUNT];
    s.education = None;
    s.premiums = Vec::new();
    s.public = Some(PublicReport::default());
    r
}

/// Devletin harcama kuralı yoksa (gıda oyunu) bölüm yazılmaz.
#[test]
fn there_is_no_section_without_state_spending() {
    let rules = CompanyRules::from_json(FOOD).unwrap();
    assert_eq!(render_government(&play(&rules, 3), &rules.names(), "t"), "");
}

/// Ülke kuralları, eğitim talebi verilen kuralla (yoksa kalite kuralı).
fn country(demand: Option<EducationDemand>) -> CompanyRules {
    let rules = CompanyRules::from_json(COUNTRY).unwrap();
    let state = rules.state.clone().unwrap();
    CompanyRules {
        state: Some(StateRules {
            education: Some(EducationRules {
                step_bps: 1_000,
                max_bps: 10_000,
                cost_wage_bps: 500,
            }),
            education_demand: demand,
            ..state
        }),
        ..rules
    }
}

/// Ülke oyununda bölüm yedi bölgenin eğitim kalitesini yazar.
#[test]
fn the_country_game_shows_the_budget_and_every_region() {
    let rules = country(None);
    let html = render_government(&play(&rules, 3), &rules.names(), "Ülke");
    assert!(html.contains("Devletin bütçesi, yıl yıl"));
    assert!(html.contains("Eğitim kalitesi, son ay (ay 3)"));
    for region in Region::ALL {
        assert!(html.contains(&format!(r#"<th scope="row">{}</th>"#, region.name())));
    }
}

/// Eğitim talebi kuralıyla bölüm, kalite yerine bölge ve düzey başına açığı yazar.
#[test]
fn the_education_demand_is_shown_by_region_and_level() {
    let rules = country(Some(EducationDemand {
        need_months: 12,
        step_bps: 500,
        max_bps: 2_000,
        cost_wage_bps: 1_500,
    }));
    let html = render_government(&play(&rules, 3), &rules.names(), "Ülke");
    assert!(html.contains("Eğitimin arzı ve talebi, son ay (ay 3)"));
    assert!(!html.contains("Eğitim kalitesi, son ay"));
    for region in Region::ALL {
        assert!(html.contains(&format!(r#"<th scope="row">{}</th>"#, region.name())));
    }
}

/// Kalemler yıl yıl toplanır (12 ay bir yıl), yatırımdan dönen para düşülür,
/// tavan aylık tavanın 12 katıdır; kamu tesisleri ve adlar kaçırılarak yazılır.
#[test]
fn items_are_summed_by_year() {
    let mut rules = CompanyRules::from_json(COUNTRY).unwrap();
    rules.facilities[0].name = "<fırın>".to_owned();
    let played = play(&rules, 1);
    let mut reports: Vec<MonthReport> = (1..=14).map(|m| blank(&played[0], m)).collect();
    let first = &mut reports[0].state;
    (
        first.import_tariffs,
        first.export_tariffs,
        first.dividend_tax,
    ) = (10_000, 2_000, 5_000);
    let second = &mut reports[12].state;
    second.schools[0] = SchoolReport {
        students: 40,
        quality_bps: 1_250,
        spent: 30_000,
        ..SchoolReport::default()
    };
    second.premiums.push(PremiumReport {
        good: Kind::FOOD,
        need: 0,
        budget: 0,
        units: 1,
        paid: 4_000,
    });
    second.public = Some(PublicReport {
        income: 7_000,
        build: Some(PublicBuild {
            region: 1,
            plant: 0,
            kind: Kind::FOOD,
            places: 1,
            cost: 90_000,
            unemployed: 0,
            unmet: 0,
        }),
        ..PublicReport::default()
    });
    let last = reports.last_mut().unwrap();
    // Tavan ve yedek bütün yıl aynıdır; yılın son ayından okunur.
    (last.state.allowance, last.state.reserve) = (100_000, 500_000);
    last.state.schools[0].quality_bps = 1_250;
    last.state.public = Some(PublicReport {
        returned: 10_000,
        plants: vec![PublicPlant {
            region: 2,
            plant: 0,
            kind: Kind::FOOD,
            levels: 3,
            total: 7,
            profitable_months: 4,
        }],
        ..PublicReport::default()
    });
    let html = render_government(&reports, &rules.names(), "t");
    let zero = "<td>0,00 TL</td>";
    assert!(html.contains(&format!(
        r#"<tr><th scope="row">1</th><td>120,00 TL</td><td>50,00 TL</td>{}</tr>"#,
        zero.repeat(7)
    )));
    assert!(html.contains(&format!(
        r#"<tr><th scope="row">2</th>{zero}{zero}<td>70,00 TL</td>{zero}<td>300,00 TL</td><td>800,00 TL</td><td>40,00 TL</td><td>12.000,00 TL</td><td>5.000,00 TL</td></tr>"#
    )));
    assert!(html.contains("Son yıl tavan 12.000,00 TL, yedek 5.000,00 TL."));
    assert!(html.contains(&format!(
        r#"<th scope="row">{}</th><td>0</td><td>%12,50</td>"#,
        Region::ALL[0].name()
    )));
    assert!(html.contains(&format!(
        r#"<th scope="row">{}</th><td>&lt;fırın></td><td>3 / 7</td><td>4</td>"#,
        Region::ALL[2].name()
    )));
    assert!(!html.contains("<fırın>"));
}
