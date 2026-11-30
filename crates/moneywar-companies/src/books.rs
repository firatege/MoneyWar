//! Her ay sonunda mal, kasa, değer ve işçi hesaplarını kontrol eder.
//!
//! Kayıtlar birbiriyle olduğu kadar toplumun kendi raporuyla da karşılaştırılır;
//! yoksa iki tarafta aynı yanlış sayı kullanıldığında hata görünmezdi.

use moneywar_society::{EconomyInput, Job, Labor, Need, Region, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, RegionReport, Route, RouteKind, company::Local,
    math::BPS, month::Closing, rules::MAX_VALUE, trade::Freights,
};

const GENERAL: usize = Job::General as usize;

/// Maaş hesabının, şirketlerin kayıtlarından bağımsız kaynakları.
#[derive(Debug)]
pub(crate) struct Payroll<'a> {
    /// Gelenler dahil bölgedeki bütün genel işçiler.
    pub general: u64,
    /// Senaryodaki genel işçi maaşı.
    pub other_wage: u64,
    /// Toplumun bu ayki girdisi ve ay sonundaki işçileri.
    pub economy: &'a EconomyInput,
    pub labor: &'a Labor,
}

/// `pair`, bölgenin ay başındaki ve sonundaki durumudur.
pub(crate) fn check(
    region: Region,
    pair: (&Local, &Local),
    closing: &Closing,
    society: &StepReport,
    payroll: &Payroll,
) -> Result<(), CompanyError> {
    let (old, new) = pair;
    let Closing {
        food,
        raw,
        region: r,
    } = closing;
    let companies = [(&old.food, &new.food, food), (&old.raw, &new.raw, raw)];
    let every = |check: fn(&Company, &Company, &CompanyReport) -> bool| {
        companies.iter().all(|(old, new, r)| check(old, new, r))
    };
    let posts = u128::from(society.labor[region.index()].posts[GENERAL]);
    let m = &r.materials;
    let materials = [(m.opening, m.closing, m.value), (0, 0, 0)];
    let books = [
        ("mal", every(are_goods_balanced)),
        ("ham madde", are_materials_balanced(pair, closing)),
        ("satış", is_sale_real(&old.food, closing, society, region)),
        ("kasa", every(is_cash_balanced)),
        (
            "maaş",
            is_pay_balanced(pair, closing)
                && [food, raw].iter().all(|c| is_wage_right(c, r, payroll))
                && are_households_paid(r, society, region, payroll),
        ),
        (
            "net değer",
            (companies.iter().zip(materials))
                .all(|((old, new, r), change)| is_worth_balanced(old, new, r, change)),
        ),
        (
            "işçi",
            every(are_jobs_right)
                && are_workers_balanced(new, r, payroll.general)
                && sum(&[food.jobs, raw.jobs, r.other_posts]) == posts,
        ),
    ];
    match books.into_iter().find(|(_, is_balanced)| !is_balanced) {
        Some((book, _)) => Err(broken(region, society.month, book)),
        None => Ok(()),
    }
}

const fn broken(region: Region, month: u32, book: &'static str) -> CompanyError {
    CompanyError::BooksBroken {
        region: region.name(),
        month,
        book,
    }
}

fn sum(values: &[u64]) -> u128 {
    values.iter().map(|v| u128::from(*v)).sum()
}

fn product(a: u64, b: u64) -> u128 {
    u128::from(a) * u128::from(b)
}

/// Satış stoğu ve talebi aşmaz, geçerli fiyattan yapılır.
fn are_goods_balanced(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    r.opening_stock == old.stock
        && r.sold <= r.demand.min(old.stock)
        && sum(&[old.stock, r.produced]) == sum(&[r.sold, new.stock])
        && r.price == old.price
        && u128::from(r.sales) == product(r.sold, r.price)
}

/// Her birim gıda bir birim ham madde kullanır. Yerelden alınan her birim ve
/// ödenen her kuruş, bölgenin ham madde şirketinin satışıdır; dış alım ve satış
/// `check_trade`'dedir.
fn are_materials_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let (food, raw) = (&closing.food, &closing.raw);
    let m = &closing.region.materials;
    let cost = match m.bought {
        0 => old.materials.cost,
        bought => food.purchases.div_ceil(bought),
    };
    m.opening == old.materials.stock
        && (m.closing, m.cost) == (new.materials.stock, new.materials.cost)
        && m.cost == cost
        && m.used == food.produced
        && m.used <= m.opening
        && sum(&[m.opening, m.bought]) == sum(&[m.used, m.closing])
        && m.bought <= m.ordered
        && sum(&[raw.demand, m.cheap]) == sum(&[m.ordered, m.exported])
        && (raw.needed, raw.purchases) == (raw.demand, 0)
        && sum(&[raw.sold, m.imported]) == sum(&[m.bought, m.exported])
        && u128::from(food.purchases) + product(m.exported, raw.price)
            == sum(&[raw.sales, m.import_cost, m.freight])
}

/// Bölgelerin dış alım, satış ve taşıma kayıtları gönderilerle aynı olmalı.
/// `sellers`, ay başındaki ham madde şirketleridir.
pub(crate) fn check_trade(
    sellers: &[&Company; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    routes: &[Route],
    freights: &Freights,
    month: u32,
) -> Result<(), CompanyError> {
    let wrong = (Region::ALL.into_iter()).find(|region| {
        let m = &closings[region.index()].region.materials;
        let inward = || routes.iter().filter(|route| route.to == *region);
        let units = |route: &Route| u128::from(route.units);
        let imported: u128 = inward().map(units).sum();
        let cheap = inward().filter(|route| route.kind == RouteKind::Cheap);
        let goods = inward().map(|r| product(r.units, sellers[r.from.index()].price));
        let freight = inward().map(|r| {
            let cost = freights[r.from.index()][region.index()];
            cost.map_or(u128::MAX, |cost| product(r.units, cost))
        });
        let outward = routes.iter().filter(|route| route.from == *region);
        let exported: u128 = outward.map(units).sum();
        let is_right = (imported, exported) == (m.imported.into(), m.exported.into())
            && cheap.map(units).sum::<u128>() == m.cheap.into()
            && goods.sum::<u128>() == m.import_cost.into()
            && freight.fold(0, u128::saturating_add) == m.freight.into()
            && (imported == 0 || exported == 0)
            && inward().all(|route| route.from != *region);
        !is_right
    });
    let wrong = wrong.or_else(|| {
        let bad = (routes.iter()).find(|r| !is_route_right(r, sellers, closings, freights));
        bad.map(|route| route.to)
    });
    match wrong {
        Some(region) => Err(broken(region, month, "ticaret")),
        None => Ok(()),
    }
}

/// Toplamlar tutsa bile her gönderinin kendi fiyatı, taşıması ve nedeni doğru
/// olmalı; satıcının kendi bölgesinin siparişi ayrılmış olmalı.
fn is_route_right(
    route: &Route,
    sellers: &[&Company; Region::COUNT],
    closings: &[Closing; Region::COUNT],
    freights: &Freights,
) -> bool {
    let (from, to) = (route.from.index(), route.to.index());
    let seller = &closings[from].region.materials;
    let is_cheaper = sum(&[route.price, route.freight]) < u128::from(sellers[to].price);
    route.units > 0
        && route.price == sellers[from].price
        && Some(route.freight) == freights[from][to]
        && (route.kind == RouteKind::Shortage || is_cheaper)
        && sum(&[seller.ordered, seller.exported]) <= u128::from(sellers[from].stock)
}

/// Gıda satışı ihtiyacı ve gıdaya yeten parayı aşmamalı; stok yettikçe bütün
/// talep karşılanmalı. Başka bölgeden gelenler oradaki geçim masrafını her
/// zaman öder; bu, toplum kodunun kuralıdır.
fn is_sale_real(old: &Company, closing: &Closing, society: &StepReport, region: Region) -> bool {
    let i = region.index();
    let (food, essentials) = (&closing.food, closing.region.essentials);
    let money: u128 = (society.income[i].groups.iter())
        .map(|g| u128::from(g.income).min(product(g.people, essentials)))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let budget = money + product(incoming, essentials);
    food.needed == society.wellbeing[i].needs[Need::Food as usize].needed
        && food.demand <= food.needed
        && food.sold == food.demand.min(old.stock)
        && product(food.sales, essentials) <= budget * u128::from(food.price)
}

fn is_cash_balanced(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    let income = sum(&[old.cash, r.sales, r.injection]);
    let paid = [r.wages, r.inputs, r.purchases, r.construction, r.payout];
    u128::from(r.wages) == product(new.staff, r.wage)
        && r.closing_cash == new.cash
        && income == sum(&paid) + u128::from(new.cash)
}

/// Diğer maaş senaryodan gelir; şirketin maaşı prim kadar fazladır.
fn is_wage_right(company: &CompanyReport, r: &RegionReport, payroll: &Payroll) -> bool {
    let other = u128::from(r.other_wage);
    let full = u128::from(BPS);
    let wage = other + other * u128::from(company.premium_bps) / full;
    let limit = other.max(u128::from(MAX_VALUE));
    r.other_wage == payroll.other_wage && u128::from(company.wage) == wage.min(limit)
}

/// Toplumun ödediği bütün maaşlardan diğer meslekler çıkınca, bölgenin kendi
/// genel işçilerinin ortalama maaşı kalır.
fn are_households_paid(
    r: &RegionReport,
    society: &StepReport,
    region: Region,
    payroll: &Payroll,
) -> bool {
    let (economy, labor) = (payroll.economy, payroll.labor);
    let jobs: u128 = (Job::ALL.into_iter())
        .filter(|job| *job != Job::General)
        .map(|job| product(labor.employed_in(job), economy.wages[job as usize]))
        .sum();
    let apprentices = product(labor.apprentices, economy.apprentice_wage);
    let general = product(labor.employed_in(Job::General), r.average_wage);
    u128::from(society.income[region.index()].wages) == jobs + apprentices + general
        && economy.wages[GENERAL] == r.average_wage
}

/// Hanelere ödenen ortalama maaş = işverenlerin borcu + hesaptaki değişim.
fn is_pay_balanced((old, new): (&Local, &Local), closing: &Closing) -> bool {
    let r = &closing.region;
    let signed = |value: u128| i128::try_from(value).ok();
    let sides = [
        (new.food.staff, closing.food.wage),
        (new.raw.staff, closing.raw.wage),
        (r.other_staff, r.other_wage),
    ];
    let due = sides.iter().map(|(staff, wage)| product(*staff, *wage));
    let paid = (sides.iter()).map(|(staff, _)| product(*staff, r.average_wage));
    let change = i128::from(new.pay_balance) - i128::from(old.pay_balance);
    let balances = signed(paid.sum()).zip(signed(due.sum()));
    let highest = closing.food.wage.max(closing.raw.wage);
    balances.is_some_and(|(paid, due)| paid - due == change)
        && r.pay_balance == new.pay_balance
        && closing.food.premium_bps == new.food.premium_bps
        && closing.raw.premium_bps == new.raw.premium_bps
        && (r.other_wage..=highest).contains(&r.average_wage)
}

/// `(önce, sonra, birim değeri)` olarak stok değişiminin değeri.
fn change((old, new, value): (u64, u64, u64)) -> i128 {
    (i128::from(new) - i128::from(old)) * i128::from(value)
}

/// Kâr yeniden hesaplanır; net değer kâr, kâr payı, yeni sahibin parası ve
/// kapanan iş yerleri kadar değişir.
fn is_worth_balanced(
    old: &Company,
    new: &Company,
    r: &CompanyReport,
    materials: (u64, u64, u64),
) -> bool {
    let places = |c: &Company| i128::from(c.capacity) + c.project.map_or(0, |p| p.places.into());
    let goods = change((old.stock, new.stock, r.stock_value)) + change(materials);
    let built = (places(new) - places(old)) * i128::from(r.place_value);
    let closed = i128::from(r.closed_places) * i128::from(r.place_value);
    let profit =
        i128::from(r.sales) - i128::from(r.wages) - i128::from(r.inputs) - i128::from(r.purchases)
            + goods;
    let expected = profit + i128::from(r.injection) - i128::from(r.payout) - closed;
    i128::from(r.profit) == profit && change((old.cash, new.cash, 1)) + goods + built == expected
}

fn are_jobs_right(old: &Company, new: &Company, r: &CompanyReport) -> bool {
    new.staff <= new.jobs && new.jobs == r.jobs && r.jobs <= old.capacity
}

fn are_workers_balanced(new: &Local, r: &RegionReport, general: u64) -> bool {
    r.other_staff <= r.other_posts
        && sum(&[new.food.staff, new.raw.staff, r.other_staff]) == u128::from(general)
}

#[cfg(test)]
mod tests {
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
            let rules = FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap();
            let json = include_str!("../../moneywar-society/scenarios/baseline.json");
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
                food: world.company(REGION).clone(),
                raw: world.raw_company(REGION).clone(),
                materials: *world.materials(REGION),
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
                food: self.report.food[I].clone(),
                raw: self.report.raw[I].clone(),
                region: self.report.regions[I].clone(),
            }
        }

        fn payroll(&self) -> Payroll<'_> {
            let closing = self.closing();
            let other = closing.region.other_staff;
            Payroll {
                general: closing.food.staff + closing.raw.staff + other,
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

        let changes: [(&str, Change); 30] = [
            ("mal", |c| c.food.produced += 1),
            ("mal", |c| c.raw.produced += 1),
            ("mal", |c| c.food.demand = 1),
            ("mal", |c| c.food.sales += 1),
            ("mal", |c| c.raw.sales += 1),
            ("mal", |c| c.food.price += 1),
            ("mal", |c| c.raw.opening_stock += 1),
            ("ham madde", |c| c.region.materials.opening += 1),
            ("ham madde", |c| c.region.materials.used += 1),
            ("ham madde", |c| c.region.materials.bought += 1),
            ("ham madde", |c| c.region.materials.closing += 1),
            ("ham madde", |c| c.region.materials.ordered += 1),
            ("ham madde", |c| c.region.materials.cost += 1),
            ("ham madde", |c| c.raw.demand += 1),
            ("ham madde", |c| c.food.purchases += 1),
            ("ham madde", |c| c.raw.purchases += 1),
            ("satış", |c| c.food.demand += 1),
            ("satış", |c| c.food.needed += 1),
            ("satış", |c| c.region.essentials *= 2),
            ("kasa", |c| c.food.wages += 1),
            ("kasa", |c| c.raw.closing_cash += 1),
            ("kasa", |c| c.raw.inputs += 1),
            ("maaş", |c| c.region.average_wage += 1),
            ("maaş", |c| c.region.other_wage -= 1),
            ("maaş", |c| c.raw.premium_bps += 1),
            ("maaş", |c| c.region.pay_balance += 1),
            ("net değer", |c| c.food.profit += 1),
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
        let cases: [(&str, BothChange); 4] = [
            ("maaş", |new, closing| {
                (new.raw.premium_bps, closing.raw.premium_bps) = (200, 200);
            }),
            ("maaş", |new, closing| {
                (new.pay_balance, closing.region.pay_balance) = (1, 1);
            }),
            // Bedava ham madde: ne satıldı ne de parası ödendi.
            ("ham madde", |new, closing| {
                new.materials.stock += 1;
                closing.region.materials.closing += 1;
                closing.region.materials.bought += 1;
            }),
            // Ham madde olmadan yapılan gıda.
            ("ham madde", |new, closing| {
                new.food.stock += 1;
                closing.food.produced += 1;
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
        let extra = closing.region.materials.opening - closing.region.materials.used + 1;
        closing.food.produced += extra;
        closing.region.materials.used += extra;
        closing.region.materials.bought += extra;
        closing.region.materials.ordered += extra;
        closing.raw.needed += extra;
        closing.raw.demand += extra;
        closing.raw.sold += extra;
        closing.raw.sales += extra * closing.raw.price;
        closing.food.purchases += extra * closing.raw.price;
        assert!(!are_materials_balanced((&old, &new), &closing));
        closing.region.materials.opening += 1;
        closing.region.materials.bought -= 1;
        closing.raw.sold -= 1;
        closing.raw.sales -= closing.raw.price;
        closing.food.purchases -= closing.raw.price;
        let mut old = old;
        old.materials.stock += 1;
        assert!(are_materials_balanced((&old, &new), &closing));
    }

    /// Birim maliyet iki kayıtta aynı olsa da ödenen paradan hesaplanmış olmalıdır.
    #[test]
    fn material_cost_must_come_from_what_was_paid() {
        let month = Month::play();
        let (old, mut new) = (month.old(), month.end());
        let mut closing = month.closing();
        assert!(closing.region.materials.bought > 0);
        assert!(are_materials_balanced((&old, &new), &closing));
        new.materials.cost += 1;
        closing.region.materials.cost += 1;
        assert!(!are_materials_balanced((&old, &new), &closing));
    }

    /// Ticaret olan ilk ayın kayıtları.
    fn trade_month() -> (World, crate::MonthReport, Freights) {
        let rules = FoodRules {
            land_bps: [9_000, 11_000, 12_000, 10_000, 10_500, 8_000, 11_500],
            ..FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap()
        };
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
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
        let buyer = &mut closings[first.from.index()].region.materials;
        buyer.imported += 1;
        buyer.import_cost += price;
        buyer.freight += first.freight;
        let seller = &mut closings[first.to.index()].region.materials;
        seller.exported += 1;
        seller.ordered = 0;
    }

    #[test]
    fn every_shipment_must_be_right_on_its_own() {
        let (world, report, freights) = trade_month();
        let sellers = Region::ALL.map(|region| world.raw_company(region));
        let is_right = |change: RouteChange| {
            let mut closings = Region::ALL.map(|region| Closing {
                food: report.food[region.index()].clone(),
                raw: report.raw[region.index()].clone(),
                region: report.regions[region.index()].clone(),
            });
            let mut routes = report.routes.clone();
            change(&mut closings, &mut routes);
            check_trade(&sellers, &closings, &routes, &freights, 1).is_ok()
        };
        assert!(is_right(|_, _| {}));
        let mistakes: [RouteChange; 10] = [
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
            |c, routes| c[routes[0].from.index()].region.materials.exported += 1,
            |c, routes| c[routes[0].to.index()].region.materials.import_cost += 1,
            |c, routes| c[routes[0].from.index()].region.materials.ordered += 1_000_000,
            |c, routes| c[routes[0].to.index()].region.materials.freight += 1,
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
            food: report.food[region.index()].clone(),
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
}
