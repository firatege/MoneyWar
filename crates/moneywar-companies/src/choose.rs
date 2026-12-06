//! Firmaların aylık işi: bağımsız seviye satın alma ya da büyüme adımını
//! kurdurma, gıda ya da ham madde tesisinde. Kurallar koddan önce
//! `docs/company-rivals-plan.md` ("Seviyeli tek tesis") dosyasına yazıldı.
//!
//! Her firma ayda en çok bir iş yapar, her tesiste ayda en çok bir iş olur (aynı
//! bölgenin gıda ve ham madde tesisinde aynı ay iki ayrı firmanın işi olabilir).
//! Seçim turlarla yapılır: bir tesisi kaybeden firma aynı ay sıradaki teklifine
//! geçer (kural A). Seçim kısa geri ödemeyle, sonra komşu bölgede aynı türden tesiste seviyesi
//! olmakla, sonra daha az parayla yapılır. Eşitlik sürerse ve kurallarda kura
//! tohumu varsa, `(tohum, ay, firma, bölge, tür)` karmasının en küçüğü seçilir;
//! tohum yoksa ya da karma da eşitse kimse seçilmez. Liste sırası ve numara sırası
//! hiçbir zaman kullanılmaz.

use moneywar_society::Region;
use serde::Deserialize;

use crate::{
    Build, CompanyError, Firm, FirmReport, Kind, Purchase,
    character::{DealKind, Goal, Taste, Tastes},
    company::Local,
    firm::{Kinds, Owners},
    holdings::holds_kind,
    math::add,
    report::Ties,
    stake::Shortfall,
};

/// İşlemlerin geri ödeme sınırları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DealRules {
    /// Geri ödeme sınırı (kurdurmada yapım ayları dahil): normalde ve kötü durumda.
    pub payback_months: u32,
    pub bad_payback_months: u32,
    /// Kötü durum: kazanç bu kadarına iner.
    pub bad_demand_bps: u32,
}

/// Bir bölgenin, kararın baktığı ay sonu durumu.
pub(crate) struct Site<'a> {
    pub local: &'a Local,
    /// Dış girdinin bu ayki normal birim bedeli, tür başına (tür numarasıyla).
    pub outside_costs: Vec<u64>,
    /// Bu ayın iş yeri değeri.
    pub place_value: u64,
    /// Tesis sırasıyla karşılanmayan yerel talep ve üretim (kurdurmanın
    /// kazancı; yoksa sıfır sayılır).
    pub shortfalls: Vec<Shortfall>,
}

impl Site<'_> {
    /// `at` sıradaki tesisin karşılanmayan talebi; kayıt yoksa sıfır.
    pub(crate) fn shortfall(&self, at: usize) -> Shortfall {
        self.shortfalls.get(at).copied().unwrap_or_default()
    }

    /// `kind` türünden tesisin dış girdisinin normal birim bedeli.
    pub(crate) fn outside_cost(&self, kind: Kind) -> Result<u64, CompanyError> {
        (self.outside_costs.get(kind.index()).copied())
            .ok_or(CompanyError::Inconsistent("türün dış girdi bedeli yok"))
    }
}

/// Seçimin baktığı: kimin, hangi tesise (bölge, sıra ve tür), kaç ayda döneceği
/// ve ne kadar parayla.
pub(crate) trait Bid {
    fn firm(&self) -> usize;
    fn region(&self) -> usize;
    fn plant(&self) -> usize;
    fn kind(&self) -> Kind;
    fn payback(&self) -> u32;
    fn money(&self) -> u64;
    fn gain(&self) -> u64;
    fn deal(&self) -> DealKind;
}

impl Bid for Purchase {
    fn firm(&self) -> usize {
        self.firm
    }
    fn region(&self) -> usize {
        self.region
    }
    fn plant(&self) -> usize {
        self.plant
    }
    fn kind(&self) -> Kind {
        self.kind
    }
    fn payback(&self) -> u32 {
        self.payback
    }
    fn money(&self) -> u64 {
        self.price
    }
    fn gain(&self) -> u64 {
        self.gain
    }
    fn deal(&self) -> DealKind {
        DealKind::Buy
    }
}

impl Bid for Build {
    fn firm(&self) -> usize {
        self.firm
    }
    fn region(&self) -> usize {
        self.region
    }
    fn plant(&self) -> usize {
        self.plant
    }
    fn kind(&self) -> Kind {
        self.kind
    }
    fn payback(&self) -> u32 {
        self.payback
    }
    fn money(&self) -> u64 {
        self.cost
    }
    fn gain(&self) -> u64 {
        self.gain
    }
    fn deal(&self) -> DealKind {
        DealKind::Build
    }
}

/// Firmanın bir ayda yapabileceği tek iş.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Move {
    Buy(Purchase),
    Build(Build),
}

impl Move {
    fn bid(&self) -> &dyn Bid {
        match self {
            Self::Buy(purchase) => purchase,
            Self::Build(build) => build,
        }
    }
}

impl Bid for Move {
    fn firm(&self) -> usize {
        self.bid().firm()
    }
    fn region(&self) -> usize {
        self.bid().region()
    }
    fn plant(&self) -> usize {
        self.bid().plant()
    }
    fn kind(&self) -> Kind {
        self.bid().kind()
    }
    fn payback(&self) -> u32 {
        self.bid().payback()
    }
    fn money(&self) -> u64 {
        self.bid().money()
    }
    fn gain(&self) -> u64 {
        self.bid().gain()
    }
    fn deal(&self) -> DealKind {
        self.bid().deal()
    }
}

/// Bu ayın kararları ve parası çıkmış firmalar.
pub(crate) struct Decided {
    pub firms: Vec<Firm>,
    pub reports: Vec<FirmReport>,
    pub bought: Vec<Purchase>,
    pub builds: Vec<Build>,
    pub ties: Ties,
}

/// Firmanın bu bölgeye komşu bir bölgede aynı türden tesiste seviyesi var mı?
pub(crate) fn is_near(
    (firm, region, kind): (usize, usize, Kind),
    (owners, kinds): (&Owners, &Kinds),
    neighbors: &[(Region, Region)],
) -> bool {
    let has = |at: Region| holds_kind(&owners[at.index()], &kinds[at.index()], kind, firm);
    (neighbors.iter())
        .any(|(a, b)| (a.index() == region && has(*b)) || (b.index() == region && has(*a)))
}

/// `SplitMix64` karıştırıcısı.
pub(crate) const fn mix(value: u64) -> u64 {
    let z = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D1_049B_B133_111B);
    z ^ (z >> 31)
}

/// Eşitliği bozan kura: `(tohum, ay, firma, bölge, tür)` karması. Yalnız bu beş
/// sayıya bağlıdır; listedeki yere ya da numaraların sırasına bakmaz. Tür,
/// bölgenin iki tesisini (gıda ve ham madde) ayırır.
pub(crate) fn draw(seed: u64, month: u32, (firm, region, kind): (usize, usize, Kind)) -> u64 {
    let wide = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let step = |acc: u64, part: u64| mix(acc ^ part);
    let parts = [u64::from(month), wide(firm), wide(region), kind.number()];
    parts.into_iter().fold(mix(seed), step)
}

/// Seçimin sonucu: seçilen (ya da teklifsizlik), çözülmeyen eşitlik, kurayla
/// çözülen eşitlik.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Pick<'a, T> {
    One(Option<&'a T>),
    Tied,
    Drawn(&'a T),
}

/// Geri ödemesi en kısa olan; eşitlikte komşuda seviyesi olan; yine eşitlikte en
/// az parayla gelen. Eşitlik sürerse `lot` (kura) varsa en küçük kura kazanır;
/// kura yoksa ya da kura da eşitse kimse seçilmez. Sıra ve numara kullanılmaz.
pub(crate) fn best<'a, T: Bid>(
    offers: &[&'a T],
    is_near: impl Fn(&T) -> bool,
    lot: impl Fn(&T) -> Option<u64>,
) -> Pick<'a, T> {
    best_by(
        offers,
        |offer| (0, u64::from(offer.payback())),
        is_near,
        lot,
    )
}

/// Firmanın karakterine göre sıralama anahtarı (küçük önce): tercihine uyan iş
/// önce, sonra amacı (en kısa geri ödeme ya da en büyük kazanç). Karakter
/// yoksa bugünkü kural: yalnız geri ödeme.
pub(crate) fn rank<T: Bid + ?Sized>(offer: &T, taste: Option<&Taste>) -> (u8, u64) {
    let Some(taste) = taste else {
        return (0, u64::from(offer.payback()));
    };
    let tier = u8::from(!taste.likes(offer.deal(), offer.region(), offer.kind()));
    match taste.goal {
        Goal::Payback => (tier, u64::from(offer.payback())),
        Goal::Gain => (tier, u64::MAX - offer.gain()),
    }
}

/// `best` gibi, ama ilk ölçüt `key`'in en küçüğü (geri ödeme yerine).
pub(crate) fn best_by<'a, T: Bid>(
    offers: &[&'a T],
    key: impl Fn(&T) -> (u8, u64),
    is_near: impl Fn(&T) -> bool,
    lot: impl Fn(&T) -> Option<u64>,
) -> Pick<'a, T> {
    let Some(shortest) = offers.iter().map(|offer| key(offer)).min() else {
        return Pick::One(None);
    };
    let first: Vec<&T> = (offers.iter().copied())
        .filter(|offer| key(offer) == shortest)
        .collect();
    let near: Vec<&T> = (first.iter().copied())
        .filter(|offer| is_near(offer))
        .collect();
    let rivals = if near.is_empty() { first } else { near };
    let cheapest = rivals.iter().map(|offer| offer.money()).min();
    let cheap: Vec<&T> = (rivals.iter().copied())
        .filter(|offer| Some(offer.money()) == cheapest)
        .collect();
    if let [one] = cheap.as_slice() {
        return Pick::One(Some(one));
    }
    let lots: Option<Vec<u64>> = cheap.iter().map(|offer| lot(offer)).collect();
    let Some(lots) = lots else {
        return Pick::Tied;
    };
    let lowest = lots.iter().min();
    let drawn: Vec<&T> = (cheap.iter().zip(&lots))
        .filter(|(_, value)| Some(*value) == lowest)
        .map(|(offer, _)| *offer)
        .collect();
    match drawn.as_slice() {
        [one] => Pick::Drawn(one),
        _ => Pick::Tied,
    }
}

/// Bu ayın kararları, turlarla (kural A: kaybeden sıradaki teklifine geçer).
/// Her turda bu ay işi olmayan her firma, bu ay alınmamış ve kapanmamış
/// tesislerdeki teklifleri arasından (kasasına yetenler) en iyisini seçer; her
/// tesiste firmaların seçimlerinden en iyisi yapılır, kaybedenler o tesis
/// olmadan sonraki tura geçer. Eşit kalan tesis o ay kimseye verilmez ve
/// kapanır. Hiçbir firma seçim yapamayınca turlar biter. Her tur en az bir
/// tesisi alır ya da kapatır; turlar biter.
pub(crate) fn decide(
    (firms, reports): (&[Firm], &[FirmReport]),
    (owners, kinds): (&Owners, &Kinds),
    (purchases, builds): (&[Purchase], &[Build]),
    neighbors: &[(Region, Region)],
    (tie_seed, month, tastes): (Option<u64>, u32, &Tastes),
) -> Result<Decided, CompanyError> {
    let at = |offer: &Move| (offer.firm(), offer.region(), offer.kind());
    let near = |offer: &Move| is_near(at(offer), (owners, kinds), neighbors);
    let lot = |offer: &Move| tie_seed.map(|seed| draw(seed, month, at(offer)));
    let offers: Vec<Move> = (purchases.iter().cloned().map(Move::Buy))
        .chain(builds.iter().cloned().map(Move::Build))
        .collect();
    let mut month = Month::default();
    loop {
        let next = round((firms, tastes), &offers, &month, (&near, &lot));
        let last = next.named == 0;
        month = month.with(next);
        if last {
            break;
        }
    }
    let (mut bought, mut built) = (Vec::new(), Vec::new());
    for deal in month.deals {
        match deal {
            Move::Buy(purchase) => bought.push(purchase),
            Move::Build(build) => built.push(build),
        }
    }
    let (firms, reports) = pay(firms, reports, &bought, &built)?;
    Ok(Decided {
        firms,
        reports,
        bought,
        builds: built,
        ties: month.ties,
    })
}

/// Ayın şimdiye kadarki turları: yapılan işler, kimseye verilemeyen (eşit
/// kalan) tesisler ve eşitlikler.
#[derive(Default)]
struct Month {
    deals: Vec<Move>,
    closed: Vec<(usize, usize)>,
    ties: Ties,
}

/// Bir turun sonucu; `named`, seçim yapan firma sayısı.
struct Round {
    named: usize,
    deals: Vec<Move>,
    closed: Vec<(usize, usize)>,
    ties: Ties,
}

impl Month {
    fn has_deal(&self, firm: usize) -> bool {
        self.deals.iter().any(|deal| deal.firm() == firm)
    }

    /// Bu ay alınmış ya da kapanmış tesis mi?
    fn is_taken(&self, facility: (usize, usize)) -> bool {
        self.closed.contains(&facility)
            || (self.deals.iter()).any(|deal| (deal.region(), deal.plant()) == facility)
    }

    fn with(self, round: Round) -> Self {
        Self {
            deals: self.deals.into_iter().chain(round.deals).collect(),
            closed: self.closed.into_iter().chain(round.closed).collect(),
            ties: Ties {
                firms: self.ties.firms + round.ties.firms,
                regions: self.ties.regions + round.ties.regions,
                drawn: self.ties.drawn + round.ties.drawn,
                contested: self.ties.contested + round.ties.contested,
            },
        }
    }
}

/// Seçimin sıralaması: komşu kuralı ve kura.
type Rank<'a> = (&'a dyn Fn(&Move) -> bool, &'a dyn Fn(&Move) -> Option<u64>);

/// Bir tur: işi olmayan firmaların seçimleri (karakterine göre; kasasının
/// yedeği dışında kalanı yeten teklifler) ve her seçilen tesiste en iyisi
/// (bugünkü kural). Sonuç firma numarasına ya da listelerin sırasına bakmaz.
fn round(
    (firms, tastes): (&[Firm], &Tastes),
    offers: &[Move],
    month: &Month,
    (near, lot): Rank<'_>,
) -> Round {
    let mut ties = Ties::default();
    let mut choices: Vec<&Move> = Vec::new();
    for (firm, state) in firms.iter().enumerate() {
        if month.has_deal(firm) {
            continue;
        }
        let taste = tastes.of(firm);
        let spend = taste.map_or(state.fund, |t| t.spendable(state.fund));
        let mine: Vec<&Move> = (offers.iter())
            .filter(|offer| offer.firm() == firm && offer.money() <= spend)
            .filter(|offer| !month.is_taken((offer.region(), offer.plant())))
            .collect();
        match best_by(&mine, |offer| rank(offer, taste), near, lot) {
            Pick::One(choice) => choices.extend(choice),
            Pick::Drawn(choice) => {
                ties.drawn += 1;
                choices.push(choice);
            }
            Pick::Tied => ties.firms += 1,
        }
    }
    let mut facilities: Vec<(usize, usize)> =
        choices.iter().map(|m| (m.region(), m.plant())).collect();
    facilities.sort_unstable();
    facilities.dedup();
    let (mut deals, mut closed) = (Vec::new(), Vec::new());
    for facility in facilities {
        let rivals: Vec<&Move> = (choices.iter().copied())
            .filter(|m| (m.region(), m.plant()) == facility)
            .collect();
        ties.contested += u32::from(rivals.len() > 1);
        match best(&rivals, near, lot) {
            Pick::One(choice) => deals.extend(choice.cloned()),
            Pick::Drawn(choice) => {
                ties.drawn += 1;
                deals.push(choice.clone());
            }
            Pick::Tied => {
                ties.regions += 1;
                closed.push(facility);
            }
        }
    }
    Round {
        named: choices.len(),
        deals,
        closed,
        ties,
    }
}

/// Satın almanın ve kurdurmanın parası firma kasasından çıkar.
fn pay(
    firms: &[Firm],
    reports: &[FirmReport],
    bought: &[Purchase],
    built: &[Build],
) -> Result<(Vec<Firm>, Vec<FirmReport>), CompanyError> {
    let total = |firm: usize, money: &dyn Fn() -> Vec<(usize, u64)>| {
        (money().into_iter())
            .filter(|(owner, _)| *owner == firm)
            .try_fold(0, |sum, (_, paid)| add(sum, paid))
    };
    let spent = || bought.iter().map(|p| (p.firm, p.price)).collect();
    let invested = || built.iter().map(|b| (b.firm, b.cost)).collect();
    let short = || CompanyError::Inconsistent("kasa yetmedi");
    (firms.iter().zip(reports).enumerate())
        .map(|(firm, (state, report))| {
            let (spent, invested) = (total(firm, &spent)?, total(firm, &invested)?);
            let out = add(spent, invested)?;
            let projects = built.iter().filter(|b| b.firm == firm).count();
            let fund = state.fund.checked_sub(out).ok_or_else(short)?;
            let book = FirmReport {
                bought: spent,
                invested,
                projects: u32::try_from(projects).map_err(|_| CompanyError::Overflow)?,
                closing: report.closing.checked_sub(out).ok_or_else(short)?,
                ..report.clone()
            };
            Ok((Firm { fund }, book))
        })
        .collect::<Result<Vec<_>, CompanyError>>()
        .map(|all| all.into_iter().unzip())
}

/// Firmaların parasını `decide` kullanmadan yeniden kurar: para yalnız işin
/// fiyatı ya da bedeli kadar ve yalnız o firmanın kasasından çıkar, kasa yetiyordu;
/// her firma ve her tesis (bölge ve sıra) ayda en çok bir iş görür.
pub(crate) fn check(
    (before, after): (&[Firm], &[Firm]),
    (settled, reports): (&[FirmReport], &[FirmReport]),
    (bought, built): (&[Purchase], &[Build]),
    month: u32,
) -> Result<(), CompanyError> {
    let deals: Vec<(usize, (usize, usize), u64, bool)> = (bought.iter())
        .map(|p| (p.firm, (p.region, p.plant), p.price, false))
        .chain(
            built
                .iter()
                .map(|b| (b.firm, (b.region, b.plant), b.cost, true)),
        )
        .collect();
    let once = (deals.iter().enumerate()).all(|(at, (firm, facility, ..))| {
        !deals[at + 1..]
            .iter()
            .any(|(f, place, ..)| f == firm || place == facility)
    });
    let funds = before.len() == after.len()
        && before.len() == reports.len()
        && before.len() == settled.len()
        && (deals.iter())
            .all(|(firm, _, money, _)| before.get(*firm).is_some_and(|f| *money <= f.fund))
        && (0..before.len()).all(|firm| {
            let mine = deals.iter().filter(|(f, ..)| *f == firm);
            let spent: u128 = mine.clone().filter(|d| !d.3).map(|d| u128::from(d.2)).sum();
            let invested: u128 = mine.clone().filter(|d| d.3).map(|d| u128::from(d.2)).sum();
            let (old, new, s, r) = (&before[firm], &after[firm], &settled[firm], &reports[firm]);
            u128::from(old.fund) == u128::from(new.fund) + spent + invested
                && r.closing == new.fund
                && s.closing == old.fund
                && u128::from(r.bought) == spent
                && u128::from(r.invested) == invested
                && u128::from(r.projects) == mine.filter(|d| d.3).count() as u128
                && *r
                    == FirmReport {
                        bought: r.bought,
                        invested: r.invested,
                        projects: r.projects,
                        closing: r.closing,
                        ..s.clone()
                    }
        });
    if once && funds {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "firma işleri",
        })
    }
}

#[cfg(test)]
mod tests;
