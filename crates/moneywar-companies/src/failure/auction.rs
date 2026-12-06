//! İflas açık artırması: ölü firmaların bütün seviyeleri, ayın işlerinden sonra
//! satılır (kurallar `failure` modülünde). Sonuç firma numarasına ya da
//! listelerin sırasına bakmaz; eşitlikler tohumlu kurayla (`choose::draw`) çözülür.

use std::cmp::Reverse;

use moneywar_society::Region;

use crate::{
    CompanyError, FirmRules, Kind, Plant,
    choose::{DealRules, Site, draw},
    company::Local,
    firm::Owners,
    holdings::{Holdings, level_step},
    math::share,
    purchase::{self, Book, Books},
    stake,
};

use super::{BankruptcyRules, Buyer, Lot};

const N: usize = Region::COUNT;

/// Devletin kurada kullandığı numara (hiçbir firma bu numarayı almaz).
const STATE: usize = usize::MAX;

/// Açık artırmanın kuralları ve ayı.
#[derive(Clone, Copy)]
pub(crate) struct Rules<'a> {
    pub firms: &'a FirmRules,
    pub deals: &'a DealRules,
    pub bankruptcy: BankruptcyRules,
    pub step_bps: u32,
    pub seed: u64,
    pub month: u32,
}

/// Bir tesiste satılacak seviyeler: satıcılar (ölü firmalar) ve kalanları.
#[derive(Debug, Clone)]
struct Sale {
    region: usize,
    plant: usize,
    kind: Kind,
    sellers: Vec<(usize, u32)>,
}

impl Sale {
    fn draw(&self, rules: &Rules<'_>, who: usize) -> u64 {
        draw(rules.seed, rules.month, (who, self.region, self.kind))
    }

    /// Sıradaki parti: kalanı en çok olan satıcıdan (eşitlikte kura) bir büyüme
    /// adımı, `total` seviyeli tesiste; satıcıların kalanı yoksa yok.
    fn next(&self, total: u32, rules: &Rules<'_>) -> Result<Option<(usize, u32)>, CompanyError> {
        let first = (self.sellers.iter())
            .filter(|(_, left)| *left > 0)
            .min_by_key(|(seller, left)| (Reverse(*left), self.draw(rules, *seller)));
        let Some(&(seller, left)) = first else {
            return Ok(None);
        };
        let step = level_step(u64::from(total), rules.step_bps)?;
        let step = u32::try_from(step).map_err(|_| CompanyError::Overflow)?;
        Ok(Some((seller, step.min(left))))
    }

    fn take(&mut self, seller: usize, k: u32) {
        for (who, left) in &mut self.sellers {
            if *who == seller {
                *left = left.saturating_sub(k);
            }
        }
    }
}

/// Açık artırmanın sonucu: defterler, firma kasaları ve satılan partiler
/// (satıcısıyla, satış sırasıyla).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Sold {
    pub owners: Owners,
    pub funds: Vec<u64>,
    pub lots: Vec<(usize, Lot)>,
}

/// Bir firmanın bir partiye teklifi.
#[derive(Debug, Clone, Copy)]
struct Offer {
    firm: usize,
    sale: usize,
    seller: usize,
    levels: u32,
    floor: u64,
    bid: u64,
}

/// Bir tesisin bu ayki hâli: tesis, defteri ve defter değerinin birimleri.
type Place<'a> = (&'a Plant, &'a Holdings, &'a Book, &'a Site<'a>);

fn place<'a>(
    sale: &Sale,
    (locals, owners): (&'a [Local; N], &'a Owners),
    (sites, books): (&'a [Site<'a>; N], &'a Books),
) -> Result<Place<'a>, CompanyError> {
    let missing = || CompanyError::Inconsistent("açık artırma: tesis yok");
    let plant = locals[sale.region]
        .facility(sale.plant)
        .ok_or_else(missing)?;
    let held = owners[sale.region].get(sale.plant).ok_or_else(missing)?;
    let book = books[sale.region].get(sale.plant).ok_or_else(missing)?;
    Ok((plant, held, book, &sites[sale.region]))
}

/// Partinin taban fiyatı: defter değerindeki payı × `floor_bps` (yukarı).
pub(crate) fn floor(
    (plant, book): (&Plant, &Book),
    (k, total): (u32, u32),
    floor_bps: u32,
) -> Result<u64, CompanyError> {
    purchase::price(purchase::worth(plant, book)?, (k, total), floor_bps)
}

/// Firmanın teklifi: kazancından iki geri ödeme sınırını (karakteri varsa
/// onunkini) geçen en yüksek fiyat, `min(kazanç × payback_months, kötü kazanç ×
/// bad_payback_months)`, kasasının yedek dışı kısmıyla sınırlı; tabanın
/// altındaysa yok.
pub(crate) fn bid(
    (firm, fund): (usize, u64),
    (plant, held, site): (&Plant, &Holdings, &Site<'_>),
    (seller, k, floor): (usize, u32, u64),
    rules: &Rules<'_>,
) -> Result<Option<u64>, CompanyError> {
    let after = held.handed(seller, Buyer::Firm(firm), k)?;
    let efficiency = (
        rules.firms.input_bps.as_slice(),
        site.outside_cost(plant.kind)?,
    );
    let Some(gain) = stake::gain(plant, (held, &after), firm, efficiency)? else {
        return Ok(None);
    };
    let bad = share(gain, rules.deals.bad_demand_bps)?;
    let (normal, worst) = rules.firms.limits(rules.deals, firm);
    let value = (gain.saturating_mul(u64::from(normal))).min(bad.saturating_mul(u64::from(worst)));
    let offer = value.min(rules.firms.spendable(firm, fund));
    Ok((offer > 0 && offer >= floor).then_some(offer))
}

/// Ölü firmaların seviyesi olan tesisler.
fn sales(locals: &[Local; N], owners: &Owners, dead: &[bool]) -> Vec<Sale> {
    let mut sales = Vec::new();
    for (region, (local, ledgers)) in locals.iter().zip(owners).enumerate() {
        for (plant, (p, held)) in local.facilities().zip(ledgers).enumerate() {
            let sellers: Vec<(usize, u32)> = (held.holders())
                .filter(|(firm, _)| dead.get(*firm).copied().unwrap_or(false))
                .collect();
            if !sellers.is_empty() {
                sales.push(Sale {
                    region,
                    plant,
                    kind: p.kind,
                    sellers,
                });
            }
        }
    }
    sales
}

/// Açık artırmanın girdisi: tesisler, ay sonu defterleri, firma kasaları,
/// teklif verebilen firmalar ve ölü firmalar.
pub(crate) type Stand<'a> = (
    &'a [Local; N],
    &'a Owners,
    &'a [u64],
    &'a [bool],
    &'a [bool],
);

/// Açık artırma. `state`, devletin alıcı olduğu ay hazinenin serbest parası.
pub(crate) fn auction(
    (locals, owners, funds, bidders, dead): Stand<'_>,
    market: (&[Site<'_>; N], &Books),
    state: Option<u64>,
    rules: &Rules<'_>,
) -> Result<Sold, CompanyError> {
    let mut sales = sales(locals, owners, dead);
    let mut sold = Sold {
        owners: owners.clone(),
        funds: funds.to_vec(),
        lots: Vec::new(),
    };
    loop {
        let offers = offers(&sales, (locals, &sold), bidders, market, rules)?;
        let picks = picks(&offers, &sales, rules);
        if picks.is_empty() {
            break;
        }
        for (sale, offer, price) in winners(&picks, &sales, rules) {
            let at = &sales[sale];
            let buyer = Buyer::Firm(offer.firm);
            let lot = (offer.seller, offer.levels, offer.floor);
            sell(&mut sold, (at, locals), lot, (price, buyer))?;
            sales[sale].take(offer.seller, offer.levels);
        }
    }
    rest(&mut sales, (locals, market), (&mut sold, state), rules)?;
    Ok(sold)
}

/// Bu turun bütün teklifleri.
fn offers(
    sales: &[Sale],
    (locals, sold): (&[Local; N], &Sold),
    bidders: &[bool],
    (sites, books): (&[Site<'_>; N], &Books),
    rules: &Rules<'_>,
) -> Result<Vec<Offer>, CompanyError> {
    let mut offers = Vec::new();
    for (at, sale) in sales.iter().enumerate() {
        let (plant, held, book, site) = place(sale, (locals, &sold.owners), (sites, books))?;
        let Some((seller, levels)) = sale.next(held.total(), rules)? else {
            continue;
        };
        let floor = floor(
            (plant, book),
            (levels, held.total()),
            rules.bankruptcy.floor_bps,
        )?;
        for (firm, fund) in sold.funds.iter().enumerate() {
            if !bidders.get(firm).copied().unwrap_or(false) {
                continue;
            }
            let lot = (seller, levels, floor);
            if let Some(bid) = bid((firm, *fund), (plant, held, site), lot, rules)? {
                offers.push(Offer {
                    firm,
                    sale: at,
                    seller,
                    levels,
                    floor,
                    bid,
                });
            }
        }
    }
    Ok(offers)
}

/// Her firmanın seçimi: teklifinin tabanı en çok aştığı tesis; eşitlikte kura.
fn picks(offers: &[Offer], sales: &[Sale], rules: &Rules<'_>) -> Vec<Offer> {
    let mut firms: Vec<usize> = offers.iter().map(|o| o.firm).collect();
    firms.sort_unstable();
    firms.dedup();
    let key = |o: &Offer| (Reverse(o.bid - o.floor), sales[o.sale].draw(rules, o.firm));
    (firms.into_iter())
        .filter_map(|firm| {
            (offers.iter().filter(|o| o.firm == firm))
                .min_by_key(|o| key(o))
                .copied()
        })
        .collect()
}

/// Seçilen her tesiste en yüksek teklif kazanır (eşitlikte kura) ve ikinci en
/// yüksek teklifi ya da tabanı öder.
fn winners(picks: &[Offer], sales: &[Sale], rules: &Rules<'_>) -> Vec<(usize, Offer, u64)> {
    let mut chosen: Vec<usize> = picks.iter().map(|o| o.sale).collect();
    chosen.sort_unstable();
    chosen.dedup();
    (chosen.into_iter())
        .filter_map(|sale| {
            let rivals = || picks.iter().filter(move |o| o.sale == sale);
            let key = |o: &&Offer| (Reverse(o.bid), sales[sale].draw(rules, o.firm));
            let best = *rivals().min_by_key(key)?;
            let second = (rivals().filter(|o| o.firm != best.firm))
                .map(|o| o.bid)
                .max()
                .unwrap_or(0);
            Some((sale, best, second.max(best.floor)))
        })
        .collect()
}

/// Bir partiyi alana geçirir; firma alıcının kasasından düşer.
fn sell(
    sold: &mut Sold,
    (sale, locals): (&Sale, &[Local; N]),
    (seller, levels, floor): (usize, u32, u64),
    (price, buyer): (u64, Buyer),
) -> Result<(), CompanyError> {
    let missing = || CompanyError::Inconsistent("açık artırma: defter yok");
    let held = (sold.owners.get_mut(sale.region))
        .and_then(|plants| plants.get_mut(sale.plant))
        .ok_or_else(missing)?;
    let total = held.total();
    *held = held.handed(seller, buyer, levels)?;
    if let Buyer::Firm(firm) = buyer {
        let fund = sold.funds.get_mut(firm).ok_or_else(missing)?;
        *fund = fund
            .checked_sub(price)
            .ok_or(CompanyError::Inconsistent("açık artırma: kasa yetmedi"))?;
    }
    let kind = (locals[sale.region].facility(sale.plant)).map_or(sale.kind, |p| p.kind);
    sold.lots.push((
        seller,
        Lot {
            region: sale.region,
            plant: sale.plant,
            kind,
            levels,
            total,
            floor,
            price,
            buyer,
        },
    ));
    Ok(())
}

/// Firmaların almadığı partiler: devlet alıcıysa en ucuzdan başlayarak (eşitlikte
/// kura) serbest parası yettikçe, kalanı bağımsızlar, tabanla.
fn rest(
    sales: &mut [Sale],
    (locals, (sites, books)): (&[Local; N], (&[Site<'_>; N], &Books)),
    (sold, state): (&mut Sold, Option<u64>),
    rules: &Rules<'_>,
) -> Result<(), CompanyError> {
    let mut left = Vec::new();
    for (at, sale) in sales.iter_mut().enumerate() {
        let (plant, held, book, _) = place(sale, (locals, &sold.owners), (sites, books))?;
        let total = held.total();
        while let Some((seller, levels)) = sale.next(total, rules)? {
            let floor = floor((plant, book), (levels, total), rules.bankruptcy.floor_bps)?;
            left.push((at, seller, levels, floor, sale.draw(rules, STATE)));
            sale.take(seller, levels);
        }
    }
    left.sort_unstable_by_key(|(.., floor, lot)| (*floor, *lot));
    let mut free = state;
    for (at, seller, levels, floor, _) in left {
        let buyer = match free {
            Some(money) if money >= floor => {
                free = Some(money - floor);
                Buyer::State
            }
            _ => Buyer::Independent,
        };
        sell(
            sold,
            (&sales[at], locals),
            (seller, levels, floor),
            (floor, buyer),
        )?;
    }
    Ok(())
}
