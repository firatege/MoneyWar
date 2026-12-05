//! Devlet alımı (`docs/state-plan.md` §6.11): devlet bütçesinden mal satın
//! alarak talep yaratır. Aldığı mal oyundan çıkar (ordu, memur, okul tüketir);
//! parası üreticiye, taşıması taşımacıya (oyun dışı) gider. Vic3'te devlet
//! binalarının pazardan mal tüketmesi, bedeli bütçeden.
//!
//! - **Para:** eğitimden sonra kalan aylık tavan (`Schools::rest`); mallara
//!   veri payıyla bölünür (aşağı yuvarlanmış). Sıra eğitim → alım → ihracat
//!   primi: prim alıma ayrılandan kalanı kullanır. Kullanılmayan hazinede kalır.
//! - **Teslim yeri:** sabit bölge ya da en çok işsizi olan bölge (yıl başında,
//!   eşitlikte tohumlu kura).
//! - **Pazardan alım:** her ay mal başına teslim yerine en ucuz varış fiyatlı
//!   (fiyat + taşıma) açık yerli tesis; eşitlikte kura. İstek bütçenin o varışla
//!   aldığıdır; yetmeyen kısım başka satıcıdan alınmaz.
//! - **İhale:** yılda bir (bütçe yılının ilk ayı), mal başına. Açık yerli
//!   tesisler o ayki varış fiyatıyla, beklenen talebinin `bid_bps`'i kadar aylık
//!   dilime teklif vermiş sayılır; en ucuzdan (eşitlikte kura) paranın yettiği
//!   kadar paylaştırılır. Sözleşme 12 ay, fiyat sabit. Bir ayın sözleşmeleri o
//!   ayın parasına sığmazsa hepsi aynı oranda kesilir (`unfunded`).
//! - **Kıtlık:** devlet halkın önüne geçmez. Tesis devlete, hane ve tesis
//!   alıcılarına sattıktan sonra artan stoktan, diğer alıcılarının talebinin
//!   yedek payı (`spare_stock_bps`) kalacak kadar satar (`sell`). İstenip
//!   teslim edilmeyen yanar, ödenmez; kıtlık sayılmaz.
//! - **Talep:** devletin isteği üreticinin talebine eklenir; üretici kadrosunu
//!   ve üretimini ona göre planlar.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, Kind,
    math::{BPS, add, mul, ratio, share},
};

use super::rules::{Delivery, Purchases, Tenders};

const N: usize = Region::COUNT;

/// Sözleşmenin süresi (ay).
const CONTRACT_MONTHS: u32 = 12;

/// Firmaların ve eğitimin kurasından ayrı bir dizi.
const SALT: u64 = 0x5EA1_ED0B_1D50_0000;

/// Alımın biçimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuyForm {
    Market,
    Tender,
}

/// Kuralların simülasyondaki kopyası; mallar tür numarasıyla, veri sırasıyla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Buying {
    form: Form,
    delivery: Delivery,
    goods: Vec<(Kind, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Market { domestic_only: bool },
    Tender { bid_bps: u32 },
}

/// Bir sözleşme: `region` bölgesinin tesisi teslim yerine her ay `units`
/// birimi `price`'tan teslim eder; taşıma birim başına `freight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Contract {
    pub good: Kind,
    pub region: usize,
    pub units: u64,
    pub price: u64,
    pub freight: u64,
    pub months_left: u32,
}

/// Dünyada tutulan: teslim yeri ve süren sözleşmeler.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Book {
    delivery: Option<usize>,
    contracts: Vec<Contract>,
}

/// Ay başında bir malın bir açık yerli satıcısı (teslim yerine yolu olan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Seller {
    pub region: usize,
    pub price: u64,
    pub freight: u64,
    /// Tesisin beklenen aylık talebi (ihale teklifinin dayanağı).
    pub expected: u64,
}

impl Seller {
    fn landed(&self) -> Result<u64, CompanyError> {
        add(self.price, self.freight)
    }
}

/// Bir alım satırı: bir bölgenin tesisinden (yurt dışından: `region` yok) bu ay
/// istenen ve teslim edilen; birim başına üreticiye (ya da dış pazara) ödenen
/// ve taşıma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BuyLine {
    pub good: Kind,
    pub region: Option<usize>,
    pub wanted: u64,
    pub units: u64,
    pub price: u64,
    pub freight: u64,
    /// İhalede bu ay paraya sığmadığı için kesilen dilim.
    #[serde(skip_serializing_if = "is_zero")]
    pub unfunded: u64,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde bu imzayı ister")]
const fn is_zero(value: &u64) -> bool {
    *value == 0
}

impl BuyLine {
    /// Teslim edilenin bedeli: üreticiye (ya da dış pazara) ve taşımaya.
    pub fn cost(&self) -> Option<u64> {
        self.units
            .checked_mul(self.price.checked_add(self.freight)?)
    }
}

/// Bir malın bu ayki bütçesi (pazardan alımda payı; ihalede sözleşmelerin bu
/// ayki bedeli).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GoodBudget {
    pub good: Kind,
    pub budget: u64,
}

/// Ayın devlet alımı kaydı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuyingReport {
    pub form: BuyForm,
    /// Teslim yeri (`Region::index`).
    pub delivery: usize,
    /// Eğitimden sonra alıma kalan aylık para.
    pub money: u64,
    pub budgets: Vec<GoodBudget>,
    pub lines: Vec<BuyLine>,
    /// Bu ay ihale yapıldıysa yeni sözleşmeler.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tendered: Vec<Contract>,
}

impl BuyingReport {
    /// Ayın alım harcaması: teslim edilenlerin bedeli.
    pub fn spent(&self) -> Option<u64> {
        (self.lines.iter()).try_fold(0_u64, |sum, l| sum.checked_add(l.cost()?))
    }
}

/// Ayın siparişi (ay başı): kayıt (teslimler sıfır) ve gelecek ayın defteri.
#[derive(Debug, Clone)]
pub(crate) struct Orders {
    pub report: BuyingReport,
    pub book: Book,
}

impl Orders {
    /// Mallara ayrılan para (primden önce düşülür).
    pub(crate) fn committed(&self) -> Result<u64, CompanyError> {
        (self.report.budgets.iter()).try_fold(0, |sum, b| add(sum, b.budget))
    }

    /// `region` bölgesinin `good` malına bu ayki satırı (en çok bir tane).
    pub(crate) fn line(&self, region: usize, good: Kind) -> Result<Option<BuyLine>, CompanyError> {
        let mut found =
            (self.report.lines.iter()).filter(|l| l.region == Some(region) && l.good == good);
        match (found.next(), found.next()) {
            (line, None) => Ok(line.copied()),
            _ => Err(CompanyError::Inconsistent(
                "devlet alımı: bir maldan iki satır",
            )),
        }
    }

    /// Ay sonu: yurt içi satırların teslimi bölgelerin satışlarından
    /// (`sales`, bölge sırasıyla); yurt dışı satırlar istendiği gibi alınmıştır.
    /// Her satış bir siparişe, her sipariş en çok bir satışa karşılık gelmeli.
    pub(crate) fn settle(&self, sales: &[&[BuyLine]; N]) -> Result<BuyingReport, CompanyError> {
        let wrong = CompanyError::Inconsistent("devlet alımı: siparişsiz ya da yanlış satış");
        let mut matched = 0;
        let mut lines = Vec::with_capacity(self.report.lines.len());
        for line in &self.report.lines {
            let Some(region) = line.region else {
                lines.push(*line);
                continue;
            };
            let sale =
                (sales.get(region).copied().unwrap_or(&[]).iter()).find(|s| s.good == line.good);
            let units = match sale {
                Some(s)
                    if (s.region, s.wanted, s.price, s.freight)
                        == (line.region, line.wanted, line.price, line.freight)
                        && s.units <= s.wanted =>
                {
                    matched += 1;
                    s.units
                }
                Some(_) => return Err(wrong),
                None => 0,
            };
            lines.push(BuyLine { units, ..*line });
        }
        if matched != sales.iter().map(|s| s.len()).sum::<usize>() {
            return Err(wrong);
        }
        Ok(BuyingReport {
            lines,
            ..self.report.clone()
        })
    }
}

/// Devletin bu tesisten alımı: hane ve tesis alıcılarından sonra artan stoktan,
/// diğer alıcıların talebinin `spare_bps`'i yedek kalarak. `(demand, sold)`,
/// diğer alıcıların talebi ve aldığıdır.
pub(crate) fn sell(
    line: &BuyLine,
    stock: u64,
    (demand, sold): (u64, u64),
    spare_bps: u32,
) -> Result<BuyLine, CompanyError> {
    let left =
        (stock.checked_sub(sold)).ok_or(CompanyError::Inconsistent("satış stoktan fazla"))?;
    let free = left.saturating_sub(share(demand, spare_bps)?);
    Ok(BuyLine {
        units: line.wanted.min(free),
        ..*line
    })
}

impl Buying {
    /// Kural: pazardan alım ya da ihale (ikisi birden doğrulamada reddedilir).
    pub(crate) fn new(
        purchases: Option<&Purchases>,
        tenders: Option<&Tenders>,
        kind_of: impl Fn(&str) -> Option<Kind>,
    ) -> Result<Option<Self>, CompanyError> {
        let (form, delivery, goods) = match (purchases, tenders) {
            (Some(p), None) => (
                Form::Market {
                    domestic_only: p.domestic_only,
                },
                p.delivery,
                &p.goods,
            ),
            (None, Some(t)) => (Form::Tender { bid_bps: t.bid_bps }, t.delivery, &t.goods),
            (None, None) => return Ok(None),
            (Some(_), Some(_)) => {
                return Err(CompanyError::InvalidRules("devlet alımı: tek biçim"));
            }
        };
        let goods = (goods.iter())
            .map(|g| {
                let kind =
                    kind_of(&g.good).ok_or(CompanyError::InvalidRules("devlet alımı: mal"))?;
                Ok((kind, g.share_bps))
            })
            .collect::<Result<_, CompanyError>>()?;
        Ok(Some(Self {
            form,
            delivery,
            goods,
        }))
    }

    /// Alınan mallar, veri sırasıyla.
    pub(crate) fn goods(&self) -> impl Iterator<Item = Kind> + '_ {
        self.goods.iter().map(|(k, _)| *k)
    }

    /// Yurt dışından alabilir mi?
    pub(crate) const fn imports(&self) -> bool {
        matches!(
            self.form,
            Form::Market {
                domestic_only: false
            }
        )
    }

    /// Bu ayın teslim yeri: sabit bölge; ya da yıl başında (ve ilk ayda) en çok
    /// işsizi olan bölge, eşitlikte `(tohum, ay, bölge)` kurası.
    pub(crate) fn delivery(
        &self,
        book: &Book,
        unemployed: &[u64; N],
        (seed, month, is_new_year): (u64, u32, bool),
    ) -> usize {
        match (self.delivery, book.delivery) {
            (Delivery::Region(region), _) => region.index(),
            (Delivery::Unemployed, Some(kept)) if !is_new_year => kept,
            (Delivery::Unemployed, _) => (0..N)
                .min_by_key(|r| (std::cmp::Reverse(unemployed[*r]), lot(seed, month, *r, 0)))
                .unwrap_or(0),
        }
    }

    /// Ay başı sipariş. `money`, eğitimden kalan aylık tavan; `sellers` mal
    /// başına (`goods` sırasıyla) açık yerli satıcılar; `abroad` mal başına
    /// teslim yerine gümrüksüz en ucuz dış varış (yurt dışından alım
    /// kapalıysa okunmaz). İhale ayında (`is_new_year`) yeni sözleşmeler.
    pub(crate) fn orders(
        &self,
        book: &Book,
        (money, delivery): (u64, usize),
        (sellers, abroad): (&[Vec<Seller>], &[Option<u64>]),
        (seed, month, is_new_year): (u64, u32, bool),
    ) -> Result<Orders, CompanyError> {
        let draw = (seed, month);
        let (form, budgets, lines, tendered, contracts) = match self.form {
            Form::Market { domestic_only } => {
                let (budgets, lines) =
                    self.market(money, (sellers, abroad), domestic_only, draw)?;
                (BuyForm::Market, budgets, lines, Vec::new(), Vec::new())
            }
            Form::Tender { bid_bps } => {
                let tendered = if is_new_year {
                    self.tender(money, sellers, bid_bps, draw)?
                } else {
                    Vec::new()
                };
                let running = if is_new_year {
                    &tendered
                } else {
                    &book.contracts
                };
                let (budgets, lines) = self.contract_lines(running, money)?;
                let contracts = age(running);
                (BuyForm::Tender, budgets, lines, tendered, contracts)
            }
        };
        Ok(Orders {
            report: BuyingReport {
                form,
                delivery,
                money,
                budgets,
                lines,
                tendered,
            },
            book: Book {
                delivery: Some(delivery),
                contracts,
            },
        })
    }

    /// Pazardan alım: mal başına en ucuz varış fiyatlı satıcıdan bütçenin
    /// aldığı kadar istek.
    fn market(
        &self,
        money: u64,
        (sellers, abroad): (&[Vec<Seller>], &[Option<u64>]),
        domestic_only: bool,
        (seed, month): (u64, u32),
    ) -> Result<(Vec<GoodBudget>, Vec<BuyLine>), CompanyError> {
        let (mut budgets, mut lines) = (Vec::new(), Vec::new());
        for (at, (good, share_bps)) in self.goods.iter().enumerate() {
            let budget = ratio(money, u64::from(*share_bps), u64::from(BPS))?;
            budgets.push(GoodBudget {
                good: *good,
                budget,
            });
            let home = cheapest(
                sellers.get(at).map_or(&[][..], Vec::as_slice),
                *good,
                (seed, month),
            )?;
            let outside = abroad.get(at).copied().flatten().filter(|_| !domestic_only);
            let line = match (home, outside) {
                (Some(s), Some(o)) if o < s.landed()? => imported(*good, budget, o),
                (None, Some(o)) => imported(*good, budget, o),
                (Some(s), _) => {
                    let wanted = budget.checked_div(s.landed()?).unwrap_or(0);
                    BuyLine {
                        good: *good,
                        region: Some(s.region),
                        wanted,
                        units: 0,
                        price: s.price,
                        freight: s.freight,
                        unfunded: 0,
                    }
                }
                (None, None) => continue,
            };
            if line.wanted > 0 {
                lines.push(line);
            }
        }
        Ok((budgets, lines))
    }

    /// İhale: mal başına aylık para `money × pay`; teklifler en ucuz varıştan
    /// (eşitlikte kura) paranın yettiği kadar, her teklif en çok tesisin
    /// beklenen talebinin `bid_bps`'i.
    fn tender(
        &self,
        money: u64,
        sellers: &[Vec<Seller>],
        bid_bps: u32,
        (seed, month): (u64, u32),
    ) -> Result<Vec<Contract>, CompanyError> {
        let mut out = Vec::new();
        for (at, (good, share_bps)) in self.goods.iter().enumerate() {
            let mut left = ratio(money, u64::from(*share_bps), u64::from(BPS))?;
            let bids = sellers.get(at).map_or(&[][..], Vec::as_slice);
            let mut keyed = Vec::with_capacity(bids.len());
            for s in bids {
                keyed.push(((s.landed()?, lot(seed, month, s.region, good.number())), *s));
            }
            keyed.sort_by_key(|(key, _)| *key);
            for ((landed, _), s) in keyed {
                let cap = share(s.expected, bid_bps)?;
                let units = cap.min(left.checked_div(landed).unwrap_or(0));
                if units == 0 {
                    continue;
                }
                left -= mul(units, landed)?;
                out.push(Contract {
                    good: *good,
                    region: s.region,
                    units,
                    price: s.price,
                    freight: s.freight,
                    months_left: CONTRACT_MONTHS,
                });
            }
        }
        Ok(out)
    }

    /// Süren sözleşmelerin bu ayki satırları: hepsinin bedeli `money`'yi aşarsa
    /// her dilim aynı oranda kesilir (aşağı yuvarlanmış).
    fn contract_lines(
        &self,
        contracts: &[Contract],
        money: u64,
    ) -> Result<(Vec<GoodBudget>, Vec<BuyLine>), CompanyError> {
        let mut commit = 0;
        for c in contracts {
            commit = add(commit, mul(c.units, add(c.price, c.freight)?)?)?;
        }
        let mut lines = Vec::with_capacity(contracts.len());
        for c in contracts {
            let wanted = if commit > money {
                ratio(c.units, money, commit)?
            } else {
                c.units
            };
            lines.push(BuyLine {
                good: c.good,
                region: Some(c.region),
                wanted,
                units: 0,
                price: c.price,
                freight: c.freight,
                unfunded: c.units - wanted,
            });
        }
        let mut budgets = Vec::with_capacity(self.goods.len());
        for (good, _) in &self.goods {
            let mut budget = 0;
            for l in lines.iter().filter(|l| l.good == *good) {
                budget = add(budget, mul(l.wanted, add(l.price, l.freight)?)?)?;
            }
            budgets.push(GoodBudget {
                good: *good,
                budget,
            });
        }
        Ok((budgets, lines))
    }
}

/// Yurt dışından alım satırı: gümrüksüz varışla, istendiği anda alınmış.
fn imported(good: Kind, budget: u64, landed: u64) -> BuyLine {
    let wanted = budget.checked_div(landed).unwrap_or(0);
    BuyLine {
        good,
        region: None,
        wanted,
        units: wanted,
        price: landed,
        freight: 0,
        unfunded: 0,
    }
}

/// En ucuz varış fiyatlı satıcı; eşitlikte `(tohum, ay, bölge, mal)` kurası.
fn cheapest(
    sellers: &[Seller],
    good: Kind,
    (seed, month): (u64, u32),
) -> Result<Option<Seller>, CompanyError> {
    let mut best: Option<((u64, u64), Seller)> = None;
    for s in sellers {
        let key = (s.landed()?, lot(seed, month, s.region, good.number()));
        if best.is_none_or(|(k, _)| key < k) {
            best = Some((key, *s));
        }
    }
    Ok(best.map(|(_, s)| s))
}

/// Bir ay geçer: süre azalır, biten sözleşme düşer.
fn age(contracts: &[Contract]) -> Vec<Contract> {
    (contracts.iter())
        .filter(|c| c.months_left > 1)
        .map(|c| Contract {
            months_left: c.months_left - 1,
            ..*c
        })
        .collect()
}

/// Eşitliği bozan kura: yalnız tohuma, aya, bölgeye ve mala bağlı.
fn lot(seed: u64, month: u32, region: usize, good: u64) -> u64 {
    let region = u64::try_from(region).unwrap_or(u64::MAX);
    [u64::from(month), region, good]
        .into_iter()
        .fold(crate::choose::mix(seed ^ SALT), |acc, part| {
            crate::choose::mix(acc ^ part)
        })
}

#[cfg(test)]
mod tests;
