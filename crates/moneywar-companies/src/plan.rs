//! Üretim hedefi ve kadro kararı.
//!
//! Alma ve çıkarma sınırları ayrıdır; aradaki durumda şirket bekler. Kararlar
//! birkaç ay bekler ve küçük adımlarla uygulanır; böylece "çıkar, geri al"
//! döngüsü oluşmaz.

use serde::Serialize;

use crate::{
    Company, CompanyError,
    company::{Streaks, jobs_for, unit_cost},
    kinds::TypeRules,
    math::{BPS, add, mul, ratio, share, step_size},
    setup::Conditions,
};

/// Şirketin bu ayki kadro kararı ve nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// Kadro yeterli.
    Steady,
    /// Yeterince iş açık ama çoğu dolmuyor.
    NoWorkers,
    /// Fark var ama kalıcı mı diye bekleniyor.
    Waiting,
    Hiring,
    Cutting,
    /// İşçi gerekiyor ama elde bir aylık ham madde yok.
    NoMaterials,
    /// İşçi gerekiyor ama yeni işler kârlı değil.
    NotProfitable,
    /// İşçi gerekiyor ama zarar sürüyor ve kasa az.
    SavingCash,
    /// İşçi gerekiyor ama boş iş yeri yok.
    NoPlaces,
    /// Uzun süren zarar yüzünden kadro küçülüyor.
    CuttingLosses,
    /// Pazar fiyatı birim değişken maliyetin altında: kadro küçülüyor (yalnız
    /// pazar fiyatı kuralında).
    BelowCost,
    /// Kasadaki para daha fazla maaşa yetmiyor.
    CashLimit,
    /// Bu ay üretemiyor (hasat ya da girdi yok): yalnız çekirdek kadro kalır.
    /// Girdi sınırının sıfır ucu.
    Idle,
    /// Girdisi kısıldı: yalnız girdinin bu ay yettiği kadar iş tutar.
    InputLimited,
    /// Tesis kapalı: seviyesi yok, iş açmaz.
    Closed,
}

impl Decision {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Steady => "kadro yeterli",
            Self::Idle => "üretemiyor, yalnız çekirdek kadro",
            Self::InputLimited => "girdinin yettiği kadar çalışıyor",
            Self::NoWorkers => "işçi bulunamıyor",
            Self::Waiting => "bekliyor",
            Self::Hiring => "iş açıyor",
            Self::Cutting => "kadro fazla, küçülüyor",
            Self::NoMaterials => "ham madde yetmiyor",
            Self::NotProfitable => "yeni iş kârlı değil",
            Self::SavingCash => "kasada az para var",
            Self::NoPlaces => "boş iş yeri yok",
            Self::CuttingLosses => "zarar yüzünden küçülüyor",
            Self::BelowCost => "fiyat maliyetin altında, küçülüyor",
            Self::CashLimit => "para maaşa yetmiyor",
            Self::Closed => "kapalı",
        }
    }
}

/// Bu ayın kadro planı.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plan {
    pub jobs: u64,
    /// Üretim hedefi için gereken iş sayısı; hepsinin dolmayacağı hesaba katılır.
    pub needed: u64,
    pub decision: Decision,
    pub streaks: Streaks,
}

/// Beklenen talep ve stok farkının bir kısmı. `left`, satıştan sonra kalan
/// (ya da kalması beklenen) stoktur; eksiye düşebilir.
pub(crate) fn target_output(
    expected: u64,
    left: i128,
    rules: &TypeRules,
) -> Result<u64, CompanyError> {
    restock(expected, left, rules.spare_stock_bps, rules.stock_speed_bps)
}

/// Beklenen talep + stok farkının `speed_bps` kadarı.
pub(crate) fn restock(
    expected: u64,
    left: i128,
    spare_bps: u32,
    speed_bps: u32,
) -> Result<u64, CompanyError> {
    let spare = i128::from(share(expected, spare_bps)?);
    let correction = (spare - left) * i128::from(speed_bps) / i128::from(BPS);
    let target = (i128::from(expected) + correction).max(0);
    u64::try_from(target).map_err(|_| CompanyError::Overflow)
}

pub(crate) fn plan(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
) -> Result<Plan, CompanyError> {
    if company.is_closed() {
        return Ok(Plan {
            jobs: 0,
            needed: 0,
            decision: Decision::Closed,
            streaks: company.streaks,
        });
    }
    let expected = company.expected_demand;
    let left = i128::from(company.stock) - i128::from(expected);
    let output = mul(rules.output_per_worker, company.expected_yield_bps)?;
    if output == 0 {
        return Err(CompanyError::Inconsistent("beklenen verim sıfır"));
    }
    let target = target_output(expected, left, rules)?;
    let makers = mul(target, u64::from(BPS))?.div_ceil(output);
    let workers = add(makers, rules.core_crew)?;
    let needed = jobs_for(workers, company.expected_fill_bps)?;
    let band = step_size(company.jobs, rules.staff_band_bps)?;
    let streaks = Streaks {
        short_staff: count(
            needed > add(company.jobs, band)?,
            company.streaks.short_staff,
        ),
        extra_staff: count(
            add(needed, band)? < company.jobs,
            company.streaks.extra_staff,
        ),
        ..company.streaks
    };
    let (wanted, decision) = choose(company, now, rules, needed, &streaks)?;
    let (wanted, decision) = limited(company, now, rules, target, (wanted, decision))?;
    // Kısıtlı ay sayılır; girdi yüzünden kapanan işler son maaş indiriminin
    // hafızasını geçersiz kılar (kadro maaş yüzünden düşmedi).
    let is_limited = matches!(decision, Decision::Idle | Decision::InputLimited);
    let affordable = company.cash.checked_div(now.labor_wage).unwrap_or(u64::MAX);
    let (jobs, decision) = if affordable < wanted {
        (affordable, Decision::CashLimit)
    } else {
        (wanted, decision)
    };
    let is_restarting = restarts(rules, &streaks, (wanted, jobs, decision), band, needed)?;
    let streaks = Streaks {
        limited: count(is_limited, streaks.limited),
        restarting: count(!is_limited && is_restarting, streaks.restarting),
        cut: streaks.cut.filter(|_| !is_limited),
        ..streaks
    };
    Ok(Plan {
        jobs,
        needed,
        decision,
        streaks,
    })
}

/// Koşul sürüyorsa sayacı artırır, bozulduysa sıfırlar.
pub(crate) fn count(is_true: bool, months: u32) -> u32 {
    if is_true { months.saturating_add(1) } else { 0 }
}

/// İşleri talebin istediğinin (`needed`, bant içinde) altında kalan tesis
/// yeniden başlıyor mu; başlıyorsa kısıt kalkınca işlerini beklemeden açar
/// (`choose`). Kural yokken yalnız girdi kısıtından sonra, kasa öncesi
/// istenen işlerle (eski hâl). Pazar fiyatı kuralında talepten başka her
/// sebeple kapanan işler de hatırlanır: fiyat maliyetin altında (`BelowCost`),
/// zarar (`CuttingLosses`), kasa (`CashLimit`); eksik de kasadan sonraki
/// işlerle ölçülür. Victoria 3: zarar eden bina küçülür, kârlı olunca hemen
/// yeniden işe alır; kıtlıkta yalnız iş piyasasının dolma hızı bekletir.
fn restarts(
    rules: &TypeRules,
    streaks: &Streaks,
    (wanted, jobs, decision): (u64, u64, Decision),
    band: u64,
    needed: u64,
) -> Result<bool, CompanyError> {
    let was_limited = streaks.limited > 0 || streaks.restarting > 0;
    if rules.market_price.is_none() {
        return Ok(was_limited && add(wanted, band)? < needed);
    }
    let is_held = matches!(
        decision,
        Decision::BelowCost | Decision::CuttingLosses | Decision::CashLimit
    );
    Ok((was_limited || is_held) && add(jobs, band)? < needed)
}

fn choose(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    needed: u64,
    streaks: &Streaks,
) -> Result<(u64, Decision), CompanyError> {
    let jobs = company.jobs;
    let step = step_size(jobs, rules.staff_step_bps)?.min(jobs.abs_diff(needed));
    let is_short_of_cash = company.is_short_of_cash(now.labor_wage, rules)?;
    // İşi ve işçisi olmayan açık tesis (yeni açılan) işlerini oyun başındaki
    // gibi bir kerede açar; parası yetmezse (durmuş tesis) kasa sınırı keser.
    if jobs == 0 && company.staff == 0 && company.capacity > 0 {
        return Ok((needed.min(company.capacity), Decision::Hiring));
    }
    let keep = core_jobs(company, rules)?;
    // Victoria 3: fiyatı girdi ve ücreti karşılamayan bina ücret ödeyemez,
    // işçi kaybeder; zarar kesintisiyle aynı adım ve aynı taban. Yeniden
    // başlamadan önce sorulur: zararına satan tesis işlerini yeniden açmaz.
    // Kural yokken hiç sorulmaz (`is_below_cost`).
    if is_below_cost(company, now, rules)? {
        let cut = step_size(jobs, rules.staff_step_bps)?;
        return Ok((
            jobs.saturating_sub(cut).max(keep.min(jobs)),
            Decision::BelowCost,
        ));
    }
    // Girdi kısıtı (pazar fiyatı kuralında fiyat, zarar ya da kasa da;
    // `restarts`) yüzünden kapanan işler kısıt kalkınca beklemeden yeniden
    // açılır (yeni işe alma değil; işçiler iş piyasasından gelir). Sınırı
    // girdinin yettiği (`limited`), iş yerleri ve kasa çizer.
    let was_limited = streaks.limited > 0 || streaks.restarting > 0;
    if was_limited && needed > jobs {
        return Ok((needed.min(company.capacity), Decision::Hiring));
    }
    if streaks.loss >= rules.loss_months && (is_short_of_cash || !now.has_materials) {
        // Zarar kesintisi çekirdek kadronun altına inmez (tesis durmaz).
        let cut = step_size(jobs, rules.staff_step_bps)?;
        let floor = keep.min(jobs);
        return Ok((jobs.saturating_sub(cut).max(floor), Decision::CuttingLosses));
    }
    if streaks.extra_staff >= rules.cut_months {
        return Ok((jobs.saturating_sub(step), Decision::Cutting));
    }
    if streaks.short_staff < rules.hire_months {
        let is_waiting = streaks.short_staff + streaks.extra_staff > 0;
        let decision = if is_waiting {
            Decision::Waiting
        } else {
            Decision::Steady
        };
        return Ok((jobs, decision));
    }
    let cost = unit_cost(
        now.labor_wage,
        now.input_cost,
        company.expected_yield_bps,
        rules,
    )?;
    let decision = if !now.has_materials {
        Decision::NoMaterials
    } else if cost >= company.price {
        Decision::NotProfitable
    } else if streaks.loss > 0 && is_short_of_cash {
        Decision::SavingCash
    } else if jobs >= company.capacity {
        Decision::NoPlaces
    } else {
        let step = step_size(company.capacity, rules.staff_step_bps)?;
        let opened = add(jobs, step)?.min(needed).min(company.capacity);
        return Ok((opened, Decision::Hiring));
    };
    Ok((jobs, decision))
}

/// Pazar fiyatı kuralında: fiyat, bir birimin değişken maliyetinin (girdi +
/// ücret, çekirdek kadro hariç) altında mı? Kural yokken fiyat maliyet-artıdır,
/// hiç sorulmaz.
fn is_below_cost(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
) -> Result<bool, CompanyError> {
    if rules.market_price.is_none() {
        return Ok(false);
    }
    let cost = unit_cost(
        now.labor_wage,
        now.input_cost,
        company.expected_yield_bps,
        rules,
    )?;
    Ok(company.price < cost)
}

/// Çekirdek kadronun işleri, beklenen dolulukla; en az bir (bekçi).
fn core_jobs(company: &Company, rules: &TypeRules) -> Result<u64, CompanyError> {
    Ok(jobs_for(rules.core_crew, company.expected_fill_bps)?.max(1))
}

/// Girdilerin ve hasadın bu ay izin verdiği iş ve hiç üretemiyor mu. İş:
/// çekirdek kadro + izin verilen çıktıyı yapan işçiler, beklenen dolulukla
/// (yukarı); en az çekirdek kadro (en az bir). İzin verilen çıktı iki sınırın
/// küçüğüdür:
/// - *girdi:* girdilerin ay başı stoğunun yettiği (`Conditions::allowed`;
///   girdisiz türde sınır yok);
/// - *hasat:* kötü hasatta (normalin altında) toprağın verdiği ürün,
///   hedef × hasat (`market::crop`). Kötü hasatta işçi verimi normaldir ama
///   ürün azdır: fazla el daha çok ürün getirmez (Victoria 3: kıt girdi
///   istihdamı düşürür). Hasat 0 ise hiç üretemez.
pub(crate) fn input_limit(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    target: u64,
) -> Result<(u64, bool), CompanyError> {
    let keep = core_jobs(company, rules)?;
    let per_worker = crate::market::per_worker(now.harvest_bps, rules)?;
    if per_worker == 0 {
        return Ok((keep, true));
    }
    let crop = crate::market::crop(target, now.harvest_bps)?
        .map(|crop| crop.div_ceil(rules.output_per_worker));
    let input = match now.allowed {
        None => None,
        Some(allowed) => {
            let makers = (u128::from(allowed) * u128::from(BPS)).div_ceil(u128::from(per_worker));
            Some(u64::try_from(makers).map_err(|_| CompanyError::Overflow)?)
        }
    };
    let Some(makers) = crop.into_iter().chain(input).min() else {
        return Ok((u64::MAX, false));
    };
    let jobs = jobs_for(add(makers, rules.core_crew)?, company.expected_fill_bps)?;
    Ok((jobs.max(keep), input == Some(0)))
}

/// Kadro kararının girdi sınırı (Victoria 3: bina girdisinin izin verdiği kadar
/// çalıştırır; girdi kıtlığı üretimi ve istihdamı düşürür, bina yaşar). Hiç
/// üretemeyen tesis çekirdek kadroya iner ama işini artırmaz (`Idle`); girdisi
/// ya da hasadı kısılan tesisin işleri izin verilene iner (`InputLimited`).
/// Girdi dönünce kısıt yüzünden kapanan işler yeniden açılır (`choose`).
fn limited(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    target: u64,
    (wanted, decision): (u64, Decision),
) -> Result<(u64, Decision), CompanyError> {
    Ok(match input_limit(company, now, rules, target)? {
        (limit, true) => (wanted.min(limit), Decision::Idle),
        (limit, false) if limit < wanted => (limit, Decision::InputLimited),
        _ => (wanted, decision),
    })
}

/// Kadronun, kapasitenin ne kadarını istediğine göre büyüme ve küçülme sayaçları.
/// Kapalı tesiste (iş yeri ve yapımı yok) sayaçlar değişmez. Girdisi kısılmış
/// tesis büyümek istemez (dolu sayacı sıfırlanır) ve boş kapasitesi kaldırılacak
/// boşluk sayılmaz (boşluk sayacı durur): talebi var, girdisi yok.
pub(crate) fn capacity_streaks(
    company: &Company,
    needed: u64,
    streaks: &Streaks,
    rules: &TypeRules,
) -> Result<Streaks, CompanyError> {
    let capacity = company.planned_capacity()?;
    if capacity == 0 {
        return Ok(*streaks);
    }
    if streaks.limited > 0 {
        return Ok(Streaks {
            busy: 0,
            ..*streaks
        });
    }
    let used = ratio(needed, u64::from(BPS), capacity)?;
    Ok(Streaks {
        busy: count(used >= u64::from(rules.busy_use_bps), streaks.busy),
        idle: count(used < u64::from(rules.idle_use_bps), streaks.idle),
        ..*streaks
    })
}

#[cfg(test)]
mod tests;
