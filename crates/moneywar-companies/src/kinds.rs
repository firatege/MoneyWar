//! Tesis türleri: türün numarası ve tür tablosu.
//!
//! Bir türün numarası tür tablosundaki yeridir; bölgenin tesisleri bu sırayla
//! tutulur ve numara eşitlik kurasına girer (`choose::draw`). Bugünkü oyunu
//! birebir korumak için gönderilen kurallarda gıda tesisi 0, tarla (ham madde)
//! 1'dir. Tablo kuralların `goods`, `facilities` ve `regions` bölümlerinden
//! (`catalog`) kurulur.

use std::ops::Deref;

use moneywar_society::{Need, Region, Supply};
use serde::{Deserialize, Serialize};

use crate::{
    CompanyError, CompanyRules, OrderRules, catalog,
    math::{BPS, ratio, share},
    skills::Skills,
};

/// Bir girdinin bir birim çıktı başına en büyük miktarı (100 birim).
const MAX_AMOUNT_BPS: u64 = 1_000_000;

/// Tesisin türü: tür tablosundaki yeri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Kind(u16);

impl Kind {
    /// Gönderilen oyunun gıda tesisi (`scenarios/food.json`'da ilk tür).
    pub const FOOD: Self = Self(0);
    /// Gönderilen oyunun ham madde (tahıl) tesisi: tarla.
    pub const RAW: Self = Self(1);

    /// Tablodaki `at` yerindeki tür; tablo en çok 64 türlüdür.
    pub(crate) fn new(at: usize) -> Result<Self, CompanyError> {
        (u16::try_from(at).map(Self)).map_err(|_| CompanyError::InvalidRules("tür sayısı"))
    }

    /// `number` numaralı tür (testlerin elle kurduğu tablolar için).
    #[cfg(test)]
    pub(crate) const fn at(number: u16) -> Self {
        Self(number)
    }

    /// Kuranın karmasına giren sayı.
    pub const fn number(self) -> u64 {
        self.0 as u64
    }

    /// Tür tablosundaki yeri.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Bir türün girdisi: hangi mal, bir birim çıktı başına ne kadar (bps; 10.000 =
/// bir birim). Mal, onu üreten türün numarasıyla anılır (her malı tek tür üretir).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Input {
    pub good: Kind,
    pub amount_bps: u64,
}

impl Input {
    /// `miktar × value / 10.000`, yukarı yuvarlanır: `value` birim çıktı için
    /// gereken girdi ya da girdinin birim fiyatının bir birim çıktıya düşen kısmı.
    /// Tek birimlik girdide (10.000) `value`'nun kendisidir.
    pub(crate) fn scale(self, value: u64) -> Result<u64, CompanyError> {
        let wide = u128::from(value) * u128::from(self.amount_bps);
        u64::try_from(wide.div_ceil(u128::from(BPS))).map_err(|_| CompanyError::Overflow)
    }

    /// `stock` birim girdinin yettiği çıktı; aşağı yuvarlanır. Tek birimlik
    /// girdide `stock`'un kendisidir.
    pub(crate) fn allows(self, stock: u64) -> Result<u64, CompanyError> {
        match self.amount_bps {
            0 => Err(CompanyError::Inconsistent("girdi miktarı sıfır")),
            amount => ratio(stock, u64::from(BPS), amount),
        }
    }
}

/// Bir tüketim malının beslediği toplum arzı; haneler malı bu arzın ihtiyacıyla
/// alır. Hasat bağında (`yield_from`) arzın olaylı/olaysız oranı okunur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feed {
    Food,
    Heating,
    Housing,
}

impl Feed {
    /// Toplumun arz dizisindeki yeri.
    pub(crate) const fn supply(self) -> Supply {
        match self {
            Self::Food => Supply::Food,
            Self::Heating => Supply::Heating,
            Self::Housing => Supply::Housing,
        }
    }

    /// Hanelerin bu arzla karşılanan ihtiyacı; malın talebi bundan çıkar.
    pub(crate) const fn need(self) -> Need {
        match self {
            Self::Food => Need::Food,
            Self::Heating => Need::Heating,
            Self::Housing => Need::Housing,
        }
    }

    /// Kişi başı ihtiyaç, birim olarak (bps; 10.000 = bir birim): gıda ve
    /// konutta bir birim, ısınmada bölgenin soğukluğu. Toplumun ihtiyacıyla aynı
    /// oran (`moneywar-society` `needs::measure`: ısınma ⌈kişi × `cold_bps` /
    /// 10.000⌉). Malın temel ihtiyaçtaki kişi başı bedeli fiyat × bu orandır.
    pub(crate) const fn per_person_bps(self, cold_bps: u32) -> u64 {
        match self {
            Self::Food | Self::Housing => BPS as u64,
            Self::Heating => cold_bps as u64,
        }
    }
}

/// Tesisin çalıştırdığı iş türü (toplumun `Job`'u). 1. aşamada yalnız genel
/// kabul edilir; iş türü başına işçi havuzu 3. aşamanın işidir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    General,
    Technical,
    Professional,
    Craft,
}

/// Tesisin oyun başındaki boyu (bölgenin bütün talebine yeten tesise göre) ve
/// kendi dış girdi bedeli (normale göre).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Start {
    pub size_bps: u32,
    pub own_input_bps: u32,
}

#[cfg(test)]
impl Start {
    /// Tam boy, normal bedel.
    pub(crate) const FULL: Self = Self {
        size_bps: BPS,
        own_input_bps: BPS,
    };
}

/// Bir tesis türünün, kurallardan kurulan tanımı.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FacilityType {
    pub kind: Kind,
    /// Girdiler, sırasıyla; tesisin girdi stokları (`Plant.materials`) bu
    /// sıradadır. Ham tesisinde boştur. Bir mal listede en çok bir kez geçer.
    pub inputs: Vec<Input>,
    /// Bir işçinin normal bir ayda ürettiği; `land_bps` varsa bölgenin kaynak
    /// verimiyle çarpılır (işçi başına tam birime aşağı yuvarlanır).
    pub output_per_worker: u64,
    /// Kaynağın bölge sırasıyla verimi; kaynağa bağlı olmayan türde yok.
    pub land_bps: Option<[u32; Region::COUNT]>,
    /// Üretilen birim başına dış girdi (kuruş).
    pub outside_cost: u64,
    /// Tesisi ayakta tutan çekirdek kadro.
    pub core_crew: u64,
    /// Girdi siparişi; girdisiz türde sıfır.
    pub orders: OrderRules,
    /// Malın bir adım taşınma ücreti; yerel malda yok (taşınmaz).
    pub freight: Option<u64>,
    /// Malın beslediği toplum arzı; yalnız tüketim malında (malı hiçbir türün
    /// girdisi değil). Yoksa malın hane alıcısı yoktur.
    pub feeds: Option<Feed>,
    /// Bir birimin başlangıç fiyatı, temel ihtiyaç bedelinin payı olarak; yalnız
    /// arz besleyen malda. Yoksa fiyat maliyetten çıkar.
    pub essentials_bps: Option<u32>,
    /// Sepet malının payı: bir birimin başlangıç fiyatı, temel ihtiyaç dışındaki
    /// sepetin payı olarak. Varsa mal sepet malıdır (arz beslemez; haneler
    /// temel ihtiyaçtan sonra kalan parayla kişi başı bir birim alır).
    pub basket_bps: Option<u32>,
    /// Verimi (hasadı) bu arzın olaylı/olaysız oranından alır; yalnız girdisiz
    /// ya da kaynağa bağlı tür.
    pub yield_from: Option<Feed>,
    pub job: JobKind,
    /// İşlerin nitelikli payları (`skills`).
    pub skills: Skills,
    pub start: Start,
}

/// Hanelerin bir tüketim malını nasıl aldığı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Households {
    /// Hane alıcısı yok (girdi malı ya da arz beslemeyen, sepette olmayan mal).
    Nobody,
    /// Arzın ihtiyacı kadar, temel ihtiyaç parasıyla (`essentials_bps`).
    Need(Feed),
    /// Kişi başı bir birim, temel ihtiyaçtan sonra kalan parayla (`remaining_bps`).
    Basket,
}

/// Başlangıç fiyatını veren pay ve neyin payı olduğu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StartShare {
    /// Temel ihtiyaç bedelinin payı.
    Essentials(u32),
    /// Temel ihtiyaç dışındaki sepetin (`sepet − temel ihtiyaç`) payı.
    Basket(u32),
}

impl FacilityType {
    /// Hanelerin bu türün malını nasıl aldığı (tablo doğrulanmışsa arz besleyen
    /// mal sepet malı değildir).
    pub(crate) const fn households(&self) -> Households {
        match (self.feeds, self.basket_bps) {
            (Some(feed), _) => Households::Need(feed),
            (None, Some(_)) => Households::Basket,
            (None, None) => Households::Nobody,
        }
    }

    /// Başlangıç fiyatını veren pay; yoksa fiyat maliyetten çıkar.
    pub(crate) fn start_share(&self) -> Option<StartShare> {
        (self.essentials_bps.map(StartShare::Essentials))
            .or_else(|| self.basket_bps.map(StartShare::Basket))
    }

    /// Girdisi olmayan tür ham tesisidir (bugün tarla).
    pub(crate) fn is_raw(&self) -> bool {
        self.inputs.is_empty()
    }

    /// `good` malının girdi listesindeki yeri; bu tür onu kullanmıyorsa `None`.
    pub(crate) fn input_of(&self, good: Kind) -> Option<usize> {
        self.inputs.iter().position(|input| input.good == good)
    }

    /// Tür bu bölgede var mı: kaynağa bağlı türde kaynağın bölgedeki verimi
    /// sıfırdan büyükse; kaynaksız tür her bölgededir.
    pub(crate) fn is_present(&self, region: Region) -> bool {
        self.land_bps.is_none_or(|land| land[region.index()] > 0)
    }

    /// Bu türün bölgedeki kuralları: ortak kurallar, türün verimi (kaynağa bağlıysa
    /// bölgenin veriminde), dış girdisi, çekirdek kadrosu ve sipariş kuralı.
    /// Bölgede olmayan türde verim sıfırdır (tesisi hiç açılmaz).
    pub(crate) fn rules(
        &self,
        common: &CompanyRules,
        region: Region,
    ) -> Result<TypeRules, CompanyError> {
        let output = match self.land_bps {
            Some(land) => share(self.output_per_worker, land[region.index()])?,
            None => self.output_per_worker,
        };
        if output == 0 && self.is_present(region) {
            return Err(CompanyError::InvalidRules(
                "kaynak, işçi başına en az bir birim vermeli",
            ));
        }
        Ok(TypeRules {
            common: common.clone(),
            output_per_worker: output,
            input_cost: self.outside_cost,
            core_crew: self.core_crew,
            orders: self.orders,
            skills: self.skills,
        })
    }
}

/// Bir türün bir bölgedeki kuralları; ortak kurallara `Deref` ile ulaşılır.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypeRules {
    pub common: CompanyRules,
    /// Bir işçinin normal bir ayda bu bölgede ürettiği.
    pub output_per_worker: u64,
    /// Üretilen birim başına dış girdi (kuruş).
    pub input_cost: u64,
    pub core_crew: u64,
    pub orders: OrderRules,
    /// İşlerin nitelikli payları.
    pub skills: Skills,
}

impl Deref for TypeRules {
    type Target = CompanyRules;

    fn deref(&self) -> &CompanyRules {
        &self.common
    }
}

#[cfg(test)]
impl TypeRules {
    /// Gönderilen kuralların `kind` türü (toprak her bölgede normal).
    pub(crate) fn shipped(kind: Kind) -> Self {
        let rules = CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        Self::of(&rules, kind)
    }

    /// `rules` kurallarının `kind` türü, Marmara'da.
    pub(crate) fn of(rules: &CompanyRules, kind: Kind) -> Self {
        let types = Types::new(rules).unwrap();
        types
            .get(kind)
            .unwrap()
            .rules(rules, Region::Marmara)
            .unwrap()
    }

    /// Aynı tür kuralları, ortak kuralları `change` ile değişmiş.
    pub(crate) fn with_common(self, change: impl FnOnce(CompanyRules) -> CompanyRules) -> Self {
        Self {
            common: change(self.common),
            ..self
        }
    }
}

/// Tür tablosu; türler numara sırasıyla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Types(pub(crate) Vec<FacilityType>);

impl Types {
    /// Kuralların mal, tesis ve bölge tablolarından kurulan, doğrulanmış tablo.
    pub(crate) fn new(rules: &CompanyRules) -> Result<Self, CompanyError> {
        Self::from_list(catalog::facility_types(rules)?)
    }

    /// Elle kurulan tür tablosu (sonraki aşamaların türleri ve test fikstürleri
    /// için). Doğrulanır: numara listedeki yerdir; her girdi tablodaki başka bir
    /// türün malıdır ve bir türde en çok bir kez geçer; miktar 1–1.000.000 bps;
    /// zincir döngüsüzdür.
    pub(crate) fn from_list(list: Vec<FacilityType>) -> Result<Self, CompanyError> {
        let bad = CompanyError::InvalidRules;
        for (at, t) in list.iter().enumerate() {
            if t.kind.index() != at {
                return Err(bad("tür numarası tablodaki yeri olmalı"));
            }
            for (i, input) in t.inputs.iter().enumerate() {
                if input.good.index() >= list.len() || input.good == t.kind {
                    return Err(bad("girdi tablodaki başka bir türün malı olmalı"));
                }
                if !(1..=MAX_AMOUNT_BPS).contains(&input.amount_bps) {
                    return Err(bad("girdi miktarı 1–1.000.000 bps olmalı"));
                }
                if t.inputs[..i].iter().any(|other| other.good == input.good) {
                    return Err(bad("bir mal bir türde en çok bir kez girdi olur"));
                }
            }
        }
        let types = Self(list);
        types.layers()?;
        types.check_links()?;
        Ok(types)
    }

    /// Toplum bağı ve iş türü: arz besleyen mal tüketim malıdır (hiçbir türün
    /// girdisi değil) ve her arzı en çok bir mal besler; gıda ve ısınma
    /// beslenir, konut henüz beslenmez (stok modeli 3. aşamada). Temel
    /// ihtiyaçtaki pay yalnız arz besleyen malda, 1–10.000 bps; payların toplamı
    /// 10.000'i aşamaz (tam soğukta bile temel ihtiyaçtan büyük olmasın). Sepet
    /// malı arz beslemez ve girdi değildir; payı 1–10.000 bps, sepet payları
    /// toplamı 10.000'i aşamaz (temel ihtiyaç dışı sepetten büyük olmasın).
    /// Hasat bağı yalnız girdisiz ya da kaynağa bağlı türdedir. İş türü yalnız genel; başlangıç boyu
    /// 0'dan büyük ve en çok %100, kendi dış girdi bedeli en çok %200.
    fn check_links(&self) -> Result<(), CompanyError> {
        let bad = |reason| Err(CompanyError::InvalidRules(reason));
        for (at, t) in self.all().enumerate() {
            if t.job != JobKind::General {
                return bad("1. aşamada tesisler yalnız genel iş türü (general) çalıştırır");
            }
            if !(1..=BPS).contains(&t.start.size_bps) || t.start.own_input_bps > 2 * BPS {
                return bad(
                    "tesisin boyu 0'dan büyük ve en çok %100, dış girdi bedeli en çok %200 olmalı",
                );
            }
            if t.yield_from.is_some() && !t.is_raw() && t.land_bps.is_none() {
                return bad("hasat bağı (yield_from) yalnız girdisiz ya da kaynaklı tesiste olur");
            }
            if t.essentials_bps
                .is_some_and(|share| !(1..=BPS).contains(&share))
            {
                return bad("temel ihtiyaçtaki pay 1–10.000 bps olmalı");
            }
            if let Some(share) = t.basket_bps {
                if !(1..=BPS).contains(&share) {
                    return bad("sepetteki pay 1–10.000 bps olmalı");
                }
                if t.feeds.is_some() || self.is_input(t.kind) {
                    return bad("sepet malı arz beslemez ve hiçbir türün girdisi değildir");
                }
            }
            let Some(feed) = t.feeds else {
                if t.essentials_bps.is_some() {
                    return bad("temel ihtiyaçtaki pay yalnız arz besleyen malda olur");
                }
                continue;
            };
            if feed == Feed::Housing {
                return bad("konut henüz beslenmez (stok modeli 3. aşamada)");
            }
            if self.is_input(t.kind) {
                return bad("arz besleyen mal tüketim malı olmalı (hiçbir türün girdisi değil)");
            }
            if self.0[..at].iter().any(|other| other.feeds == Some(feed)) {
                return bad("bir toplum arzını en çok bir mal besler");
            }
        }
        let shares: u32 = self.all().filter_map(|t| t.essentials_bps).sum();
        if shares > BPS {
            return bad("arz besleyen malların temel ihtiyaçtaki payları toplamı en çok %100");
        }
        let basket: u32 = self.all().filter_map(|t| t.basket_bps).sum();
        if basket > BPS {
            return bad("sepet mallarının payları toplamı en çok %100 (temel ihtiyaç dışı sepet)");
        }
        Ok(())
    }

    /// Türün zincirdeki katmanı, tür numarasıyla: malı hiçbir türün girdisi
    /// olmayan tür (hanelere satan) 0; diğerleri, malını kullanan türlerin en
    /// büyük katmanı + 1. Döngü varsa hata.
    pub(crate) fn layers(&self) -> Result<Vec<usize>, CompanyError> {
        let count = self.0.len();
        let mut layers: Vec<Option<usize>> = vec![None; count];
        for _ in 0..=count {
            let next: Vec<Option<usize>> = (self.all())
                .map(|t| {
                    let users = self.all().filter(|u| u.input_of(t.kind).is_some());
                    users
                        .map(|u| layers[u.kind.index()].map(|layer| layer + 1))
                        .try_fold(0, |most, layer| layer.map(|layer| most.max(layer)))
                })
                .collect();
            if next == layers {
                break;
            }
            layers = next;
        }
        (layers.into_iter().collect::<Option<Vec<_>>>())
            .ok_or(CompanyError::InvalidRules("mal zinciri döngüsüz olmalı"))
    }

    /// Ayın iş sırası: türler katmanlarına göre (önce hanelere satanlar, sonra
    /// onların girdilerini üretenler, …), aynı katmanda tür numarasıyla. Bir tür,
    /// malını kullanan bütün türlerden sonra çalışır: satıcı, alıcılarının
    /// siparişini görmeden satamaz.
    pub(crate) fn work_order(&self) -> Result<Vec<Vec<Kind>>, CompanyError> {
        let layers = self.layers()?;
        let deepest = layers.iter().copied().max().unwrap_or(0);
        Ok((0..=deepest)
            .map(|layer| {
                (self.all())
                    .filter(|t| layers[t.kind.index()] == layer)
                    .map(|t| t.kind)
                    .collect()
            })
            .collect())
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = &FacilityType> {
        self.0.iter()
    }

    /// `good` malını girdi olarak kullanan bir tür var mı? Böyle mallar
    /// tesislere satılır (ticaret malı); diğerleri hanelere.
    pub(crate) fn is_input(&self, good: Kind) -> bool {
        self.all().any(|t| t.input_of(good).is_some())
    }

    /// Tür sayısı.
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn get(&self, kind: Kind) -> Result<&FacilityType, CompanyError> {
        (self.0.get(kind.index())).ok_or(CompanyError::Inconsistent("tür tabloda yok"))
    }
}

#[cfg(test)]
impl Types {
    /// Gönderilen kuralların tür tablosu (testler için).
    pub(crate) fn shipped() -> Self {
        let json = include_str!("../scenarios/food.json");
        Self::new(&CompanyRules::from_json(json).expect("gönderilen kurallar okunur"))
            .expect("gönderilen tür tablosu geçerli")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn shipped() -> CompanyRules {
        CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    /// Numara tablodaki yerdir; gıda 0, tarla 1. Kuranın karmasına bu girer.
    #[test]
    fn the_type_number_is_its_place_in_the_table() {
        let types = Types::new(&shipped()).unwrap();
        let kinds: Vec<Kind> = types.all().map(|t| t.kind).collect();
        assert_eq!(kinds, vec![Kind::FOOD, Kind::RAW]);
        for (at, t) in types.all().enumerate() {
            assert_eq!(t.kind.index(), at);
            assert_eq!(t.kind.number(), at as u64);
            assert_eq!(types.get(t.kind).unwrap(), t);
        }
        assert!(types.get(Kind(2)).is_err());
    }

    /// Gıda tesisi tarlanın malını kullanır; tarla girdisizdir, yani ham tesisidir.
    #[test]
    fn the_food_plant_uses_the_raw_good() {
        let types = Types::new(&shipped()).unwrap();
        let (food, raw) = (
            types.get(Kind::FOOD).unwrap(),
            types.get(Kind::RAW).unwrap(),
        );
        let grain = Input {
            good: Kind::RAW,
            amount_bps: 10_000,
        };
        assert_eq!((food.inputs.clone(), food.is_raw()), (vec![grain], false));
        assert_eq!((raw.inputs.clone(), raw.is_raw()), (vec![], true));
        assert_eq!(
            (food.input_of(Kind::RAW), food.input_of(Kind::FOOD)),
            (Some(0), None)
        );
        assert_eq!((food.outside_cost, raw.outside_cost), (328, 200));
        assert_eq!((food.core_crew, raw.core_crew), (6, 0));
    }

    /// Girdisiz, çekirdek kadrosuz, toprağa bağlı olmayan elle kurulmuş tür.
    pub(crate) fn plain(number: u16, inputs: &[(u16, u64)]) -> FacilityType {
        FacilityType {
            kind: Kind(number),
            inputs: (inputs.iter())
                .map(|(good, amount_bps)| Input {
                    good: Kind(*good),
                    amount_bps: *amount_bps,
                })
                .collect(),
            output_per_worker: 10,
            land_bps: None,
            outside_cost: 100,
            core_crew: 0,
            orders: OrderRules::default(),
            freight: None,
            feeds: None,
            essentials_bps: None,
            basket_bps: None,
            yield_from: None,
            job: JobKind::General,
            skills: Skills::default(),
            start: Start::FULL,
        }
    }

    /// Fırın (0) un ve tuz, değirmen (1) tahıl kullanır; tuz (2) ve tahıl (3)
    /// ham tesisidir. Katmanlar: fırın 0, değirmen ve tuz 1, tahıl 2.
    pub(crate) fn chain() -> Types {
        Types::from_list(vec![
            plain(0, &[(1, 10_000), (2, 5_000)]),
            plain(1, &[(3, 20_000)]),
            plain(2, &[]),
            plain(3, &[]),
        ])
        .unwrap()
    }

    /// Katman ve iş sırası zincirden çıkar: bir tür, malını kullanan bütün
    /// türlerden sonra çalışır. Bugünkü tabloda gıda, sonra tarla.
    #[test]
    fn the_work_order_follows_the_chain() {
        let shipped = Types::new(&shipped()).unwrap();
        assert_eq!(shipped.layers().unwrap(), [0, 1]);
        assert_eq!(shipped.work_order().unwrap(), [[Kind::FOOD], [Kind::RAW]]);
        assert!(shipped.is_input(Kind::RAW) && !shipped.is_input(Kind::FOOD));
        let chain = chain();
        assert_eq!(chain.layers().unwrap(), [0, 1, 1, 2]);
        let order = chain.work_order().unwrap();
        assert_eq!(
            order,
            [vec![Kind(0)], vec![Kind(1), Kind(2)], vec![Kind(3)]]
        );
        // Her türün katmanı, malını kullananlarınkinden büyüktür.
        let layers = chain.layers().unwrap();
        for t in chain.all() {
            for input in &t.inputs {
                assert!(layers[input.good.index()] > layers[t.kind.index()]);
            }
        }
    }

    /// Döngülü zincir, tabloda olmayan ya da kendi malı olan girdi, iki kez
    /// geçen mal, sıfır ya da çok büyük miktar ve yanlış numara reddedilir.
    #[test]
    fn bad_type_tables_are_rejected() {
        let rejected = |list: Vec<FacilityType>| Types::from_list(list).is_err();
        assert!(rejected(vec![
            plain(0, &[(1, 10_000)]),
            plain(1, &[(0, 10_000)])
        ]));
        let three = vec![
            plain(0, &[(1, 10_000)]),
            plain(1, &[(2, 10_000)]),
            plain(2, &[(1, 10_000)]),
        ];
        assert!(rejected(three));
        assert!(rejected(vec![plain(0, &[(5, 10_000)])]));
        assert!(rejected(vec![plain(0, &[(0, 10_000)])]));
        assert!(rejected(vec![plain(0, &[(1, 1), (1, 1)]), plain(1, &[])]));
        assert!(rejected(vec![plain(0, &[(1, 0)]), plain(1, &[])]));
        assert!(rejected(vec![plain(0, &[(1, 1_000_001)]), plain(1, &[])]));
        assert!(rejected(vec![plain(1, &[])]));
        assert!(!rejected(vec![plain(0, &[(1, 1_000_000)]), plain(1, &[])]));
        assert!(Types::from_list(Vec::new()).is_ok_and(|t| t.work_order().is_ok()));
    }

    /// Toplum bağı ve iş türü tablodan okunur: gönderilen tabloda gıda tesisi
    /// gıda arzını besler, tarlanın hasadı gıda arzına bağlıdır, ikisi de genel
    /// işçi çalıştırır. Genel dışı iş türü, gıda dışı arz, girdili tesiste hasat
    /// bağı ve sınır dışı başlangıç reddedilir.
    #[test]
    fn society_links_come_from_the_table() {
        let types = Types::new(&shipped()).unwrap();
        let (food, raw) = (
            types.get(Kind::FOOD).unwrap(),
            types.get(Kind::RAW).unwrap(),
        );
        assert_eq!((food.feeds, food.yield_from), (Some(Feed::Food), None));
        assert_eq!((raw.feeds, raw.yield_from), (None, Some(Feed::Food)));
        assert_eq!((food.job, raw.job), (JobKind::General, JobKind::General));
        assert_eq!((food.start, raw.start), (Start::FULL, Start::FULL));
        assert_eq!(Feed::Food.supply(), Supply::Food);
        assert_eq!(Feed::Food.need(), Need::Food);
        assert_eq!(Feed::Heating.need(), Need::Heating);
        let table = |change: fn(&mut Vec<FacilityType>)| {
            let mut list = vec![plain(0, &[(1, 10_000)]), plain(1, &[])];
            change(&mut list);
            Types::from_list(list)
        };
        assert!(
            table(|_| {}).is_ok(),
            "arz beslemeyen tüketim malı olabilir"
        );
        assert!(table(|l| l[0].feeds = Some(Feed::Food)).is_ok());
        assert!(table(|l| l[1].yield_from = Some(Feed::Heating)).is_ok());
        assert!(table(|l| l[0].feeds = Some(Feed::Heating)).is_ok());
        let rejected: [fn(&mut Vec<FacilityType>); 7] = [
            |l| l[0].job = JobKind::Technical,
            |l| l[1].job = JobKind::Craft,
            |l| l[0].feeds = Some(Feed::Housing),
            |l| l[1].feeds = Some(Feed::Food),
            |l| l[0].yield_from = Some(Feed::Food),
            |l| l[0].start.size_bps = 0,
            |l| l[1].start.own_input_bps = 20_001,
        ];
        for (i, change) in rejected.into_iter().enumerate() {
            assert!(table(change).is_err(), "#{i}");
        }
    }

    /// Kaynağa bağlı, girdili tür (gübre kullanan tarla) hasat bağı taşıyabilir;
    /// kaynaksız girdili tür taşıyamaz.
    #[test]
    fn a_resource_type_with_inputs_may_follow_a_harvest() {
        let table = |land: bool| {
            let mut farm = plain(1, &[(2, 2_000)]);
            farm.land_bps = land.then_some([10_000; Region::COUNT]);
            farm.yield_from = Some(Feed::Food);
            Types::from_list(vec![plain(0, &[(1, 10_000)]), farm, plain(2, &[])])
        };
        let types = table(true).unwrap();
        assert_eq!(types.layers().unwrap(), [0, 1, 2]);
        assert!(table(false).is_err());
    }

    /// Isınma da beslenebilir: gıda ve ısınma aynı tabloda, iki ayrı tüketim
    /// malı. Malın temel ihtiyaçtaki payı (`essentials_bps`) yalnız arz besleyen
    /// malda olur, 1–10.000 bps'tir ve bütün payların toplamı 10.000'i aşamaz.
    #[test]
    fn heating_is_fed_and_shares_are_checked() {
        let table = |change: fn(&mut Vec<FacilityType>)| {
            let mut list = vec![
                plain(0, &[(1, 10_000)]),
                plain(1, &[]),
                plain(2, &[(3, 15_000)]),
                plain(3, &[]),
            ];
            list[0].feeds = Some(Feed::Food);
            list[2].feeds = Some(Feed::Heating);
            change(&mut list);
            Types::from_list(list)
        };
        assert!(table(|_| {}).is_ok());
        assert!(table(|l| l[2].essentials_bps = Some(1_200)).is_ok());
        assert!(table(|l| l[2].essentials_bps = Some(10_000)).is_ok());
        let both = |l: &mut Vec<FacilityType>| {
            l[0].essentials_bps = Some(6_000);
            l[2].essentials_bps = Some(4_000);
        };
        assert!(table(both).is_ok(), "toplam tam %100");
        let rejected: [fn(&mut Vec<FacilityType>); 5] = [
            |l| l[2].essentials_bps = Some(0),
            |l| l[2].essentials_bps = Some(10_001),
            |l| l[1].essentials_bps = Some(1_000),
            |l| {
                l[0].essentials_bps = Some(6_000);
                l[2].essentials_bps = Some(4_001);
            },
            |l| l[2].feeds = Some(Feed::Food),
        ];
        for (i, change) in rejected.into_iter().enumerate() {
            assert!(table(change).is_err(), "#{i}");
        }
    }

    /// Sepet malı: hanelere satan, arz beslemeyen tüketim malı; payı 1–10.000
    /// bps ve sepet mallarının payları toplamı en çok 10.000 (temel ihtiyaç
    /// dışındaki sepeti aşmasın). Girdi olan malda, arz besleyen malda ve sınır
    /// dışı payda reddedilir. Payları temel ihtiyaç paylarından ayrı sayılır.
    #[test]
    fn basket_goods_are_checked() {
        let table = |change: fn(&mut Vec<FacilityType>)| {
            let mut list = vec![
                plain(0, &[(1, 10_000)]),
                plain(1, &[]),
                plain(2, &[(1, 5_000)]),
                plain(3, &[(1, 2_000)]),
            ];
            list[0].feeds = Some(Feed::Food);
            list[0].essentials_bps = Some(9_000);
            list[2].basket_bps = Some(4_000);
            change(&mut list);
            Types::from_list(list)
        };
        assert!(table(|_| {}).is_ok());
        assert!(
            table(|l| l[3].basket_bps = Some(6_000)).is_ok(),
            "toplam tam %100"
        );
        let rejected: [fn(&mut Vec<FacilityType>); 6] = [
            |l| l[3].basket_bps = Some(6_001),
            |l| l[2].basket_bps = Some(0),
            |l| l[2].basket_bps = Some(10_001),
            |l| l[1].basket_bps = Some(1_000),
            |l| l[0].basket_bps = Some(1_000),
            |l| l[2].essentials_bps = Some(1_000),
        ];
        for (i, change) in rejected.into_iter().enumerate() {
            assert!(table(change).is_err(), "#{i}");
        }
        let types = table(|_| {}).unwrap();
        let buyers: Vec<Households> = types.all().map(FacilityType::households).collect();
        assert_eq!(
            buyers,
            [
                Households::Need(Feed::Food),
                Households::Nobody,
                Households::Basket,
                Households::Nobody
            ]
        );
    }

    /// Miktar bps'tir: çıktı başına girdi yukarı, girdinin yettiği çıktı aşağı
    /// yuvarlanır; tek birimde ikisi de sayının kendisidir.
    #[test]
    fn input_amounts_round_against_the_plant() {
        let half = Input {
            good: Kind::RAW,
            amount_bps: 5_000,
        };
        let one = Input {
            amount_bps: 10_000,
            ..half
        };
        let odd = Input {
            amount_bps: 15_000,
            ..half
        };
        assert_eq!((half.scale(3).unwrap(), half.allows(3).unwrap()), (2, 6));
        assert_eq!((one.scale(7).unwrap(), one.allows(7).unwrap()), (7, 7));
        assert_eq!((odd.scale(3).unwrap(), odd.allows(4).unwrap()), (5, 2));
        let none = Input {
            amount_bps: 0,
            ..half
        };
        assert!(none.allows(1).is_err());
        assert!(odd.scale(u64::MAX).is_err());
    }

    /// Türün kuralları: ortak kurallar ve türün sayıları; tarlada verim
    /// toprakla çarpılır, dış girdi ham maddenin, çekirdek kadro ve sipariş sıfır.
    #[test]
    fn each_type_gets_its_own_rule_copy() {
        let land = [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500];
        let rules = shipped().with_land("grain", land);
        let types = Types::new(&rules).unwrap();
        let food = types.get(Kind::FOOD).unwrap();
        let raw = types.get(Kind::RAW).unwrap();
        for region in Region::ALL {
            let f = food.rules(&rules, region).unwrap();
            assert_eq!(
                (f.output_per_worker, f.input_cost, f.core_crew),
                (28, 328, 6)
            );
            let orders = (f.orders.spare_bps, f.orders.speed_bps);
            assert_eq!((orders, &f.common), ((5_000, 2_500), &rules));
            let r = raw.rules(&rules, region).unwrap();
            let bps = u64::from(land[region.index()]);
            assert_eq!(r.output_per_worker, 56 * bps / 10_000);
            assert_eq!((r.input_cost, r.core_crew), (200, 0));
            assert_eq!((r.orders, &r.common), (OrderRules::default(), &rules));
        }
        // Verim türün tablosundadır: aynı tür, kuralları değişse de eski toprağı
        // kullanır; tablo yeniden kurulunca sıfır birim reddedilir.
        let barren = rules.clone().with_land("grain", [1; Region::COUNT]);
        assert!(raw.rules(&barren, Region::Ege).is_ok());
        let types = Types::new(&barren).unwrap();
        assert!(
            types
                .get(Kind::RAW)
                .unwrap()
                .rules(&barren, Region::Ege)
                .is_err(),
            "işçi başına sıfır birim"
        );
    }

    /// Kaynağı bölgede olmayan (verim 0) tür orada yoktur: kuralı işçi başına
    /// sıfır birimle kurulur ve tesisi hiç açılmaz. Kaynağı olan bölgede sıfıra
    /// yuvarlanan verim yine hatadır; kaynaksız tür her bölgede vardır.
    #[test]
    fn an_absent_resource_gives_an_absent_type() {
        let mut land = [10_000; Region::COUNT];
        land[Region::Ege.index()] = 0;
        land[Region::Akdeniz.index()] = 1;
        let rules = shipped().with_land("grain", land);
        let types = Types::new(&rules).unwrap();
        let raw = types.get(Kind::RAW).unwrap();
        assert!(
            raw.rules(&rules, Region::Akdeniz).is_err(),
            "Akdeniz: işçi başına sıfır birim"
        );
        assert!(!raw.is_present(Region::Ege) && raw.is_present(Region::Marmara));
        assert_eq!(raw.rules(&rules, Region::Ege).unwrap().output_per_worker, 0);
        let food = types.get(Kind::FOOD).unwrap();
        assert!(Region::ALL.into_iter().all(|r| food.is_present(r)));
    }
}
