//! Pazar fiyatı (Victoria 3 biçimi), yumuşatılmış. Kural koddan önce
//! `docs/company-rivals-plan.md` ("Pazar fiyatı kuralı (uygulandı)") dosyasına
//! yazıldı.
//!
//! Üretici fiyat alıcıdır: etiketini kendi koymaz. Her bölge × mal bir pazardır;
//! bölgedeki üreticinin fiyatı o pazarın fiyatıdır (başka bölgeye ve yurt dışına
//! da bu fiyatla satar, eskisi gibi).
//!
//! - **Baz:** bölgeye bu ay gelen malın normal fiyatı, miktar ağırlıklı:
//!   yerel üreticinin sattığı × kendi bazı (birim maliyet × (1 + normal kâr
//!   payı)), başka bölgeden gelen × (gönderenin bazı + taşıma), yurt dışından
//!   gelen × varış (pazar fiyatı + dış ve iç taşıma + gümrük). Victoria 3'te malın
//!   tek, sabit bir bazı vardır; burada baz "bu bölgeyi normalde doyurmanın
//!   bedeli"dir. Hiç mal gelmediyse açık üreticinin kendi bazıdır.
//! - **Arz:** bölgede o ay satışa sunulan: yerel üreticinin ay başı stoğu − kendi
//!   yedeği (beklenen talebin `spare_stock_bps`'i) + başka bölgelerden ve yurt
//!   dışından gelen. **Talep:** alıcıların istediği, karşılansın karşılanmasın:
//!   hanelerin paranın yettiği ihtiyacı ya da tesislerin bütün siparişi (ucuz dış
//!   alım dahil), başka bölgelerin ve yurt dışının bu üreticiden aldığı/istediği,
//!   devletin isteği.
//! - **Hedef:** baz × (1 + 0,75 × clamp((talep − arz) ÷ min(talep, arz), −1, 1));
//!   0,75'ler `market_low_bps` / `market_high_bps` bandından gelir.
//! - **Yumuşatma:** fiyat hedefe her ay farkın `price_follow_bps`'i kadar
//!   yaklaşır, sonra o ayın bandına (baz × alt/üst) kırpılır.
//!
//! Kapalı tesisin pazarında yerel satıcı yoktur: yalnız dışarıdan gelen mal
//! varsa fiyat aynı kuralla onu izler. Hiç gelmiyorsa ve alıcısı varsa baz,
//! kapalı tesisin bugünkü maliyetiyle normal fiyatıdır; arz sıfır olduğu için
//! fiyat yumuşatmayla bandın üst ucuna yürür (Victoria 3: alıcı var, satıcı yok
//! → %175). Alıcısı da yoksa (ya da tür bölgede yoksa) fiyat donar. Yapımdaki
//! tesisin fiyatı kuruluş fiyatında kalır.

use moneywar_society::Region;
use serde::{Deserialize, Serialize};

use crate::{
    Company, CompanyError, CompanyReport, CompanyRules, Kind, RegionReport,
    company::{Local, normal_price},
    math::{BPS, add, approach, mul, share},
    month::Closing,
    trade::{Direction, ForeignRoute, RegionDeal, Route},
    world::try_regions,
};

const N: usize = Region::COUNT;
/// Bandın en geniş hâli: baz × 4.
const MAX_HIGH_BPS: u32 = 4 * BPS;

/// Pazar fiyatı kuralı; yoksa fiyat maliyet-artı kuralıyla (`market::next_price`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketPriceRules {
    /// Fiyat hedefe her ay farkın bu kadarı yaklaşır.
    pub price_follow_bps: u32,
    /// Fiyatın bandı, baza göre: arz talebi çok aşınca alt, talep arzı çok
    /// aşınca üst uca gider (Victoria 3: %25 ve %175).
    pub market_low_bps: u32,
    pub market_high_bps: u32,
}

/// Ücret tepkisi; yoksa bugünkü ücret kuralı (`pay::review`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WageResponseRules {
    /// Doluluk bunun altında `pay_rise_months` ay kalırsa (kârlı, kasalı ve
    /// fiyatı yeni maliyeti karşılayan) tesis primini artırır.
    pub raise_fill_bps: u32,
    /// Artış ve indirimin adımı (prim, bps).
    pub step_bps: u32,
}

impl MarketPriceRules {
    pub(crate) fn validate(&self) -> Result<(), CompanyError> {
        let is_valid = (1..=BPS).contains(&self.price_follow_bps)
            && (1..BPS).contains(&self.market_low_bps)
            && (BPS + 1..=MAX_HIGH_BPS).contains(&self.market_high_bps);
        if is_valid {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "pazar fiyatı: yaklaşma %0–100, alt uç %100'ün altında, üst uç %100–400 olmalı",
            ))
        }
    }

    /// Bazın bandı: `(alt, üst)`.
    fn band(self, base: u64) -> Result<(u64, u64), CompanyError> {
        Ok((
            share(base, self.market_low_bps)?.max(1),
            share(base, self.market_high_bps)?.max(1),
        ))
    }

    /// Hedef fiyat: talep arzı aşınca üst uca, arz talebi aşınca alt uca doğru.
    pub(crate) fn target(self, base: u64, demand: u64, supply: u64) -> Result<u64, CompanyError> {
        let full = i128::from(BPS);
        let least = demand.min(supply);
        let gap = i128::from(demand) - i128::from(supply);
        let x = match least {
            0 => gap.signum() * full,
            least => (gap * full / i128::from(least)).clamp(-full, full),
        };
        let (low, high) = self.band(base)?;
        let wide = i128::from(base);
        let reach = if x >= 0 {
            i128::from(high) - wide
        } else {
            wide - i128::from(low)
        };
        let price = wide + reach * x / full;
        u64::try_from(price.max(1)).map_err(|_| CompanyError::Overflow)
    }

    /// Gelecek ayın fiyatı: hedefe yaklaşır, bandın içinde kalır.
    pub(crate) fn next(self, price: u64, base: u64, target: u64) -> Result<u64, CompanyError> {
        let (low, high) = self.band(base)?;
        Ok(approach(price, target, self.price_follow_bps)?.clamp(low, high))
    }
}

impl WageResponseRules {
    pub(crate) fn validate(self) -> Result<(), CompanyError> {
        if (1..=BPS).contains(&self.raise_fill_bps) && (1..=BPS).contains(&self.step_bps) {
            Ok(())
        } else {
            Err(CompanyError::InvalidRules(
                "ücret tepkisi: eşik ve adım 0'dan büyük, en çok %100 olmalı",
            ))
        }
    }
}

/// Bir bölge × malın bu ayki pazarı. Para kuruştur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PriceReport {
    /// Bölgenin sırası (`Region::index`) ve mal (onu üreten türün numarası).
    pub region: usize,
    pub good: Kind,
    /// Kapalı tesisin pazarı mı (yerel satıcı yok)?
    pub closed: bool,
    pub base: u64,
    pub supply: u64,
    pub demand: u64,
    pub target: u64,
    /// Bu ay geçerli fiyat ve gelecek ayın fiyatı (pazar fiyatı).
    pub price: u64,
    pub next_price: u64,
}

/// Bir pazarın girdileri: yerelin bölgeye kalan satışı, dışarıdan gelen
/// (birim ve normal bedeli), arz ve talep.
#[derive(Debug, Clone, Copy, Default)]
struct Flows {
    local: u64,
    imported: u64,
    imported_value: u128,
    supply: u64,
    demand: u64,
}

/// Ayın ticareti: bölge başına mal başına alımlar, yurt içi ve dış gönderiler.
pub(crate) type Trade<'a> = (
    &'a [Vec<(Kind, RegionDeal)>; N],
    &'a [Route],
    &'a [ForeignRoute],
);

/// Ay sonu bölgeleri ve pazar satırları.
pub(crate) type Priced = ([Local; N], [Closing; N], Vec<PriceReport>);

/// Ay sonu fiyatları: her bölge × malın pazarı. `locals` ve `closings` ay sonu
/// bölgeleridir (fiyatlar ve kayıtların `next_price`'ı değişir); `opening`,
/// bölge başına tesis sırasıyla ay başı stok ve beklenen talep.
pub(crate) fn settle(
    (locals, closings): ([Local; N], [Closing; N]),
    opening: &[Vec<(u64, u64)>; N],
    trade: Trade<'_>,
    rules: &CompanyRules,
) -> Result<Priced, CompanyError> {
    let Some(market) = rules.market_price else {
        return Ok((locals, closings, Vec::new()));
    };
    let bases = try_regions(|r| {
        (closings[r.index()].facilities.iter())
            .map(|report| own_base(report, rules))
            .collect::<Result<Vec<_>, _>>()
    })?;
    let mut rows = Vec::new();
    let mut next = Vec::with_capacity(N);
    for (i, (local, closing)) in locals.into_iter().zip(closings).enumerate() {
        let mut plants = Vec::new();
        let mut reports = Vec::new();
        let pairs = local.facilities().zip(&closing.facilities).zip(&opening[i]);
        for (k, ((plant, report), start)) in pairs.enumerate() {
            let at = (i, plant.kind);
            let flows = flows(at, (report, *start, rules), &closing.region, trade)?;
            let flows = with_imports(flows, at, (&bases, trade.1))?;
            let own = bases[i].get(k).copied().unwrap_or(0);
            let row = price_row(at, (&plant.company, own, flows), market)?;
            let (mut plant, mut report) = (plant.clone(), report.clone());
            if let Some(row) = row {
                plant.company.price = row.next_price;
                report.next_price = row.next_price;
                rows.push(row);
            }
            plants.push(plant);
            reports.push(report);
        }
        if plants.len() != closing.facilities.len() || plants.len() != opening[i].len() {
            return Err(CompanyError::Inconsistent("pazar: tesis sayısı farklı"));
        }
        let local = local.with_facilities(plants)?;
        next.push((
            local,
            Closing {
                facilities: reports,
                ..closing
            },
        ));
    }
    let (locals, closings): (Vec<_>, Vec<_>) = next.into_iter().unzip();
    let wrong = || CompanyError::Inconsistent("pazar: bölge sayısı");
    Ok((
        locals.try_into().map_err(|_| wrong())?,
        closings.try_into().map_err(|_| wrong())?,
        rows,
    ))
}

/// Açık üreticinin bazı: ayın birim maliyeti × (1 + normal kâr payı); maliyeti
/// olmayan (kapalı) tesiste 0.
fn own_base(report: &CompanyReport, rules: &CompanyRules) -> Result<u64, CompanyError> {
    match report.unit_cost {
        0 => Ok(0),
        cost => normal_price(cost, rules),
    }
}

/// Yerel arz ve talep, yerelin bölgeye kalan satışı ve yurt dışından gelen.
/// `start`, tesisin ay başı stoğu ve beklenen talebi.
fn flows(
    (i, kind): (usize, Kind),
    (report, (stock, expected), rules): (&CompanyReport, (u64, u64), &CompanyRules),
    region: &RegionReport,
    (deals, _, foreign): Trade<'_>,
) -> Result<Flows, CompanyError> {
    let offered = stock.saturating_sub(share(expected, rules.spare_stock_bps)?);
    let g = kind.index();
    let away = add(
        region.exported.get(g).copied().unwrap_or(0),
        region.exported_abroad.get(g).copied().unwrap_or(0),
    )?;
    let mut bought =
        (deals[i].iter().filter(|(good, _)| *good == kind)).flat_map(|(_, deal)| deal.deals.iter());
    let cheap = bought.try_fold(0, |sum, d| add(sum, add(d.cheap, d.abroad_cheap)?))?;
    let mut flows = Flows {
        local: report.sold.saturating_sub(away),
        supply: offered,
        demand: add(report.demand, cheap)?,
        ..Flows::default()
    };
    let landed = (foreign.iter())
        .filter(|r| r.direction == Direction::Import && r.good == kind && r.region.index() == i);
    for r in landed {
        let unit = add(
            add(add(r.price, r.sea_freight)?, r.inland_freight)?,
            r.tariff,
        )?;
        flows.imported = add(flows.imported, r.units)?;
        flows.imported_value += u128::from(r.units) * u128::from(unit);
    }
    Ok(flows)
}

/// Başka bölgelerden gelen mal: gönderenin bazı (yoksa fiyatı) + taşıma; arz
/// bütün gelenleri içerir.
fn with_imports(
    flows: Flows,
    (i, kind): (usize, Kind),
    (bases, routes): (&[Vec<u64>; N], &[Route]),
) -> Result<Flows, CompanyError> {
    let mut flows = flows;
    for r in (routes.iter()).filter(|r| r.good == kind && r.to.index() == i) {
        let from = bases[r.from.index()]
            .get(kind.index())
            .copied()
            .unwrap_or(0);
        let base = if from == 0 { r.price } else { from };
        flows.imported = add(flows.imported, r.units)?;
        flows.imported_value += u128::from(r.units) * u128::from(add(base, r.freight)?);
    }
    flows.supply = add(flows.supply, flows.imported)?;
    Ok(flows)
}

/// Bir pazarın satırı; fiyatı değişmeyen (yapımdaki ya da malı hiç gelmeyen
/// kapalı) tesiste `None`.
fn price_row(
    (i, kind): (usize, Kind),
    (company, own, flows): (&Company, u64, Flows),
    market: MarketPriceRules,
) -> Result<Option<PriceReport>, CompanyError> {
    let is_open = company.capacity > 0;
    if !is_open && company.project.is_some() {
        return Ok(None);
    }
    // Kapalı tesisin pazarında yerel satıcı yoktur: arz yalnız gelenlerdir.
    // Hiç mal gelmiyorsa baz, kapalı tesisin bugünkü maliyetiyle normal
    // fiyatıdır (alıcısı varsa; `month::closed_cost`): talep arzı aşar, fiyat
    // üst uca yürür (Victoria 3: alıcı var, satıcı yok).
    let (local, supply) = if is_open {
        (flows.local, flows.supply)
    } else {
        (0, flows.imported)
    };
    let units = add(local, flows.imported)?;
    let value = u128::from(mul(local, own)?) + flows.imported_value;
    let base = match units {
        0 => own,
        units => {
            u64::try_from(value.div_ceil(u128::from(units))).map_err(|_| CompanyError::Overflow)?
        }
    };
    if base == 0 {
        return Ok(None);
    }
    let target = market.target(base, flows.demand, supply)?;
    Ok(Some(PriceReport {
        region: i,
        good: kind,
        closed: !is_open,
        base,
        supply,
        demand: flows.demand,
        target,
        price: company.price,
        next_price: market.next(company.price, base, target)?,
    }))
}

#[cfg(test)]
mod tests;
