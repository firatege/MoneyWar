//! Firmalar: tesislerin sahibi ve yatırım kasası.
//!
//! Kasa, tesislerin kâr payının bir kısmıyla ve başlangıç parasıyla dolar;
//! tesislerin büyümesine, yeni bölgeye girişe ve tesis satın almaya harcanır.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    Company, CompanyError, FoodRules, Grant, Plant, PlantReport,
    company::Local,
    finance,
    math::{BPS, add, mul, share},
    rules::FirmRules,
    world::try_regions,
};

/// Bir firmanın yatırım kasası.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Firm {
    /// Yatırım kasası (kuruş).
    pub fund: u64,
}

/// Bölge başına, tesis sırasıyla sahibi olan firma; `None`, bağımsız sahip.
pub(crate) type Owners = [Vec<Option<usize>>; Region::COUNT];

/// Firmanın bir ayı.
/// `opening + kept + returned + sold + recovered = invested + entered + bought + excess + closing`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FirmReport {
    /// Ay başındaki kasa.
    pub opening: u64,
    /// Ay sonunda sahip olduğu tesisler.
    pub plants: u32,
    /// Tesislerinin kâr payı.
    pub payouts: u64,
    /// Kâr payından kasada kalan.
    pub kept: u64,
    /// Tesislerinin bu ayki bütün giderleri: maaş, girdi ve ham madde.
    pub costs: u64,
    /// Yapım başlamadığı için geçen aydan geri dönen paylar.
    pub returned: u64,
    /// Tesislerine aktarılan yapım payları ve onaylanan proje sayısı.
    pub invested: u64,
    pub projects: u32,
    /// Yeni bölgeye girişe ayrılan: iş yerleri, ilk mal ve yeni tesisin kasası.
    pub entered: u64,
    /// Satın aldığı tesislere ödenen: eski sahiplerine gider.
    pub bought: u64,
    /// Kapanan tesisinin iş yerlerini devralan firmadan gelen.
    pub sold: u64,
    /// Kapanan tesislerinin kalan kasası.
    pub recovered: u64,
    /// Sınırı aşan kasadan sahibine giden.
    pub excess: u64,
    /// Sahibine giden bütün para: kâr payının kalmayan kısmı ve `excess`.
    pub to_owner: u64,
    /// Ay sonundaki kasa.
    pub closing: u64,
}

/// Firma hesabının bir tesisten gördüğü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlantPay {
    pub payout: u64,
    /// Maaş, dış girdi ve ham madde alımı.
    pub costs: u64,
    /// Bu ay bağımsız sahip dış parayla devraldı.
    pub taken_over: bool,
    /// Ay sonunda büyümek istiyorsa iş yerleri ve bedeli.
    pub request: Option<Grant>,
    /// Kullanılmayıp geçen ayın sahibine dönen pay.
    pub returned: u64,
}

pub(crate) type Pays = [Vec<PlantPay>; Region::COUNT];

/// Bölge başına, tesis sırasıyla yapım isteği ya da onaylanan yapım payı.
pub(crate) type Grants = [Vec<Option<Grant>>; Region::COUNT];

/// Tesis kayıtlarından firma hesabının gördükleri.
pub(crate) fn pays(
    plants: &[Vec<PlantReport>; Region::COUNT],
    requests: &Grants,
) -> Result<Pays, CompanyError> {
    if plants.iter().zip(requests).any(|(p, r)| p.len() != r.len()) {
        return Err(CompanyError::Inconsistent("istek ve tesis sayısı farklı"));
    }
    let pay = |(plant, request): (&PlantReport, &Option<Grant>)| -> Result<PlantPay, CompanyError> {
        let company = &plant.company;
        Ok(PlantPay {
            payout: company.payout,
            costs: add(add(company.wages, company.inputs)?, company.purchases)?,
            taken_over: company.injection > 0,
            request: *request,
            returned: company.returned,
        })
    };
    try_regions(|region| {
        let i = region.index();
        (plants[i].iter().zip(&requests[i])).map(pay).collect()
    })
}

/// Her tesisi bölgenin aynı sıradaki değeriyle yeniler; sayılar uyuşmazsa ya da
/// yenileme hata verirse durur.
fn renew<T>(
    locals: [Local; Region::COUNT],
    values: &[Vec<T>; Region::COUNT],
    renew: impl Fn(Plant, &T) -> Result<Plant, CompanyError>,
) -> Result<[Local; Region::COUNT], CompanyError> {
    if (locals.iter().zip(values)).any(|(l, v)| l.plants.len() != v.len()) {
        return Err(CompanyError::Inconsistent("tesis ve değer sayısı farklı"));
    }
    let renewed = (locals.into_iter().zip(values))
        .map(|(local, values)| {
            let plants = (local.plants.into_iter().zip(values))
                .map(|(plant, value)| renew(plant, value))
                .collect::<Result<_, _>>()?;
            Ok(Local { plants, ..local })
        })
        .collect::<Result<Vec<Local>, CompanyError>>()?;
    renewed
        .try_into()
        .map_err(|_| CompanyError::Inconsistent("bölge sayısı"))
}

/// Tesisin, sahibi `owner` olunca hâli: firmanınsa büyümenin parasını firmadan
/// bekler ve dış girdisi tesisin kendi bedeli × firmanın verimidir; bağımsız
/// sahipteyse kendi bedeliyle çalışır. Sahiplik her devirde buradan değişir.
pub(crate) fn owned_by(
    plant: &Plant,
    owner: Option<usize>,
    rules: Option<&FirmRules>,
) -> Result<Plant, CompanyError> {
    let efficiency = match (owner, rules) {
        (Some(firm), Some(rules)) => (rules.input_bps.get(firm).copied())
            .ok_or(CompanyError::Inconsistent("verimi olmayan firma"))?,
        (Some(_), None) => return Err(CompanyError::Inconsistent("firma kuralı yok")),
        (None, _) => BPS,
    };
    let input_bps = u32::try_from(share(u64::from(plant.base_input_bps), efficiency)?)
        .map_err(|_| CompanyError::Overflow)?;
    Ok(Plant {
        company: Company {
            by_firm: owner.is_some(),
            ..plant.company.clone()
        },
        input_bps,
        ..plant.clone()
    })
}

/// İlk tesisler sahiplerine göre işaretlenir.
pub(crate) fn mark_owned(
    locals: [Local; Region::COUNT],
    owners: &Owners,
    rules: Option<&FirmRules>,
) -> Result<[Local; Region::COUNT], CompanyError> {
    renew(locals, owners, |plant, owner| {
        owned_by(&plant, *owner, rules)
    })
}

/// Firmanın tesislerinin ay sonundaki büyüme istekleri; bedel o ayın iş yeri değeridir.
pub(crate) fn requests(
    local: &Local,
    reports: &[PlantReport],
    month: u32,
    rules: &FoodRules,
) -> Result<Vec<Option<Grant>>, CompanyError> {
    (local.plants.iter().zip(reports))
        .map(|(plant, report)| {
            if !plant.company.by_firm {
                return Ok(None);
            }
            let wanted = finance::wanted_places(&plant.company, month, rules)?;
            wanted
                .map(|places| {
                    let money = mul(places, report.company.place_value)?;
                    Ok(Grant { places, money })
                })
                .transpose()
        })
        .collect()
}

/// Bağımsız sahibin tesisi firmadan para beklemez; firmanınki bekler.
pub(crate) fn check_owned(
    locals: &[Local; Region::COUNT],
    owners: &Owners,
) -> Result<(), CompanyError> {
    let is_same = (locals.iter().zip(owners)).all(|(local, owners)| {
        local.plants.len() == owners.len()
            && (local.plants.iter().zip(owners)).all(|(p, o)| p.company.by_firm == o.is_some())
    });
    if is_same {
        Ok(())
    } else {
        Err(CompanyError::Inconsistent(
            "tesisin firması ile parası uyuşmuyor",
        ))
    }
}

/// Onaylanan yapım payları tesislere geçer.
pub(crate) fn give(
    locals: [Local; Region::COUNT],
    grants: &Grants,
) -> Result<[Local; Region::COUNT], CompanyError> {
    renew(locals, grants, |plant, grant| {
        Ok(Plant {
            company: Company {
                grant: *grant,
                ..plant.company
            },
            ..plant
        })
    })
}

/// İlk sahipler. Eski başlangıçta firma `i`, `k`. tesislerden `(i + k × kayma) mod 7`.
/// bölgedekinin sahibidir; kayma yoksa bütün tesisler bağımsızdır.
pub(crate) fn first_owners(rules: Option<&FirmRules>, plants: usize) -> Owners {
    const N: usize = Region::COUNT;
    let shift = rules.and_then(|r| r.shift);
    std::array::from_fn(|region| {
        (0..plants)
            .map(|k| {
                // Kayma 1–6 ve 7 asal olduğundan bir firmanın tesisleri ayrı bölgelerdedir.
                shift.map(|shift| (region + N - (k * shift as usize) % N) % N)
            })
            .collect()
    })
}

/// Bu ay bağımsız sahibin devraldığı tesisler firmanın olmaktan çıkar.
pub(crate) fn after_takeovers(owners: &Owners, plants: &Pays) -> Result<Owners, CompanyError> {
    if owners.iter().zip(plants).any(|(o, p)| o.len() != p.len()) {
        return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
    }
    Ok(std::array::from_fn(|region| {
        (owners[region].iter().zip(&plants[region]))
            .map(|(owner, plant)| owner.filter(|_| !plant.taken_over))
            .collect()
    }))
}

/// Firmanın tesislerinden gelen: tesis sayısı, kâr payı, kalan ve gider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Income {
    plants: u32,
    payouts: u64,
    kept: u64,
    costs: u64,
    asked: u64,
    projects: u32,
}

fn incomes(
    count: usize,
    owners: &Owners,
    plants: &Pays,
    keep_bps: u32,
) -> Result<Vec<Income>, CompanyError> {
    let owned = || {
        (owners.iter().zip(plants))
            .flat_map(|(owners, pays)| owners.iter().zip(pays))
            .filter_map(|(owner, pay)| owner.map(|firm| (firm, pay)))
    };
    if owners.iter().zip(plants).any(|(o, p)| o.len() != p.len()) {
        return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
    }
    if owned().any(|(firm, _)| firm >= count) {
        return Err(CompanyError::Inconsistent(
            "tesisin sahibi olmayan bir firma",
        ));
    }
    (0..count)
        .map(|firm| {
            (owned().filter(|(owner, _)| *owner == firm)).try_fold(
                Income::default(),
                |sum, (_, pay)| {
                    Ok(Income {
                        plants: sum.plants + 1,
                        payouts: add(sum.payouts, pay.payout)?,
                        kept: add(sum.kept, share(pay.payout, keep_bps)?)?,
                        costs: add(sum.costs, pay.costs)?,
                        asked: add(sum.asked, pay.request.map_or(0, |g| g.money))?,
                        projects: (sum.projects.checked_add(u32::from(pay.request.is_some())))
                            .ok_or(CompanyError::Overflow)?,
                    })
                },
            )
        })
        .collect()
}

/// Kullanılmayan paylar, geçen ay tesisin sahibi olan firmaya döner.
fn returns(count: usize, before: &Owners, plants: &Pays) -> Result<Vec<u64>, CompanyError> {
    let all = || (before.iter().zip(plants)).flat_map(|(owners, pays)| owners.iter().zip(pays));
    if before.iter().zip(plants).any(|(o, p)| o.len() != p.len()) {
        return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
    }
    if all().any(|(owner, pay)| pay.returned > 0 && owner.is_none_or(|f| f >= count)) {
        return Err(CompanyError::Inconsistent("firmasız tesisten dönen pay"));
    }
    (0..count)
        .map(|firm| {
            (all().filter(|(owner, _)| **owner == Some(firm)))
                .try_fold(0, |sum, (_, pay)| add(sum, pay.returned))
        })
        .collect()
}

/// Ayın kâr paylarını firmalara ve sahiplerine dağıtır; kasa yetiyorsa
/// firmanın bütün yapım isteklerini onaylar, yetmiyorsa hepsi bekler.
pub(crate) fn settle(
    firms: &[Firm],
    (before, owners): (&Owners, &Owners),
    plants: &Pays,
    rules: &FirmRules,
) -> Result<(Vec<Firm>, Vec<FirmReport>, Grants), CompanyError> {
    let incomes = incomes(firms.len(), owners, plants, rules.keep_bps)?;
    let returns = returns(firms.len(), before, plants)?;
    let reports = (firms.iter().zip(&incomes).zip(&returns))
        .map(|((firm, income), returned)| {
            let kept = add(add(firm.fund, income.kept)?, *returned)?;
            let is_approved = income.asked > 0 && income.asked <= kept;
            let (invested, projects) = if is_approved {
                (income.asked, income.projects)
            } else {
                (0, 0)
            };
            let fund = kept - invested;
            // Tesissiz firmanın başlangıç parası sahibine akmasın.
            let cap = mul(income.costs, u64::from(rules.cap_months))?.max(rules.start_fund);
            let excess = fund.saturating_sub(cap) / u64::from(rules.cap_payout_months);
            Ok(FirmReport {
                opening: firm.fund,
                plants: income.plants,
                payouts: income.payouts,
                kept: income.kept,
                costs: income.costs,
                returned: *returned,
                invested,
                projects,
                entered: 0,
                bought: 0,
                sold: 0,
                recovered: 0,
                excess,
                to_owner: add(income.payouts - income.kept, excess)?,
                closing: fund - excess,
            })
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let next = reports.iter().map(|r| Firm { fund: r.closing }).collect();
    let grants = std::array::from_fn(|region| {
        (owners[region].iter().zip(&plants[region]))
            .map(|(owner, pay)| {
                let is_approved = owner.is_some_and(|f| reports[f].projects > 0);
                pay.request.filter(|_| is_approved)
            })
            .collect()
    });
    Ok((next, reports, grants))
}

/// Bir firmanın raporu, `settle` kullanılmadan tesis kayıtlarından.
fn rebuilt(firm: &Firm, mine: &[&PlantPay], returned: u128, rules: &FirmRules) -> [u128; 11] {
    let total = |of: fn(&PlantPay) -> u64| mine.iter().map(|p| u128::from(of(p))).sum::<u128>();
    let kept: u128 = (mine.iter())
        .map(|p| u128::from(p.payout) * u128::from(rules.keep_bps) / u128::from(BPS))
        .sum();
    let opening = u128::from(firm.fund);
    let asked = total(|p| p.request.map_or(0, |g| g.money));
    let is_approved = asked > 0 && asked <= opening + kept + returned;
    let count = |n: usize| u128::try_from(n).unwrap_or(u128::MAX);
    let (invested, projects) = if is_approved {
        (
            asked,
            count(mine.iter().filter(|p| p.request.is_some()).count()),
        )
    } else {
        (0, 0)
    };
    let fund = opening + kept + returned - invested;
    let cap = (total(|p| p.costs) * u128::from(rules.cap_months)).max(rules.start_fund.into());
    let excess = fund.saturating_sub(cap) / u128::from(rules.cap_payout_months);
    let payouts = total(|p| p.payout);
    [
        opening,
        count(mine.len()),
        payouts,
        kept,
        total(|p| p.costs),
        returned,
        invested,
        projects,
        excess,
        payouts - kept + excess,
        fund - excess,
    ]
}

fn seen(r: &FirmReport) -> [u128; 11] {
    [
        u128::from(r.opening),
        u128::from(r.plants),
        u128::from(r.payouts),
        u128::from(r.kept),
        u128::from(r.costs),
        u128::from(r.returned),
        u128::from(r.invested),
        u128::from(r.projects),
        u128::from(r.excess),
        u128::from(r.to_owner),
        u128::from(r.closing),
    ]
}

/// Firma hesabı. Sahiplik ve her sayı, `settle`'ın yardımcıları kullanılmadan
/// geçen ayın sahiplerinden ve tesis kayıtlarından yeniden hesaplanır.
pub(crate) fn check(
    firms: &[Firm],
    (before, owners): (&Owners, &Owners),
    (plants, given): (&Pays, &Grants),
    reports: &[FirmReport],
    rules: Option<&FirmRules>,
    month: u32,
) -> Result<(), CompanyError> {
    let broken = |book| CompanyError::BooksBroken {
        region: "firmalar",
        month,
        book,
    };
    let lengths = (before.iter().zip(owners).zip(plants).zip(given))
        .all(|(((a, b), c), d)| a.len() == c.len() && b.len() == c.len() && d.len() == c.len());
    if !lengths || reports.len() != firms.len() {
        return Err(broken("firma ve tesis sayısı"));
    }
    let plants_of =
        |region: usize| (before[region].iter().zip(&owners[region])).zip(&plants[region]);
    let owners_ok = (0..Region::COUNT)
        .flat_map(plants_of)
        .all(|((old, new), pay)| *new == if pay.taken_over { None } else { *old });
    if !owners_ok {
        return Err(broken("tesislerin sahibi"));
    }
    let Some(rules) = rules else {
        return if firms.is_empty() {
            Ok(())
        } else {
            Err(broken("firma kuralı"))
        };
    };
    let stray = (0..Region::COUNT)
        .flat_map(plants_of)
        .any(|((old, _), pay)| pay.returned > 0 && old.is_none());
    if stray {
        return Err(broken("firmasız tesisten dönen pay"));
    }
    for (id, (firm, r)) in firms.iter().zip(reports).enumerate() {
        let of = |by_new: bool| -> Vec<&PlantPay> {
            (0..Region::COUNT)
                .flat_map(plants_of)
                .filter(|((old, new), _)| if by_new { **new } else { **old } == Some(id))
                .map(|(_, pay)| pay)
                .collect()
        };
        let returned = (of(false).iter()).map(|p| u128::from(p.returned)).sum();
        if seen(r) != rebuilt(firm, &of(true), returned, rules) {
            return Err(broken("firma kasası"));
        }
    }
    let grants_ok = (0..Region::COUNT).all(|region| {
        (plants_of(region).zip(&given[region])).all(|(((_, owner), pay), grant)| {
            let is_approved = owner.is_some_and(|f| reports[f].projects > 0);
            *grant == pay.request.filter(|_| is_approved)
        })
    });
    if grants_ok {
        Ok(())
    } else {
        Err(broken("yapım payları"))
    }
}

#[cfg(test)]
mod tests;
