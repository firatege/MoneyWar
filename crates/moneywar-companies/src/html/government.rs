//! Devletin bütçesi, bütün oyun: yıl başına gelir ve harcama kalemleri, tavan
//! ve yedek; son ayın bölge başına eğitim kalitesi ve kamu tesisleri. Devletin
//! hiçbir harcama kuralı yoksa bölüm yoktur. Adlar veriden.

use std::fmt::Write as _;

use moneywar_society::Region;

use super::{escape, show_lira, show_percent};
use crate::{MonthReport, Names, StateReport};

/// Bütçe yılı (`state::budget`): 1–12. ay birinci yıl, 13–24. ay ikinci yıl.
const MONTHS_PER_YEAR: u32 = 12;

/// Bir yılın hazine kalemleri (kuruş).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Year {
    number: u32,
    tariffs: u128,
    tax: u128,
    plant_income: u128,
    sales: u128,
    education: u128,
    /// Kamu tesisi yatırımı; kullanılmayıp hazineye dönen para düşülmüş.
    investment: u128,
    returned: u128,
    premiums: u128,
    /// Yıllık tavan (aylık tavan × 12) ve hazinede kalacak en az para.
    ceiling: u128,
    reserve: u128,
}

impl Year {
    fn add(self, s: &StateReport) -> Self {
        let wide = u128::from;
        let public = s.public.as_ref();
        Self {
            tariffs: self.tariffs + wide(s.import_tariffs) + wide(s.export_tariffs),
            tax: self.tax + wide(s.dividend_tax),
            plant_income: self.plant_income + public.map_or(0, |p| wide(p.income)),
            sales: self.sales + public.map_or(0, |p| wide(p.sales)),
            education: self.education + s.schools.iter().map(|x| wide(x.spent)).sum::<u128>(),
            investment: self.investment + public.and_then(|p| p.build).map_or(0, |b| wide(b.cost)),
            returned: self.returned + public.map_or(0, |p| wide(p.returned)),
            premiums: self.premiums + s.premiums.iter().map(|p| wide(p.paid)).sum::<u128>(),
            ceiling: wide(s.allowance) * wide(u64::from(MONTHS_PER_YEAR)),
            reserve: wide(s.reserve),
            ..self
        }
    }

    const fn net_investment(&self) -> u128 {
        self.investment.saturating_sub(self.returned)
    }
}

/// Devletin bir harcama kuralı var mı: bütçe kuralı (ilk yıl tavan sıfırken
/// de), bütçe tavanı, eğitim, prim ya da kamu tesisi kaydı.
fn has_spending(reports: &[MonthReport]) -> bool {
    reports.iter().map(|r| &r.state).any(|s| {
        s.has_budget
            || s.allowance > 0
            || s.public.is_some()
            || !s.premiums.is_empty()
            || s.schools.iter().any(|x| x.spent > 0 || x.quality_bps > 0)
    })
}

fn years(reports: &[MonthReport]) -> Vec<Year> {
    let mut out: Vec<Year> = Vec::new();
    for r in reports {
        let number = r.society.month.saturating_sub(1) / MONTHS_PER_YEAR + 1;
        match out.last_mut() {
            Some(year) if year.number == number => *year = year.add(&r.state),
            _ => out.push(
                Year {
                    number,
                    ..Year::default()
                }
                .add(&r.state),
            ),
        }
    }
    out
}

pub(super) fn render_government(reports: &[MonthReport], names: &Names, title: &str) -> String {
    let Some(last) = reports.last().filter(|_| has_spending(reports)) else {
        return String::new();
    };
    format!(
        "{}{}{}",
        render_budget(reports, title),
        render_schools(last, title),
        render_plants(last, names, title),
    )
}

fn render_budget(reports: &[MonthReport], title: &str) -> String {
    let years = years(reports);
    let rows = years.iter().fold(String::new(), |mut html, y| {
        let _ = write!(html, r#"<tr><th scope="row">{}</th>"#, y.number);
        for value in [
            y.tariffs,
            y.tax,
            y.plant_income,
            y.sales,
            y.education,
            y.net_investment(),
            y.premiums,
            y.ceiling,
            y.reserve,
        ] {
            let _ = write!(html, "<td>{}</td>", show_lira(value));
        }
        html.push_str("</tr>");
        html
    });
    let (ceiling, reserve) = years.last().map_or((0, 0), |y| (y.ceiling, y.reserve));
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Devletin bütçesi: {title}"><table>
<caption>Devletin bütçesi, yıl yıl (yedi bölge). Gelir: gümrük (ithalat ve ihracat), oyundan çıkan kâr paylarının vergisi, kamu tesislerinin kâr payı ve özelleştirme bedeli. Harcama: eğitim kalitesi, kamu tesisi yatırımı (kullanılmayıp hazineye dönen para düşülmüş) ve ihracat primi. Tavan, geçen yılın gelirinden kurulan yıllık harcama sınırıdır (ilk yıl sıfır); yedek, hazinede kalacak en az paradır. Son yıl tavan {}, yedek {}.</caption>
<thead><tr><th scope="col">Yıl</th><th scope="col">Gümrük</th><th scope="col">Vergi</th><th scope="col">Kamu kâr payı</th><th scope="col">Özelleştirme</th><th scope="col">Eğitim</th><th scope="col">Kamu yatırımı</th><th scope="col">İhracat primi</th><th scope="col">Tavan</th><th scope="col">Yedek</th></tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        show_lira(ceiling),
        show_lira(reserve),
        title = escape(title),
    )
}

fn region_name(index: usize) -> &'static str {
    Region::ALL.get(index).map_or("?", |r| r.name())
}

fn render_schools(last: &MonthReport, title: &str) -> String {
    let rows = (last.state.schools.iter().enumerate()).fold(String::new(), |mut html, (i, s)| {
        let _ = write!(
            html,
            r#"<tr><th scope="row">{}</th><td>{}</td><td>{}</td><td>{}</td></tr>"#,
            escape(region_name(i)),
            s.students,
            show_percent(u64::from(s.quality_bps)),
            show_lira(u128::from(s.spent)),
        );
        html
    });
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Eğitim kalitesi: {title}"><table>
<caption>Eğitim kalitesi, son ay (ay {}): devletin bölgenin eğitim yatırımına eklediği düzey. Para her ay eğitimi en geride kalan bölgeye gider ve bölgenin hanelerine maaş olarak ödenir.</caption>
<thead><tr><th scope="col">Bölge</th><th scope="col">Öğrenci</th><th scope="col">Kalite</th><th scope="col">Harcama (ay)</th></tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        last.society.month,
        title = escape(title),
    )
}

fn render_plants(last: &MonthReport, names: &Names, title: &str) -> String {
    let Some(public) = &last.state.public else {
        return String::new();
    };
    if public.plants.is_empty() {
        return format!(
            r#"<p class="muted">Son ayda (ay {}) devletin seviyesi olan tesis yok.</p>"#,
            last.society.month
        );
    }
    let rows = public.plants.iter().fold(String::new(), |mut html, p| {
        let _ = write!(
            html,
            r#"<tr><th scope="row">{}</th><td>{}</td><td>{} / {}</td><td>{}</td></tr>"#,
            escape(region_name(p.region)),
            escape(names.facility(p.kind)),
            p.levels,
            p.total,
            p.profitable_months,
        );
        html
    });
    format!(
        r#"<div class="scroll" tabindex="0" role="region" aria-label="Kamu tesisleri: {title}"><table>
<caption>Kamu tesisleri, son ay (ay {}): devletin seviyesi olan tesisler. Üst üste kâr eden kamu tesisi, satış kuralı açıksa firmalara satılır.</caption>
<thead><tr><th scope="col">Bölge</th><th scope="col">Tesis</th><th scope="col">Kamu seviyesi / toplam</th><th scope="col">Üst üste kâr (ay)</th></tr></thead>
<tbody>{rows}</tbody></table></div>"#,
        last.society.month,
        title = escape(title),
    )
}

#[cfg(test)]
mod tests;
