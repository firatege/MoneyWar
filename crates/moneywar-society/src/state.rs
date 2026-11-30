//! Simülasyonun durumu: her bölge için sabit sayıda nüfus grubu.

use serde::{Serialize, Serializer};

use crate::{
    Region, Scenario, SocietyError,
    effects::Conditions,
    income,
    input::MonthInput,
    labor::{Labor, LaborCarry},
    math::{BPS, MIDDLE, split},
    migration::Prospects,
    needs,
    scenario::RegionScenario,
    wellbeing::{WellbeingState, wanted_extra},
};

/// Tek tek izlenen çocuk yaşı sayısı (0–14).
pub const CHILD_AGES: usize = 15;

/// Tek tek izlenen yetişkin yaşı sayısı (15–64).
pub const ADULT_AGES: usize = 50;

/// Eğitim düzeyleri: temel, lise, yükseköğretim.
pub const EDUCATIONS: usize = 3;

/// Bir bölgenin üst nüfus sınırı. Hesapların taşmamasını garanti eder.
pub const MAX_REGION_POPULATION: u64 = 1_000_000_000;

/// Bir bölgenin nüfusu: 68 grup.
///
/// Kuşaklar yılda bir kez bir sonraki yaşa kayar. `children[i]` ve
/// `adults[i]`, o yıl içinde `i` ve `15 + i` yaşına girenlerdir. Bu yüzden
/// yılın başında `children[0]` ve `adults[0]` boştur; ilki yıl içindeki
/// doğumlarla, ikincisi `turning_15`'ten gelenlerle dolar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct People {
    pub children: [u64; CHILD_AGES],
    /// Bu yıl 15 olacaklar; yıl içinde ay ay yetişkinliğe geçer. Çocuk sayılır.
    pub turning_15: u64,
    #[serde(serialize_with = "as_slice")]
    pub adults: [u64; ADULT_AGES],
    /// Bu yıl 65 olacaklar; yıl içinde ay ay emekli olur. Yetişkin sayılır.
    pub turning_65: u64,
    /// 65 yaş ve üstü. Tek grup olduğu için kesin yaş bilinmez.
    pub elderly: u64,
}

/// `serde` 32'den uzun dizileri kendiliğinden yazamaz.
fn as_slice<S: Serializer>(ages: &[u64; ADULT_AGES], serializer: S) -> Result<S::Ok, S::Error> {
    ages.as_slice().serialize(serializer)
}

impl People {
    /// 0–14 yaş.
    pub fn children_total(&self) -> u64 {
        self.children.iter().sum::<u64>() + self.turning_15
    }

    /// 15–64 yaş.
    pub fn adults_total(&self) -> u64 {
        self.adults.iter().sum::<u64>() + self.turning_65
    }

    pub fn total(&self) -> u64 {
        self.children_total() + self.adults_total() + self.elderly
    }

    fn from_scenario(s: &RegionScenario) -> Self {
        let children: [u64; CHILD_AGES] = split(s.children, &[1; CHILD_AGES], MIDDLE);
        let steps = ADULT_AGES as u64 - 1;
        let (young, old) = (
            u64::from(s.adult_ages.youngest_weight),
            u64::from(s.adult_ages.oldest_weight),
        );
        let weights: [u64; ADULT_AGES] =
            std::array::from_fn(|i| young * (steps - i as u64) + old * i as u64);
        let adults = split(s.adults, &weights, MIDDLE);
        // Yıl başı: ilk yaş boş, en büyük kuşak bekleme grubunda.
        Self {
            children: shift_in(&children, 0),
            turning_15: children[CHILD_AGES - 1],
            adults: shift_in(&adults, 0),
            turning_65: adults[ADULT_AGES - 1],
            elderly: s.elderly,
        }
    }
}

impl RegionState {
    /// Refah ve geçmiş koşullar, ilk ayın koşullarıyla başlar.
    fn start(people: People, labor: Labor, input: &MonthInput, region: Region) -> Self {
        let input = &input.regions[region.index()];
        let participation = input.economy.participation_bps;
        let income = income::calculate(&people, &labor, &input.economy, 0);
        let access = needs::measure(&people, &labor, &income, &input.living, &participation, 0);
        let wanted = wanted_extra(&people, &income, &input.living);
        Self {
            carry: Carry::default(),
            labor_carry: LaborCarry::default(),
            participation,
            education_level_bps: BPS,
            wellbeing: WellbeingState::start(&access, &wanted),
            conditions: Conditions::start(&access),
            prospects: Prospects::start(&labor, &input.economy, &access),
            people,
            labor,
        }
    }
}

/// Her kuşağı bir yaş büyütür; en büyük kuşak dizinin dışına çıkar.
pub(crate) fn shift_in<T: Copy, const N: usize>(ages: &[T; N], first: T) -> [T; N] {
    std::array::from_fn(|i| if i == 0 { first } else { ages[i - 1] })
}

/// Her oran için sonraki aya taşınan kesirler.
///
/// Ölüm kesirleri yaş yaş değil, grup başına tutulur: her yaşın kesri aynı
/// anda dolsaydı yuvarlama yapay ölüm dalgaları yaratırdı.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Carry {
    pub births: u32,
    /// Temel ve ek ölümler.
    pub child_deaths: [u32; 2],
    pub adult_deaths: [u32; 2],
    pub elderly_deaths: [u32; 2],
    pub postponed: Postponed,
}

/// Ertelenen doğumlar ve kesirleri.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Postponed {
    pub count: u64,
    pub lost_carry: u32,
    pub added_carry: u32,
    pub recovered_carry: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct RegionState {
    pub people: People,
    pub carry: Carry,
    pub labor: Labor,
    pub labor_carry: LaborCarry,
    /// Başlangıçtaki katılım hedefi; iş karşılaması buna göre ölçülür.
    pub participation: [u32; EDUCATIONS],
    /// Yeni yetişkinlerin eğitimini belirler (10.000 = normal).
    pub education_level_bps: u32,
    pub wellbeing: WellbeingState,
    /// Dosya büyümesin diye JSON'a yazılmaz.
    #[serde(skip)]
    pub conditions: Conditions,
    /// Göç puanları; bunlar da JSON'a yazılmaz.
    #[serde(skip)]
    pub prospects: Prospects,
}

/// Bütün toplumun belirli bir aydaki durumu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct State {
    /// Başlangıçtan beri geçen ay.
    pub(crate) month: u32,
    pub(crate) regions: [RegionState; Region::COUNT],
}

impl State {
    /// Senaryonun başlangıç durumu.
    pub fn new(scenario: &Scenario) -> Result<Self, SocietyError> {
        scenario.validate()?;
        let mut labor: [Labor; Region::COUNT] = Default::default();
        for region in Region::ALL {
            labor[region.index()] = scenario.region(region).starting_labor(region.name())?;
        }
        let input = scenario.input(0);
        Ok(Self {
            month: 0,
            regions: Region::ALL.map(|region| {
                let people = People::from_scenario(scenario.region(region));
                RegionState::start(people, labor[region.index()].clone(), &input, region)
            }),
        })
    }

    pub fn month(&self) -> u32 {
        self.month
    }

    pub fn region(&self, region: Region) -> &People {
        &self.regions[region.index()].people
    }

    pub fn labor(&self, region: Region) -> &Labor {
        &self.regions[region.index()].labor
    }

    /// Refah puanı, baz puan (10.000 = tam).
    pub fn wellbeing(&self, region: Region) -> u32 {
        self.regions[region.index()].wellbeing.score
    }

    /// Eğitim seviyesi, baz puan (10.000 = normal).
    pub fn education_level(&self, region: Region) -> u32 {
        self.regions[region.index()].education_level_bps
    }

    /// Bütün bölgelerin toplam nüfusu.
    pub fn total(&self) -> u64 {
        self.regions.iter().map(|r| r.people.total()).sum()
    }
}
