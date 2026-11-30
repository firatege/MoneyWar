//! Rapor: kendi kendine yeten, güvenli HTML ve dürüst etiketler.

use moneywar_society::{Comparison, Event, INCOME_GROUP_NAMES, Region, Scenario, render_html, run};

fn html_for(names: &[&str]) -> String {
    let runs: Vec<_> = names
        .iter()
        .map(|name| {
            let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
            s.name = (*name).to_string();
            let h = run(&s, 120).unwrap();
            (s, h)
        })
        .collect();
    render_html(&runs, &[])
}

#[test]
fn report_shows_every_region_and_scenario() {
    let html = html_for(&["Dengeli", "Büyüyen"]);
    for region in Region::ALL {
        assert!(html.contains(region.name()), "{}", region.name());
    }
    assert!(html.contains("Dengeli") && html.contains("Büyüyen"));
    assert!(html.contains("lang=\"tr\""));
}

#[test]
fn report_says_the_numbers_are_not_real_statistics() {
    assert!(html_for(&["Dengeli"]).contains("gerçek istatistik değildir"));
}

#[test]
fn scenario_text_is_escaped() {
    let html = html_for(&["<script>alert(\"x\")</script>&'"]);
    assert!(!html.contains("<script"));
    assert!(html.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;&amp;&#39;"));
}

#[test]
fn report_loads_nothing_from_the_network() {
    let html = html_for(&["Dengeli"]);
    for rule in [
        "default-src 'none'",
        "base-uri 'none'",
        "form-action 'none'",
    ] {
        assert!(html.contains(rule), "eksik: {rule}");
    }
    for forbidden in ["<script", "http://", "https://", "@import", "url("] {
        assert!(!html.contains(forbidden), "yasak: {forbidden}");
    }
}

#[test]
fn charts_have_text_alternatives() {
    let html = html_for(&["Dengeli"]);
    let charts = html.matches("<svg").count();
    assert!(charts > Region::ALL.len());
    assert_eq!(html.matches("role=\"img\" aria-label=").count(), charts);
}

#[test]
fn report_handles_an_empty_population() {
    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    for r in &mut s.regions {
        (r.children, r.adults, r.elderly) = (0, 0, 0);
        r.economy.start_workers = [0; 6];
    }
    let h = run(&s, 24).unwrap();
    let html = render_html(&[(s, h)], &[]);
    assert!(html.contains("%0,0"));
    assert!(html.contains("değişmedi"));
}

#[test]
fn report_only_says_regions_are_identical_when_they_are() {
    const SAME: &str = "7 bölge aynı değerlerle başlar";
    assert!(html_for(&["Dengeli"]).contains(SAME));

    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    s.regions[0].adults += 1_000;
    let h = run(&s, 24).unwrap();
    assert!(!render_html(&[(s, h)], &[]).contains(SAME));
}

#[test]
fn number_groups_say_where_they_come_from() {
    let html = html_for(&["Dengeli"]);
    let (_, body) = html.split_once("<main>").unwrap();
    for source in ["senaryo", "simülasyon", "hesaplanan"] {
        let tag = format!("<span class=\"tag\">{source}</span>");
        assert!(body.contains(&tag), "{source}");
    }
}

fn crisis_html(name: &str, months: u32) -> String {
    let mut s = Scenario::from_json(include_str!("../scenarios/crisis.json")).unwrap();
    s.name = name.to_string();
    s.events[0].name = format!("{name} olayı");
    render_html(&[], &[Comparison::run(&s, months).unwrap()])
}

#[test]
fn crisis_section_compares_with_the_calm_run_and_shows_causes() {
    let html = crisis_html("Kriz", 240);
    assert!(html.contains("<h3>Karadeniz</h3>") && !html.contains("<h3>Ege</h3>"));
    for text in [
        "Krizsiz",
        "Refahı en çok ne düşürdü?",
        "arz eksik",
        "Ne düzeltir?",
        "Ertelenip geri dönen doğum",
        "İşten çıkarma",
        "tek tek haneleri göstermez",
    ] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn crisis_text_is_escaped_and_charts_stay_accessible() {
    let html = crisis_html("<b>x</b>", 120);
    assert!(!html.contains("<b>x"));
    assert_eq!(
        html.matches("role=\"img\" aria-label=").count(),
        html.matches("<svg").count()
    );
    assert!(html.matches("<svg").count() >= 4);
}

#[test]
fn crisis_section_handles_a_run_that_ends_before_the_crisis() {
    assert!(crisis_html("Kriz", 12).contains("kriz henüz başlamadı"));
    assert!(crisis_html("Kriz", 61).contains("<h3>Karadeniz</h3>"));
}

#[test]
fn scenarios_show_jobs_income_wellbeing_and_the_age_mix() {
    let html = html_for(&["Dengeli"]);
    for text in [
        "İşsizlik",
        "Boş iş",
        "Korunan gelir",
        "Sepeti yetmeyen",
        "Refah",
        "100 yetişkine doğum",
        "18–44 payı",
        "dış kaynak",
    ] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn crisis_only_reports_check_whether_regions_start_the_same() {
    let mut s = Scenario::from_json(include_str!("../scenarios/crisis.json")).unwrap();
    s.regions[0].adults += 1_000;
    let html = render_html(&[], &[Comparison::run(&s, 24).unwrap()]);
    assert!(!html.contains("7 bölge aynı değerlerle başlar"));
}

#[test]
fn each_region_shows_only_its_own_crisis_months() {
    let mut s = Scenario::from_json(include_str!("../scenarios/crisis.json")).unwrap();
    s.events[1].region = Some(Region::Ege);
    (s.events[1].from_month, s.events[1].to_month) = (100, 101);
    let html = render_html(&[], &[Comparison::run(&s, 90).unwrap()]);
    assert!(html.contains("<h3>Karadeniz</h3>") && !html.contains("<h3>Ege</h3>"));
    let html = render_html(&[], &[Comparison::run(&s, 120).unwrap()]);
    assert!(html.contains("72. ayda işe alımı") && html.contains("101. ayda işe alımı"));
}

#[test]
fn report_handles_the_largest_valid_numbers() {
    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    for r in &mut s.regions {
        (r.children, r.adults, r.elderly) = (0, 900_000_000, 0);
        r.rates.lifetime_births_bps = 0;
        r.economy.participation_bps = [10_000; 3];
        r.economy.start_workers = [450_000_000, 0, 0, 0, 0, 0];
        r.economy.posts = [1_000_000_000, 0, 0];
        r.economy.wages = [1_000_000; 3];
        (r.economy.basket, r.economy.essentials_cost) = (1, 1);
    }
    let h = run(&s, 2).unwrap();
    assert!(render_html(&[(s, h)], &[]).contains("Refah"));
}

#[test]
fn education_and_income_groups_are_shown() {
    let html = html_for(&["Dengeli"]);
    assert!(html.contains("1–8. aşamalar"));
    // Ülke ve bölge tablolarının başlıkları.
    let head = "<th scope=\"col\">Eğitim seviyesi</th>";
    assert_eq!(html.matches(head).count(), 2);
    for text in ["Gelir / sepet", "Gelir / temel ihtiyaçlar"] {
        assert!(html.contains(text), "{text}");
    }
    for group in INCOME_GROUP_NAMES {
        // Yedi bölgenin her birinde bir satır.
        let cell = format!("<td>{group}</td>");
        assert_eq!(html.matches(&cell).count(), Region::COUNT, "{group}");
    }
}

#[test]
fn income_group_table_matches_the_last_month() {
    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    // Son ayda pahalılık: oranlar o ayın fiyatıyla hesaplanmalı.
    let mut event = Event::new("pahalılık", None, 12, 12);
    event.prices_bps = 20_000;
    s.events = vec![event];
    let h = run(&s, 12).unwrap();
    let group = h.reports()[11].income[0].groups[0];
    let percent = |cost| {
        let tenths = (group.coverage_bps(cost) + 5) / 10;
        format!("<td>%{},{}</td>", tenths / 10, tenths % 10)
    };
    let cells = format!("{}{}", percent(80), percent(48));
    assert!(render_html(&[(s, h)], &[]).contains(&cells), "{cells}");
}

#[test]
fn empty_income_groups_have_no_coverage() {
    let mut s = Scenario::from_json(include_str!("../scenarios/baseline.json")).unwrap();
    for r in &mut s.regions {
        (r.children, r.adults, r.elderly) = (0, 0, 0);
        r.economy.start_workers = [0; 6];
    }
    let h = run(&s, 1).unwrap();
    let html = render_html(&[(s, h)], &[]);
    for group in INCOME_GROUP_NAMES {
        let row = format!("<td>{group}</td><td>0</td><td>—</td><td>—</td>");
        assert_eq!(html.matches(&row).count(), Region::COUNT, "{group}");
    }
}

#[test]
fn craft_table_is_shown_only_when_craft_is_open() {
    let craft = Scenario::from_json(include_str!("../scenarios/craft.json")).unwrap();
    let history = run(&craft, 120).unwrap();
    let html = render_html(&[(craft, history)], &[]);
    for text in [
        "Zanaatkârlık",
        "Zanaat işindeki usta",
        "Çırak",
        "Boş zanaat işi",
        "İş aramayan usta",
    ] {
        assert!(html.contains(&format!("{text}</")), "{text}");
    }
    assert!(!html_for(&["Dengeli"]).contains("Zanaat işindeki usta"));
}

#[test]
fn away_table_is_shown_only_when_working_elsewhere_is_open() {
    let away = Scenario::from_json(include_str!("../scenarios/away.json")).unwrap();
    let mixed = Scenario::from_json(include_str!("../scenarios/mixed.json")).unwrap();
    let render = |s: Scenario| {
        let history = run(&s, 60).unwrap();
        render_html(&[(s, history)], &[])
    };
    let html = render(away);
    for text in [
        "<h3>Başka bölgede çalışma</h3>",
        "Buraya gelen</th>",
        "Eve gönderilen para</th>",
        "kendi refahı hesaplanmaz",
    ] {
        assert!(html.contains(text), "{text}");
    }
    assert!(!render(mixed).contains("<h3>Başka bölgede çalışma</h3>"));
}

#[test]
fn migration_table_is_shown_only_when_migration_is_open() {
    let migration = Scenario::from_json(include_str!("../scenarios/migration.json")).unwrap();
    let away = Scenario::from_json(include_str!("../scenarios/away.json")).unwrap();
    let render = |s: Scenario| {
        let history = run(&s, 60).unwrap();
        render_html(&[(s, history)], &[])
    };
    let html = render(migration);
    for text in [
        "<h3>Göç</h3>",
        "Taşınan</th>",
        "En çok taşınılan bölge</th>",
    ] {
        assert!(html.contains(text), "{text}");
    }
    assert!(!html.contains("Göç kapalıdır"));
    let closed = render(away);
    assert!(!closed.contains("<h3>Göç</h3>") && closed.contains("Göç kapalıdır"));
}
