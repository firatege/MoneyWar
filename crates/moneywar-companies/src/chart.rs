//! Satır içi SVG çizgi grafiği; betik ve dış dosya gerektirmez.

use std::fmt::Write as _;

const WIDTH: u64 = 320;
const HEIGHT: u64 = 130;
const LEFT: u64 = 46;
const BOTTOM: u64 = 20;
const TOP: u64 = 10;
/// Üzerine gelince değer gösteren dilimler.
const HOVERS: usize = 25;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Unit {
    Count,
    /// Baz puan.
    Percent,
    /// Kuruş.
    Money,
}

impl Unit {
    pub(crate) fn show(self, value: u64) -> String {
        match self {
            Self::Count => value.to_string(),
            Self::Percent => format!("%{}", value / 100),
            Self::Money => format!("{},{:02}", value / 100, value % 100),
        }
    }
}

/// Bir çizgi; `class` rengi belirler. İlk değer birinci aydır.
#[derive(Debug)]
pub(crate) struct Line {
    pub name: &'static str,
    pub class: &'static str,
    pub values: Vec<u64>,
}

/// `label` ekran okuyucular içindir. Bütün çizgiler aynı uzunluktadır.
pub(crate) fn line_chart(label: &str, unit: Unit, lines: &[Line]) -> String {
    let months = lines.iter().map(|l| l.values.len()).min().unwrap_or(0);
    if months == 0 {
        return String::new();
    }
    let all = || lines.iter().flat_map(|l| &l.values);
    let (low, high) = (all().min().unwrap_or(&0), all().max().unwrap_or(&0));
    // Düz çizgiler ortada kalsın, küçük oynamalar abartılmasın.
    let pad = (high - low).max(high / 10).max(2) / 4 + 1;
    let (low, high) = (low.saturating_sub(pad), high + pad);
    let x = |i: usize| {
        let span = (months - 1).max(1) as u64;
        LEFT + (WIDTH - LEFT - 6) * i as u64 / span
    };
    let y = |v: u64| HEIGHT - BOTTOM - (HEIGHT - BOTTOM - TOP) * (v - low) / (high - low);

    let ranges: Vec<String> = lines.iter().map(|l| describe(unit, l)).collect();
    let label = format!("{label}. {}", ranges.join("; "));
    let mut svg =
        format!(r#"<svg viewBox="0 0 {WIDTH} {HEIGHT}" role="img" aria-label="{label}">"#);
    for value in [low, u64::midpoint(low, high), high] {
        let (at, text) = (y(value), unit.show(value));
        let _ = write!(
            svg,
            r#"<line class="grid" x1="{LEFT}" x2="{WIDTH}" y1="{at}" y2="{at}"/><text class="tick end" x="{}" y="{}">{text}</text>"#,
            LEFT - 6,
            at + 4
        );
    }
    let _ = write!(
        svg,
        r#"<text class="tick" x="{LEFT}" y="{0}">1. ay</text><text class="tick end" x="{WIDTH}" y="{0}">{months}. ay</text>"#,
        HEIGHT - 4
    );
    for line in lines {
        let points: Vec<String> = (line.values.iter().enumerate())
            .map(|(i, v)| format!("{},{}", x(i), y(*v)))
            .collect();
        let _ = write!(
            svg,
            r#"<polyline class="line {}" points="{}"/>"#,
            line.class,
            points.join(" ")
        );
    }
    svg.push_str(&hovers(unit, lines, months));
    svg.push_str("</svg>");
    svg
}

/// Ekran okuyucu için çizginin ilk, son ve uç değerleri.
fn describe(unit: Unit, line: &Line) -> String {
    let show = |value: Option<&u64>| unit.show(value.copied().unwrap_or(0));
    let values = &line.values;
    format!(
        "{}: ilk {}, son {}, en az {}, en çok {}",
        line.name,
        show(values.first()),
        show(values.last()),
        show(values.iter().min()),
        show(values.iter().max())
    )
}

fn hovers(unit: Unit, lines: &[Line], months: usize) -> String {
    let count = HOVERS.min(months);
    let width = (WIDTH - LEFT).div_ceil(count as u64);
    (0..count).fold(String::new(), |mut svg, i| {
        let month = (months - 1) * i / (count - 1).max(1);
        let at = LEFT + (WIDTH - LEFT - width) * i as u64 / (count - 1).max(1) as u64;
        let values: Vec<String> = (lines.iter())
            .map(|l| format!("{}: {}", l.name, unit.show(l.values[month])))
            .collect();
        let _ = write!(
            svg,
            r#"<rect class="hover" x="{at}" y="0" width="{width}" height="{}"><title>{}. ay · {}</title></rect>"#,
            HEIGHT - BOTTOM,
            month + 1,
            values.join(" · ")
        );
        svg
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charts_handle_flat_short_and_empty_lines() {
        let chart = |values| {
            let line = Line {
                name: "Stok",
                class: "a",
                values,
            };
            line_chart("stok", Unit::Percent, &[line])
        };
        assert!(chart(vec![]).is_empty());
        assert!(chart(vec![0]).contains("1. ay · Stok: %0"));
        assert!(chart(vec![14_500; 500]).contains("500. ay · Stok: %145"));
    }

    #[test]
    fn money_shows_kurus() {
        assert_eq!(Unit::Money.show(1_205), "12,05");
    }
}
