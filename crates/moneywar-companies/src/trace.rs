//! Kanonik iz: oyunun her ayı sabit biçimli metin olarak yazılır ve elle
//! yazılmış FNV-1a 64 karmasıyla karılır. Biçim, yapıların ve JSON'un biçiminden
//! bağımsızdır: yapılar değişince yalnız buradaki okuyan kod değişir, iz aynı
//! kalır. "Davranış aynı" iddiası bu karmayla kanıtlanır
//! (`docs/goods-chains-plan.md`, 4.1).
//!
//! Satır biçimi: `etiket sayı sayı …\n`; sayılar ondalık, eksi işaretli olabilir.
//! Sıra: ay başlığı, toplum, bölge başına tesisler (bölgedeki sırayla) ve defterleri,
//! firmalar, ayın kayıtları (tesis, bölge, pazar, firma, işler, gönderiler).

use std::fmt::Write as _;

use moneywar_society::{Region, Scenario};
use serde::Deserialize;
use serde_json::Value;

use crate::{
    Company, CompanyError, CompanyReport, CompanyRules, Holdings, Materials, MaterialsReport,
    MonthReport, Plant, Simulation, World,
};

/// FNV-1a 64'ün başlangıç değeri ve çarpanı.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// Hazır senaryolar; geliştirme dünyaları bunlardan kurulur.
pub const SCENARIOS: [&str; 10] = [
    "aging",
    "away",
    "baseline",
    "craft",
    "crisis",
    "growing",
    "migration",
    "mixed",
    "price_crisis",
    "together",
];

/// Senaryo JSON'undaki bölge anahtarları, `Region::ALL` sırasıyla.
const REGION_KEYS: [&str; Region::COUNT] = [
    "marmara",
    "ege",
    "akdeniz",
    "ic_anadolu",
    "karadeniz",
    "dogu_anadolu",
    "guneydogu_anadolu",
];

/// `bytes`'ı karmaya katar (FNV-1a 64).
#[must_use]
pub fn fnv1a(hash: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(hash, |h, b| (h ^ u64::from(*b)).wrapping_mul(FNV_PRIME))
}

/// `worlds/dev.json`'daki bir geliştirme dünyası: senaryo ve bölge başına çocuk
/// kaydırması (aynı sayıda yaşlı eksilir). Diğer alanlar okunmaz.
#[derive(Debug, Clone, Deserialize)]
pub struct DevWorld {
    pub scenario: String,
    pub children: Vec<i64>,
}

/// Geliştirme dünyalarının listesi.
pub fn dev_worlds(json: &str) -> Result<Vec<DevWorld>, CompanyError> {
    Ok(serde_json::from_str(json)?)
}

/// Senaryoya bölge başına çocuk kaydırması uygulanır: `children += d`,
/// `elderly -= d`.
pub fn shifted_scenario(scenario_json: &str, children: &[i64]) -> Result<Scenario, CompanyError> {
    let bad = || CompanyError::Inconsistent("geliştirme dünyası senaryoya uymuyor");
    if children.len() != Region::COUNT {
        return Err(bad());
    }
    let mut value: Value = serde_json::from_str(scenario_json)?;
    for (key, delta) in REGION_KEYS.iter().zip(children) {
        let region = (value.get_mut("regions"))
            .and_then(|r| r.get_mut(*key))
            .ok_or_else(bad)?;
        let field = |region: &Value, name: &str| region.get(name).and_then(Value::as_i64);
        let kids = field(region, "children").ok_or_else(bad)? + delta;
        let old = field(region, "elderly").ok_or_else(bad)? - delta;
        region["children"] = kids.into();
        region["elderly"] = old.into();
    }
    Ok(Scenario::from_json(&value.to_string())?)
}

/// Bir oyunun kanonik izi: karma ve isteğe bağlı olarak metnin kendisi.
#[derive(Debug, Clone)]
pub struct Trace {
    hash: u64,
    text: Option<String>,
    line: String,
}

impl Trace {
    /// `keep_text`: metin de tutulsun mu (iki izi karşılaştırmak için)?
    #[must_use]
    pub fn new(keep_text: bool) -> Self {
        Self {
            hash: FNV_OFFSET,
            text: keep_text.then(String::new),
            line: String::new(),
        }
    }

    #[must_use]
    pub const fn hash(&self) -> u64 {
        self.hash
    }

    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// Bir satır: etiket ve sayılar.
    fn put(&mut self, tag: &str, values: &[i128]) {
        self.line.clear();
        self.line.push_str(tag);
        for value in values {
            // Bir `String`'e yazmak hata vermez.
            let _ = write!(self.line, " {value}");
        }
        self.line.push('\n');
        self.hash = fnv1a(self.hash, self.line.as_bytes());
        if let Some(text) = &mut self.text {
            text.push_str(&self.line);
        }
    }

    /// Etiket ve bir metin (adlar ve toplumun JSON'u için).
    fn put_text(&mut self, tag: &str, value: &str) {
        self.line.clear();
        self.line.push_str(tag);
        self.line.push(' ');
        self.line.push_str(value);
        self.line.push('\n');
        self.hash = fnv1a(self.hash, self.line.as_bytes());
        if let Some(text) = &mut self.text {
            text.push_str(&self.line);
        }
    }

    /// Bir dünyanın bütün durumu: toplum, tesisler, defterler, firmalar.
    pub fn world(&mut self, world: &World) -> Result<(), CompanyError> {
        self.put("month", &[world.society().month().into()]);
        self.put_text("society", &serde_json::to_string(world.society())?);
        for region in Region::ALL {
            self.put(
                "region",
                &[wide(region.index()), world.pay_balance(region).into()],
            );
            let local = &world.locals[region.index()];
            let facilities = local.facilities();
            let ledgers = &world.owners[region.index()];
            if facilities.clone().count() != ledgers.len() {
                return Err(CompanyError::Inconsistent(
                    "iz: defter ve tesis sayısı farklı",
                ));
            }
            for (at, (plant, held)) in facilities.zip(ledgers).enumerate() {
                self.plant(at, kind_number(plant.kind), plant);
                self.ledger(held);
            }
        }
        for (i, firm) in world.firms().iter().enumerate() {
            self.put("firm", &[wide(i), firm.fund.into()]);
        }
        Ok(())
    }

    /// Girdi başına bir `materials` satırı (stok, maliyet, iki dış girdi
    /// bedeli). Girdisiz tesis tek bir sıfırlı satır yazar; böylece 1.3. adımdan
    /// önceki tek-girdi biçimiyle (ham madde tesisinde `0 0`) aynı karma çıkar.
    fn plant(&mut self, at: usize, kind: i128, plant: &Plant) {
        self.put("plant", &[wide(at), kind]);
        self.company(&plant.company);
        let none = [Materials { stock: 0, cost: 0 }];
        let materials = match plant.materials.as_slice() {
            [] => &none[..],
            some => some,
        };
        for m in materials {
            self.put(
                "materials",
                &[
                    m.stock.into(),
                    m.cost.into(),
                    plant.input_bps.into(),
                    plant.base_input_bps.into(),
                ],
            );
        }
    }

    fn company(&mut self, c: &Company) {
        self.put(
            "company",
            &[
                c.cash.into(),
                c.stock.into(),
                c.jobs.into(),
                c.staff.into(),
                c.capacity.into(),
                c.level_places.into(),
                c.price.into(),
                c.expected_demand.into(),
                c.expected_yield_bps.into(),
                c.expected_fill_bps.into(),
                c.premium_bps.into(),
                c.move_carry.into(),
                c.staff_part.into(),
            ],
        );
        let project = c.project.map_or(vec![-1, -1, -1], |p| {
            let mut v = vec![p.places.into(), p.months_left.into(), firm_of(p.firm)];
            // Kamu yapımı yalnız varken yazılır: eski izler aynı kalır.
            if p.public {
                v.push(-2);
            }
            v
        });
        self.put("project", &project);
        let s = &c.streaks;
        self.put(
            "streaks",
            &[
                s.short_staff.into(),
                s.extra_staff.into(),
                s.loss.into(),
                s.unfilled.into(),
                s.filled.into(),
                s.busy.into(),
                s.idle.into(),
            ],
        );
        let profits: Vec<i128> = c.profits.iter().map(|p| i128::from(*p)).collect();
        self.put("profits", &profits);
        let grant = c.grant.map_or([-1, -1, -1], |g| {
            [g.places.into(), g.money.into(), wide(g.firm)]
        });
        let mut later = vec![
            // Eski kurtarma ayı; kurtarma kalktı, kayıt biçimi aynı kalır.
            -1,
            c.wanted.map_or(-1, i128::from),
            grant[0],
            grant[1],
            grant[2],
        ];
        if let Some(g) = c.public_grant {
            later.extend([-2, g.places.into(), g.money.into()]);
        }
        self.put("later", &later);
    }

    fn ledger(&mut self, held: &Holdings) {
        let mut values = vec![held.total().into(), held.independent_levels().into()];
        for (firm, levels) in held.holders() {
            values.extend([wide(firm), levels.into()]);
        }
        if held.public_levels() > 0 {
            values.extend([-2, held.public_levels().into()]);
        }
        self.put("ledger", &values);
    }

    /// Bir ayın kaydı ve ay sonundaki dünya.
    pub fn month(&mut self, report: &MonthReport, world: &World) -> Result<(), CompanyError> {
        self.put_text("step", &serde_json::to_string(&report.society)?);
        for region in Region::ALL {
            let i = region.index();
            // Kayıtlı biçim: önce girdili tesisler (`food_report`, aralarındaki
            // sırayla, girdi başına kayıtla), sonra girdisiz tesisler (`raw_report`).
            let facilities = &report.facilities[i];
            let with_inputs = facilities.iter().filter(|f| !f.materials.is_empty());
            for (at, plant) in with_inputs.enumerate() {
                self.put("food_report", &[wide(i), wide(at)]);
                self.company_report(&plant.company);
                for m in &plant.materials {
                    self.materials_report(m);
                }
            }
            for plant in facilities.iter().filter(|f| f.materials.is_empty()) {
                self.put("raw_report", &[wide(i)]);
                self.company_report(&plant.company);
            }
            self.region_report(report, i);
        }
        self.firm_reports(report, &raw_kinds(world));
        self.deals(report);
        self.foreign(report);
        self.world(world)
    }

    /// Dış ticaret yalnız kurallarda varsa yazılır (yoksa hiçbir satır eklenmez).
    fn foreign(&mut self, report: &MonthReport) {
        let Some(foreign) = &report.foreign else {
            return;
        };
        for q in &foreign.quotes {
            let mut values = vec![
                wide(q.partner),
                kind_number(q.good),
                i128::from(q.direction == crate::Direction::Export),
                q.depth.into(),
            ];
            for g in &q.gates {
                values.extend([wide(g.gateway), g.price.into(), g.sea_freight.into()]);
            }
            self.put("quote", &values);
        }
        for r in &foreign.routes {
            self.put(
                "froute",
                &[
                    wide(r.partner),
                    kind_number(r.good),
                    wide(r.gateway.index()),
                    wide(r.region.index()),
                    r.plant.map_or(-1, wide),
                    i128::from(r.direction == crate::Direction::Export),
                    r.kind
                        .map_or(-1, |k| i128::from(k == crate::RouteKind::Shortage)),
                    r.units.into(),
                    r.price.into(),
                    r.market_price.into(),
                    r.sea_freight.into(),
                    r.inland_freight.into(),
                    r.tariff.into(),
                ],
            );
        }
        self.put(
            "treasury",
            &[
                foreign.import_tariffs.into(),
                foreign.export_tariffs.into(),
                foreign.treasury.into(),
            ],
        );
    }

    fn company_report(&mut self, r: &CompanyReport) {
        self.put_text(
            "decision",
            &format!("{:?} {:?}", r.decision, r.pay_decision),
        );
        self.put(
            "work",
            &[
                r.jobs_before.into(),
                r.jobs.into(),
                r.staff.into(),
                r.needed_jobs.into(),
                r.needed.into(),
                r.demand.into(),
                r.sold.into(),
                r.opening_stock.into(),
                r.produced.into(),
                r.harvest_bps.into(),
                r.wage.into(),
                r.premium_bps.into(),
                r.moved.into(),
                r.price.into(),
                r.next_price.into(),
                r.unit_cost.into(),
            ],
        );
        self.put(
            "money",
            &[
                r.sales.into(),
                // Eski kurtarma parası; kurtarma kalktı, kayıt biçimi aynı kalır.
                0,
                r.wages.into(),
                r.inputs.into(),
                r.purchases.into(),
                r.construction.into(),
                r.grant.into(),
                r.returned.into(),
                r.grant_firm.map_or(-1, wide),
                r.opened_places.into(),
                r.opened_for.map_or(-1, wide),
                r.payout.into(),
                r.closing_cash.into(),
                r.profit.into(),
                r.stock_value.into(),
                r.place_value.into(),
                r.closed_places.into(),
            ],
        );
        // Kamu satırı yalnız devletin parası ya da payı varken yazılır.
        let public = [r.public_grant, r.public_returned, r.public_payout];
        if r.opened_public || public.iter().any(|v| *v > 0) {
            let mut values: Vec<i128> = public.iter().map(|v| i128::from(*v)).collect();
            values.push(i128::from(r.opened_public));
            self.put("public", &values);
        }
    }

    fn materials_report(&mut self, m: &MaterialsReport) {
        self.put_text("reason", &format!("{:?}", m.reason));
        self.put(
            "materials_report",
            &[
                m.opening.into(),
                m.used.into(),
                m.missing.into(),
                m.ordered.into(),
                m.bought.into(),
                m.imported.into(),
                m.cheap.into(),
                m.import_cost.into(),
                m.freight.into(),
                m.closing.into(),
                m.cost.into(),
                m.value.into(),
            ],
        );
    }

    fn region_report(&mut self, report: &MonthReport, i: usize) {
        let r = &report.regions[i];
        self.put(
            "region_report",
            &[
                wide(i),
                r.other_posts.into(),
                r.other_staff.into(),
                r.other_wage.into(),
                r.average_wage.into(),
                r.pay_balance.into(),
                r.basket.into(),
                r.essentials.into(),
                r.exported.iter().map(|e| i128::from(*e)).sum(),
            ],
        );
        for m in &r.markets {
            self.put(
                "market",
                &[
                    m.needed.into(),
                    m.demand.into(),
                    m.sold.into(),
                    m.available.into(),
                    m.price.into(),
                    m.paid.into(),
                ],
            );
        }
    }

    /// Kayıtlı biçimde firmanın ham tesislerindeki seviyeleri tek sayıdır:
    /// `raw_kinds` türlerinin seviyeleri toplanır.
    fn firm_reports(&mut self, report: &MonthReport, raw_kinds: &[usize]) {
        for (i, f) in report.firms.iter().enumerate() {
            let raw_levels: i128 = (raw_kinds.iter())
                .filter_map(|kind| f.type_levels.get(*kind))
                .map(|levels| i128::from(*levels))
                .sum();
            self.put(
                "firm_report",
                &[
                    wide(i),
                    f.opening.into(),
                    f.levels.into(),
                    raw_levels,
                    f.payouts.into(),
                    f.kept.into(),
                    f.costs.into(),
                    f.returned.into(),
                    f.invested.into(),
                    f.projects.into(),
                    f.bought.into(),
                    f.excess.into(),
                    f.to_owner.into(),
                    f.closing.into(),
                ],
            );
        }
    }

    fn deals(&mut self, report: &MonthReport) {
        for p in &report.purchases {
            self.put(
                "purchase",
                &[
                    wide(p.firm),
                    wide(p.region),
                    wide(p.plant),
                    kind_number(p.kind),
                    p.levels.into(),
                    p.total.into(),
                    p.worth.into(),
                    p.price.into(),
                    p.gain.into(),
                    p.payback.into(),
                ],
            );
            if p.from_state {
                self.put("public_sale", &[wide(p.region), wide(p.plant)]);
            }
        }
        for b in &report.builds {
            self.put(
                "build",
                &[
                    wide(b.firm),
                    wide(b.region),
                    wide(b.plant),
                    kind_number(b.kind),
                    b.levels.into(),
                    b.places.into(),
                    b.cost.into(),
                    b.gain.into(),
                    b.payback.into(),
                ],
            );
        }
        let t = &report.ties;
        self.put("ties", &[t.firms.into(), t.regions.into(), t.drawn.into()]);
        for r in &report.routes {
            let mut values = vec![
                wide(r.from.index()),
                wide(r.to.index()),
                wide(r.plant),
                i128::from(r.kind == crate::RouteKind::Shortage),
                r.units.into(),
                r.price.into(),
                r.freight.into(),
            ];
            // Kayıtlı oyunlarda yalnız ham madde (tür 1) taşınır ve satırda mal
            // yoktu; başka bir mal sona numarasıyla eklenir.
            if r.good != crate::Kind::RAW {
                values.push(kind_number(r.good));
            }
            self.put("route", &values);
        }
    }
}

/// Bir oyunu baştan `months` ay oynatır ve her ayı ize yazar. Geçmiş tutulmaz.
pub fn trace_game(
    scenario: &Scenario,
    rules: &CompanyRules,
    months: u32,
    keep_text: bool,
) -> Result<Trace, CompanyError> {
    let simulation = Simulation::new(scenario, rules)?;
    let mut trace = Trace::new(keep_text);
    let mut world = simulation.start();
    trace.world(&world)?;
    for _ in 0..months {
        let (next, report) = simulation.step(&world)?;
        trace.month(&report, &next)?;
        world = next;
    }
    Ok(trace)
}

fn wide(value: usize) -> i128 {
    i128::try_from(value).unwrap_or(i128::MAX)
}

fn firm_of(firm: Option<usize>) -> i128 {
    firm.map_or(-1, wide)
}

/// Girdisiz (ham) tesislerin tür numaraları, dünyanın tesislerinden.
fn raw_kinds(world: &World) -> Vec<usize> {
    let mut kinds: Vec<usize> = (Region::ALL.iter())
        .flat_map(|region| world.facilities(*region))
        .filter(|plant| plant.materials.is_empty())
        .map(|plant| plant.kind.index())
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

fn kind_number(kind: crate::Kind) -> i128 {
    kind.number().into()
}

/// Gönderilen kurallar (`scenarios/food.json`).
const SHIPPED_RULES: &str = include_str!("../scenarios/food.json");
/// Ülke senaryosu: tam mal ağacı, bölge kaynakları, dış pazarlar
/// (`scenarios/country.json`).
const COUNTRY_RULES: &str = include_str!("../scenarios/country.json");
/// Geliştirme dünyaları (`worlds/dev.json`, tohum 47).
const DEV_WORLDS: &str = include_str!("../worlds/dev.json");
/// Hazır senaryoların JSON'u, `SCENARIOS` sırasıyla.
const SCENARIO_JSON: [&str; 10] = [
    include_str!("../../moneywar-society/scenarios/aging.json"),
    include_str!("../../moneywar-society/scenarios/away.json"),
    include_str!("../../moneywar-society/scenarios/baseline.json"),
    include_str!("../../moneywar-society/scenarios/craft.json"),
    include_str!("../../moneywar-society/scenarios/crisis.json"),
    include_str!("../../moneywar-society/scenarios/growing.json"),
    include_str!("../../moneywar-society/scenarios/migration.json"),
    include_str!("../../moneywar-society/scenarios/mixed.json"),
    include_str!("../../moneywar-society/scenarios/price_crisis.json"),
    include_str!("../../moneywar-society/scenarios/together.json"),
];

/// İzin oynatıldığı bir oyun.
#[derive(Debug, Clone)]
pub struct Game {
    /// `aging` ya da `dev-07-away` gibi.
    pub name: String,
    pub scenario: Scenario,
}

/// İzin iki kural takımı: gönderilen kurallar (firmalı) ve firmasız hâli.
pub const RULE_SETS: [&str; 2] = ["firms", "firm_less"];

/// `RULE_SETS` sırasıyla kurallar.
pub fn rule_sets() -> Result<[CompanyRules; 2], CompanyError> {
    let shipped = CompanyRules::from_json(SHIPPED_RULES)?;
    let firm_less = CompanyRules {
        firms: None,
        ..shipped.clone()
    };
    Ok([shipped, firm_less])
}

/// Ülke senaryosunun `RULE_SETS` sırasıyla kuralları (firmalı, firmasız).
pub fn country_rule_sets() -> Result<[CompanyRules; 2], CompanyError> {
    let country = CompanyRules::from_json(COUNTRY_RULES)?;
    let firm_less = CompanyRules {
        firms: None,
        ..country.clone()
    };
    Ok([country, firm_less])
}

/// Ülke izinin oyunları: yalnız 10 hazır senaryo (`SCENARIOS` sırasıyla).
pub fn country_games() -> Result<Vec<Game>, CompanyError> {
    Ok(games()?.into_iter().take(SCENARIOS.len()).collect())
}

/// 10 hazır senaryo, sonra 40 geliştirme dünyası.
pub fn games() -> Result<Vec<Game>, CompanyError> {
    let scenario_json = |name: &str| {
        (SCENARIOS.iter().zip(SCENARIO_JSON))
            .find(|(n, _)| **n == name)
            .map(|(_, json)| json)
            .ok_or(CompanyError::Inconsistent(
                "geliştirme dünyasının senaryosu yok",
            ))
    };
    let mut games = (SCENARIOS.iter().zip(SCENARIO_JSON))
        .map(|(name, json)| {
            Ok(Game {
                name: (*name).to_owned(),
                scenario: Scenario::from_json(json)?,
            })
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    for (i, world) in dev_worlds(DEV_WORLDS)?.iter().enumerate() {
        let scenario = shifted_scenario(scenario_json(&world.scenario)?, &world.children)?;
        games.push(Game {
            name: format!("dev-{i:02}-{}", world.scenario),
            scenario,
        });
    }
    Ok(games)
}
