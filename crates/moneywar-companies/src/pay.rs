//! Şirketin maaşı, toplumun gördüğü ortalama maaş ve aradaki fark.
//!
//! Toplum kodu bütün genel işçilere tek maaş öder. Ortalama, geçen ayın
//! kadrosuyla hesaplanır; işverenlerin borcuyla farkı maaş hesabında tutulur
//! ve sonraki ortalamadan düşülür. Böylece para birikerek çoğalmaz ya da kaybolmaz.

use serde::Serialize;

use crate::{
    Company, CompanyError, FoodRules,
    company::{Streaks, unit_cost},
    math::{BPS, add, mul, ratio, share},
    plan::count,
    rules::MAX_VALUE,
    setup::Conditions,
};

/// Maaş artınca kasa en az bu kadar aylık maaşa yetmeli.
const CASH_MONTHS: u64 = 2;

/// Şirketin bu ayki maaş kararı ve nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PayDecision {
    Steady,
    /// İşler dolmuyor ya da zarar var; kalıcı mı diye bekleniyor.
    Waiting,
    Raised,
    /// İşler uzun süredir dolu.
    Lowered,
    LoweredForLosses,
    /// Artış gerekiyor ama son yıl kâr edilmedi.
    NotProfitable,
    ShortOfCash,
    /// Artış gerekiyor ama yeni maliyeti fiyat karşılamıyor.
    PriceTooLow,
    AtLimit,
}

impl PayDecision {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Steady => "maaş uygun",
            Self::Waiting => "bekliyor",
            Self::Raised => "işçi bulmak için artırdı",
            Self::Lowered => "işler dolu, düşürdü",
            Self::LoweredForLosses => "zarar yüzünden düşürdü",
            Self::NotProfitable => "artıramıyor: son yıl kâr yok",
            Self::ShortOfCash => "artıramıyor: kasada az para var",
            Self::PriceTooLow => "artıramıyor: fiyat maliyete yetmiyor",
            Self::AtLimit => "en yüksek maaşta",
        }
    }
}

/// Toplumun kabul ettiği en büyük maaşı ancak diğer maaş zaten aşıyorsa aşar.
pub(crate) fn company_wage(other_wage: u64, premium_bps: u32) -> Result<u64, CompanyError> {
    let wage = add(other_wage, share(other_wage, premium_bps)?)?;
    Ok(wage.min(MAX_VALUE.max(other_wage)))
}

/// İşçilerin gördüğü gerçek fark. Maaş sınıra takılırsa ya da aşağı
/// yuvarlanırsa primden küçüktür.
pub(crate) fn paid_premium(now: &Conditions) -> Result<u64, CompanyError> {
    match now.other_wage {
        0 => Ok(0),
        other => ratio(now.wage - other, u64::from(BPS), other),
    }
}

/// Ayın başında primi gözden geçirir; doluluk geçen ayın kadrosundandır.
pub(crate) fn review(
    company: &Company,
    now: &Conditions,
    rules: &FoodRules,
    month: u32,
) -> Result<(Company, PayDecision), CompanyError> {
    let fill = match company.jobs {
        0 => None,
        jobs => Some(ratio(company.staff, u64::from(BPS), jobs)?),
    };
    let is_below = |limit: u32| fill.is_some_and(|f| f < u64::from(limit));
    // Kadro fazlayken doluluk, işler azaldığı için de yükselir. Bu, maaşın
    // fazla olduğunu göstermez; sayılsaydı maaş sürekli inip çıkardı.
    let is_shrinking = company.streaks.extra_staff > 0;
    let is_full = fill.is_some() && !is_below(rules.pay_high_fill_bps) && !is_shrinking;
    let streaks = Streaks {
        unfilled: count(is_below(rules.pay_low_fill_bps), company.streaks.unfilled),
        filled: count(is_full, company.streaks.filled),
        ..company.streaks
    };
    let (premium_bps, decision) = choose(company, now, &streaks, rules, month)?;
    let streaks = match decision {
        PayDecision::Raised => Streaks {
            unfilled: 0,
            ..streaks
        },
        PayDecision::Lowered => Streaks {
            filled: rules.pay_fall_wait - rules.pay_fall_months,
            ..streaks
        },
        _ => streaks,
    };
    let reviewed = Company {
        premium_bps,
        streaks,
        ..company.clone()
    };
    Ok((reviewed, decision))
}

fn choose(
    company: &Company,
    now: &Conditions,
    streaks: &Streaks,
    rules: &FoodRules,
    month: u32,
) -> Result<(u32, PayDecision), CompanyError> {
    let premium = company.premium_bps;
    let lower = premium.saturating_sub(rules.pay_step_bps);
    let wage = company_wage(now.other_wage, premium)?;
    let has_losses = streaks.loss >= rules.loss_months && company.is_short_of_cash(wage, rules)?;
    if premium > 0 && has_losses {
        return Ok(if month.is_multiple_of(rules.pay_rise_months) {
            (lower, PayDecision::LoweredForLosses)
        } else {
            (premium, PayDecision::Waiting)
        });
    }
    if premium > 0 && streaks.filled >= rules.pay_fall_wait {
        return Ok((lower, PayDecision::Lowered));
    }
    let decision = match streaks.unfilled {
        0 => PayDecision::Steady,
        months if months < rules.pay_rise_months => PayDecision::Waiting,
        _ => return raise(company, now, rules),
    };
    Ok((premium, decision))
}

fn raise(
    company: &Company,
    now: &Conditions,
    rules: &FoodRules,
) -> Result<(u32, PayDecision), CompanyError> {
    let premium = company.premium_bps;
    let higher = (premium + rules.pay_step_bps).min(rules.max_premium_bps);
    let wage = company_wage(now.other_wage, higher)?;
    if wage <= company_wage(now.other_wage, premium)? {
        return Ok((premium, PayDecision::AtLimit));
    }
    let cost = unit_cost(wage, now.input_cost, company.expected_yield_bps, rules)?;
    let lowest_price = add(cost, share(cost, rules.min_margin_bps)?)?;
    let payroll = mul(company.jobs, wage)?;
    let year: i128 = company.profits.iter().map(|p| i128::from(*p)).sum();
    Ok(if year <= 0 {
        (premium, PayDecision::NotProfitable)
    } else if company.cash < mul(payroll, CASH_MONTHS)? {
        (premium, PayDecision::ShortOfCash)
    } else if lowest_price > company.price {
        (premium, PayDecision::PriceTooLow)
    } else {
        (higher, PayDecision::Raised)
    })
}

/// Bu ayın maaşlarını belirler. `others`, geçen ayın diğer genel işçileridir.
pub(crate) fn set_wages(
    now: Conditions,
    company: &Company,
    others: u64,
) -> Result<Conditions, CompanyError> {
    let other_wage = now.other_wage;
    let wage = company_wage(other_wage, company.premium_bps)?;
    let workers = i128::from(add(company.staff, others)?);
    let due = i128::from(mul(company.staff, wage)?) + i128::from(mul(others, other_wage)?)
        - i128::from(company.pay_balance);
    let average = match workers {
        0 => i128::from(other_wage),
        _ => (due + workers / 2).div_euclid(workers),
    };
    let average = average.clamp(i128::from(other_wage), i128::from(wage));
    Ok(Conditions {
        wage,
        average_wage: u64::try_from(average).map_err(|_| CompanyError::Overflow)?,
        ..now
    })
}

/// Maaş hesabının ay sonu: hanelere ödenen − işverenlerin borcu eklenir.
pub(crate) fn close_balance(
    balance: i64,
    now: &Conditions,
    staff: u64,
    others: u64,
) -> Result<i64, CompanyError> {
    let paid = mul(add(staff, others)?, now.average_wage)?;
    let due = add(mul(staff, now.wage)?, mul(others, now.other_wage)?)?;
    i64::try_from(i128::from(balance) + i128::from(paid) - i128::from(due))
        .map_err(|_| CompanyError::Overflow)
}

#[cfg(test)]
mod tests {
    use moneywar_society::{Region, Scenario};

    use super::*;
    use crate::Simulation;

    fn rules() -> FoodRules {
        FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    /// 100 iş, kârlı, bol kasalı; `staff` ve sayaçlar testte değişir.
    fn company(staff: u64, premium_bps: u32, streaks: Streaks) -> Company {
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
        let start = Simulation::new(&Scenario::from_json(json).unwrap(), &rules())
            .unwrap()
            .start();
        Company {
            cash: 10_000_000,
            jobs: 100,
            staff,
            price: 2_000,
            expected_yield_bps: 10_000,
            profits: [1; 12],
            premium_bps,
            streaks,
            ..start.company(Region::Ege).clone()
        }
    }

    fn conditions() -> Conditions {
        Conditions {
            wage: 9_500,
            other_wage: 9_500,
            average_wage: 9_500,
            input_cost: 730,
            other_posts: 900,
            harvest_bps: 10_000,
            basket: 4_000,
            essentials: 2_000,
        }
    }

    fn reviewed(company: &Company) -> (u32, PayDecision) {
        let (next, decision) = review(company, &conditions(), &rules(), 3).unwrap();
        (next.premium_bps, decision)
    }

    #[test]
    fn empty_jobs_raise_pay_every_three_months() {
        let mut now = company(84, 0, Streaks::default());
        let premiums: Vec<u32> = (1..=6)
            .map(|month| {
                now = review(&now, &conditions(), &rules(), month).unwrap().0;
                now.premium_bps
            })
            .collect();
        assert_eq!(premiums, [0, 0, 200, 200, 200, 400]);
    }

    #[test]
    fn full_jobs_lower_pay_after_a_year_then_twice_a_year() {
        let mut now = company(90, 600, Streaks::default());
        let falls: Vec<u32> = (1..=24)
            .filter(|month| {
                let before = now.premium_bps;
                now = review(&now, &conditions(), &rules(), *month).unwrap().0;
                now.premium_bps < before
            })
            .collect();
        assert_eq!(falls, [12, 18, 24]);
        assert_eq!(now.premium_bps, 0);
    }

    #[test]
    fn between_the_limits_pay_waits() {
        let streaks = Streaks {
            unfilled: 2,
            filled: 11,
            ..Streaks::default()
        };
        let (next, decision) =
            review(&company(87, 400, streaks), &conditions(), &rules(), 3).unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Steady));
        assert_eq!((next.streaks.unfilled, next.streaks.filled), (0, 0));
    }

    /// Kadro küçülürken işler, maaş yüksek olduğu için dolu görünmez.
    #[test]
    fn full_jobs_do_not_count_while_jobs_are_being_cut() {
        let streaks = Streaks {
            extra_staff: 1,
            filled: 11,
            ..Streaks::default()
        };
        let (next, decision) =
            review(&company(100, 600, streaks), &conditions(), &rules(), 3).unwrap();
        assert_eq!((next.premium_bps, decision), (600, PayDecision::Steady));
        assert_eq!(next.streaks.filled, 0);
    }

    /// Her koşul tek başına artışı durdurur.
    #[test]
    fn a_raise_needs_profit_cash_and_a_high_enough_price() {
        let short = Streaks {
            unfilled: 2,
            ..Streaks::default()
        };
        let ready = company(80, 0, short);
        let wage = 9_690;
        let cost = unit_cost(wage, 730, 10_000, &rules()).unwrap();
        let price = cost + cost * 250 / 10_000;
        let with = |cash, price, profit| Company {
            cash,
            price,
            profits: [profit; 12],
            ..ready.clone()
        };
        let cash = 2 * 100 * wage;
        assert_eq!(reviewed(&with(cash, price, 1)), (200, PayDecision::Raised));
        let cases = [
            (with(cash, price, 0), PayDecision::NotProfitable),
            (with(cash - 1, price, 1), PayDecision::ShortOfCash),
            (with(cash, price - 1, 1), PayDecision::PriceTooLow),
        ];
        for (company, decision) in cases {
            assert_eq!(reviewed(&company), (0, decision));
        }
        let top = company(80, 5_000, short);
        assert_eq!(reviewed(&top), (5_000, PayDecision::AtLimit));
    }

    #[test]
    fn losses_lower_pay_even_when_jobs_are_empty() {
        let streaks = Streaks {
            loss: 3,
            unfilled: 9,
            ..Streaks::default()
        };
        let poor = Company {
            cash: 0,
            ..company(50, 400, streaks)
        };
        assert_eq!(reviewed(&poor), (200, PayDecision::LoweredForLosses));
        let (next, decision) = review(&poor, &conditions(), &rules(), 4).unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Waiting));
    }

    #[test]
    fn wages_stay_within_what_society_accepts() {
        assert_eq!(company_wage(9_500, 2_000).unwrap(), 11_400);
        assert_eq!(company_wage(900_000, 5_000).unwrap(), MAX_VALUE);
        assert_eq!(company_wage(MAX_VALUE, 5_000).unwrap(), MAX_VALUE);
    }

    /// Şirket %11 fazla ödüyorsa işçiler %50 fazla ödüyor gibi gelmez.
    #[test]
    fn workers_respond_to_the_pay_they_really_get() {
        let paid = |other_wage| {
            let now = Conditions {
                wage: company_wage(other_wage, 5_000).unwrap(),
                other_wage,
                ..conditions()
            };
            paid_premium(&now).unwrap()
        };
        assert_eq!(paid(9_500), 5_000);
        assert_eq!(paid(900_000), 1_111);
        assert_eq!((paid(1), paid(0)), (0, 0));
    }

    /// Kadro değişince oluşan fark sonraki ay geri alınır.
    #[test]
    fn the_pay_difference_is_returned_next_month() {
        let old = company(100, 5_000, Streaks::default());
        let now = set_wages(conditions(), &old, 300).unwrap();
        // (100 × 14.250 + 300 × 9.500) / 400
        assert_eq!((now.wage, now.average_wage), (14_250, 10_688));
        let balance = close_balance(0, &now, 120, 280).unwrap();
        assert_eq!(balance, 400 * 10_688 - 120 * 14_250 - 280 * 9_500);
        let next = Company {
            staff: 120,
            pay_balance: balance,
            ..old
        };
        let now = set_wages(conditions(), &next, 280).unwrap();
        let rest = close_balance(balance, &now, 120, 280).unwrap();
        assert!(rest.abs() <= 200, "{balance} → {rest}");
    }

    #[test]
    fn without_a_premium_or_workers_the_average_is_the_other_wage() {
        for (staff, premium, others) in [(100, 0, 300), (0, 5_000, 0), (0, 5_000, 300)] {
            let old = Company {
                pay_balance: 77,
                ..company(staff, premium, Streaks::default())
            };
            let now = set_wages(conditions(), &old, others).unwrap();
            assert_eq!(now.average_wage, 9_500);
        }
    }
}
