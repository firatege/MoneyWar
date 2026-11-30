//! Betiksiz (script içermeyen) satır içi SVG grafikler.
//!
//! Koordinatlar da tam sayıdır. Üzerine gelince çıkan değerler SVG
//! `<title>` ile verilir; aynı veriler raporda tablo olarak da vardır.

use std::{fmt::Write as _, ops::Range};

use crate::{
    People,
    format::{basis_points, escape, number, percent},
};

const WIDTH: u64 = 360;
const LEFT: u64 = 52;
const RIGHT: u64 = 8;
/// Yıl yazısının yaklaşık yarı genişliği.
const LABEL_HALF: u64 = 22;
const PLOT_WIDTH: u64 = WIDTH - LEFT - RIGHT;

const MONTHS_PER_YEAR: usize = 12;
const YEARS_PER_TICK: usize = 10;

/// `value / max` oranını `size` uzunluğuna çevirir.
fn scale(value: u64, max: u64, size: u64) -> u64 {
    (u128::from(value) * u128::from(size))
        .checked_div(u128::from(max))
        .and_then(|v| u64::try_from(v).ok())
        .unwrap_or(0)
        .min(size)
}

fn index(i: usize) -> u64 {
    u64::try_from(i).unwrap_or(u64::MAX)
}

/// Eksen için yuvarlak üst sınır: 1, 2 ya da 5 × 10ⁿ.
pub(crate) fn nice_max(value: u64) -> u64 {
    let mut base = 1u64;
    loop {
        for step in [1, 2, 5] {
            let candidate = base.saturating_mul(step);
            if candidate >= value {
                return candidate;
            }
        }
        base = base.saturating_mul(10);
    }
}

/// Aylık nüfus çizgisi. `max` ortak verilirse grafikler karşılaştırılabilir.
pub(crate) fn line(label: &str, values: &[u64], max: u64, height: u64) -> String {
    let (top, bottom) = (10, height - 22);
    let plot = bottom - top;
    let last = values.len().saturating_sub(1);
    let x = |i: usize| LEFT + scale(index(i), index(last).max(1), PLOT_WIDTH);
    let y = |v: u64| bottom - scale(v, max, plot);

    let mut svg = format!(
        "<svg viewBox=\"0 0 {WIDTH} {height}\" role=\"img\" aria-label=\"{}\">",
        escape(label)
    );
    let axes = Axes {
        months: 0..values.len(),
        tick_months: MONTHS_PER_YEAR * YEARS_PER_TICK,
        max,
        height,
        unit: number,
    };
    push_axes(&mut svg, &axes, x, y);
    let points: Vec<String> = values
        .iter()
        .enumerate()
        .map(|(i, v)| format!("{},{}", x(i), y(*v)))
        .collect();
    let _ = write!(
        svg,
        "<polyline class=\"line\" points=\"{}\"/>",
        points.join(" ")
    );
    if let Some(v) = values.last() {
        let _ = write!(
            svg,
            "<circle class=\"dot\" cx=\"{}\" cy=\"{}\" r=\"4\"/>",
            x(last),
            y(*v)
        );
    }
    push_yearly_hover(&mut svg, values, x, top, plot);
    svg.push_str("</svg>");
    svg
}

/// Eksen ayarları; `months` gösterilen ayların aralığıdır.
struct Axes {
    months: Range<usize>,
    tick_months: usize,
    max: u64,
    height: u64,
    unit: fn(u64) -> String,
}

/// Yatay çizgiler, değerler ve yıl etiketleri. `x`, aralıktaki sırayı alır.
fn push_axes(svg: &mut String, axes: &Axes, x: impl Fn(usize) -> u64, y: impl Fn(u64) -> u64) {
    for tick in [0, axes.max / 2, axes.max] {
        let ty = y(tick);
        let _ = write!(
            svg,
            "<line class=\"grid\" x1=\"{LEFT}\" x2=\"{}\" y1=\"{ty}\" y2=\"{ty}\"/>\
             <text class=\"tick end\" x=\"{}\" y=\"{}\">{}</text>",
            WIDTH - RIGHT,
            LEFT - 6,
            ty + 4,
            (axes.unit)(tick)
        );
    }
    for (i, month) in axes.months.clone().enumerate() {
        if !month.is_multiple_of(axes.tick_months) {
            continue;
        }
        let _ = write!(
            svg,
            "<text class=\"tick {}\" x=\"{}\" y=\"{}\">{}. yıl</text>",
            // Sağ kenardaki yazı dışarı taşmasın.
            if x(i) + LABEL_HALF > WIDTH {
                "end"
            } else {
                "mid"
            },
            x(i),
            axes.height - 5,
            month / MONTHS_PER_YEAR
        );
    }
}

/// Her yıl için görünmez, üzerine gelince nüfusu gösteren alan.
fn push_yearly_hover(
    svg: &mut String,
    values: &[u64],
    x: impl Fn(usize) -> u64,
    top: u64,
    plot: u64,
) {
    let last = values.len().saturating_sub(1);
    for month in (0..values.len()).step_by(MONTHS_PER_YEAR) {
        let start = x(month);
        let width = x((month + MONTHS_PER_YEAR).min(last)).saturating_sub(start);
        let _ = write!(
            svg,
            "<rect class=\"hover\" x=\"{start}\" y=\"{top}\" width=\"{}\" height=\"{plot}\">\
             <title>{}. yıl: {} kişi</title></rect>",
            width.max(1),
            month / MONTHS_PER_YEAR,
            number(values[month])
        );
    }
}

/// Krizli (düz) ve krizsiz (kesikli) seriler, baz puan cinsinden yüzde.
pub(crate) struct Pair<'a> {
    pub label: &'a str,
    pub shock: &'a [u64],
    pub control: &'a [u64],
    /// Serilerin ilk elemanının ayı.
    pub first_month: usize,
    /// Olayların sürdüğü aylar; arkası gölgelenir.
    pub event: Range<usize>,
}

/// Her ayın üstünde görünmez alan: üstüne gelince iki değer de görünür.
fn push_hover(
    svg: &mut String,
    data: &Pair<'_>,
    x: impl Fn(usize) -> u64,
    (top, bottom): (u64, u64),
) {
    let last = data.shock.len().saturating_sub(1);
    for (i, (shock, control)) in data.shock.iter().zip(data.control).enumerate() {
        let width = x((i + 1).min(last)).saturating_sub(x(i)).max(1);
        let _ = write!(
            svg,
            "<rect class=\"hover\" x=\"{}\" y=\"{top}\" width=\"{width}\" height=\"{}\">\
             <title>{}. ay: krizli {}, krizsiz {}</title></rect>",
            x(i),
            bottom - top,
            data.first_month + i,
            basis_points(*shock),
            basis_points(*control)
        );
    }
}

/// İki seriyi aynı eksende çizer; her ayın değerleri üzerine gelince görünür.
pub(crate) fn pair(data: &Pair<'_>) -> String {
    const HEIGHT: u64 = 190;
    const TOP: u64 = 10;
    const BOTTOM: u64 = HEIGHT - 22;

    let highest = data.shock.iter().chain(data.control).max();
    let max = nice_max(highest.copied().unwrap_or(0));
    let last = data.shock.len().saturating_sub(1);
    let x = |i: usize| LEFT + scale(index(i), index(last).max(1), PLOT_WIDTH);
    let y = |v: u64| BOTTOM - scale(v, max, BOTTOM - TOP);
    let mut svg = format!(
        "<svg viewBox=\"0 0 {WIDTH} {HEIGHT}\" role=\"img\" aria-label=\"{}\">",
        escape(data.label)
    );
    let position = |month: usize| x(month.saturating_sub(data.first_month).min(last));
    let (start, end) = (position(data.event.start), position(data.event.end));
    let _ = write!(
        svg,
        "<rect class=\"event\" x=\"{start}\" y=\"{TOP}\" width=\"{}\" height=\"{}\"/>",
        end - start,
        BOTTOM - TOP
    );
    let axes = Axes {
        months: data.first_month..data.first_month + data.shock.len(),
        tick_months: MONTHS_PER_YEAR,
        max,
        height: HEIGHT,
        unit: basis_points,
    };
    push_axes(&mut svg, &axes, x, y);
    for (class, values) in [("control", data.control), ("shock", data.shock)] {
        let points: Vec<String> = values
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{},{}", x(i), y(*v)))
            .collect();
        let _ = write!(
            svg,
            "<polyline class=\"line {class}\" points=\"{}\"/>",
            points.join(" ")
        );
    }
    push_hover(&mut svg, data, x, (TOP, BOTTOM));
    svg.push_str("</svg>");
    svg
}

/// Başlangıç ve sonun yaş dağılımı: iki yığılmış çubuk.
pub(crate) fn age_bars(label: &str, first: &People, last: &People) -> String {
    const ROW: u64 = 24;
    const BAR: u64 = 14;
    const GAP: u64 = 2;

    let mut svg = format!(
        "<svg viewBox=\"0 0 {WIDTH} {}\" role=\"img\" aria-label=\"{}\">",
        ROW * 2,
        escape(label)
    );
    for (row, (title, people)) in [("Başta", first), ("Sonda", last)].into_iter().enumerate() {
        let y = index(row) * ROW + 5;
        let _ = write!(
            svg,
            "<text class=\"tick\" x=\"0\" y=\"{}\">{title}</text>",
            y + 11
        );
        let total = people.total();
        let mut before = 0;
        for (class, name, count) in bands(people) {
            let start = LEFT + scale(before, total, PLOT_WIDTH);
            before += count;
            let end = LEFT + scale(before, total, PLOT_WIDTH);
            let _ = write!(
                svg,
                "<rect class=\"{class}\" x=\"{start}\" y=\"{y}\" width=\"{}\" height=\"{BAR}\">\
                 <title>{title}, {name}: {} kişi ({})</title></rect>",
                (end - start).saturating_sub(GAP),
                number(count),
                percent(count, total)
            );
        }
    }
    svg.push_str("</svg>");
    svg
}

/// Yaş grupları: CSS sınıfı, ad, kişi sayısı. Renk sırası sabittir.
pub(crate) fn bands(people: &People) -> [(&'static str, &'static str, u64); 3] {
    [
        ("child", "0–14 yaş", people.children_total()),
        ("adult", "15–64 yaş", people.adults_total()),
        ("elder", "65 yaş ve üstü", people.elderly),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_limits_are_round_and_cover_the_data() {
        assert_eq!(nice_max(0), 1);
        assert_eq!(nice_max(70_000), 100_000);
        assert_eq!(nice_max(100_000), 100_000);
        assert_eq!(nice_max(130_000), 200_000);
        assert!(nice_max(u64::MAX) == u64::MAX);
    }

    #[test]
    fn scaling_never_leaves_the_plot() {
        assert_eq!(scale(5, 10, 100), 50);
        assert_eq!(scale(20, 10, 100), 100);
        assert_eq!(scale(5, 0, 100), 0);
    }
}
