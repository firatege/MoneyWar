//! Kriz ile krizsiz eşini karşılaştıran rapor bölümü.

use std::{fmt::Write as _, ops::Range};

use crate::{
    Comparison, History, Need, NeedReport, Region, RegionFlow, WellbeingReport,
    chart::{Pair, pair},
    format::{basis_points, difference, escape, number, table},
    labor::{Job, LaborReport},
};

/// Grafiklerde krizden önce ve sonra gösterilen aylar.
const BEFORE: usize = 12;
const AFTER: usize = 48;
const TOP_CAUSES: usize = 3;

/// Bir geçmişin verilen ayındaki değeri.
type Metric<'a> = &'a dyn Fn(&History, usize) -> u64;

/// Tablo satırı: ad ve aylık kayıttan okunan sayı.
type Flow<T> = (&'static str, fn(&T) -> u64);

pub(crate) fn push_crisis(page: &mut String, i: usize, data: &Comparison) {
    let scenario = &data.scenario;
    let _ = write!(
        page,
        "<section class=\"scenario crisis\" id=\"kriz-{i}\" aria-labelledby=\"kriz-baslik-{i}\">\
         <h2 id=\"kriz-baslik-{i}\">{}</h2><p>{}</p><ul>",
        escape(&scenario.name),
        escape(&scenario.description)
    );
    for event in &scenario.events {
        let _ = write!(
            page,
            "<li><strong>{}</strong>: {}–{}. ay",
            escape(&event.name),
            event.from_month,
            event.to_month
        );
        if event.recovery_months > 0 {
            let _ = write!(page, ", sonra {} ayda normale dönüş", event.recovery_months);
        }
        page.push_str("</li>");
    }
    page.push_str("</ul>");

    let affected: Vec<(Region, Window)> = Region::ALL
        .into_iter()
        .filter_map(|region| Some((region, window(data, region)?)))
        .collect();
    if affected.is_empty() {
        page.push_str("<p>Bu çalışmada kriz henüz başlamadı.</p></section>");
        return;
    }
    page.push_str(
        "<p>Krizsiz hâl, olaylar dışında tamamen aynı senaryodur. Bu yüzden aradaki \
         fark krizden gelir. Gelir grupları tek tek haneleri göstermez.</p>\
         <ul class=\"legend\"><li><i class=\"shock\"></i>Krizli (düz çizgi)</li>\
         <li><i class=\"control\"></i>Krizsiz (kesikli çizgi)</li>\
         <li><i class=\"event\"></i>İlk olaydan son olaya kadar</li></ul>",
    );
    for (region, window) in &affected {
        push_region(page, data, *region, window);
    }
    page.push_str("</section>");
}

/// Grafiklerin ve tabloların ay aralığı.
struct Window {
    shown: Range<usize>,
    /// İlk olayın başından son olayın sonuna kadar (düzelme ayları hariç).
    event: Range<usize>,
}

/// Bölgeyi etkileyen olay yoksa ya da henüz başlamadıysa `None`.
fn window(data: &Comparison, region: Region) -> Option<Window> {
    let month = |value: u32| usize::try_from(value).unwrap_or(usize::MAX);
    let events = || {
        let all = data.scenario.events.iter();
        all.filter(|event| event.applies_to(region))
    };
    let last = data.shock.reports.len();
    let start = month(events().map(|e| e.from_month).min()?);
    let end = month(events().map(|e| e.to_month).max()?).min(last);
    (start <= last).then(|| Window {
        shown: start.saturating_sub(BEFORE).max(1)..end.saturating_add(AFTER).min(last) + 1,
        event: start..end,
    })
}

fn wellbeing(history: &History, month: usize, region: Region) -> &WellbeingReport {
    &history.reports[month - 1].wellbeing[region.index()]
}

fn push_region(page: &mut String, data: &Comparison, region: Region, window: &Window) {
    let name = region.name();
    let score = |h: &History, m: usize| u64::from(h.states[m].wellbeing(region));
    let worst = window
        .shown
        .clone()
        .min_by_key(|m| score(&data.shock, *m))
        .unwrap_or(window.event.start);
    let _ = write!(
        page,
        "<h3>{name}</h3><p class=\"big\">{} → {}</p>\
         <p class=\"muted\">Refah: krizsiz ve krizli, en düşük olduğu {worst}. ayda</p>\
         <div class=\"compare\">",
        basis_points(score(&data.control, worst)),
        basis_points(score(&data.shock, worst))
    );
    let food = Need::Food as usize;
    let charts: [(&str, Metric<'_>); 4] = [
        ("Refah", &score),
        ("İşsizlik", &|h, m| {
            h.states[m].labor(region).unemployment_bps()
        }),
        ("Gıda karşılaması", &|h, m| {
            u64::from(wellbeing(h, m, region).needs[food].coverage_bps)
        }),
        ("Korunan gelir", &|h, m| {
            h.reports[m - 1].income[region.index()].protected_bps
        }),
    ];
    for (title, value) in charts {
        push_chart(page, data, window, &format!("{name}: {title}"), value);
    }
    page.push_str("</div>");
    push_timeline(page, data, region, window, worst);
    push_causes(page, data, region, worst);
    push_job_flows(page, data, region, window);
    push_population(page, data, region);
}

fn push_chart(
    page: &mut String,
    data: &Comparison,
    window: &Window,
    title: &str,
    value: Metric<'_>,
) {
    let series = |h: &History| -> Vec<u64> { window.shown.clone().map(|m| value(h, m)).collect() };
    let _ = write!(
        page,
        "<figure><figcaption>{title}</figcaption>{}</figure>",
        pair(&Pair {
            label: &format!("{title}, krizli ve krizsiz. Değerler aşağıdaki tabloda."),
            shock: &series(&data.shock),
            control: &series(&data.control),
            first_month: window.shown.start,
            event: window.event.clone(),
        })
    );
}

/// Krizin önemli ayları: öncesi, başlangıcı, en kötü ayı, sonu ve sonrası.
fn key_months(window: &Window, worst: usize, last: usize) -> Vec<usize> {
    let (start, end) = (window.event.start, window.event.end);
    let after = [0, 12, 24, 48].map(|months| end + months);
    let mut months: Vec<usize> = [start.saturating_sub(1), start, start + 1, worst, last]
        .into_iter()
        .chain(after)
        .filter(|month| (1..=last).contains(month))
        .collect();
    months.sort_unstable();
    months.dedup();
    months
}

fn push_timeline(
    page: &mut String,
    data: &Comparison,
    region: Region,
    window: &Window,
    worst: usize,
) {
    let both = |value: &dyn Fn(&History) -> u64| {
        format!(
            "{} / {}",
            basis_points(value(&data.shock)),
            basis_points(value(&data.control))
        )
    };
    let gap =
        |value: &dyn Fn(&History) -> u64| difference(value(&data.shock), value(&data.control));
    let rows: Vec<Vec<String>> = key_months(window, worst, data.shock.reports.len())
        .into_iter()
        .map(|m| {
            vec![
                format!("{m}. ay"),
                both(&|h| u64::from(h.states[m].wellbeing(region))),
                both(&|h| h.states[m].labor(region).unemployment_bps()),
                both(&|h| {
                    u64::from(wellbeing(h, m, region).needs[Need::Food as usize].coverage_bps)
                }),
                both(&|h| h.reports[m - 1].income[region.index()].protected_bps),
                gap(&|h| h.states[m].labor(region).employed()),
                gap(&|h| h.states[m].region(region).total()),
            ]
        })
        .collect();
    page.push_str(&table(
        &format!("{}: kriz zaman çizelgesi", region.name()),
        "Yüzdeler krizli / krizsiz. Farklar krizli − krizsiz.<br>\
         <span class=\"tag\">simülasyon</span>refah, gıda ve korunan gelir \
         <span class=\"tag\">hesaplanan</span>işsizlik ve farklar",
        &[
            "Ay",
            "Refah",
            "İşsizlik",
            "Gıda",
            "Korunan gelir",
            "Çalışan farkı",
            "Nüfus farkı",
        ],
        &rows,
    ));
}

fn push_causes(page: &mut String, data: &Comparison, region: Region, month: usize) {
    let report = wellbeing(&data.shock, month, region);
    let mut needs: Vec<(Need, &NeedReport)> = Need::ALL.into_iter().zip(&report.needs).collect();
    needs.sort_by_key(|(_, need)| std::cmp::Reverse(need.loss()));
    let rows: Vec<Vec<String>> = needs
        .into_iter()
        .filter(|(_, need)| need.loss() > 0)
        .take(TOP_CAUSES)
        .map(|(need, r)| {
            vec![
                need.name().to_string(),
                basis_points(u64::from(r.loss())),
                basis_points(u64::from(r.base_loss)),
                basis_points(u64::from(r.priority_loss)),
                basis_points(u64::from(r.severe_loss)),
                describe_gap(r),
                number(u64::from(r.shortage_months)),
                advice(need, r),
            ]
        })
        .collect();
    let _ = write!(
        page,
        "<h4>Refahı en çok ne düşürdü? ({month}. ay)</h4>\
         <p>Koşulların gösterdiği hedef {}, refah {}. Puan hedefe her ay yavaşça yaklaşır; \
         aradaki fark bu gecikmedir. Gıda ve ısınmada arz eksiğinin kaybı ilk ay sayılmaz; para eksiği sayılır. \
         Bu tolerans ancak 12 normal aydan sonra yenilenir.</p>",
        basis_points(u64::from(report.target)),
        basis_points(u64::from(report.after))
    );
    page.push_str(&table(
        &format!("{}: refah kayıpları", region.name()),
        "Kayıplar yüzde puan olarak. Toplam = temel + öncelik + ağır eksik.<br>\
         <span class=\"tag\">simülasyon</span>bütün kayıplar ve eksikler",
        &[
            "İhtiyaç",
            "Toplam kayıp",
            "Temel",
            "Toplumun önceliği",
            "Ağır eksik",
            "Eksiğin nedeni",
            "Kaç aydır %5'ten fazla eksik",
            "Ne düzeltir?",
        ],
        &rows,
    ));
}

fn describe_gap(need: &NeedReport) -> String {
    let parts = [
        ("arz eksik", need.gap.supply),
        ("para eksik", need.gap.money),
        ("ikisi de eksik", need.gap.both),
    ];
    parts
        .into_iter()
        .filter(|(_, bps)| *bps > 0)
        .map(|(name, bps)| format!("{name} {}", basis_points(u64::from(bps))))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Eksiğin nedenine göre öneri; fiziksel eksikte gereken miktar da yazılır.
fn advice(need: Need, report: &NeedReport) -> String {
    let missing = number(report.needed.saturating_sub(report.supplied));
    let has_supply_gap = report.gap.supply + report.gap.both > 0;
    let has_money_gap = report.gap.money + report.gap.both > 0;
    let money = "daha yüksek gelir ya da daha düşük fiyat";
    match (need, has_supply_gap, has_money_gap) {
        (Need::Work, ..) => format!("{missing} kişiye daha iş"),
        (_, true, true) => format!("{missing} birim arz, ayrıca {money}"),
        (_, true, false) => format!("{missing} birim arz"),
        _ => money.to_string(),
    }
}

/// Kriz boyunca iş hareketleri ve son kriz ayında işe alımı sınırlayan neden.
fn push_job_flows(page: &mut String, data: &Comparison, region: Region, window: &Window) {
    let labor =
        |h: &History, m: usize| -> LaborReport { h.reports[m - 1].labor[region.index()].clone() };
    let months = window.event.start..=window.event.end;
    let total = |h: &History, f: fn(&LaborReport) -> u64| -> String {
        number(months.clone().map(|m| f(&labor(h, m))).sum())
    };
    let flows: [Flow<LaborReport>; 4] = [
        ("İşten çıkarma", |l| l.layoffs.iter().sum()),
        ("Normal işten ayrılma", |l| l.turnover),
        ("İşe alım", |l| l.hires.iter().sum()),
        ("Yeni yetişkin", |l| l.entrants),
    ];
    let rows: Vec<Vec<String>> = flows
        .into_iter()
        .map(|(name, f)| {
            vec![
                name.to_string(),
                total(&data.shock, f),
                total(&data.control, f),
            ]
        })
        .collect();
    page.push_str("<h4>İşlerde ne oldu?</h4>");
    page.push_str(&table(
        &format!("{}: iş hareketleri", region.name()),
        "Bölgedeki ilk olaydan son olaya kadar toplam.<br><span class=\"tag\">simülasyon</span>bütün sayılar",
        &["Hareket", "Krizli", "Krizsiz"],
        &rows,
    ));

    let end = labor(&data.shock, window.event.end);
    let _ = write!(page, "<p>{}. ayda işe alımı sınırlayan: ", window.event.end);
    let is_open = |job: &Job| *job != Job::Craft || end.posts[Job::Craft as usize] > 0;
    let limits = Job::ALL.into_iter().filter(is_open).map(|job| {
        let j = job as usize;
        format!(
            "{} işler — {} ({} boş iş, {} uygun işsiz)",
            job.name().to_lowercase(),
            end.limits[j].name(),
            number(end.vacancies[j]),
            number(end.qualified_seekers[j])
        )
    });
    page.push_str(&limits.collect::<Vec<String>>().join("; "));
    page.push_str(".</p>");
}

fn push_population(page: &mut String, data: &Comparison, region: Region) {
    let total = |h: &History, f: fn(&RegionFlow) -> u64| -> String {
        let flows = h.reports.iter().map(|r| &r.flows[region.index()]);
        number(flows.map(f).sum())
    };
    let flows: [Flow<RegionFlow>; 6] = [
        ("Doğum", |f| f.births),
        ("Gıda yüzünden azalan doğum", |f| f.lost_births[0]),
        ("Konut yüzünden azalan doğum", |f| f.lost_births[1]),
        ("Gelir yüzünden azalan doğum", |f| f.lost_births[2]),
        ("Ertelenip geri dönen doğum", |f| f.recovered_births),
        ("Gıda ve bakım eksikliğinin eklediği ölüm", |f| {
            f.extra_deaths.iter().sum()
        }),
    ];
    let rows: Vec<Vec<String>> = flows
        .into_iter()
        .map(|(name, f)| {
            vec![
                name.to_string(),
                total(&data.shock, f),
                total(&data.control, f),
            ]
        })
        .collect();
    page.push_str("<h4>Nüfus nasıl etkilendi?</h4>");
    page.push_str(&table(
        &format!("{}: nüfus etkileri", region.name()),
        "Bütün sürenin toplamı. Doğumlar koşullara 9 ay sonra tepki verir. Ölüm etkisi oyun \
         için yumuşatıldı; gerçek kıtlık daha hızlı öldürebilir.<br>\
         <span class=\"tag\">simülasyon</span>bütün sayılar",
        &["Neden", "Krizli", "Krizsiz"],
        &rows,
    ));
}
