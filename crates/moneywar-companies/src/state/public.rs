//! Kamu tesisleri ve özelleştirme (`docs/state-plan.md` §3.3, aşama 5; Vic3'te
//! devlet binaları).
//!
//! - **Sahiplik:** yeni bir tesis türü yok. Devlet, bir tesisin büyüme adımının
//!   parasını öder; biten seviyeler o tesisin defterinde kamu seviyesidir
//!   (`Holdings::public_levels`). Kâr payında kamu payı firmalar gibi tabandan
//!   alınır ve hazineye gider; kaldırma, kapanış ve boşta kalma kuralları
//!   aynıdır; devlet zararı kapatmaz.
//! - **Nereye:** açık tesis büyümek istiyor (`wanted`), yerel talebi
//!   karşılanmıyor, yapımı ve ödenmiş yapım parası yok, durmuş ya da girdisi
//!   kısılmış değil ve bu ay hiçbir firmanın kurdurma teklifi eşiği geçmedi
//!   (`growth::offers`). Bu `scarce_months` ay üst üste sürmeli. Firma teklifi
//!   eşiği geçtiği ay devlet bekler (sayaç sıfırlanır, `waits` sayılır).
//! - **Hangisi:** en çok işsizi olan bölge, sonra en büyük karşılanmayan talep,
//!   sonra kura (tohum, ay, bölge, sıra; liste sırası değil).
//! - **Ne zaman:** aynı anda en çok `max` kamu tesisi ve bir kamu yapımı; son
//!   yatırımdan en az `every_months` ay sonra.
//! - **Para:** havuzdan (§2.3, sermaye harcaması): ay sonu hazinesi ≥ bedel +
//!   kasada kalacak para; bedel firmalarınkiyle aynı (iş yeri × iş yeri değeri),
//!   ustalara gider. Kullanılmayan kısım gelecek ay hazineye döner.
//! - **Satış:** `sell_after_profit_months` ay üst üste kâr eden kamu tesisi
//!   satılık olur; en çok `sell_every_months` ayda bir, bir tesiste bir adım,
//!   satın alma yoluyla (`purchase`, `from_state`), para hazineye.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, CompanyReport, Kind, Plant, Purchase,
    choose::mix,
    company::{Company, Local, PublicGrant},
    firm::{Owners, Reports},
    math::add,
};

use super::rules::PublicPlants;

const N: usize = Region::COUNT;

/// Firmaların ve öbür kuraların dizisinden ayrı.
const SALT: u64 = 0x9AB1_1C0F_AC70_5E00;

/// Dünyada tutulan sayaçlar (yuva = bölge ve tesis sırası).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Book {
    /// Mal başına (tür numarasıyla): ülkede üst üste kaç aydır karşılanmayan
    /// talep ya da ithalat var.
    scarce: Vec<u32>,
    /// Kamu seviyesi olan tesisin üst üste kâr ettiği aylar.
    profitable: [Vec<u32>; N],
    last_build: Option<u32>,
    last_sale: Option<u32>,
}

/// Devletin bu ay ödediği büyüme adımı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PublicBuild {
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    pub places: u64,
    pub cost: u64,
    /// Seçimin dayandığı: bölgenin işsizi ve tesisin karşılanmayan talebi.
    pub unemployed: u64,
    pub unmet: u64,
}

/// Kamu seviyesi olan bir tesisin ay sonu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PublicPlant {
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    pub levels: u32,
    pub total: u32,
    pub profitable_months: u32,
}

/// Ayın kamu tesisi kaydı (kural yokken yazılmaz).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PublicReport {
    /// Hazinenin gelirleri: kamu kâr payı ve özelleştirme bedeli; gelecek ay
    /// kullanılmayıp hazineye dönen yapım parası.
    pub income: u64,
    pub sales: u64,
    pub returned: u64,
    /// Bu ayın yatırımı (havuzdan).
    pub build: Option<PublicBuild>,
    /// Şartları sağlayan ama firma teklifi eşiği geçtiği için devletin beklediği
    /// yuvalar.
    pub waits: u32,
    /// Bu ay satılık olan tesis (`(bölge, sıra)`).
    pub selling: Vec<(usize, usize)>,
    pub plants: Vec<PublicPlant>,
}

/// Bu ayın taraması: yeni bekleme sayaçları, bekleme sayısı ve en iyi aday.
pub(crate) struct Scan {
    scarce: Vec<u32>,
    pub waits: u32,
    pub candidate: Option<PublicBuild>,
}

/// Bu ay kamu seviyeleri satılık olan tesis (en çok bir): üst üste en uzun kâr
/// eden, eşitlikte kura.
pub(crate) fn selling(
    rules: PublicPlants,
    book: &Book,
    owners: &Owners,
    (seed, month): (u64, u32),
) -> Vec<(usize, usize)> {
    let is_due = book
        .last_sale
        .is_none_or(|sold| month.saturating_sub(sold) >= rules.sell_every_months);
    if !is_due {
        return Vec::new();
    }
    let ready = (0..N).flat_map(|r| {
        (owners[r].iter().enumerate()).filter_map(move |(at, held)| {
            let months = count(&book.profitable, (r, at));
            (held.public_levels() > 0 && months >= rules.sell_after_profit_months)
                .then_some((months, r, at))
        })
    });
    ready
        .max_by_key(|(months, r, at)| (*months, lot(seed, month, (*r, *at))))
        .map(|(_, r, at)| (r, at))
        .into_iter()
        .collect()
}

/// Bir yuvanın sayacı; kayıt yoksa sıfır.
fn count(counts: &[Vec<u32>; N], (region, at): (usize, usize)) -> u32 {
    (counts.get(region).and_then(|c| c.get(at)).copied()).unwrap_or(0)
}

/// Kura: `(tohum, ay, bölge, sıra)` karması.
fn lot(seed: u64, month: u32, (region, at): (usize, usize)) -> u64 {
    let wide = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    [u64::from(month), wide(region), wide(at)]
        .into_iter()
        .fold(mix(seed ^ SALT), |acc, part| mix(acc ^ part))
}

/// Aday ancak havuz bedeli ve kasada kalacak parayı karşılıyorsa yapılır.
pub(crate) fn afford(
    candidate: Option<PublicBuild>,
    pool: u64,
    reserve: u64,
) -> Option<PublicBuild> {
    candidate.filter(|b| b.cost.checked_add(reserve).is_some_and(|need| pool >= need))
}

/// Devletin parası seçilen tesise geçer; gelecek ay yapım başlar.
pub(crate) fn give(
    locals: [Local; N],
    build: Option<PublicBuild>,
) -> Result<[Local; N], CompanyError> {
    let Some(b) = build else {
        return Ok(locals);
    };
    let mut out = Vec::with_capacity(N);
    for (r, local) in locals.into_iter().enumerate() {
        if r != b.region {
            out.push(local);
            continue;
        }
        let facilities = (local.facilities().cloned().enumerate())
            .map(|(at, plant)| {
                if at != b.plant {
                    return Ok(plant);
                }
                if plant.company.grant.is_some() || plant.company.public_grant.is_some() {
                    return Err(CompanyError::Inconsistent("tesiste iki yapım parası"));
                }
                let grant = PublicGrant {
                    places: b.places,
                    money: b.cost,
                };
                Ok(Plant {
                    company: Company {
                        public_grant: Some(grant),
                        ..plant.company
                    },
                    ..plant
                })
            })
            .collect::<Result<_, CompanyError>>()?;
        out.push(local.with_facilities(facilities)?);
    }
    out.try_into()
        .map_err(|_| CompanyError::Inconsistent("bölge sayısı"))
}

/// Ay sonu: yeni bekleme sayaçları (yatırım yapılan yuva sıfırlanır), kâr
/// sayaçları (kamu seviyesi olan tesiste kâr eden ay +1), son yatırım ve satış.
pub(crate) fn close(
    book: &Book,
    scan: Scan,
    (build, purchases): (Option<PublicBuild>, &[Purchase]),
    (owners, reports): (&Owners, &Reports),
    month: u32,
) -> Book {
    let mut scarce = scan.scarce;
    if let Some(slot) = build.and_then(|b| scarce.get_mut(b.kind.index())) {
        *slot = 0;
    }
    let profitable = std::array::from_fn(|r| {
        (owners[r].iter().zip(&reports[r]).enumerate())
            .map(|(at, (held, c))| {
                if held.public_levels() > 0 && c.profit > 0 {
                    count(&book.profitable, (r, at)).saturating_add(1)
                } else {
                    0
                }
            })
            .collect()
    });
    let sold = purchases.iter().any(|p| p.from_state);
    Book {
        scarce,
        profitable,
        last_build: build.map(|_| month).or(book.last_build),
        last_sale: if sold { Some(month) } else { book.last_sale },
    }
}

/// Kamu seviyesi olan tesisler, ay sonu defterlerinden.
pub(crate) fn plants(book: &Book, (locals, owners): (&[Local; N], &Owners)) -> Vec<PublicPlant> {
    (0..N)
        .flat_map(|r| {
            (locals[r].facilities().zip(&owners[r]).enumerate())
                .filter(|(_, (_, held))| held.public_levels() > 0)
                .map(move |(at, (plant, held))| PublicPlant {
                    region: r,
                    plant: at,
                    kind: plant.kind,
                    levels: held.public_levels(),
                    total: held.total(),
                    profitable_months: count(&book.profitable, (r, at)),
                })
        })
        .collect()
}

/// Kâr paylarının kamu payı (hazineye), kâr payının bölündüğü defterle ve
/// bölünmeden önceki kâr payıyla (`firm::pays`), tesis kayıtlarına yazılır.
pub(crate) fn with_payouts(
    reports: Reports,
    (paying, before): (&Owners, &Reports),
) -> Result<Reports, CompanyError> {
    let mut regions = reports.into_iter().zip(paying.iter().zip(before));
    crate::world::try_regions(|_| {
        let (plants, (held, before)) = regions
            .next()
            .ok_or(CompanyError::Inconsistent("bölge sayısı"))?;
        if plants.len() != held.len() || plants.len() != before.len() {
            return Err(CompanyError::Inconsistent("tesis sayısı farklı"));
        }
        (plants.into_iter().zip(held).zip(before))
            .map(|((c, held), was)| {
                Ok(CompanyReport {
                    public_payout: held.public_share(was.payout)?,
                    ..c
                })
            })
            .collect()
    })
}

/// Kamu payları `Holdings` kullanılmadan yeniden hesaplanır:
/// `⌊kâr payı × kamu / L⌋`.
pub(crate) fn are_payouts_right(paying: &Owners, (before, after): (&Reports, &Reports)) -> bool {
    (0..N).all(|r| {
        let rows = paying[r].iter().zip(&before[r]).zip(&after[r]);
        paying[r].len() == after[r].len()
            && before[r].len() == after[r].len()
            && rows.into_iter().all(|((held, was), now)| {
                let part = (u128::from(was.payout) * u128::from(held.public_levels()))
                    .checked_div(u128::from(held.total()))
                    .unwrap_or(0);
                u128::from(now.public_payout) == part
            })
    })
}

/// Ayın kamu tesisi hesabına giren: kural, sayaçlar, tarama, satış listesi ve
/// ay sonu durumu (firmaların işlerinden sonra).
pub(crate) struct PublicMonth<'a> {
    pub rules: Option<PublicPlants>,
    pub book: &'a Book,
    pub scan: Option<Scan>,
    pub selling: Vec<(usize, usize)>,
    pub purchases: &'a [Purchase],
    pub owners: &'a Owners,
    pub locals: &'a [Local; N],
    pub reports: &'a Reports,
    pub month: u32,
}

/// Hazineye giren: kamu kâr payı, özelleştirme bedeli ve dönen yapım parası.
pub(crate) fn flows(
    reports: &Reports,
    purchases: &[Purchase],
) -> Result<(u64, u64, u64), CompanyError> {
    let sales =
        (purchases.iter().filter(|p| p.from_state)).try_fold(0, |sum, p| add(sum, p.price))?;
    Ok((
        total(reports, |c| c.public_payout)?,
        sales,
        total(reports, |c| c.public_returned)?,
    ))
}

/// Ayın kaydı ve yeni sayaçlar. `pool`, yatırımdan önceki ay sonu hazinesi;
/// `reserve`, kasada kalacak para. Kural yoksa kayıt yok, sayaçlar aynı.
pub(crate) fn settle(
    m: PublicMonth,
    (pool, reserve): (u64, u64),
    (income, sales, returned): (u64, u64, u64),
) -> (Option<PublicReport>, Book) {
    let (Some(_), Some(scan)) = (m.rules, m.scan) else {
        return (None, m.book.clone());
    };
    let build = afford(scan.candidate, pool, reserve);
    let waits = scan.waits;
    let book = close(
        m.book,
        scan,
        (build, m.purchases),
        (m.owners, m.reports),
        m.month,
    );
    let report = PublicReport {
        income,
        sales,
        returned,
        build,
        waits,
        selling: m.selling,
        plants: plants(&book, (m.locals, m.owners)),
    };
    (Some(report), book)
}

/// Bütün tesislerin bir alanının toplamı.
pub(crate) fn total(reports: &Reports, of: fn(&CompanyReport) -> u64) -> Result<u64, CompanyError> {
    (reports.iter().flatten()).try_fold(0, |sum, c| add(sum, of(c)))
}

mod pick;

pub(crate) use pick::{Signals, scan};

#[cfg(test)]
mod tests;
