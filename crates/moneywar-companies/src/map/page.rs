//! Harita sayfası: gömülü SVG, son ayın bölge panelleri (betiksiz `:target` ile
//! açılır), sıralı liste ve `harita.js`'in okuduğu gömülü JSON.
//!
//! Sayfada çalışan satır içi betik yok (CSP `script-src 'self'`); JSON bloğu
//! `type="application/json"`, içindeki `<`, `>` ve `&` kaçırılır. Verideki her
//! metin HTML'e kaçırılarak yazılır.

use std::fmt::Write as _;

use moneywar_society::Region;

use super::{Flow, MapData, OwnerSummary, RegionSummary, map_data};
use crate::{CompanyError, History, Names};

/// Mapshaper + `clean_svg.py` çıktısı (`assets/map-tools/`).
pub(crate) const MAP_SVG: &str = include_str!("../../assets/turkiye-bolgeler.svg");
/// Renk sınıfı sayısı (CSS `--c0` … `--c4`).
const CLASSES: u64 = 5;
/// Kayıt görüntüleyicisinin bölge süzgeci (`kayit.js`, `region` = numara).
const LOG_VIEWER: &str = "/sirketler/kayit.html?region=";
/// Panelde listelenen en büyük sahip sayısı (`harita.js` aynısını kullanır).
const TOP_OWNERS: usize = 5;

/// Sayfanın tamamı. `scenario` başlıkta görünen senaryo adıdır.
pub fn render_map_page(
    history: &History,
    names: &Names,
    scenario: &str,
) -> Result<String, CompanyError> {
    let data = map_data(history, names, scenario)?;
    let (month, last) = (data.months.iter().zip(&data.snapshots))
        .next_back()
        .ok_or(CompanyError::Inconsistent("haritada oynanmış ay yok"))?;
    let scale = Scale::of(&data);
    let json = embed_json(&serde_json::to_string(&data)?);
    let svg = colour_svg(last, &scale)?;
    let panels: String = (Region::ALL.iter())
        .map(|r| render_panel(&data, *r, &last[r.index()], &scale))
        .collect();
    Ok(format!(
        r#"<!doctype html>
<html lang="tr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Şirket oyunu: bölge haritası</title>
<link rel="icon" href="data:,">
<link rel="stylesheet" href="harita.css">
<script src="harita.js" defer></script>
</head>
<body>
<nav class="topnav" aria-label="Site"><a href="/">Canlı oyun</a><a href="/sirketler/">Ülke senaryosu</a><a href="/sirketler/gida.html">Gıda senaryosu</a><a href="/sirketler/kayit.html">Oyun kaydı</a><a href="/sirketler/harita.html" aria-current="page">Harita</a></nav>
<header class="masthead">
<p class="kicker">Şirket oyunu · izleme</p>
<h1>Türkiye <span class="amp">&amp;</span> yedi bölgesi</h1>
<p class="sub"><span id="scenario">{scenario}</span> · <output id="month-label" for="month">Ay {month}</output></p>
</header>
<main class="layout">
<section class="plate" aria-label="Harita">
<div class="controls" id="controls" hidden>
<fieldset class="metric"><legend>Haritada renk</legend><div class="metric-options" id="metric-options"></div></fieldset>
<div class="month"><label for="month">Ay <span class="month-value" id="month-value">{month}</span></label><input type="range" id="month" min="0" max="0" step="1" value="0"></div>
</div>
<figure class="map-frame">
{svg}<figcaption class="cartouche">{legend}</figcaption>
</figure>
<p class="credit">Sınırlar: Natural Earth (kamu malı). Bölgeler il sınırlarından birleştirildi. Bölgeler il bazlıdır; gerçekte bazı iller iki bölgeye bölünür.</p>
</section>
<aside class="panel" id="panel" aria-live="polite" tabindex="-1">
<p class="panel-hint" id="panel-hint">Bir bölgeye tıklayın ya da aşağıdaki listeden seçin.</p>
{panels}<div id="panel-body" class="region-live" hidden></div>
</aside>
<section class="ranking" aria-labelledby="ranking-title">
<h2 id="ranking-title">Bütün bölgeler</h2>
<ol class="rank" id="rank">{rank}</ol>
</section>
</main>
<noscript><p class="noscript">Betiksiz: son ay ({month}) ve işsizliğe göre renk. Renk seçimi ve ay kaydırıcısı betikle çalışır.</p></noscript>
<script type="application/json" id="harita-veri">{json}</script>
</body>
</html>
"#,
        scenario = escape(scenario),
        legend = render_legend(&scale),
        rank = render_rank(&data, last, &scale),
    ))
}

/// JSON metni `<script>` bloğunu kapatamasın ve HTML olarak okunmasın.
pub(crate) fn embed_json(json: &str) -> String {
    json.replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Açılıştaki renk: işsizlik, bütün anlık görüntülerin değerlerinden eşit
/// sayılı (beşte birlik) sınıflar; aynı sınır bir kez sayılır, böylece sınıf
/// beşten az olabilir (`harita.js` ile aynı kural). Ölçek bütün aylardan
/// olduğu için ay kaydırılınca lejant değişmez; eşit aralık yerine eşit sayı,
/// çünkü ilk yılların yüksek işsizliği eşit aralıkta son ayları tek sınıfa
/// sıkıştırıyordu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Scale {
    pub lo: u64,
    pub hi: u64,
    /// Sınıfların alt sınırları (ilk sınıf hariç), artan, tekrarsız, `lo`dan büyük.
    pub breaks: Vec<u64>,
}

impl Scale {
    pub(crate) fn of(data: &MapData) -> Self {
        let values: Vec<u64> = data
            .snapshots
            .iter()
            .flatten()
            .map(|r| r.unemployment_bps)
            .collect();
        Self::from_values(&values)
    }

    pub(crate) fn from_values(values: &[u64]) -> Self {
        let sorted = {
            let mut all = values.to_vec();
            all.sort_unstable();
            all
        };
        let lo = sorted.first().copied().unwrap_or(0);
        let hi = sorted.last().copied().unwrap_or(0);
        let breaks = (1..CLASSES)
            .filter_map(|k| {
                let at = usize::try_from(k).ok()? * sorted.len() / usize::try_from(CLASSES).ok()?;
                sorted.get(at).copied()
            })
            .filter(|b| *b > lo)
            .fold(Vec::new(), |acc: Vec<u64>, b| {
                if acc.last() == Some(&b) {
                    acc
                } else {
                    acc.into_iter().chain([b]).collect()
                }
            });
        Self { lo, hi, breaks }
    }

    /// Değerin sınıfının renk numarası (0 … `CLASSES - 1`); sınıf azsa renkler
    /// uçlara yayılır.
    pub(crate) fn class(&self, value: u64) -> u64 {
        let at = self.breaks.iter().filter(|b| value >= **b).count();
        self.colour(at)
    }

    fn colour(&self, at: usize) -> u64 {
        let last = self.breaks.len();
        let spread = (at * (usize::try_from(CLASSES).unwrap_or(5) - 1) + last / 2)
            .checked_div(last)
            .unwrap_or(0);
        u64::try_from(spread).unwrap_or(0)
    }

    /// Sınıflar: (renk, alt sınır, üst sınır).
    fn bands(&self) -> Vec<(u64, u64, u64)> {
        let lows = [self.lo].into_iter().chain(self.breaks.iter().copied());
        let highs = self.breaks.iter().copied().chain([self.hi]);
        lows.zip(highs)
            .enumerate()
            .map(|(at, (low, high))| (self.colour(at), low, high))
            .collect()
    }
}

/// SVG'nin bölge bağlantılarına son ayın renk sınıfı ve değeri yazılır.
fn colour_svg(
    last: &[RegionSummary; Region::COUNT],
    scale: &Scale,
) -> Result<String, CompanyError> {
    Region::ALL.iter().try_fold(MAP_SVG.to_owned(), |svg, region| {
        let id = crate::rules::REGION_KEYS[region.index()];
        let value = last[region.index()].unemployment_bps;
        let open = format!(
            r#"class="region" data-region="{id}" aria-label="{}">"#,
            region.name()
        );
        if !svg.contains(&open) {
            return Err(CompanyError::Inconsistent("haritada bölge bağlantısı yok"));
        }
        let coloured = format!(
            r#"class="region" data-region="{id}" data-class="{}" aria-label="{}: işsizlik %{}">"#,
            scale.class(value),
            region.name(),
            percent(value),
        );
        Ok(svg.replacen(&open, &coloured, 1))
    })
}

fn render_legend(scale: &Scale) -> String {
    let items = (scale.bands().into_iter()).fold(String::new(), |mut html, (colour, lo, hi)| {
        let _ = write!(
            html,
            r#"<li><span class="sw" data-class="{colour}"></span><span class="sr">%{} – %{}</span></li>"#,
            percent(lo),
            percent(hi),
        );
        html
    });
    format!(
        r#"<p class="legend-title" id="legend-title">İşsizlik %</p><ol class="legend" id="legend">{items}</ol><p class="legend-scale"><span id="legend-min">%{}</span><span id="legend-max">%{}</span></p>"#,
        percent(scale.lo),
        percent(scale.hi),
    )
}

/// Bölgeler, son ayın işsizliğine göre büyükten küçüğe; eşitlikte bölge sırası.
fn render_rank(data: &MapData, last: &[RegionSummary; Region::COUNT], scale: &Scale) -> String {
    let mut order: Vec<usize> = (0..Region::COUNT).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(last[*i].unemployment_bps), *i));
    order.iter().enumerate().fold(String::new(), |mut html, (pos, i)| {
        let value = last[*i].unemployment_bps;
        let _ = write!(
            html,
            r##"<li><a href="#bolge-{}" data-class="{}"><span class="pos">{}</span><span>{}</span><span class="val">%{}</span></a></li>"##,
            data.regions[*i].id,
            scale.class(value),
            pos + 1,
            escape(data.regions[*i].name),
            percent(value),
        );
        html
    })
}

/// Bir bölgenin son ay paneli; `:target` olunca görünür.
fn render_panel(data: &MapData, region: Region, r: &RegionSummary, scale: &Scale) -> String {
    let info = &data.regions[region.index()];
    let cover = r
        .food_cover_tenths
        .map_or_else(|| "–".to_owned(), |t| format!("{},{} ay", t / 10, t % 10));
    let figures = [
        ("Nüfus", group(r.population.into()), "kişi".to_owned(), true),
        (
            "İşsizlik",
            format!("%{}", percent(r.unemployment_bps)),
            String::new(),
            false,
        ),
        (
            "Refah (0–100)",
            percent(r.wellbeing_bps.into()),
            String::new(),
            false,
        ),
        (
            "Ortalama maaş",
            lira(r.average_wage.into()),
            String::new(),
            false,
        ),
        ("Sepet", lira(r.basket.into()), String::new(), false),
        ("Gıda stoğu", group(r.food_stock.into()), cover, false),
        (
            "Tesis seviyesi",
            group(r.levels.into()),
            String::new(),
            false,
        ),
    ];
    let schools = (r.education.iter()).flat_map(|levels| {
        ["Lise açığı", "Yükseköğretim açığı"]
            .into_iter()
            .zip(levels)
            .map(|(label, (gap, shift))| {
                let opened = format!("okul +%{}", percent(u64::from(*shift)));
                (label, gap.to_string(), opened, false)
            })
    });
    let figures = (figures.into_iter().chain(schools))
        .collect::<Vec<_>>()
        .iter()
        .fold(String::new(), |mut html, (label, value, extra, lead)| {
            let small = if extra.is_empty() {
                String::new()
            } else {
                format!(" <small>{}</small>", escape(extra))
            };
            let class = if *lead { r#" class="lead""# } else { "" };
            let _ = write!(
                html,
                "<div{class}><dt>{label}</dt><dd>{value}{small}</dd></div>"
            );
            html
        });
    format!(
        r#"<section class="region-panel" id="bolge-{id}" aria-labelledby="baslik-{id}">
<h2 id="baslik-{id}"><span class="chip" data-class="{class}" aria-hidden="true"></span>{name}</h2>
<p class="panel-month">Ay {month}</p>
<dl class="figures">{figures}</dl>
<h3>Tesisler</h3>
<div class="scroll" tabindex="0" role="region" aria-label="{name}: tesisler"><table class="plants"><thead><tr><th scope="col">Tesis</th><th scope="col">Seviye</th><th scope="col">Çalışan / iş</th><th scope="col">Pazar fiyatı</th><th scope="col">Baz</th><th scope="col">Kâr (ay)</th></tr></thead><tbody>{plants}</tbody></table></div>
<h3>En büyük sahipler</h3>
<ol class="owners">{owners}</ol>
<h3>Ticaret (ay, birim)</h3>
<dl class="trade">{trade}</dl>
<p class="events"><a href="{LOG_VIEWER}{number}">Bu bölgenin olayları (oyun kaydı)</a></p>
</section>
"#,
        id = info.id,
        name = escape(info.name),
        number = info.number,
        class = scale.class(r.unemployment_bps),
        month = data.months.last().copied().unwrap_or(0),
        plants = render_plants(data, r),
        owners = render_owners(data, r),
        trade = render_trade(data, r),
    )
}

fn render_plants(data: &MapData, r: &RegionSummary) -> String {
    r.facilities.iter().fold(String::new(), |mut html, f| {
        let name = data
            .kinds
            .get(f.kind.index())
            .map_or("?", |k| k.facility.as_str());
        let (class, sign) = if f.profit < 0 {
            (r#" class="neg""#, "−")
        } else {
            ("", "")
        };
        let _ = write!(
            html,
            r"<tr><td>{}</td><td>{}</td><td>{} / {}</td><td>{}</td><td>{}</td><td{class}>{sign}{}</td></tr>",
            escape(name),
            f.levels,
            group(f.staff.into()),
            group(f.jobs.into()),
            lira_kurus(f.price),
            base_cell(f.base),
            lira(u128::from(f.profit.unsigned_abs())),
        );
        html
    })
}

/// Pazarın bazı; pazar fiyatı kuralı yoksa (0) tire.
fn base_cell(base: u64) -> String {
    if base == 0 {
        "–".to_owned()
    } else {
        lira_kurus(base)
    }
}

/// Panelde gösterilen sahipler: en büyük `TOP_OWNERS`; devletin bölgede seviyesi
/// varsa ilk beşe girmese de sona eklenir.
pub(crate) fn shown_owners(owners: &[OwnerSummary]) -> Vec<&OwnerSummary> {
    let mut shown: Vec<&OwnerSummary> = owners.iter().take(TOP_OWNERS).collect();
    if !shown.iter().any(|o| o.public) {
        shown.extend(owners.iter().skip(TOP_OWNERS).find(|o| o.public));
    }
    shown
}

pub(crate) fn render_owners(data: &MapData, r: &RegionSummary) -> String {
    let most = r.owners.first().map_or(1, |o| o.levels.max(1));
    shown_owners(&r.owners).into_iter().fold(String::new(), |mut html, o| {
        let who = match (o.firm, o.public) {
            (Some(f), _) => data.firms.get(f).map_or("?", String::as_str),
            (None, true) => "Devlet",
            (None, false) => "Bağımsız",
        };
        let width = (o.levels * 100 / most).max(4);
        let _ = write!(
            html,
            r#"<li><span>{}</span><span class="track"><span class="bar" style="width:{width}%" aria-hidden="true"></span></span><span class="n">{} sv.</span></li>"#,
            escape(who),
            o.levels,
        );
        html
    })
}

fn render_trade(data: &MapData, r: &RegionSummary) -> String {
    let lists = [
        ("Başka bölgelere", &r.exported, r.exported_total),
        ("Yurt dışına", &r.abroad, r.abroad_total),
        ("İthalat", &r.imported, r.imported_total),
    ];
    lists
        .iter()
        .fold(String::new(), |mut html, (label, flows, total)| {
            let _ = write!(
                html,
                "<div><dt>{label}</dt><dd><ul>{}</ul></dd></div>",
                render_flows(data, flows, *total)
            );
            html
        })
}

fn render_flows(data: &MapData, flows: &[Flow], total: u64) -> String {
    if flows.is_empty() {
        return r#"<li class="none">yok</li>"#.to_owned();
    }
    let items = flows.iter().fold(String::new(), |mut html, f| {
        let good = data.kinds.get(f.good).map_or("?", |k| k.good.as_str());
        let partner = f
            .partner
            .map(|p| format!(" · {}", data.partners.get(p).map_or("?", String::as_str)))
            .unwrap_or_default();
        let _ = write!(
            html,
            "<li>{} <span>{}{}</span></li>",
            group(f.units.into()),
            escape(good),
            escape(&partner),
        );
        html
    });
    format!(
        r#"{items}<li class="total">toplam {}</li>"#,
        group(total.into())
    )
}

/// "1.234.567".
pub(crate) fn group(value: u128) -> String {
    let digits = value.to_string();
    digits
        .chars()
        .enumerate()
        .fold(String::new(), |mut text, (at, digit)| {
            if at > 0 && (digits.len() - at).is_multiple_of(3) {
                text.push('.');
            }
            text.push(digit);
            text
        })
}

/// Kuruştan en yakın tam liraya: "3.333 ₺".
pub(crate) fn lira(kurus: u128) -> String {
    format!("{} ₺", group((kurus + 50) / 100))
}

/// Kuruşlu: "5,23 ₺".
fn lira_kurus(kurus: u64) -> String {
    format!("{},{:02} ₺", group((kurus / 100).into()), kurus % 100)
}

/// Baz puandan bir ondalıklı yüzde: 437 → "4,4".
pub(crate) fn percent(bps: u64) -> String {
    let tenths = (bps + 5) / 10;
    format!("{},{}", group((tenths / 10).into()), tenths % 10)
}
