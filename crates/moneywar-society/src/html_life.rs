//! Senaryo bölümündeki iş, gelir, refah ve yaş yapısı tabloları.

use crate::{
    EconomyInput, History, INCOME_GROUP_NAMES, IncomeGroup, Job, Labor, LaborReport,
    MONTHS_PER_YEAR, Need, Region, Scenario, State, StepReport,
    format::{basis_points, duration, number, percent, table},
    scenario::BIRTH_AGE_WEIGHTS,
};

/// Tablodaki satır aralığı: 10 yıl.
const TABLE_MONTHS: usize = 120;

pub(crate) fn push_life(page: &mut String, scenario: &Scenario, history: &History) {
    let name = &scenario.name;
    page.push_str(
        "<h3>İş, gelir ve refah</h3>\
         <p>Korunan gelirde zenginin fazlası yoksulun açığını kapatmaz. Gelir grupları tek tek \
         haneleri göstermez; grup içindeki eşitsizlik görünmez. Destek ödemeleri dış kaynaktır, \
         simülasyonda kimseden alınmaz. Eğitim seviyesi (%100 = normal) yalnız yeni \
         yetişkinlerin eğitimini etkiler; tek başına geliri artırmaz.</p>",
    );
    push_decades(page, name, history);
    push_regions(page, name, history);
    push_income_groups(page, scenario, history);
    push_craft(page, name, history);
    push_away(page, scenario, history);
    push_migration(page, scenario, history);
}

/// Son ay dahil, 10 yılda bir. İlk satır ilk aydır; başlangıçta rapor yoktur.
fn push_decades(page: &mut String, name: &str, history: &History) {
    let last = history.reports.len();
    if last == 0 {
        return;
    }
    let rows: Vec<Vec<String>> = table_months(last)
        .map(|month| country_row(&history.states[month], history, month))
        .collect();
    let caption = "Ülke toplamı. Gelir, refah ve eğitim seviyesi, nüfusa göre ortalamadır. 100 yetişkine doğum, \
         son 12 ayın doğumlarıdır (ilk 12 ayda —). Temel oranlar sabit; 18–44 payı, doğumların \
         yaş yapısından ne kadar etkilendiğini gösterir.<br>\
         <span class=\"tag\">simülasyon</span>boş iş, eğitiminin altında çalışan, sepeti yetmeyen, destek \
         <span class=\"tag\">hesaplanan</span>diğer sütunlar";
    page.push_str(&table(
        &format!("{name}: iş, gelir ve refah"),
        caption,
        &[
            "Geçen süre",
            "Refah",
            "Eğitim seviyesi",
            "İşsizlik",
            "Boş iş",
            "Eğitiminin altında çalışan",
            "Ortalama gelir / sepet",
            "Korunan gelir",
            "Sepeti yetmeyen",
            "Destek",
            "Destek / ücret",
            "100 yetişkine doğum",
            "18–44 payı",
        ],
        &rows,
    ));
}

/// İlk ay, 10 yılda bir ve son ay.
fn table_months(last: usize) -> impl Iterator<Item = usize> {
    std::iter::once(1)
        .chain((TABLE_MONTHS..last).step_by(TABLE_MONTHS))
        .chain((last > 1).then_some(last))
}

fn country_row(state: &State, history: &History, month: usize) -> Vec<String> {
    let report = &history.reports[month - 1];
    let sum = |f: &dyn Fn(Region) -> u64| -> u64 { Region::ALL.into_iter().map(f).sum() };
    let income = |r: Region| &report.income[r.index()];
    let total = state.total();
    let mean = |f: &dyn Fn(Region) -> u64| {
        let weighted: u128 = Region::ALL
            .into_iter()
            .map(|r| u128::from(f(r)) * u128::from(state.region(r).total()))
            .sum();
        // Ortalama, en büyük değeri aşamadığı için u64'e her zaman sığar.
        weighted
            .checked_div(u128::from(total))
            .and_then(|v| u64::try_from(v).ok())
            .unwrap_or(0)
    };
    let unemployed = sum(&|r| state.labor(r).unemployed_total());
    let workforce = sum(&|r| state.labor(r).workforce());
    let vacancies = sum(&|r| report.labor[r.index()].vacancies.iter().sum());
    let (support, wages) = (sum(&|r| income(r).support), sum(&|r| income(r).wages));
    let fertile = sum(&|r| fertile_age(state, r));
    vec![
        duration(state.month()),
        basis_points(mean(&|r| u64::from(state.wellbeing(r)))),
        basis_points(mean(&|r| u64::from(state.education_level(r)))),
        percent(unemployed, workforce),
        number(vacancies),
        number(sum(&|r| state.labor(r).overqualified())),
        basis_points(mean(&|r| income(r).average_bps)),
        basis_points(mean(&|r| income(r).protected_bps)),
        number(sum(&|r| income(r).people_below_basket)),
        number(support),
        if wages == 0 {
            "—".to_string()
        } else {
            percent(support, wages)
        },
        yearly_births(state, &history.reports[..month]),
        percent(fertile, total),
    ]
}

/// Doğum ağırlığı sıfırdan büyük olan yaşlardakiler (18–44).
fn fertile_age(state: &State, region: Region) -> u64 {
    state
        .region(region)
        .adults
        .iter()
        .zip(BIRTH_AGE_WEIGHTS)
        .filter(|(_, weight)| *weight > 0)
        .map(|(count, _)| count)
        .sum()
}

fn yearly_births(state: &State, reports: &[StepReport]) -> String {
    let Some(year) = reports.last_chunk::<{ MONTHS_PER_YEAR as usize }>() else {
        return "—".to_string();
    };
    let births: u64 = year.iter().flat_map(|r| &r.flows).map(|f| f.births).sum();
    let adults: u64 = Region::ALL
        .iter()
        .map(|r| state.region(*r).adults_total())
        .sum();
    // Yüzde işareti olmadan: 100 yetişkine düşen doğum.
    percent(births, adults).replace('%', "")
}

fn push_regions(page: &mut String, name: &str, history: &History) {
    let Some(report) = history.reports.last() else {
        return;
    };
    let rows: Vec<Vec<String>> = Region::ALL
        .into_iter()
        .map(|region| {
            let wellbeing = &report.wellbeing[region.index()];
            let labor = history.last().labor(region);
            let mut row = vec![
                region.name().to_string(),
                basis_points(u64::from(wellbeing.after)),
                basis_points(u64::from(history.last().education_level(region))),
                basis_points(labor.unemployment_bps()),
            ];
            row.extend(wellbeing.needs.iter().map(|need| {
                format!(
                    "{} <span class=\"muted\">({})</span>",
                    basis_points(u64::from(need.coverage_bps)),
                    need.weight
                )
            }));
            row
        })
        .collect();
    let head: Vec<&str> = ["Bölge", "Refah", "Eğitim seviyesi", "İşsizlik"]
        .into_iter()
        .chain(Need::ALL.map(Need::name))
        .collect();
    page.push_str("<details><summary>Bölgelerin ihtiyaç ve önceliklerini göster</summary>");
    page.push_str(&table(
        &format!("{name}: ihtiyaçlar ve öncelikler"),
        "Son ay. Yüzde, ihtiyacın ne kadarının karşılandığıdır; parantezdeki sayı toplumun \
         o ihtiyaca verdiği ağırlıktır ve yılda bir, yavaşça değişir.<br>\
         <span class=\"tag\">simülasyon</span>refah, eğitim seviyesi, karşılama, ağırlık \
         <span class=\"tag\">hesaplanan</span>işsizlik",
        &head,
        &rows,
    ));
    page.push_str("</details>");
}

/// Bölge ortalamasının gizlediği grupları gösterir; hesaba katılmaz.
fn push_income_groups(page: &mut String, scenario: &Scenario, history: &History) {
    let Some(report) = history.reports.last() else {
        return;
    };
    let input = scenario.input(report.month);
    let rows: Vec<Vec<String>> = Region::ALL
        .into_iter()
        .flat_map(|region| {
            let economy = &input.regions[region.index()].economy;
            let groups = &report.income[region.index()].groups;
            INCOME_GROUP_NAMES
                .iter()
                .zip(groups)
                .map(move |(name, group)| group_row(region, name, group, economy))
        })
        .collect();
    page.push_str("<details><summary>Bölgelerin gelir gruplarını göster</summary>");
    page.push_str(&table(
        &format!("{}: gelir grupları", scenario.name),
        "Son ay. Çocuklar ve iş aramayanlar, çalışan ve işsiz gruplarına dağıtılır. %100'ün \
         altı, grubun gelirinin yetmediğini gösterir. Grubun kişi sayısına da bakın: yoksul bir \
         grup büyürken oranı aynı kalabilir.<br>\
         <span class=\"tag\">simülasyon</span>kişi \
         <span class=\"tag\">hesaplanan</span>oranlar",
        &[
            "Bölge",
            "Grup",
            "Kişi",
            "Gelir / sepet",
            "Gelir / temel ihtiyaçlar",
        ],
        &rows,
    ));
    page.push_str("</details>");
}

fn group_row(
    region: Region,
    name: &str,
    group: &IncomeGroup,
    economy: &EconomyInput,
) -> Vec<String> {
    let coverage = |cost| match group.people {
        0 => "—".to_string(),
        _ => basis_points(group.coverage_bps(cost)),
    };
    vec![
        region.name().to_string(),
        name.to_string(),
        number(group.people),
        coverage(economy.basket),
        coverage(economy.essentials_cost),
    ]
}

/// Yalnız zanaat işi açılmış senaryolarda gösterilir.
fn push_craft(page: &mut String, name: &str, history: &History) {
    let craft = Job::Craft as usize;
    let is_open = |report: &StepReport| report.labor.iter().any(|l| l.posts[craft] > 0);
    if !history.reports.iter().any(is_open) {
        return;
    }
    let rows: Vec<Vec<String>> = table_months(history.reports.len())
        .map(|month| {
            let state = &history.states[month];
            let reports = &history.reports[month - 1].labor;
            let people = |f: fn(&Labor) -> u64| -> String {
                number(Region::ALL.iter().map(|r| f(state.labor(*r))).sum())
            };
            let vacancies = |l: &LaborReport| l.vacancies[Job::Craft as usize];
            vec![
                duration(state.month()),
                people(Labor::masters),
                people(|l| l.employed_in(Job::Craft)),
                people(|l| l.masters_in_workforce() - l.employed_in(Job::Craft)),
                people(|l| l.masters() - l.masters_in_workforce()),
                people(|l| l.apprentices),
                number(reports.iter().map(vacancies).sum()),
            ]
        })
        .collect();
    page.push_str("<h3>Zanaatkârlık</h3>");
    page.push_str(&table(
        &format!("{name}: zanaatkârlık"),
        "Ülke toplamı. Çıraklık ortalama 3 yıl sürer; kişi kişi izlenmediği için birkaç çırak \
         erken bitirir. Yeni çırak yalnız usta açığı varsa alınır. Çalışan ustalar ve eğitim \
         merkezleri çırak yetiştirir.<br><span class=\"tag\">simülasyon</span>bütün sayılar",
        &[
            "Geçen süre",
            "Toplam usta",
            "Zanaat işindeki usta",
            "Diğer çalışan ve işsiz ustalar",
            "İş aramayan usta",
            "Çırak",
            "Boş zanaat işi",
        ],
        &rows,
    ));
}

/// Yalnız başka bölgede çalışmanın açık olduğu senaryolarda gösterilir.
fn push_away(page: &mut String, scenario: &Scenario, history: &History) {
    let Some(report) = history.reports.last() else {
        return;
    };
    if scenario.work_elsewhere.is_none() {
        return;
    }
    let state = history.last();
    let rows: Vec<Vec<String>> = Region::ALL
        .into_iter()
        .map(|region| {
            let (labor, away) = (state.labor(region), &report.away[region.index()]);
            let going = |host: &Region| labor.away_to(*host).iter().sum::<u64>();
            let main_host = Region::ALL.into_iter().max_by_key(going);
            vec![
                region.name().to_string(),
                number(labor.away_total()),
                main_host
                    .filter(|host| going(host) > 0)
                    .map_or("—".to_string(), |host| host.name().to_string()),
                number(away.incoming.iter().sum()),
                number(away.sent),
                basis_points(labor.unemployment_bps()),
            ]
        })
        .collect();
    page.push_str("<h3>Başka bölgede çalışma</h3>");
    page.push_str(&table(
        &format!("{}: başka bölgede çalışma", scenario.name),
        "Son ay. Gidenlerin evi değişmez ve kendi bölgelerinin nüfusunda sayılırlar. Ücret; \
         gittikleri yerdeki geçim, yol ve eve gönderilen para olarak üçe bölünür. Gıda, konut, \
         ısınma ve bakım ihtiyaçları çalıştıkları bölgede sayılır. Bu kişilerin kendi refahı hesaplanmaz. \
         Yerel işsizler önce işe alınır.<br><span class=\"tag\">simülasyon</span>kişiler ve \
         gönderilen para <span class=\"tag\">hesaplanan</span>işsizlik",
        &[
            "Bölge",
            "Başka bölgede çalışan",
            "En çok gidilen bölge",
            "Buraya gelen",
            "Eve gönderilen para",
            "İşsizlik",
        ],
        &rows,
    ));
}

/// Yalnız göçün açık olduğu senaryolarda gösterilir; bütün sürenin toplamıdır.
fn push_migration(page: &mut String, scenario: &Scenario, history: &History) {
    if scenario.migration.is_none() {
        return;
    }
    let rows: Vec<Vec<String>> = Region::ALL
        .into_iter()
        .map(|region| {
            let i = region.index();
            let sum = |f: &dyn Fn(&StepReport) -> u64| history.reports.iter().map(f).sum::<u64>();
            let going = |host: &Region| sum(&|r| r.migration[i].moved_to[host.index()]);
            let main_host = Region::ALL.into_iter().max_by_key(going);
            vec![
                region.name().to_string(),
                number(sum(&|r| r.flows[i].departures)),
                number(sum(&|r| r.migration[i].children)),
                main_host
                    .filter(|host| going(host) > 0)
                    .map_or("—".to_string(), |host| host.name().to_string()),
                number(sum(&|r| r.flows[i].arrivals)),
                basis_points(history.last().labor(region).unemployment_bps()),
            ]
        })
        .collect();
    page.push_str("<h3>Göç</h3>");
    page.push_str(&table(
        &format!("{}: göç", scenario.name),
        "Bütün sürenin toplamı; işsizlik son aydır. Göçü işsizler başlatır, aileleri de \
         onlarla taşınır. Aile, işgücüne düşen ortalama çocuk ve iş aramayan sayısıdır; gerçek \
         haneler izlenmez. 45 yaş ve üstü taşınmaz.<br>\
         <span class=\"tag\">simülasyon</span>kişiler <span class=\"tag\">hesaplanan</span>işsizlik",
        &[
            "Bölge",
            "Taşınan",
            "Taşınan çocuk",
            "En çok taşınılan bölge",
            "Buraya taşınan",
            "İşsizlik",
        ],
        &rows,
    ));
}
