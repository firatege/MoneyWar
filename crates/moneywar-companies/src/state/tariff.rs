//! Otomatik gümrük (`docs/state-plan.md` §3.2, §6): her ay mal başına gözlem, her
//! `review_months` ayda bir karar. Sıra: ithalata yenilen yerli → bir adım yukarı;
//! kıtlık → bir adım aşağı; son yenilme sinyalinden beri `hold_months` geçmediyse
//! koruma tutulur; yoksa başlangıç değerine bir adım. Sinyal erkendir: yerli
//! üretici küçülmeden, yurt dışı varışı onun fiyatının altına inip ithalat
//! bölgenin alımından pay almaya başlayınca yanar. Kura yok: her mal kendi
//! sayılarıyla karar verir, liste sırası sonucu değiştirmez.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, Kind,
    company::Local,
    math::{BPS, add},
    month::Closing,
};

use super::rules::TariffPolicy;

const N: usize = Region::COUNT;

/// Bir malın bir dönemdeki (ya da bir aydaki) gözlemi.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// Ülkede alıcıların (tesislerin girdisi ve haneler) talebi ve karşılanmayanı.
    pub demand: u64,
    pub unmet: u64,
    /// Bölge başına tesislerin aldığı, bunun yurt dışından ve başka bölgelerden
    /// gelen kısmı.
    pub bought: [u64; N],
    pub abroad: [u64; N],
    pub inland: [u64; N],
    /// Ay başında açık yerli üreticisi olan ve yurt dışı varışı onun
    /// fiyatından ucuz olan bölgeler (bit: `Region::index`).
    pub undercut: u8,
}

fn plus_each(a: [u64; N], b: [u64; N]) -> Result<[u64; N], CompanyError> {
    let mut out = [0; N];
    for (slot, (x, y)) in out.iter_mut().zip(a.into_iter().zip(b)) {
        *slot = add(x, y)?;
    }
    Ok(out)
}

impl Seen {
    fn plus(self, other: Self) -> Result<Self, CompanyError> {
        Ok(Self {
            demand: add(self.demand, other.demand)?,
            unmet: add(self.unmet, other.unmet)?,
            bought: plus_each(self.bought, other.bought)?,
            abroad: plus_each(self.abroad, other.abroad)?,
            inland: plus_each(self.inland, other.inland)?,
            undercut: self.undercut | other.undercut,
        })
    }

    /// İthalata yenilen yerlinin bölgeleri (bit).
    fn beaten(&self, p: &TariffPolicy) -> u8 {
        (0..N)
            .filter(|r| {
                let flows = (self.abroad[*r], self.inland[*r], self.bought[*r]);
                is_beaten(self.undercut & (1 << r) != 0, flows, p.import_share_bps)
            })
            .fold(0, |bits, r| bits | (1 << r))
    }

    fn is_scarce(&self, p: &TariffPolicy) -> bool {
        at_least(self.unmet, self.demand, p.scarce_bps)
    }

    fn total(values: &[u64; N]) -> u64 {
        values.iter().fold(0, |sum, v| sum.saturating_add(*v))
    }
}

/// `part ÷ whole ≥ bps` (bütün sıfırsa hayır).
fn at_least(part: u64, whole: u64, bps: u32) -> bool {
    whole > 0 && u128::from(part) * u128::from(BPS) >= u128::from(whole) * u128::from(bps)
}

/// `part ÷ whole` (bps; bütün sıfırsa 0).
fn bps_of(part: u64, whole: u64) -> u32 {
    let value = (u128::from(part) * u128::from(BPS))
        .checked_div(u128::from(whole))
        .unwrap_or(0);
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Son adım: ayı ve yönü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    pub month: u32,
    pub up: bool,
}

/// Bir malın süren dönemi ve adım geçmişi (dünyada tutulur).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Watch {
    pub window: Seen,
    pub last: Option<Step>,
    /// Aynı yöne art arda atılan adım sayısı.
    pub run: u32,
    /// "İthalata yenilen yerli" sinyalinin son yandığı inceleme ayı.
    pub signal: Option<u32>,
}

impl Watch {
    pub(crate) fn add(self, seen: Seen) -> Result<Self, CompanyError> {
        Ok(Self {
            window: self.window.plus(seen)?,
            ..self
        })
    }
}

/// Gözden geçirmenin sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// İthalata yenilen yerli: bir adım yukarı.
    Raised,
    /// Kıtlık: bir adım aşağı.
    Lowered,
    /// Sinyal yok: başlangıç değerine bir adım.
    Drifted,
    /// Sinyal yok ve oran başlangıçta.
    AtStart,
    /// Sinyal yok ama son yenilme sinyalinden beri tutma süresi dolmadı:
    /// koruma tutulur.
    Holding,
    /// Adım sınıra dayandı.
    AtBound,
    /// Yön değişimi için bekleme süresi dolmadı.
    Waiting,
    /// Aynı yöne en çok adım atıldı.
    RunLimit,
    /// Kural kapalı: sinyal yalnız sayıldı.
    DryRun,
}

impl Outcome {
    /// Olayın neden kodu; değişiklik yoksa `None`.
    pub const fn code(self) -> Option<&'static str> {
        match self {
            Self::Raised => Some("protect"),
            Self::Lowered => Some("scarce"),
            Self::Drifted => Some("drift"),
            Self::AtStart
            | Self::Holding
            | Self::AtBound
            | Self::Waiting
            | Self::RunLimit
            | Self::DryRun => None,
        }
    }
}

/// Bir malın gözden geçirilmesi: ölçülen sinyaller, oranın önceki ve yeni
/// değeri (ithalat gümrüğü, bps).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TariffReview {
    pub good: Kind,
    pub is_beaten: bool,
    pub is_scarce: bool,
    /// İthalata yenilen yerli üreticinin bölgeleri (`Region::index`).
    pub beaten_regions: Vec<usize>,
    /// Dönemde tesislerin aldığının yurt dışından gelen payı ve karşılanmayan
    /// talebin payı.
    pub import_share_bps: u32,
    pub unmet_bps: u32,
    pub before: u32,
    pub after: u32,
    pub outcome: Outcome,
}

/// Bir malın kuralı: sınırlar ve başlangıç oranı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lane {
    pub good: Kind,
    pub low: u32,
    pub high: u32,
    pub start: u32,
}

/// Dönem sonunda karar. `acts` yanlışsa (kural yok) oran değişmez, sinyaller
/// yalnız kaydedilir. Dönen: yeni oran, yeni geçmiş (dönem sıfırlanır), kayıt.
pub(crate) fn review(
    policy: &TariffPolicy,
    (lane, acts): (Lane, bool),
    (current, watch): (u32, &Watch),
    month: u32,
) -> (u32, Watch, TariffReview) {
    let w = &watch.window;
    let bits = w.beaten(policy);
    let (beaten, scarce) = (bits != 0, w.is_scarce(policy));
    let (after, outcome, last, run) = if acts {
        decide(policy, lane, (current, watch), (beaten, scarce), month)
    } else {
        (current, Outcome::DryRun, watch.last, watch.run)
    };
    let signal = if acts && beaten {
        Some(month)
    } else {
        watch.signal
    };
    let record = TariffReview {
        good: lane.good,
        is_beaten: beaten,
        is_scarce: scarce,
        beaten_regions: (0..N).filter(|i| bits & (1 << i) != 0).collect(),
        import_share_bps: bps_of(Seen::total(&w.abroad), Seen::total(&w.bought)),
        unmet_bps: bps_of(w.unmet, w.demand),
        before: current,
        after,
        outcome,
    };
    let next = Watch {
        window: Seen::default(),
        last,
        run,
        signal,
    };
    (after, next, record)
}

type Decided = (u32, Outcome, Option<Step>, u32);

fn decide(
    p: &TariffPolicy,
    lane: Lane,
    (current, watch): (u32, &Watch),
    (beaten, scarce): (bool, bool),
    month: u32,
) -> Decided {
    let hold = |outcome| (current, outcome, watch.last, watch.run);
    let (target, outcome) = if beaten {
        (
            current.saturating_add(p.step_bps).min(lane.high),
            Outcome::Raised,
        )
    } else if scarce {
        (
            current.saturating_sub(p.step_bps).max(lane.low),
            Outcome::Lowered,
        )
    } else if current == lane.start {
        return hold(Outcome::AtStart);
    } else if current > lane.start && is_held(p, watch.signal, month) {
        return hold(Outcome::Holding);
    } else if current > lane.start {
        (
            current.saturating_sub(p.step_bps).max(lane.start),
            Outcome::Drifted,
        )
    } else {
        (
            current.saturating_add(p.step_bps).min(lane.start),
            Outcome::Drifted,
        )
    };
    if target == current {
        return hold(Outcome::AtBound);
    }
    let up = target > current;
    match watch.last {
        Some(last) if last.up != up && month.saturating_sub(last.month) < p.wait_months => {
            hold(Outcome::Waiting)
        }
        Some(last) if last.up == up && watch.run >= p.max_run => hold(Outcome::RunLimit),
        Some(last) if last.up == up => (target, outcome, Some(Step { month, up }), watch.run + 1),
        _ => (target, outcome, Some(Step { month, up }), 1),
    }
}

/// Son yenilme sinyalinden beri tutma süresi dolmadı mı?
fn is_held(p: &TariffPolicy, signal: Option<u32>, month: u32) -> bool {
    signal.is_some_and(|at| month.saturating_sub(at) < p.hold_months)
}

/// Bölgenin yerli üreticisi ithalata mı yeniliyor (dönem boyunca)? Dönemin bir
/// ayında yurt dışı varışı açık üreticinin fiyatından ucuzdu (`undercut`);
/// üreticinin küçülmesi beklenmez (erken sinyal); bölgedeki alıcıların aldığının en az `share_bps`'i yurt dışından;
/// yurt dışından gelen, başka bölgelerden gelenden çok. Alıcılar daha çok yurt içi
/// rakipten alıyorsa üreticiyi rakip yeniyordur; gümrük onu korumaz
/// (`foreign-trade-plan.md` §12.4).
pub(crate) fn is_beaten(
    undercut: bool,
    (abroad, inland, bought): (u64, u64, u64),
    share_bps: u32,
) -> bool {
    undercut && abroad > inland && at_least(abroad, bought, share_bps)
}

/// Bu ay yurt dışı varışı açık yerli üreticinin fiyatından ucuz mu?
pub(crate) fn is_undercut(price: u64, landed: Option<u64>) -> bool {
    landed.is_some_and(|l| l < price)
}

/// Bir ayın gözlemi için gerekenler.
pub(crate) struct Month<'a> {
    /// Ay başındaki bölgeler (tesis açık mıydı?) ve ay sonu kayıtları.
    pub olds: &'a [&'a Local; N],
    pub closings: &'a [Closing; N],
    /// Mal başına bu ayın yurt dışı varışı (`trade::landed`); dış ticaret yoksa boş.
    pub landed: &'a [[Option<u64>; N]],
}

/// `good` malının bu ayki gözlemi.
pub(crate) fn observe(m: &Month, good: Kind) -> Result<Seen, CompanyError> {
    let mut seen = Seen::default();
    for (r, closing) in m.closings.iter().enumerate() {
        for bin in closing
            .materials
            .iter()
            .flatten()
            .filter(|b| b.good == good)
        {
            let mut one = Seen {
                demand: bin.ordered,
                unmet: bin.ordered.saturating_sub(bin.bought),
                ..Seen::default()
            };
            one.bought[r] = bin.bought;
            one.abroad[r] = bin.abroad;
            one.inland[r] = bin.imported;
            seen = seen.plus(one)?;
        }
        for market in closing.region.markets.iter().filter(|x| x.good == good) {
            seen = seen.plus(Seen {
                demand: market.demand,
                unmet: market.demand.saturating_sub(market.sold),
                ..Seen::default()
            })?;
        }
    }
    let undercut = (0..N)
        .filter(|r| is_producer_undercut(m, good, *r))
        .fold(0_u8, |bits, r| bits | (1 << r));
    Ok(Seen { undercut, ..seen })
}

/// Bölgenin ay başında açık (kapasiteli) üreticisinin ay kaydı.
fn producer<'a>(m: &Month<'a>, good: Kind, region: usize) -> Option<&'a crate::CompanyReport> {
    let local = m.olds[region];
    let at = local.position(good)?;
    let plant = local.facility(at)?;
    (plant.company.capacity > 0)
        .then(|| m.closings[region].facilities.get(at))
        .flatten()
}

fn is_producer_undercut(m: &Month, good: Kind, region: usize) -> bool {
    let Some(c) = producer(m, good, region) else {
        return false;
    };
    let landed = m.landed.get(good.index()).and_then(|l| l[region]);
    is_undercut(c.price, landed)
}
