//! Tesislerin aylık durumu: "hiç olay yokken ne durumdaydı" sorusu için. Saf:
//! ay sonundaki dünyadan ve ayın kaydından.

use moneywar_companies::{
    CompanyError, Kind, MonthReport, World,
    events::{decision_code, pay_code},
};
use moneywar_society::Region;

/// Bir tesisin bir ayı. Para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacilityMonth {
    pub month: u32,
    pub region: usize,
    pub facility: Kind,
    /// Ay sonundaki bütün seviyeler, bağımsızların seviyeleri ve iş yerleri.
    pub levels: u32,
    pub independent: u32,
    pub places: u64,
    pub jobs: u64,
    pub staff: u64,
    pub wage: u64,
    pub premium_bps: u32,
    pub price: u64,
    /// Ay sonunda satılabilecek mal.
    pub stock: u64,
    pub produced: u64,
    pub sold: u64,
    pub sales: u64,
    pub profit: i64,
    pub payout: u64,
    pub cash: u64,
    pub decision: &'static str,
    pub pay_decision: &'static str,
}

/// Ayın bütün tesisleri, bölge ve tesis sırasıyla. `world`, `report`'tan sonraki
/// (ay sonundaki) dünyadır.
///
/// # Errors
///
/// Dünyanın ve kaydın tesisleri uyuşmazsa.
pub fn facility_months(
    world: &World,
    report: &MonthReport,
) -> Result<Vec<FacilityMonth>, CompanyError> {
    let month = report.society.month;
    let mut rows = Vec::new();
    for region in Region::ALL {
        let r = region.index();
        let (plants, ledgers) = (world.facilities(region), world.ledgers(region));
        let reports = &report.facilities[r];
        if plants.len() != reports.len() || ledgers.len() != reports.len() {
            return Err(CompanyError::Inconsistent("kayıt: tesis sayısı farklı"));
        }
        for ((plant, held), f) in plants.iter().zip(ledgers).zip(reports) {
            if plant.kind != f.kind {
                return Err(CompanyError::Inconsistent("kayıt: tesis sırası farklı"));
            }
            let c = &f.company;
            rows.push(FacilityMonth {
                month,
                region: r,
                facility: f.kind,
                levels: held.total(),
                independent: held.independent_levels(),
                places: plant.company.capacity,
                jobs: c.jobs,
                staff: c.staff,
                wage: c.wage,
                premium_bps: c.premium_bps,
                price: c.price,
                stock: plant.company.stock,
                produced: c.produced,
                sold: c.sold,
                sales: c.sales,
                profit: c.profit,
                payout: c.payout,
                cash: c.closing_cash,
                decision: decision_code(c.decision),
                pay_decision: pay_code(c.pay_decision),
            });
        }
    }
    Ok(rows)
}
