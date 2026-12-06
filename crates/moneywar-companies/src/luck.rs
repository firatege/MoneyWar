//! Tohumlu şans (`luck`): oyun başında bölgelerin kaynak verimi ve tesis boyu
//! bölgeden bölgeye değişir; oyun boyunca bölgesel kuraklık ve bereketli yıllar
//! ile dış pazarlarda fiyat çöküşü ve sıçraması olur. Hepsi oyunun tohumundan
//! (`firms.tie_seed`) türer: aynı tohum aynı oyunu verir; saat, sistem
//! rastgelesi ve kayan nokta yok. Kural yokken hiçbir şey değişmez.
//!
//! Kurallar koddan önce `docs/company-rivals-plan.md` ("Tohum ve şans")
//! dosyasına yazıldı.

use moneywar_society::{Region, RegionInput};
use serde::{Deserialize, Serialize};

use crate::{
    CompanyError, CompanyRules, Kind,
    company::Local,
    kinds::Types,
    math::{BPS, ratio, share},
    month::Office,
    rules::REGION_KEYS,
    setup::{Conditions, Shared},
};

mod spell;

pub use spell::{ShockRules, Spell};

const N: usize = Region::COUNT;
/// Karmaların tuzları: her şans türü tohumdan ayrı bir dizi çeker.
const YIELD_SALT: u64 = 0x7969_656c_6473_0001;
const SIZE_SALT: u64 = 0x7369_7a65_7300_0002;
const HARVEST_SALT: u64 = 0x6861_7276_6573_7403;
const FOREIGN_SALT: u64 = 0x666f_7265_6967_6e04;
/// Başlangıç sapmasının üst sınırı (kural doğrulaması).
const MAX_SPREAD_BPS: u32 = 5_000;

/// Şans kuralları; her parça ayrı açılır.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LuckRules {
    #[serde(default)]
    pub start: Option<StartLuck>,
    #[serde(default)]
    pub harvest: Option<HarvestLuck>,
    #[serde(default)]
    pub foreign: Option<ShockRules>,
}

/// Oyun başı: kaynak veriminin ve tesis boyunun en çok sapması (±bps). Sapmalar
/// bölge çiftlerine artı ve eksi olarak dağıtılır; bir kaynağın (türün) bölge
/// başına çarpanlarının toplamı değişmez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartLuck {
    pub yield_bps: u32,
    pub size_bps: u32,
}

/// Bölgesel hasat şokları: hangi türler (`facilities[].id`, kaynaklı tür)
/// ve şokların kuralı.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarvestLuck {
    pub facilities: Vec<String>,
    pub shocks: ShockRules,
}

/// Bir bölgede bir türün hasat şoku.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HarvestSpell {
    pub region: usize,
    pub kind: Kind,
    pub spell: Spell,
}

/// Bir dış pazarda bir malın fiyat şoku.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ForeignSpell {
    pub partner: usize,
    pub good: Kind,
    pub spell: Spell,
}

/// Ayın sürmekte olan şokları; kural yoksa boş.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LuckReport {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub harvests: Vec<HarvestSpell>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub foreign: Vec<ForeignSpell>,
}

impl LuckReport {
    pub fn is_empty(&self) -> bool {
        self.harvests.is_empty() && self.foreign.is_empty()
    }
}

impl CompanyRules {
    /// Aynı kurallar, oyunun tohumu `seed` (`firms.tie_seed`; eşitlik kurası,
    /// dış fiyat dalgalarının evresi, devletin kurası ve şans hep ondan).
    /// Firma kuralı yoksa tohum tutulacak yer yoktur; kurallar aynı kalır.
    #[must_use]
    pub fn with_seed(self, seed: u64) -> Self {
        let firms = (self.firms).map(|f| crate::FirmRules {
            tie_seed: Some(seed),
            ..f
        });
        Self { firms, ..self }
    }
}

/// Oyunun tohumu (`firms.tie_seed`, yoksa 0; dış ticaret ve devletle aynı).
pub(crate) fn seed_of(rules: &CompanyRules) -> u64 {
    rules.firms.as_ref().and_then(|f| f.tie_seed).unwrap_or(0)
}

/// Bir sayı dizisinin tohumlu karması.
pub(crate) fn hash(seed: u64, salt: u64, parts: &[u64]) -> u64 {
    let step = |acc: u64, part: &u64| crate::choose::mix(acc ^ part);
    parts.iter().fold(crate::choose::mix(seed ^ salt), step)
}

/// Bir adın (tür, kaynak, pazar) karması: listedeki yerine bakmaz.
fn name_key(name: &str) -> u64 {
    crate::trace::fnv1a(0xcbf2_9ce4_8422_2325, name.as_bytes())
}

fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// Oyunda olan bölgelerin çarpanları (bps): bölgeler kurayla sıralanır, ardışık
/// ikililerden biri `+d`, öbürü `−d` alır (`d`, 0–`spread` arası kura); tek kalan
/// bölge 10.000. Çarpanların toplamı bölge sayısı × 10.000'dir.
pub(crate) fn paired(
    seed: u64,
    salt: u64,
    key: u64,
    (present, spread): ([bool; N], u32),
) -> [u32; N] {
    let mut order: Vec<(u64, usize)> = (0..N)
        .filter(|r| present[*r])
        .map(|r| (hash(seed, salt, &[key, wide(r)]), r))
        .collect();
    order.sort_unstable();
    let mut out = [BPS; N];
    for pair in order.chunks_exact(2) {
        let (a, b) = (pair[0], pair[1]);
        let d = u32::try_from(hash(seed, salt, &[key, a.0, b.0]) % (u64::from(spread) + 1))
            .unwrap_or(0);
        out[a.1] = BPS + d;
        out[b.1] = BPS - d;
    }
    out
}

/// Kurallar, oyun başı şansıyla: her kaynağın bölge verimi tohumlu çarpanıyla
/// (verimi olan bölgeler arasında, toplamı korunarak; sıfır sıfır kalır).
/// Önce doğrulanır. Şans kuralı yoksa kurallar aynıdır.
pub(crate) fn dealt(rules: &CompanyRules) -> Result<CompanyRules, CompanyError> {
    rules.validate()?;
    let Some(start) = rules.luck.as_ref().and_then(|l| l.start) else {
        return Ok(rules.clone());
    };
    let seed = seed_of(rules);
    let mut regions = rules.regions.clone();
    let mut names: Vec<&String> = rules.regions.values().flat_map(|r| r.keys()).collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let found = REGION_KEYS.map(|k| rules.regions.get(k).and_then(|r| r.get(name)));
        let present = found.map(|r| r.is_some_and(|r| r.yield_bps > 0));
        let factors = paired(seed, YIELD_SALT, name_key(name), (present, start.yield_bps));
        for (at, key) in REGION_KEYS.iter().enumerate() {
            let Some(resource) = regions.get_mut(*key).and_then(|r| r.get_mut(name)) else {
                continue;
            };
            if resource.yield_bps > 0 {
                let scaled = share(u64::from(resource.yield_bps), factors[at])?.max(1);
                resource.yield_bps = u32::try_from(scaled).map_err(|_| CompanyError::Overflow)?;
            }
        }
    }
    let dealt = CompanyRules {
        regions,
        ..rules.clone()
    };
    dealt.validate()?;
    Ok(dealt)
}

/// `region` bölgesinin başlangıç tür tablosu: her türün başlangıç boyu tohumlu
/// çarpanıyla (türün olduğu bölgeler arasında, toplamı korunarak). Tablonun
/// gerisi aynıdır; şans kuralı yoksa tablo aynıdır.
pub(crate) fn sized(
    types: &Types,
    rules: &CompanyRules,
    region: Region,
) -> Result<Types, CompanyError> {
    let Some(start) = rules.luck.as_ref().and_then(|l| l.start) else {
        return Ok(types.clone());
    };
    let seed = seed_of(rules);
    let list = (types.all())
        .map(|t| {
            let id = rules
                .facilities
                .get(t.kind.index())
                .map_or("", |f| f.id.as_str());
            let present = Region::ALL.map(|r| t.is_present(r));
            let factors = paired(seed, SIZE_SALT, name_key(id), (present, start.size_bps));
            let size = share(u64::from(t.start.size_bps), factors[region.index()])?.max(1);
            let mut sized = t.clone();
            sized.start.size_bps = u32::try_from(size).map_err(|_| CompanyError::Overflow)?;
            Ok(sized)
        })
        .collect::<Result<_, CompanyError>>()?;
    Ok(Types(list))
}

/// Hasat şokunun türleri (`facilities[].id` → numara).
fn harvest_kinds(rules: &CompanyRules, luck: &HarvestLuck) -> Vec<Kind> {
    (rules.facilities.iter().enumerate())
        .filter(|(_, f)| luck.facilities.contains(&f.id))
        .filter_map(|(at, _)| Kind::new(at).ok())
        .collect()
}

/// `region` bölgesinde `kind` türünün `month` ayındaki hasat şoku.
fn harvest_spell(
    rules: &CompanyRules,
    luck: &HarvestLuck,
    (region, kind): (Region, Kind),
    month: u32,
) -> Option<Spell> {
    let key = [wide(region.index()), kind.number()];
    luck.shocks
        .spell(hash(seed_of(rules), HARVEST_SALT, &key), month)
}

/// `market` pazarında `good` malının `month` ayındaki fiyat şoku.
pub(crate) fn foreign_spell(
    rules: &ShockRules,
    seed: u64,
    (market, good): (&str, Kind),
    month: u32,
) -> Option<Spell> {
    rules.spell(
        hash(seed, FOREIGN_SALT, &[name_key(market), good.number()]),
        month,
    )
}

/// Bölgenin ayın koşulları (`Setup::conditions`), hasat şokuyla: şokun
/// sürdüğü türde verim şokun çarpanıyla çarpılır (aşağı yuvarlanır).
pub(crate) fn conditions(
    office: &Office<'_>,
    inputs: (&RegionInput, &RegionInput),
    local: &Local,
) -> Result<(Shared, Vec<Conditions>), CompanyError> {
    let (shared, now) = (office.setup).conditions(inputs, local, office.rules, office.types)?;
    let rules = &office.rules.common;
    let Some(luck) = rules.luck.as_ref().and_then(|l| l.harvest.as_ref()) else {
        return Ok((shared, now));
    };
    let kinds = harvest_kinds(rules, luck);
    let now = (local.facilities().zip(now))
        .map(|(plant, c)| {
            let spell = (kinds.contains(&plant.kind))
                .then(|| harvest_spell(rules, luck, (office.region, plant.kind), office.month))
                .flatten();
            Ok(match spell {
                Some(s) => Conditions {
                    harvest_bps: ratio(c.harvest_bps, u64::from(s.bps), u64::from(BPS))?,
                    ..c
                },
                None => c,
            })
        })
        .collect::<Result<_, CompanyError>>()?;
    Ok((shared, now))
}

/// Ayın sürmekte olan şokları: hasat (bölge sonra tür sırasıyla, türün olduğu
/// bölgelerde), dış pazar (pazar sonra mal sırasıyla, pazarın sattığı ya da
/// aldığı mallarda).
pub(crate) fn report(
    rules: &CompanyRules,
    types: &Types,
    month: u32,
) -> Result<LuckReport, CompanyError> {
    let Some(luck) = rules.luck.as_ref() else {
        return Ok(LuckReport::default());
    };
    let mut out = LuckReport::default();
    if let Some(harvest) = &luck.harvest {
        let kinds = harvest_kinds(rules, harvest);
        for region in Region::ALL {
            for kind in &kinds {
                if !types.get(*kind)?.is_present(region) {
                    continue;
                }
                if let Some(spell) = harvest_spell(rules, harvest, (region, *kind), month) {
                    let (region, kind) = (region.index(), *kind);
                    out.harvests.push(HarvestSpell {
                        region,
                        kind,
                        spell,
                    });
                }
            }
        }
    }
    if let (Some(shocks), Some(foreign)) = (&luck.foreign, &rules.foreign) {
        for (partner, market) in foreign.markets.iter().enumerate() {
            let mut goods: Vec<Kind> = (market.sells.keys().chain(market.buys.keys()))
                .filter_map(|id| rules.facilities.iter().position(|f| f.output == *id))
                .filter_map(|at| Kind::new(at).ok())
                .collect();
            goods.sort_unstable();
            goods.dedup();
            for good in goods {
                let at = (market.id.as_str(), good);
                if let Some(spell) = foreign_spell(shocks, seed_of(rules), at, month) {
                    out.foreign.push(ForeignSpell {
                        partner,
                        good,
                        spell,
                    });
                }
            }
        }
    }
    Ok(out)
}

/// Kuralların doğrulaması: sapmalar en çok %50; hasat türleri tabloda ve
/// kaynaklı; şokların kuralı geçerli.
pub(crate) fn validate(rules: &CompanyRules) -> Result<(), CompanyError> {
    let bad = |reason| Err(CompanyError::InvalidRules(reason));
    let Some(luck) = &rules.luck else {
        return Ok(());
    };
    if let Some(start) = luck.start
        && start.yield_bps.max(start.size_bps) > MAX_SPREAD_BPS
    {
        return bad("şans: başlangıç sapması en çok %50 olmalı");
    }
    if let Some(harvest) = &luck.harvest {
        let known =
            |id: &String| (rules.facilities.iter()).any(|f| f.id == *id && f.resource.is_some());
        if harvest.facilities.is_empty() || !harvest.facilities.iter().all(known) {
            return bad("şans: hasat türleri tabloda olan kaynaklı türler olmalı");
        }
        harvest.shocks.validate()?;
    }
    if let Some(foreign) = &luck.foreign {
        if rules.foreign.is_none() {
            return bad("şans: dış şok dış ticaret ister");
        }
        foreign.validate()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
