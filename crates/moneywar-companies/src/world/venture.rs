//! Ayın girişim adımı (`venture`; kural yokken hiçbir şey yapmaz): ayın bütün
//! hesapları kapandıktan sonra, ay sonunun kaydıyla. Sıra: kaldırılan
//! seviyelerin kohortlardan düşülmesi, zarar payı gecikmesi, batan firmaların
//! girişimlerinin iptali, biten girişimler, yeni girişimler (tahmin ya da
//! kaydedilmiş hamleler; kapıdan), tesis büyümesinin girişimli tesiste durması,
//! geçmiş; sonra bağımsız denetim (`check`).

use moneywar_society::Region;

use super::{Simulation, World};
use crate::{
    CompanyError, Firm, FirmReport, MonthReport, Plant,
    choose::draw,
    company::Local,
    firm::Owners,
    moves::{
        Move,
        venture_gate::{Terms, admit_ventures},
    },
    venture::{
        Book, Cancelled, Cause, Cohort, Removal, Venture, VentureReport, VentureRules,
        forecast::{self, Desk, Site},
        policy::{self, Mind},
        vintage,
    },
};

const N: usize = Region::COUNT;

/// Adımın elindekiler: bölgeler, defterler, firmalar, kayıt, kitap ve ayın
/// girişim kaydı.
pub(super) struct Open {
    pub locals: [Local; N],
    pub owners: Owners,
    pub firms: Vec<Firm>,
    pub report: MonthReport,
    pub book: Book,
    pub log: VentureReport,
}

pub(super) fn edit(
    locals: [Local; N],
    (region, at): (usize, usize),
    change: impl FnOnce(Plant) -> Plant,
) -> Result<[Local; N], CompanyError> {
    let mut change = Some(change);
    let mut out = Vec::with_capacity(N);
    for (r, local) in locals.into_iter().enumerate() {
        if r != region {
            out.push(local);
            continue;
        }
        let plants = (local.facilities().cloned().enumerate())
            .map(|(i, p)| match (i == at, change.take()) {
                (true, Some(f)) => f(p),
                (_, rest) => {
                    change = rest;
                    p
                }
            })
            .collect();
        out.push(local.with_facilities(plants)?);
    }
    out.try_into()
        .map_err(|_| CompanyError::Inconsistent("girişim: bölge"))
}

impl Simulation {
    /// Ayın girişim adımı; kural yoksa dünya ve kayıt aynen döner.
    pub(super) fn after_month(
        &self,
        world: &World,
        next: World,
        report: MonthReport,
    ) -> Result<(World, MonthReport), CompanyError> {
        let common = &self.rules[0].common;
        let Some(rules) = &common.ventures else {
            return Ok((next, report));
        };
        let month = report.society.month;
        let open = Open {
            locals: next.locals.clone(),
            owners: next.owners.clone(),
            firms: next.firms.clone(),
            report,
            book: world.ventures.clone(),
            log: VentureReport::default(),
        };
        let fallen = next.fallen.clone();
        let open = removals(open)?;
        let open = self.arrears(open, (&fallen, rules))?;
        let open = finish(open, (&fallen, self.seed(), month))?;
        let open = self.commit(open, (rules, &next.credit), month)?;
        let open = record(block(open)?);
        let locals = self.refresh(open.locals.clone(), &open.owners)?;
        let done = Open { locals, ..open };
        super::venture_check::check_ventures((world, &next), &done, month)?;
        let Open {
            locals,
            owners,
            firms,
            mut report,
            book,
            log,
        } = done;
        report.ventures = log;
        let world = World {
            locals,
            owners,
            firms,
            ventures: book,
            ..next
        };
        Ok((world, report))
    }

    fn seed(&self) -> u64 {
        self.firms.as_ref().and_then(|f| f.tie_seed).unwrap_or(0)
    }
}

/// Tesisin bu ay kaldırdığı seviyeler kohortlardan (en yeniden) düşer; kohortlar
/// sahiplerinin defterdeki seviyelerine sığdırılır. Kaldırmalar sebebiyle
/// yazılır: durmuş tesis `beaten`, boş kalan `idle_vintage`.
fn removals(mut open: Open) -> Result<Open, CompanyError> {
    let mut cohorts: Vec<Cohort> = Vec::new();
    for region in 0..N {
        let facilities = &open.report.facilities[region];
        for (at, plant) in open.locals[region].facilities().enumerate() {
            let at_plant = open.book.cohorts_at(region, at);
            let c = &facilities
                .get(at)
                .ok_or(CompanyError::Inconsistent("girişim: kayıt"))?
                .company;
            let lp = plant.company.level_places.max(1);
            let closed = u32::try_from(c.closed_places / lp).map_err(|_| CompanyError::Overflow)?;
            let (kept, lost) = vintage::trim(&at_plant, closed);
            let held = open.owners[region]
                .get(at)
                .ok_or(CompanyError::Inconsistent("girişim: defter"))?;
            cohorts.extend(vintage::fit(&kept, held));
            if closed > 0 {
                let stopped = c.staff == 0 && c.jobs == 0;
                open.log.removed.push(Removal {
                    region,
                    plant: at,
                    kind: plant.kind,
                    levels: closed,
                    vintage: lost.iter().map(|(_, k)| *k).sum(),
                    cause: if stopped {
                        Cause::Beaten
                    } else {
                        Cause::IdleVintage
                    },
                });
            }
        }
    }
    open.book.cohorts = cohorts;
    Ok(open)
}

/// Batan ya da ölü firmanın süren girişimleri iptal edilir (`owner_bankrupt`);
/// kalanların yapımı bir ay ilerler, bitenler tesise ve deftere geçer
/// (tesis kapanmışsa iptal, `beaten`). Aynı ay bitenlerin kohort sırası
/// tohumlu kurayla.
fn finish(
    mut open: Open,
    (fallen, seed, month): (&[Option<u32>], u64, u32),
) -> Result<Open, CompanyError> {
    let dead = |f: usize| {
        open.report.firms.get(f).is_some_and(|b| b.failure.bankrupt)
            || fallen.get(f).copied().flatten().is_some()
    };
    let (gone, alive): (Vec<Venture>, Vec<Venture>) = std::mem::take(&mut open.book.ventures)
        .into_iter()
        .partition(|v| dead(v.firm));
    for venture in gone {
        let cause = Cause::OwnerBankrupt;
        open.log.cancelled.push(Cancelled { venture, cause });
    }
    let (mut due, running): (Vec<Venture>, Vec<Venture>) = (alive.into_iter())
        .map(|v| Venture {
            left: v.left.saturating_sub(1),
            ..v
        })
        .partition(|v| v.left == 0);
    due.sort_by_key(|v| draw(seed, month, (v.firm, v.region, v.kind)));
    open.book.ventures = running;
    for v in due {
        let plant = open.locals[v.region].facility(v.plant);
        if plant.is_none_or(|p| p.company.capacity == 0 || p.kind != v.kind) {
            let cause = Cause::Beaten;
            open.log.cancelled.push(Cancelled { venture: v, cause });
            continue;
        }
        let places = v.places;
        open.locals = edit(open.locals, (v.region, v.plant), |p| Plant {
            company: crate::Company {
                capacity: p.company.capacity.saturating_add(places),
                ..p.company
            },
            ..p
        })?;
        let held = open.owners[v.region]
            .get(v.plant)
            .ok_or(CompanyError::Inconsistent("girişim: defter"))?;
        let grown = held.grown(Some(v.firm), v.levels)?;
        open.owners[v.region][v.plant] = grown;
        open.book.cohorts.push(Cohort {
            region: v.region,
            plant: v.plant,
            firm: v.firm,
            levels: v.levels,
            month,
        });
        open.log.completed.push(v);
    }
    Ok(open)
}

/// Girişimli tesis kendi büyümez: süren girişimi olan tesisin büyüme isteği
/// silinir (tesis yapımları görür; aynı açığa iki kez kurulmaz).
fn block(mut open: Open) -> Result<Open, CompanyError> {
    let mut at: Vec<(usize, usize)> = open
        .book
        .ventures
        .iter()
        .map(|v| (v.region, v.plant))
        .collect();
    at.sort_unstable();
    at.dedup();
    for place in at {
        open.locals = edit(open.locals, place, |p| Plant {
            company: crate::Company {
                wanted: None,
                ..p.company
            },
            ..p
        })?;
    }
    Ok(open)
}

/// Tahminin geçmişi: tesis başına talep (son 13 ay), firma başına zarar payı
/// (son 12 ay; ödenen ve ödenemeyen), en yeni başta. Süren girişimler kayda.
fn record(mut open: Open) -> Open {
    for region in 0..N {
        let rows = &open.report.facilities[region];
        let mut next = Vec::with_capacity(rows.len());
        for (at, row) in rows.iter().enumerate() {
            let old = open.book.demand[region]
                .get(at)
                .map_or(&[][..], Vec::as_slice);
            let mut h = vec![row.company.demand];
            h.extend(old.iter().copied().take(12));
            next.push(h);
        }
        open.book.demand[region] = next;
    }
    let losses = (open.report.firms.iter().enumerate())
        .map(|(f, b)| {
            let old = open.book.losses.get(f).map_or(&[][..], Vec::as_slice);
            let now = b.failure.loss.saturating_add(b.failure.debt);
            std::iter::once(now)
                .chain(old.iter().copied().take(11))
                .collect()
        })
        .collect();
    open.book.losses = losses;
    open.log.running.clone_from(&open.book.ventures);
    open
}

/// Firmanın nakit kuralı masası.
fn desk(
    f: usize,
    open: &Open,
    (sites, credit, rules): (&[Site], &crate::credit::Ledger, &crate::FirmRules),
) -> Desk {
    let book = open.report.firms.get(f);
    let alive = book.is_some_and(|b| !b.failure.bankrupt);
    let fund = open.firms.get(f).map_or(0, |x| x.fund);
    Desk {
        alive,
        fund,
        spendable: rules.spendable(f, fund),
        installments: (credit.accounts.get(f))
            .and_then(|a| a.due().ok())
            .unwrap_or(0),
        worst_loss: (open.book.losses.get(f))
            .and_then(|l| l.iter().max().copied())
            .unwrap_or(0),
        spend_share: forecast::spend_share(f, (&open.owners, sites), &open.book),
    }
}

/// Ayın yeni girişimleri, firma sırasıyla: yerleşik politika (`propose`) ya da
/// kaydedilmiş hamleler (`Script`); hepsi kapıdan geçer, parası kasadan çıkar.
impl Simulation {
    fn commit(
        &self,
        mut open: Open,
        (rules, ledger): (&VentureRules, &crate::credit::Ledger),
        month: u32,
    ) -> Result<Open, CompanyError> {
        let common = &self.rules[0].common;
        let firm_rules = self
            .firms
            .as_ref()
            .ok_or(CompanyError::Inconsistent("girişim: firma"))?;
        let deals =
            (firm_rules.deals.as_ref()).ok_or(CompanyError::Inconsistent("girişim: işlem"))?;
        let chain = crate::venture::basket_chain(&self.types, common);
        let m = forecast::Month {
            locals: &open.locals,
            owners: &open.owners,
            report: &open.report,
            book: &open.book,
            freights: &self.freights,
            chain: &chain,
        };
        let sites = forecast::sites(&m);
        let desks: Vec<Desk> = (0..open.firms.len())
            .map(|f| desk(f, &open, (&sites, ledger, firm_rules)))
            .collect();
        let limit = |f: usize, s: &Site| {
            let own = firm_rules.limits(deals, f).0;
            if s.chain {
                own.min(rules.careful_payback_months)
            } else {
                own
            }
        };
        let terms = Terms {
            month,
            sites: &sites,
            desks: &desks,
            build_months: rules.build_months,
            margin_bps: common.normal_margin_bps,
            limit: &limit,
        };
        let chosen = match &self.script {
            Some(script) => (script.month(month).iter())
                .filter_map(|m| match m {
                    Move::Venture(v) => Some(v.clone()),
                    _ => None,
                })
                .collect(),
            None => self.propose_all(&open, (rules, &terms))?,
        };
        admit_ventures(&chosen, &terms)
            .map_err(|_| CompanyError::Inconsistent("kapı: girişim reddedildi"))?;
        for v in &chosen {
            pay(&mut open, v)?;
        }
        open.book.ventures.extend(chosen.iter().cloned());
        open.report
            .moves
            .extend(chosen.iter().cloned().map(Move::Venture));
        open.log.committed = chosen;
        Ok(open)
    }

    fn propose_all(
        &self,
        open: &Open,
        (rules, terms): (&VentureRules, &Terms<'_>),
    ) -> Result<Vec<Venture>, CompanyError> {
        let common = &self.rules[0].common;
        let tastes = crate::character::tastes(common)?;
        let names = self.firms.as_ref().and_then(|f| f.characters.as_ref());
        let mut all: Vec<Venture> = Vec::new();
        for firm in 0..open.firms.len() {
            if !terms.desks.get(firm).is_some_and(|d| d.alive) {
                continue;
            }
            let name = names.and_then(|c| c.get(firm)).map(|c| c.name.as_str());
            let mind = Mind {
                plain: rules.forecast(name, false),
                careful: rules.forecast(name, true),
                taste: tastes.of(firm),
                seed: self.seed(),
            };
            let mine = policy::propose(firm, &mind, (&open.book, terms), &all);
            all.extend(mine);
        }
        Ok(all)
    }
}

/// Girişimin bedeli kasadan çıkar; kayıtta kurdurma parası (`invested`) ve
/// adımı (`projects`) olarak yazılır.
fn pay(open: &mut Open, v: &Venture) -> Result<(), CompanyError> {
    let firm = open
        .firms
        .get_mut(v.firm)
        .ok_or(CompanyError::Inconsistent("girişim: firma"))?;
    firm.fund =
        (firm.fund.checked_sub(v.cost)).ok_or(CompanyError::Inconsistent("girişim: kasa"))?;
    let book: &mut FirmReport = open
        .report
        .firms
        .get_mut(v.firm)
        .ok_or(CompanyError::Inconsistent("girişim: kayıt"))?;
    book.closing = firm.fund;
    book.invested = book
        .invested
        .checked_add(v.cost)
        .ok_or(CompanyError::Overflow)?;
    book.projects = book.projects.checked_add(1).ok_or(CompanyError::Overflow)?;
    Ok(())
}

impl World {
    /// Girişimle biten seviyelerin kohortları, eskiden yeniye (kural yokken boş).
    pub fn venture_cohorts(&self) -> &[crate::Cohort] {
        &self.ventures.cohorts
    }
}
