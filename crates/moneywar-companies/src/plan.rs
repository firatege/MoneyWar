//! Üretim hedefi ve kadro kararı.
//!
//! Alma ve çıkarma sınırları ayrıdır; aradaki durumda şirket bekler. Kararlar
//! birkaç ay bekler ve küçük adımlarla uygulanır; böylece "çıkar, geri al"
//! döngüsü oluşmaz.

use serde::Serialize;

use crate::{
    Company, CompanyError, FoodRules,
    company::{Streaks, jobs_for, unit_cost},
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
    /// İşçi gerekiyor ama yeni işler kârlı değil.
    NotProfitable,
    /// İşçi gerekiyor ama zarar sürüyor ve kasa az.
    SavingCash,
    /// İşçi gerekiyor ama boş iş yeri yok.
    NoPlaces,
    /// Uzun süren zarar yüzünden kadro küçülüyor.
    CuttingLosses,
    /// Kasadaki para daha fazla maaşa yetmiyor.
    CashLimit,
}

impl Decision {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Steady => "kadro yeterli",
            Self::NoWorkers => "işçi bulunamıyor",
            Self::Waiting => "bekliyor",
            Self::Hiring => "iş açıyor",
            Self::Cutting => "kadro fazla, küçülüyor",
            Self::NotProfitable => "yeni iş kârlı değil",
            Self::SavingCash => "kasada az para var",
            Self::NoPlaces => "boş iş yeri yok",
            Self::CuttingLosses => "zarar yüzünden küçülüyor",
            Self::CashLimit => "para maaşa yetmiyor",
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
    rules: &FoodRules,
) -> Result<u64, CompanyError> {
    let spare = i128::from(share(expected, rules.spare_stock_bps)?);
    let correction = (spare - left) * i128::from(rules.stock_speed_bps) / i128::from(BPS);
    let target = (i128::from(expected) + correction).max(0);
    u64::try_from(target).map_err(|_| CompanyError::Overflow)
}

pub(crate) fn plan(
    company: &Company,
    now: &Conditions,
    rules: &FoodRules,
) -> Result<Plan, CompanyError> {
    let expected = company.expected_demand;
    let left = i128::from(company.stock) - i128::from(expected);
    let output = mul(rules.output_per_worker, company.expected_yield_bps)?;
    if output == 0 {
        return Err(CompanyError::Inconsistent("beklenen verim sıfır"));
    }
    let workers = mul(target_output(expected, left, rules)?, u64::from(BPS))?.div_ceil(output);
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
    let affordable = company.cash.checked_div(now.wage).unwrap_or(u64::MAX);
    let (jobs, decision) = if affordable < wanted {
        (affordable, Decision::CashLimit)
    } else {
        (wanted, decision)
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

fn choose(
    company: &Company,
    now: &Conditions,
    rules: &FoodRules,
    needed: u64,
    streaks: &Streaks,
) -> Result<(u64, Decision), CompanyError> {
    let jobs = company.jobs;
    let step = step_size(jobs, rules.staff_step_bps)?.min(jobs.abs_diff(needed));
    let is_short_of_cash = company.is_short_of_cash(now.wage, rules)?;
    if streaks.loss >= rules.loss_months && is_short_of_cash {
        let cut = step_size(jobs, rules.staff_step_bps)?;
        return Ok((jobs.saturating_sub(cut), Decision::CuttingLosses));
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
    let cost = unit_cost(now.wage, now.input_cost, company.expected_yield_bps, rules)?;
    let decision = if cost >= company.price {
        Decision::NotProfitable
    } else if streaks.loss > 0 && is_short_of_cash {
        Decision::SavingCash
    } else if jobs >= company.capacity {
        Decision::NoPlaces
    } else {
        return Ok((add(jobs, step)?.min(company.capacity), Decision::Hiring));
    };
    Ok((jobs, decision))
}

/// Kasası en küçük kadroya bile yetmeyen şirket yeni sahibe geçer. Yeni
/// sahibin koyduğu para dış kaynaktır ve kaydedilir.
pub(crate) fn take_over(
    company: &Company,
    now: &Conditions,
    rules: &FoodRules,
    month: u32,
) -> Result<(Company, u64), CompanyError> {
    let crew = company.min_crew(rules)?;
    let is_too_soon = company
        .last_takeover
        .is_some_and(|last| month - last < rules.takeover_months);
    let has_cash = company.cash >= mul(crew, now.wage)?;
    if has_cash || is_too_soon || company.expected_demand == 0 {
        return Ok((company.clone(), 0));
    }
    let jobs = restart_jobs(company, rules)?.max(company.jobs).max(crew);
    let injection = restart_cash(jobs, now, rules)?.saturating_sub(company.cash);
    let renewed = Company {
        cash: add(company.cash, injection)?,
        jobs,
        streaks: Streaks::default(),
        last_takeover: Some(month),
        ..company.clone()
    };
    Ok((renewed, injection))
}

/// Kadronun, kapasitenin ne kadarını istediğine göre büyüme ve küçülme sayaçları.
pub(crate) fn capacity_streaks(
    company: &Company,
    needed: u64,
    streaks: &Streaks,
    rules: &FoodRules,
) -> Result<Streaks, CompanyError> {
    let used = ratio(needed, u64::from(BPS), company.planned_capacity()?)?;
    Ok(Streaks {
        busy: count(used >= u64::from(rules.busy_use_bps), streaks.busy),
        idle: count(used < u64::from(rules.idle_use_bps), streaks.idle),
        ..*streaks
    })
}

/// Normal verimde talebi karşılayan iş sayısı; var olan iş yerlerini aşmaz.
fn restart_jobs(company: &Company, rules: &FoodRules) -> Result<u64, CompanyError> {
    let workers = company.expected_demand.div_ceil(rules.output_per_worker);
    Ok(jobs_for(workers, company.expected_fill_bps)?.min(company.capacity))
}

/// Yedek (en az bu ayın ve gelecek ayın maaşı) ve bir aylık girdi parası.
/// Girdi parası olmadan şirket üretemez, satamaz ve yeniden batar.
fn restart_cash(jobs: u64, now: &Conditions, rules: &FoodRules) -> Result<u64, CompanyError> {
    let payroll = mul(jobs, now.wage)?;
    let reserve = Company::reserve(jobs, now.wage, rules)?.max(mul(payroll, 2)?);
    add(
        reserve,
        mul(mul(jobs, rules.output_per_worker)?, now.input_cost)?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Project, company::PROFIT_MONTHS};

    fn rules() -> FoodRules {
        FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    const NOW: Conditions = Conditions {
        wage: 9_500,
        other_wage: 9_500,
        average_wage: 9_500,
        input_cost: 730,
        other_posts: 1_000,
        harvest_bps: 10_000,
        basket: 4_000,
        essentials: 2_400,
    };

    /// 100 işi ve tam 100 işçilik talebi olan şirket.
    fn company() -> Company {
        Company {
            cash: 100 * NOW.wage * 3,
            stock: 4_200,
            jobs: 100,
            staff: 100,
            capacity: 120,
            project: None,
            price: 1_163,
            expected_demand: 2_800,
            expected_yield_bps: 10_000,
            expected_fill_bps: 10_000,
            streaks: Streaks::default(),
            profits: [0; PROFIT_MONTHS],
            premium_bps: 0,
            pay_balance: 0,
            move_carry: 0,
            last_takeover: None,
        }
    }

    /// Talep 110 işçilik; işçi eksiği `months` aydır sürüyor.
    fn short(months: u32) -> Company {
        Company {
            expected_demand: 3_080,
            stock: 4_620,
            streaks: Streaks {
                short_staff: months,
                ..Streaks::default()
            },
            ..company()
        }
    }

    fn decide(company: &Company) -> (u64, Decision) {
        let plan = plan(company, &NOW, &rules()).unwrap();
        (plan.jobs, plan.decision)
    }

    #[test]
    fn small_gaps_are_ignored_and_large_gaps_must_last() {
        assert_eq!(decide(&company()), (100, Decision::Steady));
        assert_eq!(decide(&short(0)), (100, Decision::Waiting));
        assert_eq!(decide(&short(1)), (105, Decision::Hiring));
        let extra = |months| Company {
            expected_demand: 2_520,
            stock: 3_780,
            streaks: Streaks {
                extra_staff: months,
                ..Streaks::default()
            },
            ..company()
        };
        assert_eq!(decide(&extra(1)), (100, Decision::Waiting));
        assert_eq!(decide(&extra(2)), (95, Decision::Cutting));
    }

    #[test]
    fn unfilled_jobs_are_expected() {
        let company = Company {
            expected_fill_bps: 8_000,
            ..company()
        };
        assert_eq!(plan(&company, &NOW, &rules()).unwrap().needed, 125);
    }

    #[test]
    fn hiring_needs_profit_cash_and_places() {
        let cheap = Company {
            price: 1_070,
            ..short(1)
        };
        assert_eq!(decide(&cheap), (100, Decision::NotProfitable));
        let full = Company {
            capacity: 100,
            ..short(1)
        };
        assert_eq!(decide(&full), (100, Decision::NoPlaces));
        let poor = Company {
            cash: 99 * NOW.wage - 1,
            ..company()
        };
        assert_eq!(decide(&poor), (98, Decision::CashLimit));
    }

    #[test]
    fn losses_matter_only_when_cash_is_low() {
        let rules = FoodRules {
            reserve_months: 4,
            ..rules()
        };
        let with = |loss, months: u64| {
            let mut company = short(1);
            company.cash = months * 100 * NOW.wage + NOW.wage / 2;
            company.streaks.loss = loss;
            let plan = plan(&company, &NOW, &rules).unwrap();
            (plan.jobs, plan.decision)
        };
        assert_eq!(with(1, 1), (100, Decision::SavingCash));
        assert_eq!(with(3, 1), (95, Decision::CuttingLosses));
        assert_eq!(with(3, 2), (105, Decision::Hiring));
    }

    /// Yapımı süren iş yerleri sayılmazsa şirket gereğinden fazla büyür.
    #[test]
    fn unfinished_places_count_as_capacity() {
        let busy = |company: &Company| {
            let streaks = capacity_streaks(company, 110, &Streaks::default(), &rules());
            streaks.unwrap().busy
        };
        let building = Company {
            project: Some(Project {
                places: 6,
                months_left: 3,
            }),
            ..company()
        };
        assert_eq!((busy(&company()), busy(&building)), (1, 0));
    }

    /// Yeni sahip talebe yetecek kadar iş açar; ilk ayın maaşından ve gelecek
    /// ayın ayrılan maaşından sonra girdi parası da kalır.
    #[test]
    fn a_new_owner_can_start_production() {
        let rules = rules();
        let company = Company {
            cash: 0,
            stock: 0,
            jobs: 0,
            staff: 0,
            ..company()
        };
        let (renewed, injection) = take_over(&company, &NOW, &rules, 1).unwrap();
        let output = renewed.jobs * rules.output_per_worker;
        assert!(renewed.jobs <= renewed.capacity);
        assert!(output >= company.expected_demand || renewed.jobs == renewed.capacity);
        assert_eq!(injection, renewed.cash);
        assert!(renewed.cash >= 2 * renewed.jobs * NOW.wage + output * NOW.input_cost);
    }
}
