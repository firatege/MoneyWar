//! Firmaların ayı (`Simulation::settle`, `world.rs`'ten ayrıldı): defterlerin
//! ayın büyüme ve küçülmesine uyması, kâr payları, sermaye çağrısı ve zarar
//! paylaşımı. Girişim kuralı (`venture`) varken kaldırma önce en yeni
//! kohortlardan yapılır ve kâr payı yalnız çalışan seviyelere bölünür
//! (`venture::vintage`); kural yokken defterler bugünkü gibidir.

use moneywar_society::Region;

use super::{Settled, Simulation, World};
use crate::{
    CompanyError,
    company::Local,
    firm::{self, Owners, Reports},
    state,
    venture::vintage,
    world::try_regions,
};

const N: usize = Region::COUNT;

impl Simulation {
    /// Firmaların ayı: kâr payları, dönen yapım paraları ve sahiplerin ödemeleri.
    /// Kâr payları `working` defterleriyle bölünür (girişim kuralı yokken
    /// `paying`, `firm::paying_ledgers`); zarar payı ve sermaye çağrısı `paying`
    /// ile. `owners` bu ayın boyuna uymuş defterlerdir; `reports`, bütün
    /// tesislerin kayıtlarıdır.
    pub(super) fn settle(
        &self,
        world: &World,
        (locals, limits): ([Local; Region::COUNT], (u64, u64)),
        reports: Reports,
        month: u32,
    ) -> Result<(Settled, Reports), CompanyError> {
        // Biten yapımlar ve kaldırılan seviyeler, firma hesabından önce deftere işlenir.
        let legacy = firm::resized(&world.owners, (&reports, &locals))?;
        firm::check_ledgers((&world.owners, &legacy), (&reports, &locals), month)?;
        let owners = &self.relabelled(world, legacy, (&reports, &locals), month)?;
        let paying = &firm::paying_ledgers(&world.owners, owners, &reports)?;
        let working = &self.working(world, paying, (&reports, &locals))?;
        let funds = world.firms.as_slice();
        let pays = firm::pays(&reports, &firm::kinds(&locals))?;
        let (firms, firm_reports, unpaid) = match &self.firms {
            Some(rules) => firm::settle(funds, working, &pays, rules)?,
            None => (
                Vec::new(),
                Vec::new(),
                pays.each_ref().map(|r| vec![0; r.len()]),
            ),
        };
        let rules = self.firms.as_ref();
        firm::check(
            funds,
            working,
            (&pays, &unpaid),
            &firm_reports,
            rules,
            month,
        )?;
        let before = reports.clone();
        let (locals, reports) = firm::retain(locals, reports, &unpaid)?;
        let reports = state::public::with_payouts(reports, (working, &before))?;
        if !state::public::are_payouts_right(working, (&before, &reports)) {
            return Err(CompanyError::BooksBroken {
                region: "devlet",
                month,
                book: "kamu kâr payı",
            });
        }
        let paid = (paying, (world, limits), month);
        let ((locals, firms, firm_reports), reports) =
            self.pay_owners((locals, firms, firm_reports), reports, paid)?;
        Ok(((locals, firms, firm_reports, owners.clone()), reports))
    }

    /// Kaldırılan seviyeler önce en yeni kohortlardan (`vintage::relabel`);
    /// bağımsız denetimiyle (`vintage::is_relabel_right`). Kural yoksa aynı defter.
    fn relabelled(
        &self,
        world: &World,
        legacy: Owners,
        (reports, locals): (&Reports, &[Local; N]),
        month: u32,
    ) -> Result<Owners, CompanyError> {
        if self.rules[0].common.ventures.is_none() || world.ventures.cohorts.is_empty() {
            return Ok(legacy);
        }
        try_regions(|region| {
            let i = region.index();
            (locals[i].facilities().enumerate())
                .map(|(at, plant)| {
                    let (was, now) = (pair(&world.owners, i, at)?, pair(&legacy, i, at)?);
                    let lp = plant.company.level_places.max(1);
                    let closed = (reports[i].get(at).map(|c| c.closed_places / lp))
                        .and_then(|c| u32::try_from(c).ok())
                        .ok_or(CompanyError::Inconsistent("yaş sırası: kayıt"))?;
                    let cohorts = world.ventures.cohorts_at(i, at);
                    let next = vintage::relabel(was, now, &cohorts, closed)?;
                    if !vintage::is_relabel_right(was, (now, &next), &cohorts, closed) {
                        return Err(CompanyError::BooksBroken {
                            region: "firmalar",
                            month,
                            book: "yaş sırası",
                        });
                    }
                    Ok(next)
                })
                .collect()
        })
    }

    /// Kâr payının bölündüğü defterler: boş kalan en yeni kohort seviyeleri
    /// düşülmüş (`vintage::working`). Kural yoksa `paying`.
    fn working(
        &self,
        world: &World,
        paying: &Owners,
        (reports, locals): (&Reports, &[Local; N]),
    ) -> Result<Owners, CompanyError> {
        if self.rules[0].common.ventures.is_none() || world.ventures.cohorts.is_empty() {
            return Ok(paying.clone());
        }
        try_regions(|region| {
            let i = region.index();
            (locals[i].facilities().enumerate())
                .map(|(at, plant)| {
                    let held = pair(paying, i, at)?;
                    let c = reports[i]
                        .get(at)
                        .ok_or(CompanyError::Inconsistent("yaş sırası"))?;
                    let lp = plant.company.level_places.max(1);
                    let closed = u32::try_from(c.closed_places / lp).unwrap_or(u32::MAX);
                    let (cohorts, _) = vintage::trim(&world.ventures.cohorts_at(i, at), closed);
                    let w = vintage::working_levels(held.total(), c.jobs, lp);
                    vintage::working(held, &vintage::fit(&cohorts, held), w)
                })
                .collect()
        })
    }
}

fn pair(owners: &Owners, region: usize, at: usize) -> Result<&crate::Holdings, CompanyError> {
    (owners.get(region).and_then(|r| r.get(at))).ok_or(CompanyError::Inconsistent("defter yok"))
}
