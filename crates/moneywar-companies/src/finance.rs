//! Kâr, yeni iş yerleri, küçülme ve sahiplere ödeme.

use crate::{
    Company, CompanyError, CompanyRules, Project,
    holdings::level_step,
    math::{mul, share},
};

/// Gelir − giderler + stok değişimleri (önce, sonra, birim değeri). Kasadaki değişimle aynı değildir.
pub(crate) fn profit(
    income: u64,
    costs: u64,
    stocks: &[(u64, u64, u64)],
) -> Result<i64, CompanyError> {
    let change: i128 = (stocks.iter())
        .map(|(old, new, value)| (i128::from(*new) - i128::from(*old)) * i128::from(*value))
        .sum();
    i64::try_from(i128::from(income) - i128::from(costs) + change)
        .map_err(|_| CompanyError::Overflow)
}

/// Doluluk sürüyor, yıllık kâr pozitif ve süren yapım yoksa eklenecek iş yerleri:
/// bir adımlık tam seviye.
pub(crate) fn wanted_places(
    company: &Company,
    month: u32,
    rules: &CompanyRules,
) -> Result<Option<u64>, CompanyError> {
    let year: i128 = company.profits.iter().map(|p| i128::from(*p)).sum();
    let has_history = usize::try_from(month).is_ok_and(|m| m >= company.profits.len());
    let is_needed = company.streaks.busy >= rules.busy_months;
    let is_free = company.project.is_none() && company.grant.is_none();
    if !is_free || !is_needed || !has_history || year <= 0 {
        return Ok(None);
    }
    let step = level_step(company.levels()?, rules.capacity_step_bps)?;
    Ok(Some(mul(step, company.level_places)?))
}

/// Gerekliyse ve yedeği bozmuyorsa yeni iş yerlerini ve bedelini verir.
pub(crate) fn expansion(
    company: &Company,
    cash: u64,
    reserve: u64,
    place_value: u64,
    month: u32,
    rules: &CompanyRules,
) -> Result<Option<(Project, u64)>, CompanyError> {
    let Some(places) = wanted_places(company, month, rules)? else {
        return Ok(None);
    };
    let cost = mul(places, place_value)?;
    if cash.saturating_sub(reserve) < cost {
        return Ok(None);
    }
    let project = Project {
        places,
        months_left: rules.build_months,
        firm: None,
    };
    Ok(Some((project, cost)))
}

/// Uzun süre boş kalan iş yerlerinden kapanacak olanlar: en çok bir adımlık tam
/// seviye. Kullanılan iş yeri ve son kalan seviye kapanmaz.
pub(crate) fn closing_places(
    company: &Company,
    jobs: u64,
    rules: &CompanyRules,
) -> Result<u64, CompanyError> {
    if company.streaks.idle < rules.idle_months || company.project.is_some() {
        return Ok(0);
    }
    let unused = company.capacity.saturating_sub(jobs.max(1)) / company.level_places;
    let step = level_step(company.levels()?, rules.capacity_step_bps)?;
    mul(step.min(unused), company.level_places)
}

/// Yedeğin üstündeki paradan: kârın bir kısmı ve bir aylık maaş giderini
/// aşan fazlanın küçük bir kısmı.
pub(crate) fn payout(
    cash: u64,
    reserve: u64,
    payroll: u64,
    profit: i64,
    rules: &CompanyRules,
) -> Result<u64, CompanyError> {
    let spare = cash.saturating_sub(reserve);
    let gain = u64::try_from(profit).unwrap_or(0);
    let regular = share(gain, rules.payout_bps)?.min(spare);
    let excess = (spare - regular).saturating_sub(payroll);
    let extra = excess
        .checked_div(u64::from(rules.extra_payout_months))
        .unwrap_or(0);
    Ok(regular + extra)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::company::{PROFIT_MONTHS, Streaks};

    pub(crate) fn rules() -> CompanyRules {
        CompanyRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    #[test]
    fn payout_never_touches_the_reserve() {
        let pay = |cash, profit| payout(cash, 200, 100, profit, &rules()).unwrap();
        assert_eq!(pay(150, 80), 0);
        assert_eq!(pay(210, 80), 10);
        assert_eq!(pay(290, 80), 40);
        assert_eq!(pay(290, -80), 0);
        assert_eq!(pay(540, 80), 40 + 200 / 12);
    }

    #[test]
    fn profit_counts_stock_changes() {
        assert_eq!(profit(100, 60, &[(10, 5, 4)]).unwrap(), 20);
        assert_eq!(profit(100, 160, &[(10, 5, 4)]).unwrap(), -80);
        assert_eq!(profit(100, 60, &[(10, 5, 4), (2, 9, 3)]).unwrap(), 41);
    }

    /// Büyümeye hazır bir şirket; iş yeri 100, bedeli 10.
    pub(crate) fn ready() -> Company {
        Company {
            cash: 0,
            stock: 0,
            jobs: 95,
            staff: 95,
            capacity: 100,
            level_places: 1,
            project: None,
            price: 1,
            expected_demand: 0,
            expected_yield_bps: 10_000,
            expected_fill_bps: 10_000,
            streaks: Streaks {
                busy: 6,
                ..Streaks::default()
            },
            profits: [1; PROFIT_MONTHS],
            premium_bps: 0,
            move_carry: 0,
            staff_part: 0,
            last_takeover: None,
            wanted: None,
            grant: None,
        }
    }

    #[test]
    fn growth_needs_profit_history_and_spare_cash() {
        let cost = |company: &Company, cash, month| {
            let plan = expansion(company, cash, 200, 10, month, &rules()).unwrap();
            plan.map(|(project, cost)| (project.places, cost))
        };
        assert_eq!(cost(&ready(), 250, 12), Some((5, 50)));
        assert_eq!(cost(&ready(), 249, 12), None);
        assert_eq!(cost(&ready(), 250, 11), None);
        let losing = Company {
            profits: [0; PROFIT_MONTHS],
            ..ready()
        };
        assert_eq!(cost(&losing, 250, 12), None);
        let building = Company {
            project: Some(Project {
                places: 1,
                months_left: 1,
                firm: None,
            }),
            ..ready()
        };
        assert_eq!(cost(&building, 250, 12), None);
    }

    #[test]
    fn only_long_unused_places_close() {
        let close = |idle, jobs| {
            let streaks = Streaks {
                idle,
                ..Streaks::default()
            };
            let company = Company { streaks, ..ready() };
            closing_places(&company, jobs, &rules()).unwrap()
        };
        assert_eq!((close(11, 50), close(12, 50), close(12, 98)), (0, 5, 2));
    }

    /// 40 seviyeli, seviyesi 11 iş yeri olan tesis.
    fn levelled() -> Company {
        Company {
            capacity: 440,
            level_places: 11,
            ..ready()
        }
    }

    /// Büyüme bir adımlık tam seviyedir: 40 seviyede 2 seviye = 22 iş yeri.
    #[test]
    fn growth_adds_whole_levels() {
        let places = |company: &Company| wanted_places(company, 12, &rules()).unwrap();
        assert_eq!(places(&levelled()), Some(22));
        let small = Company {
            capacity: 39 * 11,
            ..levelled()
        };
        assert_eq!(places(&small), Some(11), "39 seviyede adım 1 seviye");
        let broken = Company {
            capacity: 441,
            ..levelled()
        };
        assert!(wanted_places(&broken, 12, &rules()).is_err());
        let plan = expansion(&levelled(), 1_000, 0, 10, 12, &rules()).unwrap();
        assert_eq!(plan.map(|(p, cost)| (p.places, cost)), Some((22, 220)));
    }

    /// Küçülme en çok bir adım ve yalnız bütünüyle kullanılmayan seviyelerdir.
    #[test]
    fn shrinking_removes_only_whole_unused_levels() {
        let close = |jobs| {
            let company = Company {
                streaks: Streaks {
                    idle: 12,
                    ..Streaks::default()
                },
                ..levelled()
            };
            closing_places(&company, jobs, &rules()).unwrap()
        };
        assert_eq!((close(300), close(418), close(419)), (22, 22, 11));
        assert_eq!((close(429), close(430), close(440)), (11, 0, 0));
        let one = Company {
            capacity: 11,
            streaks: Streaks {
                idle: 12,
                ..Streaks::default()
            },
            ..levelled()
        };
        assert_eq!(closing_places(&one, 0, &rules()).unwrap(), 0, "son seviye");
    }
}
