//! Kâr, yeni iş yerleri, küçülme ve sahiplere ödeme.

use crate::{
    Company, CompanyError, FoodRules, Project,
    math::{mul, share, step_size},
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

/// Doluluk sürüyor, yıllık kâr pozitif ve süren yapım yoksa eklenecek iş yerleri.
pub(crate) fn wanted_places(
    company: &Company,
    month: u32,
    rules: &FoodRules,
) -> Result<Option<u64>, CompanyError> {
    let year: i128 = company.profits.iter().map(|p| i128::from(*p)).sum();
    let has_history = usize::try_from(month).is_ok_and(|m| m >= company.profits.len());
    let is_needed = company.streaks.busy >= rules.busy_months;
    let is_free = company.project.is_none() && company.grant.is_none();
    if !is_free || !is_needed || !has_history || year <= 0 {
        return Ok(None);
    }
    Ok(Some(step_size(company.capacity, rules.capacity_step_bps)?))
}

/// Gerekliyse ve yedeği bozmuyorsa yeni iş yerlerini ve bedelini verir.
pub(crate) fn expansion(
    company: &Company,
    cash: u64,
    reserve: u64,
    place_value: u64,
    month: u32,
    rules: &FoodRules,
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
    };
    Ok(Some((project, cost)))
}

/// Uzun süre boş kalan iş yerlerinden kapanacak olanlar. Kullanılan ve son
/// kalan iş yeri kapanmaz.
pub(crate) fn closing_places(
    company: &Company,
    jobs: u64,
    rules: &FoodRules,
) -> Result<u64, CompanyError> {
    if company.streaks.idle < rules.idle_months || company.project.is_some() {
        return Ok(0);
    }
    let unused = company.capacity.saturating_sub(jobs.max(1));
    Ok(step_size(company.capacity, rules.capacity_step_bps)?.min(unused))
}

/// Yedeğin üstündeki paradan: kârın bir kısmı ve bir aylık maaş giderini
/// aşan fazlanın küçük bir kısmı.
pub(crate) fn payout(
    cash: u64,
    reserve: u64,
    payroll: u64,
    profit: i64,
    rules: &FoodRules,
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

    pub(crate) fn rules() -> FoodRules {
        FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap()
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
            by_firm: false,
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
}
