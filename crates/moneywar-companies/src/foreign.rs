//! Dış ticaret: beş dış pazar (veriden), kapılar, gümrük ve devletin dış ticaret
//! ofisi. Pazar, motorun gördüğü tek şeyi üretir: bir ayın **teklifi** (`Quote`):
//! "bu malı şu kapılardan şu fiyata, en çok şu kadar satarım / alırım". Ticaretin
//! kendisi bölgeler arası ticaretin içinde çözülür (`trade::settle`).
//!
//! - Fiyat malın yurt içi **dayanağına** göredir (`price_bps`); dayanak, malın
//!   türü her bölgede normal verimle kurulsaydı bölgelerin en ucuz başlangıç
//!   fiyatıdır (`world::foreign_refs`).
//! - Aylık fiyat = dayanak × pay × hareket × kapı bölgesinin sepet endeksi.
//! - Derinlik, malın ülkedeki başlangıç kullanımının payıdır.
//!
//! Tasarım: `docs/foreign-trade-plan.md`.

use moneywar_society::Region;

pub use rules::{
    Cycle, ForeignRules, MarketRules, MoveRules, OfficeRules, QuoteRules, Shock, Tariff,
    TariffRules,
};

use crate::{
    CompanyError, CompanyRules, GoodTrade, Kind,
    math::{BPS, add, mul, ratio, share},
    rules::REGION_KEYS,
    trace::fnv1a,
};

pub(crate) mod rules;

const N: usize = Region::COUNT;
/// Fiyat hareketinin kırpıldığı aralık (bps).
const LOWEST_MOVE: i64 = 100;
const HIGHEST_MOVE: i64 = 100_000;
const MAX_MARKETS: usize = 16;
const MAX_STEPS: u32 = 20;

/// Bir teklifin yönü: pazar bize satar (ithalat) ya da bizden alır (ihracat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Sells,
    Buys,
}

/// Teklifin bir kapısı: kapıdaki pazar fiyatı (kapının sepet endeksiyle) ve
/// pazardan kapıya birim taşıma (adım × malın bir adım ücreti).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Gate {
    pub region: usize,
    pub price: u64,
    pub sea: u64,
}

/// Bir pazarın bir aydaki, bir maldaki teklifi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Quote {
    /// Pazarın numarası (veri listesindeki yeri; yalnız kayıt için).
    pub partner: usize,
    /// Pazarın kimliğinden karma: kuralarda liste sırası yerine bu kullanılır.
    pub key: u64,
    pub side: Side,
    /// Bu ay en çok satılan ya da alınan birim; bütün bölgelere ortak.
    pub depth: u64,
    pub gates: Vec<Gate>,
}

/// Bir malın bu ayki dış ticareti: teklifler, gümrük ve ofisin kuralları.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Offer<'a> {
    pub quotes: &'a [Quote],
    pub tariff: Tariff,
    pub office: OfficeRules,
    /// Eşit kapılar arasındaki kuranın tohumu ve ay.
    pub draw: (u64, u32),
    /// İhracat primi (kural yoksa ya da mal ihraç edilmiyorsa yok).
    pub premium: Option<crate::trade::Premium>,
}

/// Doğrulanmış ve liste sırasına çevrilmiş dış ticaret.
#[derive(Debug, Clone)]
pub(crate) struct Foreign {
    pub office: OfficeRules,
    /// Tür numarasıyla.
    tariffs: Vec<Tariff>,
    markets: Vec<Market>,
    /// Malların dayanağı ve ülkedeki başlangıç kullanımı, tür numarasıyla.
    refs: Vec<Option<u64>>,
    usage: Vec<u64>,
    /// Malın bir adım taşıma ücreti, tür numarasıyla (yerel malda yok).
    freights: Vec<Option<u64>>,
    pub seed: u64,
    /// Tohumlu fiyat şokları (`luck.foreign`); yoksa yok.
    luck: Option<crate::ShockRules>,
}

#[derive(Debug, Clone)]
struct Market {
    id: String,
    steps: [Option<u64>; N],
    /// Tür numarasıyla.
    sells: Vec<Option<QuoteRules>>,
    buys: Vec<Option<QuoteRules>>,
    moves: MoveRules,
}

/// `goods[].id` → malı üreten türün numarası.
fn kind_of(rules: &CompanyRules, id: &str) -> Option<Kind> {
    let at = rules.facilities.iter().position(|f| f.output == id)?;
    Kind::new(at).ok()
}

fn region_of(key: &str) -> Option<usize> {
    REGION_KEYS.iter().position(|k| *k == key)
}

fn bad<T>(reason: &'static str) -> Result<T, CompanyError> {
    Err(CompanyError::InvalidRules(reason))
}

/// Pazarların aldığı mallar (ihraç edilebilenler), tür numarasıyla; kural
/// yoksa hepsi `false`.
pub(crate) fn bought_abroad(rules: &CompanyRules) -> Vec<bool> {
    let mut bought = vec![false; rules.facilities.len()];
    for market in rules.foreign.iter().flat_map(|f| &f.markets) {
        for kind in market.buys.keys().filter_map(|id| kind_of(rules, id)) {
            if let Some(slot) = bought.get_mut(kind.index()) {
                *slot = true;
            }
        }
    }
    bought
}

/// Pazarların sattığı mallar (ülkede kaynağı hiç olmayan malın tesisi buna
/// bakar), tür numarasıyla; kural yoksa hepsi `false`.
pub(crate) fn sold_abroad(rules: &CompanyRules) -> Vec<bool> {
    let mut sold = vec![false; rules.facilities.len()];
    for market in rules.foreign.iter().flat_map(|f| &f.markets) {
        for kind in market.sells.keys().filter_map(|id| kind_of(rules, id)) {
            if let Some(slot) = sold.get_mut(kind.index()) {
                *slot = true;
            }
        }
    }
    sold
}

/// §5.2 doğrulamaları; kural yoksa geçer.
pub(crate) fn validate(rules: &CompanyRules) -> Result<(), CompanyError> {
    let Some(foreign) = &rules.foreign else {
        return Ok(());
    };
    if rules.trade.is_none() {
        return bad("dış ticaret bölgeler arası ticaret ister");
    }
    let gates: Vec<Option<usize>> = foreign.gateways.iter().map(|g| region_of(g)).collect();
    if gates.is_empty() || gates.iter().any(Option::is_none) || has_duplicate(&foreign.gateways) {
        return bad("kapılar bilinen bölge adları, tekil ve en az bir tane olmalı");
    }
    let o = &foreign.office;
    if o.import_margin_bps.max(o.export_margin_bps) > BPS / 2
        || o.gap_use_bps > 100 * BPS
        || o.max_export_bps > BPS
    {
        return bad("ofis: marjlar en çok %50, fark çarpanı en çok 100, ihracat payı en çok %100");
    }
    validate_tariffs(rules, &foreign.tariffs)?;
    let ids: Vec<String> = foreign.markets.iter().map(|m| m.id.clone()).collect();
    if foreign.markets.len() > MAX_MARKETS || has_duplicate(&ids) {
        return bad("en çok 16 pazar; pazar kimliği tekil olmalı");
    }
    for market in &foreign.markets {
        validate_market(rules, market, &foreign.gateways)?;
    }
    Ok(())
}

fn has_duplicate(ids: &[String]) -> bool {
    (ids.iter().enumerate()).any(|(at, id)| ids[..at].contains(id))
}

/// Ticarete giren (yerel olmayan) bilinen mal mı?
fn is_traded(rules: &CompanyRules, id: &str) -> bool {
    (rules.goods.iter()).any(|g| g.id == id && g.trade != GoodTrade::Local(crate::Local::Local))
}

fn validate_tariffs(rules: &CompanyRules, tariffs: &TariffRules) -> Result<(), CompanyError> {
    let all = std::iter::once(&tariffs.default).chain(tariffs.goods.values());
    if all
        .into_iter()
        .any(|t| t.import_bps.max(t.export_bps) > 10 * BPS)
    {
        return bad("gümrük oranları en çok %1.000 olmalı");
    }
    if !tariffs.goods.keys().all(|id| is_traded(rules, id)) {
        return bad("gümrük istisnası ticarete giren bilinen bir mal olmalı");
    }
    Ok(())
}

fn validate_market(
    rules: &CompanyRules,
    market: &MarketRules,
    gateways: &[String],
) -> Result<(), CompanyError> {
    let steps_ok = !market.steps.is_empty()
        && (market.steps.iter())
            .all(|(gate, steps)| gateways.contains(gate) && (1..=MAX_STEPS).contains(steps));
    if !steps_ok {
        return bad("pazarın adımları boş olmamalı, kapılarda olmalı ve 1–20 olmalı");
    }
    let goods = market.sells.keys().chain(market.buys.keys());
    if market.sells.is_empty() && market.buys.is_empty() {
        return bad("pazar en az bir mal satmalı ya da almalı");
    }
    if !goods.into_iter().all(|id| is_traded(rules, id)) {
        return bad("pazarın malları ticarete giren bilinen mallar olmalı");
    }
    if market.sells.keys().any(|id| market.buys.contains_key(id)) {
        return bad("pazar bir malı hem satıp hem alamaz");
    }
    let quotes = market.sells.values().chain(market.buys.values());
    if !quotes
        .into_iter()
        .all(|q| (1..=10 * BPS).contains(&q.price_bps) && q.depth_bps <= 10 * BPS)
    {
        return bad("fiyat payı 1–100.000, derinlik 0–100.000 bps olmalı");
    }
    validate_moves(&market.moves)
}

fn validate_moves(moves: &MoveRules) -> Result<(), CompanyError> {
    let half = i32::try_from(BPS / 2).unwrap_or(i32::MAX);
    if !(-half..=half).contains(&moves.trend_yearly_bps) {
        return bad("yıllık eğilim −5.000…5.000 bps olmalı");
    }
    if moves
        .cycle
        .is_some_and(|c| c.amplitude_bps >= BPS || !(12..=600).contains(&c.period_months))
    {
        return bad("döngü genliği %100'den küçük, süresi 12–600 ay olmalı");
    }
    let shocks = &moves.shocks;
    let each_ok = (shocks.iter()).all(|s| s.from <= s.to && (1..=10 * BPS).contains(&s.bps));
    let overlap = (shocks.iter().enumerate()).any(|(at, a)| {
        shocks[..at]
            .iter()
            .any(|b| a.from <= b.to && b.from <= a.to)
    });
    if !each_ok || overlap {
        return bad("şokta başlangıç ≤ bitiş, çarpan 1–100.000 bps olmalı; şoklar örtüşmez");
    }
    Ok(())
}

impl Foreign {
    /// Doğrulanmış kurallardan; `refs` ve `usage` malların dayanağı ve ülkedeki
    /// başlangıç kullanımıdır (tür numarasıyla). Pazar listesi boşsa `None`.
    pub(crate) fn new(
        rules: &CompanyRules,
        (refs, usage): (Vec<Option<u64>>, Vec<u64>),
        freights: Vec<Option<u64>>,
    ) -> Result<Option<Self>, CompanyError> {
        let Some(foreign) = rules.foreign.as_ref().filter(|f| !f.markets.is_empty()) else {
            return Ok(None);
        };
        let count = rules.facilities.len();
        let mut tariffs = vec![foreign.tariffs.default; count];
        for (id, tariff) in &foreign.tariffs.goods {
            let kind = kind_of(rules, id).ok_or(CompanyError::InvalidRules("gümrük malı yok"))?;
            tariffs[kind.index()] = *tariff;
        }
        let markets = (foreign.markets.iter())
            .map(|m| compile(rules, m, count))
            .collect::<Result<_, _>>()?;
        Ok(Some(Self {
            office: foreign.office,
            tariffs,
            markets,
            refs,
            usage,
            freights,
            seed: rules.firms.as_ref().and_then(|f| f.tie_seed).unwrap_or(0),
            luck: rules.luck.as_ref().and_then(|l| l.foreign),
        }))
    }

    pub(crate) fn tariff(&self, good: Kind) -> Tariff {
        self.tariffs.get(good.index()).copied().unwrap_or_default()
    }

    /// `good` malının `month` ayındaki teklifleri, pazar sırasıyla. `index`,
    /// bölge başına sepet endeksi `(bu ay, başlangıç)`'tır.
    pub(crate) fn quotes(
        &self,
        good: Kind,
        month: u32,
        index: &[(u64, u64); N],
    ) -> Result<Vec<Quote>, CompanyError> {
        let at = good.index();
        let (Some(Some(reference)), Some(Some(freight))) =
            (self.refs.get(at), self.freights.get(at))
        else {
            return Ok(Vec::new());
        };
        let usage = self.usage.get(at).copied().unwrap_or(0);
        let mut quotes = Vec::new();
        for (partner, market) in self.markets.iter().enumerate() {
            let sides = [
                (Side::Sells, market.sells.get(at)),
                (Side::Buys, market.buys.get(at)),
            ];
            for (side, rules) in sides {
                let Some(Some(rules)) = rules else {
                    continue;
                };
                let moved = moved_price(
                    *reference,
                    rules.price_bps,
                    self.movement(market, good, month),
                )?;
                let gates = (market.steps.iter().enumerate())
                    .filter_map(|(region, steps)| Some((region, (*steps)?)))
                    .map(|(region, steps)| {
                        let (now, start) = index[region];
                        Ok(Gate {
                            region,
                            price: ratio(moved, now, start)?,
                            sea: mul(steps, *freight)?,
                        })
                    })
                    .collect::<Result<_, CompanyError>>()?;
                quotes.push(Quote {
                    partner,
                    key: fnv1a(0xcbf2_9ce4_8422_2325, market.id.as_bytes()),
                    side,
                    depth: share(usage, rules.depth_bps)?,
                    gates,
                });
            }
        }
        Ok(quotes)
    }

    /// Ülkede hiç üretilmeyen girdinin başlangıç fiyatı: pazarların en ucuz
    /// başlangıç varışı (kapıda, gümrük dahil; endeks 1) + bir adım taşıma, yurt
    /// içi ülke dayanağı gibi. Malı satan pazar yoksa `None`.
    pub(crate) fn start_landed(&self, good: Kind) -> Result<Option<u64>, CompanyError> {
        let index = [(1, 1); N];
        let tariff = self.tariff(good);
        let mut best: Option<u64> = None;
        for quote in self
            .quotes(good, 1, &index)?
            .iter()
            .filter(|q| q.side == Side::Sells)
        {
            for gate in &quote.gates {
                let border = add(gate.price, gate.sea)?;
                let landed = add(border, share(border, tariff.import_bps)?)?;
                best = Some(best.map_or(landed, |b| b.min(landed)));
            }
        }
        let freight = self.freights.get(good.index()).copied().flatten();
        best.zip(freight).map(|(b, f)| add(b, f)).transpose()
    }

    fn movement(&self, market: &Market, good: Kind, month: u32) -> i64 {
        let phase = |period: u32| {
            let hash = fnv1a(
                fnv1a(self.seed_hash(), market.id.as_bytes()),
                &good.number().to_le_bytes(),
            );
            u32::try_from(hash % u64::from(period)).unwrap_or(0)
        };
        let moved = movement(&market.moves, month, phase);
        let at = (market.id.as_str(), good);
        let spell =
            (self.luck.as_ref()).and_then(|l| crate::luck::foreign_spell(l, self.seed, at, month));
        spell.map_or(moved, |s| {
            (moved * i64::from(s.bps) / i64::from(BPS)).clamp(LOWEST_MOVE, HIGHEST_MOVE)
        })
    }

    fn seed_hash(&self) -> u64 {
        fnv1a(0xcbf2_9ce4_8422_2325, &self.seed.to_le_bytes())
    }
}

/// Dayanak × pay × hareket (bps).
fn moved_price(reference: u64, price_bps: u32, movement: i64) -> Result<u64, CompanyError> {
    let base = share(reference, price_bps)?;
    let movement = u64::try_from(movement).map_err(|_| CompanyError::Overflow)?;
    ratio(base, movement, u64::from(BPS))
}

/// Ayın hareket çarpanı (bps): eğilim × döngü × şok, `[100, 100.000]`'e kırpılır.
/// `phase`, döngünün süresinden evresini verir (tohumdan).
pub(crate) fn movement(moves: &MoveRules, month: u32, phase: impl Fn(u32) -> u32) -> i64 {
    let full = i64::from(BPS);
    let clamp = |v: i64| v.clamp(LOWEST_MOVE, HIGHEST_MOVE);
    let mut value = full;
    for _ in 0..month / 12 {
        value = clamp(value * (full + i64::from(moves.trend_yearly_bps)) / full);
    }
    if let Some(cycle) = moves.cycle {
        let period = cycle.period_months.max(2);
        let t = (month + phase(period)) % period;
        value = value * (full + triangle(t, period, i64::from(cycle.amplitude_bps))) / full;
    }
    for shock in moves
        .shocks
        .iter()
        .filter(|s| (s.from..=s.to).contains(&month))
    {
        value = value * i64::from(shock.bps) / full;
    }
    clamp(value)
}

/// Üçgen dalga: `t` = 0'da −genlik, yarı sürede +genlik, sonra yeniden aşağı.
fn triangle(t: u32, period: u32, amplitude: i64) -> i64 {
    let half = period / 2;
    let (t, half, rest) = (i64::from(t), i64::from(half), i64::from(period - half));
    if t < half {
        -amplitude + 2 * amplitude * t / half
    } else {
        amplitude - 2 * amplitude * (t - half) / rest
    }
}

fn compile(rules: &CompanyRules, m: &MarketRules, count: usize) -> Result<Market, CompanyError> {
    let mut steps = [None; N];
    for (gate, n) in &m.steps {
        let at = region_of(gate).ok_or(CompanyError::InvalidRules("kapı bilinmiyor"))?;
        steps[at] = Some(u64::from(*n));
    }
    let table = |quotes: &std::collections::BTreeMap<String, QuoteRules>| {
        let mut list = vec![None; count];
        for (id, quote) in quotes {
            let kind = kind_of(rules, id).ok_or(CompanyError::InvalidRules("pazar malı yok"))?;
            list[kind.index()] = Some(*quote);
        }
        Ok::<_, CompanyError>(list)
    };
    Ok(Market {
        id: m.id.clone(),
        steps,
        sells: table(&m.sells)?,
        buys: table(&m.buys)?,
        moves: m.moves.clone(),
    })
}

#[cfg(test)]
mod tests;
