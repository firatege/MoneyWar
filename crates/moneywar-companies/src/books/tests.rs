//! Yanlış kayıtların yakalandığını gösteren testler.

use super::*;
use crate::{CompanyRules, Simulation, World, in_kurus, kinds::Types};
use moneywar_society::{MonthInput, Scenario};

type Change = fn(&mut Closing);
type BothChange = fn(&mut Local, &mut Closing);

const REGION: Region = Region::Ege;
const I: usize = REGION.index();

/// Bugünkü tür tablosu: gıda tesisi (0), tarla (1).
fn types() -> Types {
    Types::shipped()
}

/// Ham madde tesisinin tesis sırası (gıda tesisinden sonra).
const RAW: usize = 1;

/// Ayın kaydından bölgenin ay sonu kayıtları, tesis sırasıyla.
fn closing_of(report: &crate::MonthReport, i: usize) -> Closing {
    let facilities = &report.facilities[i];
    Closing {
        facilities: facilities.iter().map(|f| f.company.clone()).collect(),
        materials: facilities.iter().map(|f| f.materials.clone()).collect(),
        region: report.regions[i].clone(),
    }
}

/// `roles` kurulabiliyorsa ham madde hesabı.
fn materials_balanced(pair: (&Local, &Local), closing: &Closing) -> bool {
    let types = types();
    roles(pair, closing, &types).is_some_and(|r| are_materials_balanced(&r, &types))
}

/// Bir aylık doğru kayıtlar ve toplumun o ayki girdisi.
struct Month {
    worlds: (World, World),
    report: crate::MonthReport,
    input: MonthInput,
}

impl Month {
    fn play() -> Self {
        let rules = CompanyRules::from_json(include_str!("../../scenarios/food.json")).unwrap();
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
            facilities: world.facilities(REGION).to_vec(),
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
        closing_of(&self.report, I)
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
        match check(
            REGION,
            (&self.old(), new),
            closing,
            (society, &payroll),
            (&types(), None),
        ) {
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

    let changes: [(&str, Change); 39] = [
        ("mal", |c| c.facilities[0].produced += 1),
        ("mal", |c| c.facilities[RAW].produced += 1),
        ("mal", |c| c.facilities[0].demand = 1),
        ("mal", |c| c.facilities[0].sales += 1),
        ("mal", |c| c.facilities[RAW].sales += 1),
        ("mal", |c| c.facilities[0].price += 1),
        ("mal", |c| c.facilities[RAW].opening_stock += 1),
        ("ham madde", |c| c.materials[0][0].opening += 1),
        ("ham madde", |c| c.materials[0][0].used += 1),
        ("ham madde", |c| c.materials[0][0].bought += 1),
        ("ham madde", |c| c.materials[0][0].closing += 1),
        ("ham madde", |c| c.materials[0][0].ordered += 1),
        ("ham madde", |c| c.materials[0][0].cost += 1),
        ("ham madde", |c| c.facilities[RAW].demand += 1),
        ("ham madde", |c| c.facilities[0].purchases += 1),
        ("ham madde", |c| c.facilities[RAW].purchases += 1),
        ("tesis", |c| c.facilities.clear()),
        ("satış", |c| c.region.markets[0].needed += 1),
        ("satış", |c| c.region.markets[0].demand = u64::MAX),
        ("satış", |c| c.region.markets[0].available += 1),
        ("satış", |c| c.region.markets[0].sold += 1),
        ("satış", |c| c.region.markets[0].paid *= 2),
        ("pazar", |c| c.facilities[0].demand += 1),
        ("pazar", |c| c.facilities[0].needed += 1),
        ("pazar", |c| c.region.markets[0].paid -= 1),
        ("pazar", |c| c.region.markets[0].price += 1),
        ("ham madde", |c| c.region.exported[0] += 1),
        ("satış", |c| c.region.essentials *= 2),
        ("kasa", |c| c.facilities[0].wages += 1),
        ("kasa", |c| c.facilities[RAW].closing_cash += 1),
        ("kasa", |c| c.facilities[RAW].inputs += 1),
        ("maaş", |c| c.region.average_wage += 1),
        ("maaş", |c| c.region.other_wage -= 1),
        ("maaş", |c| c.facilities[RAW].premium_bps += 1),
        ("maaş", |c| c.region.pay_balance += 1),
        ("net değer", |c| c.facilities[0].profit += 1),
        ("net değer", |c| c.facilities[RAW].profit += 1),
        ("işçi", |c| c.region.other_posts += 1),
        ("işçi", |c| c.facilities[RAW].jobs += 1),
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
    let cases: [(&str, BothChange); 4] = [
        ("maaş", |new, closing| {
            (
                new.facilities[RAW].company.premium_bps,
                closing.facilities[RAW].premium_bps,
            ) = (200, 200);
        }),
        ("maaş", |new, closing| {
            (new.pay_balance, closing.region.pay_balance) = (1, 1);
        }),
        // Bedava ham madde: ne satıldı ne de parası ödendi.
        ("ham madde", |new, closing| {
            new.facilities[0].materials[0].stock += 1;
            closing.materials[0][0].closing += 1;
            closing.materials[0][0].bought += 1;
        }),
        // Ham madde olmadan yapılan gıda.
        ("ham madde", |new, closing| {
            new.facilities[0].company.stock += 1;
            closing.facilities[0].produced += 1;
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
    let extra = closing.materials[0][0].opening - closing.materials[0][0].used + 1;
    closing.facilities[0].produced += extra;
    closing.materials[0][0].used += extra;
    closing.materials[0][0].bought += extra;
    closing.materials[0][0].ordered += extra;
    closing.facilities[RAW].needed += extra;
    closing.facilities[RAW].demand += extra;
    closing.facilities[RAW].sold += extra;
    closing.facilities[RAW].sales += extra * closing.facilities[RAW].price;
    closing.facilities[0].purchases += extra * closing.facilities[RAW].price;
    assert!(!materials_balanced((&old, &new), &closing));
    closing.materials[0][0].opening += 1;
    closing.materials[0][0].bought -= 1;
    closing.facilities[RAW].sold -= 1;
    closing.facilities[RAW].sales -= closing.facilities[RAW].price;
    closing.facilities[0].purchases -= closing.facilities[RAW].price;
    let mut old = old;
    old.facilities[0].materials[0].stock += 1;
    assert!(materials_balanced((&old, &new), &closing));
}

/// Birim maliyet iki kayıtta aynı olsa da ödenen paradan hesaplanmış olmalıdır.
#[test]
fn material_cost_must_come_from_what_was_paid() {
    let month = Month::play();
    let (old, mut new) = (month.old(), month.end());
    let mut closing = month.closing();
    assert!(closing.materials[0][0].bought > 0);
    assert!(materials_balanced((&old, &new), &closing));
    new.facilities[0].materials[0].cost += 1;
    closing.materials[0][0].cost += 1;
    assert!(!materials_balanced((&old, &new), &closing));
}

/// Ticaret olan ilk ayın kayıtları.
fn trade_month() -> (World, crate::MonthReport, Vec<Freights>) {
    let rules = CompanyRules::from_json(include_str!("../../scenarios/food.json"))
        .unwrap()
        .with_land(
            "grain",
            [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500],
        );
    let json = include_str!("../../../moneywar-society/scenarios/baseline.json");
    let scenario = Scenario::from_json(json).unwrap();
    let history = (Simulation::new(&scenario, &rules).unwrap())
        .run(12)
        .unwrap();
    let month = (history.reports().iter())
        .position(|r| r.routes.iter().any(|route| route.kind == RouteKind::Cheap))
        .unwrap();
    let grain = crate::trade::freights(&rules.trade.unwrap(), 15).unwrap();
    let freights = vec![Freights::default(), grain];
    let (world, report) = (&history.worlds()[month], &history.reports()[month]);
    (world.clone(), report.clone(), freights)
}

type RouteChange = fn(&mut [Closing; Region::COUNT], &mut Vec<Route>);

/// Kendi içinde doğru kaydedilmiş ters gönderi: alıcı aynı ay satar da.
fn send_one_back(closings: &mut [Closing; Region::COUNT], routes: &mut Vec<Route>) {
    let first = routes[0];
    let price = closings[first.to.index()].facilities[RAW].price;
    routes.push(Route {
        from: first.to,
        to: first.from,
        kind: RouteKind::Shortage,
        units: 1,
        price,
        ..first
    });
    let buyer = &mut closings[first.from.index()].materials[first.plant][0];
    buyer.imported += 1;
    buyer.import_cost += price;
    buyer.freight += first.freight;
    let seller = &mut closings[first.to.index()];
    seller.region.exported[RAW] += 1;
    seller.materials[0][0].ordered = 0;
}

#[test]
fn every_shipment_must_be_right_on_its_own() {
    let (world, report, freights) = trade_month();
    let (olds, types) = (world.locals.each_ref(), types());
    let is_right = |change: RouteChange| {
        let mut closings = Region::ALL.map(|region| closing_of(&report, region.index()));
        let mut routes = report.routes.clone();
        change(&mut closings, &mut routes);
        check_trade(&olds, &closings, &routes, (&freights, &types), 1).is_ok()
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
        |c, routes| c[routes[0].from.index()].region.exported[RAW] += 1,
        |c, routes| c[routes[0].to.index()].materials[0][0].imported += 1,
        |c, routes| c[routes[0].to.index()].materials[0][0].import_cost += 1,
        |c, routes| c[routes[0].from.index()].materials[0][0].ordered += 1_000_000,
        |c, routes| c[routes[0].to.index()].materials[0][0].freight += 1,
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
    let mut dear = world.locals[route.to.index()].clone();
    dear.facilities[RAW].company.price = route.price + route.freight;
    let closings = Region::ALL.map(|region| closing_of(&report, region.index()));
    let mut olds = world.locals.each_ref();
    olds[route.to.index()] = &dear;
    let types = types();
    let is_right = |kind| {
        let route = Route { kind, ..route };
        is_route_right(&route, &olds, &closings, (&freights, &types))
    };
    assert!(is_right(RouteKind::Shortage));
    assert!(!is_right(RouteKind::Cheap));
}

#[test]
fn the_wage_must_come_from_the_scenario_and_premium() {
    let month = Month::play();
    let payroll = month.payroll();
    let false_wages: [Change; 3] = [
        |c| c.facilities[RAW].wage += 1,
        |c| c.facilities[RAW].premium_bps += 200,
        |c| {
            (c.region.other_wage, c.facilities[RAW].wage) =
                (c.region.other_wage + 100, c.facilities[RAW].wage + 100);
        },
    ];
    for change in false_wages {
        let mut closing = month.closing();
        change(&mut closing);
        assert!(!is_wage_right(
            &closing.facilities[RAW],
            &closing.region,
            &payroll
        ));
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

/// Gerçek bir ayın Ege kayıtlarına üçüncü bir tesis (tuz, tür 2) eklenir; gıda
/// tesisi ondan yarım birim girdi alır. Tuz tesisi tarlanın kopyasıdır.
struct TwoInputs {
    types: Types,
    old: Local,
    new: Local,
    closing: Closing,
}

/// Tuzun yerel fiyatı, alınan ve ay başı stoğu.
const SALT_PRICE: u64 = 50;
const SALT_BOUGHT: u64 = 20;

fn two_inputs() -> TwoInputs {
    use crate::kinds::{FacilityType, Input, Kind as K};
    let shipped = types();
    let food = shipped.get(K::FOOD).unwrap();
    let raw = shipped.get(K::RAW).unwrap();
    let salt_type = FacilityType {
        kind: K::at(2),
        ..raw.clone()
    };
    let salt = Input {
        good: K::at(2),
        amount_bps: 5_000,
    };
    let bakery = FacilityType {
        inputs: vec![food.inputs[0], salt],
        ..food.clone()
    };
    let types = Types::from_list(vec![bakery, raw.clone(), salt_type]).unwrap();

    let month = Month::play();
    let (mut old, mut new, mut closing) = (month.old(), month.end(), month.closing());
    let produced = closing.facilities[0].produced;
    let used = produced.div_ceil(2);
    let opening = used + 10;
    let closing_stock = opening - used + SALT_BOUGHT;
    let mut salt_plant = old.facilities[RAW].clone();
    salt_plant.kind = K::at(2);
    salt_plant.company.price = SALT_PRICE;
    old.facilities.push(salt_plant.clone());
    new.facilities.push(Plant {
        kind: K::at(2),
        ..new.facilities[RAW].clone()
    });
    old.facilities[0].materials.push(Materials {
        stock: opening,
        cost: 45,
    });
    new.facilities[0].materials.push(Materials {
        stock: closing_stock,
        cost: SALT_PRICE,
    });
    let mut salt_report = closing.facilities[RAW].clone();
    (salt_report.needed, salt_report.demand) = (25, 25);
    (salt_report.sold, salt_report.price) = (SALT_BOUGHT, SALT_PRICE);
    salt_report.sales = SALT_BOUGHT * SALT_PRICE;
    closing.facilities.push(salt_report);
    closing.facilities[0].purchases += SALT_BOUGHT * SALT_PRICE;
    let mut m = closing.materials[0][0].clone();
    (m.opening, m.used, m.missing, m.ordered) = (opening, used, 0, 25);
    (m.bought, m.imported, m.cheap, m.import_cost, m.freight) = (SALT_BOUGHT, 0, 0, 0, 0);
    (m.closing, m.cost, m.value) = (closing_stock, SALT_PRICE, 40);
    closing.materials[0].push(m);
    closing.materials.push(Vec::new());
    closing.region.exported.push(0);
    closing.region.exported_abroad.push(0);
    closing.region.abroad_wanted.push(0);
    TwoInputs {
        types,
        old,
        new,
        closing,
    }
}

impl TwoInputs {
    fn balanced(&self) -> bool {
        let pair = (&self.old, &self.new);
        roles(pair, &self.closing, &self.types)
            .is_some_and(|r| are_materials_balanced(&r, &self.types))
    }
}

/// İki girdili tesiste her girdi kendi kaydıyla tutar: ikinci girdideki tek bir
/// yanlış sayı, ya da ikinci girdinin bedelinin birinciye yazılması yakalanır.
#[test]
fn a_false_record_on_the_second_input_is_caught() {
    type TwoChange = fn(&mut TwoInputs);
    let fixture = two_inputs();
    assert!(fixture.balanced());
    let changes: [TwoChange; 9] = [
        |f| f.closing.materials[0][1].bought += 1,
        |f| f.closing.materials[0][1].used += 1,
        |f| f.closing.materials[0][1].opening += 1,
        |f| f.closing.materials[0][1].ordered += 1,
        |f| {
            f.closing.materials[0][1].cost += 1;
            f.new.facilities[0].materials[1].cost += 1;
        },
        |f| f.new.facilities[0].materials[1].stock += 1,
        |f| f.closing.facilities[2].demand += 1,
        // Tuz parası tahılın maliyetine yazılır: toplam ödeme aynı kalır.
        |f| {
            let grain = &mut f.closing.materials[0][0];
            let cost =
                (grain.cost * grain.bought + SALT_BOUGHT * SALT_PRICE).div_ceil(grain.bought);
            grain.cost = cost;
            f.new.facilities[0].materials[0].cost = cost;
            f.closing.materials[0][1].cost = f.old.facilities[0].materials[1].cost;
            f.new.facilities[0].materials[1].cost = f.old.facilities[0].materials[1].cost;
        },
        // İkinci girdi tamamen unutulur.
        |f| {
            f.closing.materials[0].pop();
        },
    ];
    for (i, change) in changes.into_iter().enumerate() {
        let mut fixture = two_inputs();
        change(&mut fixture);
        assert!(!fixture.balanced(), "#{i}");
    }
}
