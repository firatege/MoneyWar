//! Girişimin tahmini (`docs/firm-moves-plan.md` §4.2, karar 6): her açık tesis
//! için ay sonunun kaydından bölgesel açık, birim/ay:
//!
//! ```text
//! A = U + S + M + T − I_ulaşan − Q_görünen
//! U = talep − satış − karşılanmayan yurt dışı isteği − başka bölgeden kıtlıkla gelen
//! S = fiyat > baz iken ek_talep × (fiyat − baz) ÷ baz
//! M = kıtlık ithalatı (yurt dışından)
//! T = (talep_t − talep_{t−12}) × eğilim_bps ÷ 10.000
//! I_ulaşan = boş kapasite birimi; yalnız birim maliyet + taşıma bu bölgenin
//!            fiyatını aşmayan bölgelerinki (kendi bölgesi dahil)
//! Q_görünen = ulaşan tesislerde süren yapımlar (herkese) ve firmanın gördüğü
//!             girişimler (kendi girişimleri her zaman; rakiplerinki karaktere göre)
//! seviye = ⌈A × pay_bps ÷ 10.000 ÷ (seviye_yeri × üretim ÷ iş)⌉
//! ```
//!
//! Kapılar: fiyat ≥ baz; geri ödeme (seviye bedeli ÷ son 12 ay seviye başına
//! kâr, yukarı) + yapım ≤ sınır; nakit kuralı (`required`).

use moneywar_society::Region;

use crate::{
    CompanyReport, Kind, MonthReport, Plant, RouteKind,
    company::{Local, PROFIT_MONTHS},
    firm::Owners,
    math::BPS,
    trade::Freights,
};

use super::{Book, ForecastRules, Venture};

const N: usize = Region::COUNT;

/// Bir tesisin ay sonu sayıları (tahminin ve kapının baktığı).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Site {
    pub region: usize,
    pub at: usize,
    pub kind: Kind,
    /// Açık ve çalışıyor (iş yeri, iş, üretim var), fiyatı bazın altında değil.
    pub open: bool,
    pub capacity: u64,
    pub level_places: u64,
    pub produced: u64,
    pub jobs: u64,
    /// Bir seviyenin bu ayki bedeli ve son 12 ayın seviye başına aylık kârı.
    pub level_cost: u64,
    pub level_profit: i128,
    /// Seviye başına aylık gider (maaş, girdi, ham madde).
    pub level_spend: u64,
    pub chain: bool,
    /// Firmadan bağımsız kısım (`U + S + M − I_ulaşan − Q_yapım`) ve 12 aylık talep
    /// değişimi.
    pub fixed: i128,
    pub delta: i128,
    /// Bu tesisin pazarına ulaşan tesisler (bölge, sıra), kendisi dahil.
    pub reach: Vec<(usize, usize)>,
}

impl Site {
    /// `places` iş yerinin aylık birimi.
    pub(crate) fn units(&self, places: u64) -> i128 {
        match self.jobs {
            0 => 0,
            jobs => i128::from(places) * i128::from(self.produced) / i128::from(jobs),
        }
    }

    /// Bir seviyenin bedelinin kaç ayda döndüğü, artı yapım; kâr yoksa yok.
    pub(crate) fn payback(&self, build_months: u32) -> Option<u32> {
        let profit = u128::try_from(self.level_profit).ok().filter(|p| *p > 0)?;
        let months = u128::from(self.level_cost).div_ceil(profit);
        u32::try_from(months).ok()?.checked_add(build_months)
    }
}

/// Ayın sayıları: bölgeler, defterler, kayıt, girişim kitabı, taşıma ücretleri
/// ve sepet zinciri.
pub(crate) struct Month<'a> {
    pub locals: &'a [Local; N],
    pub owners: &'a Owners,
    pub report: &'a MonthReport,
    pub book: &'a Book,
    pub freights: &'a [Freights],
    pub chain: &'a [bool],
}

fn wide(v: u64) -> i128 {
    i128::from(v)
}

fn price_base(m: &Month<'_>, region: usize, kind: Kind) -> Option<(u64, u64)> {
    (m.report.prices.iter())
        .find(|p| p.region == region && p.good == kind)
        .map(|p| (p.price, p.base))
}

/// `U + S + M`: karşılanmayan, bastırılmış ve kıtlık ithalatı.
fn unmet(m: &Month<'_>, (region, kind): (usize, Kind), c: &CompanyReport) -> i128 {
    let r = &m.report.regions[region];
    let k = kind.index();
    let wanted = r.abroad_wanted.get(k).copied().unwrap_or(0);
    let sent = r.exported_abroad.get(k).copied().unwrap_or(0);
    let units = c
        .demand
        .saturating_sub(c.sold)
        .saturating_sub(wanted.saturating_sub(sent));
    let to = Region::ALL[region];
    let shipped: u64 = (m.report.routes.iter())
        .filter(|rt| rt.to == to && rt.good == kind && rt.kind == RouteKind::Shortage)
        .map(|rt| rt.units)
        .sum();
    let suppressed = match (
        price_base(m, region, kind),
        r.markets.iter().find(|x| x.good == kind),
    ) {
        (Some((price, base)), Some(market)) if price > base && base > 0 => {
            wide(market.extra_demand) * (wide(price) - wide(base)) / wide(base)
        }
        _ => 0,
    };
    let imports: u64 = (m.report.foreign.iter().flat_map(|f| &f.routes))
        .filter(|rt| rt.region == to && rt.good == kind)
        .filter(|rt| rt.direction == crate::Direction::Import)
        .filter(|rt| rt.kind == Some(RouteKind::Shortage))
        .map(|rt| rt.units)
        .sum();
    wide(units.saturating_sub(shipped)) + suppressed + wide(imports)
}

/// Bölgenin `kind` türünden tesisi ve kaydı.
fn plant_at<'a>(
    m: &Month<'a>,
    region: usize,
    kind: Kind,
) -> Option<(usize, &'a Plant, &'a CompanyReport)> {
    let (at, plant) = m.locals[region]
        .facilities()
        .enumerate()
        .find(|(_, p)| p.kind == kind)?;
    let report = &m.report.facilities[region].get(at)?.company;
    Some((at, plant, report))
}

/// Pazarına ulaşan tesisler: kendisi ve birim maliyeti + taşıması bu tesisin
/// fiyatını aşmayan, çalışan tesisler.
fn reach(m: &Month<'_>, (region, kind): (usize, Kind), price: u64) -> Vec<(usize, usize)> {
    (0..N)
        .filter_map(|j| {
            let (at, plant, c) = plant_at(m, j, kind)?;
            let open = plant.company.capacity > 0 && c.jobs > 0;
            let freight = if j == region {
                Some(0)
            } else {
                m.freights.get(kind.index()).and_then(|f| f[j][region])
            };
            let landed = freight.and_then(|f| c.unit_cost.checked_add(f));
            (open && landed.is_some_and(|l| l <= price)).then_some((j, at))
        })
        .collect()
}

/// Ulaşan tesislerin boş kapasite birimi ve süren yapımlarının birimi.
fn idle_and_building(m: &Month<'_>, reach: &[(usize, usize)]) -> i128 {
    reach
        .iter()
        .filter_map(|(j, at)| {
            let plant = m.locals[*j].facility(*at)?;
            let c = &m.report.facilities[*j].get(*at)?.company;
            let jobs = wide(c.jobs).max(1);
            let per = |places: u64| wide(places) * wide(c.produced) / jobs;
            let company = &plant.company;
            let idle = per(company.capacity.saturating_sub(c.jobs));
            let building = company.project.map_or(0, |p| p.places)
                + company.grant.map_or(0, |g| g.places)
                + company.public_grant.map_or(0, |g| g.places);
            Some(idle + per(building))
        })
        .sum()
}

fn site(m: &Month<'_>, region: usize, (at, plant): (usize, &Plant)) -> Option<Site> {
    let c = &m.report.facilities[region].get(at)?.company;
    let held = m.owners[region].get(at)?;
    let company = &plant.company;
    let lp = company.level_places;
    let jobs = c.jobs;
    let open_now = company.capacity > 0 && jobs > 0 && c.produced > 0 && lp > 0;
    let at_base = price_base(m, region, plant.kind).is_none_or(|(p, b)| p >= b);
    let year: i128 = company.profits.iter().map(|p| i128::from(*p)).sum();
    let months = i128::try_from(PROFIT_MONTHS).unwrap_or(12);
    let level_profit = match jobs {
        0 => 0,
        _ => year / months * wide(lp) / wide(jobs),
    };
    let spend = c.wages.saturating_add(c.inputs).saturating_add(c.purchases);
    let level_spend = spend.checked_div(u64::from(held.total())).unwrap_or(0);
    let reach = reach(m, (region, plant.kind), c.price);
    let history = m.book.demand[region].get(at);
    let delta = match history.and_then(|h| h.get(11)) {
        Some(old) => wide(c.demand) - wide(*old),
        None => 0,
    };
    Some(Site {
        region,
        at,
        kind: plant.kind,
        open: open_now && at_base,
        capacity: company.capacity,
        level_places: lp,
        produced: c.produced,
        jobs,
        level_cost: lp.saturating_mul(c.place_value),
        level_profit,
        level_spend,
        chain: m.chain.get(plant.kind.index()).copied().unwrap_or(false),
        fixed: unmet(m, (region, plant.kind), c) - idle_and_building(m, &reach),
        delta,
        reach,
    })
}

/// Bütün tesislerin sayıları, bölge ve tesis sırasıyla.
pub(crate) fn sites(m: &Month<'_>) -> Vec<Site> {
    (0..N)
        .flat_map(|region| {
            (m.locals[region].facilities().enumerate()).filter_map(move |p| site(m, region, p))
        })
        .collect()
}

/// Firmanın gördüğü girişim mi: kendisininki her zaman, rakibinki `see_months`
/// ay geçtiyse.
pub(crate) fn sees(firm: usize, f: ForecastRules, v: &Venture, month: u32) -> bool {
    v.firm == firm
        || f.see_months
            .is_some_and(|d| month.saturating_sub(v.month) >= d)
}

/// Firmanın bu tesis için açığı (birim/ay): `fixed + T − Q_görünen`.
pub(crate) fn gap(
    (site, sites): (&Site, &[Site]),
    (firm, f, month): (usize, ForecastRules, u32),
    ventures: &[Venture],
) -> i128 {
    let seen: i128 = (ventures.iter())
        .filter(|v| v.kind == site.kind && site.reach.contains(&(v.region, v.plant)))
        .filter(|v| sees(firm, f, v, month))
        .map(|v| {
            (sites.iter())
                .find(|s| (s.region, s.at) == (v.region, v.plant))
                .map_or(0, |s| s.units(v.places))
        })
        .sum();
    site.fixed + site.delta * i128::from(f.trend_bps) / i128::from(BPS) - seen
}

/// Açığın `pay_bps`'ini karşılayacak seviye (yukarı); açık yoksa 0.
pub(crate) fn levels(site: &Site, gap: i128, f: ForecastRules) -> u32 {
    let per_level = wide(site.level_places) * wide(site.produced);
    if gap <= 0 || per_level <= 0 {
        return 0;
    }
    let wanted = gap * i128::from(f.share_bps) * wide(site.jobs);
    let k = wanted.div_euclid(i128::from(BPS) * per_level)
        + i128::from(wanted.rem_euclid(i128::from(BPS) * per_level) > 0);
    u32::try_from(k).unwrap_or(u32::MAX)
}

/// Firmanın nakit kuralının sayıları (§4.4): kasa, harcanabilir (yedek
/// dışı), gelecek ayın taksitleri, son 12 ayın en büyük zarar payı ve tuttuğu
/// ile kurulmakta olan seviyelerin aylık gider payı.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Desk {
    pub alive: bool,
    pub fund: u64,
    pub spendable: u64,
    pub installments: u64,
    pub worst_loss: u64,
    pub spend_share: u64,
}

/// Nakit kuralının eşiği: `taksit + 3 × max(Z12, ⌊C × marj ÷ 10.000⌋)`; `C`,
/// `extra` aylık gider payı eklenmiş.
pub(crate) fn required(desk: &Desk, extra: u64, margin_bps: u32) -> u128 {
    let c = u128::from(desk.spend_share) + u128::from(extra);
    let thin = c * u128::from(margin_bps) / u128::from(BPS);
    u128::from(desk.installments) + 3 * thin.max(u128::from(desk.worst_loss))
}

/// Firmanın tuttuğu seviyelerin ve süren girişimlerinin aylık gider payı.
pub(crate) fn spend_share(firm: usize, (owners, sites): (&Owners, &[Site]), book: &Book) -> u64 {
    let held: u128 = (sites.iter())
        .filter_map(|s| {
            let k = owners[s.region].get(s.at)?.levels_of(firm);
            Some(u128::from(k) * u128::from(s.level_spend))
        })
        .sum();
    let building: u128 = (book.ventures.iter())
        .filter(|v| v.firm == firm)
        .filter_map(|v| {
            let s = sites
                .iter()
                .find(|s| (s.region, s.at) == (v.region, v.plant))?;
            Some(u128::from(v.levels) * u128::from(s.level_spend))
        })
        .sum();
    u64::try_from(held + building).unwrap_or(u64::MAX)
}
