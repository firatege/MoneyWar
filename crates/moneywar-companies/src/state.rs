//! Devlet (`docs/state-plan.md`): hazinenin gelir satırları, oyundan dışarı giden
//! kâr payının vergisi, otomatik gümrük, bütçe ve eğitim kalitesi. Kural yoksa
//! hiçbir şey değişmez; ölçüm (dışarı giden pay, okul açığı, öğrenci, gümrük
//! sinyalleri) her oyunda kaydedilir.
//!
//! - **Vergi** yalnız oyundan zaten çıkan paradan alınır: bağımsız sahiplerin
//!   payı ve firmaların sahibine verdiği para. Tesis ve firma kasaları, fiyatlar
//!   ve kararlar değişmez; değişen hazine ve dışarı giden tutardır.
//! - **Gümrük** mal başına dönem dönem gözden geçirilir (`tariff`).
//! - **Harcama** eğitim kalitesi (`budget`; para bölgenin hanelerine maaş olarak
//!   döner) ve ihracat primidir (`premium`; eğitimden kalanla, para üreticiye).
//! - **Kamu tesisleri** (`public`): havuzdan büyüme adımı, kâr payı ve
//!   özelleştirme bedeli hazineye.

use moneywar_society::{Need as Want, Region, State, StepReport};
use serde::Serialize;

pub use budget::SchoolReport;
pub(crate) use budget::educate;
pub(crate) use buying::{Book as BuyBook, Buying, Orders, Seller, sell};
pub use buying::{BuyForm, BuyLine, BuyingReport, Contract, GoodBudget};
pub use owners::OwnerReport;
pub(crate) use premium::Candidate;
pub use premium::PremiumReport;
pub use public::{PublicBuild, PublicPlant, PublicReport};
pub use rules::{
    Bounds, BudgetRules, BuyGood, Delivery, EducationDemand, EducationRules, ExportSupport,
    OwnerIncome, PublicPlants, Purchases, StateRules, TariffPolicy, TaxRules, Tenders,
};
pub(crate) use schooling::educate as open_schools;
pub use schooling::{EducationReport, LevelReport};
pub(crate) use tariff::{Month, Seen, observe};
pub use tariff::{Outcome, TariffReview};

use crate::{
    CompanyError, CompanyReport, CompanyRules, FirmReport, Kind,
    foreign::Foreign,
    math::{add, share},
    trade::Premium,
};
use budget::Purse;
use tariff::{Lane, Watch, review};

mod budget;
mod buying;
pub(crate) mod owners;
mod premium;
pub(crate) mod public;
pub(crate) mod rules;
mod schooling;
mod tariff;

const N: usize = Region::COUNT;

/// Ayın devlet kaydı. Hazine: `closing = opening + import_tariffs +
/// export_tariffs + dividend_tax + kamu geliri − spending − kamu yatırımı`
/// (`books::check_state`); `spending ≤ allowance`, harcanınca `opening −
/// spending ≥ reserve`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StateReport {
    pub opening: u64,
    pub import_tariffs: u64,
    pub export_tariffs: u64,
    pub dividend_tax: u64,
    /// Harcama: bölgelerin eğitim bedelleri ve ihracat primlerinin toplamı.
    pub spending: u64,
    pub closing: u64,
    /// Bu ayın harcama tavanı (yıllık bütçe ÷ 12; ilk yıl ve kural yokken 0) ve
    /// hazinede kalacak en az para (geçen yılın gelirinden).
    pub allowance: u64,
    pub reserve: u64,
    /// Bütçe kuralı var mı (ilk yıl tavan sıfırken de)? Yalnız rapor sayfası
    /// içindir, kayda yazılmaz: kural hiçbir şey harcamıyorsa kayıt kuralsız
    /// oyunla aynı kalır.
    #[serde(skip)]
    pub has_budget: bool,
    /// Oyundan dışarı giden kâr payları, vergiden önce: bağımsız sahiplerin payı
    /// ve firmaların sahibine verdiği para. Vergiden sonra dışarı giden, bunların
    /// toplamı − `dividend_tax`'tir.
    pub independents_out: u64,
    pub owners_out: u64,
    /// Bölge başına okul yeri açığı: öğrenci − okul yeri (toplumun kaydından).
    pub school_gaps: [u64; N],
    /// Bölge başına öğrenci, kalite düzeyi ve eğitim harcaması.
    pub schools: [SchoolReport; N],
    /// Eğitim talebi: bölge ve düzey başına açık ve açılan okullar (kural
    /// yoksa yok).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub education: Option<EducationReport>,
    /// Bu ayın gümrük incelemeleri (inceleme ayı değilse boş).
    pub reviews: Vec<TariffReview>,
    /// Bu ayın ihracat primleri (bütçesi ya da ödemesi olan mallar; kural yoksa
    /// boş).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub premiums: Vec<PremiumReport>,
    /// Kamu tesisleri (kural yoksa yok).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public: Option<PublicReport>,
    /// Devlet alımı (kural yoksa yok).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buying: Option<BuyingReport>,
    /// Sahip geliri (kural yoksa yok).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_income: Option<OwnerReport>,
    /// Hazineden firmalar için çıkan (`failure::state_outlay`): kamu seviyelerinin
    /// zarar payı, açık artırmada alınan partiler, yeni firmaların başlangıç parası
    /// ve verilen kredi.
    #[serde(skip_serializing_if = "crate::math::is_nil")]
    pub firm_outlay: u64,
    /// Firmalardan hazineye giren (`credit::FirmCredit::paid_in`): taksit, batışta
    /// el konan kasa ve açık artırmadan gelen. Faizi devlet geliridir.
    #[serde(skip_serializing_if = "crate::math::is_nil")]
    pub firm_income: u64,
}

/// Dünyada tutulan: mal başına (tür numarasıyla) güncel ithalat gümrüğü ve
/// süren dönem. Dış ticaret yoksa boş.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Policy {
    pub tariffs: Vec<u32>,
    watch: Vec<Watch>,
    purse: Purse,
    /// Bölge başına hanelere henüz ödenmemiş devlet parası (ve sahip geliri).
    owed: [i64; N],
    /// Sahip gelirinin bölgelere dağıtılmamış kuruşları.
    owner_pool: u64,
    /// Mal başına (tür numarasıyla) geçen ayın prim isteği ve kıtlığı; prim
    /// kuralı yoksa boş.
    need: Vec<u64>,
    short: Vec<bool>,
    /// Kamu tesisi sayaçları (kural yoksa boş kalır).
    pub(crate) public: public::Book,
    /// Devlet alımının teslim yeri ve süren sözleşmeleri (kural yoksa boş).
    pub(crate) buy: buying::Book,
    /// Eğitim talebinin hesabı (kural yoksa boş).
    schooling: schooling::Book,
}

/// Ayın eğitim harcaması, toplum adımından önce: yılı dönmüş hesap ve bölge
/// başına kalite, bedel ve ay başında ödenmemiş devlet parası.
#[derive(Debug, Clone)]
pub(crate) struct Schools {
    purse: Purse,
    pub reports: [SchoolReport; N],
    /// Eğitim talebinin yeni hesabı ve kaydı (kural yoksa yok).
    demand: Option<(schooling::Book, EducationReport)>,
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
    demand: Option<EducationDemand>,
    support: Option<ExportSupport>,
    public: Option<PublicPlants>,
    buying: Option<Buying>,
    /// Sahip geliri kuralı var mı?
    owner_income: bool,
    /// Mal başına: bir dış pazar alıyor mu (ihraç edilebilir mi)?
    exported: Vec<bool>,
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
            demand: state.and_then(|s| s.education_demand),
            support: state.and_then(|s| s.export_support),
            public: state.and_then(|s| s.public_plants),
            buying: match state {
                Some(s) => Buying::new(s.purchases.as_ref(), s.tenders.as_ref(), |id| {
                    rules::kind_of(rules, id)
                })?,
                None => None,
            },
            owner_income: state.is_some_and(|s| s.owner_income.is_some()),
            exported: crate::foreign::bought_abroad(rules),
            seed: rules.firms.as_ref().and_then(|f| f.tie_seed).unwrap_or(0),
        })
    }

    pub(crate) const fn tax_bps(&self) -> u32 {
        self.tax_bps
    }

    /// İhracat priminin oranı; kural yoksa 0.
    pub(crate) fn premium_bps(&self) -> u32 {
        self.support.map_or(0, |s| s.max_bps)
    }

    /// Oyun başı: gümrükler veridedir.
    pub(crate) fn start(&self) -> Policy {
        Policy {
            tariffs: self.lanes.iter().map(|(_, l)| l.start).collect(),
            watch: vec![Watch::default(); self.lanes.len()],
            purse: Purse::default(),
            owed: [0; N],
            owner_pool: 0,
            need: Vec::new(),
            short: Vec::new(),
            public: public::Book::default(),
            buy: buying::Book::default(),
            schooling: schooling::Book::default(),
        }
    }

    /// Devlet alımı kuralı.
    pub(crate) const fn buying(&self) -> Option<&Buying> {
        self.buying.as_ref()
    }

    /// Sahip geliri kuralı var mı?
    pub(crate) const fn owner_income(&self) -> bool {
        self.owner_income
    }

    /// Bütçe kuralı var mı?
    pub(crate) const fn has_budget(&self) -> bool {
        self.budget.is_some()
    }

    /// Kamu tesisi kuralı.
    pub(crate) const fn public(&self) -> Option<PublicPlants> {
        self.public
    }

    /// Eşitlik kurasının tohumu.
    pub(crate) const fn seed(&self) -> u64 {
        self.seed
    }

    /// Bu ay kamu seviyeleri satılık olan tesisler (kural yoksa boş).
    pub(crate) fn selling(
        &self,
        policy: &Policy,
        owners: &crate::firm::Owners,
        month: u32,
    ) -> Vec<(usize, usize)> {
        self.public.map_or_else(Vec::new, |rules| {
            public::selling(rules, &policy.public, owners, (self.seed, month))
        })
    }

    /// Ay başı: mal başına (tür numarasıyla) ihracat primi; `left`, eğitimden
    /// kalan aylık tavandır. Kural yoksa boş.
    pub(crate) fn premiums(
        &self,
        policy: &Policy,
        left: u64,
    ) -> Result<(Vec<Candidate>, Vec<Option<Premium>>), CompanyError> {
        let Some(support) = self.support else {
            return Ok((Vec::new(), Vec::new()));
        };
        let candidates: Vec<Candidate> = (self.lanes.iter().enumerate())
            .map(|(k, (_, lane))| Candidate {
                good: lane.good,
                is_exported: self.exported.get(k).copied().unwrap_or(false),
                was_short: policy.short.get(k).copied().unwrap_or(false),
                is_discounted: policy.tariffs.get(k).is_some_and(|t| *t < lane.start),
                need: policy.need.get(k).copied().unwrap_or(0),
            })
            .collect();
        let premiums = premium::budgets(support, left, &candidates)?;
        Ok((candidates, premiums))
    }

    /// İhraç edilebilen mallar (prim kuralı varsa), tür numarasıyla.
    pub(crate) fn exported(&self) -> impl Iterator<Item = Kind> + '_ {
        (self.lanes.iter().enumerate())
            .filter(|(k, _)| self.support.is_some() && self.exported.get(*k) == Some(&true))
            .map(|(_, (_, l))| l.good)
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
        let cap = purse.cap(treasury);
        let draw = (self.seed, month);
        // Eğitim talebi varsa kalite kuralı harcamaz (§6.12).
        let (reports, demand) = match (&self.demand, &self.education) {
            (Some(rules), _) => {
                let plan =
                    schooling::plan(rules, (&policy.schooling, society), (&needs, cap), draw)?;
                (plan.schools, Some((plan.book, plan.report)))
            }
            (None, Some(rules)) => (budget::allocate(rules, cap, &needs, draw)?, None),
            (None, None) => (
                needs.map(|n| SchoolReport {
                    students: n.students,
                    ..SchoolReport::default()
                }),
                None,
            ),
        };
        let mut reports = reports;
        for (report, carried) in reports.iter_mut().zip(policy.owed) {
            report.carried = carried;
        }
        Ok(Schools {
            purse,
            reports,
            demand,
        })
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
        Ok((
            Policy {
                tariffs,
                watch,
                ..old.clone()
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

    /// Ay sonu: bölge başına ödenen devlet payıyla ve bölgeye yazılan sahip
    /// geliriyle kayıtlar (`paid`, `owners`, kalan).
    pub(crate) fn settle(
        &self,
        paid: &[u64; N],
        owners: &[u64; N],
    ) -> Result<[SchoolReport; N], CompanyError> {
        let mut out = self.reports;
        for ((s, paid), owners) in out.iter_mut().zip(paid).zip(owners) {
            let spent = i128::from(s.spent) + i128::from(*owners);
            let owed = i128::from(s.carried) + spent - i128::from(*paid);
            s.paid = *paid;
            s.owners = *owners;
            s.owed = i64::try_from(owed).map_err(|_| CompanyError::Overflow)?;
        }
        Ok(out)
    }

    /// Ay sonu: hesap, ayın geliriyle; tavan ve kasa kaydı; ödenmemiş para ve
    /// sahip gelirinin kalanı; eğitim talebinin hesabı bu ayın boş işleriyle.
    pub(crate) fn close(
        &self,
        policy: Policy,
        (income, society): (u64, &StepReport),
        (settled, owner_pool): (&[SchoolReport; N], u64),
    ) -> Result<Policy, CompanyError> {
        let schooling = match &self.demand {
            Some((book, _)) => book.clone().close(society),
            None => policy.schooling.clone(),
        };
        Ok(Policy {
            purse: self.purse.earn(income)?,
            owed: settled.map(|s| s.owed),
            owner_pool,
            schooling,
            ..policy
        })
    }

    /// Ayın eğitim talebi kaydı (kural yoksa yok).
    pub(crate) fn education(&self) -> Option<EducationReport> {
        self.demand.as_ref().map(|(_, report)| report.clone())
    }

    pub(crate) const fn limits(&self) -> (u64, u64) {
        (self.purse.allowance, self.purse.reserve)
    }

    /// Eğitimden sonra bu ay harcanabilecek para (ihracat primine).
    pub(crate) fn rest(&self, treasury: u64) -> Result<u64, CompanyError> {
        Ok(self.purse.cap(treasury).saturating_sub(self.spending()?))
    }
}

impl Policy {
    /// Sahip gelirinin dağıtılmamış kuruşları.
    pub(crate) const fn owner_pool(&self) -> u64 {
        self.owner_pool
    }

    /// Ay sonu devlet alımı defteri.
    pub(crate) fn with_buy(self, buy: buying::Book) -> Self {
        Self { buy, ..self }
    }

    /// Ay sonu kamu tesisi sayaçları.
    pub(crate) fn with_public(self, public: public::Book) -> Self {
        Self { public, ..self }
    }

    /// Ay sonu: gelecek ayın prim bütçesi için mal başına (tür numarasıyla) bu
    /// ayın prim isteği ve kıtlığı. Prim kuralı yoksa çağrılmaz.
    pub(crate) fn with_premium(self, need: Vec<u64>, short: Vec<bool>) -> Self {
        Self {
            need,
            short,
            ..self
        }
    }
}

/// Ayın ihracat primi kaydı: adaylar, bütçeler ve dış gönderiler.
pub(crate) fn premium_reports(
    (candidates, premiums): (&[Candidate], &[Option<Premium>]),
    routes: &[crate::ForeignRoute],
) -> Result<Vec<PremiumReport>, CompanyError> {
    premium::reports(candidates, premiums, routes)
}

/// Oyundan dışarı giden kâr payları: bağımsız sahiplerin payı (tesislerin
/// ödediği − firmaların aldığı − kamu payı) ve firmaların sahibine verdiği.
pub(crate) fn outgoing(
    plants: &[Vec<CompanyReport>; N],
    firms: &[FirmReport],
) -> Result<(u64, u64), CompanyError> {
    let paid = (plants.iter().flatten()).try_fold(0, |sum, c| add(sum, c.payout))?;
    let public = (plants.iter().flatten()).try_fold(0, |sum, c| add(sum, c.public_payout))?;
    let taken = add(
        (firms.iter()).try_fold(0, |sum, f| add(sum, f.payouts))?,
        public,
    )?;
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
