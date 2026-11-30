//! Yerel işe alım: kim, hangi boş işe girer ve alımı ne sınırlar?

use crate::{
    input::EconomyInput,
    labor::{HiringLimit, JOBS, Job, Labor, QUALIFICATIONS, WORKER_CELLS, can_work},
    math::{BPS, cut_point, split, take_rate},
};

/// Kesim noktası numarası; her iş için bir artar.
const HIRES: u64 = 20;

/// Bu ay işe alınabilecek işsizler.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seekers {
    /// Ayın başındaki bütün işsizler.
    pool: [u64; QUALIFICATIONS],
    /// İçlerinden bu ay iş bulabilecekler.
    pub contacts: [u64; QUALIFICATIONS],
}

impl Seekers {
    pub(crate) fn new(
        pool: [u64; QUALIFICATIONS],
        contacts: &[(u64, u32); QUALIFICATIONS],
    ) -> Self {
        Self {
            pool,
            contacts: contacts.map(|(count, _)| count),
        }
    }

    /// Çırak olan Temel eğitimliler bu ay başka işe alınamaz.
    pub(crate) fn without_apprentices(self, started: u64) -> Self {
        let take = |counts: [u64; QUALIFICATIONS]| {
            std::array::from_fn(|q| {
                if q == 0 {
                    counts[q] - started
                } else {
                    counts[q]
                }
            })
        };
        Self {
            pool: take(self.pool),
            contacts: take(self.contacts),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Hiring {
    pub labor: Labor,
    /// İşe alınmayanlar.
    pub left: Seekers,
    /// Dolma hızının bu ay izin verdiği ama yerel halkın doldurmadığı işler.
    pub unused: [u64; JOBS],
    pub hires: [u64; JOBS],
    pub qualified_seekers: [u64; JOBS],
    pub limits: [HiringLimit; JOBS],
    pub carry: [u32; JOBS],
}

/// Önce zanaat ve uzmanlık, sonra teknik, en son genel işler dolar; böylece daha
/// eğitimli kişiler önce kendi düzeylerindeki işlere yerleşir.
pub(crate) fn hire(
    labor: &Labor,
    seekers: Seekers,
    carry: [u32; JOBS],
    economy: &EconomyInput,
    fill_bps: u32,
    month: u32,
) -> Hiring {
    let mut result = Hiring {
        labor: labor.clone(),
        left: seekers,
        unused: [0; JOBS],
        hires: [0; JOBS],
        qualified_seekers: [0; JOBS],
        limits: [HiringLimit::Full; JOBS],
        carry,
    };
    for job in (0..JOBS).rev() {
        let contacts = can_work(&result.left.contacts, job);
        let available: u64 = contacts.iter().sum();
        let qualified: u64 = can_work(&result.left.pool, job).iter().sum();
        let vacancies = economy.posts[job] - result.labor.employed_in(Job::ALL[job]);
        let (cap, rest) = take_rate(vacancies, fill_bps, BPS, carry[job]);
        let count = cap.min(available);

        let parts = split(count, &contacts, cut_point(month, HIRES + job as u64));
        for (cell, (education, cell_job)) in WORKER_CELLS.into_iter().enumerate() {
            if cell_job == job {
                result.labor.workers[cell] += parts[education];
                result.labor.unemployed[education] -= parts[education];
                result.left.contacts[education] -= parts[education];
                result.left.pool[education] -= parts[education];
            }
        }
        result.hires[job] = count;
        result.unused[job] = cap - count;
        result.qualified_seekers[job] = qualified;
        result.limits[job] = limit(vacancies, qualified, cap, available);
        result.carry[job] = rest;
    }
    result
}

fn limit(vacancies: u64, qualified: u64, cap: u64, available: u64) -> HiringLimit {
    if vacancies == cap.min(available) {
        HiringLimit::Full
    } else if qualified == 0 {
        HiringLimit::NoQualifiedSeekers
    } else if available < cap {
        HiringLimit::SearchSpeed
    } else {
        HiringLimit::FillSpeed
    }
}
