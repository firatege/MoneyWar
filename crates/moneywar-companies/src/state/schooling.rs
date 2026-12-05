//! Eğitimin arzı ve talebi (`docs/state-plan.md` §6.12).
//!
//! Her ay, bölge ve eğitim düzeyi (lise, yükseköğretim) başına açık: o düzeyi
//! isteyen boş işler (geçen ayın teknik ve uzmanlık boşları) − o düzeyde
//! işsizler (ay başı). Açığın son 12 ayın ortalaması `need_months` ay üst üste
//! artıysa devlet o bölgede o düzeyde okul açar: yeni yetişkinlerin o düzeydeki
//! payı bir adım artar (temel eğitimden alınır). Açık sıfır ya da eksiyken yeni
//! okul açılmaz; açılan kapanmaz.
//!
//! Bedel her ay ödenir (bütçeden ilk harcama; devlet alımı ve prim kalanla):
//! öğrenci × genel maaş × `cost_wage_bps` × pay (yükseköğretim iki kat). Tavan
//! eskisinin bedeline yetmezse o ay bütün paylar aynı oranda küçülür. Aynı ay
//! birden çok aday varsa önce açığı büyük olan; eşitlikte tohumlu kura.

use moneywar_society::{Job, MonthInput, Region, State, StepReport};
use serde::Serialize;

use crate::{
    CompanyError,
    math::{BPS, add},
};

use super::{
    budget::{Need, SchoolReport, lot},
    rules::EducationDemand,
};

const N: usize = Region::COUNT;

/// Düzeyler: lise, yükseköğretim. İstedikleri iş ve işsizlerin eğitim sırası.
pub(crate) const LEVELS: usize = 2;
const JOBS: [Job; LEVELS] = [Job::Technical, Job::Professional];
const QUALIFICATIONS: [usize; LEVELS] = [1, 2];
/// Bir öğrencinin bedeli, düzeye göre (yükseköğretim iki kat).
const WEIGHT: [u64; LEVELS] = [1, 2];

/// Ortalamanın ayı.
const WINDOW: usize = 12;

/// Kura dizisi, kalite kuralınınkinden ayrı.
const SALT: u64 = 0x0E0C_A71D_E3A1_0000;

type Levels<T> = [[T; LEVELS]; N];

/// Dünyada tutulan: son ayların açıkları, ardışık açık ayları, açılan okulların
/// payı ve geçen ayın boş işleri.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Book {
    seen: Vec<Levels<i64>>,
    streak: Levels<u32>,
    shift: Levels<u32>,
    vacancies: Levels<u64>,
}

/// Bir bölgede bir düzeyin ayı.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct LevelReport {
    /// Geçen ayın bu düzeyi isteyen boş işleri ve ay başında bu düzeyde işsizler.
    pub vacancies: u64,
    pub unemployed: u64,
    /// Açığın son 12 ayın ortalaması (12 ay dolmadan yok: 0) ve üst üste artı ay.
    pub gap: i64,
    pub months: u32,
    /// Açılmış okulların payı, bu ay uygulanan (tavan yetmezse küçülür) ve bu ay
    /// açılan adım.
    pub shift_bps: u32,
    pub applied_bps: u32,
    pub opened_bps: u32,
}

/// Ayın eğitim talebi kaydı, bölge sırasıyla; düzeyler lise, yükseköğretim.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct EducationReport {
    pub regions: [[LevelReport; LEVELS]; N],
}

/// Ayın kararı: yeni hesap, kayıt ve bölge başına okul raporu.
#[derive(Debug, Clone)]
pub(crate) struct Plan {
    pub book: Book,
    pub report: EducationReport,
    pub schools: [SchoolReport; N],
}

/// Ay başı: açık, okul kararı ve bedel. `cap`, bu ayın harcama tavanıdır.
pub(crate) fn plan(
    rules: &EducationDemand,
    (book, society): (&Book, &State),
    (needs, cap): (&[Need; N], u64),
    (seed, month): (u64, u32),
) -> Result<Plan, CompanyError> {
    let unemployed: Levels<u64> = Region::ALL.map(|region| {
        let labor = society.labor(region);
        QUALIFICATIONS.map(|q| labor.unemployed[q])
    });
    let gaps: Levels<i64> = std::array::from_fn(|r| {
        std::array::from_fn(|l| signed(book.vacancies[r][l], unemployed[r][l]))
    });
    let seen: Vec<Levels<i64>> = (book.seen.iter().copied())
        .chain([gaps])
        .skip(book.seen.len().saturating_add(1).saturating_sub(WINDOW))
        .collect();
    let average = |r: usize, l: usize| -> i64 {
        if seen.len() < WINDOW {
            return 0;
        }
        seen.iter().map(|g| g[r][l]).sum::<i64>() / i64::try_from(WINDOW).unwrap_or(1)
    };
    let streak: Levels<u32> = std::array::from_fn(|r| {
        std::array::from_fn(|l| match average(r, l) {
            gap if gap > 0 => book.streak[r][l].saturating_add(1),
            _ => 0,
        })
    });
    let wanted = candidates(rules, (&streak, &book.shift), &average, (seed, month));
    let (shift, opened) = open(rules, &book.shift, &wanted, (needs, cap))?;
    let applied = afford(rules, &shift, (needs, cap))?;
    let streak: Levels<u32> = std::array::from_fn(|r| {
        std::array::from_fn(|l| if opened[r][l] > 0 { 0 } else { streak[r][l] })
    });
    let mut report = EducationReport::default();
    let mut schools = [SchoolReport::default(); N];
    for r in 0..N {
        for l in 0..LEVELS {
            report.regions[r][l] = LevelReport {
                vacancies: book.vacancies[r][l],
                unemployed: unemployed[r][l],
                gap: average(r, l),
                months: streak[r][l],
                shift_bps: shift[r][l],
                applied_bps: applied[r][l],
                opened_bps: opened[r][l],
            };
        }
        schools[r] = SchoolReport {
            students: needs[r].students,
            lise_bps: applied[r][0],
            higher_bps: applied[r][1],
            spent: cost(rules, &needs[r], applied[r])?,
            ..SchoolReport::default()
        };
    }
    let book = Book {
        seen,
        streak,
        shift,
        vacancies: book.vacancies,
    };
    Ok(Plan {
        book,
        report,
        schools,
    })
}

/// `a − b`, işaretli.
fn signed(a: u64, b: u64) -> i64 {
    i64::try_from(i128::from(a) - i128::from(b)).unwrap_or(if a > b { i64::MAX } else { i64::MIN })
}

/// Okul açılabilecek (bölge, düzey)lar, önce açığı büyük olan; eşitlikte kura.
fn candidates(
    rules: &EducationDemand,
    (streak, shift): (&Levels<u32>, &Levels<u32>),
    average: &dyn Fn(usize, usize) -> i64,
    (seed, month): (u64, u32),
) -> Vec<(usize, usize)> {
    let mut out: Vec<((i64, u64), (usize, usize))> = Vec::new();
    for r in 0..N {
        for l in 0..LEVELS {
            let room = shift[r][l].saturating_add(rules.step_bps) <= rules.max_bps;
            if streak[r][l] >= rules.need_months && room {
                let draw = lot(seed ^ SALT ^ u64::try_from(l).unwrap_or(0), month, r);
                out.push(((-average(r, l), draw), (r, l)));
            }
        }
    }
    out.sort_unstable();
    out.into_iter().map(|(_, at)| at).collect()
}

/// Adaylara sırayla bir adım; toplam bedel tavanı aşmayana kadar.
fn open(
    rules: &EducationDemand,
    old: &Levels<u32>,
    wanted: &[(usize, usize)],
    (needs, cap): (&[Need; N], u64),
) -> Result<(Levels<u32>, Levels<u32>), CompanyError> {
    let mut shift = *old;
    let mut opened = [[0; LEVELS]; N];
    for (r, l) in wanted.iter().copied() {
        let mut next = shift;
        next[r][l] += rules.step_bps;
        if total(rules, &next, needs)? <= cap {
            shift = next;
            opened[r][l] = rules.step_bps;
        }
    }
    Ok((shift, opened))
}

/// Bu ay uygulanan paylar: bedel tavanı aşarsa hepsi aynı oranda küçülür.
fn afford(
    rules: &EducationDemand,
    shift: &Levels<u32>,
    (needs, cap): (&[Need; N], u64),
) -> Result<Levels<u32>, CompanyError> {
    let all = total(rules, shift, needs)?;
    if all <= cap {
        return Ok(*shift);
    }
    Ok(shift.map(|levels| {
        levels.map(|bps| {
            let scaled = u128::from(bps) * u128::from(cap) / u128::from(all);
            u32::try_from(scaled).unwrap_or(0)
        })
    }))
}

fn total(
    rules: &EducationDemand,
    shift: &Levels<u32>,
    needs: &[Need; N],
) -> Result<u64, CompanyError> {
    (needs.iter().zip(shift)).try_fold(0, |sum, (need, levels)| {
        add(sum, cost(rules, need, *levels)?)
    })
}

/// Bir bölgenin aylık bedeli: öğrenci × maaş × `cost_wage_bps` × ağırlıklı pay.
fn cost(rules: &EducationDemand, need: &Need, levels: [u32; LEVELS]) -> Result<u64, CompanyError> {
    let weighted: u128 = (levels.iter().zip(WEIGHT))
        .map(|(bps, w)| u128::from(*bps) * u128::from(w))
        .sum();
    let wide = u128::from(need.students)
        * u128::from(need.wage)
        * u128::from(rules.cost_wage_bps)
        * weighted
        / (u128::from(BPS) * u128::from(BPS));
    u64::try_from(wide).map_err(|_| CompanyError::Overflow)
}

impl Book {
    /// Ay sonu: bu ayın boş işleri (gelecek ayın açığına).
    pub(crate) fn close(self, society: &StepReport) -> Self {
        Self {
            vacancies: std::array::from_fn(|r| {
                JOBS.map(|job| society.labor[r].vacancies[job as usize])
            }),
            ..self
        }
    }
}

/// Ayın toplum girdisi: yeni yetişkinlerin eğitim payları uygulanan kaymayla
/// (temel eğitimden; temel pay sıfırın altına inmez).
pub(crate) fn educate(input: MonthInput, schools: &[SchoolReport; N]) -> MonthInput {
    let mut out = input;
    for (region, school) in out.regions.iter_mut().zip(schools) {
        let [basic, lise, higher] = region.economy.entrant_education_bps;
        let to_lise = school.lise_bps.min(basic);
        let to_higher = school.higher_bps.min(basic - to_lise);
        region.economy.entrant_education_bps = [
            basic - to_lise - to_higher,
            lise + to_lise,
            higher + to_higher,
        ];
    }
    out
}

#[cfg(test)]
mod tests;
