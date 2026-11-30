//! Başka bölgede çalışma: kişinin evi değişmez, kazandığının kalanını eve yollar.
//!
//! `ücret = gidilen yerde geçim + yol + eve gönderilen`. Yerel işsizler önce
//! işe alınır; kalan işler aynı ayın işe alım hızıyla diğer bölgelere açılır.
//! Giden kişinin kendi refahı hesaplanmaz.

use serde::{Deserialize, Serialize};

use crate::{
    Region, SocietyError,
    input::{EconomyInput, MAX_MONEY},
    labor::{
        CELLS, JOBS, Job, Labor, Opening, QUALIFICATIONS, WORKER_CELLS, can_work, dismiss_away,
        workers_in,
    },
    math::{BPS, cut_point, split, take_rate},
    region::RegionOrder,
};

const REGIONS: usize = Region::COUNT;

// Kesim noktası numaraları; her iş için ayrı bir numara kullanılır.
const CUTS: u64 = 30;
const CUT_CELLS: u64 = 40;
const DESTINATIONS: u64 = 50;
const ARRIVALS: u64 = 60;
const SKILLS: u64 = 70;

/// Başka bölgede çalışma kuralları; verilmezse kapalıdır. Sayılar oyun değeridir.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AwayRules {
    /// Kişi başına aylık yol masrafı.
    pub travel_cost: u64,
    /// Gitmek için, eve gidecek para işsizlik desteğini en az bu kadar aşmalı.
    /// Dönmek için aranmaz; böylece küçük değişiklikler git-gel yaratmaz.
    pub min_gain: u64,
    /// İşgücünün en fazla ne kadarı başka bölgede olabilir.
    pub max_share_bps: u32,
}

impl AwayRules {
    pub(crate) fn validate(&self) -> Result<(), SocietyError> {
        if self.travel_cost.max(self.min_gain) > MAX_MONEY || self.max_share_bps > BPS {
            return Err(SocietyError::InvalidAwayRules);
        }
        Ok(())
    }

    /// Eve gönderilecek para; ücret geçime ve yola yetmiyorsa `None`.
    fn sent(&self, host: &EconomyInput, job: usize) -> Option<u64> {
        host.wages[job].checked_sub(host.basket + self.travel_cost)
    }

    /// Eve gidecek paranın işsizlik desteğinden fazlası; dönmek daha iyiyse `None`.
    fn gain(&self, home: &EconomyInput, host: &EconomyInput, job: usize) -> Option<u64> {
        self.sent(host, job)?.checked_sub(home.support.unemployed)
    }
}

/// Bir bölgenin bir aylık kaydı. `incoming` dışındakiler, evi bu bölgede
/// olanları anlatır.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AwayReport {
    /// Bu ay gidenler, gittikleri bölgeye göre.
    pub left: [u64; REGIONS],
    /// Normal işten ayrılıp dönenler.
    pub returned_turnover: u64,
    /// Çalıştığı iş kapandığı için dönenler.
    pub returned_cuts: u64,
    /// Artık kazançlı olmadığı için dönenler.
    pub returned_unprofitable: u64,
    /// Ay sonunda bu bölgede çalışan, evi başka bölgede olanlar.
    pub incoming: [u64; JOBS],
    /// Eve gönderilen para. `sent + living + travel`, başka bölgede kazanılan
    /// ücretin tamamıdır.
    pub sent: u64,
    /// Gidilen yerdeki geçim masrafı.
    pub living: u64,
    /// Yol masrafı.
    pub travel: u64,
}

impl AwayReport {
    /// Bu ay eve dönen herkes.
    pub fn returned(&self) -> u64 {
        self.returned_turnover + self.returned_cuts + self.returned_unprofitable
    }
}

/// Bölgelerin ay sonundaki işleri. Bölgeler [`Region::ALL`] sırasındadır.
type Economies = [EconomyInput; REGIONS];

/// Her işte, bu bölgede çalışan diğer bölgelerden gelenler.
pub(crate) fn incoming(labors: &[Labor; REGIONS], host: usize) -> [u64; JOBS] {
    std::array::from_fn(|j| {
        labors
            .iter()
            .map(|labor| labor.away_to_index(host)[j])
            .sum()
    })
}

/// Kazançsız işten ve kapanan işlerden dönenler. Dönen diziler: kazançsız, iş kaybı.
pub(crate) fn send_home(
    labors: &[Labor; REGIONS],
    economies: &Economies,
    rules: Option<&AwayRules>,
    order: &RegionOrder,
    month: u32,
) -> ([Labor; REGIONS], [[u64; 2]; REGIONS]) {
    if labors.iter().all(|labor| labor.away_total() == 0) {
        return (labors.clone(), [[0; 2]; REGIONS]);
    }
    let staying: [Labor; REGIONS] = std::array::from_fn(|home| {
        let leaving = std::array::from_fn(|host| {
            std::array::from_fn(|cell| {
                let job = WORKER_CELLS[cell].1;
                let pays = rules
                    .and_then(|r| r.gain(&economies[home], &economies[host], job))
                    .is_some();
                if pays {
                    0
                } else {
                    labors[home].away[host][cell]
                }
            })
        });
        dismiss_away(&labors[home], &leaving)
    });
    let cuts: [[[u64; REGIONS]; JOBS]; REGIONS] = std::array::from_fn(|host| {
        cut_incoming(&staying, host, &economies[host].posts, order, month)
    });
    let kept: [Labor; REGIONS] = std::array::from_fn(|home| {
        let leaving = std::array::from_fn(|host| {
            let parts: [[u64; CELLS]; JOBS] = std::array::from_fn(|j| {
                let cells = workers_in(&staying[home].away[host], j);
                split(
                    cuts[host][j][home],
                    &cells,
                    cut_point(month, CUT_CELLS + j as u64),
                )
            });
            std::array::from_fn(|cell| parts.iter().map(|p| p[cell]).sum())
        });
        dismiss_away(&staying[home], &leaving)
    });
    let returned = std::array::from_fn(|i| {
        let (before, middle) = (labors[i].away_total(), staying[i].away_total());
        [before - middle, middle - kept[i].away_total()]
    });
    (kept, returned)
}

/// İş sayısını aşan çalışanlar, yerel halk ve gelenler arasında orantılı
/// çıkarılır. Burada yalnız gelenlerin payı döner; yerel payı
/// [`crate::labor`] çıkarır.
fn cut_incoming(
    labors: &[Labor; REGIONS],
    host: usize,
    posts: &[u64; JOBS],
    order: &RegionOrder,
    month: u32,
) -> [[u64; REGIONS]; JOBS] {
    std::array::from_fn(|j| {
        let local = labors[host].employed_in(Job::ALL[j]);
        let from: [u64; REGIONS] = std::array::from_fn(|home| labors[home].away_to_index(host)[j]);
        let guests: u64 = from.iter().sum();
        let excess = (local + guests).saturating_sub(posts[j]);
        let cut = cut_point(month, CUTS + j as u64);
        let [_, guests_cut] = split(excess, &[local, guests], cut);
        order.split(guests_cut, &from, cut)
    })
}

/// Gidenler: `[ev][gidilen bölge]`.
pub(crate) type Left = [[u64; REGIONS]; REGIONS];

/// Bir ayın eşleştirmesi; değişen bütün sayılar burada tutulur.
#[derive(Debug)]
struct Matching {
    labors: [Labor; REGIONS],
    left: Left,
    /// Yerel işe alımdan sonra kalan imkânlar.
    openings: [Opening; REGIONS],
    /// Evden daha kaç kişi gidebilir.
    quota: [u64; REGIONS],
    /// Gidilen bölgede kaç kişilik konut var.
    housing: [u64; REGIONS],
}

/// Kalan işleri diğer bölgelerin işsizlerine açar. `housing`, boş konuttur.
/// Konut ve pay sınırı yalnız yeni gidenlere uygulanır; sınır düşerse
/// çalışanlar geri gönderilmez.
pub(crate) fn match_away(
    labors: [Labor; REGIONS],
    openings: &[Opening; REGIONS],
    housing: [u64; REGIONS],
    economies: &Economies,
    rules: &AwayRules,
    order: &RegionOrder,
    month: u32,
) -> ([Labor; REGIONS], Left) {
    let quota = std::array::from_fn(|i| {
        let (limit, _) = take_rate(labors[i].workforce(), rules.max_share_bps, BPS, 0);
        limit.saturating_sub(labors[i].away_total())
    });
    let start = Matching {
        labors,
        left: [[0; REGIONS]; REGIONS],
        openings: *openings,
        quota,
        housing,
    };
    // Yerel işe alımla aynı sıra: önce daha çok yeterlik isteyen işler.
    let done = (0..JOBS).rev().fold(start, |matching, job| {
        matching.fill(job, economies, rules, order, month)
    });
    (done.labors, done.left)
}

impl Matching {
    /// Bütün bölgeler aynı anda başvurur ve yerleşir; bölge sırası öncelik vermez.
    fn fill(
        self,
        job: usize,
        economies: &Economies,
        rules: &AwayRules,
        order: &RegionOrder,
        month: u32,
    ) -> Self {
        let stream = |base: u64| cut_point(month, base + job as u64);
        let seats: [u64; REGIONS] =
            std::array::from_fn(|host| self.openings[host].seats[job].min(self.housing[host]));
        let applications: [[u64; REGIONS]; REGIONS] = std::array::from_fn(|home| {
            let weights: [u64; REGIONS] = std::array::from_fn(|host| {
                let gain = rules.gain(&economies[home], &economies[host], job);
                match gain {
                    // Kazanç sıfır olsa da gidilebilir; +1 ağırlığı sıfırlamaz.
                    Some(g) if host != home && g >= rules.min_gain => seats[host] * (g + 1),
                    _ => 0,
                }
            });
            if weights.iter().all(|w| *w == 0) {
                return [0; REGIONS];
            }
            let able: u64 = self.openings[home].able(job).iter().sum();
            order.split(able.min(self.quota[home]), &weights, stream(DESTINATIONS))
        });
        let arrivals: [[u64; REGIONS]; REGIONS] = std::array::from_fn(|host| {
            let from: [u64; REGIONS] = std::array::from_fn(|home| applications[home][host]);
            let count = seats[host].min(from.iter().sum());
            order.split(count, &from, stream(ARRIVALS))
        });
        self.settle(job, &arrivals, order, stream(SKILLS))
    }

    /// `arrivals[gidilen bölge][ev]` kişiyi yeni işine yerleştirir.
    fn settle(
        mut self,
        job: usize,
        arrivals: &[[u64; REGIONS]; REGIONS],
        order: &RegionOrder,
        cut: u64,
    ) -> Self {
        for host in order.indices() {
            let from = &arrivals[host];
            for (home, count) in from.iter().enumerate() {
                let parts = split(*count, &self.openings[home].able(job), cut);
                for (cell, (skill, cell_job)) in WORKER_CELLS.into_iter().enumerate() {
                    if cell_job == job {
                        self.labors[home].away[host][cell] += parts[skill];
                        self.labors[home].unemployed[skill] -= parts[skill];
                        self.openings[home].contacts[skill] -= parts[skill];
                    }
                }
                self.left[home][host] += count;
                self.quota[home] -= count;
            }
            let arrived: u64 = from.iter().sum();
            self.housing[host] -= arrived;
            self.openings[host].seats[job] -= arrived;
        }
        self
    }
}

impl Opening {
    /// Bu işi yapabilen ve bu ay iş bulabilecek işsizler.
    fn able(&self, job: usize) -> [u64; QUALIFICATIONS] {
        can_work(&self.contacts, job)
    }
}

/// Ay sonundaki çalışanların ücretini tam olarak üçe böler.
pub(crate) fn pay(labor: &Labor, economies: &Economies, rules: Option<&AwayRules>) -> AwayReport {
    let Some(rules) = rules else {
        return AwayReport::default();
    };
    let mut report = AwayReport::default();
    for (host, economy) in economies.iter().enumerate() {
        for (job, count) in labor.away_to_index(host).into_iter().enumerate() {
            // Ücreti yetmeyenler bu aşamadan önce dönmüştür.
            report.sent += count * rules.sent(economy, job).unwrap_or(0);
            report.living += count * economy.basket;
            report.travel += count * rules.travel_cost;
        }
    }
    report
}
