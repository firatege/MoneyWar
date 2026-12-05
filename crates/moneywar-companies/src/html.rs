//! Tek dosyalık şirket raporu. Yalnız bilinen metinler ve sayılar yazılır.

use std::fmt::Write as _;

mod government;

use moneywar_society::{History as SocietyHistory, Region};

use crate::{
    CompanyReport, Direction, FacilityReport, History, Holdings, Kind, MarketReport, MonthReport,
    Names,
    chart::{Line, Unit, line_chart},
};

/// Raporun bir bölümü: bir oyun ve aynı toplumun şirketsiz hâli.
#[derive(Debug)]
pub struct Section {
    pub title: &'static str,
    pub text: &'static str,
    /// Gösterilecek bölgeler.
    pub regions: Vec<Region>,
    /// Tesis ve mal adları (`CompanyRules::names`).
    pub names: Names,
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
<h1>Gıda ve ham madde şirketleri</h1>
<p>Her bölgede bir şirket ham madde üretir, tek gıda tesisi onu gıdaya çevirip halka satar. Şirketler bölgedeki işçileri çalıştırır, stok tutar, maaş öder; kâr ederlerse büyür, zarar ederlerse küçülür. İşçi bulamayınca maaşı artırırlar. Ham madde başka bölgede taşımayla birlikte daha ucuzsa ya da yerelde yetmiyorsa oradan da alınır. Kararların hepsi otomatiktir.</p>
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
<li>Her bölgede tek gıda tesisi vardır, ham maddeyi tek şirket üretir; fiyatın maliyete göre bir tavanı vardır.</li>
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
    (history.reports().iter()).flat_map(move |r| &r.regions[region.index()].markets)
}

/// Bölgenin hanelere satan tesisleri: malının bölgede pazarı olanlar.
fn consumers(report: &MonthReport, i: usize) -> Vec<&FacilityReport> {
    let markets = &report.regions[i].markets;
    (report.facilities[i].iter())
        .filter(|f| markets.iter().any(|m| m.good == f.kind))
        .collect()
}

/// Bölgenin girdisiz (ham) tesisleri.
fn raws(report: &MonthReport, i: usize) -> impl Iterator<Item = &FacilityReport> {
    report.facilities[i]
        .iter()
        .filter(|f| f.materials.is_empty())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

fn render_section(section: &Section) -> String {
    let regions: String = (section.regions.iter())
        .map(|region| render_region(&section.history, &section.names, *region))
        .collect();
    format!(
        r#"<section><h2>{}</h2><p>{}</p>{}<div class="regions">{regions}</div>{}{}{}{}</section>"#,
        escape(section.title),
        escape(section.text),
        render_facts(&section.history),
        render_table(section),
        render_owners(section),
        render_foreign(section),
        government::render_government(section.history.reports(), &section.names, section.title),
    )
}

/// Kuruşu "1.234,56 TL" biçiminde yazar.
fn show_lira(kurus: u128) -> String {
    let lira = (kurus / 100).to_string();
    let mut grouped = String::new();
    for (at, digit) in lira.chars().enumerate() {
        if at > 0 && (lira.len() - at).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    format!("{grouped},{:02} TL", kurus % 100)
}

/// Dış ticaret, bütün oyun: pazar × mal × yön başına birim ve değer, gümrük,
/// son ay hazine. Kurallarda dış pazar yoksa bölüm yoktur. Adlar veriden.
fn render_foreign(section: &Section) -> String {
    let reports = section.history.reports();
    let all: Vec<_> = reports.iter().filter_map(|r| r.foreign.as_ref()).collect();
    let Some(last) = all.last() else {
        return String::new();
    };
    let mut flows = std::collections::BTreeMap::<(usize, Kind, bool), (u128, u128)>::new();
    for route in all.iter().flat_map(|f| &f.routes) {
        let out = route.direction == Direction::Export;
        let unit = match route.direction {
            Direction::Import => u128::from(route.price) + u128::from(route.sea_freight),
            Direction::Export => u128::from(route.price),
        };
        let entry = flows.entry((route.partner, route.good, out)).or_default();
        *entry = (
            entry.0 + u128::from(route.units),
            entry.1 + u128::from(route.units) * unit,
        );
    }
    let rows = flows.iter().fold(String::new(), |mut html, ((partner, good, out), (units, value))| {
        let _ = write!(
            html,
            r#"<tr><th scope="row">{}</th><td>{}</td><td>{}</td><td>{units}</td><td>{}</td></tr>"#,
            escape(section.names.market(*partner)),
            escape(section.names.good(*good)),
            if *out { "ihracat" } else { "ithalat" },
            show_lira(*value),
        );
        html
    });
    let total = |f: fn(&crate::ForeignReport) -> u64| -> u128 {
        all.iter().map(|r| u128::from(f(r))).sum()
    };
    let spent = |d: Direction| -> u128 { all.iter().map(|r| r.value(d).1).sum() };
    let tax: u128 = (reports.iter())
        .map(|r| u128::from(r.state.dividend_tax))
        .sum();
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Dış ticaret: {title}"><table>
<caption>Dış ticaret, bütün oyun (yedi bölge). Ticareti devletin ofisi yapar; üretici kendi fiyatını alır, gümrük hazineye gider. İthalatın değeri sınırdadır (pazar fiyatı ve dış taşıma). İthalat {}, ihracat {}; ithalat gümrüğü {}, ihracat vergisi {}; oyundan çıkan kâr paylarının vergisi {}; son ay hazine {}.</caption>
<thead><tr><th scope="col">Pazar</th><th scope="col">Mal</th><th scope="col">Yön</th><th scope="col">Birim</th><th scope="col">Değer</th></tr></thead>
<tbody>{rows}</tbody></table></div>{}"#,
        show_lira(spent(Direction::Import)),
        show_lira(spent(Direction::Export)),
        show_lira(total(|r| r.import_tariffs)),
        show_lira(total(|r| r.export_tariffs)),
        show_lira(tax),
        show_lira(u128::from(last.treasury)),
        render_tariffs(section),
        title = escape(section.title),
    )
}

/// Otomatik gümrüğün değişimleri, ay sırasıyla; değişim yoksa boş.
fn render_tariffs(section: &Section) -> String {
    let rows = (section.history.reports().iter())
        .flat_map(|r| r.state.reviews.iter().map(move |v| (r.society.month, v)))
        .filter_map(|(month, v)| Some((month, v, v.outcome.code()?)))
        .fold(String::new(), |mut html, (month, v, code)| {
            let reason = match code {
                "protect" => "yerli üretici ithalata yeniliyor",
                "scarce" => "kıtlık",
                _ => "başlangıç değerine dönüş",
            };
            let _ = write!(
                html,
                r#"<tr><th scope="row">{month}</th><td>{}</td><td>{}</td><td>{}</td><td>{reason}</td></tr>"#,
                escape(section.names.good(v.good)),
                show_percent(u64::from(v.before)),
                show_percent(u64::from(v.after)),
            );
            html
        });
    if rows.is_empty() {
        return String::new();
    }
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Gümrük değişimleri: {title}"><table>
<caption>Otomatik gümrük: devlet her malın ithalat gümrüğünü dönem dönem gözden geçirir. Yerli üreticiyi ithalat yeniyorsa yükseltir, kıtlıkta indirir, ikisi de yoksa başlangıç değerine döner.</caption>
<thead><tr><th scope="col">Ay</th><th scope="col">Mal</th><th scope="col">Önce</th><th scope="col">Sonra</th><th scope="col">Sebep</th></tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        title = escape(section.title),
    )
}

fn render_facts(history: &History) -> String {
    let all = || (Region::ALL.into_iter()).flat_map(|region| markets(history, region));
    let stock = all().map(coverage).min().unwrap_or(0);
    let short = all().filter(|r| r.available < r.needed).count();
    // Durmuş (işsiz, kadrosuz) tesisin seviye kaybettiği aylar.
    let stopped = |companies: &mut dyn Iterator<Item = &CompanyReport>| {
        (companies.filter(|r| r.closed_places > 0 && r.staff == 0 && r.jobs == 0))
            .count()
            .to_string()
    };
    let reports = || history.reports().iter();
    let mut plants = (reports()
        .flat_map(|r| (0..Region::COUNT).flat_map(move |i| consumers(r, i))))
    .map(|f| &f.company);
    let mut raws =
        (reports().flat_map(|r| (0..Region::COUNT).flat_map(|i| raws(r, i)))).map(|f| &f.company);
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
        ("Durmuş gıda tesisinin küçüldüğü ay", stopped(&mut plants)),
        (
            "Durmuş ham madde tesisinin küçüldüğü ay",
            stopped(&mut raws),
        ),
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
    let made: u64 = (reports().flat_map(|r| (0..Region::COUNT).flat_map(|i| raws(r, i))))
        .map(|f| f.company.produced)
        .sum();
    (sent.saturating_mul(10_000)).checked_div(made).unwrap_or(0)
}

/// Küçük oranlar %0 görünmesin diye iki basamaklı.
fn show_percent(bps: u64) -> String {
    format!("%{},{:02}", bps / 100, bps % 100)
}

type Chart = (String, Unit, Vec<Line>);

/// Bir bölgedeki tesislerin toplamı.
fn sum(plants: &[&FacilityReport], value: fn(&FacilityReport) -> u64) -> u64 {
    plants.iter().map(|f| value(f)).sum()
}

fn mean(plants: &[&FacilityReport], value: fn(&FacilityReport) -> u64) -> u64 {
    let count = u64::try_from(plants.len()).unwrap_or(u64::MAX);
    sum(plants, value).checked_div(count).unwrap_or(0)
}

/// Hanelere satan türler, ilk aydaki pazar sırasıyla.
fn consumer_kinds(history: &History, region: Region) -> Vec<Kind> {
    (history.reports().first())
        .map(|r| {
            r.regions[region.index()]
                .markets
                .iter()
                .map(|m| m.good)
                .collect()
        })
        .unwrap_or_default()
}

/// Hanelere satan bir türün grafikleri; başlıklarda tesisin ve malın adı.
fn consumer_charts(history: &History, region: Region, kind: Kind, names: &Names) -> Vec<Chart> {
    let i = region.index();
    let line = |name, class, value: fn(&[&FacilityReport]) -> u64| Line {
        name,
        class,
        values: (history.reports().iter())
            .map(|r| {
                let plants: Vec<&FacilityReport> = consumers(r, i)
                    .into_iter()
                    .filter(|f| f.kind == kind)
                    .collect();
                value(&plants)
            })
            .collect(),
    };
    let market = |name, class, value: fn(&MarketReport) -> u64| Line {
        name,
        class,
        values: (markets(history, region).filter(|m| m.good == kind))
            .map(value)
            .collect(),
    };
    let (plant, good) = (names.facility(kind), names.good(kind));
    // Pazar fiyatı kuralında pazarın bazı da çizilir.
    let base = Line {
        name: "Baz",
        class: "c",
        values: (history.reports().iter())
            .map(|r| {
                (r.prices.iter())
                    .find(|p| p.region == i && p.good == kind)
                    .map_or(0, |p| p.base)
            })
            .collect(),
    };
    let mut unit = vec![
        market("Fiyat", "a", |r| r.price),
        line("Birim maliyet", "b", |plants| {
            mean(plants, |r| r.company.unit_cost)
        }),
    ];
    if base.values.iter().any(|v| *v > 0) {
        unit.push(base);
    }
    vec![
        (
            format!("{plant}: işler"),
            Unit::Count,
            vec![
                line("Açılan iş", "a", |plants| {
                    sum(plants, |r| r.company.jobs)
                }),
                line("Çalışan", "b", |plants| sum(plants, |r| r.company.staff)),
            ],
        ),
        (
            format!("Ay başı {good} stoğu / ihtiyaç"),
            Unit::Percent,
            vec![market("Stok", "a", coverage)],
        ),
        (format!("{good}: birim (lira)"), Unit::Money, unit),
        (
            format!("{plant}: ortalama fazla maaş"),
            Unit::Percent,
            vec![line("Fazla maaş", "a", |plants| {
                mean(plants, |r| r.company.premium_bps.into())
            })],
        ),
    ]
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
            "Ay başı ham madde stoğu".to_owned(),
            Unit::Count,
            vec![
                line("Üreticide", "a", |r, i| {
                    raws(r, i).map(|f| f.company.opening_stock).sum()
                }),
                line("Gıda tesislerinde", "b", |r, i| {
                    sum(&consumers(r, i), |r| {
                        r.materials.iter().map(|m| m.opening).sum()
                    })
                }),
            ],
        ),
        (
            "Bölgeler arası ham madde".to_owned(),
            Unit::Count,
            vec![
                line("Alınan", "a", |r, i| {
                    sum(&consumers(r, i), |r| {
                        r.materials.iter().map(|m| m.imported).sum()
                    })
                }),
                line("Satılan", "b", |r, i| r.regions[i].exported.iter().sum()),
            ],
        ),
    ]
}

fn render_region(history: &History, names: &Names, region: Region) -> String {
    let consumers = consumer_kinds(history, region);
    let charts = (consumers.iter())
        .map(|kind| consumer_charts(history, region, *kind, names))
        .chain([material_charts(history, region)]);
    let figures = (charts.flatten()).fold(String::new(), |html, (title, unit, lines)| {
        html + &render_figure(region, &title, unit, &lines)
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

/// Oyun boyunca firmaların tür başına satın alma ve kurdurma sayısı.
fn deals(history: &History, kind: Kind) -> (usize, usize) {
    let reports = || history.reports().iter();
    let bought = reports()
        .flat_map(|r| &r.purchases)
        .filter(|d| d.kind == kind);
    let built = reports().flat_map(|r| &r.builds).filter(|d| d.kind == kind);
    (bought.count(), built.count())
}

/// Seviye sahipleri, son ay: her bölgenin her tesisinde bağımsız ve firma
/// seviyeleri; altında oyun boyunca tür başına firma işleri.
fn render_owners(section: &Section) -> String {
    let world = section.history.last();
    let firms = world.firms().len();
    if firms == 0 {
        return String::new();
    }
    let head = (1..=firms).fold(String::new(), |mut html, firm| {
        let _ = write!(html, r#"<th scope="col">Firma {firm}</th>"#);
        html
    });
    let row = |region: Region, name: String, held: &Holdings| {
        let cells = (0..firms).fold(String::new(), |mut html, firm| {
            let _ = write!(html, "<td>{}</td>", held.levels_of(firm));
            html
        });
        format!(
            r#"<tr><th scope="row">{} {name}</th><td>{}</td><td>{}</td><td>{}</td>{cells}</tr>"#,
            region.name(),
            held.total(),
            held.independent_levels(),
            held.public_levels(),
        )
    };
    let rows = (section.regions.iter()).fold(String::new(), |html, region| {
        let each = world.facilities(*region).iter().zip(world.ledgers(*region));
        html + &each
            .map(|(plant, held)| row(*region, section.names.facility(plant.kind).to_owned(), held))
            .collect::<String>()
    });
    let kinds = (section.regions.first()).map_or_else(Vec::new, |region| {
        let plants = world.facilities(*region).iter();
        plants.map(|p| p.kind).collect()
    });
    let done = kinds.iter().fold(String::new(), |mut text, kind| {
        let (bought, built) = deals(&section.history, *kind);
        let _ = write!(
            text,
            " {}: {bought} satın alma, {built} kurdurma.",
            section.names.facility(*kind)
        );
        text
    });
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Seviye sahipleri: {title}"><table>
<caption>Seviye sahipleri, son ay. Oyun boyunca firmaların işleri (yedi bölge):{done}</caption>
<thead><tr><th scope="col">Bölge ve tesis</th><th scope="col">Seviye</th><th scope="col">Bağımsız</th><th scope="col">Devlet</th>{head}</tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        title = escape(section.title),
    )
}

/// Son ay; toplum değerleri "şirketli / şirketsiz" olarak yazılır. Kararlar
/// her tesis için ayrı satırdadır.
fn render_table(section: &Section) -> String {
    let rows = (section.regions.iter())
        .flat_map(|region| render_rows(section, *region))
        .collect::<String>();
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Son ay: {title}"><table>
<caption>Son ay. Nüfus, işsizlik ve refah: şirketli / gıdanın senaryodan geldiği şirketsiz oyun. Her satır bir tesistir; bölgenin sayıları her tesiste aynıdır. Kasa, o ay ödenen maaşın kaç katı olduğudur.</caption>
<thead><tr><th scope="col">Bölge ve tesis</th><th scope="col">Nüfus</th><th scope="col">İşsizlik %</th><th scope="col">Refah (0–100)</th><th scope="col">Çalışan / iş</th><th scope="col">Kasa</th><th scope="col">Kadro kararı</th><th scope="col">Fazla maaş</th><th scope="col">Maaş kararı</th><th scope="col">Dışarıdan girdi</th></tr></thead>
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
    let row = |plant: &FacilityReport| {
        let r = &plant.company;
        let cash = (r.closing_cash.saturating_mul(10))
            .checked_div(r.wages)
            .map_or_else(|| "–".to_owned(), |c| format!("{},{} ay", c / 10, c % 10));
        format!(
            r#"<tr><th scope="row">{} {}</th>{society}<td>{} / {}</td><td>{cash}</td><td>{}</td><td>%{}</td><td>{}</td><td>{}</td></tr>"#,
            region.name(),
            section.names.facility(plant.kind),
            r.staff,
            r.jobs,
            r.decision.name(),
            percent(u64::from(r.premium_bps)),
            r.pay_decision.name(),
            (plant.materials.iter())
                .map(|m| m.reason.name())
                .collect::<Vec<_>>()
                .join(", "),
        )
    };
    month.facilities[i].iter().map(row).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(rules: &crate::CompanyRules) -> Section {
        let scenario = moneywar_society::Scenario::from_json(include_str!(
            "../../moneywar-society/scenarios/baseline.json"
        ))
        .unwrap();
        let simulation = crate::Simulation::new(&scenario, rules).unwrap();
        let (history, control) = (simulation.run(3).unwrap(), simulation.control(3).unwrap());
        Section {
            title: "t",
            text: "t",
            regions: vec![Region::ALL[0]],
            names: rules.names(),
            history,
            control,
        }
    }

    fn shipped() -> crate::CompanyRules {
        crate::CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    /// Sahiplik tablosu iki türü de yazar: her gösterilen bölgede gıda tesisi
    /// ve tarla satırı (adlar veriden), tür başına iş sayıları.
    #[test]
    fn the_owner_table_shows_food_and_raw_levels() {
        let section = section(&shipped());
        let html = render_owners(&section);
        let world = section.history.last();
        let raw = world.ledger(Region::ALL[0], Kind::RAW).unwrap().total();
        assert!(html.contains(&format!("{} gıda tesisi</th>", Region::ALL[0].name())));
        assert!(html.contains(&format!("tarla</th><td>{raw}</td><td>{raw}</td>")));
        assert!(html.contains("tarla: 0 satın alma"));
        assert!(html.contains("Firma 5"));
    }

    /// Tesis ve mal adları veriden gelir: yeniden adlandırılan tür ve mal
    /// tablolarda ve grafik başlıklarında yeni adıyla görünür.
    #[test]
    fn names_come_from_the_data() {
        let mut rules = shipped();
        rules.facilities[0].name = "fırın".to_owned();
        rules.goods[0].name = "ekmek".to_owned();
        let names = rules.names();
        assert_eq!(names.facility(Kind::FOOD), "fırın");
        assert_eq!(names.good(Kind::FOOD), "ekmek");
        assert_eq!(
            (names.facility(Kind::RAW), names.good(Kind::RAW)),
            ("tarla", "tahıl")
        );
        let section = section(&rules);
        let html = render_section(&section);
        assert!(html.contains(&format!("{} fırın</th>", Region::ALL[0].name())));
        assert!(html.contains("Ay başı ekmek stoğu / ihtiyaç"));
        assert!(!html.contains("gıda tesisi</th>"));
    }

    #[test]
    fn text_cannot_break_out_of_html() {
        assert_eq!(escape(r#"a<b & "c""#), "a&lt;b &amp; &quot;c&quot;");
    }
}
