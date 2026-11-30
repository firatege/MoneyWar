//! Zanaat: Temel eğitimli işsizler çırak, çıraklar usta olur.
//!
//! Çıraklar kişi kişi izlenmez; ortalama süre 3 yıldır, birkaçı erken biter.
//! Yeni çırak yalnız usta açığı varsa alınır, yoksa usta fazlası büyürdü.

use serde::{Deserialize, Serialize};

use crate::{
    input::EconomyInput,
    labor::{Job, Labor, MASTER},
    math::{BPS, take_rate},
};

/// Ortalama çıraklık süresi. Bu ve aşağıdaki sayı oyun değeridir.
const TRAINING_MONTHS: u32 = 36;
/// Zanaat işinde çalışan bir ustanın yetiştirebildiği çırak.
const APPRENTICES_PER_MASTER: u64 = 2;

/// Bir bölgenin zanaat girdileri; verilmezse zanaat kapalıdır.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftEconomy {
    /// Yalnız ustaların çalışabildiği işler; diğer işler gibi büyür.
    pub posts: u64,
    pub wage: u64,
    pub apprentice_wage: u64,
    /// Eğitim merkezinin çırak yeri. Hiç usta kalmasa da zanaat geri dönebilir.
    pub training_places: u64,
}

/// Sonraki aya taşınan kesirler.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct CraftCarry {
    finished: u32,
    started: u32,
}

#[derive(Debug)]
pub(crate) struct Training {
    pub labor: Labor,
    pub carry: CraftCarry,
    pub started: u64,
    pub finished: u64,
}

/// İşe alımdan önce çalışır: genel işler bütün Temel eğitimlileri alıp zanaatı
/// söndürmesin. Yeni ustalar en erken gelecek ay işe girer.
///
/// `candidates`, bu ay iş bulabilecek Temel eğitimlilerdir.
pub(crate) fn train(
    labor: &Labor,
    candidates: u64,
    carry: CraftCarry,
    economy: &EconomyInput,
    fill_bps: u32,
) -> Training {
    let (finished, finished_rest) =
        take_rate(labor.apprentices, 1, TRAINING_MONTHS, carry.finished);
    let staying = labor.apprentices - finished;

    let places = APPRENTICES_PER_MASTER * labor.employed_in(Job::Craft) + economy.training_places;
    // Başka bölgedeki ustalar bu bölgenin usta açığını kapatmaz.
    let local_masters = labor.masters_in_workforce() - labor.masters_away();
    let future_masters = local_masters + labor.apprentices;
    let needed = economy.posts[Job::Craft as usize].saturating_sub(future_masters);
    let free = needed.min(places.saturating_sub(staying));
    let (cap, started_rest) = take_rate(free, fill_bps, BPS, carry.started);
    let started = cap.min(candidates);

    let mut unemployed = labor.unemployed;
    unemployed[0] -= started;
    unemployed[MASTER] += finished;
    Training {
        labor: Labor {
            unemployed,
            apprentices: staying + started,
            ..labor.clone()
        },
        carry: CraftCarry {
            finished: finished_rest,
            started: started_rest,
        },
        started,
        finished,
    }
}
