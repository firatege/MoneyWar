//! Her ay sonunda gıda, kasa, değer ve işçi hesaplarını kontrol eder.
//!
//! Kayıtlar birbiriyle olduğu kadar toplumun kendi raporuyla da karşılaştırılır;
//! yoksa iki tarafta aynı yanlış sayı kullanıldığında hata görünmezdi.

use moneywar_society::{EconomyInput, Job, Labor, Need, Region, StepReport};

use crate::{Company, CompanyError, FoodReport, math::BPS, rules::MAX_VALUE};

const GENERAL: usize = Job::General as usize;

/// Maaş hesabının, şirketin kayıtlarından bağımsız kaynakları.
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

pub(crate) fn check(
    region: Region,
    old: &Company,
    new: &Company,
    report: &FoodReport,
    society: &StepReport,
    payroll: &Payroll,
) -> Result<(), CompanyError> {
    let books = [
        ("gıda", is_food_balanced(old, new, report)),
        ("satış", is_sale_real(old, report, society, region)),
        ("kasa", is_cash_balanced(old, new, report)),
        (
            "maaş",
            is_pay_balanced(old, new, report)
                && is_wage_right(report, payroll)
                && are_households_paid(report, society, region, payroll),
        ),
        ("net değer", is_worth_balanced(old, new, report)),
        (
            "işçi",
            are_workers_balanced(old, new, report, payroll.general)
                && society.labor[region.index()].posts[GENERAL] == report.jobs + report.other_posts,
        ),
    ];
    match books.into_iter().find(|(_, is_balanced)| !is_balanced) {
        Some((book, _)) => Err(CompanyError::BooksBroken {
            region: region.name(),
            month: society.month,
            book,
        }),
        None => Ok(()),
    }
}

fn sum(values: &[u64]) -> u128 {
    values.iter().map(|v| u128::from(*v)).sum()
}

fn product(a: u64, b: u64) -> u128 {
    u128::from(a) * u128::from(b)
}

fn is_food_balanced(old: &Company, new: &Company, r: &FoodReport) -> bool {
    r.opening_stock == old.stock
        && r.sold == r.demand.min(old.stock)
        && sum(&[old.stock, r.produced]) == sum(&[r.sold, new.stock])
}

/// Satış geçerli fiyattan yapılmalı; ihtiyacı ve gıdaya yeten parayı aşmamalı.
/// Başka bölgeden gelenler oradaki geçim masrafını her zaman öder; bu,
/// toplum kodunun kuralıdır.
fn is_sale_real(old: &Company, r: &FoodReport, society: &StepReport, region: Region) -> bool {
    let i = region.index();
    let money: u128 = (society.income[i].groups.iter())
        .map(|g| u128::from(g.income).min(product(g.people, r.essentials)))
        .sum();
    let incoming: u64 = society.away[i].incoming.iter().sum();
    let budget = money + product(incoming, r.essentials);
    r.price == old.price
        && u128::from(r.sales) == product(r.sold, r.price)
        && r.needed == society.wellbeing[i].needs[Need::Food as usize].needed
        && r.demand <= r.needed
        && product(r.sales, r.essentials) <= budget * u128::from(r.price)
}

fn is_cash_balanced(old: &Company, new: &Company, r: &FoodReport) -> bool {
    let income = sum(&[old.cash, r.sales, r.injection]);
    u128::from(r.wages) == product(new.staff, r.wage)
        && r.closing_cash == new.cash
        && income == sum(&[r.wages, r.inputs, r.construction, r.payout, new.cash])
}

/// Diğer maaş senaryodan gelir; şirketin maaşı prim kadar fazladır.
fn is_wage_right(r: &FoodReport, payroll: &Payroll) -> bool {
    let other = u128::from(r.other_wage);
    let full = u128::from(BPS);
    let wage = other + other * u128::from(r.premium_bps) / full;
    let limit = other.max(u128::from(MAX_VALUE));
    r.other_wage == payroll.other_wage && u128::from(r.wage) == wage.min(limit)
}

/// Toplumun ödediği bütün maaşlardan diğer meslekler çıkınca, bölgenin kendi
/// genel işçilerinin ortalama maaşı kalır.
fn are_households_paid(
    r: &FoodReport,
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
fn is_pay_balanced(old: &Company, new: &Company, r: &FoodReport) -> bool {
    let signed = |value: u128| i128::try_from(value).ok();
    let due = product(new.staff, r.wage) + product(r.other_staff, r.other_wage);
    let paid = product(new.staff, r.average_wage) + product(r.other_staff, r.average_wage);
    let change = i128::from(new.pay_balance) - i128::from(old.pay_balance);
    let balances = signed(paid).zip(signed(due));
    balances.is_some_and(|(paid, due)| paid - due == change)
        && r.pay_balance == new.pay_balance
        && r.premium_bps == new.premium_bps
        && (r.other_wage..=r.wage).contains(&r.average_wage)
}

fn worth(company: &Company, r: &FoodReport) -> i128 {
    let places = i128::from(company.capacity) + company.project.map_or(0, |p| p.places.into());
    i128::from(company.cash)
        + i128::from(company.stock) * i128::from(r.stock_value)
        + places * i128::from(r.place_value)
}

fn is_worth_balanced(old: &Company, new: &Company, r: &FoodReport) -> bool {
    let closed = i128::from(r.closed_places) * i128::from(r.place_value);
    let expected = i128::from(r.profit) + i128::from(r.injection) - i128::from(r.payout) - closed;
    worth(new, r) - worth(old, r) == expected
}

fn are_workers_balanced(old: &Company, new: &Company, r: &FoodReport, general: u64) -> bool {
    new.staff <= new.jobs
        && new.jobs == r.jobs
        && r.jobs <= old.capacity
        && r.other_staff <= r.other_posts
        && sum(&[new.staff, r.other_staff]) == u128::from(general)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FoodRules, History, Simulation, in_kurus};
    use moneywar_society::{MonthInput, Scenario};

    type Change = fn(&mut FoodReport);

    const REGION: Region = Region::Ege;
    const I: usize = REGION.index();

    /// Bir aylık doğru kayıtlar ve toplumun o ayki girdisi.
    struct Month {
        history: History,
        input: MonthInput,
    }

    impl Month {
        fn play() -> Self {
            let rules = FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap();
            let json = include_str!("../../moneywar-society/scenarios/baseline.json");
            let scenario = Scenario::from_json(json).unwrap();
            Self {
                history: Simulation::new(&scenario, &rules).unwrap().run(1).unwrap(),
                input: in_kurus(&scenario).input(1),
            }
        }

        fn old(&self) -> &Company {
            self.history.first().company(REGION)
        }

        fn new_company(&self) -> &Company {
            self.history.last().company(REGION)
        }

        fn food(&self) -> &FoodReport {
            &self.history.reports()[0].food[I]
        }

        fn society(&self) -> &StepReport {
            &self.history.reports()[0].society
        }

        fn payroll(&self) -> Payroll<'_> {
            Payroll {
                general: self.food().staff + self.food().other_staff,
                other_wage: self.food().other_wage,
                economy: &self.input.regions[I].economy,
                labor: self.history.last().society().labor(REGION),
            }
        }

        /// Yanlış çıkan hesabın adı.
        fn broken(&self, new: &Company, report: &FoodReport) -> Option<&'static str> {
            let (society, payroll) = (self.society(), self.payroll());
            match check(REGION, self.old(), new, report, society, &payroll) {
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
        assert_eq!(month.broken(month.new_company(), month.food()), None);

        let changes: [(&str, Change); 14] = [
            ("gıda", |r| r.produced += 1),
            ("gıda", |r| r.demand -= 1),
            ("satış", |r| r.sales += 1),
            ("satış", |r| r.price += 1),
            ("satış", |r| r.needed += 1),
            ("satış", |r| r.essentials *= 2),
            ("kasa", |r| r.wages += 1),
            ("kasa", |r| r.closing_cash += 1),
            ("maaş", |r| r.average_wage += 1),
            ("maaş", |r| r.other_wage -= 1),
            ("maaş", |r| r.premium_bps += 1),
            ("maaş", |r| r.pay_balance += 1),
            ("net değer", |r| r.profit += 1),
            ("işçi", |r| r.other_posts += 1),
        ];
        for (i, (book, change)) in changes.into_iter().enumerate() {
            let mut report = month.food().clone();
            change(&mut report);
            let broken = month.broken(month.new_company(), &report);
            assert_eq!(broken, Some(book), "#{i}");
        }
    }

    /// Şirketin durumu ve raporu aynı yanlış sayıyı taşısa da fark edilir.
    #[test]
    fn the_same_mistake_in_both_records_is_caught() {
        let month = Month::play();
        let broken = |premium_bps, pay_balance| {
            let company = Company {
                premium_bps,
                pay_balance,
                ..month.new_company().clone()
            };
            let report = FoodReport {
                premium_bps,
                pay_balance,
                ..month.food().clone()
            };
            month.broken(&company, &report)
        };
        assert_eq!(broken(0, 0), None);
        assert_eq!(broken(200, 0), Some("maaş"));
        assert_eq!(broken(0, 1), Some("maaş"));

        let payroll = month.payroll();
        let false_wages: [Change; 3] = [
            |r| r.wage += 1,
            |r| r.premium_bps += 200,
            |r| (r.other_wage, r.wage) = (r.other_wage + 100, r.wage + 100),
        ];
        for change in false_wages {
            let mut report = month.food().clone();
            change(&mut report);
            assert!(!is_wage_right(&report, &payroll));
        }
    }

    #[test]
    fn pay_must_match_what_society_paid() {
        let month = Month::play();
        let (food, payroll) = (month.food(), month.payroll());
        assert!(are_households_paid(food, month.society(), REGION, &payroll));

        let mut society = month.society().clone();
        society.income[I].wages += 1;
        assert!(!are_households_paid(food, &society, REGION, &payroll));

        let mut economy = payroll.economy.clone();
        economy.wages[GENERAL] += 1;
        let told = Payroll {
            economy: &economy,
            ..payroll
        };
        assert!(!are_households_paid(food, month.society(), REGION, &told));
    }

    /// Hesap tutsa bile ortalama iki maaşın dışına çıkamaz.
    #[test]
    fn the_average_wage_stays_between_both_wages() {
        let month = Month::play();
        let right = month.food();
        let is_balanced = |change: u64| {
            let balance = i64::try_from((right.staff + right.other_staff) * change).unwrap();
            let new = Company {
                pay_balance: balance,
                ..month.new_company().clone()
            };
            let report = FoodReport {
                average_wage: right.average_wage + change,
                pay_balance: balance,
                ..right.clone()
            };
            is_pay_balanced(month.old(), &new, &report)
        };
        assert!(is_balanced(0));
        assert!(!is_balanced(1));
    }
}
