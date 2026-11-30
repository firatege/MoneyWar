//! Yerel iş piyasası: kim çalışıyor, kim iş arıyor, boş işler neden dolmuyor?
//!
//! Aylık sıra: nüfus değişimi → katılım → iş bulma sınırı → normal ayrılma
//! ([`begin`]) → başka bölgeden dönenler ([`crate::away`]) → işten çıkarma →
//! çıraklık → işe alım ([`finish`]) → başka bölgeye gidenler. İş bulma sınırı
//! ayrılmalardan **önce** hesaplanır;
//! bu ay işini kaybeden kişi en erken gelecek ay işe alınır.

use serde::Serialize;

use crate::{
    Region,
    craft::{CraftCarry, Training, train},
    hiring::{Hiring, Seekers, hire},
    input::{EconomyInput, LaborRules},
    math::{BPS, cut_point, split, take_rate},
    region::RegionOrder,
    report::RegionFlow,
    state::EDUCATIONS,
};

/// Eğitim isteyen işler: genel, teknik, uzmanlık.
pub const SCHOOL_JOBS: usize = 3;
/// Bunlara ek olarak zanaat.
pub const JOBS: usize = SCHOOL_JOBS + 1;

/// Yeterlikler: üç eğitim düzeyi ve ustalık.
pub const QUALIFICATIONS: usize = EDUCATIONS + 1;
pub(crate) const MASTER: usize = EDUCATIONS;
// Her yeterliğin kendi işi aynı sıradadır; `overqualified` buna dayanır.
const _: () = assert!(MASTER == Job::Craft as usize);

/// Geçerli (yeterlik, iş) çiftleri. Olmayan çiftin grubu da yoktur, bu yüzden
/// kimse yetkin olmadığı işte çalışamaz.
pub(crate) const WORKER_CELLS: [(usize, usize); CELLS] = [
    (0, 0),
    (1, 0),
    (1, 1),
    (2, 0),
    (2, 1),
    (2, 2),
    (MASTER, 0),
    (MASTER, 3),
];
/// Başlangıçta dolu olabilen gruplar; ilk ayda usta yoktur.
pub(crate) const START_CELLS: usize = 6;
pub(crate) const CELLS: usize = START_CELLS + 2;
/// Sonuncusu çıraklar.
const ALL_CELLS: usize = 2 * QUALIFICATIONS + CELLS + 1;

const UNEMPLOYED_END: usize = 2 * QUALIFICATIONS;
const WORKERS_END: usize = UNEMPLOYED_END + CELLS;

// Bölüştürmelerin kesim noktası numaraları (1–2 nüfusta kullanılıyor).
const DEATHS: u64 = 3;
const RETIREMENTS: u64 = 4;
const ENTRANTS: u64 = 5;
const PARTICIPATION: u64 = 6;
const LAYOFFS: u64 = 10;

/// Başka bölgede çalışanlar: `[gidilen bölge][çalışan grubu]`.
pub(crate) type Away = [[u64; CELLS]; Region::COUNT];
type AwayCarry = [[u32; CELLS]; Region::COUNT];

/// İş türü. İlk üçü kendi düzeyini ve üstündeki eğitimi kabul eder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// Herkes çalışabilir.
    General,
    /// En az lise.
    Technical,
    /// Yükseköğretim.
    Professional,
    /// Yalnız ustalar. Ustalar genel işlerde de çalışabilir.
    Craft,
}

impl Job {
    pub const ALL: [Self; JOBS] = [
        Self::General,
        Self::Technical,
        Self::Professional,
        Self::Craft,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::General => "Genel",
            Self::Technical => "Teknik",
            Self::Professional => "Uzmanlık",
            Self::Craft => "Zanaat",
        }
    }
}

/// Bir işte o ay işe alımı neyin sınırladığı.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HiringLimit {
    /// Boş iş kalmadı.
    #[default]
    Full,
    /// Boş iş var ama uygun eğitimli işsiz yok.
    NoQualifiedSeekers,
    /// Boş işler ayda ancak belli bir oranda dolabiliyor.
    FillSpeed,
    /// Uygun işsizlerin ayda ancak bir kısmı iş bulabiliyor.
    SearchSpeed,
}

impl HiringLimit {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Full => "boş iş kalmadı",
            Self::NoQualifiedSeekers => "uygun eğitimli işsiz yok",
            Self::FillSpeed => "işe alım yavaş",
            Self::SearchSpeed => "işsizlerin iş bulması zaman alıyor",
        }
    }
}

/// Evi bu bölgede olan yetişkinlerin iş durumu: 17 yerel grup ve başka
/// bölgede çalışanlar. Sıra: temel, lise, yükseköğretim, usta.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Labor {
    /// İş aramayanlar.
    pub inactive: [u64; QUALIFICATIONS],
    pub unemployed: [u64; QUALIFICATIONS],
    /// Sıra: temel–genel, lise–genel, lise–teknik, yüksek–genel,
    /// yüksek–teknik, yüksek–uzmanlık, usta–genel, usta–zanaat.
    pub workers: [u64; CELLS],
    /// Ücretli çalışır ama iş sayısından yer almaz.
    pub apprentices: u64,
    /// Başka bölgede çalışanlar; önce gittikleri bölge, sonra `workers` sırası.
    pub away: Away,
}

impl Labor {
    pub fn total(&self) -> u64 {
        self.cells().iter().sum::<u64>() + self.away_total()
    }

    /// Çıraklar ve başka bölgede çalışanlar dahil.
    pub fn employed(&self) -> u64 {
        self.workers.iter().sum::<u64>() + self.apprentices + self.away_total()
    }

    pub fn away_total(&self) -> u64 {
        self.away.iter().flatten().sum()
    }

    /// Verilen bölgede çalışanlar, işlere göre.
    pub fn away_to(&self, host: Region) -> [u64; JOBS] {
        self.away_to_index(host.index())
    }

    pub(crate) fn away_to_index(&self, host: usize) -> [u64; JOBS] {
        std::array::from_fn(|job| workers_in(&self.away[host], job).iter().sum())
    }

    /// Yerel ve başka bölgedeki çalışanlardan seçilenler.
    fn sum_all(&self, keep: impl Fn(usize, usize) -> bool) -> u64 {
        let away: u64 = self.away.iter().map(|cells| sum_cells(cells, &keep)).sum();
        sum_cells(&self.workers, &keep) + away
    }

    /// Başka bölgede çalışan ustalar.
    pub(crate) fn masters_away(&self) -> u64 {
        let is_master = |q, _| q == MASTER;
        self.away
            .iter()
            .map(|cells| sum_cells(cells, is_master))
            .sum()
    }

    pub fn masters(&self) -> u64 {
        self.inactive[MASTER] + self.masters_in_workforce()
    }

    /// Çalışan (başka bölgede de olabilir) ya da iş arayan ustalar.
    pub fn masters_in_workforce(&self) -> u64 {
        self.unemployed[MASTER] + self.sum_all(|q, _| q == MASTER)
    }

    pub fn unemployed_total(&self) -> u64 {
        self.unemployed.iter().sum()
    }

    pub fn workforce(&self) -> u64 {
        self.employed() + self.unemployed_total()
    }

    /// Bu bölgede çalışan yerel halk.
    pub fn employed_in(&self, job: Job) -> u64 {
        workers_in(&self.workers, job as usize).iter().sum()
    }

    /// Eğitiminin altındaki bir işte çalışanlar; genel işteki ustalar dahil.
    pub fn overqualified(&self) -> u64 {
        self.sum_all(|qualification, job| qualification != job)
    }

    /// İşsizlerin işgücüne oranı.
    pub fn unemployment_bps(&self) -> u64 {
        (self.unemployed_total() * u64::from(BPS))
            .checked_div(self.workforce())
            .unwrap_or(0)
    }

    /// Eğitime göre işgücü ve toplam yetişkin. Ustalar ve çıraklar Temel
    /// sayılır; böylece usta olmak tek başına işgücünü büyütmez.
    fn by_education(&self, education: usize) -> (u64, u64) {
        let workers = self.sum_all(|q, _| education_of(q) == education);
        let apprentices = if education == 0 { self.apprentices } else { 0 };
        let unemployed: u64 = only(&self.unemployed, education).iter().sum();
        let inactive: u64 = only(&self.inactive, education).iter().sum();
        let workforce = workers + apprentices + unemployed;
        (workforce, workforce + inactive)
    }

    /// Katılım hedefi tutsaydı işgücü kaç kişi olurdu?
    pub(crate) fn target_workforce(&self, participation_bps: &[u32; EDUCATIONS]) -> u64 {
        (0..EDUCATIONS)
            .map(|e| target(self.by_education(e).1, participation_bps[e]))
            .sum()
    }

    /// Boş işler; çalışanlar iş sayısını aşmamalı.
    fn vacancies(&self, posts: &[u64; JOBS]) -> [u64; JOBS] {
        std::array::from_fn(|j| posts[j] - self.employed_in(Job::ALL[j]))
    }

    fn cells(&self) -> [u64; ALL_CELLS] {
        std::array::from_fn(|i| match i {
            0..QUALIFICATIONS => self.inactive[i],
            QUALIFICATIONS..UNEMPLOYED_END => self.unemployed[i - QUALIFICATIONS],
            UNEMPLOYED_END..WORKERS_END => self.workers[i - UNEMPLOYED_END],
            _ => self.apprentices,
        })
    }

    /// Başlangıç tablosu. Çalışanlar katılım hedefine sığmıyorsa `None`.
    pub(crate) fn start(
        adults_by_education: [u64; EDUCATIONS],
        workers: [u64; START_CELLS],
        participation_bps: &[u32; EDUCATIONS],
    ) -> Option<Self> {
        let mut labor = Self {
            workers: std::array::from_fn(|i| workers.get(i).copied().unwrap_or(0)),
            ..Self::default()
        };
        for e in 0..EDUCATIONS {
            let working = workers
                .iter()
                .zip(WORKER_CELLS)
                .filter(|(_, (education, _))| *education == e)
                .try_fold(0u64, |sum, (count, _)| sum.checked_add(*count))?;
            let workforce = target(adults_by_education[e], participation_bps[e]);
            labor.unemployed[e] = workforce.checked_sub(working)?;
            labor.inactive[e] = adults_by_education[e] - workforce;
        }
        Some(labor)
    }
}

/// Ustalar Temel eğitimlidir.
const fn education_of(qualification: usize) -> usize {
    if qualification == MASTER {
        0
    } else {
        qualification
    }
}

/// Yalnız bir eğitim düzeyinin yeterlikleri; diğerleri sıfır.
fn only(counts: &[u64; QUALIFICATIONS], education: usize) -> [u64; QUALIFICATIONS] {
    std::array::from_fn(|q| {
        if education_of(q) == education {
            counts[q]
        } else {
            0
        }
    })
}

fn target(adults: u64, participation_bps: u32) -> u64 {
    take_rate(adults, participation_bps, BPS, 0).0
}

fn sum_cells(workers: &[u64; CELLS], keep: impl Fn(usize, usize) -> bool) -> u64 {
    workers
        .iter()
        .zip(WORKER_CELLS)
        .filter(|(_, (qualification, job))| keep(*qualification, *job))
        .map(|(count, _)| count)
        .sum()
}

/// Yalnız bu işi yapabilen yeterlikler; diğerleri sıfır.
pub(crate) fn can_work(counts: &[u64; QUALIFICATIONS], job: usize) -> [u64; QUALIFICATIONS] {
    std::array::from_fn(|q| {
        if WORKER_CELLS.contains(&(q, job)) {
            counts[q]
        } else {
            0
        }
    })
}

/// Yalnız bir işin grupları; diğerleri sıfır.
pub(crate) fn workers_in(workers: &[u64; CELLS], job: usize) -> [u64; CELLS] {
    std::array::from_fn(|i| {
        if WORKER_CELLS[i].1 == job {
            workers[i]
        } else {
            0
        }
    })
}

/// Sonraki aya taşınan kesirler.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct LaborCarry {
    participation: [u32; EDUCATIONS],
    contacts: [u32; QUALIFICATIONS],
    turnover: [u32; CELLS],
    away_turnover: AwayCarry,
    fill: [u32; JOBS],
    craft: CraftCarry,
}

/// Bir bölgenin bir aydaki iş hareketleri; her alan ayrı bir nedendir.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LaborReport {
    /// Başka bölgede çalışanlar dahil; aşağıdaki emeklilik de öyle.
    pub worker_deaths: u64,
    pub worker_retirements: u64,
    /// 15 yaşına gelip iş aramayanlar grubuna girenler.
    pub entrants: u64,
    pub started_searching: u64,
    pub stopped_searching: u64,
    /// Yerel işlerden normal ayrılma.
    pub turnover: u64,
    /// İş sayısı azaldığı için işten çıkarma.
    pub layoffs: [u64; JOBS],
    pub hires: [u64; JOBS],
    pub apprentices_started: u64,
    /// Çıraklığı bitirip iş aramaya başlayan yeni ustalar.
    pub apprentices_finished: u64,
    pub posts: [u64; JOBS],
    /// Ay sonunda boş kalan işler.
    pub vacancies: [u64; JOBS],
    /// İşe alım sırasında bu işe uygun, henüz yerleşmemiş işsizler.
    pub qualified_seekers: [u64; JOBS],
    pub limits: [HiringLimit; JOBS],
}

impl LaborReport {
    /// Yerel iş kaydına, diğer bölgelerden gelenlerin tuttuğu işleri ekler:
    /// `before`, yerel işe alımdan önce gelenler; `after`, ay sonundakiler.
    pub(crate) fn with_guests(
        &self,
        posts: &[u64; JOBS],
        before: &[u64; JOBS],
        after: &[u64; JOBS],
    ) -> Self {
        let vacancies = std::array::from_fn(|j| self.vacancies[j] + before[j] - after[j]);
        Self {
            posts: *posts,
            vacancies,
            limits: std::array::from_fn(|j| match vacancies[j] {
                0 => HiringLimit::Full,
                _ => self.limits[j],
            }),
            ..self.clone()
        }
    }
}

/// Ayın ilk yarısının sonucu: henüz kimse işe alınmadı.
#[derive(Debug)]
pub(crate) struct Begun {
    pub labor: Labor,
    seekers: Seekers,
    /// İşe alım ve çıraklık kesirleri henüz geçen ayındır.
    carry: LaborCarry,
    report: LaborReport,
    /// Başka bölgedeki işinden normal ayrılıp dönenler.
    pub away_turnover: u64,
}

/// Yerel işe alımdan sonra kalanlar: diğer bölgelere açılan yerler ve bu ay
/// hâlâ iş bulabilecek işsizler.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Opening {
    pub seats: [u64; JOBS],
    pub contacts: [u64; QUALIFICATIONS],
}

/// Bir bölgenin yerel iş piyasasının ay sonu.
#[derive(Debug)]
pub(crate) struct Finished {
    pub labor: Labor,
    pub carry: LaborCarry,
    pub report: LaborReport,
    pub opening: Opening,
}

/// Nüfus değişimi, katılım ve normal işten ayrılma; girdiyi değiştirmez.
pub(crate) fn begin(
    old: &Labor,
    carry: &LaborCarry,
    flow: &RegionFlow,
    economy: &EconomyInput,
    rules: &LaborRules,
    order: &RegionOrder,
    month: u32,
) -> Begun {
    let alive = remove(old, flow.adult_deaths, order, cut_point(month, DEATHS));
    let staying = remove(&alive, flow.retired, order, cut_point(month, RETIREMENTS));
    let grown = add_entrants(&staying, flow.came_of_age, economy, month);
    let (active, participation, searching) =
        move_participation(&grown, carry, economy, rules.participation_speed_bps, month);

    let contacts = take_each(&active.unemployed, rules.contact_bps, &carry.contacts);
    let left = take_each(&active.workers, rules.separation_bps, &carry.turnover);
    let remaining = dismiss(&active, &left.map(|(count, _)| count));
    let (labor, away_turnover) = leave_away(&remaining, rules.separation_bps, &carry.away_turnover);

    Begun {
        seekers: Seekers::new(active.unemployed, &contacts),
        away_turnover: remaining.away_total() - labor.away_total(),
        labor,
        carry: LaborCarry {
            participation,
            contacts: contacts.map(|(_, rest)| rest),
            turnover: left.map(|(_, rest)| rest),
            away_turnover,
            ..carry.clone()
        },
        report: LaborReport {
            worker_deaths: old.employed() - alive.employed(),
            worker_retirements: alive.employed() - staying.employed(),
            entrants: flow.came_of_age,
            started_searching: searching[0],
            stopped_searching: searching[1],
            turnover: left.iter().map(|(count, _)| count).sum(),
            ..LaborReport::default()
        },
    }
}

/// İşten çıkarma, çıraklık ve yerel işe alım. `labor`, başka bölgeden dönenleri
/// de içerir; `economy.posts`, diğer bölgelerden gelenlerin tuttuğu işler hariçtir.
pub(crate) fn finish(
    begun: &Begun,
    labor: &Labor,
    economy: &EconomyInput,
    fill_bps: u32,
    month: u32,
) -> Finished {
    let (kept, layoffs) = lay_off(labor, &economy.posts, month);
    let (craft, hiring) =
        train_and_hire(&kept, begun.seekers, &begun.carry, economy, fill_bps, month);
    Finished {
        carry: LaborCarry {
            fill: hiring.carry,
            craft: craft.carry,
            ..begun.carry.clone()
        },
        report: LaborReport {
            layoffs,
            hires: hiring.hires,
            apprentices_started: craft.started,
            apprentices_finished: craft.finished,
            posts: economy.posts,
            vacancies: hiring.labor.vacancies(&economy.posts),
            qualified_seekers: hiring.qualified_seekers,
            limits: hiring.limits,
            ..begun.report.clone()
        },
        opening: Opening {
            seats: hiring.unused,
            contacts: hiring.left.contacts,
        },
        labor: hiring.labor,
    }
}

/// Önce çıraklık, sonra işe alım; çırak olanlar bu ay işe alınamaz.
fn train_and_hire(
    labor: &Labor,
    seekers: Seekers,
    carry: &LaborCarry,
    economy: &EconomyInput,
    fill_bps: u32,
    month: u32,
) -> (Training, Hiring) {
    let craft = train(labor, seekers.contacts[0], carry.craft, economy, fill_bps);
    let left = seekers.without_apprentices(craft.started);
    let hiring = hire(&craft.labor, left, carry.fill, economy, fill_bps, month);
    (craft, hiring)
}

/// Her gruptan aynı oranda kişi; kalanlar grup grup taşınır.
fn take_each<const N: usize>(
    counts: &[u64; N],
    rate_bps: u32,
    carry: &[u32; N],
) -> [(u64, u32); N] {
    std::array::from_fn(|i| take_rate(counts[i], rate_bps, BPS, carry[i]))
}

/// Ölen ya da emekli olanları bütün gruplardan, büyüklüklerine göre çıkarır.
fn remove(labor: &Labor, count: u64, order: &RegionOrder, cut: u64) -> Labor {
    let cells = labor.cells();
    let [here, gone] = split(count, &[cells.iter().sum(), labor.away_total()], cut);
    let parts = split(here, &cells, cut);
    Labor {
        inactive: std::array::from_fn(|e| labor.inactive[e] - parts[e]),
        unemployed: std::array::from_fn(|e| labor.unemployed[e] - parts[QUALIFICATIONS + e]),
        workers: std::array::from_fn(|i| labor.workers[i] - parts[UNEMPLOYED_END + i]),
        apprentices: labor.apprentices - parts[WORKERS_END],
        away: remove_away(&labor.away, gone, order, cut),
    }
}

fn remove_away(away: &Away, count: u64, order: &RegionOrder, cut: u64) -> Away {
    if count == 0 {
        return *away;
    }
    let by_host = away.map(|cells| cells.iter().sum());
    let hosts = order.split(count, &by_host, cut);
    std::array::from_fn(|host| {
        let removed = split(hosts[host], &away[host], cut);
        std::array::from_fn(|i| away[host][i] - removed[i])
    })
}

fn add_entrants(labor: &Labor, count: u64, economy: &EconomyInput, month: u32) -> Labor {
    let shares = economy.entrant_education_bps.map(u64::from);
    let parts = split(count, &shares, cut_point(month, ENTRANTS));
    Labor {
        inactive: std::array::from_fn(|q| labor.inactive[q] + parts.get(q).copied().unwrap_or(0)),
        ..labor.clone()
    }
}

/// İşgücünü hedefe yaklaştırır ama hedefi aşmaz. Çalışanlar çıkarılmaz.
/// Dönen dizi: aramaya başlayanlar ve bırakanlar.
fn move_participation(
    labor: &Labor,
    carry: &LaborCarry,
    economy: &EconomyInput,
    speed_bps: u32,
    month: u32,
) -> (Labor, [u32; EDUCATIONS], [u64; 2]) {
    let mut next = labor.clone();
    let mut rests = carry.participation;
    let mut moved = [0; 2];
    for (e, carried) in rests.iter_mut().enumerate() {
        let (workforce, adults) = labor.by_education(e);
        let goal = target(adults, economy.participation_bps[e]);
        let is_joining = goal > workforce;
        let source = if is_joining {
            only(&labor.inactive, e)
        } else {
            only(&labor.unemployed, e)
        };
        let (speed, rest) = take_rate(source.iter().sum(), speed_bps, BPS, *carried);
        let count = speed.min(goal.abs_diff(workforce));
        *carried = rest;
        let parts = split(count, &source, cut_point(month, PARTICIPATION + e as u64));
        let (from, to) = if is_joining {
            (&mut next.inactive, &mut next.unemployed)
        } else {
            (&mut next.unemployed, &mut next.inactive)
        };
        for (q, part) in parts.into_iter().enumerate() {
            from[q] -= part;
            to[q] += part;
        }
        moved[usize::from(!is_joining)] += count;
    }
    (next, rests, moved)
}

/// Başka bölgedeki işlerden normal ayrılma. Kimse yoksa kesirler aynı kalır.
fn leave_away(labor: &Labor, rate_bps: u32, carry: &AwayCarry) -> (Labor, AwayCarry) {
    if labor.away_total() == 0 {
        return (labor.clone(), *carry);
    }
    let left: [[(u64, u32); CELLS]; Region::COUNT] =
        std::array::from_fn(|host| take_each(&labor.away[host], rate_bps, &carry[host]));
    let leaving = left.map(|cells| cells.map(|(count, _)| count));
    let rests = left.map(|cells| cells.map(|(_, rest)| rest));
    (dismiss_away(labor, &leaving), rests)
}

/// Verilen çalışanları kendi yeterliklerinin işsiz grubuna taşır.
fn dismiss(labor: &Labor, leaving: &[u64; CELLS]) -> Labor {
    Labor {
        unemployed: std::array::from_fn(|e| {
            labor.unemployed[e] + sum_cells(leaving, |education, _| education == e)
        }),
        workers: std::array::from_fn(|i| labor.workers[i] - leaving[i]),
        ..labor.clone()
    }
}

/// Başka bölgedeki işinden ayrılanlar evine işsiz olarak döner.
pub(crate) fn dismiss_away(labor: &Labor, leaving: &Away) -> Labor {
    let back = |q: usize| -> u64 {
        let returning = leaving
            .iter()
            .map(|cells| sum_cells(cells, |cell, _| cell == q));
        returning.sum()
    };
    Labor {
        unemployed: std::array::from_fn(|q| labor.unemployed[q] + back(q)),
        away: std::array::from_fn(|host| {
            std::array::from_fn(|i| labor.away[host][i] - leaving[host][i])
        }),
        ..labor.clone()
    }
}

/// İş sayısını aşan çalışanlar hemen, gruplarına orantılı olarak çıkarılır.
fn lay_off(labor: &Labor, posts: &[u64; JOBS], month: u32) -> (Labor, [u64; JOBS]) {
    let excess: [u64; JOBS] =
        std::array::from_fn(|j| labor.employed_in(Job::ALL[j]).saturating_sub(posts[j]));
    let parts: [[u64; CELLS]; JOBS] = std::array::from_fn(|j| {
        split(
            excess[j],
            &workers_in(&labor.workers, j),
            cut_point(month, LAYOFFS + j as u64),
        )
    });
    let leaving = std::array::from_fn(|i| parts.iter().map(|p| p[i]).sum());
    (dismiss(labor, &leaving), excess)
}
