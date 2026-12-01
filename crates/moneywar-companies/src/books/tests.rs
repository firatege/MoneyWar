//! Yanlış kayıtların yakalandığını gösteren testler.

use super::*;
use crate::{FoodRules, Simulation, World, in_kurus};
use moneywar_society::{MonthInput, Scenario};

type Change = fn(&mut Closing);
type BothChange = fn(&mut Local, &mut Closing);

const REGION: Region = Region::Ege;
const I: usize = REGION.index();

/// Bir aylık doğru kayıtlar ve toplumun o ayki girdisi.
struct Month {
    worlds: (World, World),
    report: crate::MonthReport,
    input: MonthInput,
}

impl Month {
    fn play() -> Self {
        let rules = FoodRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
        let json = include_str!("../../../moneywar-society/scenarios/baseline.json");
        let scenario = Scenario::from_json(json).unwrap();
        let simulation = Simulation::new(&scenario, &rules).unwrap();
        let start = simulation.start();
        let (end, report) = simulation.step(&start).unwrap();
        Self {
            worlds: (start, end),
            report,
            input: in_kurus(&scenario).input(1),
        }
    }

    fn local(world: &World) -> Local {
        Local {
            plants: world.plants(REGION).to_vec(),
            raw: world.raw_company(REGION).clone(),
            shop: world.shop(REGION),
            price_balance: world.price_balance(REGION),
            pay_balance: world.pay_balance(REGION),
        }
    }

    fn old(&self) -> Local {
        Self::local(&self.worlds.0)
    }

    fn end(&self) -> Local {
        Self::local(&self.worlds.1)
    }

    fn closing(&self) -> Closing {
        Closing {
            plants: self.report.plants[I].clone(),
            raw: self.report.raw[I].clone(),
            region: self.report.regions[I].clone(),
        }
    }

    fn payroll(&self) -> Payroll<'_> {
        let closing = self.closing();
        let other = closing.region.other_staff;
        Payroll {
            general: self.end().staff().iter().sum::<u64>() + other,
            other_wage: closing.region.other_wage,
            economy: &self.input.regions[I].economy,
            labor: self.worlds.1.society().labor(REGION),
        }
    }

    /// Yanlış çıkan hesabın adı.
    fn broken(&self, new: &Local, closing: &Closing) -> Option<&'static str> {
        let (society, payroll) = (&self.report.society, self.payroll());
        match check(REGION, (&self.old(), new), closing, society, &payroll) {
            Ok(()) => None,
            Err(CompanyError::BooksBroken { book, .. }) => Some(book),
            Err(error) => panic!("{error}"),
        }
    }
}

/// Doğru bir ay kabul edilir; tek bir yanlış sayı doğru hesapta yakalanır.
#[test]
fn every_book_catches_a_false_record() {
    let month = Month::play();
    assert_eq!(month.broken(&month.end(), &month.closing()), None);

    let changes: [(&str, Change); 42] = [
        ("mal", |c| c.plants[0].company.produced += 1),
        ("mal", |c| c.raw.produced += 1),
        ("mal", |c| c.plants[0].company.demand = 1),
        ("mal", |c| c.plants[0].company.sales += 1),
        ("mal", |c| c.raw.sales += 1),
        ("mal", |c| c.plants[0].company.price += 1),
        ("mal", |c| c.raw.opening_stock += 1),
        ("ham madde", |c| c.plants[0].materials.opening += 1),
        ("ham madde", |c| c.plants[0].materials.used += 1),
        ("ham madde", |c| c.plants[0].materials.bought += 1),
        ("ham madde", |c| c.plants[0].materials.closing += 1),
        ("ham madde", |c| c.plants[0].materials.ordered += 1),
        ("ham madde", |c| c.plants[0].materials.cost += 1),
        ("ham madde", |c| c.raw.demand += 1),
        ("ham madde", |c| c.plants[0].company.purchases += 1),
        ("ham madde", |c| c.raw.purchases += 1),
        ("tesis", |c| c.plants.clear()),
        ("satış", |c| c.region.market.needed += 1),
        ("satış", |c| c.region.market.demand = u64::MAX),
        ("satış", |c| c.region.market.available += 1),
        ("satış", |c| c.region.market.sold += 1),
        ("satış", |c| c.region.market.paid *= 2),
        ("dükkân", |c| c.region.market.left += 1),
        ("dükkân", |c| c.plants[0].company.demand += 1),
        ("dükkân", |c| c.plants[0].company.needed += 1),
        ("pay", |c| c.plants[0].points -= 1),
        ("fiyat", |c| c.region.market.paid -= 1),
        ("fiyat", |c| c.region.market.price += 1),
        ("fiyat", |c| c.region.market.balance += 1),
        ("ham madde", |c| c.region.exported += 1),
        ("satış", |c| c.region.essentials *= 2),
        ("kasa", |c| c.plants[0].company.wages += 1),
        ("kasa", |c| c.raw.closing_cash += 1),
        ("kasa", |c| c.raw.inputs += 1),
        ("maaş", |c| c.region.average_wage += 1),
        ("maaş", |c| c.region.other_wage -= 1),
        ("maaş", |c| c.raw.premium_bps += 1),
        ("maaş", |c| c.region.pay_balance += 1),
        ("net değer", |c| c.plants[0].company.profit += 1),
        ("net değer", |c| c.raw.profit += 1),
        ("işçi", |c| c.region.other_posts += 1),
        ("işçi", |c| c.raw.jobs += 1),
    ];
    for (i, (book, change)) in changes.into_iter().enumerate() {
        let mut closing = month.closing();
        change(&mut closing);
        assert_eq!(month.broken(&month.end(), &closing), Some(book), "#{i}");
    }
}

/// Durum ve rapor aynı yanlış sayıyı taşısa da fark edilir.
#[test]
fn the_same_mistake_in_both_records_is_caught() {
    let month = Month::play();
    let broken = |change: BothChange| {
        let (mut new, mut closing) = (month.end(), month.closing());
        change(&mut new, &mut closing);
        month.broken(&new, &closing)
    };
    assert_eq!(broken(|_, _| ()), None);
    let cases: [(&str, BothChange); 8] = [
        ("maaş", |new, closing| {
            (new.raw.premium_bps, closing.raw.premium_bps) = (200, 200);
        }),
        ("maaş", |new, closing| {
            (new.pay_balance, closing.region.pay_balance) = (1, 1);
        }),
        ("fiyat", |new, closing| {
            (new.price_balance, closing.region.market.balance) = (1, 1);
        }),
        // Yoktan müşteri; yuvarlamadan fazlası kaybolan müşteri.
        ("pay", |new, closing| {
            new.plants[0].points += 1;
            closing.plants[0].points += 1;
        }),
        ("pay", |new, closing| {
            let lost = new.plants.len() as u64;
            new.plants[0].points -= lost;
            closing.plants[0].points -= lost;
        }),
        ("dükkân", |new, closing| {
            new.shop += 1;
            closing.region.market.left += 1;
        }),
        // Bedava ham madde: ne satıldı ne de parası ödendi.
        ("ham madde", |new, closing| {
            new.plants[0].materials.stock += 1;
            closing.plants[0].materials.closing += 1;
            closing.plants[0].materials.bought += 1;
        }),
        // Ham madde olmadan yapılan gıda.
        ("ham madde", |new, closing| {
            new.plants[0].company.stock += 1;
            closing.plants[0].company.produced += 1;
        }),
    ];
    for (i, (book, change)) in cases.into_iter().enumerate() {
        assert_eq!(broken(change), Some(book), "#{i}");
    }
}

/// Ödeme ve gelir aynı tutar olsa da ham madde stoktan fazla kullanılamaz.
#[test]
fn food_cannot_use_more_materials_than_it_had() {
    let month = Month::play();
    let (old, new) = (month.old(), month.end());
    let mut closing = month.closing();
    let extra = closing.plants[0].materials.opening - closing.plants[0].materials.used + 1;
    closing.plants[0].company.produced += extra;
    closing.plants[0].materials.used += extra;
    closing.plants[0].materials.bought += extra;
    closing.plants[0].materials.ordered += extra;
    closing.raw.needed += extra;
    closing.raw.demand += extra;
    closing.raw.sold += extra;
    closing.raw.sales += extra * closing.raw.price;
    closing.plants[0].company.purchases += extra * closing.raw.price;
    assert!(!are_materials_balanced((&old, &new), &closing));
    closing.plants[0].materials.opening += 1;
    closing.plants[0].materials.bought -= 1;
    closing.raw.sold -= 1;
    closing.raw.sales -= closing.raw.price;
    closing.plants[0].company.purchases -= closing.raw.price;
    let mut old = old;
    old.plants[0].materials.stock += 1;
    assert!(are_materials_balanced((&old, &new), &closing));
}

/// Birim maliyet iki kayıtta aynı olsa da ödenen paradan hesaplanmış olmalıdır.
#[test]
fn material_cost_must_come_from_what_was_paid() {
    let month = Month::play();
    let (old, mut new) = (month.old(), month.end());
    let mut closing = month.closing();
    assert!(closing.plants[0].materials.bought > 0);
    assert!(are_materials_balanced((&old, &new), &closing));
    new.plants[0].materials.cost += 1;
    closing.plants[0].materials.cost += 1;
    assert!(!are_materials_balanced((&old, &new), &closing));
}

/// Ticaret olan ilk ayın kayıtları.
fn trade_month() -> (World, crate::MonthReport, Freights) {
    let rules = FoodRules {
        land_bps: [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500],
        ..FoodRules::from_json(include_str!("../../scenarios/food.json")).unwrap()
    };
    let json = include_str!("../../../moneywar-society/scenarios/baseline.json");
    let scenario = Scenario::from_json(json).unwrap();
    let history = (Simulation::new(&scenario, &rules).unwrap())
        .run(12)
        .unwrap();
    let month = (history.reports().iter())
        .position(|r| r.routes.iter().any(|route| route.kind == RouteKind::Cheap))
        .unwrap();
    let freights = crate::trade::freights(&rules.trade.unwrap()).unwrap();
    let (world, report) = (&history.worlds()[month], &history.reports()[month]);
    (world.clone(), report.clone(), freights)
}

type RouteChange = fn(&mut [Closing; Region::COUNT], &mut Vec<Route>);

/// Kendi içinde doğru kaydedilmiş ters gönderi: alıcı aynı ay satar da.
fn send_one_back(closings: &mut [Closing; Region::COUNT], routes: &mut Vec<Route>) {
    let first = routes[0];
    let price = closings[first.to.index()].raw.price;
    routes.push(Route {
        from: first.to,
        to: first.from,
        kind: RouteKind::Shortage,
        units: 1,
        price,
        ..first
    });
    let buyer = &mut closings[first.from.index()].plants[first.plant].materials;
    buyer.imported += 1;
    buyer.import_cost += price;
    buyer.freight += first.freight;
    let seller = &mut closings[first.to.index()];
    seller.region.exported += 1;
    seller.plants[0].materials.ordered = 0;
}

#[test]
fn every_shipment_must_be_right_on_its_own() {
    let (world, report, freights) = trade_month();
    let sellers = Region::ALL.map(|region| world.raw_company(region));
    let is_right = |change: RouteChange| {
        let mut closings = Region::ALL.map(|region| Closing {
            plants: report.plants[region.index()].clone(),
            raw: report.raw[region.index()].clone(),
            region: report.regions[region.index()].clone(),
        });
        let mut routes = report.routes.clone();
        change(&mut closings, &mut routes);
        check_trade(&sellers, &closings, &routes, &freights, 1).is_ok()
    };
    assert!(is_right(|_, _| {}));
    let mistakes: [RouteChange; 11] = [
        |_, routes| routes[0].price += 1,
        |_, routes| routes[0].freight += 1,
        |_, routes| routes[0].units += 1,
        |_, routes| routes[0].kind = RouteKind::Shortage,
        |_, routes| {
            routes.push(Route {
                units: 0,
                ..routes[0]
            });
        },
        |c, routes| c[routes[0].from.index()].region.exported += 1,
        |c, routes| c[routes[0].to.index()].plants[0].materials.imported += 1,
        |c, routes| c[routes[0].to.index()].plants[0].materials.import_cost += 1,
        |c, routes| c[routes[0].from.index()].plants[0].materials.ordered += 1_000_000,
        |c, routes| c[routes[0].to.index()].plants[0].materials.freight += 1,
        send_one_back,
    ];
    for (i, mistake) in mistakes.into_iter().enumerate() {
        assert!(!is_right(mistake), "{i}");
    }
}

/// Pahalı mal "ucuz" yazılırsa yerel talep yanlışlıkla azalırdı.
#[test]
fn a_dear_shipment_cannot_be_called_cheap() {
    let (world, report, freights) = trade_month();
    let route = report.routes[0];
    let to = world.raw_company(route.to);
    let dear = Company {
        price: route.price + route.freight,
        ..to.clone()
    };
    let closings = Region::ALL.map(|region| Closing {
        plants: report.plants[region.index()].clone(),
        raw: report.raw[region.index()].clone(),
        region: report.regions[region.index()].clone(),
    });
    let mut sellers = Region::ALL.map(|region| world.raw_company(region));
    sellers[route.to.index()] = &dear;
    let is_right = |kind| {
        let route = Route { kind, ..route };
        is_route_right(&route, &sellers, &closings, &freights)
    };
    assert!(is_right(RouteKind::Shortage));
    assert!(!is_right(RouteKind::Cheap));
}

#[test]
fn the_wage_must_come_from_the_scenario_and_premium() {
    let month = Month::play();
    let payroll = month.payroll();
    let false_wages: [Change; 3] = [
        |c| c.raw.wage += 1,
        |c| c.raw.premium_bps += 200,
        |c| {
            (c.region.other_wage, c.raw.wage) = (c.region.other_wage + 100, c.raw.wage + 100);
        },
    ];
    for change in false_wages {
        let mut closing = month.closing();
        change(&mut closing);
        assert!(!is_wage_right(&closing.raw, &closing.region, &payroll));
    }
}

#[test]
fn pay_must_match_what_society_paid() {
    let month = Month::play();
    let (closing, payroll) = (month.closing(), month.payroll());
    let society = &month.report.society;
    let is_paid = |society: &StepReport, payroll: &Payroll| {
        are_households_paid(&closing.region, society, REGION, payroll)
    };
    assert!(is_paid(society, &payroll));

    let mut false_income = society.clone();
    false_income.income[I].wages += 1;
    assert!(!is_paid(&false_income, &payroll));

    let mut economy = payroll.economy.clone();
    economy.wages[GENERAL] += 1;
    let told = Payroll {
        economy: &economy,
        ..payroll
    };
    assert!(!is_paid(society, &told));
}

/// Hesap tutsa bile ortalama, en düşük ve en yüksek maaşın dışına çıkamaz.
#[test]
fn the_average_wage_stays_between_the_wages() {
    let month = Month::play();
    let is_balanced = |change: u64| {
        let (mut new, mut closing) = (month.end(), month.closing());
        let workers = month.payroll().general;
        let balance = i64::try_from(workers * change).unwrap();
        new.pay_balance = balance;
        closing.region.pay_balance = balance;
        closing.region.average_wage += change;
        is_pay_balanced((&month.old(), &new), &closing)
    };
    assert!(is_balanced(0));
    assert!(!is_balanced(1));
}
