//! Satış, üretim, fiyat ve beklentiler.

use crate::{
    Company, CompanyError, CompanyRules, Materials,
    company::{core_cost, fill_rate, unit_cost},
    kinds::Input,
    kinds::TypeRules,
    math::{BPS, add, approach, mul, portions, ratio, share, step_size},
    plan::{Decision, Plan, restock, target_output},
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

/// Bir ayın üretimi ve yalnız ham madde yetmediği için yapılamayan kısım.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Output {
    pub made: u64,
    pub missing: u64,
}

/// Hedefi, işçileri, parayı ve ham maddeyi aşmayan üretim. `left` satıştan
/// kalan stok, `cash` girdiye ayrılabilen paradır. Para, kullanılan ham
/// maddenin yerine yenisini almaya da yetmelidir; `input_cost` onu da içerir.
pub(crate) fn produce(
    company: &Company,
    now: &Conditions,
    staff: u64,
    left: u64,
    cash: u64,
    materials: u64,
    rules: &TypeRules,
) -> Result<Output, CompanyError> {
    let target = target_output(company.expected_demand, i128::from(left), rules)?;
    let makers = staff.saturating_sub(rules.core_crew);
    let full = ratio(makers, per_worker(now.harvest_bps, rules)?, u64::from(BPS))?;
    let possible = match crop(target, now.harvest_bps)? {
        Some(crop) => full.min(crop),
        None => full,
    };
    // Ham madde önceden alındı; üretimde kasadan yalnız dış girdi çıkar.
    let affordable = cash.checked_div(now.outside_cost).unwrap_or(u64::MAX);
    let wanted = target.min(possible).min(affordable);
    let made = wanted.min(materials);
    Ok(Output {
        made,
        missing: wanted - made,
    })
}

/// Bir işçinin bu ayki çıktısı × 10.000. Hasat normal ya da iyiyken verimi
/// hasat belirler; kötü hasatta işçi verimi normaldir, ürünü toprak sınırlar
/// (`crop`). Hasat 0 ise sıfır.
pub(crate) fn per_worker(harvest_bps: u64, rules: &TypeRules) -> Result<u64, CompanyError> {
    let full = u64::from(BPS);
    match harvest_bps {
        0 => Ok(0),
        h if h < full => mul(rules.output_per_worker, full),
        h => mul(rules.output_per_worker, h),
    }
}

/// Kötü hasatta (normalin altında) toprağın verdiği ürün: bu ayın hedefi ×
/// hasat (tesis hedefi kadar toprak eker). Hasat normal ya da iyiyken sınır yok
/// (`None`). Victoria 3: kötü hasat binanın girdisini (ürünü) kısar; az ürünü
/// toplamaya az el yeter ve çıktı eskisi gibi hedef × hasattır.
pub(crate) fn crop(target: u64, harvest_bps: u64) -> Result<Option<u64>, CompanyError> {
    if harvest_bps >= u64::from(BPS) {
        return Ok(None);
    }
    Ok(Some(ratio(target, harvest_bps, u64::from(BPS))?))
}

/// Girdilerin yettiği çıktı: girdi başına `stok × 10.000 / miktar`ın en küçüğü
/// (sabit oranlı üretim; yerine geçme yok). Girdisiz türde sınır yoktur.
/// Tek birimlik tek girdide stoğun kendisidir.
pub(crate) fn allowed(inputs: &[Input], materials: &[Materials]) -> Result<u64, CompanyError> {
    if inputs.len() != materials.len() {
        return Err(CompanyError::Inconsistent("girdi sayısı farklı"));
    }
    (inputs.iter().zip(materials)).try_fold(u64::MAX, |least, (input, m)| {
        Ok(least.min(input.allows(m.stock)?))
    })
}

/// Girdinin bir ayda harcadığı: `made` çıktı için gereken (yukarı yuvarlanır).
/// `made` girdilerin yettiğini aşmadığı için stoktan büyük olamaz.
pub(crate) fn used(input: Input, made: u64, stock: u64) -> Result<u64, CompanyError> {
    let used = input.scale(made)?;
    if used > stock {
        return Err(CompanyError::Inconsistent("girdi stoğu üretime yetmiyor"));
    }
    Ok(used)
}

/// Girdilere sipariş parası: sipariş değeriyle (`birim × yerel fiyat`) orantılı,
/// aşağı yuvarlanır; sıraya bağlı değildir. Değerlerin hepsi sıfırsa eşit
/// bölünür. Tek girdide bütün para ona gider.
pub(crate) fn budgets(
    budget: u64,
    units: &[u64],
    prices: &[u64],
) -> Result<Vec<u64>, CompanyError> {
    if units.len() != prices.len() {
        return Err(CompanyError::Inconsistent("girdi sayısı farklı"));
    }
    let weights = (units.iter().zip(prices))
        .map(|(units, price)| mul(*units, *price))
        .collect::<Result<Vec<_>, _>>()?;
    if weights.iter().any(|w| *w > 0) {
        return portions(budget, &weights);
    }
    let count = u64::try_from(units.len()).map_err(|_| CompanyError::Overflow)?;
    Ok(vec![budget.checked_div(count).unwrap_or(0); units.len()])
}

/// Bir tesisin bir girdisinin siparişi ve harcayabileceği para.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Order {
    pub units: u64,
    pub budget: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Purchase {
    pub units: u64,
    pub paid: u64,
}

/// Beklenen gıda talebinden hesaplanır, gerçek kullanımdan değil. Yoksa
/// kıtlıkta az kullanım → az sipariş → daha az üretim döngüsü oluşurdu.
pub(crate) fn order(
    expected: u64,
    left: u64,
    budget: u64,
    rules: &TypeRules,
) -> Result<Order, CompanyError> {
    let raw = &rules.orders;
    Ok(Order {
        units: restock(expected, i128::from(left), raw.spare_bps, raw.speed_bps)?,
        budget,
    })
}

/// Siparişin paranın yettiği kısmı; stok ayrıca bölünür.
pub(crate) fn buy(order: &Order, price: u64) -> Result<Purchase, CompanyError> {
    let affordable = order.budget.checked_div(price).unwrap_or(u64::MAX);
    let units = order.units.min(affordable);
    Ok(Purchase {
        units,
        paid: mul(units, price)?,
    })
}

/// Gelecek ayın beklentileri.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Outlook {
    pub demand: u64,
    pub yield_bps: u64,
    pub fill_bps: u64,
    pub unit_cost: u64,
}

/// Beklentiler, bu ayın kadro planıyla (`plan`). `harvest_hold` kuralında: kötü
/// hasatta (normalin altında) üretimi girdi sınırı tutan tesisin satışı
/// toprağın verdiğidir, alıcının istediği değil; o ay beklenen talep düşmez
/// (yükselebilir). Yoksa satış hedefi, hedef hasadı, hasat satışı küçültür ve
/// bir yıllık kuraklık kalıcı küçülme olur. Hiç üretemeyen tesisin talebi zaten
/// donar (`Idle`); bu, kısıtın hafif ucudur. Hasat normalken kural sorulmaz.
pub(crate) fn outlook(
    company: &Company,
    now: &Conditions,
    (demand, plan): (u64, &Plan),
    rules: &TypeRules,
) -> Result<Outlook, CompanyError> {
    let is_crop_held = rules.harvest_hold
        && plan.decision == Decision::InputLimited
        && now.harvest_bps < u64::from(BPS);
    let demand = if is_crop_held {
        demand.max(company.expected_demand)
    } else {
        demand
    };
    learn(company, now, demand, rules)
}

/// `company`, bu ayın işçilerini ve işlerini içerir.
pub(crate) fn learn(
    company: &Company,
    now: &Conditions,
    demand: u64,
    rules: &TypeRules,
) -> Result<Outlook, CompanyError> {
    let speed = rules.learning_bps;
    let seen = now.harvest_bps.max(MIN_YIELD_BPS);
    let yield_bps = approach(company.expected_yield_bps, seen, speed)?;
    let workers = company.staff.saturating_add(company.skilled);
    let fill = fill_rate(workers, company.jobs, rules)?;
    let demand = approach(company.expected_demand, demand, speed)?;
    let made = unit_cost(now.labor_wage, now.input_cost, yield_bps, rules)?;
    Ok(Outlook {
        fill_bps: approach(company.expected_fill_bps, fill, speed)?,
        demand,
        yield_bps,
        unit_cost: add(made, core_cost(now.labor_wage, demand, rules)?)?,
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
    rules: &CompanyRules,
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
    use crate::Kind;
    use crate::company::{PROFIT_MONTHS, Streaks};

    /// Ham maddesi depoda olan tesis yalnız dış girdiyi öder; parası da yalnız
    /// onunla sınırlanır. Depodaki ham madde bir daha sayılmaz.
    #[test]
    fn stored_materials_are_not_paid_for_twice() {
        let now = Conditions {
            wage: 9_500,
            other_wage: 9_500,
            labor_wage: 9_500,
            skilled_wages: [0, 0],
            input_cost: 730,
            outside_cost: 328,
            priced_outside_cost: 328,
            harvest_bps: 10_000,
            has_materials: true,
            allowed: None,
        };
        let company = Company {
            cash: 0,
            stock: 0,
            jobs: 100,
            staff: 100,
            skilled: 0,
            capacity: 120,
            level_places: 1,
            project: None,
            price: 1_163,
            expected_demand: 2_800,
            expected_yield_bps: 10_000,
            expected_fill_bps: 10_000,
            streaks: Streaks::default(),
            profits: [0; PROFIT_MONTHS],
            premium_bps: 0,
            move_carry: 0,
            staff_part: 0,
            wanted: None,
            grant: None,
            founding: None,
            public_grant: None,
        };
        let made = |cash| {
            let output = produce(&company, &now, 100, 0, cash, 5_000, &rules()).unwrap();
            (output.made, output.missing)
        };
        assert_eq!(made(2_800 * 328), (2_800, 0));
        assert_eq!(made(1_000 * 328), (1_000, 0));
        assert_eq!(made(1_000 * 328 - 1), (999, 0));
    }

    /// Bu testlerin sayıları çekirdek kadrosuz tesise göredir.
    fn rules() -> TypeRules {
        TypeRules {
            core_crew: 0,
            ..TypeRules::shipped(Kind::FOOD)
        }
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
    fn orders_follow_expected_demand_stock_and_cash() {
        let units = |left| order(1_000, left, 0, &rules()).unwrap().units;
        assert_eq!((units(500), units(0), units(900)), (1_000, 1_125, 900));
        let bought = |budget| {
            let order = Order { units: 100, budget };
            let purchase = buy(&order, 4).unwrap();
            (purchase.units, purchase.paid)
        };
        assert_eq!(bought(400), (100, 400));
        assert_eq!(bought(399), (99, 396));
        let free = Order {
            units: 5,
            budget: 0,
        };
        assert_eq!(buy(&free, 0).unwrap().units, 5);
    }

    /// `harvest_hold`: kötü hasatta girdi sınırındaki tesisin beklenen talebi,
    /// toprağın tuttuğu satışla düşmez (yükselebilir). Hasat normalken, tesis
    /// sınırda değilken ya da kural yokken talep satışla düşer.
    #[test]
    fn a_bad_harvest_does_not_teach_lower_demand() {
        let hold = rules().with_common(|c| CompanyRules {
            harvest_hold: true,
            ..c
        });
        let company = Company {
            cash: 0,
            stock: 0,
            jobs: 100,
            staff: 100,
            skilled: 0,
            capacity: 120,
            level_places: 1,
            project: None,
            price: 1_163,
            expected_demand: 2_800,
            expected_yield_bps: 10_000,
            expected_fill_bps: 10_000,
            streaks: Streaks::default(),
            profits: [0; PROFIT_MONTHS],
            premium_bps: 0,
            move_carry: 0,
            staff_part: 0,
            wanted: None,
            grant: None,
            founding: None,
            public_grant: None,
        };
        let learned = |rules: &TypeRules, harvest_bps, decision, sold| {
            let now = Conditions {
                wage: 9_500,
                other_wage: 9_500,
                labor_wage: 9_500,
                skilled_wages: [0, 0],
                input_cost: 730,
                outside_cost: 328,
                priced_outside_cost: 328,
                harvest_bps,
                has_materials: true,
                allowed: None,
            };
            let plan = Plan {
                jobs: 70,
                needed: 100,
                decision,
                streaks: Streaks::default(),
            };
            outlook(&company, &now, (sold, &plan), rules)
                .unwrap()
                .demand
        };
        let held = Decision::InputLimited;
        assert_eq!(learned(&hold, 7_000, held, 1_960), 2_800);
        assert!(learned(&hold, 7_000, held, 3_500) > 2_800);
        assert!(learned(&hold, 10_000, held, 1_960) < 2_800);
        assert!(learned(&hold, 7_000, Decision::Steady, 1_960) < 2_800);
        assert!(learned(&rules(), 7_000, held, 1_960) < 2_800);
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
