//! Tek dosyalık şirket raporu. Yalnız bilinen metinler ve sayılar yazılır.

use std::fmt::Write as _;

use moneywar_society::{History as SocietyHistory, Region};

use crate::{
    FoodReport, History,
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
<title>Gıda şirketleri</title>
<link rel="icon" href="data:,">
<style>{css}</style>
</head>
<body>
<header>
<h1>Her bölgede bir gıda şirketi</h1>
<p>Şirketler bölgedeki işçileri çalıştırır, stok tutar, gıda satar, maaş öder; kâr ederlerse büyür, zarar ederlerse küçülür. İşçi bulamayınca maaşı artırır, işler dolunca yavaşça düşürürler. Kararların hepsi otomatiktir.</p>
<p class="muted">Sayılar oyun değeridir, gerçek istatistik değildir. Grafiklerin üstüne gelince yaklaşık 25 örnek aydaki değerler görünür. Dikey eksenler sıfırdan başlamaz.</p>
</header>
<main>
{body}
<section>
<h2>Bilinen sınırlar</h2>
<ul>
<li>Maaş işçileri işler arasında paylaştırır, yeni işçi yaratmaz. Diğer işverenlerin maaşı buna karşılık vermez; diğer işlerin sayısı da azalmaz.</li>
<li>Toplumda bütün genel işçilerin geliri ortalama maaştan hesaplanır. Ortalama ile gerçek maaşların farkı ayrı bir hesapta tutulur ve sonraki ortalamadan düşülür.</li>
<li>Toplum, işçileri şirkete göre saymaz; şirketin işçileri bütün genel işçilerden payına göre ayrılır.</li>
<li>Girdi, yapım ve kâr payı ödemeleri kayıtlıdır ama simülasyonun dışına gider. Ekonomi henüz kapalı değildir.</li>
<li>Her bölgede tek şirket vardır; fiyatın maliyete göre bir tavanı vardır.</li>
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
fn coverage(report: &FoodReport) -> u64 {
    (report.opening_stock.saturating_mul(10_000))
        .checked_div(report.needed)
        .unwrap_or(10_000)
}

fn foods(history: &History, region: Region) -> impl Iterator<Item = &FoodReport> {
    (history.reports().iter()).map(move |r| &r.food[region.index()])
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
    let all = || (Region::ALL.into_iter()).flat_map(|region| foods(history, region));
    let stock = all().map(coverage).min().unwrap_or(0);
    let short = all().filter(|r| r.opening_stock < r.needed).count();
    let owners = all().filter(|r| r.injection > 0).count();
    let facts = [
        ("Oynanan ay", history.reports().len().to_string()),
        ("En düşük stok / ihtiyaç", Unit::Percent.show(stock)),
        ("Stokun ihtiyaca yetmediği ay*", short.to_string()),
        ("El değiştirme sayısı", owners.to_string()),
    ];
    let items = facts.iter().fold(String::new(), |mut html, (name, value)| {
        let _ = write!(html, "<div><dt>{name}</dt><dd>{value}</dd></div>");
        html
    });
    format!(
        r#"<dl class="facts">{items}</dl><p class="muted">Özet, gösterilmeyenler dahil yedi bölgeyi ve ilk ayları da kapsar. *İki bölgede birer ay, 2 sayılır.</p>"#
    )
}

fn render_region(history: &History, region: Region) -> String {
    let line = |name, class, value: fn(&FoodReport) -> u64| Line {
        name,
        class,
        values: foods(history, region).map(value).collect(),
    };
    let charts = [
        (
            "İşler",
            Unit::Count,
            vec![
                line("Açılan iş", "a", |r| r.jobs),
                line("Çalışan", "b", |r| r.staff),
            ],
        ),
        (
            "Ay başı stoku / ihtiyaç",
            Unit::Percent,
            vec![line("Stok", "a", coverage)],
        ),
        (
            "Gıdanın birimi (lira)",
            Unit::Money,
            vec![
                line("Fiyat", "a", |r| r.price),
                line("Maliyet", "b", |r| r.unit_cost),
            ],
        ),
        (
            "Diğer işlere göre fazla maaş",
            Unit::Percent,
            vec![line("Fazla maaş", "a", |r| u64::from(r.premium_bps))],
        ),
    ];
    let figures = (charts.iter()).fold(String::new(), |html, (title, unit, lines)| {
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

/// Son ay; toplum değerleri "şirketli / şirketsiz" olarak yazılır.
fn render_table(section: &Section) -> String {
    let (with, without) = (section.history.last().society(), section.control.last());
    let rows = section.regions.iter().fold(String::new(), |mut html, region| {
        let region = *region;
        let Some(r) = foods(&section.history, region).last() else {
            return html;
        };
        let percent = |value: u64| format!("{},{:02}", value / 100, value % 100);
        let people = |s: &moneywar_society::State| s.region(region).total();
        let jobless = |s: &moneywar_society::State| percent(s.labor(region).unemployment_bps());
        let wellbeing = |s: &moneywar_society::State| percent(u64::from(s.wellbeing(region)));
        let cash = (r.closing_cash.saturating_mul(10))
            .checked_div(r.wages)
            .map_or_else(|| "–".to_owned(), |c| format!("{},{} ay", c / 10, c % 10));
        let _ = write!(
            html,
            r#"<tr><th scope="row">{}</th><td>{} / {}</td><td>{} / {}</td><td>{} / {}</td><td>{} / {}</td><td>{cash}</td><td>{}</td><td>%{}</td><td>{}</td></tr>"#,
            region.name(),
            people(with),
            people(without),
            jobless(with),
            jobless(without),
            wellbeing(with),
            wellbeing(without),
            r.staff,
            r.jobs,
            r.decision.name(),
            percent(u64::from(r.premium_bps)),
            r.pay_decision.name(),
        );
        html
    });
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Son ay: {title}"><table>
<caption>Son ay. Nüfus, işsizlik ve refah: şirketli / gıdanın senaryodan geldiği şirketsiz oyun. Kasa, o ay ödenen maaşın kaç katı olduğudur.</caption>
<thead><tr><th scope="col">Bölge</th><th scope="col">Nüfus</th><th scope="col">İşsizlik %</th><th scope="col">Refah (0–100)</th><th scope="col">Çalışan / iş</th><th scope="col">Kasa</th><th scope="col">Kadro kararı</th><th scope="col">Fazla maaş</th><th scope="col">Maaş kararı</th></tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        title = escape(section.title),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_cannot_break_out_of_html() {
        assert_eq!(escape(r#"a<b & "c""#), "a&lt;b &amp; &quot;c&quot;");
    }
}
