//! Tek dosyalık şirket raporu. Yalnız bilinen metinler ve sayılar yazılır.

use std::fmt::Write as _;

use moneywar_society::{History as SocietyHistory, Region};

use crate::{
    CompanyReport, History, MarketReport, MonthReport, PlantReport,
    chart::{Line, Unit, line_chart},
};

/// Raporun bir bölümü: bir oyun ve aynı toplumun şirketsiz hâli.
#[derive(Debug)]
pub struct Section {
    pub title: &'static str,
    pub text: &'static str,
    /// Gösterilecek bölgeler.
    pub regions: Vec<Region>,
    pub history: History,
    pub control: SocietyHistory,
}

pub fn render_html(sections: &[Section]) -> String {
    let body: String = sections.iter().map(render_section).collect();
    format!(
        r#"<!doctype html>
<html lang="tr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Gıda ve ham madde şirketleri</title>
<link rel="icon" href="data:,">
<style>{css}</style>
</head>
<body>
<header>
<h1>Aynı müşteriler için yarışan şirketler</h1>
<p>Bir şirket ham madde üretir, iki gıda tesisi onu gıdaya çevirip aynı halka satar. Ucuz olan tesis yavaşça müşteri kazanır, malı biten kaybeder. Şirketler bölgedeki işçileri çalıştırır, stok tutar, maaş öder; kâr ederlerse büyür, zarar ederlerse küçülür. İşçi bulamayınca maaşı artırırlar. Ham madde başka bölgede taşımayla birlikte daha ucuzsa ya da yerelde yetmiyorsa oradan da alınır. Kararların hepsi otomatiktir.</p>
<p class="muted">Sayılar oyun değeridir, gerçek istatistik değildir. Grafiklerin üstüne gelince yaklaşık 25 örnek aydaki değerler görünür. Dikey eksenler sıfırdan başlamaz.</p>
</header>
<main>
{body}
<section>
<h2>Bilinen sınırlar</h2>
<ul>
<li>Maaş işçileri işler arasında paylaştırır, yeni işçi yaratmaz. Diğer işverenlerin maaşı buna karşılık vermez; diğer işlerin sayısı da azalmaz.</li>
<li>Toplumda bütün genel işçilerin geliri ortalama maaştan hesaplanır. Ortalama ile gerçek maaşların farkı ayrı bir hesapta tutulur ve sonraki ortalamadan düşülür.</li>
<li>Toplum, işçileri şirkete göre saymaz; şirketlerin işçileri bütün genel işçilerden paylarına göre ayrılır.</li>
<li>Yalnız ham madde taşınır, gıda taşınmaz. Alınan mal aynı ayın sonunda gelir; taşıma ücreti sabittir.</li>
<li>Yedi bölgenin de toprağı hazır kurallarda eşittir. Farklı toprak bölümündeki verimler denemedir, gerçek veri değildir.</li>
<li>Dışarıdan alınan diğer girdi, taşıma, yapım ve kâr payı ödemeleri kayıtlıdır ama simülasyonun dışına gider. Ekonomi henüz kapalı değildir.</li>
<li>Her bölgede iki gıda tesisi müşteri için yarışır, ham maddeyi tek şirket üretir; fiyatın maliyete göre bir tavanı vardır.</li>
</ul>
</section>
</main>
</body>
</html>
"#,
        css = include_str!("report.css"),
    )
}

/// Ay başı stokunun gıda ihtiyacını karşılama oranı.
fn coverage(market: &MarketReport) -> u64 {
    (market.available.saturating_mul(10_000))
        .checked_div(market.needed)
        .unwrap_or(10_000)
}

fn markets(history: &History, region: Region) -> impl Iterator<Item = &MarketReport> {
    (history.reports().iter()).map(move |r| &r.regions[region.index()].market)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

fn render_section(section: &Section) -> String {
    let regions: String = (section.regions.iter())
        .map(|region| render_region(&section.history, *region))
        .collect();
    format!(
        r#"<section><h2>{}</h2><p>{}</p>{}<div class="regions">{regions}</div>{}</section>"#,
        escape(section.title),
        escape(section.text),
        render_facts(&section.history),
        render_table(section),
    )
}

fn render_facts(history: &History) -> String {
    let all = || (Region::ALL.into_iter()).flat_map(|region| markets(history, region));
    let stock = all().map(coverage).min().unwrap_or(0);
    let short = all().filter(|r| r.available < r.needed).count();
    let owners = |companies: &mut dyn Iterator<Item = &CompanyReport>| {
        companies.filter(|r| r.injection > 0).count().to_string()
    };
    let reports = || history.reports().iter();
    let mut plants = (reports().flat_map(|r| r.plants.iter().flatten())).map(|r| &r.company);
    let mut raws = reports().flat_map(|r| &r.raw);
    let total = |value: fn(&MarketReport) -> u64| all().map(value).sum::<u64>();
    let (demand, sold) = (total(|r| r.demand), total(|r| r.sold));
    let unmet = ((demand - sold).saturating_mul(10_000))
        .checked_div(demand)
        .unwrap_or(0);
    let facts = [
        ("Oynanan ay", history.reports().len().to_string()),
        ("En düşük stok / ihtiyaç", Unit::Percent.show(stock)),
        ("Stokun ihtiyaca yetmediği ay*", short.to_string()),
        ("Karşılanmayan gıda talebi", show_percent(unmet)),
        ("Gıda tesisi el değiştirdi", owners(&mut plants)),
        ("Ham madde şirketi el değiştirdi", owners(&mut raws)),
        (
            "Başka bölgeye giden ham madde",
            show_percent(traded(history)),
        ),
    ];
    let items = facts.iter().fold(String::new(), |mut html, (name, value)| {
        let _ = write!(html, "<div><dt>{name}</dt><dd>{value}</dd></div>");
        html
    });
    format!(
        r#"<dl class="facts">{items}</dl><p class="muted">Özet, gösterilmeyenler dahil yedi bölgeyi ve ilk ayları da kapsar. *İki bölgede birer ay, 2 sayılır.</p>"#
    )
}

/// Üretilen ham maddenin başka bölgeye satılan kısmı.
fn traded(history: &History) -> u64 {
    let reports = || history.reports().iter();
    let routes = reports().flat_map(|r| &r.routes);
    let sent: u64 = routes.map(|route| route.units).sum();
    let made: u64 = reports().flat_map(|r| &r.raw).map(|r| r.produced).sum();
    (sent.saturating_mul(10_000)).checked_div(made).unwrap_or(0)
}

/// Küçük oranlar %0 görünmesin diye iki basamaklı.
fn show_percent(bps: u64) -> String {
    format!("%{},{:02}", bps / 100, bps % 100)
}

type Chart = (&'static str, Unit, Vec<Line>);

/// Bir bölgedeki tesislerin toplamı.
fn sum(plants: &[PlantReport], value: fn(&PlantReport) -> u64) -> u64 {
    plants.iter().map(value).sum()
}

fn mean(plants: &[PlantReport], value: fn(&PlantReport) -> u64) -> u64 {
    let count = u64::try_from(plants.len()).unwrap_or(u64::MAX);
    sum(plants, value).checked_div(count).unwrap_or(0)
}

/// Bölgedeki ilk tesisin müşteri payı.
fn first_share(plants: &[PlantReport]) -> u64 {
    let first = plants.first().map_or(0, |plant| plant.points);
    let all = sum(plants, |plant| plant.points);
    (first.saturating_mul(10_000)).checked_div(all).unwrap_or(0)
}

fn food_charts(history: &History, region: Region) -> Vec<Chart> {
    let i = region.index();
    let line = |name, class, value: fn(&[PlantReport]) -> u64| Line {
        name,
        class,
        values: (history.reports().iter())
            .map(|r| value(&r.plants[i]))
            .collect(),
    };
    let market = |name, class, value: fn(&MarketReport) -> u64| Line {
        name,
        class,
        values: markets(history, region).map(value).collect(),
    };
    let mut charts = vec![
        (
            "Gıda tesislerinin işleri",
            Unit::Count,
            vec![
                line("Açılan iş", "a", |plants| {
                    sum(plants, |r| r.company.jobs)
                }),
                line("Çalışan", "b", |plants| sum(plants, |r| r.company.staff)),
            ],
        ),
        (
            "Ay başı gıda stoğu / ihtiyaç",
            Unit::Percent,
            vec![market("Stok", "a", coverage)],
        ),
        (
            "Gıdanın birimi (lira)",
            Unit::Money,
            vec![
                market("Ortalama fiyat", "a", |r| r.price),
                line("Ortalama maliyet", "b", |plants| {
                    mean(plants, |r| r.company.unit_cost)
                }),
            ],
        ),
        (
            "Gıda tesislerinde ortalama fazla maaş",
            Unit::Percent,
            vec![line("Fazla maaş", "a", |plants| {
                mean(plants, |r| r.company.premium_bps.into())
            })],
        ),
    ];
    if history.first().plants(region).len() > 1 {
        let shares = vec![line("1. tesis", "a", first_share)];
        charts.push(("1. tesisin müşteri payı", Unit::Percent, shares));
    }
    charts
}

fn material_charts(history: &History, region: Region) -> Vec<Chart> {
    let i = region.index();
    let line = |name, class, value: fn(&MonthReport, usize) -> u64| Line {
        name,
        class,
        values: history.reports().iter().map(|r| value(r, i)).collect(),
    };
    vec![
        (
            "Ay başı ham madde stoğu",
            Unit::Count,
            vec![
                line("Üreticide", "a", |r, i| r.raw[i].opening_stock),
                line("Gıda tesislerinde", "b", |r, i| {
                    sum(&r.plants[i], |r| r.materials.opening)
                }),
            ],
        ),
        (
            "Bölgeler arası ham madde",
            Unit::Count,
            vec![
                line("Alınan", "a", |r, i| {
                    sum(&r.plants[i], |r| r.materials.imported)
                }),
                line("Satılan", "b", |r, i| r.regions[i].exported),
            ],
        ),
    ]
}

fn render_region(history: &History, region: Region) -> String {
    let charts = [
        food_charts(history, region),
        material_charts(history, region),
    ];
    let figures = (charts.iter().flatten()).fold(String::new(), |html, (title, unit, lines)| {
        html + &render_figure(region, title, *unit, lines)
    });
    format!(
        r#"<article class="region"><h3>{}</h3>{figures}</article>"#,
        region.name()
    )
}

fn render_figure(region: Region, title: &str, unit: Unit, lines: &[Line]) -> String {
    let chart = line_chart(&format!("{}: {title}", region.name()), unit, lines);
    let legend = if lines.len() > 1 {
        render_legend(lines)
    } else {
        String::new()
    };
    format!("<figure><figcaption><b>{title}</b>{legend}</figcaption>{chart}</figure>")
}

fn render_legend(lines: &[Line]) -> String {
    lines.iter().fold(String::new(), |mut html, line| {
        let _ = write!(
            html,
            r#"<span><i class="{}"></i>{}</span>"#,
            line.class, line.name
        );
        html
    })
}

/// Son ay; toplum değerleri "şirketli / şirketsiz" olarak yazılır. Kararlar
/// her tesis için ayrı satırdadır.
fn render_table(section: &Section) -> String {
    let rows = (section.regions.iter())
        .flat_map(|region| render_rows(section, *region))
        .collect::<String>();
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Son ay: {title}"><table>
<caption>Son ay. Nüfus, işsizlik ve refah: şirketli / gıdanın senaryodan geldiği şirketsiz oyun. Her satır bir gıda tesisidir; bölgenin ve ham madde şirketinin sayıları her tesiste aynıdır. Kasa, o ay ödenen maaşın kaç katı olduğudur.</caption>
<thead><tr><th scope="col">Bölge ve tesis</th><th scope="col">Nüfus</th><th scope="col">İşsizlik %</th><th scope="col">Refah (0–100)</th><th scope="col">Gıda: çalışan / iş</th><th scope="col">Ham madde: çalışan / iş</th><th scope="col">Kasa</th><th scope="col">Kadro kararı</th><th scope="col">Fazla maaş</th><th scope="col">Maaş kararı</th><th scope="col">Dışarıdan ham madde</th></tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        title = escape(section.title),
    )
}

fn render_rows(section: &Section, region: Region) -> Vec<String> {
    let (with, without) = (section.history.last().society(), section.control.last());
    let Some(month) = section.history.reports().last() else {
        return Vec::new();
    };
    let i = region.index();
    let raw = &month.raw[i];
    let percent = |value: u64| format!("{},{:02}", value / 100, value % 100);
    let people = |s: &moneywar_society::State| s.region(region).total();
    let jobless = |s: &moneywar_society::State| percent(s.labor(region).unemployment_bps());
    let wellbeing = |s: &moneywar_society::State| percent(u64::from(s.wellbeing(region)));
    let society = format!(
        "<td>{} / {}</td><td>{} / {}</td><td>{} / {}</td>",
        people(with),
        people(without),
        jobless(with),
        jobless(without),
        wellbeing(with),
        wellbeing(without),
    );
    let row = |(number, plant): (usize, &PlantReport)| {
        let r = &plant.company;
        let cash = (r.closing_cash.saturating_mul(10))
            .checked_div(r.wages)
            .map_or_else(|| "–".to_owned(), |c| format!("{},{} ay", c / 10, c % 10));
        format!(
            r#"<tr><th scope="row">{} {}</th>{society}<td>{} / {}</td><td>{} / {}</td><td>{cash}</td><td>{}</td><td>%{}</td><td>{}</td><td>{}</td></tr>"#,
            region.name(),
            number + 1,
            r.staff,
            r.jobs,
            raw.staff,
            raw.jobs,
            r.decision.name(),
            percent(u64::from(r.premium_bps)),
            r.pay_decision.name(),
            plant.materials.reason.name(),
        )
    };
    month.plants[i].iter().enumerate().map(row).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_cannot_break_out_of_html() {
        assert_eq!(escape(r#"a<b & "c""#), "a&lt;b &amp; &quot;c&quot;");
    }
}
