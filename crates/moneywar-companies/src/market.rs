//! Satış, üretim, fiyat ve beklentiler.

use crate::{
    Company, CompanyError, FoodRules,
    company::{fill_rate, unit_cost},
    math::{BPS, approach, mul, ratio, share, step_size},
    plan::target_output,
    setup::Conditions,
};

/// Şirket hiç hasat olmasa da verimi en az %10 bekler.
const MIN_YIELD_BPS: u64 = 1_000;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Sale {
    pub demand: u64,
    pub sold: u64,
    pub money: u64,
}

/// Talep, ihtiyacın paranın yettiği kısmıdır; stok yetmese de azalmaz.
pub(crate) fn demand(needed: u64, affordable_bps: u64) -> Result<u64, CompanyError> {
    ratio(needed, affordable_bps, u64::from(BPS))
}

pub(crate) fn sell(
    company: &Company,
    needed: u64,
    affordable_bps: u64,
) -> Result<Sale, CompanyError> {
    let demand = demand(needed, affordable_bps)?;
    let sold = demand.min(company.stock);
    Ok(Sale {
        demand,
        sold,
        money: mul(sold, company.price)?,
    })
}

/// Hedefi, işçileri ve girdi parasını aşmayan üretim. `left` satıştan
/// kalan stok, `cash` girdiye ayrılabilen paradır.
pub(crate) fn produce(
    company: &Company,
    now: &Conditions,
    staff: u64,
    left: u64,
    cash: u64,
    rules: &FoodRules,
) -> Result<u64, CompanyError> {
    let target = target_output(company.expected_demand, i128::from(left), rules)?;
    let full = mul(staff, rules.output_per_worker)?;
    let possible = ratio(full, now.harvest_bps, u64::from(BPS))?;
    let affordable = cash.checked_div(now.input_cost).unwrap_or(u64::MAX);
    Ok(target.min(possible).min(affordable))
}

/// Gelecek ayın beklentileri.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Outlook {
    pub demand: u64,
    pub yield_bps: u64,
    pub fill_bps: u64,
    pub unit_cost: u64,
}

/// `company`, bu ayın işçilerini ve işlerini içerir.
pub(crate) fn learn(
    company: &Company,
    now: &Conditions,
    demand: u64,
    rules: &FoodRules,
) -> Result<Outlook, CompanyError> {
    let speed = rules.learning_bps;
    let seen = now.harvest_bps.max(MIN_YIELD_BPS);
    let yield_bps = approach(company.expected_yield_bps, seen, speed)?;
    let fill = fill_rate(company.staff, company.jobs, rules)?;
    Ok(Outlook {
        fill_bps: approach(company.expected_fill_bps, fill, speed)?,
        demand: approach(company.expected_demand, demand, speed)?,
        yield_bps,
        unit_cost: unit_cost(now.wage, now.input_cost, yield_bps, rules)?,
    })
}

/// Maliyet aralığının dışında kalan fiyat her ay, daha büyük adımla yaklaşır. Bunun dışında
/// fiyat birkaç ayda bir, küçük bir adımla değişir. Önce maliyet aralığına
/// döner; aralıktayken satıştan kalan stoka bakar, stok normalse normal kâr
/// payına gider. Yoksa bir kez artan fiyat geri inmezdi. Üst sınır şarttır:
/// rakipsiz satıcı yoksa fiyatı sürekli artırarak kazanırdı.
pub(crate) fn next_price(
    price: u64,
    outlook: &Outlook,
    left: u64,
    month: u32,
    rules: &FoodRules,
) -> Result<u64, CompanyError> {
    let cost = outlook.unit_cost;
    let full = u64::from(BPS);
    let low = mul(cost, full + u64::from(rules.min_margin_bps))?.div_ceil(full);
    // Maliyet çok küçükse aralıkta tam sayı olmayabilir.
    let high = (mul(cost, full + u64::from(rules.max_margin_bps))? / full).max(low);
    if price < low || price > high {
        let step = step_size(price, rules.catch_up_bps)?;
        return Ok(price
            .clamp(low, high)
            .clamp(price.saturating_sub(step), price.saturating_add(step)));
    }
    if !month.is_multiple_of(rules.price_months) {
        return Ok(price);
    }
    let normal = mul(cost, full + u64::from(rules.normal_margin_bps))? / full;
    let is_scarce = left < share(outlook.demand, rules.low_stock_bps)?;
    let is_plenty = left > share(outlook.demand, rules.high_stock_bps)?;
    let target = if is_scarce {
        high
    } else if is_plenty {
        low
    } else {
        normal.clamp(low, high)
    };
    let step = step_size(price, rules.price_step_bps)?;
    Ok(target.clamp(price.saturating_sub(step), price.saturating_add(step)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> FoodRules {
        FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap()
    }

    fn price(now: u64, left: u64, month: u32) -> u64 {
        let outlook = Outlook {
            demand: 1_000,
            yield_bps: 10_000,
            fill_bps: 10_000,
            unit_cost: 1_000,
        };
        next_price(now, &outlook, left, month, &rules()).unwrap()
    }

    #[test]
    fn price_returns_to_the_cost_range_in_small_steps() {
        assert_eq!(price(900, 500, 4), 990);
        assert_eq!(price(1_000, 500, 4), 1_025);
        assert_eq!(price(1_300, 500, 4), 1_170);
        assert_eq!(price(1_200, 500, 4), 1_150);
    }

    #[test]
    fn stock_moves_the_price_only_inside_the_range() {
        assert_eq!(price(1_100, 500, 3), 1_087);
        assert_eq!(price(1_150, 500, 3), 1_127);
        assert_eq!(price(1_050, 500, 3), 1_071);
        assert_eq!(price(1_100, 100, 3), 1_122);
        assert_eq!(price(1_100, 1_500, 3), 1_078);
        assert_eq!(price(1_145, 100, 3), 1_150);
        assert_eq!(price(1_030, 1_500, 3), 1_025);
    }
}
