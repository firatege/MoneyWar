//! Bir bölgenin bir ayı.
//!
//! Sıra: maaş, el değiştirme ve kadro planı → (toplum) →
//! gıda satışı, maaşlar ve gıda üretimi → ham madde siparişi ve ticareti → ham
//! madde üretimi → şirketlerin yatırımı, kâr payı, fiyatı ve beklentileri.

use moneywar_society::{Region, RegionInput, StepReport};

use crate::{
    Company, CompanyError, CompanyReport, CompanyRules, Decision, FacilityReport, Founding, Kind,
    MarketReport, Materials, MaterialsReport, PayDecision, Plant, Project, RegionReport,
    company::{Local, Streaks},
    extra::ExtraSale,
    finance,
    holdings::Holdings,
    inputs::{self, Bin},
    kinds::TypeRules,
    kinds::{Feed, Input, JobKind, Types},
    market::{self, Purchase, Sale},
    math::{add, mul, share},
    pay::{self, Side},
    plan::{self, Plan, count},
    setup::{Conditions, Rulebook, Setup, Shared, Values},
    skills::{SkillMarket, Skills},
    staff::{Staffing, Team, Workers, assign, other_workers},
    state::{BuyLine, Orders},
    trade::{Deal, RegionDeal},
};

/// Bir şirketin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct Desk {
    pub company: Company,
    pub plan: Plan,
    jobs_before: u64,
    now: Conditions,
    pay_decision: PayDecision,
}

/// Bir tesisin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct PlantDesk {
    kind: Kind,
    /// Malı hiçbir türün girdisi değil: hanelere satar (zincirin 0. katmanı).
    /// Diğerleri malını, onu girdi olarak kullanan tesislere satar.
    to_households: bool,
    /// Malın beslediği toplum arzı; hanelerin talebi onun ihtiyacından çıkar.
    /// Hanelere satan ama arz beslemeyen malın hane alıcısı yoktur.
    pub feeds: Option<Feed>,
    /// Sepet malı: haneler kişi başı bir birim, temel ihtiyaçtan sonra kalan
    /// parayla alır (`remaining_bps`).
    basket: bool,
    pub job: JobKind,
    /// İşlerin nitelikli payları (`skills`).
    pub skills: Skills,
    pub desk: Desk,
    /// Türün girdileri ve tesisin her girdiden stoğu, aynı sırayla.
    inputs: Vec<Input>,
    materials: Vec<Materials>,
    /// Her girdinin yerel üreticisinin ay başı fiyatı, aynı sırayla.
    input_prices: Vec<u64>,
    input_bps: u32,
    base_input_bps: u32,
}

/// Bölgenin, toplum adımından önce belli olan ayı.
#[derive(Debug)]
pub(crate) struct Opening {
    /// Bütün tesisler, tesis sırasıyla.
    pub desks: Vec<PlantDesk>,
    pub shared: Shared,
    pub average_wage: u64,
    pay_balance: i64,
    /// Devletin bu ay bölgenin hanelerine verdiği (eğitim bedeli) ve genel işçi
    /// başına ortalama maaşa eklenen devlet payı.
    state_pay: u64,
    wage_bonus: u64,
}

impl Opening {
    /// Bütün tesisler, tesis sırasıyla.
    fn desks(&self) -> impl Iterator<Item = &Desk> {
        self.desks.iter().map(|plant| &plant.desk)
    }
}

/// Hesapların, her bölge için hiç değişmeyen kısmı.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Office<'a> {
    pub region: Region,
    pub setup: &'a Setup,
    pub rules: &'a Rulebook,
    pub types: &'a Types,
    pub month: u32,
}

impl Office<'_> {
    /// `inputs`, bu ayın girdisi ve aynı ayın olaysız hâlidir; `general`,
    /// geçen ayın bütün genel işçileridir. `state_pay`, devletin bu ay bölgenin
    /// hanelerine verdiği; `owed`, onunla birlikte hanelere henüz ödenmemiş
    /// devlet parası. Bu para aynı ay geçen ayın genel işçi başına ortalama
    /// maaşa eklenir (aşağı yuvarlanmış); kalan devletin hesabında taşınır
    /// (`state::Schools`), işverenlerin maaş hesabına girmez.
    pub(crate) fn open(
        &self,
        local: &Local,
        inputs: (&RegionInput, &RegionInput),
        (general, (state_pay, owed)): (u64, (u64, i64)),
    ) -> Result<Opening, CompanyError> {
        let conditions = (self.setup).conditions(inputs, local, self.rules, self.types);
        let (shared, now) = conditions?;
        let desks = (local.facilities().zip(now))
            .map(|(plant, now)| self.open_plant(plant, now, local))
            .collect::<Result<_, CompanyError>>()?;
        let owed = u64::try_from(owed).unwrap_or(0);
        let wage_bonus = owed.checked_div(general).unwrap_or(0);
        let opening = Opening {
            desks,
            shared,
            average_wage: 0,
            pay_balance: local.pay_balance,
            state_pay,
            wage_bonus,
        };
        let staff = local.staff();
        let sides = sides(&opening, &staff, other_workers(general, &staff)?);
        let average = pay::average_wage(&sides, local.pay_balance)?;
        Ok(Opening {
            average_wage: add(average, wage_bonus)?,
            ..opening
        })
    }

    fn open_plant(
        &self,
        plant: &Plant,
        now: Conditions,
        local: &Local,
    ) -> Result<PlantDesk, CompanyError> {
        let rules = self.rules.of(plant.kind)?;
        let kind = self.types.get(plant.kind)?;
        if plant.materials.len() != kind.inputs.len() {
            return Err(CompanyError::Inconsistent(
                "tesisin girdi sayısı türüne uymuyor",
            ));
        }
        let input_prices = (kind.inputs.iter())
            .map(|input| {
                let maker = local.of(input.good);
                maker
                    .map(|p| p.company.price)
                    .ok_or(CompanyError::Inconsistent("bölgede girdinin üreticisi yok"))
            })
            .collect::<Result<_, _>>()?;
        Ok(PlantDesk {
            kind: plant.kind,
            to_households: !self.types.is_input(plant.kind),
            feeds: kind.feeds,
            basket: kind.basket_bps.is_some(),
            job: kind.job,
            skills: rules.skills,
            desk: self.open_desk(&plant.company, now, rules)?,
            inputs: kind.inputs.clone(),
            materials: plant.materials.clone(),
            input_prices,
            input_bps: plant.input_bps,
            base_input_bps: plant.base_input_bps,
        })
    }

    /// Maaş → kadro planı. Dış parayla kurtarma yoktur: parası yetmeyen tesis
    /// durur (`plan`), durmuş tesis küçülür ve kapanır (`spend`).
    fn open_desk(
        &self,
        old: &Company,
        now: Conditions,
        rules: &TypeRules,
    ) -> Result<Desk, CompanyError> {
        let (company, pay_decision) = pay::review(old, &now, rules, self.month)?;
        let wage = pay::company_wage(now.other_wage, company.premium_bps)?;
        let now = Conditions {
            wage,
            labor_wage: rules.skills.labor_wage(wage, now.skilled_wages)?,
            ..now
        };
        let plan = plan::plan(&company, &now, rules)?;
        Ok(Desk {
            company,
            plan,
            jobs_before: old.jobs,
            now,
            pay_decision,
        })
    }

    /// İşçileri paylaştırır; hanelere satan tesisler (zincirin 0. katmanı) satar,
    /// maaş öder, üretir ve girdilerini sipariş eder. Diğer tesisler malının
    /// ticaretini bekler (`chain::trade`). Maaş hesabı işverenlerin payıyla
    /// (ortalama maaş − devlet payı) kapanır. Devlet, hanelerden sonra alır
    /// (`orders`).
    pub(crate) fn serve_households(
        &self,
        opening: &Opening,
        (workers, skilled): (&Workers, &SkillMarket),
        (society, orders): (&StepReport, Option<&Orders>),
    ) -> Result<Midmonth, CompanyError> {
        let teams = teams(opening)?;
        let posts = opening.shared.other_posts;
        let staffing = assign(workers, &teams, posts, self.rules.common.move_bps)?;
        let staffing = with_skilled(staffing, opening, skilled)?;
        let staff: Vec<u64> = staffing.iter().map(|s| s.staff).collect();
        let others = other_workers(workers.total, &staff)?;
        let sides = sides(opening, &staff, others);
        if staffing.len() != opening.desks.len() {
            return Err(CompanyError::Inconsistent("şirket eksik"));
        }
        let extra_budget = (self.rules.extra.as_ref())
            .map(|e| {
                e.budget(
                    &society.income[self.region.index()].groups,
                    opening.shared.basket,
                )
            })
            .transpose()?
            .unwrap_or(0);
        let mut markets = Vec::new();
        let mut state = Vec::new();
        let mut stages = Vec::with_capacity(staffing.len());
        for (plant, staffing) in opening.desks.iter().zip(staffing) {
            if !plant.to_households {
                stages.push(Stage::Waiting(staffing));
                continue;
            }
            let sold = household_sale(plant, society, self.region)?;
            let extra = self.extra_sale(plant, &sold, extra_budget)?;
            markets.push(describe_market(plant, &sold, extra)?);
            let sold = with_extra(sold, extra)?;
            let (sold, bought) = self.for_state(plant, sold, orders)?;
            state.extend(bought);
            let kitchen = cook(plant, staffing, sold, self.rules.of(plant.kind)?)?;
            stages.push(Stage::Buyer(kitchen));
        }
        let employers = (opening.average_wage.checked_sub(opening.wage_bonus)).ok_or(
            CompanyError::Inconsistent("devlet payı ortalama maaştan büyük"),
        )?;
        Ok(Midmonth {
            stages,
            others,
            markets,
            pay_balance: pay::close_balance(opening.pay_balance, employers, &sides)?,
            state,
            extra_budget,
        })
    }

    /// Hanelerin bu maldan ek alımı (`extra`): temel alımdan ve temel sepetin
    /// yedeğinden artan stoktan.
    fn extra_sale(
        &self,
        plant: &PlantDesk,
        sold: &Sold,
        budget: u64,
    ) -> Result<ExtraSale, CompanyError> {
        let Some(extra) = &self.rules.extra else {
            return Ok(ExtraSale::default());
        };
        let company = &plant.desk.company;
        extra.sale(
            (plant.kind.index(), budget),
            (sold.needed, company.price),
            (company.stock, (sold.sale.demand, sold.sale.sold)),
        )
    }

    /// Devletin bu tesisten alımı (sipariş varsa): diğer alıcılardan sonra
    /// artan stoktan (`state::sell`). Devletin isteği talebe ve ihtiyaca,
    /// aldığı satışa, ödediği gelire eklenir.
    fn for_state(
        &self,
        plant: &PlantDesk,
        sold: Sold,
        orders: Option<&Orders>,
    ) -> Result<(Sold, Option<BuyLine>), CompanyError> {
        let line = orders.map(|o| o.line(self.region.index(), plant.kind));
        let Some(line) = line.transpose()?.flatten() else {
            return Ok((sold, None));
        };
        let Sale {
            demand,
            sold: taken,
            money,
        } = sold.sale;
        let spare = self.rules.common.spare_stock_bps;
        let bought = crate::state::sell(&line, plant.desk.company.stock, (demand, taken), spare)?;
        let sold = Sold {
            needed: add(sold.needed, line.wanted)?,
            sale: Sale {
                demand: add(demand, line.wanted)?,
                sold: add(taken, bought.units)?,
                money: add(money, mul(bought.units, bought.price)?)?,
            },
        };
        Ok((sold, Some(bought)))
    }

    /// Bütün tesisler ayı kapatır: girdi başına alım stoğa eklenir, sonra
    /// yatırım, kâr payı, fiyat ve beklentiler. `deals`, bölgenin mal başına
    /// alım satımıdır (`chain::trade`); her tesisin her girdisinin alımı, o malın
    /// alımları arasında tesisin sırasıyla bulunur. `ledgers`, tesislerin ay
    /// başındaki sahiplik defterleridir (kaldırma sırası için), tesis sırasıyla.
    pub(crate) fn close(
        &self,
        opening: &Opening,
        middle: Midmonth,
        deals: &[(Kind, RegionDeal)],
        ledgers: &[Holdings],
    ) -> Result<(Local, Closing), CompanyError> {
        let count = opening.desks.len();
        if ledgers.len() != count || middle.stages.len() != count {
            return Err(CompanyError::Inconsistent("defter ve tesis sayısı farklı"));
        }
        let count = self.types.len();
        let mut exported = [vec![0; count], vec![0; count], vec![0; count]];
        for (good, deal) in deals {
            let values = [deal.exported.units, deal.abroad.units, deal.abroad_wanted];
            for (list, value) in exported.iter_mut().zip(values) {
                let slot =
                    (list.get_mut(good.index())).ok_or(CompanyError::Inconsistent("mal yok"))?;
                *slot = add(*slot, value)?;
            }
        }
        let Midmonth {
            stages,
            others,
            markets,
            pay_balance,
            state,
            extra_budget,
        } = middle;
        let region = describe_region(
            opening,
            (others, pay_balance, extra_budget),
            (markets, state),
            exported,
        );
        let (mut facilities, mut reports, mut materials) = (Vec::new(), Vec::new(), Vec::new());
        let mut matched = 0;
        let stages = opening.desks.iter().zip(stages).zip(ledgers);
        for (at, ((plant, stage), held)) in stages.enumerate() {
            let Stage::Buyer(kitchen) = stage else {
                return Err(CompanyError::Inconsistent("tesis ayın işini bitirmedi"));
            };
            let bought = (plant.inputs.iter())
                .map(|input| chain::deal_of(deals, input.good, at))
                .collect::<Result<Vec<_>, _>>()?;
            matched += bought.len();
            let (next, report) = self.close_plant(plant, kitchen, &bought, held)?;
            facilities.push(next);
            reports.push(report.company);
            materials.push(report.materials);
        }
        let all: usize = deals.iter().map(|(_, deal)| deal.deals.len()).sum();
        if matched != all {
            return Err(CompanyError::Inconsistent("alıcısız alım"));
        }
        let local = Local::new(facilities, region.pay_balance)?;
        let closing = Closing {
            facilities: reports,
            materials,
            region,
        };
        Ok((local, closing))
    }

    /// Tesisin ay sonu. `deals`, girdi başına alımdır (girdi sırasıyla); girdisiz
    /// tesiste boştur ve fiyatın dayanağı yalnız dış girdidir.
    fn close_plant(
        &self,
        plant: &PlantDesk,
        kitchen: Kitchen,
        deals: &[&Deal],
        held: &Holdings,
    ) -> Result<(Plant, FacilityReport), CompanyError> {
        let desk = &plant.desk;
        // Gelecek fiyat, her girdinin en son alımının maliyetine ve tesisin kendi
        // dış girdi bedeline dayanır; firma verimi fiyata girmez.
        let values = (plant.inputs.iter())
            .map(|input| self.setup.material_value(input.good))
            .collect::<Result<Vec<_>, _>>()?;
        let pair = (plant.inputs.as_slice(), plant.materials.as_slice());
        let outside = desk.now.priced_outside_cost;
        let done = inputs::restock(pair, (&kitchen.bins, deals), &values, outside)?;
        let now = Conditions {
            input_cost: done.input_cost,
            ..desk.now
        };
        let is_closing = closes(desk, kitchen.shift.staffing.staff, held, &self.rules.common)?;
        let done = if is_closing { done.scrapped() } else { done };
        let shift = kitchen.shift.pay(done.paid)?;
        let shift = if is_closing { shift.scrapped() } else { shift };
        let (values, rules) = (self.setup.values(plant.kind)?, self.rules.of(plant.kind)?);
        let (company, company_report) =
            self.settle((desk, held), &shift, (&now, &done.changes), values, rules)?;
        let company_report = CompanyReport {
            unit_cost: self
                .closed_cost(plant.kind, &company, (&now, shift.sale.demand), rules)?
                .unwrap_or(company_report.unit_cost),
            ..company_report
        };
        let next = Plant {
            kind: plant.kind,
            company,
            materials: done.materials,
            input_bps: plant.input_bps,
            base_input_bps: plant.base_input_bps,
        };
        let report = FacilityReport {
            kind: plant.kind,
            company: company_report,
            materials: done.reports,
        };
        Ok((next, report))
    }

    /// Kapalı tesisin birim maliyeti, yalnız pazar fiyatı kuralında, türü
    /// bölgedeyse ve malın alıcısı varsa (`demand` > 0): bugünkü ücret ve
    /// girdiyle bir birimin maliyeti + çekirdek kadronun bu talebe düşen
    /// maaşı. Pazarın bazı olur (`pricing`): mal hiç gelmiyorsa fiyat bandın
    /// üst ucuna yürür. Diğer durumlarda `None` (kayıt değişmez).
    fn closed_cost(
        &self,
        kind: Kind,
        company: &Company,
        (now, demand): (&Conditions, u64),
        rules: &TypeRules,
    ) -> Result<Option<u64>, CompanyError> {
        let is_present = self.types.get(kind)?.is_present(self.region);
        let has_yield = company.expected_yield_bps > 0 && rules.output_per_worker > 0;
        if rules.market_price.is_none() || !company.is_closed() || !is_present || demand == 0 {
            return Ok(None);
        }
        if !has_yield {
            return Ok(None);
        }
        let made = crate::company::unit_cost(
            now.labor_wage,
            now.input_cost,
            company.expected_yield_bps,
            rules,
        )?;
        let core = crate::company::core_cost(now.labor_wage, demand, rules)?;
        add(made, core).map(Some)
    }

    /// Yatırım ve kâr payı → fiyat ve beklentiler. `later`, yeni fiyatın
    /// dayandığı koşullar ve girdi başına girdi stoğundaki değişimdir
    /// (`(önce, sonra, birim değeri)`). `held`, tesisin ay başındaki sahiplik
    /// defteridir.
    fn settle(
        &self,
        (desk, held): (&Desk, &Holdings),
        shift: &Shift,
        later: (&Conditions, &[(u64, u64, u64)]),
        values: Values,
        rules: &TypeRules,
    ) -> Result<(Company, CompanyReport), CompanyError> {
        let Desk { company, plan, .. } = desk;
        let costs = add(add(shift.wages, shift.inputs)?, shift.purchases)?;
        let own = (company.stock, shift.stock, values.stock);
        let stocks: Vec<_> = [own].into_iter().chain(later.1.iter().copied()).collect();
        let profit = finance::profit(shift.sale.money, costs, &stocks)?;

        let updated = record(company, plan, shift, profit, rules)?;
        // Hiç üretemeyen (bekleyen) tesis bütün kasasını yeniden başlamaya
        // ayırır: kâr payı ödemez, büyümez. Kısıtın daha hafif ucu `reserves`.
        let (reserve, payroll) = if plan.decision == Decision::Idle {
            (shift.cash, next_payroll(desk)?)
        } else {
            reserves(plan, &desk.now, company.expected_demand, rules)?
        };
        let money = (shift.cash, reserve, payroll);
        let dated = (values.place, self.month, plan.needed);
        let spending = spend(&updated, money, profit, dated, held, rules)?;
        let left = company.stock - shift.sale.sold;
        // Kapalı tesisin fiyatı donar, beklentisi sıfırdır: satmaz, sipariş vermez.
        // Yeniden kurulan tesis ilk adımı bitene kadar kuruluş fiyatını ve
        // beklentisini tutar (satacak malı yok; fiyatı öğrenemez).
        let (next, unit_cost) = if spending.company.capacity == 0 {
            let is_founded = spending.company.project.is_some();
            let shut = Company {
                expected_demand: if is_founded {
                    updated.expected_demand
                } else {
                    0
                },
                ..spending.company
            };
            (shut, 0)
        } else if plan.decision == Decision::Idle {
            // Üretemeyen (bekleyen) tesis fiyatını ve beklentilerini dondurur:
            // yapamadığı malın verimini ve talebini öğrenemez. Pazar fiyatı
            // kuralında bazı yine gerekir: maliyeti eski beklentilerledir.
            (spending.company, idle_cost(company, later.0, rules)?)
        } else {
            let outlook = market::learn(&updated, later.0, shift.sale.demand, rules)?;
            // Pazar fiyatı kuralında fiyat ay sonunda pazardan gelir (`pricing`);
            // bu ayın fiyatından yaklaşır, maliyet-artı adımı atılmaz.
            let price = match rules.market_price {
                Some(_) => company.price,
                None => market::next_price(company.price, &outlook, left, self.month, rules)?,
            };
            let open = Company {
                price,
                expected_demand: outlook.demand,
                expected_yield_bps: outlook.yield_bps,
                expected_fill_bps: outlook.fill_bps,
                ..spending.company
            };
            (open, outlook.unit_cost)
        };
        let price = next.price;
        let report = CompanyReport {
            construction: spending.construction,
            grant: spending.grant,
            returned: spending.returned,
            grant_firm: (company.grant.map(|g| g.firm)).or(spending.returned_to),
            founding: spending.founding,
            founding_firm: spending.founding_firm,
            opened_places: spending.opened.map_or(0, |p| p.places),
            opened_for: spending.opened.and_then(|p| p.firm),
            public_grant: spending.public_grant,
            public_returned: spending.public_returned,
            opened_public: spending.opened.is_some_and(|p| p.public),
            payout: spending.payout,
            closed_places: spending.closed_places,
            scrapped: shift.scrapped,
            next_price: price,
            unit_cost,
            closing_cash: next.cash,
            profit,
            decision: explain(plan.decision, shift.staffing.workers()?, plan.jobs, rules)?,
            ..describe(desk, shift, (values, rules.skills))
        };
        Ok((next, report))
    }
}

mod chain;

pub(crate) use chain::trade;

/// Bir tesisin, üretimden sonra ve girdi alışverişinden önceki hâli.
#[derive(Debug)]
pub(crate) struct Kitchen {
    /// Girdi başına, türün girdi sırasıyla.
    bins: Vec<Bin>,
    shift: Shift,
}

/// Bir tesisin ay ortası: işçileri belli, malı satılmadı (`Waiting`); ya da satmış,
/// üretmiş, girdilerini sipariş etmiştir (`Buyer`; girdisizde sipariş listesi boş).
#[derive(Debug)]
enum Stage {
    Waiting(Staffing),
    Buyer(Kitchen),
}

/// Gıda üretiminden sonra, ham madde alışverişinden önce.
#[derive(Debug)]
pub(crate) struct Midmonth {
    /// Bütün tesisler, tesis sırasıyla.
    stages: Vec<Stage>,
    others: u64,
    /// Hanelere satan tesislerin pazarları, tesis sırasıyla.
    markets: Vec<MarketReport>,
    pay_balance: i64,
    /// Devlete satışlar, tesis sırasıyla (hanelere satanlar önce).
    state: Vec<BuyLine>,
    /// Hanelerin ek harcama bütçesi (`extra`).
    extra_budget: u64,
}

/// Bölgenin ay sonu kayıtları.
#[derive(Debug, Clone)]
pub(crate) struct Closing {
    /// Bütün tesislerin kayıtları, tesis sırasıyla.
    pub facilities: Vec<CompanyReport>,
    /// Bütün tesislerin girdi kayıtları, tesis sırasıyla; her tesiste türün girdi
    /// sırasıyla (girdisiz türde boş). Gönderinin `Route.plant`'ı bu listedeki
    /// yerdir (tesisin bölgedeki sırası), `Route.good` da girdiyi seçer.
    pub materials: Vec<Vec<MaterialsReport>>,
    /// Pazarlar ve mal başına dış satış bölge kaydındadır.
    pub region: RegionReport,
}

/// Hanelere satan tesisin satışı: talep, malın beslediği ihtiyacın hanelerin
/// parasının yettiği kısmıdır (`essentials_bps`). Sepet malında ihtiyaç
/// buradaki kişi başı bir birimdir (gıda ihtiyacı) ve temel ihtiyaçtan sonra
/// kalan paranın yettiği kısmı alınır (`remaining_bps`). Arz beslemeyen, sepette
/// olmayan malın hane alıcısı yoktur.
fn household_sale(
    plant: &PlantDesk,
    society: &StepReport,
    region: Region,
) -> Result<Sold, CompanyError> {
    let i = region.index();
    let (needs, income) = (&society.wellbeing[i].needs, &society.income[i]);
    let (needed, affordable_bps) = match (plant.feeds, plant.basket) {
        (Some(feed), _) => (needs[feed.need() as usize].needed, income.essentials_bps),
        (None, true) => (
            needs[Feed::Food.need() as usize].needed,
            income.remaining_bps,
        ),
        (None, false) => (0, income.essentials_bps),
    };
    let demand = market::demand(needed, affordable_bps)?;
    sell(plant, needed, demand)
}

/// Haneler tesisin stoğundan, paralarının yettiği kadar, tesisin fiyatıyla alır.
fn sell(plant: &PlantDesk, needed: u64, demand: u64) -> Result<Sold, CompanyError> {
    let company = &plant.desk.company;
    let sold = demand.min(company.stock);
    Ok(Sold {
        needed,
        sale: Sale {
            demand,
            sold,
            money: mul(sold, company.price)?,
        },
    })
}

/// Üretim girdilerin en kıtının yettiği kadardır; her girdiden gereken harcanır.
/// Sipariş girdi başına, beklenen talebin o girdiye düşeniyle ve kendi kalan
/// stoğuyla; para girdilere sipariş değeriyle bölünür.
fn cook(
    plant: &PlantDesk,
    staffing: Staffing,
    sold: Sold,
    rules: &TypeRules,
) -> Result<Kitchen, CompanyError> {
    let desk = &plant.desk;
    let allowed = market::allowed(&plant.inputs, &plant.materials)?;
    let shift = work(desk, staffing, sold, allowed, rules)?;
    let budget = shift.cash.saturating_sub(next_payroll(desk)?);
    let expected = ordering_demand(&desk.company);
    let bins = inputs::bins(
        (&plant.inputs, &plant.materials),
        (shift.made, shift.missing),
        (expected, budget, &plant.input_prices),
        rules,
    )?;
    Ok(Kitchen { bins, shift })
}

/// Siparişin dayandığı talep. İş yeri olmayan tesis (kapalı ya da ilk adımı
/// yapımda) girdi almaz: üretemeyeceği malın girdisine açılış kasasını harcamaz,
/// kasa ilk maaşlara kalır. Açıldığı ay siparişini verir, girdisi gelince üretir.
fn ordering_demand(company: &Company) -> u64 {
    if company.capacity == 0 {
        0
    } else {
        company.expected_demand
    }
}

/// Gıda tesisi, sonra ham madde şirketi. Genel işçiler yalnız genel işlere
/// paylaştırılır (nitelikli işler `with_skilled`).
fn teams(opening: &Opening) -> Result<Vec<Team>, CompanyError> {
    (opening.desks.iter())
        .map(|plant| team(&plant.desk, plant.skills))
        .collect()
}

fn team(desk: &Desk, skills: Skills) -> Result<Team, CompanyError> {
    Ok(Team {
        jobs: skills.general(desk.plan.jobs)?,
        premium_bps: pay::paid_premium(&desk.now)?,
        carry: desk.company.move_carry,
        part: desk.company.staff_part,
    })
}

/// Tesislerin dolu nitelikli işleri: bölgenin o işlerde çalışanlarının
/// tesisin işlerine düşen payı (`SkillMarket::filled`).
fn with_skilled(
    staffing: Vec<Staffing>,
    opening: &Opening,
    market: &SkillMarket,
) -> Result<Vec<Staffing>, CompanyError> {
    (staffing.into_iter().zip(&opening.desks))
        .map(|(staffing, plant)| {
            let posts = plant.skills.posts(plant.desk.plan.jobs)?;
            Ok(Staffing {
                skilled: market.filled(posts)?,
                ..staffing
            })
        })
        .collect()
}

/// `staff`, tesislerin ve ham madde şirketinin işçileridir.
fn sides(opening: &Opening, staff: &[u64], others: u64) -> Vec<Side> {
    let companies = opening.desks().zip(staff).map(|(desk, workers)| Side {
        workers: *workers,
        wage: desk.now.wage,
    });
    let other = Side {
        workers: others,
        wage: opening.shared.other_wage,
    };
    companies.chain([other]).collect()
}

fn next_payroll(desk: &Desk) -> Result<u64, CompanyError> {
    mul(desk.plan.jobs, desk.now.labor_wage)
}

/// Kâr payından önce kasada kalacak yedek ve hesaptaki aylık maaş. Girdisi
/// kısılmış ya da hiç üretemeyen tesis (`Streaks::limited`) ve kısıttan sonra
/// kadrosu talebe dönene kadar yeniden başlayan tesis (`restarting`) yeniden başlamaya
/// yedek tutar: talebin istediği kadronun (`needed`) `reserve_months` aylık
/// maaşı ve beklenen talebin aynı aylar kadar girdisi; aylık maaş da o
/// kadronunkidir. Böylece kısıt sürerken birikmiş parası dağılmaz, girdi dönünce
/// kadrosunu ve girdisini ödeyebilir. Kısıtsız tesiste: bu ayın işlerinin
/// `reserve_months` aylık maaşı ve bu ayın maaşı.
fn reserves(
    plan: &Plan,
    now: &Conditions,
    expected: u64,
    rules: &CompanyRules,
) -> Result<(u64, u64), CompanyError> {
    if plan.streaks.limited == 0 && plan.streaks.restarting == 0 {
        let payroll = mul(plan.jobs, now.labor_wage)?;
        return Ok((Company::reserve(plan.jobs, now.labor_wage, rules)?, payroll));
    }
    let payroll = mul(plan.needed, now.labor_wage)?;
    let month = add(payroll, mul(expected, now.input_cost)?)?;
    Ok((mul(month, u64::from(rules.reserve_months))?, payroll))
}

/// Malını tesislere satan tesisin satışı. Kıtlık için dışarıdan alınan miktar
/// yerel talepte kalır; böylece yerel şirket toparlanabilir. Başka bölgeye
/// satışta yalnız gerçekleşen kısım talep sayılır; yurt dışına satışta
/// pazarların isteği (kesilmeden önce) talep sayılır, satış gönderilendir.
fn trade_sale(deal: &RegionDeal) -> Result<Sold, CompanyError> {
    let Purchase { units, paid } = deal.exported;
    let (mut demand, mut sold, mut money) = (units, units, paid);
    demand = add(demand, deal.abroad_wanted)?;
    sold = add(sold, deal.abroad.units)?;
    money = add(money, deal.abroad.paid)?;
    for deal in &deal.deals {
        let cheap = add(deal.cheap, deal.abroad_cheap)?;
        let local = (deal.ordered.checked_sub(cheap))
            .ok_or(CompanyError::Inconsistent("ucuz alım siparişten fazla"))?;
        demand = add(demand, local)?;
        sold = add(sold, deal.local.units)?;
        money = add(money, deal.local.paid)?;
    }
    Ok(Sold {
        needed: demand,
        sale: Sale {
            demand,
            sold,
            money,
        },
    })
}

/// Bir tüketim malının bölgedeki pazarı: hanelerin tesisten aldığı ve
/// ödedikleri; satılabilecek, tesisin ay başı stoğudur.
fn describe_market(
    plant: &PlantDesk,
    sold: &Sold,
    extra: ExtraSale,
) -> Result<MarketReport, CompanyError> {
    let company = &plant.desk.company;
    Ok(MarketReport {
        good: plant.kind,
        needed: sold.needed,
        demand: sold.sale.demand,
        sold: sold.sale.sold,
        available: company.stock,
        price: company.price,
        paid: mul(sold.sale.sold, company.price)?,
        extra_demand: extra.demand,
        extra_sold: extra.sold,
        extra_paid: extra.paid,
    })
}

/// Tesisin satışı: temel ve ek alım birlikte (ihtiyaç yalnız temel).
fn with_extra(sold: Sold, extra: ExtraSale) -> Result<Sold, CompanyError> {
    Ok(Sold {
        needed: sold.needed,
        sale: Sale {
            demand: add(sold.sale.demand, extra.demand)?,
            sold: add(sold.sale.sold, extra.sold)?,
            money: add(sold.sale.money, extra.paid)?,
        },
    })
}

/// `exported`, mal başına başka bölgelere ve yurt dışına satış ve pazarların
/// isteği; `markets`, hanelere satan tesislerin
/// pazarları; `(others, pay_balance)`, ay ortasındaki diğer işçiler ve maaş hesabı.
fn describe_region(
    opening: &Opening,
    (others, pay_balance, extra_budget): (u64, i64, u64),
    (markets, state_sales): (Vec<MarketReport>, Vec<BuyLine>),
    [exported, exported_abroad, abroad_wanted]: [Vec<u64>; 3],
) -> RegionReport {
    RegionReport {
        other_posts: opening.shared.other_posts,
        other_staff: others,
        other_wage: opening.shared.other_wage,
        average_wage: opening.average_wage,
        pay_balance,
        state_pay: opening.state_pay,
        wage_bonus: opening.wage_bonus,
        basket: opening.shared.basket,
        essentials: opening.shared.essentials,
        extra_budget,
        exported,
        exported_abroad,
        abroad_wanted,
        markets,
        state_sales,
    }
}

/// Satış ve onun geldiği ihtiyaç (ham maddede sipariş).
#[derive(Debug, Clone, Copy)]
struct Sold {
    needed: u64,
    sale: Sale,
}

/// Satıştan üretime kadar olan kısım.
#[derive(Debug)]
struct Shift {
    needed: u64,
    sale: Sale,
    staffing: Staffing,
    wages: u64,
    inputs: u64,
    purchases: u64,
    made: u64,
    missing: u64,
    /// Üretimden sonraki stok ve kasa.
    stock: u64,
    cash: u64,
    /// Tesis kapanırken hurdaya çıkan mal.
    scrapped: u64,
}

impl Shift {
    /// Ham madde alışverişinin ödemesi.
    fn pay(self, purchases: u64) -> Result<Self, CompanyError> {
        let cash = (self.cash.checked_sub(purchases))
            .ok_or(CompanyError::Inconsistent("kasa ham maddeye yetmiyor"))?;
        Ok(Self {
            purchases,
            cash,
            ..self
        })
    }

    /// Kapanan tesisin kalan malı hurdaya çıkar.
    fn scrapped(self) -> Self {
        Self {
            scrapped: self.stock,
            stock: 0,
            ..self
        }
    }
}

/// Satış geliri → maaşlar → üretim ve dış girdiler.
fn work(
    desk: &Desk,
    staffing: Staffing,
    sold: Sold,
    materials: u64,
    rules: &TypeRules,
) -> Result<Shift, CompanyError> {
    let Desk { company, now, .. } = desk;
    let Sold { needed, sale, .. } = sold;
    // Nitelikli işçiye toplumun o işteki maaşı ödenir (`skills`).
    let workers = staffing.workers()?;
    let skilled = Skills::skilled_pay(staffing.skilled, now.skilled_wages)?;
    let wages = add(mul(staffing.staff, now.wage)?, skilled)?;
    // İş sayısı kasaya göre sınırlı olduğu için maaş her zaman ödenir.
    let cash = add(company.cash, sale.money)?
        .checked_sub(wages)
        .ok_or(CompanyError::Inconsistent("kasa maaşa yetmiyor"))?;
    let left = (company.stock.checked_sub(sale.sold))
        .ok_or(CompanyError::Inconsistent("satış stoktan fazla"))?;
    // Girdiden önce gelecek ayın maaşı ayrılır; yoksa kasa boşalınca kadro
    // bir anda dağılır ve yeniden kurulması yıllar sürer.
    let spare = cash.saturating_sub(next_payroll(desk)?);
    let output = market::produce(company, now, workers, left, spare, materials, rules)?;
    let inputs = mul(output.made, now.outside_cost)?;
    Ok(Shift {
        needed,
        sale,
        staffing,
        wages,
        inputs,
        purchases: 0,
        made: output.made,
        missing: output.missing,
        stock: add(left, output.made)?,
        cash: cash - inputs,
        scrapped: 0,
    })
}

#[derive(Debug)]
struct Spending {
    company: Company,
    construction: u64,
    grant: u64,
    returned: u64,
    /// Yapım parası geri dönen kuran firma (kuruluş yapılamadıysa).
    returned_to: Option<usize>,
    /// Kuranların kasaya giren parası ve kuran firma.
    founding: u64,
    founding_firm: Option<usize>,
    /// Devletin kullanılan ve hazineye dönen yapım parası.
    public_grant: u64,
    public_returned: u64,
    payout: u64,
    closed_places: u64,
    /// Bu ay biten yapım.
    opened: Option<Project>,
}

/// Önce iş yerleri, sonra sahiplerin payı. `money`: kasa, yedek ve aylık maaş.
/// `held`, tesisin (gıda ya da ham madde) ay başındaki defteridir: büyüme adımı
/// önce firmalara sunulur (ay sonunda `wanted`), kimse kurdurmazsa tesis ertesi ay
/// kendi kasasıyla büyür; kaldırılan seviyeler kaldırma sırasına uyar.
fn spend(
    company: &Company,
    (cash, reserve, payroll): (u64, u64, u64),
    profit: i64,
    (place_value, month, needed): (u64, u32, u64),
    held: &Holdings,
    rules: &CompanyRules,
) -> Result<Spending, CompanyError> {
    let (built, opened) = build(company)?;
    let closed_places = closing(&built, opened, held, rules)?;
    // Kapanan tesis yeni yapıma başlamaz; firmanın parası bütünüyle döner.
    let is_closing = closed_places > 0 && closed_places == built.capacity;
    let founded = match built.founding {
        Some(founding) if !is_closing => founded_project(&built, founding, place_value, rules)?,
        _ => None,
    };
    let paid = (built.grant.map(|g| (g.places, g.money, Some(g.firm))))
        .or(built.public_grant.map(|g| (g.places, g.money, None)));
    let started = match paid {
        _ if is_closing => None,
        _ if founded.is_some() => founded,
        Some(granted) => granted_project(&built, granted, place_value, rules)?,
        None if built.wanted.is_some() => {
            finance::expansion(&built, cash, reserve, place_value, month, rules)?
        }
        None => None,
    };
    let construction = started.map_or(0, |(_, cost)| cost);
    // Firmanın parası yalnız onun yapımına gider; kalan bütünüyle ona döner.
    let offered = built.grant.map_or(0, |g| g.money);
    let grant = if built.grant.is_some() {
        construction
    } else {
        0
    };
    // Devletin parası da yalnız yapıma gider; kalan hazineye döner.
    let (public_grant, public_returned) = match built.public_grant {
        Some(g) if built.grant.is_none() && founded.is_none() => {
            (construction, g.money - construction)
        }
        Some(g) => (0, g.money),
        None => (0, 0),
    };
    // Kuranların parası bütünüyle kasaya girer (yapım + açılış kasası); kuruluş
    // yapılamazsa firmanın parası ona döner, bağımsızların parası hiç gelmez.
    let (founding, founding_firm, unused) = match (built.founding, founded) {
        (Some(f), Some(_)) => (f.money, f.firm, 0),
        (Some(f), None) if f.firm.is_some() => (0, None, f.money),
        _ => (0, None, 0),
    };
    let returned = offered - grant + unused;
    let returned_to = built.founding.and_then(|f| f.firm).filter(|_| unused > 0);
    let cash = add(add(add(cash, grant)?, founding)?, public_grant)? - construction;
    // Kapanan tesisin bütün kasası sahiplerine ödenir (ay başı defteriyle bölünür).
    // İşi olmayan tesis (durmuş ya da yeniden kuruluyor) kâr payı ödemez.
    let payout = if is_closing {
        cash
    } else if built.jobs == 0 {
        0
    } else {
        finance::payout(cash, reserve, payroll, profit, rules)?
    };
    // Küçülmeden sonra yeniden beklenir; yoksa her ay iş yeri kapanırdı.
    let streaks = Streaks {
        idle: if closed_places > 0 {
            0
        } else {
            built.streaks.idle
        },
        ..built.streaks
    };
    let next = Company {
        cash: cash - payout,
        capacity: built.capacity - closed_places,
        project: started.map(|(project, _)| project).or(built.project),
        streaks,
        grant: None,
        founding: None,
        public_grant: None,
        wanted: None,
        ..built
    };
    let wanted = finance::wanted_places(&next, (month, needed), rules)?;
    Ok(Spending {
        company: Company { wanted, ..next },
        construction,
        grant,
        returned,
        returned_to,
        founding,
        founding_firm,
        public_grant,
        public_returned,
        payout,
        closed_places,
        opened,
    })
}

/// Kaldırılacak iş yerleri: boş kalan tam seviyeler ya da durmuş tesisin bir
/// adımı, kaldırma sırasının izin verdiği kadar. Yapımı bu ay biten tesiste hiç.
fn closing(
    built: &Company,
    opened: Option<Project>,
    held: &Holdings,
    rules: &CompanyRules,
) -> Result<u64, CompanyError> {
    if opened.is_some() {
        return Ok(0);
    }
    let places = finance::closing_places(built, built.jobs, rules)?;
    let wanted = u32::try_from(places / built.level_places).map_err(|_| CompanyError::Overflow)?;
    let (_, removed) = held.shrunk(wanted)?;
    // Durmuş tesisin adımını eşit firmalar engellerse eşitlik kuralının izin
    // verdiği en küçük kaldırma: en çok seviyeli eşit firmalar birer seviye.
    let is_stopped = built.staff == 0 && built.jobs == 0;
    let removed = match (removed, wanted) {
        (0, 1..) if is_stopped => smallest_removal(held, wanted)?,
        _ => removed,
    };
    mul(u64::from(removed), built.level_places)
}

/// `wanted`'dan büyük, kaldırma sırasının bir seviye kaldırabildiği en küçük
/// sayıyla kaldırılan; bütün seviyeler istenince hepsi gider.
fn smallest_removal(held: &Holdings, wanted: u32) -> Result<u32, CompanyError> {
    for n in wanted + 1..=held.total() {
        let (_, removed) = held.shrunk(n)?;
        if removed > 0 {
            return Ok(removed);
        }
    }
    Ok(0)
}

/// Tesis bu ay kapanıyor mu: son seviyesi de kaldırılıyor. `staff`, bu ayın
/// işçileridir (`record` ile aynı); kaldırma `spend` ile aynı hesaptır.
fn closes(
    desk: &Desk,
    staff: u64,
    held: &Holdings,
    rules: &CompanyRules,
) -> Result<bool, CompanyError> {
    let now = Company {
        jobs: desk.plan.jobs,
        staff,
        ..desk.company.clone()
    };
    let (built, opened) = build(&now)?;
    let closed = closing(&built, opened, held, rules)?;
    Ok(closed > 0 && closed == built.capacity)
}

/// Firmanın (ya da devletin: `firm` yok) parasıyla yapım: o ayın iş yeri değeriyle, yalnız ödeyenin parasının
/// yettiği kadar tam seviye (tesisin kasası katılmaz). Biten seviyeler firmanındır.
fn granted_project(
    company: &Company,
    (wanted, money, firm): (u64, u64, Option<usize>),
    place_value: u64,
    rules: &CompanyRules,
) -> Result<Option<(Project, u64)>, CompanyError> {
    let level_value = mul(place_value, company.level_places)?;
    let affordable = mul(
        money.checked_div(level_value).unwrap_or(0),
        company.level_places,
    )?;
    let places = wanted.min(affordable);
    if places == 0 || company.project.is_some() {
        return Ok(None);
    }
    let project = Project {
        places,
        months_left: rules.build_months,
        firm,
        public: firm.is_none(),
    };
    Ok(Some((project, mul(places, place_value)?)))
}

/// Kapalı tesisin yeniden kuruluşu: kuranların parasının yettiği kadar (en çok
/// ilk adım) tam seviye, o ayın iş yeri değeriyle. Biten seviyeler kuranındır
/// (firma ya da bağımsızlar); paranın kalanı tesisin açılış kasasıdır.
fn founded_project(
    company: &Company,
    founding: Founding,
    place_value: u64,
    rules: &CompanyRules,
) -> Result<Option<(Project, u64)>, CompanyError> {
    let level_value = mul(place_value, company.level_places)?;
    let affordable = mul(
        founding.money.checked_div(level_value).unwrap_or(0),
        company.level_places,
    )?;
    let places = founding.places.min(affordable);
    if places == 0 || !company.is_closed() {
        return Ok(None);
    }
    let project = Project {
        places,
        months_left: rules.build_months,
        firm: founding.firm,
        public: false,
    };
    Ok(Some((project, mul(places, place_value)?)))
}

/// Yapım bir ay ilerler; bitince iş yerleri açılır. Biten yapım da döner.
fn build(company: &Company) -> Result<(Company, Option<Project>), CompanyError> {
    let Some(project) = company.project else {
        return Ok((company.clone(), None));
    };
    let (capacity, rest, opened) = match project.months_left {
        0 | 1 => (add(company.capacity, project.places)?, None, Some(project)),
        months => {
            let rest = Project {
                months_left: months - 1,
                ..project
            };
            (company.capacity, Some(rest), None)
        }
    };
    let next = Company {
        capacity,
        project: rest,
        ..company.clone()
    };
    Ok((next, opened))
}

/// Üretemeyen tesisin birim maliyeti, yalnız pazar fiyatı kuralında (baz için;
/// `pricing`); yoksa 0 (eski kayıt).
fn idle_cost(company: &Company, now: &Conditions, rules: &TypeRules) -> Result<u64, CompanyError> {
    if rules.market_price.is_none() {
        return Ok(0);
    }
    let made = crate::company::unit_cost(
        now.labor_wage,
        now.input_cost,
        company.expected_yield_bps,
        rules,
    )?;
    add(
        made,
        crate::company::core_cost(now.labor_wage, company.expected_demand, rules)?,
    )
}

/// Ayın işçileri, stoku, kârı ve sayaçları; kasa ve iş yerleri sonra değişir.
fn record(
    company: &Company,
    plan: &Plan,
    shift: &Shift,
    profit: i64,
    rules: &TypeRules,
) -> Result<Company, CompanyError> {
    let streaks = plan::capacity_streaks(company, plan.needed, &plan.streaks, rules)?;
    let profits = std::array::from_fn(|i| match i {
        0 => profit,
        _ => company.profits[i - 1],
    });
    Ok(Company {
        jobs: plan.jobs,
        staff: shift.staffing.staff,
        skilled: add(shift.staffing.skilled[0], shift.staffing.skilled[1])?,
        move_carry: shift.staffing.carry,
        staff_part: shift.staffing.part,
        stock: shift.stock,
        profits,
        streaks: Streaks {
            loss: count(profit < 0, streaks.loss),
            ..streaks
        },
        ..company.clone()
    })
}

/// Karar işe alımdan önce verilir; işler dolmadıysa nedeni sonradan anlaşılır.
fn explain(
    decision: Decision,
    staff: u64,
    jobs: u64,
    rules: &CompanyRules,
) -> Result<Decision, CompanyError> {
    let is_short = staff < share(jobs, rules.min_fill_bps)?;
    Ok(match decision {
        Decision::Steady if is_short => Decision::NoWorkers,
        _ => decision,
    })
}

/// Ayın satış ve üretim kaydı; ödemeler ve yeni fiyat sonradan eklenir.
fn describe(desk: &Desk, shift: &Shift, (values, skills): (Values, Skills)) -> CompanyReport {
    let Desk {
        company, now, plan, ..
    } = desk;
    CompanyReport {
        decision: plan.decision,
        jobs_before: desk.jobs_before,
        jobs: plan.jobs,
        staff: shift.staffing.staff,
        skilled_posts: skills.posts(plan.jobs).unwrap_or_default(),
        skilled: shift.staffing.skilled,
        skilled_wages: if skills == Skills::default() {
            [0, 0]
        } else {
            now.skilled_wages
        },
        needed_jobs: plan.needed,
        moved: shift.staffing.moved,
        needed: shift.needed,
        demand: shift.sale.demand,
        sold: shift.sale.sold,
        opening_stock: company.stock,
        produced: shift.made,
        harvest_bps: now.harvest_bps,
        wage: now.wage,
        premium_bps: company.premium_bps,
        pay_decision: desk.pay_decision,
        price: company.price,
        next_price: company.price,
        unit_cost: 0,
        sales: shift.sale.money,
        wages: shift.wages,
        inputs: shift.inputs,
        purchases: shift.purchases,
        construction: 0,
        grant: 0,
        returned: 0,
        grant_firm: None,
        founding: 0,
        founding_firm: None,
        opened_places: 0,
        opened_for: None,
        public_grant: 0,
        public_returned: 0,
        opened_public: false,
        payout: 0,
        public_payout: 0,
        capital: 0,
        capital_outside: 0,
        losses: crate::LossReport::default(),
        closing_cash: shift.cash,
        profit: 0,
        stock_value: values.stock,
        place_value: values.place,
        closed_places: 0,
        scrapped: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Grant;
    use crate::finance::tests::{ready, rules};

    /// 100 seviyeli, bütünüyle bağımsız tesisin defteri.
    fn independent() -> Holdings {
        Holdings::independent(100).unwrap()
    }

    /// Yedeği ve maaşı ayrılmış gıda tesisinin (defterli) yapım harcaması.
    fn spent(company: &Company, cash: u64, reserve: u64, place_value: u64) -> Spending {
        let held = independent();
        spend(
            company,
            (cash, reserve, 1_000),
            0,
            (place_value, 24, 0),
            &held,
            &rules(),
        )
        .unwrap()
    }

    /// Firma 3'ün 5 iş yerlik, 50 kuruşluk yapım parası.
    fn granted() -> Company {
        Company {
            grant: Some(Grant {
                places: 5,
                money: 50,
                firm: 3,
            }),
            ..ready()
        }
    }

    #[test]
    fn a_firm_paid_build_uses_only_the_firm_money_and_belongs_to_the_firm() {
        let s = spent(&granted(), 1_000, 0, 10);
        assert_eq!((s.construction, s.grant, s.returned), (50, 50, 0));
        let project = s.company.project.unwrap();
        assert_eq!((project.places, project.firm), (5, Some(3)));
        assert_eq!((s.company.grant, s.company.cash), (None, 1_000));
        // İş yeri pahalanınca daha az seviye kurulur; tesisin kasası katılmaz,
        // artan para bütünüyle firmaya döner.
        let dear = spent(&granted(), 1_000, 0, 12);
        assert_eq!((dear.construction, dear.grant, dear.returned), (48, 48, 2));
        assert_eq!(dear.company.project.map(|p| p.places), Some(4));
        assert_eq!(dear.company.cash, 1_000);
    }

    /// Kapalı (seviyesiz) tesis, 11 iş yeri seviyeli; ay başı defteri seviyesiz.
    fn founding(firm: Option<usize>) -> Company {
        Company {
            capacity: 0,
            level_places: 11,
            jobs: 0,
            staff: 0,
            cash: 0,
            founding: Some(Founding {
                places: 11,
                money: 1_000,
                firm,
            }),
            streaks: Streaks::default(),
            ..ready()
        }
    }

    fn found_spent(company: &Company, place_value: u64) -> Spending {
        spend(
            company,
            (0, 0, 0),
            0,
            (place_value, 24, 0),
            &Holdings::closed(),
            &rules(),
        )
        .unwrap()
    }

    /// Yeniden kuruluş: kuranların parası bütünüyle kasaya girer, ilk adımın yapımı
    /// başlar (seviyeler kuranın), kalan açılış kasasıdır; kâr payı ödenmez.
    /// Bir seviyeye yetmezse kuruluş olmaz: firmanın parası döner, bağımsızlarınki
    /// hiç gelmez.
    #[test]
    fn a_founding_starts_the_first_step_and_keeps_the_rest_as_cash() {
        let s = found_spent(&founding(Some(2)), 60);
        assert_eq!(
            (s.construction, s.founding, s.founding_firm),
            (660, 1_000, Some(2))
        );
        let project = s.company.project.unwrap();
        assert_eq!(
            (project.places, project.firm, project.months_left),
            (11, Some(2), 6)
        );
        assert_eq!((s.company.cash, s.payout, s.returned), (340, 0, 0));
        assert_eq!(s.company.founding, None);
        let free = found_spent(&founding(None), 60);
        assert_eq!(
            (free.founding, free.company.project.unwrap().firm),
            (1_000, None)
        );
        let dear = found_spent(&founding(Some(2)), 91);
        assert_eq!(
            (dear.construction, dear.founding, dear.returned),
            (0, 0, 1_000)
        );
        assert_eq!((dear.returned_to, dear.company.cash), (Some(2), 0));
        let dear = found_spent(&founding(None), 91);
        assert_eq!(
            (dear.founding, dear.returned, dear.returned_to),
            (0, 0, None)
        );
        assert_eq!(dear.company.project, None);
    }

    /// Yapımı süren yeniden kuruluş (iş yeri yok) sipariş vermez; açılınca beklenen
    /// talebiyle verir.
    #[test]
    fn a_plant_being_built_orders_nothing() {
        let building = Company {
            expected_demand: 500,
            project: Some(Project {
                places: 11,
                months_left: 3,
                firm: Some(2),
                public: false,
            }),
            ..founding(Some(2))
        };
        assert_eq!(ordering_demand(&building), 0);
        let opened = Company {
            capacity: 11,
            project: None,
            ..building
        };
        assert_eq!(ordering_demand(&opened), 500);
    }

    /// İşi olmayan açık tesis (durmuş) kâr payı ödemez.
    #[test]
    fn a_facility_without_jobs_pays_no_dividend() {
        let idle = Company {
            jobs: 0,
            staff: 3,
            ..ready()
        };
        assert_eq!(spent(&idle, 100_000, 0, 10).payout, 0);
        // s13: kâr payı yalnız kârlı ayda (`finance::payout`); eskiden kâr 0 iken
        // de fazla kasadan ödeniyordu.
        let paid = |company: &Company| {
            let (held, dated) = (independent(), (10, 24, 0));
            spend(company, (100_000, 0, 1_000), 1, dated, &held, &rules())
                .unwrap()
                .payout
        };
        assert_eq!(paid(&idle), 0);
        assert!(paid(&ready()) > 0);
    }

    /// Eski kural: dış parayla kurtarılan tesiste firmanın yapım parası bütünüyle
    /// dönerdi. Kurtarma kalktı; yapımı süren tesiste ve bir seviyeye yetmeyen
    /// parada yine bütünüyle döner.
    #[test]
    fn a_busy_plant_returns_the_whole_grant() {
        let building = Company {
            project: Some(Project {
                places: 1,
                months_left: 2,
                firm: None,
                public: false,
            }),
            ..granted()
        };
        let busy = spent(&building, 0, 0, 10);
        assert_eq!((busy.construction, busy.returned), (0, 50));
        let none = spent(&granted(), 0, 0, 11);
        assert_eq!((none.construction, none.returned), (44, 6));
        let poor = spent(&granted(), 0, 0, 51);
        assert_eq!(
            (poor.construction, poor.returned),
            (0, 50),
            "bir seviyeye yetmiyor"
        );
    }

    /// Durmuş (kadrosuz, işsiz) tesis son seviyesini kaybettiği ay kapanır: bütün
    /// kasası sahiplerine ödenir (seviyelerine göre bölünmesi firma hesabında),
    /// büyümek istemez (beklentisinin sıfırlanması `settle`'da). Kadrosu olan tesis aynı durumda
    /// kapanmaz ve kasasını tutar.
    #[test]
    fn a_closing_facility_pays_out_all_its_cash() {
        let stopped = Company {
            capacity: 1,
            jobs: 0,
            staff: 0,
            cash: 777,
            expected_demand: 40,
            streaks: Streaks::default(),
            ..ready()
        };
        let (held, dated) = (Holdings::independent(1).unwrap(), (10, 24, 0));
        let close = |company: &Company| {
            spend(company, (company.cash, 0, 0), 0, dated, &held, &rules()).unwrap()
        };
        let s = close(&stopped);
        assert_eq!((s.closed_places, s.payout), (1, 777));
        let c = &s.company;
        assert_eq!((c.capacity, c.cash, c.wanted), (0, 0, None));
        assert!(c.is_closed());
        let working = close(&Company {
            staff: 1,
            jobs: 1,
            ..stopped.clone()
        });
        assert_eq!(working.closed_places, 0);
        assert_eq!(working.company.capacity, 1);
        assert!(working.payout < 777);
    }

    /// Büyüme adımı önce firmalara sunulur: tesis (gıda ya da ham madde, ikisi de
    /// bu yoldan) ay sonunda `wanted` ile büyümek ister, kendi kasasıyla ancak
    /// ertesi ay büyür; yeni seviyeler bağımsızdır.
    #[test]
    fn own_cash_growth_waits_one_month_for_the_firms() {
        let first = spent(&ready(), 1_000, 0, 10);
        assert_eq!((first.construction, first.company.project), (0, None));
        assert_eq!(first.company.wanted, Some(5));
        let offered = Company {
            wanted: Some(5),
            ..ready()
        };
        let next = spent(&offered, 1_000, 0, 10);
        assert_eq!(next.construction, 50);
        assert_eq!(next.company.project.map(|p| p.firm), Some(None));
        assert_eq!(next.company.wanted, None, "yapım sürerken istemez");
        assert_eq!(spent(&offered, 49, 0, 10).construction, 0, "kasa yetmiyor");
    }

    /// Biten yapımın seviyeleri parasını ödeyenindir; kayıt bunu söyler.
    #[test]
    fn a_finished_build_names_its_payer() {
        let ending = |firm| Company {
            project: Some(Project {
                places: 5,
                months_left: 1,
                firm,
                public: false,
            }),
            ..ready()
        };
        let s = spent(&ending(Some(2)), 0, 0, 10);
        assert_eq!(s.company.capacity, 105);
        assert_eq!(s.opened.map(|p| (p.places, p.firm)), Some((5, Some(2))));
        assert_eq!(
            spent(&ending(None), 0, 0, 10).opened.map(|p| p.firm),
            Some(None)
        );
    }

    /// Boş seviyeler kaldırma sırasına göre kaldırılır: en çok seviyede eşit iki
    /// firma varken bir seviye kaldırılamaz, iki seviye kaldırılır.
    #[test]
    fn closing_follows_the_removal_order() {
        let idle = |capacity| Company {
            capacity,
            streaks: Streaks {
                idle: 12,
                ..Streaks::default()
            },
            jobs: 1,
            ..ready()
        };
        let tied = Holdings::independent(2)
            .and_then(|h| h.transfer(0, 2))
            .unwrap();
        let tied = tied.grown(Some(1), 2).unwrap();
        let close = |company: &Company, held: &Holdings| {
            let money = (0, 0, 1_000);
            let s = spend(company, money, 0, (10, 24, 0), held, &rules()).unwrap();
            s.closed_places
        };
        // 4 seviye, adım 1: iki eşit firmanın biri seçilemez.
        assert_eq!(close(&idle(4), &tied), 0);
        // 40 seviye, adım 2: her biri birer seviye kaybeder.
        let forty = Holdings::independent(20)
            .and_then(|h| h.transfer(0, 20))
            .unwrap()
            .grown(Some(1), 20)
            .unwrap();
        assert_eq!(close(&idle(40), &forty), 2);
        let mixed = Holdings::independent(38)
            .and_then(|h| h.transfer(0, 38))
            .unwrap()
            .grown(None, 2)
            .unwrap();
        assert_eq!(close(&idle(40), &mixed), 2);
        assert_eq!(close(&idle(40), &Holdings::independent(40).unwrap()), 2);
    }

    /// Durmuş tesisin adımını eşit firmalar engellerse, eşitlik kuralının izin
    /// verdiği en küçük kaldırma yapılır: en çok seviyeli eşit firmaların her biri
    /// birer seviye kaybeder. Yoksa son seviyeleri iki firmada eşit kalan tesis
    /// hiç kapanmazdı. Durmamış tesiste eski kural sürer (hiç kaldırılmaz).
    #[test]
    fn a_stopped_facility_is_not_held_open_by_tied_firms() {
        let stopped = |capacity| Company {
            capacity,
            jobs: 0,
            staff: 0,
            streaks: Streaks::default(),
            ..ready()
        };
        let close = |company: &Company, held: &Holdings| {
            let s = spend(company, (0, 0, 1_000), 0, (10, 24, 0), held, &rules()).unwrap();
            (s.closed_places, s.company.capacity)
        };
        let two = Holdings::independent(2)
            .and_then(|h| h.transfer(0, 1))
            .and_then(|h| h.transfer(3, 1))
            .unwrap();
        assert_eq!(
            close(&stopped(2), &two),
            (2, 0),
            "son iki seviye birlikte gider"
        );
        let three = Holdings::independent(6)
            .and_then(|h| h.transfer(0, 2))
            .and_then(|h| h.transfer(3, 2))
            .and_then(|h| h.transfer(5, 2))
            .unwrap();
        assert_eq!(
            close(&stopped(6), &three),
            (3, 3),
            "üç eşit firma birer seviye"
        );
        let working = Company {
            jobs: 1,
            staff: 1,
            streaks: Streaks {
                idle: 12,
                ..Streaks::default()
            },
            ..stopped(6)
        };
        assert_eq!(close(&working, &three), (0, 6));
    }

    /// Girdisi kısılmış ya da hiç üretemeyen tesis yeniden başlamaya yedek tutar:
    /// talebin istediği kadronun `reserve_months` aylık maaşı ve beklenen talebin
    /// aynı ayları kadar girdisi; kâr payındaki aylık maaş da o kadronunkidir.
    /// Kısıtsız tesiste yedek bu ayın işlerinin maaşıdır (eski kural).
    #[test]
    fn a_limited_plant_keeps_a_restart_reserve() {
        let now = Conditions {
            wage: 9_500,
            other_wage: 9_500,
            labor_wage: 9_500,
            skilled_wages: [0, 0],
            input_cost: 730,
            outside_cost: 328,
            priced_outside_cost: 328,
            harvest_bps: 10_000,
            has_materials: false,
            allowed: Some(1_120),
        };
        let at = |limited, restarting| {
            let plan = Plan {
                jobs: 40,
                needed: 100,
                decision: Decision::InputLimited,
                streaks: Streaks {
                    limited,
                    restarting,
                    ..Streaks::default()
                },
            };
            reserves(&plan, &now, 2_800, &rules()).unwrap()
        };
        assert_eq!(at(1, 0), (2 * (100 * 9_500 + 2_800 * 730), 100 * 9_500));
        assert_eq!(at(0, 1), at(1, 0), "yeniden başlarken de");
        assert_eq!(at(0, 0), (2 * 40 * 9_500, 40 * 9_500));
    }

    /// Kapanan tesisin kalan malı hurdaya çıkar; satış ve kasa değişmez.
    #[test]
    fn a_closing_shift_scraps_its_stock() {
        let shift = Shift {
            needed: 10,
            sale: Sale {
                demand: 10,
                sold: 4,
                money: 40,
            },
            staffing: Staffing {
                staff: 0,
                skilled: [0, 0],
                moved: 0,
                carry: 0,
                part: 0,
            },
            wages: 0,
            inputs: 0,
            purchases: 0,
            made: 0,
            missing: 0,
            stock: 6,
            cash: 90,
            scrapped: 0,
        }
        .scrapped();
        assert_eq!((shift.stock, shift.scrapped, shift.cash), (0, 6, 90));
        assert_eq!(shift.sale.sold, 4);
    }
}
