//! Kuralların mal, tesis ve bölge tabloları (JSON şeması) ve bunlardan tür
//! tablosunun kurulması. Zincirin döngüsüzlüğü, girdi miktarları ve toplum bağı
//! tür tablosunda (`Types::from_list`) denetlenir; burada adlar, sayılar ve
//! bölgeler.

use std::collections::BTreeMap;

use moneywar_society::Region;
use serde::Deserialize;

use crate::{
    CompanyError, CompanyRules,
    kinds::{FacilityType, Feed, Input, JobKind, Kind, Start},
    math::BPS,
    rules::{MAX_VALUE, REGION_KEYS},
    skills::{SkillRules, Skills},
    world::try_regions,
};

/// En çok tür sayısı.
const MAX_TYPES: usize = 64;
/// En verimli kaynak normalin 10 katıdır.
const MAX_YIELD_BPS: u32 = 10 * BPS;
const MAX_CORE_CREW: u64 = 1_000;

/// Bir mal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoodRules {
    pub id: String,
    pub name: String,
    /// Bölgeler arası taşınır mı?
    pub trade: GoodTrade,
    /// Hanelere satılan mal bir toplum arzını besler; yoksa hane alıcısı yoktur.
    #[serde(default)]
    pub feeds: Option<FeedRules>,
    /// Sepet malı: hiçbir arzı beslemez, hanelerin temel ihtiyaç dışındaki
    /// sepetinden alınır.
    #[serde(default)]
    pub basket: Option<BasketRules>,
}

/// Sepet malının payı: bir birimin başlangıç fiyatı, bölgenin temel ihtiyaç
/// dışındaki sepetinin (`sepet − temel ihtiyaç`) payı olarak (bps). Bir kişi
/// ayda bir birim alır; tesisin dış girdi bedeli her bölgede bu fiyata göre
/// kurulur (`setup::calibrate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasketRules {
    pub share_bps: u32,
}

/// Malın beslediği toplum arzı ve isteğe bağlı olarak temel ihtiyaçtaki payı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedRules {
    pub supply: Feed,
    /// Bir birimin başlangıç fiyatı, bölgenin temel ihtiyaç bedelinin payı
    /// olarak (bps). Bir birim bir kişinin tam ihtiyacıdır (ısınmada tam
    /// soğukta, `cold_bps` 10.000). Yoksa fiyat tesisin maliyetinden çıkar
    /// (bugünkü gıda); varsa tesisin dış girdi bedeli her bölgede bu fiyata
    /// göre kurulur (`setup::calibrate`).
    #[serde(default)]
    pub essentials_bps: Option<u32>,
}

/// `"local"` ya da `{ "freight": … }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum GoodTrade {
    Local(Local),
    Shipped(Shipping),
}

/// Yalnız bölgede kullanılır, taşınmaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Local {
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shipping {
    /// Bir birimin bir adım taşınma ücreti (kuruş).
    pub freight: u64,
}

impl GoodTrade {
    fn freight(self) -> Option<u64> {
        match self {
            Self::Local(_) => None,
            Self::Shipped(shipping) => Some(shipping.freight),
        }
    }
}

/// Bir girdi: mal ve bir birim çıktı başına miktarı (bps; 10.000 = bir birim).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputRules {
    pub good: String,
    pub amount_bps: u64,
}

/// Oyun başındaki boy (bölgenin bütün talebine yeten tesise göre) ve kendi dış
/// girdi bedeli (normale göre).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartRules {
    pub size_bps: u32,
    pub own_input_bps: u32,
}

/// Girdi siparişi: üretimden sonra kalması istenen girdi (aylık kullanıma göre)
/// ve farkın bir ayda ne kadarının sipariş edildiği.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrderRules {
    pub spare_bps: u32,
    pub speed_bps: u32,
}

/// Bir bölgede bir kaynağın verimi (10.000 = normal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceRules {
    pub yield_bps: u32,
}

/// Bir tesis türü.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FacilityRules {
    pub id: String,
    pub name: String,
    /// Ürettiği mal.
    pub output: String,
    /// Girdiler, sırasıyla; boşsa ham tesisidir.
    #[serde(default)]
    pub inputs: Vec<InputRules>,
    /// Bir işçinin normal bir ayda ürettiği.
    pub output_per_worker: u64,
    /// Üretilen birim başına dış girdi (kuruş).
    pub outside_cost: u64,
    pub job: JobKind,
    /// Tesisi ayakta tutan, boyundan bağımsız kadro.
    pub core_crew: u64,
    /// Verimi bölgenin bu kaynağına bağlıdır (`regions`); tür girdi de alabilir
    /// (gübre kullanan tarla): üretim, işçi × verimin ve girdilerin küçüğüdür.
    #[serde(default)]
    pub resource: Option<String>,
    /// Verimi bu toplum arzının olaylı/olaysız oranından alır.
    #[serde(default)]
    pub yield_from: Option<Feed>,
    pub start: StartRules,
    /// Girdisi olan türde zorunlu, girdisizde yasak.
    #[serde(default)]
    pub orders: Option<OrderRules>,
    /// İşlerin nitelikli payları (`skills`); yoksa bütün işler genel.
    #[serde(default)]
    pub skills: Option<SkillRules>,
}

/// Tesis ve mal adları, gösterim için; tür numarasıyla (malın adı, onu üreten
/// türün yerinde).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names {
    facilities: Vec<String>,
    goods: Vec<String>,
    /// Dış pazarların adları, veri sırasıyla (yoksa boş).
    markets: Vec<String>,
}

impl Names {
    /// `kind` türünün adı (`facilities[].name`).
    #[must_use]
    pub fn facility(&self, kind: Kind) -> &str {
        (self.facilities.get(kind.index())).map_or("?", String::as_str)
    }

    /// `kind` türünün ürettiği malın adı (`goods[].name`).
    #[must_use]
    pub fn good(&self, kind: Kind) -> &str {
        (self.goods.get(kind.index())).map_or("?", String::as_str)
    }

    /// `partner` numaralı dış pazarın adı (`foreign.markets[].name`).
    #[must_use]
    pub fn market(&self, partner: usize) -> &str {
        (self.markets.get(partner)).map_or("?", String::as_str)
    }
}

impl CompanyRules {
    /// Tesis ve mal adları, tür sırasıyla (sayfa ve rapor için).
    #[must_use]
    pub fn names(&self) -> Names {
        let good = |id: &String| {
            (self.goods.iter().find(|g| g.id == *id)).map_or_else(|| id.clone(), |g| g.name.clone())
        };
        Names {
            facilities: self.facilities.iter().map(|f| f.name.clone()).collect(),
            goods: self.facilities.iter().map(|f| good(&f.output)).collect(),
            markets: (self.foreign.iter().flat_map(|f| &f.markets))
                .map(|m| m.name.clone())
                .collect(),
        }
    }
}

fn bad<T>(reason: &'static str) -> Result<T, CompanyError> {
    Err(CompanyError::InvalidRules(reason))
}

/// Kuralların tür tablosu, `facilities` sırasıyla (doğrulanmadan önce).
pub(crate) fn facility_types(rules: &CompanyRules) -> Result<Vec<FacilityType>, CompanyError> {
    let (goods, facilities) = (&rules.goods, &rules.facilities);
    if !(1..=MAX_TYPES).contains(&facilities.len()) {
        return bad("1–64 tesis türü olmalı");
    }
    if has_duplicate(goods.iter().map(|g| &g.id)) || has_duplicate(facilities.iter().map(|f| &f.id))
    {
        return bad("mal ve tesis adları (id) tekil olmalı");
    }
    let regions = regions(rules)?;
    let producers = producers(goods, facilities)?;
    let abroad = crate::foreign::sold_abroad(rules);
    let kind_of = |good: &str| {
        let at = goods.iter().position(|g| g.id == good);
        at.map(|at| producers[at])
    };
    let used =
        |id: &str| (facilities.iter()).any(|f| f.inputs.iter().any(|input| input.good == id));
    if goods
        .iter()
        .any(|g| !used(&g.id) && g.trade != GoodTrade::Local(Local::Local))
    {
        return bad("hanelere satılan mal yerel (\"local\") olmalı");
    }
    (facilities.iter().enumerate())
        .map(|(at, f)| {
            let good = (goods.iter().find(|g| g.id == f.output)).ok_or(
                CompanyError::InvalidRules("tesisin çıktısı bilinen bir mal olmalı"),
            )?;
            let inputs = (f.inputs.iter())
                .map(|input| {
                    let good = kind_of(&input.good)
                        .ok_or(CompanyError::InvalidRules("girdi bilinen bir mal olmalı"))?;
                    Ok(Input {
                        good,
                        amount_bps: input.amount_bps,
                    })
                })
                .collect::<Result<_, CompanyError>>()?;
            let sold = abroad.get(at).copied().unwrap_or(false);
            facility_type(f, (at, good), inputs, (&regions, sold))
        })
        .collect()
}

fn has_duplicate<'a>(ids: impl Iterator<Item = &'a String>) -> bool {
    let all: Vec<&String> = ids.collect();
    (all.iter().enumerate()).any(|(at, id)| all[..at].contains(id))
}

/// Her malın tek üreticisi, mal sırasıyla.
fn producers(goods: &[GoodRules], facilities: &[FacilityRules]) -> Result<Vec<Kind>, CompanyError> {
    goods
        .iter()
        .map(|good| {
            let mut makers = (facilities.iter().enumerate()).filter(|(_, f)| f.output == good.id);
            match (makers.next(), makers.next()) {
                (Some((at, _)), None) => Kind::new(at),
                _ => bad("her mal tam bir tesis türünce üretilmeli"),
            }
        })
        .collect()
}

type Resources<'a> = [&'a BTreeMap<String, ResourceRules>; Region::COUNT];

/// Bölge tablosu, bölge sırasıyla; anahtarlar tam yedi bölgedir ve her kaynağı
/// bir tesis türü kullanır.
fn regions(rules: &CompanyRules) -> Result<Resources<'_>, CompanyError> {
    let mut found: [Option<&BTreeMap<String, ResourceRules>>; Region::COUNT] =
        [None; Region::COUNT];
    for (key, resources) in &rules.regions {
        let at = (REGION_KEYS.iter().position(|k| k == key))
            .ok_or(CompanyError::InvalidRules("bilinmeyen bölge adı"))?;
        found[at] = Some(resources);
        let is_used =
            |name: &String| (rules.facilities.iter()).any(|f| f.resource.as_ref() == Some(name));
        if !resources.keys().all(is_used) {
            return bad("bölgedeki her kaynağı bir tesis türü kullanmalı");
        }
    }
    try_regions(|region| {
        found[region.index()].ok_or(CompanyError::InvalidRules("bütün bölgeler olmalı"))
    })
}

/// Bir türün tanımı: sayıların sınırları, sipariş kuralı ve kaynağın bölge
/// verimleri. `(at, good)`, türün yeri ve ürettiği mal; `sold`, malı bir dış
/// pazarın satıp satmadığı.
fn facility_type(
    f: &FacilityRules,
    (at, good): (usize, &GoodRules),
    inputs: Vec<Input>,
    (regions, sold): (&Resources<'_>, bool),
) -> Result<FacilityType, CompanyError> {
    if !(1..=MAX_VALUE).contains(&f.output_per_worker) || f.outside_cost > MAX_VALUE {
        return bad("verim 1–1.000.000, dış girdi en çok 1.000.000 olmalı");
    }
    if f.core_crew > MAX_CORE_CREW {
        return bad("çekirdek kadro en çok 1.000 kişi olmalı");
    }
    if good
        .trade
        .freight()
        .is_some_and(|freight| freight > MAX_VALUE)
    {
        return bad("taşıma ücreti en çok 1.000.000 olmalı");
    }
    let orders = match (inputs.is_empty(), f.orders) {
        (true, None) => OrderRules::default(),
        (false, Some(orders))
            if orders.spare_bps <= 12 * BPS && (1..=BPS).contains(&orders.speed_bps) =>
        {
            orders
        }
        (false, Some(_)) => return bad("sipariş yedeği en çok 12 aylık, hızı 1–10.000 bps olmalı"),
        _ => return bad("girdisi olan türün sipariş kuralı olur, girdisizin olmaz"),
    };
    let land_bps = match &f.resource {
        None => None,
        Some(name) => Some(yields(name, regions, sold)?),
    };
    Ok(FacilityType {
        kind: Kind::new(at)?,
        inputs,
        output_per_worker: f.output_per_worker,
        land_bps,
        outside_cost: f.outside_cost,
        core_crew: f.core_crew,
        orders,
        freight: good.trade.freight(),
        feeds: good.feeds.map(|feeds| feeds.supply),
        essentials_bps: good.feeds.and_then(|feeds| feeds.essentials_bps),
        basket_bps: good.basket.map(|basket| basket.share_bps),
        yield_from: f.yield_from,
        job: f.job,
        skills: skills_of(f)?,
        start: Start {
            size_bps: f.start.size_bps,
            own_input_bps: f.start.own_input_bps,
        },
    })
}

/// Türün iş karışımı; nitelikli iş yalnız genel işli türde olur.
fn skills_of(f: &FacilityRules) -> Result<Skills, CompanyError> {
    if f.skills.is_some() && f.job != JobKind::General {
        return bad("nitelikli iş payı yalnız genel işli türde olur");
    }
    Skills::new(f.skills)
}

/// Kaynağın bölge sırasıyla verimleri. Bölgede yazılmayan kaynağın verimi 0'dır:
/// orada yoktur ve o türden tesis kurulmaz. Kaynak en az bir bölgede olmalı.
/// Kaynağın bölge verimleri. Kaynak en az bir bölgede olmalı; malı bir dış pazar
/// satıyorsa (`sold`) hiçbir bölgede olmayabilir: tesis her yerde kapalıdır, mal
/// yurt dışından gelir.
fn yields(
    name: &str,
    regions: &Resources<'_>,
    sold: bool,
) -> Result<[u32; Region::COUNT], CompanyError> {
    let land = try_regions(|region| {
        let found = regions[region.index()].get(name).map_or(0, |r| r.yield_bps);
        match found {
            bps if bps <= MAX_YIELD_BPS => Ok(bps),
            _ => bad("kaynağın verimi en çok 100.000 bps olmalı"),
        }
    })?;
    if !sold && land.iter().all(|bps| *bps == 0) {
        return bad("tesisin kaynağı en az bir bölgede olmalı (ya da malı bir dış pazar satmalı)");
    }
    Ok(land)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> CompanyRules {
        CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    /// Gönderilen kurallar `change` ile bozulunca doğrulama reddeder.
    fn rejects(change: impl FnOnce(&mut CompanyRules)) -> bool {
        let mut rules = shipped();
        change(&mut rules);
        matches!(rules.validate(), Err(CompanyError::InvalidRules(_)))
    }

    fn food(rules: &mut CompanyRules) -> &mut FacilityRules {
        &mut rules.facilities[0]
    }

    fn farm(rules: &mut CompanyRules) -> &mut FacilityRules {
        &mut rules.facilities[1]
    }

    fn marmara(rules: &mut CompanyRules) -> &mut BTreeMap<String, ResourceRules> {
        rules.regions.get_mut("marmara").unwrap()
    }

    #[test]
    fn the_shipped_tables_are_valid() {
        let rules = shipped();
        assert!(rules.validate().is_ok());
        let types = facility_types(&rules).unwrap();
        assert_eq!(types.len(), 2);
        assert_eq!(types[0].inputs[0].good, Kind::RAW);
        assert_eq!((types[0].freight, types[1].freight), (None, Some(15)));
        assert_eq!(
            (types[0].feeds, types[1].yield_from),
            (Some(Feed::Food), Some(Feed::Food))
        );
        assert_eq!(
            (types[0].land_bps, types[1].land_bps),
            (None, Some([10_000; 7]))
        );
    }

    #[test]
    fn a_game_needs_one_to_sixty_four_types() {
        assert!(rejects(|r| r.facilities.clear()));
        assert!(rejects(|r| {
            let extra = (0..63).map(|i| FacilityRules {
                id: format!("t{i}"),
                ..r.facilities[1].clone()
            });
            r.facilities.extend(extra.collect::<Vec<_>>());
        }));
    }

    #[test]
    fn good_ids_are_unique() {
        assert!(rejects(|r| r.goods[1].id = "food".to_owned()));
    }

    #[test]
    fn facility_ids_are_unique() {
        assert!(rejects(|r| farm(r).id = "food_plant".to_owned()));
    }

    #[test]
    fn region_keys_are_known() {
        assert!(rejects(|r| {
            let ege = r.regions.remove("ege").unwrap();
            r.regions.insert("ege_bolgesi".to_owned(), ege);
        }));
    }

    #[test]
    fn every_region_is_present() {
        assert!(rejects(|r| {
            r.regions.remove("karadeniz");
        }));
    }

    #[test]
    fn every_region_resource_is_used() {
        assert!(rejects(|r| {
            marmara(r).insert("coal".to_owned(), ResourceRules { yield_bps: 10_000 });
        }));
    }

    #[test]
    fn every_good_has_a_producer() {
        assert!(rejects(|r| {
            let salt = GoodRules {
                id: "salt".to_owned(),
                ..r.goods[1].clone()
            };
            r.goods.push(salt);
        }));
    }

    #[test]
    fn a_good_has_only_one_producer() {
        assert!(rejects(|r| {
            let second = FacilityRules {
                id: "farm_2".to_owned(),
                ..r.facilities[1].clone()
            };
            r.facilities.push(second);
        }));
    }

    #[test]
    fn a_facility_makes_a_known_good() {
        assert!(rejects(|r| farm(r).output = "rice".to_owned()));
    }

    #[test]
    fn inputs_are_known_goods() {
        assert!(rejects(|r| food(r).inputs[0].good = "rice".to_owned()));
    }

    #[test]
    fn a_household_good_is_local() {
        assert!(rejects(|r| {
            r.goods[0].trade = GoodTrade::Shipped(Shipping { freight: 15 });
        }));
    }

    #[test]
    fn output_and_outside_cost_have_limits() {
        assert!(rejects(|r| food(r).output_per_worker = 0));
        assert!(rejects(|r| farm(r).output_per_worker = MAX_VALUE + 1));
        assert!(rejects(|r| farm(r).outside_cost = MAX_VALUE + 1));
    }

    #[test]
    fn the_core_crew_has_a_limit() {
        assert!(rejects(|r| food(r).core_crew = MAX_CORE_CREW + 1));
    }

    #[test]
    fn freight_has_a_limit() {
        assert!(rejects(|r| {
            r.goods[1].trade = GoodTrade::Shipped(Shipping {
                freight: MAX_VALUE + 1,
            });
        }));
    }

    #[test]
    fn a_type_with_inputs_needs_orders() {
        assert!(rejects(|r| food(r).orders = None));
    }

    #[test]
    fn a_type_without_inputs_takes_no_orders() {
        assert!(rejects(|r| farm(r).orders = Some(OrderRules::default())));
    }

    #[test]
    fn orders_have_limits() {
        let set = |spare_bps, speed_bps| {
            move |r: &mut CompanyRules| {
                food(r).orders = Some(OrderRules {
                    spare_bps,
                    speed_bps,
                });
            }
        };
        assert!(rejects(set(12 * BPS + 1, 2_500)));
        assert!(rejects(set(5_000, 0)));
        assert!(rejects(set(5_000, BPS + 1)));
    }

    /// Eski kural: kaynak her bölgede olmalıydı. Yeni kural: bölgede yazılmayan
    /// ya da verimi 0 olan kaynak orada yoktur (o türden tesis kurulmaz); kaynak
    /// en az bir bölgede olmalıdır.
    #[test]
    fn a_resource_may_be_missing_in_a_region() {
        let mut rules = shipped();
        marmara(&mut rules).remove("grain");
        let at = |region: &str| REGION_KEYS.iter().position(|k| *k == region).unwrap();
        rules
            .regions
            .get_mut("ege")
            .unwrap()
            .insert("grain".to_owned(), ResourceRules { yield_bps: 0 });
        assert!(rules.validate().is_ok());
        let land = facility_types(&rules).unwrap()[1].land_bps.unwrap();
        assert_eq!((land[at("marmara")], land[at("ege")]), (0, 0));
        assert!(land.iter().filter(|l| **l > 0).count() == Region::COUNT - 2);
        let nowhere = |r: &mut CompanyRules| {
            for resources in r.regions.values_mut() {
                resources.insert("grain".to_owned(), ResourceRules { yield_bps: 0 });
            }
        };
        assert!(rejects(nowhere), "kaynak en az bir bölgede olmalı");
        // Malı bir dış pazar satıyorsa kaynak hiçbir bölgede olmayabilir; yalnız
        // alıyorsa olmaz.
        let mut abroad = shipped();
        nowhere(&mut abroad);
        let market = |side: &str| -> crate::ForeignRules {
            serde_json::from_value(serde_json::json!({
                "gateways": ["marmara"],
                "office": { "import_margin_bps": 500, "export_margin_bps": 500,
                            "gap_use_bps": 20000, "max_export_bps": 5000 },
                "tariffs": { "default": { "import_bps": 1000, "export_bps": 0 } },
                "markets": [ { "id": "europe", "name": "Avrupa", "steps": { "marmara": 2 },
                    side: { "grain": { "price_bps": 9000, "depth_bps": 2000 } } } ]
            }))
            .unwrap()
        };
        abroad.foreign = Some(market("sells"));
        assert!(abroad.validate().is_ok());
        assert_eq!(
            facility_types(&abroad).unwrap()[1].land_bps,
            Some([0; Region::COUNT])
        );
        abroad.foreign = Some(market("buys"));
        assert!(matches!(
            abroad.validate(),
            Err(CompanyError::InvalidRules(_))
        ));
    }

    /// Kaynağa bağlı tür girdi de alabilir (gübre kullanan tarla): verimi yine
    /// bölgenin kaynağından, girdisi tabloda, sipariş kuralı zorunlu; girdisini
    /// üreten tür zincirde ondan sonra çalışır.
    #[test]
    fn a_resource_type_may_take_inputs() {
        let mut rules = shipped();
        rules.goods.push(GoodRules {
            id: "fertilizer".to_owned(),
            name: "gübre".to_owned(),
            trade: GoodTrade::Shipped(Shipping { freight: 10 }),
            feeds: None,
            basket: None,
        });
        rules.facilities.push(FacilityRules {
            id: "fertilizer_plant".to_owned(),
            name: "gübre tesisi".to_owned(),
            output: "fertilizer".to_owned(),
            resource: None,
            yield_from: None,
            ..rules.facilities[1].clone()
        });
        let fertilizer = InputRules {
            good: "fertilizer".to_owned(),
            amount_bps: 2_000,
        };
        farm(&mut rules).inputs = vec![fertilizer];
        let without_orders = rules.clone();
        farm(&mut rules).orders = Some(OrderRules {
            spare_bps: 5_000,
            speed_bps: 2_500,
        });
        assert!(rules.validate().is_ok());
        let types = facility_types(&rules).unwrap();
        assert_eq!(types[1].land_bps, Some([10_000; 7]));
        assert_eq!(types[1].inputs[0].good, Kind::new(2).unwrap());
        assert_eq!(types[1].yield_from, Some(Feed::Food));
        let table = crate::kinds::Types::new(&rules).unwrap();
        assert_eq!(table.layers().unwrap(), [0, 1, 2]);
        assert!(matches!(
            without_orders.validate(),
            Err(CompanyError::InvalidRules(_))
        ));
        // Kaynak en az bir bölgede tanımlı olmalı.
        assert!(rejects(|r| {
            food(r).resource = Some("salt".to_owned());
        }));
    }

    #[test]
    fn a_resource_yield_has_limits() {
        let set = |yield_bps| {
            move |r: &mut CompanyRules| {
                marmara(r).insert("grain".to_owned(), ResourceRules { yield_bps });
            }
        };
        assert!(!rejects(set(0)), "0: bölgede yok");
        assert!(!rejects(set(MAX_YIELD_BPS)));
        assert!(rejects(set(MAX_YIELD_BPS + 1)));
    }

    #[test]
    fn the_chain_has_no_cycle() {
        assert!(rejects(|r| {
            farm(r).inputs = vec![InputRules {
                good: "food".to_owned(),
                amount_bps: 10_000,
            }];
            farm(r).orders = Some(OrderRules {
                spare_bps: 5_000,
                speed_bps: 2_500,
            });
            r.goods[0].trade = GoodTrade::Shipped(Shipping { freight: 15 });
        }));
    }

    #[test]
    fn input_amounts_have_limits() {
        assert!(rejects(|r| food(r).inputs[0].amount_bps = 0));
        assert!(rejects(|r| food(r).inputs[0].amount_bps = 1_000_001));
    }

    #[test]
    fn housing_is_not_fed_yet() {
        assert!(rejects(|r| r.goods[0].feeds = Some(FeedRules {
            supply: Feed::Housing,
            essentials_bps: None,
        })));
    }

    /// Isınmayı besleyen mal ve payı veriden okunur; pay sınırları tür
    /// tablosunda denetlenir.
    #[test]
    fn a_heating_share_comes_from_the_data() {
        let json = include_str!("../scenarios/food.json");
        let heating = json.replacen(
            "\"supply\": \"food\"",
            "\"supply\": \"heating\", \"essentials_bps\": 1500",
            1,
        );
        assert_ne!(heating, json);
        let rules = CompanyRules::from_json(&heating).unwrap();
        let types = facility_types(&rules).unwrap();
        assert_eq!(
            (types[0].feeds, types[0].essentials_bps),
            (Some(Feed::Heating), Some(1_500))
        );
        assert!(rejects(|r| {
            r.goods[0].feeds = Some(FeedRules {
                supply: Feed::Food,
                essentials_bps: Some(10_001),
            });
        }));
        let shipped = facility_types(&shipped()).unwrap();
        assert_eq!(shipped[0].essentials_bps, None, "gıdanın payı fiyatından");
    }

    /// Sepet malı ve payı veriden okunur (`"basket": { "share_bps": … }`); arz
    /// besleyen mal sepet malı olamaz, girdi olan mal da.
    #[test]
    fn a_basket_share_comes_from_the_data() {
        let json = include_str!("../scenarios/food.json");
        let basket = json.replacen(
            "\"feeds\": {\n        \"supply\": \"food\"\n      }",
            "\"basket\": { \"share_bps\": 1500 }",
            1,
        );
        assert_ne!(basket, json);
        let rules = CompanyRules::from_json(&basket).unwrap();
        let types = facility_types(&rules).unwrap();
        assert_eq!((types[0].feeds, types[0].basket_bps), (None, Some(1_500)));
        let shipped = facility_types(&shipped()).unwrap();
        assert_eq!((shipped[0].basket_bps, shipped[1].basket_bps), (None, None));
        let in_basket = Some(BasketRules { share_bps: 1_500 });
        assert!(
            rejects(|r| r.goods[0].basket = in_basket),
            "arz da besliyor"
        );
        assert!(rejects(|r| r.goods[1].basket = in_basket), "girdi olan mal");
        assert!(rejects(|r| {
            r.goods[0].feeds = None;
            r.goods[0].basket = Some(BasketRules { share_bps: 0 });
        }));
        let strict = basket.replacen("\"share_bps\": 1500", "\"share_bps\": 1500, \"x\": 1", 1);
        assert!(CompanyRules::from_json(&strict).is_err());
    }

    #[test]
    fn the_json_shape_is_strict() {
        let json = include_str!("../scenarios/food.json");
        let local = json.replacen("\"trade\": \"local\"", "\"trade\": \"near\"", 1);
        let extra = json.replacen("\"core_crew\": 0,", "\"core_crew\": 0, \"crew\": 1,", 1);
        let freight = json.replacen("\"freight\": 15", "\"freight\": 15, \"speed\": 1", 1);
        for (bad, from) in [(local, "local"), (extra, "core_crew\": 0"), (freight, "15")] {
            assert_ne!(bad, json, "{from}");
            assert!(CompanyRules::from_json(&bad).is_err(), "{from}");
        }
    }
}
