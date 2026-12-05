use super::*;

fn food(demand: Option<HouseholdDemandRules>) -> CompanyRules {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
    CompanyRules {
        household_demand: demand,
        ..rules
    }
}

fn demand(spend: u32, max: u32, goods: &[(&str, u32)]) -> HouseholdDemandRules {
    HouseholdDemandRules {
        spend_extra_bps: spend,
        max_extra_bps: max,
        elasticity: goods.iter().map(|(g, w)| ((*g).to_owned(), *w)).collect(),
    }
}

fn extra(spend: u32, max: u32, weights: Vec<u32>) -> Extra {
    Extra {
        spend_bps: spend,
        max_bps: max,
        total: weights.iter().map(|w| u64::from(*w)).sum(),
        weights,
    }
}

const fn group(people: u64, income: u64) -> IncomeGroup {
    IncomeGroup { people, income }
}

/// Yalnız sepeti aşan gelir sayılır; sepetin altındaki grup fazlayı azaltmaz.
#[test]
fn only_income_above_the_basket_is_spent() {
    let groups = [group(2, 30_000), group(3, 10_000), group(0, 500)];
    assert_eq!(excess(&groups, 10_000), 10_000 + 500);
    let e = extra(2_500, BPS, vec![1]);
    assert_eq!(e.budget(&groups, 10_000).unwrap(), 2_625);
    assert_eq!(e.budget(&groups[1..2], 10_000).unwrap(), 0);
}

/// Bütçe esnekliklere göre bölünür, fiyata bölünerek birime döner, temel
/// ihtiyacın tavanını aşmaz; stok önce temel alıma gider.
#[test]
fn extra_demand_is_money_over_price_within_the_cap() {
    let e = extra(BPS, 5_000, vec![1_000, 3_000, 0]);
    let at = |kind, price, needed, stock, basic| {
        e.sale((kind, 40_000), (needed, price), (stock, basic))
            .unwrap()
    };
    // Malın payı 40.000 × 3/4 = 30.000; fiyat 100 → 300 birim.
    assert_eq!(
        at(1, 100, 1_000, 2_000, 500),
        ExtraSale {
            demand: 300,
            sold: 300,
            paid: 30_000
        }
    );
    // Fiyat iki katı → yarı birim.
    assert_eq!(at(1, 200, 1_000, 2_000, 500).demand, 150);
    // Tavan: temel ihtiyaç 400'ün %50'si.
    assert_eq!(at(1, 100, 400, 2_000, 500).demand, 200);
    // Kıt stok: temel alımdan artan 100 birim.
    assert_eq!(
        at(1, 100, 1_000, 600, 500),
        ExtraSale {
            demand: 300,
            sold: 100,
            paid: 10_000
        }
    );
    // Esnekliği olmayan mal ve fiyatsız mal ek almaz.
    assert_eq!(at(2, 100, 1_000, 2_000, 0), ExtraSale::default());
    assert_eq!(at(0, 0, 1_000, 2_000, 0), ExtraSale::default());
}

/// Esneklik yalnız hanelere satılan malda olur; paylar sınırlıdır.
#[test]
fn the_rule_is_checked() {
    let check = |d| {
        CompanyRules::from_json(include_str!("../../scenarios/food.json"))
            .map(|r| CompanyRules {
                household_demand: Some(d),
                ..r
            })
            .and_then(|r| r.validate())
    };
    assert!(check(demand(2_500, BPS, &[("food", 2_000)])).is_ok());
    assert!(check(demand(2_500, BPS, &[("grain", 2_000)])).is_err());
    assert!(check(demand(2_500, BPS, &[("salt", 2_000)])).is_err());
    assert!(check(demand(BPS + 1, BPS, &[("food", 2_000)])).is_err());
    assert!(check(demand(2_500, MAX_EXTRA_BPS + 1, &[("food", 2_000)])).is_err());
    assert!(check(demand(2_500, BPS, &[("food", 0)])).is_err());
}

fn scenario() -> moneywar_society::Scenario {
    moneywar_society::Scenario::from_json(include_str!(
        "../../../moneywar-society/scenarios/baseline.json"
    ))
    .unwrap()
}

/// Harcama payı sıfırken oyun anahtarsız oyunla aynıdır (anahtarsız oyunun
/// eskisiyle aynılığı izlerle denetlenir).
#[test]
fn a_zero_share_is_the_game_without_the_key() {
    let run = |rules: &CompanyRules| {
        let history = crate::Simulation::new(&scenario(), rules)
            .unwrap()
            .run(24)
            .unwrap();
        history.reports().to_vec()
    };
    let zero = food(Some(demand(0, BPS, &[("food", 2_000)])));
    assert_eq!(run(&food(None)), run(&zero));
}

/// Gelir sepeti aşınca haneler ek alır: temel pazar aynı kalır, tesisin satışı
/// temel + ek, ödenen bütçeyi aşmaz; defterler tutar (koşu hatasız).
#[test]
fn households_with_spare_income_buy_more() {
    let rules = food(Some(demand(2_500, BPS, &[("food", 2_000)])));
    let sim = crate::Simulation::new(&scenario(), &rules).unwrap();
    let plain = crate::Simulation::new(&scenario(), &food(None)).unwrap();
    let ((_, with), (_, without)) = (
        sim.step(&sim.start()).unwrap(),
        plain.step(&plain.start()).unwrap(),
    );
    let mut bought = 0;
    for (a, b) in with.regions.iter().zip(&without.regions) {
        let (m, n) = (&a.markets[0], &b.markets[0]);
        assert_eq!(
            (m.needed, m.demand, m.sold, m.paid),
            (n.needed, n.demand, n.sold, n.paid)
        );
        assert!(m.extra_paid <= a.extra_budget);
        bought += m.extra_sold;
    }
    assert!(bought > 0);
    let food_plant = |r: &crate::MonthReport, i: usize| r.facilities[i][0].company.sold;
    let extra = |i: usize| with.regions[i].markets[0].extra_sold;
    let basic = |i: usize| without.regions[i].markets[0].sold;
    assert!((0..7).all(|i| food_plant(&with, i) == basic(i) + extra(i)));
    assert!(sim.run(60).is_ok());
}

/// Defter denetimi kurcalanmış ek alımı yakalar.
#[test]
fn the_books_catch_a_forged_extra_sale() {
    let rules = food(Some(demand(2_500, BPS, &[("food", 2_000)])));
    let sim = crate::Simulation::new(&scenario(), &rules).unwrap();
    let (_, report) = sim.step(&sim.start()).unwrap();
    let e = resolve(&rules, &Types::new(&rules).unwrap()).unwrap();
    let (region, groups) = (&report.regions[0], &report.society.income[0].groups);
    let kinds = [region.markets[0].good];
    assert!(is_right(e.as_ref(), region, (groups, &kinds)));
    assert!(!is_right(None, region, (groups, &kinds)));
    let forge = |change: &dyn Fn(&mut RegionReport)| {
        let mut forged = region.clone();
        change(&mut forged);
        is_right(e.as_ref(), &forged, (groups, &kinds))
    };
    assert!(!forge(&|r| r.extra_budget += 1));
    assert!(!forge(&|r| r.markets[0].extra_paid += 1));
    assert!(!forge(&|r| r.markets[0].extra_demand += 1));
}
