//! Şirketlerin ve bölgedeki ham maddenin durumu.

use serde::Serialize;

use crate::{
    CompanyError, CompanyRules, Kind,
    kinds::TypeRules,
    math::{BPS, add, mul, ratio, share},
};

/// Büyüme kararının baktığı kâr geçmişi.
pub(crate) const PROFIT_MONTHS: usize = 12;

/// Yapımı süren, parası ödenmiş iş yerleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Project {
    pub places: u64,
    pub months_left: u32,
    /// Parasını ödeyen firma: biten seviyeler onundur. `None`: tesisin kendi
    /// kasasıyla; biten seviyeler bağımsızdır.
    pub firm: Option<usize>,
    /// Parasını devlet ödedi: biten seviyeler kamunundur (`firm` yoktur).
    #[serde(default, skip_serializing_if = "is_false")]
    pub public: bool,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
pub(crate) const fn is_false(value: &bool) -> bool {
    !*value
}

/// Koşulun üst üste kaç aydır sürdüğü.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Streaks {
    pub short_staff: u32,
    pub extra_staff: u32,
    pub loss: u32,
    /// İşlerin yeterince dolmadığı ve neredeyse hepsinin dolduğu aylar.
    pub unfilled: u32,
    pub filled: u32,
    pub busy: u32,
    pub idle: u32,
    /// Kapalı tesisin yeniden kurulmasının kârlı göründüğü ve kimsenin
    /// kurmadığı aylar (`found`).
    pub waiting: u32,
    /// Girdisi (ya da hasadı) kısıldığı için işlerini girdinin yettiğine
    /// indirmiş tesisin arka arkaya ayları (0: kısıtsız; `plan::input_limit`).
    pub limited: u32,
    /// Kısıt bittikten sonra, işleri talebin istediğine (`needed`, bant içinde)
    /// dönene kadarki aylar (0: yeniden başlamıyor). Bu sürede de yeniden başlama
    /// yedeği tutulur (`month::reserves`).
    pub restarting: u32,
    /// Son "işler dolu" indirimi; kadro onun altına düşerse indirim geri alınır.
    pub cut: Option<Cut>,
}

/// "İşler dolu" indirimi: o ayki kadro, indirimden önceki prim ve geri
/// alınıp alınmadığı. Geri alınmışsa kadro o sayıya dönene dek yeniden
/// indirilmez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct Cut {
    pub staff: u64,
    pub from_bps: u32,
    pub undone: bool,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// Ay sonundaki durum; para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Company {
    pub cash: u64,
    /// Gelecek ay satılabilecek mal.
    pub stock: u64,
    /// Açtığı işler; hepsi dolu olmayabilir.
    pub jobs: u64,
    /// Genel işçiler.
    pub staff: u64,
    /// Dolu nitelikli işler (`skills`); işleri hep genel olan türde sıfır.
    #[serde(skip_serializing_if = "is_zero")]
    pub skilled: u64,
    /// İş yerleri; iş sayısının üst sınırı. Her zaman `level_places`'in tam katıdır.
    pub capacity: u64,
    /// Bir seviyenin iş yeri; tesis kurulurken bir kez belirlenir, sonra değişmez.
    /// Büyüme ve küçülme tam seviyedir. Gıda ve ham madde tesisinde aynı kuralla
    /// (`level_bps`) belirlenir.
    pub level_places: u64,
    pub project: Option<Project>,
    pub price: u64,
    /// Beklenen aylık talep.
    pub expected_demand: u64,
    /// Beklenen verim, normale göre.
    pub expected_yield_bps: u64,
    /// Açılan işlerin dolması beklenen kısmı. Normal ayrılmalar yüzünden
    /// bütün işler aynı anda dolmaz.
    pub expected_fill_bps: u64,
    /// Diğer genel işlerin maaşından ne kadar fazla ödüyor?
    pub premium_bps: u32,
    /// İşten işe geçişin bir sonraki aya kalan kesri.
    pub(crate) move_carry: u64,
    /// İşçi payının bir sonraki aya kalan, bir kişiden az kısmı.
    pub(crate) staff_part: u64,
    pub(crate) streaks: Streaks,
    /// Son ayların kârı; en yeni ay başta.
    pub(crate) profits: [i64; PROFIT_MONTHS],
    /// Ay sonunda büyümek istediği iş yerleri (bir büyüme adımı). Firmalar o ay
    /// bu adımı parasını ödeyerek kurdurabilir; kimse kurdurmazsa tesis gelecek
    /// ay kendi kasasıyla büyür (kasası yetiyorsa).
    pub wanted: Option<u64>,
    /// Bir firmanın ödediği, gelecek ay başlayacak yapımın parası.
    pub(crate) grant: Option<Grant>,
    /// Kapalı tesisi yeniden kuranların getirdiği, gelecek ay başlayacak ilk
    /// adımın parası (`found`).
    pub(crate) founding: Option<Founding>,
    /// Devletin ödediği, gelecek ay başlayacak yapımın parası (`state::public`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) public_grant: Option<PublicGrant>,
}

/// Devletin bir tesisin büyüme adımı için hazineden ödediği para. Biten
/// seviyeler kamunundur; kullanılmayan kısmı hazineye döner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PublicGrant {
    pub places: u64,
    pub money: u64,
}

/// Kapalı tesisin yeniden kurulması: ilk büyüme adımının iş yerleri ve
/// kuranların getirdiği para (yapım + açılış kasası). `firm` yoksa kuranlar
/// bağımsızdır ve para dışarıdan gelir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Founding {
    pub places: u64,
    pub money: u64,
    pub firm: Option<usize>,
}

/// Firmanın bir tesisin büyüme adımı için ödediği para. Kullanılmayan kısmı
/// yalnız bu firmaya döner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Grant {
    pub places: u64,
    pub money: u64,
    pub firm: usize,
}

/// Tesisin elindeki bir girdi malı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Materials {
    /// Gelecek ay kullanılabilecek miktar.
    pub stock: u64,
    /// En son alımın birim maliyeti.
    pub cost: u64,
}

/// Bir bölgenin tesisi: gıda tesisi ya da ham madde tesisi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plant {
    /// Tesisin türü (tür tablosundaki yeri).
    pub kind: Kind,
    pub company: Company,
    /// Girdi başına stok ve maliyet, türün girdi sırasıyla (`FacilityType::inputs`).
    /// Girdisi olmayan türde (ham madde tesisi) boştur.
    pub materials: Vec<Materials>,
    /// Gerçekten ödenen dış girdi bedeli, normale göre: tesisin kendi bedeli ×
    /// seviye ağırlıklı firma verimi (`Holdings::blended_bps`). Bütün seviyeler
    /// bağımsızken `base_input_bps`'dir.
    pub input_bps: u32,
    /// Tesisin kendi dış girdi bedeli, firma verimi uygulanmadan. Fiyat buna
    /// göre kurulur: firma verimi fiyatı düşürmez, tesisin kârı olur.
    pub base_input_bps: u32,
}

/// Bir bölgenin tesisleri ve ortak hesabı. Tesisler tür numarası sırasıyladır ve
/// her türden en çok bir tesis vardır; sahiplik defterleri de bu sıradadır.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Local {
    pub facilities: Vec<Plant>,
    /// Maaş hesabı: hanelere ödenen − bütün işverenlerin borcu.
    pub pay_balance: i64,
}

impl Local {
    /// Tesisler tür numarası sırasıyla, her türden en çok bir tane olmalı.
    pub(crate) fn new(facilities: Vec<Plant>, pay_balance: i64) -> Result<Self, CompanyError> {
        if !(facilities.windows(2)).all(|pair| pair[0].kind < pair[1].kind) {
            return Err(CompanyError::Inconsistent(
                "bölgede her türden en çok bir tesis, tür sırasıyla olmalı",
            ));
        }
        Ok(Self {
            facilities,
            pay_balance,
        })
    }

    /// Bütün tesislerin işçileri, tesis sırasıyla.
    pub(crate) fn staff(&self) -> Vec<u64> {
        self.facilities().map(|plant| plant.company.staff).collect()
    }

    /// Bölgenin bütün tesisleri, sahiplik defterlerinin sırasıyla.
    pub(crate) fn facilities(&self) -> impl Iterator<Item = &Plant> + Clone {
        self.facilities.iter()
    }

    /// `at` sıradaki tesis.
    pub(crate) fn facility(&self, at: usize) -> Option<&Plant> {
        self.facilities.get(at)
    }

    /// `kind` türünden tesisin sırası; bölgede yoksa `None`.
    pub(crate) fn position(&self, kind: Kind) -> Option<usize> {
        self.facilities.iter().position(|plant| plant.kind == kind)
    }

    /// `kind` türünden tesis; bölgede yoksa `None`.
    pub(crate) fn of(&self, kind: Kind) -> Option<&Plant> {
        self.position(kind).and_then(|at| self.facility(at))
    }

    /// Aynı sırayla ve aynı türlerle yenilenmiş tesisler.
    pub(crate) fn with_facilities(self, facilities: Vec<Plant>) -> Result<Self, CompanyError> {
        let same = facilities.len() == self.facilities.len()
            && (facilities.iter().zip(&self.facilities)).all(|(a, b)| a.kind == b.kind);
        if !same {
            return Err(CompanyError::Inconsistent("tesis sayısı ya da türü farklı"));
        }
        Ok(Self { facilities, ..self })
    }
}

impl Company {
    /// Bitmemiş iş yerleri dahil.
    pub(crate) fn planned_capacity(&self) -> Result<u64, CompanyError> {
        add(self.capacity, self.project.map_or(0, |p| p.places))
    }

    /// Seviye sayısı: `capacity / level_places`.
    ///
    /// # Errors
    ///
    /// Seviye boyu sıfırsa ya da kapasite tam seviye değilse.
    pub fn levels(&self) -> Result<u64, CompanyError> {
        match self.capacity.checked_rem(self.level_places) {
            Some(0) => Ok(self.capacity / self.level_places),
            _ => Err(CompanyError::Inconsistent("kapasite tam seviye değil")),
        }
    }

    /// Bütün işler doluyken yedek para hedefi.
    pub(crate) fn reserve(jobs: u64, wage: u64, rules: &CompanyRules) -> Result<u64, CompanyError> {
        mul(mul(jobs, wage)?, u64::from(rules.reserve_months))
    }

    /// Kapalı mı: seviyesi yok ve yapımı da yok. Kapalı tesisin işi, siparişi,
    /// satışı ve alımı olmaz; fiyatı yalnız yerel alıcıların girdi bütçesinin
    /// dayanağıdır (kapanıştaki son fiyat ya da kurulmadıysa ülke dayanağı).
    pub fn is_closed(&self) -> bool {
        self.capacity == 0 && self.project.is_none()
    }

    /// Durmuş mu: açık ama işçisi ve işi yok (parası bir maaşa yetmedi). Durmuş
    /// tesis her ay küçülür; seviyeleri satılmaz, kurdurma hedefi değildir.
    pub fn is_stopped(&self) -> bool {
        self.capacity > 0 && self.staff == 0 && self.jobs == 0
    }

    /// Bu ay yazılan yeniden kuruluş (yapımı gelecek ay başlar).
    pub fn founding(&self) -> Option<Founding> {
        self.founding
    }

    /// Zarar ederken kasası da yedeğin yarısının altına indi mi?
    pub(crate) fn is_short_of_cash(
        &self,
        wage: u64,
        rules: &CompanyRules,
    ) -> Result<bool, CompanyError> {
        Ok(self.cash < Self::reserve(self.jobs, wage, rules)? / 2)
    }
}

/// Kadro tam çalışırken bir birim malın maliyeti. Satış düşünce artmaz;
/// böylece satış düştü diye fiyat yükselmez.
pub(crate) fn unit_cost(
    wage: u64,
    input_cost: u64,
    yield_bps: u64,
    rules: &TypeRules,
) -> Result<u64, CompanyError> {
    let output = mul(rules.output_per_worker, yield_bps)?;
    let labor = mul(wage, u64::from(BPS))?;
    if output == 0 {
        return Err(CompanyError::Inconsistent("beklenen verim sıfır"));
    }
    add(labor.div_ceil(output), input_cost)
}

/// Çekirdek kadronun bir birim mala düşen maaşı. Az satan tesiste büyüktür;
/// küçük tesisin malı bu yüzden pahalıya gelir.
pub(crate) fn core_cost(wage: u64, demand: u64, rules: &TypeRules) -> Result<u64, CompanyError> {
    Ok(mul(wage, rules.core_crew)?.div_ceil(demand.max(1)))
}

/// Maliyet ve normal kâr payı.
pub(crate) fn normal_price(cost: u64, rules: &CompanyRules) -> Result<u64, CompanyError> {
    add(cost, share(cost, rules.normal_margin_bps)?)
}

/// Dolu işlerin payı; kurallardaki alt sınırın altında sayılmaz.
pub(crate) fn fill_rate(staff: u64, jobs: u64, rules: &CompanyRules) -> Result<u64, CompanyError> {
    let full = u64::from(BPS);
    let filled = match jobs {
        0 => full,
        _ => ratio(staff, full, jobs)?,
    };
    Ok(filled.clamp(u64::from(rules.min_fill_bps), full))
}

/// Bu kadar işçi çalıştırmak için açılması gereken iş.
pub(crate) fn jobs_for(workers: u64, fill_bps: u64) -> Result<u64, CompanyError> {
    match fill_bps {
        0 => Err(CompanyError::Inconsistent("beklenen doluluk sıfır")),
        _ => Ok(mul(workers, u64::from(BPS))?.div_ceil(fill_bps)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finance::tests::ready;

    fn plant(kind: Kind) -> Plant {
        Plant {
            kind,
            company: ready(),
            materials: Vec::new(),
            input_bps: 10_000,
            base_input_bps: 10_000,
        }
    }

    /// Tesisler tür sırasıyla ve her türden en çok bir tane; tür, sırayı verir.
    #[test]
    fn a_region_keeps_one_facility_per_kind_in_kind_order() {
        let local = Local::new(vec![plant(Kind::FOOD), plant(Kind::RAW)], 7).unwrap();
        assert_eq!(
            (local.position(Kind::FOOD), local.position(Kind::RAW)),
            (Some(0), Some(1))
        );
        assert_eq!(local.of(Kind::RAW).map(|p| p.kind), Some(Kind::RAW));
        assert_eq!(local.facility(1), local.of(Kind::RAW));
        assert_eq!(local.facilities().count(), 2);
        assert_eq!(local.pay_balance, 7);
        let only_raw = Local::new(vec![plant(Kind::RAW)], 0).unwrap();
        assert_eq!(only_raw.position(Kind::FOOD), None);
        assert!(only_raw.of(Kind::FOOD).is_none());
        let reversed = vec![plant(Kind::RAW), plant(Kind::FOOD)];
        assert!(Local::new(reversed, 0).is_err(), "tür sırası bozuk");
        let twice = vec![plant(Kind::FOOD), plant(Kind::FOOD)];
        assert!(Local::new(twice, 0).is_err(), "aynı türden iki tesis");
        assert!(Local::new(Vec::new(), 0).is_ok());
    }

    /// Yenilenen tesisler aynı sayıda ve aynı türde olmalı.
    #[test]
    fn renewed_facilities_keep_their_kinds() {
        let local = Local::new(vec![plant(Kind::FOOD), plant(Kind::RAW)], 0).unwrap();
        let richer = Plant {
            company: Company { cash: 1, ..ready() },
            ..plant(Kind::FOOD)
        };
        let renewed = (local.clone())
            .with_facilities(vec![richer.clone(), plant(Kind::RAW)])
            .unwrap();
        assert_eq!(renewed.facility(0), Some(&richer));
        let swapped = vec![plant(Kind::RAW), plant(Kind::FOOD)];
        assert!(local.clone().with_facilities(swapped).is_err());
        assert!(local.with_facilities(vec![plant(Kind::FOOD)]).is_err());
    }
}
