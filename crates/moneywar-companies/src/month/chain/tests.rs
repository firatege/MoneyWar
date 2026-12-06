//! Yalnız test için kurulan bir mal zinciri dünyası (gönderilen kurallar değil):
//! yedi bölgenin her birinde fırın, değirmen, tuz ve tahıl tesisi.
//!
//! - fırın (tür 0): un (1) bir birim, tuz (2) yarım birim kullanır; hanelere satar;
//! - değirmen (1): tahıl (3) iki birim, tuz (2) 0,2 birim kullanır;
//! - tuz (2) ve tahıl (3): girdisiz.
//!
//! Katmanlar: fırın 0, değirmen 1, tuz ve tahıl 2. Tuzun her bölgede iki alıcısı
//! vardır (fırın ve değirmen); fırın iki malı iki ayrı pazardan alır.

use super::*;
use crate::{
    Company, Decision, MarketReport, Materials, PayDecision,
    company::Streaks,
    finance::tests::{ready, rules},
    kinds::{FacilityType, Types},
    market::{Order, Sale},
    month::{Desk, PlantDesk, Sold},
    plan::Plan,
    setup::{Conditions, Rulebook, Setup, Shared},
    staff::Staffing,
};

const FLOUR: Kind = Kind::RAW;
const SALT: Kind = Kind::at(2);
const GRAIN: Kind = Kind::at(3);

/// Bölgede fırının, değirmenin, tuzun ve tahılın sırası.
const BAKERY: usize = 0;
const MILL: usize = 1;
const SALT_AT: usize = 2;
const GRAIN_AT: usize = 3;

fn plain(number: u16, inputs: &[(u16, u64)]) -> FacilityType {
    crate::kinds::tests::plain(number, inputs)
}

fn types() -> Types {
    Types::from_list(vec![
        plain(0, &[(1, 10_000), (2, 5_000)]),
        plain(1, &[(3, 20_000), (2, 2_000)]),
        plain(2, &[]),
        plain(3, &[]),
    ])
    .unwrap()
}

/// Bir tesisin ay başı: stok, fiyat, beklenen talep, girdi stokları.
#[derive(Debug, Clone)]
struct Spec {
    stock: u64,
    price: u64,
    demand: u64,
    materials: Vec<Materials>,
}

/// Bir bölgenin dört tesisi, tesis sırasıyla.
fn specs() -> [Spec; 4] {
    let m = |stock, cost| Materials { stock, cost };
    [
        Spec {
            stock: 100,
            price: 2_000,
            demand: 100,
            materials: vec![m(150, 500), m(80, 30)],
        },
        Spec {
            stock: 120,
            price: 500,
            demand: 100,
            materials: vec![m(300, 100), m(30, 30)],
        },
        Spec {
            stock: 400,
            price: 30,
            demand: 60,
            materials: Vec::new(),
        },
        Spec {
            stock: 500,
            price: 100,
            demand: 200,
            materials: Vec::new(),
        },
    ]
}

fn desk(spec: &Spec, types: &Types, at: usize) -> PlantDesk {
    let kind = types.all().nth(at).unwrap();
    let company = Company {
        cash: 100_000_000,
        stock: spec.stock,
        jobs: 10,
        staff: 10,
        capacity: 20,
        price: spec.price,
        expected_demand: spec.demand,
        ..ready()
    };
    let now = Conditions {
        wage: 100,
        other_wage: 100,
        labor_wage: 100,
        skilled_wages: [0, 0],
        input_cost: 1,
        outside_cost: 1,
        priced_outside_cost: 1,
        harvest_bps: 10_000,
        has_materials: true,
        allowed: None,
    };
    let plan = Plan {
        jobs: 10,
        needed: 10,
        decision: Decision::Steady,
        streaks: Streaks::default(),
    };
    let prices = specs();
    PlantDesk {
        kind: kind.kind,
        to_households: !types.is_input(kind.kind),
        feeds: kind.feeds,
        basket: kind.basket_bps.is_some(),
        job: kind.job,
        skills: crate::skills::Skills::default(),
        desk: Desk {
            company,
            plan,
            jobs_before: 10,
            now,
            pay_decision: PayDecision::Steady,
        },
        inputs: kind.inputs.clone(),
        materials: spec.materials.clone(),
        input_prices: (kind.inputs.iter())
            .map(|input| prices[input.good.index()].price)
            .collect(),
        input_bps: 10_000,
        base_input_bps: 10_000,
    }
}

fn opening(specs: &[Spec; 4], types: &Types) -> Opening {
    Opening {
        desks: (0..4).map(|at| desk(&specs[at], types, at)).collect(),
        shared: Shared {
            other_posts: 0,
            other_wage: 100,
            basket: 1,
            essentials: 1,
        },
        average_wage: 100,
        pay_balance: 0,
        state_pay: 0,
        wage_bonus: 0,
    }
}

const STAFF: Staffing = Staffing {
    staff: 10,
    skilled: [0, 0],
    moved: 0,
    carry: 0,
    part: 0,
};

/// Sıfırıncı katman: fırın hanelere satar, üretir ve sipariş verir (`make_food`'un
/// işi); diğerleri satışlarını bekler.
fn middle(office: &Office, opening: &Opening) -> Midmonth {
    let bakery = &opening.desks[BAKERY];
    let sale = Sale {
        demand: 100,
        sold: 100,
        money: 100 * bakery.desk.company.price,
    };
    let sold = Sold { needed: 100, sale };
    let stages = (opening.desks.iter())
        .map(|plant| {
            if plant.to_households {
                let rules = office.rules.of(plant.kind).unwrap();
                Stage::Buyer(cook(plant, STAFF, sold, rules).unwrap())
            } else {
                Stage::Waiting(STAFF)
            }
        })
        .collect();
    Midmonth {
        stages,
        others: 0,
        markets: vec![MarketReport {
            good: Kind::FOOD,
            needed: 100,
            demand: 100,
            sold: 100,
            available: 100,
            price: bakery.desk.company.price,
            paid: 100 * bakery.desk.company.price,
            extra_demand: 0,
            extra_sold: 0,
            extra_paid: 0,
        }],
        pay_balance: 0,
        state: Vec::new(),
        extra_budget: 0,
    }
}

/// Yedi bölgenin kurulu ayı.
struct Fixture {
    types: Types,
    setup: Setup,
    rulebooks: Vec<Rulebook>,
    openings: [Opening; N],
}

impl Fixture {
    /// `change`, bölge başına tesis değerlerini değiştirir.
    fn new(change: impl Fn(usize, &mut [Spec; 4])) -> Self {
        let types = types();
        let rulebooks = (Region::ALL.iter())
            .map(|region| Rulebook::new(&rules(), &types, *region).unwrap())
            .collect();
        let openings = std::array::from_fn(|i| {
            let mut specs = specs();
            change(i, &mut specs);
            opening(&specs, &types)
        });
        Self {
            setup: Setup::plain(4, 7),
            types,
            rulebooks,
            openings,
        }
    }

    fn offices(&self) -> [Office<'_>; N] {
        Region::ALL.map(|region| Office {
            region,
            setup: &self.setup,
            rules: &self.rulebooks[region.index()],
            types: &self.types,
            month: 3,
        })
    }

    fn middles(&self) -> [Midmonth; N] {
        let offices = self.offices();
        std::array::from_fn(|i| middle(&offices[i], &self.openings[i]))
    }

    /// Bütün katmanların ticareti; `trade` yoksa yalnız yerel.
    fn trade(&self, trade: Option<&TradeRules>) -> ([Midmonth; N], Traded) {
        // Gönderilen taşıma ücreti (15) her mala.
        let freights = match trade {
            Some(rules) => vec![trade::freights(rules, 15).unwrap(); 4],
            None => vec![Freights::default(); 4],
        };
        super::trade(
            &self.offices(),
            &self.openings,
            self.middles(),
            (&freights, trade),
            (&[], None),
        )
        .unwrap()
    }
}

fn kitchen(middle: &Midmonth, at: usize) -> &super::super::Kitchen {
    match &middle.stages[at] {
        Stage::Buyer(kitchen) => kitchen,
        Stage::Waiting(_) => panic!("{at} çalışmadı"),
    }
}

fn region_deal(traded: &Traded, i: usize, good: Kind) -> &RegionDeal {
    let found = traded.deals[i].iter().find(|(g, _)| *g == good);
    &found.expect("malın ticareti var").1
}

fn local_units(traded: &Traded, i: usize, good: Kind) -> u64 {
    let deal = region_deal(traded, i, good);
    deal.deals.iter().map(|d| d.local.units).sum()
}

/// Mallar katman sırasıyla satılır: önce un (1. katman), sonra tuz ve tahıl.
/// Her tesis ayı bitirir; satıcının satışı, alıcılarının yerel alımıdır.
#[test]
fn goods_are_traded_layer_by_layer() {
    let fixture = Fixture::new(|_, _| {});
    let (middles, traded) = fixture.trade(None);
    for (i, middle) in middles.iter().enumerate() {
        let goods: Vec<Kind> = traded.deals[i].iter().map(|(g, _)| *g).collect();
        assert_eq!(goods, [FLOUR, SALT, GRAIN]);
        for (at, good) in [(MILL, FLOUR), (SALT_AT, SALT), (GRAIN_AT, GRAIN)] {
            let sold = kitchen(middle, at).shift.sale.sold;
            assert_eq!(sold, local_units(&traded, i, good), "bölge {i} tesis {at}");
            assert!(sold > 0);
        }
        // Tuzu iki tesis alır; tahılı yalnız değirmen.
        let buyers = |good| -> Vec<usize> {
            let deal = region_deal(&traded, i, good);
            deal.deals.iter().map(|d| d.plant).collect()
        };
        assert_eq!(
            (buyers(FLOUR), buyers(SALT), buyers(GRAIN)),
            (vec![BAKERY], vec![BAKERY, MILL], vec![MILL])
        );
    }
    assert!(traded.routes.is_empty());
}

/// Bugünkü gıda/tarla zamanlaması: satıcı ay başındaki stoğundan satar; bu ayın
/// üretimi alıcıya bu ay gitmez. Değirmenin ay başı stoğu yoksa fırın un
/// alamaz, değirmen bu ay üretse de.
#[test]
fn this_months_output_reaches_the_buyer_next_month() {
    let empty = Fixture::new(|_, specs| specs[MILL].stock = 0);
    let (middles, traded) = empty.trade(None);
    let mill = kitchen(&middles[0], MILL);
    assert!(mill.shift.made > 0, "değirmen bu ay üretir");
    assert_eq!(local_units(&traded, 0, FLOUR), 0, "ama bu ay satamaz");
    // Stok varsa fırının siparişi ay başı stoktan karşılanır.
    let full = Fixture::new(|_, _| {});
    let (middles, traded) = full.trade(None);
    let bakery = kitchen(&middles[0], BAKERY);
    let ordered = bakery.bins[0].order.units;
    assert_eq!(local_units(&traded, 0, FLOUR), ordered.min(120));
    // Değirmen yalnız ay başındaki tahılla üretir; aldığı tahıl kalan stoğa eklenir.
    let mill = kitchen(&middles[0], MILL);
    assert_eq!(mill.bins[0].used + mill.bins[0].left, 300);
}

/// Her malın tezgâhı yalnız kendi alıcılarının o maldaki siparişini taşır; her
/// alıcının siparişi ve parası o girdinin kendi siparişidir.
#[test]
fn each_good_has_its_own_stall() {
    let fixture = Fixture::new(|_, _| {});
    let (opening, office) = (&fixture.openings[0], fixture.offices()[0]);
    let mut middle = middle(&office, opening);
    let layer = [FLOUR];
    let flour = stall(opening, &middle, FLOUR).unwrap();
    let bakery = kitchen(&middle, BAKERY);
    assert_eq!((flour.price, flour.stock), (500, 120));
    assert_eq!(flour.buyers.len(), 1);
    assert_eq!(
        (flour.buyers[0].plant, flour.buyers[0].order),
        (BAKERY, bakery.bins[0].order)
    );
    // Mill henüz sipariş vermedi: tuz satılamaz.
    assert!(stall(opening, &middle, SALT).is_err());
    let deals = [(
        FLOUR,
        trade::settle(
            FLOUR,
            &std::array::from_fn(|_| flour.clone()),
            &Freights::default(),
            None,
            None,
            false,
        )
        .unwrap()
        .deals[0]
            .clone(),
    )];
    middle = office
        .work_layer(opening, middle, (&layer, None), &deals)
        .unwrap();
    let salt = stall(opening, &middle, SALT).unwrap();
    let orders: Vec<(usize, Order)> = salt.buyers.iter().map(|b| (b.plant, b.order)).collect();
    let (bakery, mill) = (kitchen(&middle, BAKERY), kitchen(&middle, MILL));
    assert_eq!(
        orders,
        [(BAKERY, bakery.bins[1].order), (MILL, mill.bins[1].order)]
    );
    assert_eq!((salt.price, salt.stock), (30, 400));
    // Kıtlık sınırı her alıcının kendi girdisine göredir.
    let cap = |plant: &PlantDesk, i| {
        inputs::highest(
            (plant.desk.company.price, 1),
            (&plant.inputs, &plant.materials),
            i,
        )
        .unwrap()
    };
    let highest: Vec<u64> = salt.buyers.iter().map(|b| b.highest).collect();
    assert_eq!(
        highest,
        [cap(&opening.desks[BAKERY], 1), cap(&opening.desks[MILL], 1)]
    );
    let grain = stall(opening, &middle, GRAIN).unwrap();
    assert_eq!(
        grain.buyers.iter().map(|b| b.plant).collect::<Vec<_>>(),
        [MILL]
    );
}

/// İki girdili fırın her girdiyi kendi pazarından, o malın fiyatıyla alır;
/// ödemesi girdi başına ayrıdır.
#[test]
fn a_two_input_plant_buys_each_input_from_its_own_market() {
    let fixture = Fixture::new(|_, _| {});
    let (_, traded) = fixture.trade(None);
    let flour = deal_of(&traded.deals[0], FLOUR, BAKERY).unwrap();
    let salt = deal_of(&traded.deals[0], SALT, BAKERY).unwrap();
    assert!(flour.local.units > 0 && salt.local.units > 0);
    assert_eq!(flour.local.paid, flour.local.units * 500);
    assert_eq!(salt.local.paid, salt.local.units * 30);
    assert_ne!(flour.ordered, salt.ordered);
    let mill_salt = deal_of(&traded.deals[0], SALT, MILL).unwrap();
    assert_eq!(mill_salt.local.paid, mill_salt.local.units * 30);
    assert!(
        deal_of(&traded.deals[0], GRAIN, BAKERY).is_err(),
        "fırın tahıl almaz"
    );
    assert!(
        deal_of(&traded.deals[0], FLOUR, MILL).is_err(),
        "değirmen un almaz"
    );
}

/// Mallar birbirinden bağımsız çözülür: tahılın arzı değişince tuzun ve unun
/// alım satımı aynı kalır; tuz kıt olunca da un ve tahıl aynı kalır.
#[test]
fn goods_settle_independently() {
    let trade = rules().trade.clone();
    let base = Fixture::new(|_, _| {});
    let poor_grain = Fixture::new(|i, specs| {
        if i == 2 {
            specs[GRAIN_AT].stock = 5;
            specs[GRAIN_AT].price = 140;
        }
    });
    let (_, a) = base.trade(trade.as_ref());
    let (_, b) = poor_grain.trade(trade.as_ref());
    let goods = |traded: &Traded, good: Kind| -> Vec<RegionDeal> {
        (0..N)
            .map(|i| region_deal(traded, i, good).clone())
            .collect()
    };
    assert_ne!(goods(&a, GRAIN), goods(&b, GRAIN));
    assert_eq!(goods(&a, SALT), goods(&b, SALT));
    assert_eq!(goods(&a, FLOUR), goods(&b, FLOUR));
    let routes = |traded: &Traded, good| -> Vec<Route> {
        traded
            .routes
            .iter()
            .filter(|r| r.good == good)
            .copied()
            .collect()
    };
    assert!(!routes(&b, GRAIN).is_empty(), "kıt tahıl dışarıdan gelir");
    assert!(routes(&b, SALT).is_empty() && routes(&b, FLOUR).is_empty());
    let poor_salt = Fixture::new(|i, specs| {
        if i == 2 {
            specs[SALT_AT].stock = 10;
        }
    });
    let (_, c) = poor_salt.trade(trade.as_ref());
    assert_ne!(goods(&a, SALT), goods(&c, SALT));
    assert_eq!(goods(&a, GRAIN), goods(&c, GRAIN));
    assert_eq!(goods(&a, FLOUR), goods(&c, FLOUR));
    assert!(routes(&c, SALT).iter().all(|r| r.to == Region::ALL[2]));
}

/// Kıt tuz, iki alıcısına siparişleriyle orantılı bölünür (aşağı yuvarlanır);
/// un ve tahıl bundan etkilenmez.
#[test]
fn scarce_stock_is_shared_pro_rata_per_good() {
    let fixture = Fixture::new(|_, specs| specs[SALT_AT].stock = 41);
    let (middles, traded) = fixture.trade(None);
    let (bakery, mill) = (kitchen(&middles[0], BAKERY), kitchen(&middles[0], MILL));
    let (a, b) = (bakery.bins[1].order.units, mill.bins[1].order.units);
    assert!(a + b > 41);
    let salt = region_deal(&traded, 0, SALT);
    let got: Vec<(usize, u64)> = salt
        .deals
        .iter()
        .map(|d| (d.plant, d.local.units))
        .collect();
    assert_eq!(got, [(BAKERY, 41 * a / (a + b)), (MILL, 41 * b / (a + b))]);
    let full = Fixture::new(|_, _| {});
    let (_, plenty) = full.trade(None);
    assert_eq!(
        region_deal(&traded, 0, FLOUR),
        region_deal(&plenty, 0, FLOUR)
    );
    assert_eq!(
        region_deal(&traded, 0, GRAIN),
        region_deal(&plenty, 0, GRAIN)
    );
}

/// Alıcıların tezgâhtaki sırası sonucu değiştirmez: her alım tesisin sırasıyla
/// bulunur.
#[test]
fn buyer_order_does_not_change_results() {
    let trade_rules = rules().trade.clone().unwrap();
    let freights = trade::freights(&trade_rules, 15).unwrap();
    let fixture = Fixture::new(|i, specs| {
        specs[SALT_AT].stock = [41, 400, 900, 30, 400, 60, 400][i];
        specs[SALT_AT].price = [30, 30, 26, 30, 31, 30, 29][i];
    });
    let (_, traded) = fixture.trade(Some(&trade_rules));
    let mut middles = fixture.middles();
    let offices = fixture.offices();
    // Un ve değirmenin işi, ticaretin kendisiyle yeniden kurulur.
    for (i, middle) in middles.iter_mut().enumerate() {
        let taken = std::mem::replace(
            middle,
            Midmonth {
                stages: Vec::new(),
                others: 0,
                markets: middle.markets.clone(),
                pay_balance: 0,
                state: Vec::new(),
                extra_budget: 0,
            },
        );
        let flour = [(FLOUR, region_deal(&traded, i, FLOUR).clone())];
        *middle = offices[i]
            .work_layer(&fixture.openings[i], taken, (&[FLOUR], None), &flour)
            .unwrap();
    }
    let stalls: [Stall; N] =
        std::array::from_fn(|i| stall(&fixture.openings[i], &middles[i], SALT).unwrap());
    let reversed = stalls.clone().map(|mut s| {
        s.buyers.reverse();
        s
    });
    let settled = trade::settle(SALT, &stalls, &freights, Some(&trade_rules), None, false).unwrap();
    let (forward, routes) = (settled.deals, settled.routes);
    let backward = (trade::settle(SALT, &reversed, &freights, Some(&trade_rules), None, false))
        .unwrap()
        .deals;
    assert!(!routes.is_empty(), "tuz bölgeler arasında taşınır");
    for i in 0..N {
        for plant in [BAKERY, MILL] {
            let one = [(SALT, forward[i].clone())];
            let other = [(SALT, backward[i].clone())];
            assert_eq!(
                deal_of(&one, SALT, plant).unwrap(),
                deal_of(&other, SALT, plant).unwrap()
            );
        }
        assert_eq!(&forward[i], region_deal(&traded, i, SALT));
    }
}

// --- Toplum bağı (1.5): hangi malın hangi arzı beslediği tür tablosundan. ---

/// Fırının malı gıda arzını besler; diğer türler aynı.
fn fed_types() -> Types {
    let list = types().all().cloned().collect::<Vec<_>>();
    let mut list = list;
    list[BAKERY].feeds = Some(crate::kinds::Feed::Food);
    Types::from_list(list).unwrap()
}

/// Gönderilen baseline senaryosunun (kuruş) ilk ayı: girdi ve toplumun raporu.
fn first_month() -> (moneywar_society::MonthInput, moneywar_society::StepReport) {
    use moneywar_society::{Scenario, State};
    let json = include_str!("../../../../moneywar-society/scenarios/baseline.json");
    let scenario = crate::in_kurus(&Scenario::from_json(json).unwrap());
    let input = scenario.input(1);
    let state = State::new(&scenario).unwrap();
    let (_, report) = moneywar_society::step(&state, &input).unwrap();
    (input, report)
}

/// Arz besleyen malın hane talebi beslediği ihtiyacın paranın yettiği kısmıdır;
/// arz beslemeyen tüketim malının (fırın, gıdaya bağlanmamış) hane alıcısı yoktur.
#[test]
fn only_a_good_that_feeds_a_supply_has_household_buyers() {
    use moneywar_society::Need;
    let (_, report) = first_month();
    let spec = &specs()[BAKERY];
    let unfed = desk(spec, &types(), BAKERY);
    let sold = super::super::household_sale(&unfed, &report, Region::Ege).unwrap();
    let none = (
        sold.needed,
        sold.sale.demand,
        sold.sale.sold,
        sold.sale.money,
    );
    assert_eq!(none, (0, 0, 0, 0));
    let fed = desk(spec, &fed_types(), BAKERY);
    let sold = super::super::household_sale(&fed, &report, Region::Ege).unwrap();
    let i = Region::Ege.index();
    let needed = report.wellbeing[i].needs[Need::Food as usize].needed;
    let demand = crate::market::demand(needed, report.income[i].essentials_bps).unwrap();
    assert!(needed > 0 && demand > spec.stock);
    assert_eq!((sold.needed, sold.sale.demand), (needed, demand));
    assert_eq!(sold.sale.sold, spec.stock, "stok yettiği kadar");
    assert_eq!(sold.sale.money, spec.stock * spec.price);
}

/// Sepet malının hane talebi, buradaki kişilerin (gıda ihtiyacı) bir birimi ×
/// temel ihtiyaçtan sonra kalan paranın sepetin kalanına yetme oranıdır
/// (`remaining_bps`); toplumun girdisine arz olarak yazılmaz.
#[test]
fn a_basket_good_is_bought_with_the_remaining_income() {
    use moneywar_society::Need;
    let (input, report) = first_month();
    let mut list: Vec<FacilityType> = types().all().cloned().collect();
    list[BAKERY].basket_bps = Some(1_000);
    let basket = Types::from_list(list).unwrap();
    let spec = Spec {
        stock: 1_000_000,
        ..specs()[BAKERY].clone()
    };
    let sold =
        super::super::household_sale(&desk(&spec, &basket, BAKERY), &report, Region::Ege).unwrap();
    let i = Region::Ege.index();
    let people = report.wellbeing[i].needs[Need::Food as usize].needed;
    let (essential, rest) = (
        report.income[i].essentials_bps,
        report.income[i].remaining_bps,
    );
    assert!(rest > 0 && rest != essential, "{rest} / {essential}");
    let demand = crate::market::demand(people, rest).unwrap();
    assert_eq!(
        (sold.needed, sold.sale.demand, sold.sale.sold),
        (people, demand, demand)
    );
    let openings: [Opening; N] = std::array::from_fn(|_| opening(&specs(), &basket));
    let connected = crate::setup::connect(&input, &openings).unwrap();
    for (before, after) in input.regions.iter().zip(&connected.regions) {
        assert_eq!(after.living.supplies, before.living.supplies);
    }
}

/// Toplumun girdisinde yalnız beslenen arz şirketlerden gelir (tesisin ay başı
/// stoğu); hiçbir malın beslemediği arz senaryoda kalır. Genel işler bütün
/// tesislerin işleridir.
#[test]
fn only_fed_supplies_are_replaced_in_the_society_input() {
    use moneywar_society::Supply;
    let (input, _) = first_month();
    let food = Supply::Food as usize;
    let openings = |types: &Types| std::array::from_fn(|_| opening(&specs(), types));
    let unfed: [Opening; N] = openings(&types());
    let connected = crate::setup::connect(&input, &unfed).unwrap();
    for (before, after) in input.regions.iter().zip(&connected.regions) {
        assert_eq!(after.living.supplies, before.living.supplies);
        assert_eq!(after.economy.posts[0], 4 * 10, "dört tesisin işleri");
    }
    let fed: [Opening; N] = openings(&fed_types());
    let connected = crate::setup::connect(&input, &fed).unwrap();
    for (before, after) in input.regions.iter().zip(&connected.regions) {
        assert_eq!(after.living.supplies[food], specs()[BAKERY].stock);
        let others = |s: &[u64; 5]| [s[1], s[2], s[3], s[4]];
        assert_eq!(
            others(&after.living.supplies),
            others(&before.living.supplies)
        );
    }
}

/// Bir arzı iki mal besleyemez; arz besleyen mal tüketim malı olmalı.
#[test]
fn two_goods_cannot_feed_one_supply() {
    use crate::kinds::Feed;
    let mut list: Vec<FacilityType> = fed_types().all().cloned().collect();
    let mut cake = plain(4, &[(1, 10_000)]);
    cake.feeds = Some(Feed::Food);
    list.push(cake.clone());
    assert!(
        Types::from_list(list.clone()).is_err(),
        "fırın ve pasta gıdayı besler"
    );
    list[BAKERY].feeds = None;
    assert!(
        Types::from_list(list.clone()).is_ok(),
        "yalnız pasta besler"
    );
    list[MILL].feeds = Some(Feed::Food);
    list[4].feeds = None;
    assert!(
        Types::from_list(list).is_err(),
        "un fırının girdisi, tüketim malı değil"
    );
}
