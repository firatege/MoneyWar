use std::collections::BTreeSet;

use moneywar_society::{Region, Scenario};

use super::{
    OwnerSummary, map_data,
    page::{
        MAP_SVG, Scale, embed_json, group, lira, percent, render_map_page, render_owners,
        shown_owners,
    },
    snapshot_months,
};
use crate::{CompanyRules, Direction, History, Simulation, rules::REGION_KEYS};

const COUNTRY: &str = include_str!("../../scenarios/country.json");
const TOGETHER: &str = include_str!("../../../moneywar-society/scenarios/together.json");

fn play(rules: &CompanyRules, months: u32) -> History {
    let scenario = Scenario::from_json(TOGETHER).unwrap();
    Simulation::new(&scenario, rules)
        .unwrap()
        .run(months)
        .unwrap()
}

fn country() -> CompanyRules {
    CompanyRules::from_json(COUNTRY).unwrap()
}

/// SVG'deki `data-region` kimlikleri (yalnız bölge bağlantıları).
fn svg_regions() -> Vec<String> {
    MAP_SVG
        .split("<a ")
        .skip(1)
        .filter_map(|tag| tag.split("data-region=\"").nth(1))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_seven_regions_match_the_svg_and_country_json() {
    let keys: Vec<String> = REGION_KEYS.iter().map(|k| (*k).to_owned()).collect();
    assert_eq!(svg_regions(), keys);
    let parsed: serde_json::Value = serde_json::from_str(COUNTRY).unwrap();
    let in_rules: BTreeSet<String> = (parsed["regions"].as_object().unwrap().keys())
        .cloned()
        .collect();
    assert_eq!(in_rules, keys.iter().cloned().collect());
    let rules = country();
    let data = map_data(&play(&rules, 12), &rules.names(), "t").unwrap();
    let ids: Vec<&str> = data.regions.iter().map(|r| r.id).collect();
    assert_eq!(ids, REGION_KEYS);
    assert!(
        data.regions
            .iter()
            .zip(Region::ALL)
            .all(|(r, region)| { r.name == region.name() && r.number == region.index() })
    );
    assert!(data.snapshots.iter().all(|s| s.len() == Region::COUNT));
}

#[test]
fn snapshots_are_every_twelve_months_and_the_last() {
    let year = snapshot_months(500);
    assert_eq!(year.len(), 42);
    assert_eq!(year[..3], [12, 24, 36]);
    assert_eq!(year[40..], [492, 500]);
    assert_eq!(snapshot_months(24), [12, 24]);
    assert_eq!(snapshot_months(5), [5]);
    assert!(snapshot_months(0).is_empty());
}

/// Her anlık görüntünün toplamları o ayın kaydı ve dünyasıyla aynı.
#[test]
fn totals_equal_the_report_for_each_snapshot() {
    let rules = country();
    let history = play(&rules, 36);
    let data = map_data(&history, &rules.names(), "t").unwrap();
    assert_eq!(data.months, [12, 24, 36]);
    for (month, regions) in data.months.iter().zip(&data.snapshots) {
        let (world, report) = (&history.worlds()[*month], &history.reports()[month - 1]);
        let total = |f: fn(&super::RegionSummary) -> u64| regions.iter().map(f).sum::<u64>();
        assert_eq!(total(|r| r.population), world.society().total());
        let levels: u64 = (Region::ALL.iter())
            .flat_map(|r| world.ledgers(*r))
            .map(|h| u64::from(h.total()))
            .sum();
        assert_eq!(total(|r| r.levels), levels);
        let owned: u64 = regions
            .iter()
            .flat_map(|r| &r.owners)
            .map(|o| o.levels)
            .sum();
        assert_eq!(owned, levels);
        let shipped: u64 = report.regions.iter().flat_map(|r| &r.exported).sum();
        assert_eq!(total(|r| r.exported_total), shipped);
        let foreign = report.foreign.as_ref().unwrap();
        let units = |d| u64::try_from(foreign.value(d).0).unwrap();
        assert_eq!(total(|r| r.imported_total), units(Direction::Import));
        assert_eq!(total(|r| r.abroad_total), units(Direction::Export));
        for (region, r) in Region::ALL.iter().zip(regions) {
            let local = &report.regions[region.index()];
            assert_eq!(r.average_wage, local.average_wage);
            assert_eq!(r.basket, local.basket);
            let jobless = world.society().labor(*region).unemployment_bps();
            assert_eq!(r.unemployment_bps, jobless);
            assert_eq!(r.wellbeing_bps, world.society().wellbeing(*region));
            assert!(r.exported.len() <= 5 && r.abroad.len() <= 5 && r.imported.len() <= 5);
        }
    }
}

#[test]
fn every_text_is_escaped() {
    let mut rules = country();
    rules.facilities[0].name = "<img src=x onerror=alert(1)>".to_owned();
    rules.goods[0].name = "</script><b>".to_owned();
    let page = render_map_page(&play(&rules, 12), &rules.names(), "a & <b>").unwrap();
    assert!(!page.contains("<img src=x") && !page.contains("<b>"));
    assert!(page.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(page.contains("a &amp; &lt;b&gt;"));
    let json = page.split(r#"id="harita-veri">"#).nth(1).unwrap();
    let json = json.split("</script>").next().unwrap();
    assert!(json.contains(r"\u003cimg src=x") && !json.contains('<'));
    let parsed: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(parsed["facility_fields"][0], "kind");
    assert_eq!(parsed["snapshots"][0][0]["facilities"][0][0], 0);
    assert_eq!(
        parsed["kinds"][0]["facility"],
        "<img src=x onerror=alert(1)>"
    );
    assert_eq!(
        embed_json(r#"{"a":"</script>&"}"#),
        r#"{"a":"\u003c/script\u003e\u0026"}"#
    );
}

/// Betik yalnız ayrı dosyadan; satır içi betik, olay özelliği ve dış adres yok.
#[test]
fn the_page_has_no_inline_script_and_no_external_url() {
    let rules = country();
    let page = render_map_page(&play(&rules, 12), &rules.names(), "Ülke").unwrap();
    let scripts: Vec<&str> = page.split("<script").skip(1).collect();
    assert_eq!(scripts.len(), 2);
    assert!(scripts[0].starts_with(r#" src="harita.js" defer></script>"#));
    assert!(scripts[1].starts_with(r#" type="application/json" id="harita-veri">"#));
    let handler = page.match_indices(" on").any(|(at, _)| {
        let rest = &page[at + 3..];
        let name = rest.chars().take_while(char::is_ascii_lowercase).count();
        name > 0 && rest[name..].starts_with('=')
    });
    assert!(!handler && !page.contains("javascript:"));
    let without_namespace = page.replace(r#"xmlns="http://www.w3.org/2000/svg""#, "");
    assert!(!without_namespace.contains("http:") && !without_namespace.contains("https:"));
    assert!(!page.contains("\"//") && !page.contains("url("));
    for region in REGION_KEYS {
        assert!(page.contains(&format!(r#"id="bolge-{region}""#)));
        assert!(page.contains(&format!(r#"data-region="{region}" data-class=""#)));
    }
    assert!(page.contains("/sirketler/kayit.html?region=6"));
    assert!(page.contains("Natural Earth (kamu malı)"));
}

#[test]
fn numbers_are_written_the_turkish_way() {
    assert_eq!(group(0), "0");
    assert_eq!(group(1_234_567), "1.234.567");
    assert_eq!(lira(333_349), "3.333 ₺");
    assert_eq!(lira(333_350), "3.334 ₺");
    assert_eq!(percent(437), "4,4");
    assert_eq!(percent(10_000), "100,0");
}

/// Renk sınıfları eşit sayılı; aynı sınır bir kez, az sınıfta renkler uçlara.
#[test]
fn colour_classes_have_equal_counts_and_merge_ties() {
    let ten: Vec<u64> = (1..=10).collect();
    let scale = Scale::from_values(&ten);
    assert_eq!((scale.lo, scale.hi), (1, 10));
    assert_eq!(scale.breaks, [3, 5, 7, 9]);
    let classes: Vec<u64> = ten.iter().map(|v| scale.class(*v)).collect();
    assert_eq!(classes, [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]);
    let ties = Scale::from_values(&[14, 14, 14, 15, 15, 15, 15]);
    assert_eq!(ties.breaks, [15]);
    assert_eq!((ties.class(14), ties.class(15)), (0, 4));
    let flat = Scale::from_values(&[7, 7]);
    assert!(flat.breaks.is_empty() && flat.class(7) == 0);
    assert!(Scale::from_values(&[]).breaks.is_empty());
}

/// Devletin seviyesi varsa ilk beşe girmese de panelde ayrı satırdır; ilk beşteyse
/// iki kez yazılmaz, hiç yoksa liste beşte kalır.
#[test]
fn the_state_shows_even_outside_the_top_five() {
    let rules = country();
    let data = map_data(&play(&rules, 12), &rules.names(), "t").unwrap();
    let firm = |f: usize, levels: u64| OwnerSummary {
        firm: Some(f),
        levels,
        public: false,
    };
    let state = |levels: u64| OwnerSummary {
        firm: None,
        levels,
        public: true,
    };
    let mut owners: Vec<OwnerSummary> = (0..6).map(|f| firm(f, 20 - f as u64)).collect();
    assert_eq!(shown_owners(&owners).len(), 5);
    owners.push(state(2));
    let shown = shown_owners(&owners);
    assert_eq!(shown.len(), 6);
    assert!(shown[5].public && shown[5].levels == 2);
    let mut region = data.snapshots.last().unwrap()[0].clone();
    region.owners = owners.clone();
    let html = render_owners(&data, &region);
    assert_eq!(html.matches("<li>").count(), 6);
    assert!(html.contains("<li><span>Devlet</span>"));
    assert!(html.contains(r#"<span class="n">2 sv.</span></li>"#));
    owners.insert(1, state(19));
    owners.pop();
    let shown = shown_owners(&owners);
    assert_eq!(shown.len(), 5);
    assert_eq!(shown.iter().filter(|o| o.public).count(), 1);
}
