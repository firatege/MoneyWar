//! Yerleşik girişim politikası: karakter tahmini (`forecast`). Her firma ayın
//! aynı kitabına bakar (bu ay başka firmanın girişimini görmez; karar 1 ve
//! §4.1); kendi bu ayki girişimlerini görür. Adaylar açığa göre büyükten
//! küçüğe, eşitlikte tohumlu kurayla sıralanır; her aday kapıdan
//! (`validate_venture`) geçer, nakit kuralı tutmazsa seviye sayısı tutan en
//! büyük sayıya iner.

use crate::{
    character::Taste,
    choose::draw,
    moves::venture_gate::{Terms, validate_venture},
};

use super::{
    Book, ForecastRules, Venture,
    forecast::{Site, gap, levels},
};

/// Firmanın tahmin sayıları (sepet zinciri dışında ve içinde), tercihi ve kura
/// tohumu.
pub(crate) struct Mind<'a> {
    pub plain: ForecastRules,
    pub careful: ForecastRules,
    pub taste: Option<&'a Taste>,
    pub seed: u64,
}

fn likes(taste: Option<&Taste>, site: &Site) -> bool {
    taste.is_none_or(|t| {
        (t.kinds.is_empty() || t.kinds.contains(&site.kind.index()))
            && (t.regions.is_empty() || t.regions.contains(&site.region))
    })
}

/// Bu seviye sayısıyla bir girişim.
fn venture(firm: usize, site: &Site, k: u32, terms: &Terms<'_>) -> Venture {
    Venture {
        firm,
        region: site.region,
        plant: site.at,
        kind: site.kind,
        levels: k,
        places: u64::from(k).saturating_mul(site.level_places),
        cost: u64::from(k).saturating_mul(site.level_cost),
        month: terms.month,
        left: terms.build_months,
    }
}

/// Kapıdan geçen en büyük seviye sayısı (`wanted`'dan aşağı; kasa ve nakit
/// kuralı seviye arttıkça yalnız zorlaşır, ikili arama).
fn largest(firm: usize, site: &Site, wanted: u32, (terms, done): (&Terms<'_>, &[Venture])) -> u32 {
    let fits = |k: u32| validate_venture(&venture(firm, site, k, terms), terms, done).is_ok();
    if fits(wanted) {
        return wanted;
    }
    let (mut low, mut high) = (0, wanted);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if fits(mid) {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// Firmanın bu ayki girişimleri; `taken`, bu ay ondan önce kabul edilenlerdir
/// (başka firmalarınki dahil; yalnız kendisininkileri görür).
pub(crate) fn propose(
    firm: usize,
    mind: &Mind<'_>,
    (book, terms): (&Book, &Terms<'_>),
    taken: &[Venture],
) -> Vec<Venture> {
    let rules_at = |s: &Site| if s.chain { mind.careful } else { mind.plain };
    let month = terms.month;
    let start = |s: &Site| gap((s, terms.sites), (firm, rules_at(s), month), &book.ventures);
    let mut candidates: Vec<(&Site, i128)> = (terms.sites.iter())
        .filter(|s| s.open && likes(mind.taste, s))
        .filter(|s| {
            s.payback(terms.build_months)
                .is_some_and(|p| p <= (terms.limit)(firm, s))
        })
        .map(|s| (s, start(s)))
        .filter(|(_, a)| *a > 0)
        .collect();
    let lot = |s: &Site| draw(mind.seed, month, (firm, s.region, s.kind));
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| lot(b.0).cmp(&lot(a.0))));
    let mut done: Vec<Venture> = taken.to_vec();
    let mut mine = Vec::new();
    for (site, _) in candidates {
        let seen: Vec<Venture> = book.ventures.iter().chain(&mine).cloned().collect();
        let f = rules_at(site);
        let wanted = levels(site, gap((site, terms.sites), (firm, f, month), &seen), f);
        if wanted == 0 {
            continue;
        }
        let k = largest(firm, site, wanted, (terms, &done));
        if k == 0 {
            continue;
        }
        let v = venture(firm, site, k, terms);
        done.push(v.clone());
        mine.push(v);
    }
    mine
}
