//! Rapor için Türkçe sayı biçimi, tablo ve HTML kaçışı.

use std::fmt::Write as _;

/// Metni HTML içinde (özellik değerleri dahil) güvenli hale getirir.
pub(crate) fn escape(text: &str) -> String {
    text.chars().fold(String::new(), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
        out
    })
}

/// 70000 → "70.000"
pub(crate) fn number(n: u64) -> String {
    let digits = n.to_string();
    let len = digits.len();
    digits
        .chars()
        .enumerate()
        .fold(String::new(), |mut out, (i, c)| {
            if i > 0 && (len - i).is_multiple_of(3) {
                out.push('.');
            }
            out.push(c);
            out
        })
}

/// Pay, binde cinsinden (toplam sıfırsa 0).
fn per_mille(part: u64, total: u64) -> u64 {
    let scaled = u128::from(part) * 1_000 + u128::from(total / 2);
    scaled
        .checked_div(u128::from(total))
        .and_then(|v| u64::try_from(v).ok())
        .unwrap_or(0)
}

/// 210/1000 → "%21,0"
pub(crate) fn percent(part: u64, total: u64) -> String {
    let v = per_mille(part, total);
    format!("%{},{}", v / 10, v % 10)
}

/// 9565 → "%95,7"
pub(crate) fn basis_points(value: u64) -> String {
    percent(value, 10_000)
}

/// Krizli − krizsiz farkı: "+5", "−12", "0".
pub(crate) fn difference(value: u64, base: u64) -> String {
    match value.cmp(&base) {
        std::cmp::Ordering::Equal => "0".to_string(),
        std::cmp::Ordering::Greater => format!("+{}", number(value - base)),
        std::cmp::Ordering::Less => format!("−{}", number(base - value)),
    }
}

/// Kaydırılabilir, klavyeyle odaklanabilir tablo. İlk sütun satır başlığıdır.
/// Hücreler kaçışsız yazılır; serbest metin önce [`escape`]'ten geçmelidir.
pub(crate) fn table(label: &str, caption: &str, head: &[&str], rows: &[Vec<String>]) -> String {
    let mut html = format!(
        "<div class=\"scroll\" tabindex=\"0\" role=\"region\" aria-label=\"{}\">\
         <table><caption>{caption}</caption><thead><tr>",
        escape(label)
    );
    for title in head {
        let _ = write!(html, "<th scope=\"col\">{title}</th>");
    }
    html.push_str("</tr></thead><tbody>");
    for row in rows {
        html.push_str("<tr>");
        for (i, cell) in row.iter().enumerate() {
            let _ = match i {
                0 => write!(html, "<th scope=\"row\">{cell}</th>"),
                _ => write!(html, "<td>{cell}</td>"),
            };
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table></div>");
    html
}

/// Değişim: "+%12,3", "−%4,0", sıfırdan başlıyorsa "+5 kişi" ya da "değişmedi".
pub(crate) fn change(from: u64, to: u64) -> String {
    match to.cmp(&from) {
        std::cmp::Ordering::Equal => "değişmedi".to_string(),
        std::cmp::Ordering::Greater if from == 0 => format!("+{} kişi", number(to)),
        std::cmp::Ordering::Greater => format!("+{}", percent(to - from, from)),
        std::cmp::Ordering::Less => format!("−{}", percent(from - to, from)),
    }
}

/// 500 → "41 yıl 8 ay"
pub(crate) fn duration(months: u32) -> String {
    match (months / 12, months % 12) {
        (0, m) => format!("{m} ay"),
        (y, 0) => format!("{y} yıl"),
        (y, m) => format!("{y} yıl {m} ay"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_the_turkish_way() {
        assert_eq!(number(0), "0");
        assert_eq!(number(999), "999");
        assert_eq!(number(1_234_567), "1.234.567");
        assert_eq!(percent(215, 1_000), "%21,5");
        assert_eq!(percent(1, 0), "%0,0");
    }

    #[test]
    fn describes_changes_and_durations() {
        assert_eq!(change(100, 112), "+%12,0");
        assert_eq!(change(100, 96), "−%4,0");
        assert_eq!(change(0, 5), "+5 kişi");
        assert_eq!(change(7, 7), "değişmedi");
        assert_eq!(duration(500), "41 yıl 8 ay");
        assert_eq!(duration(480), "40 yıl");
        assert_eq!(duration(5), "5 ay");
    }
}
