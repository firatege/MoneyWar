//! Devletin ayı (`Simulation::govern`): `world.rs`'ten ayrıldı.

use moneywar_society::{Region, StepReport};

use super::{Bought, Exports, Home, Simulation, World};
use crate::{
    CompanyError, FirmReport, ForeignReport, books,
    firm::Reports,
    math::add,
    state::{self, OwnerReport, Policy, Schools, Seen, StateReport},
};

impl Simulation {
    /// Devletin ayı: dışarı giden kâr payı ve vergisi, eğitim harcaması, hazine,
    /// gümrük incelemesi, hesabı (`books::check_state`). `paid`, bölgelerin
    /// kayıtlarından devletin bu ay verdiği, ortalama maaştaki devlet payı ve
    /// maaş alan genel işçiler (`homes`). Sahip geliri kuralı varsa oyundan
    /// çıkan kâr payı, vergiden sonra, bölgelerin hane hesabına yazılır
    /// (`state::owners`).
    pub(super) fn govern(
        &self,
        world: &World,
        (society, plants, firms): (&StepReport, &Reports, &[FirmReport]),
        (abroad, (backed, needs, short)): (Option<&ForeignReport>, Exports<'_>),
        (seen, (schools, paid), month): (&[Seen], (&Schools, &[Home; Region::COUNT]), u32),
        (public, bought): (state::public::PublicMonth<'_>, Bought),
    ) -> Result<(StateReport, Policy), CompanyError> {
        let out = state::outgoing(plants, firms)?;
        let dividend_tax = state::tax(out, self.government.tax_bps())?;
        let (import_tariffs, export_tariffs) =
            abroad.map_or((0, 0), |a| (a.import_tariffs, a.export_tariffs));
        let flows = state::public::flows(plants, public.purchases)?;
        let tariffs = add(import_tariffs, export_tariffs)?;
        let (from_firms, interest) = crate::failure::state_income(firms)?;
        let income = add(
            add(add(add(tariffs, dividend_tax)?, flows.0)?, flows.1)?,
            interest,
        )?;
        let routes = abroad.map_or(&[][..], |a| a.routes.as_slice());
        let premiums = state::premium_reports((&backed.0, &backed.1), routes)?;
        let paid_premiums = (premiums.iter()).try_fold(0, |sum, p| add(sum, p.paid))?;
        let buys = (bought.as_ref()).map_or(Some(0), |(b, _)| b.spent());
        let buys = buys.ok_or(CompanyError::Overflow)?;
        let spending = add(add(schools.spending()?, paid_premiums)?, buys)?;
        let outlay = crate::failure::state_outlay(plants, firms)?;
        let repaid = from_firms - interest;
        let pool = (add(add(add(world.treasury, income)?, flows.2)?, repaid)?
            .checked_sub(add(spending, outlay)?))
        .ok_or(CompanyError::Inconsistent("hazine eksiye düşer"))?;
        let (allowance, reserve) = schools.limits();
        let purchases = public.purchases;
        let (public, book) = state::public::settle(public, (pool, reserve), flows);
        let built = public.as_ref().and_then(|p| p.build).map_or(0, |b| b.cost);
        let closing =
            (pool.checked_sub(built)).ok_or(CompanyError::Inconsistent("kamu yatırımı"))?;
        let (policy, reviews) = self.government.next(&world.policy, seen, month)?;
        let policy = policy.with_public(book);
        let (buying, buy_book) = bought.unzip();
        let policy = match buy_book {
            Some(buy) => policy.with_buy(buy),
            None => policy,
        };
        let policy = if backed.0.is_empty() {
            policy
        } else {
            let mut need = vec![0; self.types.len()];
            for (good, amount) in needs {
                if let Some(slot) = need.get_mut(good.index()) {
                    *slot = *amount;
                }
            }
            policy.with_premium(need, short)
        };
        let given = (paid.iter().map(|h| h.1.checked_mul(h.2)))
            .collect::<Option<Vec<u64>>>()
            .and_then(|v| <[u64; Region::COUNT]>::try_from(v).ok())
            .ok_or(CompanyError::Overflow)?;
        let owners = self.owner_income(world, (out, dividend_tax), plants)?;
        let shares = owners.map_or([0; Region::COUNT], |o| o.1);
        let settled = schools.settle(&given, &shares)?;
        let report = StateReport {
            opening: world.treasury,
            import_tariffs,
            export_tariffs,
            dividend_tax,
            spending,
            closing,
            allowance,
            reserve,
            has_budget: self.government.has_budget(),
            independents_out: out.0,
            owners_out: out.1,
            school_gaps: state::school_gaps(society),
            schools: settled,
            education: schools.education(),
            reviews,
            premiums,
            public,
            buying,
            owner_income: owners.map(|o| o.0),
            firm_outlay: outlay,
            firm_income: from_firms,
        };
        let tax_bps = self.government.tax_bps();
        let deals = (routes, purchases, month);
        books::check_state(&report, (plants, firms), (tax_bps, paid), deals)?;
        let pool = owners.map_or(0, |o| o.0.closing);
        Ok((
            report,
            schools.close(policy, (income, society), (&settled, pool))?,
        ))
    }

    /// Sahip geliri (kural varsa): oyundan çıkan kâr payı, vergiden sonra,
    /// bölgelere dağıtılır; kural yoksa `None`.
    fn owner_income(
        &self,
        world: &World,
        ((independents, owners), tax): ((u64, u64), u64),
        plants: &Reports,
    ) -> Result<Option<(OwnerReport, [u64; Region::COUNT])>, CompanyError> {
        if !self.government.owner_income() {
            return Ok(None);
        }
        let net = (add(independents, owners)?.checked_sub(tax))
            .ok_or(CompanyError::Inconsistent("vergi dışarı gidenden büyük"))?;
        state::owners::share(world.policy.owner_pool(), net, plants).map(Some)
    }
}
