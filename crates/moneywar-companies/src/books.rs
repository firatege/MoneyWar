//! Her ay sonunda gıda, kasa, değer ve işçi hesaplarını kontrol eder.
//!
//! Kayıtlar birbiriyle olduğu kadar toplumun kendi raporuyla da karşılaştırılır;
//! yoksa iki tarafta aynı yanlış sayı kullanıldığında hata görünmezdi.

use moneywar_society::{Job, Need, Region, StepReport};

use crate::{Company, CompanyError, FoodReport};

const GENERAL: usize = Job::General as usize;

/// `general`, gelenler dahil bölgedeki bütün genel işçilerdir.
pub(crate) fn check(
    region: Region,
    old: &Company,
    new: &Company,
    report: &FoodReport,
    society: &StepReport,
    general: u64,
) -> Result<(), CompanyError> {
    let books = [
        ("gıda", is_food_balanced(old, new, report)),
        ("satış", is_sale_real(old, report, society, region)),
        ("kasa", is_cash_balanced(old, new, report)),
        ("net değer", is_worth_balanced(old, new, report)),
        (
            "işçi",
            are_workers_balanced(old, new, report, general)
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
    use crate::{FoodRules, Simulation};
    use moneywar_society::Scenario;

    type Change = fn(&mut FoodReport);

    /// Doğru bir ay kabul edilir; tek bir yanlış sayı doğru hesapta yakalanır.
    #[test]
    fn every_book_catches_a_false_record() {
        let rules = FoodRules::from_json(include_str!("../scenarios/food.json")).unwrap();
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
        let scenario = Scenario::from_json(json).unwrap();
        let history = Simulation::new(&scenario, &rules).unwrap().run(1).unwrap();
        let region = Region::Ege;
        let (old, new) = (history.first().company(region), history.last());
        let month = &history.reports()[0];
        let right = &month.food[region.index()];
        let general = right.staff + right.other_staff;
        let broken = |report: &FoodReport| {
            let new = new.company(region);
            match check(region, old, new, report, &month.society, general) {
                Err(CompanyError::BooksBroken { book, .. }) => Some(book),
                _ => None,
            }
        };
        assert_eq!(broken(right), None);

        let changes: [(&str, Change); 10] = [
            ("gıda", |r| r.produced += 1),
            ("gıda", |r| r.demand -= 1),
            ("satış", |r| r.sales += 1),
            ("satış", |r| r.price += 1),
            ("satış", |r| r.needed += 1),
            ("satış", |r| r.essentials *= 2),
            ("kasa", |r| r.wages += 1),
            ("kasa", |r| r.closing_cash += 1),
            ("net değer", |r| r.profit += 1),
            ("işçi", |r| r.other_posts += 1),
        ];
        for (i, (book, change)) in changes.into_iter().enumerate() {
            let mut report = right.clone();
            change(&mut report);
            assert_eq!(broken(&report), Some(book), "#{i}");
        }
    }
}
