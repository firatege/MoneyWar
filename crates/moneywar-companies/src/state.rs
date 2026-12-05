//! Devlet (`docs/state-plan.md`): hazinenin gelir satırları, oyundan dışarı giden
//! kâr payının vergisi, otomatik gümrük, bütçe ve eğitim kalitesi. Kural yoksa
//! hiçbir şey değişmez; ölçüm (dışarı giden pay, okul açığı, öğrenci, gümrük
//! sinyalleri) her oyunda kaydedilir.
//!
//! - **Vergi** yalnız oyundan zaten çıkan paradan alınır: bağımsız sahiplerin
//!   payı ve firmaların sahibine verdiği para. Tesis ve firma kasaları, fiyatlar
//!   ve kararlar değişmez; değişen hazine ve dışarı giden tutardır.
//! - **Gümrük** mal başına dönem dönem gözden geçirilir (`tariff`).
//! - **Harcama** yalnız eğitim kalitesidir (`budget`); para bölgenin hanelerine
//!   maaş olarak döner.

use moneywar_society::{Need as Want, Region, State, StepReport};
use serde::Serialize;

pub use budget::SchoolReport;
pub(crate) use budget::educate;
pub use rules::{Bounds, BudgetRules, EducationRules, StateRules, TariffPolicy, TaxRules};
pub(crate) use tariff::{Month, Seen, observe};
pub use tariff::{Outcome, TariffReview};

use crate::{
    CompanyError, CompanyReport, CompanyRules, FirmReport, Kind,
    foreign::Foreign,
    math::{add, share},
};
use budget::Purse;
use tariff::{Lane, Watch, review};

mod budget;
pub(crate) mod rules;
mod tariff;

const N: usize = Region::COUNT;

/// Ayın devlet kaydı. Hazine: `closing = opening + import_tariffs +
/// export_tariffs + dividend_tax − spending` (`books::check_state`);
/// `spending ≤ allowance`, harcanınca `closing ≥ reserve`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StateReport {
    pub opening: u64,
    pub import_tariffs: u64,
    pub export_tariffs: u64,
    pub dividend_tax: u64,
    /// Harcama: bölgelerin eğitim bedellerinin toplamı.
    pub spending: u64,
    pub closing: u64,
    /// Bu ayın harcama tavanı (yıllık bütçe ÷ 12; ilk yıl ve kural yokken 0) ve
    /// hazinede kalacak en az para (geçen yılın gelirinden).
    pub allowance: u64,
    pub reserve: u64,
    /// Oyundan dışarı giden kâr payları, vergiden önce: bağımsız sahiplerin payı
    /// ve firmaların sahibine verdiği para. Vergiden sonra dışarı giden, bunların
    /// toplamı − `dividend_tax`'tir.
    pub independents_out: u64,
    pub owners_out: u64,
    /// Bölge başına okul yeri açığı: öğrenci − okul yeri (toplumun kaydından).
    pub school_gaps: [u64; N],
    /// Bölge başına öğrenci, kalite düzeyi ve eğitim harcaması.
    pub schools: [SchoolReport; N],
    /// Bu ayın gümrük incelemeleri (inceleme ayı değilse boş).
    pub reviews: Vec<TariffReview>,
}

/// Dünyada tutulan: mal başına (tür numarasıyla) güncel ithalat gümrüğü ve
/// süren dönem. Dış ticaret yoksa boş.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Policy {
    pub tariffs: Vec<u32>,
    watch: Vec<Watch>,
    purse: Purse,
    /// Bölge başına hanelere henüz ödenmemiş devlet parası.
    owed: [i64; N],
}

/// Ayın eğitim harcaması, toplum adımından önce: yılı dönmüş hesap ve bölge
/// başına kalite, bedel ve ay başında ödenmemiş devlet parası.
#[derive(Debug, Clone)]
pub(crate) struct Schools {
    purse: Purse,
    pub reports: [SchoolReport; N],
}

/// Kuralların simülasyondaki kopyası.
#[derive(Debug, Clone)]
pub(crate) struct Government {
    tax_bps: u32,
    policy: TariffPolicy,
    /// Kural var mı (yoksa sinyaller yalnız sayılır)?
    acts: bool,
    /// Mal başına: incelenir mi (bir pazar satıyor mu) ve kuralı.
    lanes: Vec<(bool, Lane)>,
    budget: Option<BudgetRules>,
    education: Option<EducationRules>,
    /// Eşitlik kurasının tohumu (`firms.tie_seed`, yoksa 0).
    seed: u64,
}

impl Government {
    pub(crate) fn new(
        rules: &CompanyRules,
        foreign: Option<&Foreign>,
    ) -> Result<Self, CompanyError> {
        let state = rules.state.as_ref();
        let given = state.and_then(|s| s.tariff_policy.clone());
        let acts = given.is_some();
        let policy = given.unwrap_or(rules::DRY_RUN);
        let sold = crate::foreign::sold_abroad(rules);
        let lanes = match foreign {
            Some(foreign) => (rules.facilities.iter().enumerate())
                .map(|(at, f)| {
                    let good = Kind::new(at)?;
                    let (low, high) = rules::bounds(&policy, &f.output);
                    let start = foreign.tariff(good).import_bps;
                    let is_sold = sold.get(at).copied().unwrap_or(false);
                    Ok((
                        is_sold,
                        Lane {
                            good,
                            low,
                            high,
                            start,
                        },
                    ))
                })
                .collect::<Result<_, CompanyError>>()?,
            None => Vec::new(),
        };
        Ok(Self {
            tax_bps: state.and_then(|s| s.taxes).map_or(0, |t| t.dividend_bps),
            policy,
            acts,
            lanes,
            budget: state.and_then(|s| s.budget),
            education: state.and_then(|s| s.education),
            seed: rules.firms.as_ref().and_then(|f| f.tie_seed).unwrap_or(0),
        })
    }

    pub(crate) const fn tax_bps(&self) -> u32 {
        self.tax_bps
    }

    /// Oyun başı: gümrükler veridedir.
    pub(crate) fn start(&self) -> Policy {
        Policy {
            tariffs: self.lanes.iter().map(|(_, l)| l.start).collect(),
            watch: vec![Watch::default(); self.lanes.len()],
            purse: Purse::default(),
            owed: [0; N],
        }
    }

    /// Ay başı: bütçe yılı döner, eğitim kalitesi bölgelere dağıtılır. `wages`
    /// bölgelerin (senaryonun) genel maaşıdır; öğrenci ve eğitim seviyesi ay
    /// başındaki toplumdan.
    pub(crate) fn schools(
        &self,
        (policy, treasury): (&Policy, u64),
        society: &State,
        wages: &[u64; N],
        month: u32,
    ) -> Result<Schools, CompanyError> {
        let purse = policy.purse.roll(self.budget, treasury, month)?;
        let needs = Region::ALL.map(|region| budget::Need {
            students: budget::students(society.region(region)),
            wage: wages[region.index()],
            level_bps: society.education_level(region),
        });
        let reports = match &self.education {
            Some(rules) => {
                budget::allocate(rules, purse.cap(treasury), &needs, (self.seed, month))?
            }
            None => needs.map(|n| SchoolReport {
                students: n.students,
                ..SchoolReport::default()
            }),
        };
        let mut reports = reports;
        for (report, carried) in reports.iter_mut().zip(policy.owed) {
            report.carried = carried;
        }
        Ok(Schools { purse, reports })
    }

    /// İncelenen mallar (bir pazarın sattığı), tür numarasıyla.
    pub(crate) fn watched(&self) -> impl Iterator<Item = Kind> + '_ {
        (self.lanes.iter())
            .filter(|(is_sold, _)| *is_sold)
            .map(|(_, l)| l.good)
    }

    /// Ayın gözlemleri (`watched` sırasıyla) eklenir; inceleme ayında karar.
    pub(crate) fn next(
        &self,
        old: &Policy,
        seens: &[Seen],
        month: u32,
    ) -> Result<(Policy, Vec<TariffReview>), CompanyError> {
        let is_review = month.is_multiple_of(self.policy.review_months);
        let (mut tariffs, mut watch) = (old.tariffs.clone(), old.watch.clone());
        let mut reviews = Vec::new();
        for (kind, seen) in self.watched().zip(seens) {
            let k = kind.index();
            let (Some((_, lane)), Some(current), Some(w)) =
                (self.lanes.get(k), tariffs.get(k).copied(), watch.get(k))
            else {
                return Err(CompanyError::Inconsistent("gümrük: mal yok"));
            };
            let added = w.add(*seen)?;
            if !is_review {
                watch[k] = added;
                continue;
            }
            let (after, next, record) =
                review(&self.policy, (*lane, self.acts), (current, &added), month);
            tariffs[k] = after;
            watch[k] = next;
            reviews.push(record);
        }
        let (purse, owed) = (old.purse, old.owed);
        Ok((
            Policy {
                tariffs,
                watch,
                purse,
                owed,
            },
            reviews,
        ))
    }
}

impl Schools {
    /// Ayın toplam harcaması.
    pub(crate) fn spending(&self) -> Result<u64, CompanyError> {
        (self.reports.iter()).try_fold(0, |sum, s| add(sum, s.spent))
    }

    /// Bölge başına bu ayın bedeli ve onunla birlikte hanelere ödenecek devlet
    /// parası.
    pub(crate) fn dues(&self) -> Result<[(u64, i64); N], CompanyError> {
        let mut out = [(0, 0); N];
        for (slot, s) in out.iter_mut().zip(&self.reports) {
            let spent = i64::try_from(s.spent).map_err(|_| CompanyError::Overflow)?;
            let due = s.carried.checked_add(spent).ok_or(CompanyError::Overflow)?;
            *slot = (s.spent, due);
        }
        Ok(out)
    }

    /// Ay sonu: bölge başına ödenen devlet payıyla kayıtlar (`paid`, ödenen ve
    /// kalan).
    pub(crate) fn settle(&self, paid: &[u64; N]) -> Result<[SchoolReport; N], CompanyError> {
        let mut out = self.reports;
        for (s, paid) in out.iter_mut().zip(paid) {
            let spent = i128::from(s.spent);
            let owed = i128::from(s.carried) + spent - i128::from(*paid);
            s.paid = *paid;
            s.owed = i64::try_from(owed).map_err(|_| CompanyError::Overflow)?;
        }
        Ok(out)
    }

    /// Ay sonu: hesap, ayın geliriyle; tavan ve kasa kaydı; ödenmemiş para.
    pub(crate) fn close(
        &self,
        policy: Policy,
        income: u64,
        settled: &[SchoolReport; N],
    ) -> Result<Policy, CompanyError> {
        Ok(Policy {
            purse: self.purse.earn(income)?,
            owed: settled.map(|s| s.owed),
            ..policy
        })
    }

    pub(crate) const fn limits(&self) -> (u64, u64) {
        (self.purse.allowance, self.purse.reserve)
    }
}

/// Oyundan dışarı giden kâr payları: bağımsız sahiplerin payı (tesislerin
/// ödediği − firmaların aldığı) ve firmaların sahibine verdiği.
pub(crate) fn outgoing(
    plants: &[Vec<CompanyReport>; N],
    firms: &[FirmReport],
) -> Result<(u64, u64), CompanyError> {
    let paid = (plants.iter().flatten()).try_fold(0, |sum, c| add(sum, c.payout))?;
    let taken = (firms.iter()).try_fold(0, |sum, f| add(sum, f.payouts))?;
    let owners = (firms.iter()).try_fold(0, |sum, f| add(sum, f.to_owner))?;
    let independents = (paid.checked_sub(taken)).ok_or(CompanyError::Inconsistent(
        "firmaların payı ödenenden büyük",
    ))?;
    Ok((independents, owners))
}

/// Kâr payı vergisi: iki dışarı akışın her birinden aşağı yuvarlanmış pay.
pub(crate) fn tax((independents, owners): (u64, u64), bps: u32) -> Result<u64, CompanyError> {
    add(share(independents, bps)?, share(owners, bps)?)
}

/// Bölge başına okul yeri açığı: öğrenci − yer (fazla yer sayılmaz).
pub(crate) fn school_gaps(society: &StepReport) -> [u64; N] {
    society.wellbeing.each_ref().map(|w| {
        let learning = &w.needs[Want::Learning as usize];
        learning.needed.saturating_sub(learning.supplied)
    })
}

#[cfg(test)]
mod tests;
