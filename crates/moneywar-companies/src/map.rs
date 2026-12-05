//! Bölge haritasının verisi (`/sirketler/harita.html`, `docs/map-plan.md`).
//!
//! Yalnız simülasyonun gerçekten ürettiği sayılar: toplum (`State`), ayın
//! kayıtları (`MonthReport`) ve ay sonu sahiplik defterleri (`Holdings`). Para
//! kuruş, oranlar baz puandır. Sayfa 12 ayda bir anlık görüntü ve son ayı taşır.

mod page;
#[cfg(test)]
mod tests;

use std::{cmp::Reverse, collections::BTreeMap};

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, Direction, ForeignReport, History, Kind, MonthReport, Names, World,
    math::{add, sum},
    rules::REGION_KEYS,
};

pub use page::render_map_page;

/// Anlık görüntülerin aralığı (ay).
pub const SNAPSHOT_MONTHS: usize = 12;
/// Ticaret listelerinde gösterilen en çok satır.
const TOP: usize = 5;

/// Sayfaya gömülen bütün veri.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MapData {
    pub scenario: String,
    /// Anlık görüntülerin ayları; `snapshots` ile aynı sırada.
    pub months: Vec<usize>,
    pub regions: Vec<RegionInfo>,
    pub firms: Vec<String>,
    /// Tür numarasıyla tesis ve mal adları.
    pub kinds: Vec<KindName>,
    /// Dış pazarların adları, veri sırasıyla.
    pub partners: Vec<String>,
    /// Tesis dizisinin alan adları.
    pub facility_fields: [&'static str; 7],
    pub snapshots: Vec<[RegionSummary; Region::COUNT]>,
}

/// Bölgenin kimliği (SVG `data-region` ve `country.json` anahtarı), adı ve
/// numarası (kayıt görüntüleyicisinin `region` süzgeci).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegionInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub number: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KindName {
    pub facility: String,
    pub good: String,
}

/// Bir bölgenin bir ayı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegionSummary {
    pub population: u64,
    pub unemployment_bps: u64,
    /// Refah 0–100, baz puanla (10.000 = 100).
    pub wellbeing_bps: u32,
    pub average_wage: u64,
    pub basket: u64,
    /// Gıda tesisinin ay sonu stoğu, ayın satışı ve stoğun kaç aylık satışa
    /// yettiği (onda bir ay; satış yoksa `None`).
    pub food_stock: u64,
    pub food_sold: u64,
    pub food_cover_tenths: Option<u64>,
    /// Hanelerin bu ay aldığı, bütün mallarda birim: temel sepet ve gelirle
    /// esneyen ek tüketim (`extra`), ek tüketime ödenen. Kişi başı tüketim
    /// `(bought + extra_bought) / population`.
    pub bought: u64,
    pub extra_bought: u64,
    pub extra_spent: u64,
    /// Eğitim talebi (§6.12): lise ve yükseköğretim açığı (o düzeyi isteyen boş
    /// işler − o düzeyde işsizler, 12 aylık ortalama) ve açılmış okulların payı
    /// (bps). Kural yoksa yazılmaz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub education: Option<[(i64, u32); 2]>,
    /// Açık tesislerin seviye toplamı.
    pub levels: u64,
    pub facilities: Vec<FacilitySummary>,
    /// Seviye sahipleri, en büyükten; `firm: None` bağımsızlardır.
    pub owners: Vec<OwnerSummary>,
    /// Başka bölgelere satılan, yurt dışına satılan ve yurt dışından alınan:
    /// en büyük `TOP` kalem ve bütün birimlerin toplamı.
    pub exported: Vec<Flow>,
    pub exported_total: u64,
    pub abroad: Vec<Flow>,
    pub abroad_total: u64,
    pub imported: Vec<Flow>,
    pub imported_total: u64,
}

/// Bir açık tesisin bir ayı. JSON'da yer kazanmak için dizi olarak yazılır,
/// alan sırası [`FACILITY_FIELDS`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(into = "FacilityRow")]
pub struct FacilitySummary {
    pub kind: Kind,
    pub levels: u32,
    pub staff: u64,
    pub jobs: u64,
    pub price: u64,
    pub profit: i64,
    /// Pazar fiyatı kuralında pazarın bazı (yoksa 0).
    pub base: u64,
}

/// Tesis dizisinin alanları (sayfadaki `facility_fields`).
pub const FACILITY_FIELDS: [&str; 7] =
    ["kind", "levels", "staff", "jobs", "price", "profit", "base"];

type FacilityRow = (Kind, u32, u64, u64, u64, i64, u64);

impl From<FacilitySummary> for FacilityRow {
    fn from(f: FacilitySummary) -> Self {
        (f.kind, f.levels, f.staff, f.jobs, f.price, f.profit, f.base)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OwnerSummary {
    pub firm: Option<usize>,
    pub levels: u64,
    /// Sahip devlettir (kamu seviyeleri; `firm` yoktur).
    #[serde(skip_serializing_if = "crate::company::is_false")]
    pub public: bool,
}

/// Bir malın bir aylık gönderisi; `partner` yalnız dış ticarette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Flow {
    pub good: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner: Option<usize>,
    pub units: u64,
}

/// Anlık görüntü ayları: 12, 24, …, ve her zaman son ay. Ay `m`, `m`. ayın
/// kaydı ve ay sonu dünyasıdır (`reports[m - 1]`, `worlds[m]`).
pub fn snapshot_months(played: usize) -> Vec<usize> {
    let mut months: Vec<usize> = (SNAPSHOT_MONTHS..=played)
        .step_by(SNAPSHOT_MONTHS)
        .collect();
    if played > 0 && months.last() != Some(&played) {
        months.push(played);
    }
    months
}

/// Bütün sayfanın verisi.
pub fn map_data(history: &History, names: &Names, scenario: &str) -> Result<MapData, CompanyError> {
    let months = snapshot_months(history.reports().len());
    let snapshots = (months.iter())
        .map(|month| summaries(history, *month))
        .collect::<Result<Vec<_>, _>>()?;
    let goods = (history.reports().first()).map_or(0, |r| r.regions[0].exported.len());
    let kinds = goods.max(kind_count(history));
    let partners = (history.reports().iter())
        .filter_map(|r| r.foreign.as_ref())
        .flat_map(|f| f.quotes.iter().map(|q| q.partner))
        .max()
        .map_or(0, |last| last + 1);
    Ok(MapData {
        scenario: scenario.to_owned(),
        months,
        regions: (Region::ALL.iter())
            .map(|r| RegionInfo {
                id: REGION_KEYS[r.index()],
                name: r.name(),
                number: r.index(),
            })
            .collect(),
        firms: (1..=history.first().firms().len())
            .map(|n| format!("Firma {n}"))
            .collect(),
        kinds: (0..kinds)
            .map(|at| {
                let kind = Kind::new(at)?;
                Ok(KindName {
                    facility: names.facility(kind).to_owned(),
                    good: names.good(kind).to_owned(),
                })
            })
            .collect::<Result<_, CompanyError>>()?,
        partners: (0..partners).map(|p| names.market(p).to_owned()).collect(),
        facility_fields: FACILITY_FIELDS,
        snapshots,
    })
}

/// Oyunda görülen en büyük tür numarası + 1 (bütün bölgeler, bütün aylar).
fn kind_count(history: &History) -> usize {
    (history.worlds().iter())
        .flat_map(|w| Region::ALL.map(|r| w.facilities(r).iter().map(|p| p.kind.index()).max()))
        .flatten()
        .max()
        .map_or(0, |last| last + 1)
}

/// `month`. ayın bölge özetleri (1 ≤ `month` ≤ oynanan ay).
pub fn summaries(
    history: &History,
    month: usize,
) -> Result<[RegionSummary; Region::COUNT], CompanyError> {
    let report = (month.checked_sub(1))
        .and_then(|at| history.reports().get(at))
        .ok_or(CompanyError::Inconsistent("haritanın ayı oynanmadı"))?;
    let world = (history.worlds().get(month))
        .ok_or(CompanyError::Inconsistent("haritanın ayının dünyası yok"))?;
    let all: Vec<RegionSummary> = (Region::ALL.iter())
        .map(|region| summary(world, report, *region))
        .collect::<Result<_, _>>()?;
    all.try_into()
        .map_err(|_| CompanyError::Inconsistent("bölge sayısı"))
}

fn summary(
    world: &World,
    report: &MonthReport,
    region: Region,
) -> Result<RegionSummary, CompanyError> {
    let society = world.society();
    let local = &report.regions[region.index()];
    let facilities = facilities(world, report, region)?;
    let (food_stock, food_sold) = food(world, report, region);
    let foreign = report.foreign.as_ref();
    let exported: Flows = (local.exported.iter().enumerate())
        .map(|(good, units)| ((good, None), *units))
        .collect();
    let imported = foreign_flows(foreign, region, Direction::Import)?;
    let abroad = (local.exported_abroad.iter()).try_fold(0, |total, units| add(total, *units))?;
    Ok(RegionSummary {
        population: society.region(region).total(),
        unemployment_bps: society.labor(region).unemployment_bps(),
        wellbeing_bps: society.wellbeing(region),
        average_wage: local.average_wage,
        basket: local.basket,
        food_stock,
        food_sold,
        food_cover_tenths: food_stock
            .checked_mul(10)
            .and_then(|s| s.checked_div(food_sold)),
        bought: (local.markets.iter()).try_fold(0, |t, m| add(t, m.sold))?,
        extra_bought: (local.markets.iter()).try_fold(0, |t, m| add(t, m.extra_sold))?,
        extra_spent: (local.markets.iter()).try_fold(0, |t, m| add(t, m.extra_paid))?,
        education: (report.state.education.as_ref())
            .map(|e| e.regions[region.index()].map(|l| (l.gap, l.shift_bps))),
        levels: (facilities.iter()).try_fold(0, |t, f| add(t, u64::from(f.levels)))?,
        facilities,
        owners: owners(world, region)?,
        exported_total: sum(&local.exported)?,
        exported: top(exported),
        abroad_total: abroad,
        abroad: top(foreign_flows(foreign, region, Direction::Export)?),
        imported_total: (imported.values()).try_fold(0, |total, units| add(total, *units))?,
        imported: top(imported),
    })
}

/// Açık tesisler (seviyesi olanlar), tür sırasıyla; kadro, fiyat ve kâr ayın
/// kaydından.
fn facilities(
    world: &World,
    report: &MonthReport,
    region: Region,
) -> Result<Vec<FacilitySummary>, CompanyError> {
    let month = &report.facilities[region.index()];
    (world.facilities(region).iter())
        .zip(world.ledgers(region))
        .filter(|(_, held)| held.total() > 0)
        .map(|(plant, held)| {
            let company = &(month.iter().find(|f| f.kind == plant.kind))
                .ok_or(CompanyError::Inconsistent("açık tesisin ay kaydı yok"))?
                .company;
            Ok(FacilitySummary {
                kind: plant.kind,
                levels: held.total(),
                staff: company.staff,
                jobs: company.jobs,
                price: company.price,
                profit: company.profit,
                base: (report.prices.iter())
                    .find(|p| p.region == region.index() && p.good == plant.kind)
                    .map_or(0, |p| p.base),
            })
        })
        .collect()
}

/// Gıda tesisinin ay sonu stoğu ve ayın satışı; tesis yoksa sıfır.
fn food(world: &World, report: &MonthReport, region: Region) -> (u64, u64) {
    let stock = world
        .facility(region, Kind::FOOD)
        .map_or(0, |plant| plant.company.stock);
    let sold = (report.facilities[region.index()].iter())
        .find(|f| f.kind == Kind::FOOD)
        .map_or(0, |f| f.company.sold);
    (stock, sold)
}

/// Bölgedeki bütün tesislerin seviyeleri, sahibe göre toplanmış.
fn owners(world: &World, region: Region) -> Result<Vec<OwnerSummary>, CompanyError> {
    let mut levels = BTreeMap::<(Option<usize>, bool), u64>::new();
    for held in world.ledgers(region) {
        let each = (held.holders().map(|(firm, n)| ((Some(firm), false), n)))
            .chain([((None, false), held.independent_levels())])
            .chain([((None, true), held.public_levels())]);
        for (owner, n) in each {
            let entry = levels.entry(owner).or_default();
            *entry = add(*entry, u64::from(n))?;
        }
    }
    let mut owners: Vec<OwnerSummary> = (levels.into_iter())
        .filter(|(_, n)| *n > 0)
        .map(|((firm, public), levels)| OwnerSummary {
            firm,
            levels,
            public,
        })
        .collect();
    owners.sort_by_key(|o| (Reverse(o.levels), o.firm.map_or(usize::MAX, |f| f)));
    Ok(owners)
}

type Flows = BTreeMap<(usize, Option<usize>), u64>;

/// Bölgenin bir yöndeki dış ticareti, mal × pazar başına birim.
fn foreign_flows(
    foreign: Option<&ForeignReport>,
    region: Region,
    direction: Direction,
) -> Result<Flows, CompanyError> {
    let routes = (foreign.into_iter())
        .flat_map(|f| &f.routes)
        .filter(|r| r.region == region && r.direction == direction);
    let mut flows = Flows::new();
    for route in routes {
        let entry = flows
            .entry((route.good.index(), Some(route.partner)))
            .or_default();
        *entry = add(*entry, route.units)?;
    }
    Ok(flows)
}

/// Sıfır olmayan en büyük `TOP` kalem; eşitlikte mal ve pazar sırası.
fn top(flows: Flows) -> Vec<Flow> {
    let mut all: Vec<Flow> = (flows.into_iter())
        .filter(|(_, units)| *units > 0)
        .map(|((good, partner), units)| Flow {
            good,
            partner,
            units,
        })
        .collect();
    all.sort_by_key(|f| (Reverse(f.units), f.good, f.partner));
    all.truncate(TOP);
    all
}
