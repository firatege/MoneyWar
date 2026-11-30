//! Tek dosyalık Türkçe rapor: betik yok, ağ erişimi yok.

use std::fmt::Write as _;

use crate::{
    Comparison, History, People, Region, RegionFlow, Scenario, State,
    chart::{age_bars, bands, line, nice_max},
    format::{change, duration, escape, number, percent},
    html_crisis::push_crisis,
    html_life::push_life,
};

const STYLE: &str = include_str!("report.css");

/// Tablodaki satır aralığı: 10 yıl.
const TABLE_MONTHS: usize = 120;

/// Krizleri ve senaryoları gösteren, kendi kendine yeten HTML sayfası.
pub fn render_html(runs: &[(Scenario, History)], crises: &[Comparison]) -> String {
    let max = nice_max(
        runs.iter()
            .flat_map(|(_, h)| h.states.iter().map(State::total))
            .max()
            .unwrap_or(0),
    );
    let mut page = String::from(
        "<!doctype html><html lang=\"tr\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <meta http-equiv=\"Content-Security-Policy\" \
         content=\"default-src 'none'; style-src 'unsafe-inline'; \
         base-uri 'none'; form-action 'none'\">\
         <title>Toplum raporu</title><style>",
    );
    page.push_str(STYLE);
    page.push_str("</style></head><body>");
    push_header(&mut page, runs, crises);
    page.push_str("<main>");
    for (i, crisis) in crises.iter().enumerate() {
        push_crisis(&mut page, i, crisis);
    }
    if !runs.is_empty() {
        push_comparison(&mut page, runs, max);
    }
    for (i, (scenario, history)) in runs.iter().enumerate() {
        push_scenario(&mut page, i, scenario, history);
    }
    page.push_str(
        "</main><footer class=\"muted\"><p>Her ay sırayla nüfus, iş, gelir ve refah \
         hesaplanır. 0–64 arası yaşlar tek tek izlenir; emeklilik 65 yaşında olur. 65 yaş üstü \
         tek gruptur. Gıda, konut ve ısınmada arz ile para eksiğinin büyüğü sayılır; bu, \
         gerçek eksiği olduğundan az gösterebilir.</p></footer></body></html>",
    );
    page
}

fn push_header(page: &mut String, runs: &[(Scenario, History)], crises: &[Comparison]) {
    page.push_str(
        "<header><p class=\"muted\">Toplum simülasyonu · 1–8. aşamalar</p>\
         <h1>Yedi bölgede yaşam</h1>\
         <p class=\"note\"><strong>Bu sayılar oyun dengesi içindir, gerçek istatistik değildir.</strong> ",
    );
    page.push_str(
        if runs
            .iter()
            .map(|(s, _)| s)
            .chain(crises.iter().map(|c| &c.scenario))
            .all(has_identical_regions)
        {
            "Bu aşamada 7 bölge aynı değerlerle başlar; kriz olmadıkça sonuçları da aynıdır. "
        } else {
            "Bölgelerin başlangıç değerleri birbirinden farklı olabilir. "
        },
    );
    let has_migration = runs.iter().any(|(s, _)| s.migration.is_some());
    page.push_str(if has_migration {
        "Göç yalnız göç tablosu olan senaryolarda açıktır."
    } else {
        "Göç kapalıdır."
    });
    page.push_str(
        "</p>\
         <p><span class=\"tag\">senaryo</span>başlangıç değerleri, oranlar, işler, arz ve olaylar<br>\
         <span class=\"tag\">simülasyon</span>nüfus, çalışanlar, ihtiyaçlar ve refah<br>\
         <span class=\"tag\">hesaplanan</span>yüzdeler, ortalamalar ve farklar</p>\
         <nav aria-label=\"Senaryolar\"><ul>",
    );
    for (i, crisis) in crises.iter().enumerate() {
        let _ = write!(
            page,
            "<li><a href=\"#kriz-{i}\">{}</a></li>",
            escape(&crisis.scenario.name)
        );
    }
    for (i, (scenario, _)) in runs.iter().enumerate() {
        let _ = write!(
            page,
            "<li><a href=\"#senaryo-{i}\">{}</a></li>",
            escape(&scenario.name)
        );
    }
    page.push_str("</ul></nav></header>");
}

fn has_identical_regions(scenario: &Scenario) -> bool {
    scenario.regions.windows(2).all(|pair| pair[0] == pair[1])
}

fn push_comparison(page: &mut String, runs: &[(Scenario, History)], max: u64) {
    page.push_str(
        "<h2>Toplam nüfus nasıl değişti?</h2>\
         <p class=\"muted\">Grafiklerin ölçeği aynı. Değerleri görmek için üzerine gel.<br>\
         <span class=\"tag\">simülasyon</span>nüfus <span class=\"tag\">hesaplanan</span>değişim</p>\
         <div class=\"compare\">",
    );
    for (scenario, history) in runs {
        let (from, to) = (history.first().total(), history.last().total());
        let values: Vec<u64> = history.states.iter().map(State::total).collect();
        let label = format!("{}: nüfus {} → {}", scenario.name, number(from), number(to));
        let _ = write!(
            page,
            "<figure><figcaption>{}</figcaption><p class=\"big\">{}</p>\
             <p class=\"muted\">{} içinde {}</p>{}</figure>",
            escape(&scenario.name),
            number(to),
            duration(history.last().month()),
            change(from, to),
            line(&label, &values, max, 190)
        );
    }
    page.push_str("</div>");
}

fn push_scenario(page: &mut String, i: usize, scenario: &Scenario, history: &History) {
    let _ = write!(
        page,
        "<section class=\"scenario\" id=\"senaryo-{i}\" aria-labelledby=\"baslik-{i}\">\
         <h2 id=\"baslik-{i}\">{}</h2><p>{}</p><ul class=\"legend\">",
        escape(&scenario.name),
        escape(&scenario.description)
    );
    for (class, name, _) in bands(history.first().region(Region::Marmara)) {
        let _ = write!(page, "<li><i class=\"{class}\"></i>{name}</li>");
    }
    page.push_str(
        "</ul><p class=\"muted\"><span class=\"tag\">senaryo</span>“Başta” yaş dağılımı \
         <span class=\"tag\">simülasyon</span>nüfus, “Sonda” yaş dağılımı, doğum ve ölüm \
         <span class=\"tag\">hesaplanan</span>değişim ve yüzdeler</p><div class=\"regions\">",
    );
    for region in Region::ALL {
        push_region(page, scenario, history, region);
    }
    page.push_str("</div>");
    push_decades(page, &scenario.name, history);
    push_region_table(page, &scenario.name, history);
    push_life(page, scenario, history);
    page.push_str("</section>");
}

fn push_region(page: &mut String, scenario: &Scenario, history: &History, region: Region) {
    let (first, last) = (
        history.first().region(region),
        history.last().region(region),
    );
    let values: Vec<u64> = history
        .states
        .iter()
        .map(|s| s.region(region).total())
        .collect();
    let max = nice_max(values.iter().copied().max().unwrap_or(0));
    let (births, deaths) = births_and_deaths(history, 0, history.reports.len(), Some(region));
    let name = region.name();
    let population = format!("{}, {name}: aylık nüfus", scenario.name);
    let ages = format!(
        "{}, {name}: yaş dağılımı. Başta {}. Sonda {}.",
        scenario.name,
        describe_ages(first),
        describe_ages(last)
    );
    let _ = write!(
        page,
        "<article class=\"region\"><h3>{name}</h3>\
         <p><strong>{}</strong> kişi <span class=\"muted\">({})</span></p>{}{}\
         <p class=\"muted\">Doğum {} · Ölüm {}</p></article>",
        number(last.total()),
        change(first.total(), last.total()),
        line(&population, &values, max, 110),
        age_bars(&ages, first, last),
        number(births),
        number(deaths)
    );
}

fn describe_ages(people: &People) -> String {
    bands(people)
        .map(|(_, name, count)| format!("{name} {}", percent(count, people.total())))
        .join(", ")
}

fn push_decades(page: &mut String, name: &str, history: &History) {
    let last = history.states.len() - 1;
    let mut months: Vec<usize> = (0..last).step_by(TABLE_MONTHS).collect();
    months.push(last);

    let _ = write!(
        page,
        "<div class=\"scroll\" tabindex=\"0\" role=\"region\" aria-label=\"{0}: yıllara göre\">\
         <table><caption>{0}: ülke toplamı. Doğum ve ölümler önceki satırdan beri.<br>\
         <span class=\"tag\">senaryo</span>başlangıç nüfusu <span class=\"tag\">simülasyon</span>sonraki nüfus, doğum, ölüm \
         <span class=\"tag\">hesaplanan</span>yaş yüzdeleri</caption>\
         <thead><tr><th scope=\"col\">Geçen süre</th><th scope=\"col\">Nüfus</th>\
         <th scope=\"col\">0–14</th><th scope=\"col\">15–64</th><th scope=\"col\">65+</th>\
         <th scope=\"col\">Doğum</th><th scope=\"col\">Ölüm</th></tr></thead><tbody>",
        escape(name)
    );
    let mut previous = 0;
    for month in months {
        let state = &history.states[month];
        let total = state.total();
        let sum = |f: fn(&People) -> u64| Region::ALL.iter().map(|r| f(state.region(*r))).sum();
        let (births, deaths) = births_and_deaths(history, previous, month, None);
        let _ = write!(
            page,
            "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td>{}</td>\
             <td>{}</td><td>{}</td></tr>",
            if month == 0 {
                "Başlangıç".to_string()
            } else {
                duration(state.month())
            },
            number(total),
            percent(sum(People::children_total), total),
            percent(sum(People::adults_total), total),
            percent(sum(|p| p.elderly), total),
            number(births),
            number(deaths)
        );
        previous = month;
    }
    page.push_str("</tbody></table></div>");
}

fn push_region_table(page: &mut String, name: &str, history: &History) {
    let _ = write!(
        page,
        "<details><summary>Bölge sayılarını tablo olarak göster</summary>\
         <div class=\"scroll\" tabindex=\"0\" role=\"region\" aria-label=\"{0}: bölgeler\">\
         <table><caption>{0}: başlangıç ve son. Yaşlar sondaki kişi sayısıdır; \
         doğum ve ölümler bütün süre için.<br>\
         <span class=\"tag\">senaryo</span>Başta <span class=\"tag\">simülasyon</span>diğer sütunlar</caption>\
         <thead><tr><th scope=\"col\">Bölge</th><th scope=\"col\">Başta</th>\
         <th scope=\"col\">Sonda</th><th scope=\"col\">0–14</th><th scope=\"col\">15–64</th>\
         <th scope=\"col\">65+</th><th scope=\"col\">Doğum</th><th scope=\"col\">Ölüm</th>\
         </tr></thead><tbody>",
        escape(name)
    );
    for region in Region::ALL {
        let last = history.last().region(region);
        let (births, deaths) = births_and_deaths(history, 0, history.reports.len(), Some(region));
        let _ = write!(
            page,
            "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td>",
            region.name(),
            number(history.first().region(region).total()),
            number(last.total())
        );
        for (_, _, count) in bands(last) {
            let _ = write!(page, "<td>{}</td>", number(count));
        }
        let _ = write!(
            page,
            "<td>{}</td><td>{}</td></tr>",
            number(births),
            number(deaths)
        );
    }
    page.push_str("</tbody></table></div></details>");
}

/// `from..to` aylarındaki doğum ve ölümler; bölge verilmezse ülke toplamı.
fn births_and_deaths(
    history: &History,
    from: usize,
    to: usize,
    region: Option<Region>,
) -> (u64, u64) {
    let total = |f: fn(&RegionFlow) -> u64| -> u64 {
        history.reports[from..to]
            .iter()
            .map(|r| match region {
                Some(region) => f(&r.flows[region.index()]),
                None => r.flows.iter().map(f).sum(),
            })
            .sum()
    };
    (total(|f| f.births), total(RegionFlow::deaths))
}
