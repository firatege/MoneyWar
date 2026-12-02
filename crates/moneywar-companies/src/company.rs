//! Şirketlerin ve bölgedeki ham maddenin durumu.

use serde::Serialize;

use crate::{
    CompanyError, FoodRules,
    math::{BPS, add, mul, ratio, share},
};

/// Büyüme kararının baktığı kâr geçmişi.
pub(crate) const PROFIT_MONTHS: usize = 12;

/// Yapımı süren, parası ödenmiş iş yerleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Project {
    pub places: u64,
    pub months_left: u32,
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
}

/// Ay sonundaki durum; para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Company {
    pub cash: u64,
    /// Gelecek ay satılabilecek mal.
    pub stock: u64,
    /// Açtığı işler; hepsi dolu olmayabilir.
    pub jobs: u64,
    pub staff: u64,
    /// İş yerleri; iş sayısının üst sınırı.
    pub capacity: u64,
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
    pub(crate) last_takeover: Option<u32>,
    /// Firmanın tesisi: büyümenin parasını firma verir.
    pub(crate) by_firm: bool,
    /// Firmanın onayladığı, gelecek ay başlayacak yapımın parası.
    pub(crate) grant: Option<Grant>,
}

/// Firmanın bir tesise aktardığı yapım payı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Grant {
    pub places: u64,
    pub money: u64,
}

/// Gıda şirketinin elindeki ham madde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Materials {
    /// Gelecek ay kullanılabilecek miktar.
    pub stock: u64,
    /// En son alımın birim maliyeti.
    pub cost: u64,
}

/// Bir bölgedeki gıda tesisi. Aynı bölgedekiler müşteri ve işçi için yarışır.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plant {
    pub company: Company,
    pub materials: Materials,
    /// Müşteri payı puanı; yalnız bölgedeki toplama oranı anlamlıdır.
    pub points: u64,
    /// Dış girdisinin bedeli, normale göre; sahibi firmaysa firmanın verimi dahil.
    pub input_bps: u32,
    /// Tesisin kendi dış girdi bedeli, firma verimi uygulanmadan. Satın alan
    /// firmanın verimi buna uygulanır; verim böylece bir kez sayılır.
    pub base_input_bps: u32,
    /// Geçen ay stoğu kendi payına yetmedi.
    pub(crate) was_short: bool,
}

/// Bir bölgenin şirketleri ve ortak hesapları.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Local {
    pub plants: Vec<Plant>,
    pub raw: Company,
    /// Dükkânda kalan gıda.
    pub shop: u64,
    /// Fiyat hesabı: hanelerin ödediği − tesislere ödenen.
    pub price_balance: i64,
    /// Maaş hesabı: hanelere ödenen − bütün işverenlerin borcu.
    pub pay_balance: i64,
}

impl Local {
    /// Hanelerin bu ay alabileceği gıda.
    pub(crate) fn food(&self) -> Result<u64, CompanyError> {
        (self.plants.iter()).try_fold(self.shop, |sum, plant| add(sum, plant.company.stock))
    }

    /// Tesislerin, sonra ham madde şirketinin işçileri.
    pub(crate) fn staff(&self) -> Vec<u64> {
        let plants = self.plants.iter().map(|plant| plant.company.staff);
        plants.chain([self.raw.staff]).collect()
    }
}

impl Company {
    /// Bitmemiş iş yerleri dahil.
    pub(crate) fn planned_capacity(&self) -> Result<u64, CompanyError> {
        add(self.capacity, self.project.map_or(0, |p| p.places))
    }

    /// Bütün işler doluyken yedek para hedefi.
    pub(crate) fn reserve(jobs: u64, wage: u64, rules: &FoodRules) -> Result<u64, CompanyError> {
        mul(mul(jobs, wage)?, u64::from(rules.reserve_months))
    }

    /// Kapanmadan önce kalan en küçük kadro.
    pub(crate) fn min_crew(&self, rules: &FoodRules) -> Result<u64, CompanyError> {
        Ok(share(self.capacity, rules.min_crew_bps)?.max(1))
    }

    /// Zarar ederken kasası da yedeğin yarısının altına indi mi?
    pub(crate) fn is_short_of_cash(
        &self,
        wage: u64,
        rules: &FoodRules,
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
    rules: &FoodRules,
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
pub(crate) fn core_cost(wage: u64, demand: u64, rules: &FoodRules) -> Result<u64, CompanyError> {
    Ok(mul(wage, rules.core_crew)?.div_ceil(demand.max(1)))
}

/// Maliyet ve normal kâr payı.
pub(crate) fn normal_price(cost: u64, rules: &FoodRules) -> Result<u64, CompanyError> {
    add(cost, share(cost, rules.normal_margin_bps)?)
}

/// Dolu işlerin payı; kurallardaki alt sınırın altında sayılmaz.
pub(crate) fn fill_rate(staff: u64, jobs: u64, rules: &FoodRules) -> Result<u64, CompanyError> {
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
