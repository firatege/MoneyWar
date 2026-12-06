//! Firmalar: tesis seviyelerinin sahibi ve yatırım kasası.
//!
//! Kasa, seviyelerine düşen kâr payının bir kısmıyla ve başlangıç parasıyla
//! dolar; seviye satın almaya ve seviye kurdurmaya harcanır. Kurallar koddan önce
//! `docs/company-rivals-plan.md` dosyasına ("Seviyeli tek tesis") yazıldı.
//!
//! Bölgenin her tesisi aynı yoldan geçer: defteri, kâr payı, gideri, yapım
//! parası ve kurtarılması türüne bakmaz.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    Company, CompanyError, CompanyReport, FacilityReport, FirmFailure, Grant, Kind,
    MaterialsReport, Plant,
    company::Local,
    holdings::Holdings,
    kinds::{FacilityType, Types},
    math::{BPS, add, mul, share},
    rules::FirmRules,
    world::try_regions,
};

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde imzası")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// Bir firmanın yatırım kasası.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Firm {
    /// Yatırım kasası (kuruş).
    pub fund: u64,
}

/// Bölge başına, tesis sırasıyla (tür numarasıyla artan) sahiplik defteri.
pub(crate) type Owners = [Vec<Holdings>; Region::COUNT];

/// Bölge başına, tesis sırasıyla (`Owners` gibi) tesislerin türü.
pub(crate) type Kinds = [Vec<Kind>; Region::COUNT];

/// Bölgelerin tesislerinin türleri, tesis sırasıyla.
pub(crate) fn kinds(locals: &[Local; Region::COUNT]) -> Kinds {
    locals
        .each_ref()
        .map(|local| local.facilities().map(|p| p.kind).collect())
}

/// Bölge başına, tesis sırasıyla (`Owners` gibi) tesislerin ay kaydı.
pub(crate) type Reports = [Vec<CompanyReport>; Region::COUNT];

/// Tesislerin ayın kaydındaki şirket kayıtları, tesis sırasıyla (testler için).
#[cfg(test)]
pub(crate) fn facility_reports(facilities: &[Vec<FacilityReport>; Region::COUNT]) -> Reports {
    facilities
        .each_ref()
        .map(|list| list.iter().map(|f| f.company.clone()).collect())
}

/// Ayın tesis kayıtları: şirket kaydı, girdi başına kayıt ve tür, tesis
/// sırasıyla. `kinds`, tesislerin türleridir (aynı sırayla).
pub(crate) fn join_reports(
    reports: Reports,
    materials: [Vec<Vec<MaterialsReport>>; Region::COUNT],
    kinds: &Kinds,
) -> Result<[Vec<FacilityReport>; Region::COUNT], CompanyError> {
    let mut regions = reports.into_iter().zip(materials).zip(kinds);
    try_regions(|_| {
        let ((reports, materials), kinds) =
            (regions.next()).ok_or(CompanyError::Inconsistent("bölge sayısı"))?;
        if reports.len() != kinds.len() || materials.len() != kinds.len() {
            return Err(CompanyError::Inconsistent("tesis kaydı sayısı farklı"));
        }
        let each = reports.into_iter().zip(materials).zip(kinds);
        Ok(each
            .map(|((company, materials), kind)| FacilityReport {
                kind: *kind,
                company,
                materials,
            })
            .collect())
    })
}

/// Firmanın bir ayı.
/// `opening + kept + returned + founded + borrowed = called + loss + lots_bought + invested +
/// bought + excess + liquidated + principal + interest + seized + closing` (`failure` ve
/// `credit` içindekiler dahil).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FirmReport {
    /// Ay başındaki kasa.
    pub opening: u64,
    /// Bütün tesislerinde tuttuğu seviyeler (kâr payının bölündüğü defterle)
    /// ve bunların tür başına dağılımı (tür numarasıyla; uzunluk, oyundaki en
    /// büyük tür numarası + 1).
    pub levels: u32,
    pub type_levels: Vec<u32>,
    /// Tesislerinin kâr payından seviyesine düşen: `⌊P × k / L⌋`.
    pub payouts: u64,
    /// Kâr payından kasada kalan.
    pub kept: u64,
    /// Tesislerinin bu ayki bütün giderlerinden (maaş, girdi ve ham madde)
    /// seviyesine düşen; kasa sınırı buna göredir.
    pub costs: u64,
    /// Ödediği yapım parasından kullanılmayıp geri dönen.
    pub returned: u64,
    /// Bu ay kurdurduğu büyüme adımlarına ödenen ve adım sayısı.
    pub invested: u64,
    pub projects: u32,
    /// Bu ay satın aldığı seviyelere ödenen: bağımsız sahiplere gider.
    pub bought: u64,
    /// Sınırı aşan kasadan sahibine giden.
    pub excess: u64,
    /// Sermaye çağrılarında tesislere ödediği (`capital`; yalnız pazar fiyatı
    /// kuralında).
    #[serde(skip_serializing_if = "is_zero")]
    pub called: u64,
    /// Sahibine giden bütün para: kâr payının kalmayan kısmı ve `excess` (iflas
    /// kuralında tasfiye ve açık artırma kalanı da, `failure`).
    pub to_owner: u64,
    /// Ay sonundaki kasa.
    pub closing: u64,
    /// Zarar payı, iflas ve kuruluş (`failure`); kural yokken boş, yazılmaz.
    #[serde(skip_serializing_if = "FirmFailure::is_empty")]
    pub failure: FirmFailure,
    /// Devlet kredisi (`credit`); kural yokken boş, yazılmaz.
    #[serde(skip_serializing_if = "crate::FirmCredit::is_empty")]
    pub credit: crate::FirmCredit,
}

/// Firma hesabının bir tesisten gördüğü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlantPay {
    /// Yalnız seviyelerin türe göre sayılması için.
    pub kind: Kind,
    pub payout: u64,
    /// Maaş, dış girdi ve ham madde alımı.
    pub costs: u64,
    /// Kullanılmayan yapım parası ve onu ödeyen firma.
    pub returned: u64,
    pub returned_to: Option<usize>,
    /// Tesis bu ay kapandı: bütün kasası ödendi, kalanı tutamaz.
    pub closes: bool,
}

pub(crate) type Pays = [Vec<PlantPay>; Region::COUNT];

/// Bölge başına, tesis sırasıyla bu ay ödenen yapım parası.
pub(crate) type Grants = [Vec<Option<Grant>>; Region::COUNT];

/// Tesis kayıtlarından firma hesabının gördükleri; `kinds`, aynı sırayla
/// tesislerin türleridir.
pub(crate) fn pays(reports: &Reports, kinds: &Kinds) -> Result<Pays, CompanyError> {
    try_regions(|region| {
        let (reports, kinds) = (&reports[region.index()], &kinds[region.index()]);
        if reports.len() != kinds.len() {
            return Err(CompanyError::Inconsistent("tesis türü yok"));
        }
        (reports.iter().zip(kinds))
            .map(|(company, kind)| {
                Ok(PlantPay {
                    kind: *kind,
                    payout: company.payout,
                    costs: company
                        .wages
                        .saturating_add(company.inputs)
                        .saturating_add(company.purchases),
                    returned: company.returned,
                    returned_to: company.grant_firm,
                    closes: company.closed_places > 0 && company.closing_cash == 0,
                })
            })
            .collect()
    })
}

/// Her tesisi (gıda tesisleri, sonra ham madde tesisi) bölgenin aynı sıradaki
/// değeriyle yeniler; sayılar uyuşmazsa ya da yenileme hata verirse durur.
fn renew<T>(
    locals: [Local; Region::COUNT],
    values: &[Vec<T>; Region::COUNT],
    renew: impl Fn(Plant, &T) -> Result<Plant, CompanyError>,
) -> Result<[Local; Region::COUNT], CompanyError> {
    if (locals.iter().zip(values)).any(|(l, v)| l.facilities().count() != v.len()) {
        return Err(CompanyError::Inconsistent("tesis ve değer sayısı farklı"));
    }
    let renewed = (locals.into_iter().zip(values))
        .map(|(local, values)| {
            let facilities = (local.facilities().cloned().zip(values))
                .map(|(plant, value)| renew(plant, value))
                .collect::<Result<_, _>>()?;
            local.with_facilities(facilities)
        })
        .collect::<Result<Vec<Local>, CompanyError>>()?;
    renewed
        .try_into()
        .map_err(|_| CompanyError::Inconsistent("bölge sayısı"))
}

/// Firma verimleri (firma kuralı yoksa boş).
fn efficiency(rules: Option<&FirmRules>) -> &[u32] {
    rules.map_or(&[][..], |rules| rules.input_bps.as_slice())
}

/// Her tesisin ödediği dış girdi bedeli defterinden yeniden kurulur: kendi
/// bedeli × seviye ağırlıklı firma verimi. Sahiplik her değiştiğinde buradan geçer.
pub(crate) fn refresh(
    locals: [Local; Region::COUNT],
    owners: &Owners,
    rules: Option<&FirmRules>,
) -> Result<[Local; Region::COUNT], CompanyError> {
    let efficiency = efficiency(rules);
    renew(locals, owners, |plant, holdings| {
        Ok(Plant {
            input_bps: holdings.blended_bps(plant.base_input_bps, efficiency)?,
            ..plant
        })
    })
}

/// Her tesiste (gıda ve ham madde) defterin toplamı tesisin seviye sayısıdır
/// (kapasite = seviye × seviye boyu) ve ödenen dış girdi bedeli, defterden
/// bağımsız olarak hesaplanan karışık bedeldir. Girdisi olmayan türün (ham
/// tesisinin) girdi stoğu yoktur.
pub(crate) fn check_owned(
    locals: &[Local; Region::COUNT],
    owners: &Owners,
    rules: Option<&FirmRules>,
    types: &Types,
) -> Result<(), CompanyError> {
    let efficiency = efficiency(rules);
    let is_levelled = |company: &Company, holdings: &Holdings| {
        let levels = u64::from(holdings.total());
        company.level_places > 0
            && company.capacity.checked_div(company.level_places) == Some(levels)
            && company.capacity.checked_rem(company.level_places) == Some(0)
    };
    let blended = |plant: &Plant, holdings: &Holdings| -> Option<u128> {
        if holdings.total() == 0 {
            return Some(u128::from(plant.base_input_bps));
        }
        let full = u128::from(BPS);
        let mut weight = u128::from(holdings.base_levels()) * full;
        for (firm, k) in holdings.holders() {
            weight += u128::from(k) * u128::from(*efficiency.get(firm)?);
        }
        let all = u128::from(holdings.total()) * full;
        Some((u128::from(plant.base_input_bps) * weight).div_ceil(all))
    };
    let is_same = (locals.iter().zip(owners)).all(|(local, owners)| {
        let no_input = |p: &Plant| types.get(p.kind).is_ok_and(FacilityType::is_raw);
        local.facilities().count() == owners.len()
            && (local.facilities().filter(|p| no_input(p))).all(|p| p.materials.is_empty())
            && (local.facilities().zip(owners)).all(|(p, o)| {
                o.is_valid()
                    && is_levelled(&p.company, o)
                    && blended(p, o) == Some(u128::from(p.input_bps))
            })
    });
    if is_same {
        Ok(())
    } else {
        Err(CompanyError::Inconsistent(
            "tesisin defteri ile kapasitesi ya da verimi uyuşmuyor",
        ))
    }
}

/// Bu ay ödenen yapım paraları tesislere geçer; gelecek ay yapım başlar.
pub(crate) fn give(
    locals: [Local; Region::COUNT],
    grants: &Grants,
) -> Result<[Local; Region::COUNT], CompanyError> {
    renew(locals, grants, |plant, grant| {
        if grant.is_some() && plant.company.grant.is_some() {
            return Err(CompanyError::Inconsistent("tesiste iki yapım parası"));
        }
        Ok(Plant {
            company: Company {
                grant: grant.or(plant.company.grant),
                ..plant.company
            },
            ..plant
        })
    })
}

/// İlk defterler: iki tesisin de bütün seviyeleri bağımsızdır; firmaların yalnız
/// parası vardır.
pub(crate) fn first_owners(locals: &[Local; Region::COUNT]) -> Result<Owners, CompanyError> {
    try_regions(|region| {
        (locals[region.index()].facilities())
            .map(|plant| match levels_of(&plant.company)? {
                // Bölgede olmayan tür: kapalı tesis, seviyesiz defter.
                0 => Ok(Holdings::closed()),
                levels => Holdings::independent(levels),
            })
            .collect()
    })
}

/// Tesisin seviye sayısı, defterin birimiyle.
fn levels_of(company: &Company) -> Result<u32, CompanyError> {
    u32::try_from(company.levels()?).map_err(|_| CompanyError::Overflow)
}

/// İş yeri sayısının seviye karşılığı.
fn levels_in(places: u64, company: &Company) -> Result<u32, CompanyError> {
    match places.checked_rem(company.level_places) {
        Some(0) => u32::try_from(places / company.level_places).map_err(|_| CompanyError::Overflow),
        _ => Err(CompanyError::Inconsistent("tam seviye olmayan iş yeri")),
    }
}

/// Ay içindeki büyüme ve küçülme deftere işlenir: biten yapımın seviyeleri parasını
/// ödeyenindir (yoksa bağımsız), sonra kaldırılan seviyeler kaldırma sırasıyla
/// düşer. Tesis kaldırmayı zaten bu sıranın izin verdiği kadar yapmıştır.
pub(crate) fn resized(
    owners: &Owners,
    (reports, locals): (&Reports, &[Local; Region::COUNT]),
) -> Result<Owners, CompanyError> {
    try_regions(|region| {
        let i = region.index();
        let (ledgers, reports, now) = (&owners[i], &reports[i], &locals[i]);
        if ledgers.len() != reports.len() || ledgers.len() != now.facilities().count() {
            return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
        }
        (ledgers.iter().zip(reports).zip(now.facilities()))
            .map(|((holdings, c), plant)| {
                let opened = levels_in(c.opened_places, &plant.company)?;
                let closed = levels_in(c.closed_places, &plant.company)?;
                let grown = if c.opened_public {
                    holdings.grown_public(opened)?
                } else {
                    holdings.grown(c.opened_for, opened)?
                };
                let (next, removed) = grown.shrunk(closed)?;
                if removed != closed || u64::from(next.total()) != plant.company.levels()? {
                    return Err(CompanyError::Inconsistent("kaldırma sırası tutmadı"));
                }
                Ok(next)
            })
            .collect()
    })
}

/// Kâr paylarının bölündüğü defterler: ay sonu defteri (`after`, `resized`);
/// yalnız bu ay kapanan (son seviyesi de kaldırılan) tesiste ay başı defteri
/// (`start`): son kâr payı, yani bütün kasası, son seviyelerin sahiplerine gider.
///
/// # Errors
///
/// Sayılar uyuşmazsa ya da tesis aynı ay hem yapım bitirip hem kapanırsa.
pub(crate) fn paying_ledgers(
    start: &Owners,
    after: &Owners,
    reports: &Reports,
) -> Result<Owners, CompanyError> {
    try_regions(|region| {
        let i = region.index();
        let (start, after, reports) = (&start[i], &after[i], &reports[i]);
        if start.len() != after.len() || after.len() != reports.len() {
            return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
        }
        (start.iter().zip(after).zip(reports))
            .map(|((was, now), r)| match (now.total(), r.closed_places) {
                (0, 1..) if r.opened_places > 0 => Err(CompanyError::Inconsistent(
                    "tesis aynı ay hem büyüdü hem kapandı",
                )),
                (0, 1..) => Ok(was.clone()),
                _ => Ok(now.clone()),
            })
            .collect()
    })
}

/// Defterin ay içindeki değişimi, `resized` kullanılmadan: biten seviyeler
/// ödeyene eklenir; kaldırmada önce bağımsızlar gider, sonra firmalar en çok
/// seviyeden aşağı `t` düzeyine iner (`t`, `Σ max(0, k_f − t)` kalan kaldırmayı
/// aşmayan en küçük düzeydir); son seviye de gidince defter seviyesizdir.
pub(crate) fn check_ledgers(
    (old, new): (&Owners, &Owners),
    (reports, locals): (&Reports, &[Local; Region::COUNT]),
    month: u32,
) -> Result<(), CompanyError> {
    let each = (0..Region::COUNT).flat_map(|r| {
        (old[r].iter().zip(&new[r]))
            .zip(&reports[r])
            .zip(locals[r].facilities())
    });
    let counts = (0..Region::COUNT).all(|r| {
        old[r].len() == new[r].len()
            && new[r].len() == reports[r].len()
            && reports[r].len() == locals[r].facilities().count()
    });
    let fits = { each }
        .all(|(((was, now), report), plant)| expected(was, report, plant).as_ref() == Some(now));
    if counts && fits {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "seviye defteri",
        })
    }
}

/// Defterde devletin yerini tutan sahip numarası (yalnız `expected` içinde;
/// hiçbir firma bu numarayı alamaz).
const PUBLIC: usize = usize::MAX;

/// Bir defterin ay sonu hâli, `Holdings`'in büyüme ve kaldırma kodu kullanılmadan.
/// Devlet (kamu seviyeleri), kaldırma sırasına bir sahip olarak girer.
fn expected(was: &Holdings, c: &CompanyReport, plant: &Plant) -> Option<Holdings> {
    let lp = plant.company.level_places;
    let whole = |places: u64| {
        (places.checked_rem(lp) == Some(0)).then(|| u32::try_from(places / lp).ok())?
    };
    let (opened, closed) = (whole(c.opened_places)?, whole(c.closed_places)?);
    let payer = if c.opened_public {
        Some(PUBLIC)
    } else {
        c.opened_for
    };
    let added = |owner: Option<usize>| if owner == payer { opened } else { 0 };
    let firms: Vec<(usize, u32)> = {
        let public = [(PUBLIC, was.public_levels() + added(Some(PUBLIC)))];
        let held = was.holders().map(|(f, k)| (f, k + added(Some(f))));
        let new = c.opened_for.filter(|f| !was.holds(*f)).map(|f| (f, opened));
        held.chain(new)
            .chain(public)
            .filter(|(_, k)| *k > 0)
            .collect()
    };
    let independent = was.independent_levels() + added(None);
    let from_independent = independent.min(closed);
    let rest = closed - from_independent;
    let above = |t: u32| -> u32 { firms.iter().map(|(_, k)| k.saturating_sub(t)).sum() };
    let most = firms.iter().map(|(_, k)| *k).max().unwrap_or(0);
    let floor = (0..=most).find(|t| above(*t) <= rest)?;
    if above(floor) != rest {
        return None;
    }
    let total =
        independent - from_independent + firms.iter().map(|(_, k)| (*k).min(floor)).sum::<u32>();
    let start = match total {
        0 => Holdings::closed(),
        _ => Holdings::independent(total).ok()?,
    };
    (firms.iter())
        .filter(|(_, k)| (*k).min(floor) > 0)
        .try_fold(start, |held, (firm, k)| match *firm {
            PUBLIC => held.nationalized((*k).min(floor)),
            firm => held.transfer(firm, (*k).min(floor)).ok(),
        })
}

/// Bölge başına, tesis sırasıyla, bütün seviyeleri firmalardayken dağıtılamayan
/// kâr payı kalanı; tesisin kasasında kalır.
pub(crate) type Unpaid = [Vec<u64>; Region::COUNT];

/// Firmanın tesislerinden gelen: seviye (tür başına da), kâr payı, kalan ve gider.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Income {
    levels: u32,
    type_levels: Vec<u32>,
    payouts: u64,
    kept: u64,
    costs: u64,
}

/// Bütün tesislerin defteri ve kaydı, bölge ve tesis sırasıyla.
fn each<'a>(
    owners: &'a Owners,
    plants: &'a Pays,
) -> Result<impl Iterator<Item = (&'a Holdings, &'a PlantPay)> + Clone, CompanyError> {
    if owners.iter().zip(plants).any(|(o, p)| o.len() != p.len()) {
        return Err(CompanyError::Inconsistent("sahip ve tesis sayısı farklı"));
    }
    Ok((owners.iter().zip(plants)).flat_map(|(owners, pays)| owners.iter().zip(pays)))
}

/// Tür başına seviye listesinin uzunluğu: tesislerin en büyük tür numarası + 1.
fn type_count(plants: &Pays) -> usize {
    (plants.iter().flatten())
        .map(|pay| pay.kind.index() + 1)
        .max()
        .unwrap_or(0)
}

/// Firmanın tesislerinden gelenler: her tesiste seviyesine düşen pay ve gider.
fn income_of<'a>(
    firm: usize,
    all: impl Iterator<Item = (&'a Holdings, &'a PlantPay)>,
    (keep_bps, types): (u32, usize),
) -> Result<Income, CompanyError> {
    let start = Income {
        type_levels: vec![0; types],
        ..Income::default()
    };
    (all.filter(|(holdings, _)| holdings.holds(firm))).try_fold(start, |sum, (holdings, pay)| {
        let payout = holdings.share_of(firm, pay.payout)?;
        let levels = holdings.levels_of(firm);
        let mut type_levels = sum.type_levels;
        let slot = (type_levels.get_mut(pay.kind.index()))
            .ok_or(CompanyError::Inconsistent("tür sayısı"))?;
        *slot = (slot.checked_add(levels)).ok_or(CompanyError::Overflow)?;
        Ok(Income {
            levels: (sum.levels.checked_add(levels)).ok_or(CompanyError::Overflow)?,
            type_levels,
            payouts: add(sum.payouts, payout)?,
            kept: add(sum.kept, share(payout, keep_bps)?)?,
            costs: add(sum.costs, holdings.share_of(firm, pay.costs)?)?,
        })
    })
}

/// Kullanılmayan yapım paraları, bütünüyle parayı ödeyen firmaya döner.
fn returns(count: usize, plants: &Pays) -> Result<Vec<u64>, CompanyError> {
    let all = || plants.iter().flatten().filter(|pay| pay.returned > 0);
    if all().any(|pay| pay.returned_to.is_none_or(|firm| firm >= count)) {
        return Err(CompanyError::Inconsistent("sahipsiz yapım parası döndü"));
    }
    (0..count)
        .map(|firm| {
            all()
                .filter(|pay| pay.returned_to == Some(firm))
                .try_fold(0, |sum, pay| add(sum, pay.returned))
        })
        .collect()
}

/// Bütün seviyeleri firmalarda olan tesislerin dağıtılamayan kâr payı kalanı.
/// Kapanan tesis kasa tutamaz: kalanı bağımsız payı gibi dışarıdaki sahiplere
/// gider (firmalara bölünmeyen birkaç kuruş).
fn unpaid(owners: &Owners, plants: &Pays) -> Result<Unpaid, CompanyError> {
    try_regions(|region| {
        let i = region.index();
        (owners[i].iter().zip(&plants[i]))
            .map(|(holdings, pay)| {
                let left = holdings.split(pay.payout)?.unpaid;
                Ok(if pay.closes { 0 } else { left })
            })
            .collect()
    })
}

/// Ayın kâr paylarını firmalara ve sahiplerine seviyeye göre dağıtır, dönen
/// yapım paralarını ödeyenlere verir ve kasa sınırını uygular. Satın alma ve
/// kurdurma sonra (`choose::decide`) bu kasadan ödenir.
pub(crate) fn settle(
    firms: &[Firm],
    owners: &Owners,
    plants: &Pays,
    rules: &FirmRules,
) -> Result<(Vec<Firm>, Vec<FirmReport>, Unpaid), CompanyError> {
    let all = each(owners, plants)?;
    let holders = || all.clone().flat_map(|(holdings, _)| holdings.holders());
    if holders().any(|(firm, _)| firm >= firms.len()) {
        return Err(CompanyError::Inconsistent(
            "tesisin sahibi olmayan bir firma",
        ));
    }
    let types = type_count(plants);
    let incomes = (0..firms.len())
        .map(|firm| income_of(firm, all.clone(), (rules.keep_bps, types)))
        .collect::<Result<Vec<_>, _>>()?;
    let returns = returns(firms.len(), plants)?;
    let reports = (firms.iter().zip(&incomes).zip(&returns))
        .map(|((firm, income), returned)| {
            let fund = add(add(firm.fund, income.kept)?, *returned)?;
            // Seviyesiz firmanın başlangıç parası sahibine akmasın.
            let cap = mul(income.costs, u64::from(rules.cap_months))?.max(rules.start_fund);
            let excess = fund.saturating_sub(cap) / u64::from(rules.cap_payout_months);
            Ok(FirmReport {
                opening: firm.fund,
                levels: income.levels,
                type_levels: income.type_levels.clone(),
                payouts: income.payouts,
                kept: income.kept,
                costs: income.costs,
                returned: *returned,
                invested: 0,
                projects: 0,
                bought: 0,
                excess,
                called: 0,
                to_owner: add(income.payouts - income.kept, excess)?,
                closing: fund - excess,
                failure: FirmFailure::default(),
                credit: crate::FirmCredit::default(),
            })
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let next = reports.iter().map(|r| Firm { fund: r.closing }).collect();
    Ok((next, reports, unpaid(owners, plants)?))
}

/// Dağıtılamayan kâr payı kalanı tesisin (gıda ya da ham madde) kasasında kalır:
/// tesisin ödediği kâr payı o kadar azalır. Kalan yoksa hiçbir şey değişmez.
pub(crate) fn retain(
    locals: [Local; Region::COUNT],
    reports: Reports,
    unpaid: &Unpaid,
) -> Result<([Local; Region::COUNT], Reports), CompanyError> {
    if unpaid.iter().flatten().all(|u| *u == 0) {
        return Ok((locals, reports));
    }
    let locals = renew(locals, unpaid, |plant, left| {
        let cash = add(plant.company.cash, *left)?;
        Ok(Plant {
            company: Company {
                cash,
                ..plant.company
            },
            ..plant
        })
    })?;
    let mut regions = reports.into_iter().zip(unpaid);
    let reports = try_regions(|_| {
        let (plants, left) = (regions.next()).ok_or(CompanyError::Inconsistent("bölge sayısı"))?;
        (plants.into_iter().zip(left))
            .map(|(company, left)| {
                let payout = (company.payout.checked_sub(*left))
                    .ok_or(CompanyError::Inconsistent("kalan kâr payından büyük"))?;
                Ok(CompanyReport {
                    payout,
                    closing_cash: add(company.closing_cash, *left)?,
                    ..company
                })
            })
            .collect()
    })?;
    Ok((locals, reports))
}

/// Bir firmanın raporu, `settle` kullanılmadan tesis kayıtlarından ve seviyelerden
/// (tür başına seviyeler ayrıca denetlenir).
fn rebuilt(
    firm: &Firm,
    mine: &[(u128, u128, &PlantPay)],
    returned: u128,
    rules: &FirmRules,
) -> [u128; 9] {
    let part = |of: fn(&PlantPay) -> u64| {
        move |(k, total, pay): &(u128, u128, &PlantPay)| u128::from(of(pay)) * k / total
    };
    let total = |of: fn(&PlantPay) -> u64| mine.iter().map(part(of)).sum::<u128>();
    let payout = part(|p| p.payout);
    let kept: u128 = (mine.iter())
        .map(|held| payout(held) * u128::from(rules.keep_bps) / u128::from(BPS))
        .sum();
    let opening = u128::from(firm.fund);
    let fund = opening + kept + returned;
    let costs = total(|p| p.costs);
    let cap = (costs * u128::from(rules.cap_months)).max(rules.start_fund.into());
    let excess = fund.saturating_sub(cap) / u128::from(rules.cap_payout_months);
    let payouts = total(|p| p.payout);
    [
        opening,
        mine.iter().map(|(k, ..)| *k).sum(),
        payouts,
        kept,
        costs,
        returned,
        excess,
        payouts - kept + excess,
        fund - excess,
    ]
}

fn seen(r: &FirmReport) -> [u128; 9] {
    [
        u128::from(r.opening),
        u128::from(r.levels),
        u128::from(r.payouts),
        u128::from(r.kept),
        u128::from(r.costs),
        u128::from(r.returned),
        u128::from(r.excess),
        u128::from(r.to_owner),
        u128::from(r.closing),
    ]
}

/// Bir tesisin dağıtılamayan kalanı, `settle`'dan bağımsız: firmaların ve
/// devletin tabanları toplamının kâr payından farkı, bağımsız seviye yoksa ve
/// tesis kapanmıyorsa.
fn unpaid_of(holdings: &Holdings, pay: &PlantPay) -> u128 {
    let total = u128::from(holdings.total());
    let firms: u128 = (holdings.holders().map(|(_, k)| k))
        .chain([holdings.public_levels()])
        .map(|k| {
            (u128::from(pay.payout) * u128::from(k))
                .checked_div(total)
                .unwrap_or(0)
        })
        .sum();
    if holdings.independent_levels() == 0 && !pay.closes {
        u128::from(pay.payout) - firms
    } else {
        0
    }
}

/// Firma hesabı. Her sayı, `settle`'ın yardımcıları kullanılmadan defterlerden
/// ve tesis kayıtlarından yeniden hesaplanır. Satın alma ve kurdurma bu kayda
/// henüz eklenmemiştir (`invested`, `bought` sıfır).
pub(crate) fn check(
    firms: &[Firm],
    owners: &Owners,
    (plants, left): (&Pays, &Unpaid),
    reports: &[FirmReport],
    rules: Option<&FirmRules>,
    month: u32,
) -> Result<(), CompanyError> {
    let broken = |book| CompanyError::BooksBroken {
        region: "firmalar",
        month,
        book,
    };
    let lengths = (owners.iter().zip(plants).zip(left))
        .all(|((a, b), c)| a.len() == b.len() && b.len() == c.len());
    if !lengths || reports.len() != firms.len() {
        return Err(broken("firma ve tesis sayısı"));
    }
    let all = || (owners.iter().zip(plants)).flat_map(|(owners, pays)| owners.iter().zip(pays));
    let unpaid_ok = (all().zip(left.iter().flatten()))
        .all(|((holdings, pay), left)| unpaid_of(holdings, pay) == u128::from(*left));
    if !unpaid_ok {
        return Err(broken("dağıtılamayan kâr payı"));
    }
    let Some(rules) = rules else {
        let stray = all().any(|(h, pay)| pay.returned > 0 || !h.is_independent());
        return if firms.is_empty() && !stray {
            Ok(())
        } else {
            Err(broken("firma kuralı"))
        };
    };
    let stray =
        all().any(|(_, pay)| pay.returned > 0 && pay.returned_to.is_none_or(|f| f >= firms.len()));
    if stray {
        return Err(broken("sahipsiz yapım parası"));
    }
    for (id, (firm, r)) in firms.iter().zip(reports).enumerate() {
        let mine: Vec<(u128, u128, &PlantPay)> = (all())
            .filter(|(h, _)| h.holds(id))
            .map(|(h, pay)| (h.levels_of(id).into(), h.total().into(), pay))
            .collect();
        let returned = (all())
            .filter(|(_, pay)| pay.returned_to == Some(id))
            .map(|(_, pay)| u128::from(pay.returned))
            .sum();
        let type_levels: Vec<u128> = (0..type_count(plants))
            .map(|kind| {
                (all())
                    .filter(|(_, pay)| pay.kind.index() == kind)
                    .map(|(h, _)| u128::from(h.levels_of(id)))
                    .sum()
            })
            .collect();
        let seen_types: Vec<u128> = r.type_levels.iter().map(|l| u128::from(*l)).collect();
        let untouched = r.invested == 0 && r.projects == 0 && r.bought == 0;
        if !untouched
            || seen_types != type_levels
            || seen(r) != rebuilt(firm, &mine, returned, rules)
        {
            return Err(broken("firma kasası"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
