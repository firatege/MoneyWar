//! Firmaların ayın işleri (`Simulation::deal`, `world.rs`'ten ayrıldı): gözlem,
//! politika ya da emir, çözücü ve tek kapı (`moves`), sonra satın almaların ve
//! kurdurmaların bağımsız denetimleri.

use moneywar_society::Region;

use super::{Dealt, Settled, Simulation};
use crate::{
    Build, CompanyError,
    choose::{self, Site},
    firm, found, growth,
    moves::{self, CharacterPolicy, Observation, Orders, Terms, gate},
    purchase::{self, Selling},
    report::Ties,
};

const N: usize = Region::COUNT;

impl Simulation {
    /// Aynı simülasyon, firmaların kapı hamleleri yerleşik politika yerine
    /// `script`'ten gelerek (kaydedilmiş bir oyunu yeniden oynatmak için).
    #[cfg(test)]
    pub(crate) fn replaying(self, script: moves::Script) -> Self {
        Self {
            script: Some(script),
            ..self
        }
    }

    /// Firmaların bu ayki satın alma ve kurdurma kararları; kural yoksa hiçbir
    /// şey değişmez. Her karar kapıdan (`gate::admit`) geçer ve karar kodundan
    /// bağımsız olarak yeniden kurulur.
    pub(super) fn deal(
        &self,
        (locals, firms, reports, owners): &Settled,
        (sites, prospects, selling): (&[Site; N], &found::Prospects, &Selling),
        month: u32,
    ) -> Result<Dealt, CompanyError> {
        let food = &self.rules[0].common;
        let rules = self.firms.as_ref();
        let (Some(firm_rules), Some(deals)) = (rules, rules.and_then(|r| r.deals.as_ref())) else {
            let settled = (
                locals.clone(),
                firms.clone(),
                reports.clone(),
                owners.clone(),
            );
            let none = (Vec::new(), Vec::new());
            return Ok((settled, Vec::new(), none, Ties::default()));
        };
        let books = self.books(locals)?;
        let kinds = firm::kinds(locals);
        let step = food.capacity_step_bps;
        let purchases = match &firm_rules.purchase {
            Some(buying) => {
                let rules = (firm_rules, deals, buying);
                let at = (step, month);
                purchase::offers((firms, owners, selling), (sites, &books), rules, at)?
            }
            None => Vec::new(),
        };
        let building = (firm_rules, deals, food.build_months);
        // Girişim kuralında firmalar tesisin istediği adıma para vermez (§4.1).
        let builds = match food.ventures {
            Some(_) => Vec::new(),
            None => growth::offers((firms, owners), sites, building)?,
        };
        let founds = found::offers(firms, (prospects, locals), building)?;
        let seen = Observation {
            month,
            firms,
            owners,
            kinds: &kinds,
            neighbors: self.trade.as_ref().map_or(&[][..], |t| &t.neighbors),
            tie_seed: firm_rules.tie_seed,
            offers: moves::offered(&purchases, &builds, &founds),
        };
        let tastes = crate::character::tastes(food)?;
        let (chosen, ties) = match &self.script {
            Some(script) => choose::select(
                &Orders {
                    moves: script.month(month),
                },
                &seen,
            ),
            None => choose::select(&CharacterPolicy { tastes: &tastes }, &seen),
        };
        let terms = Terms::new(firm_rules, deals, locals);
        gate::admit(&chosen, (&seen, &terms))
            .map_err(|_| CompanyError::Inconsistent("kapı: hamle reddedildi"))?;
        let (funds, books_after) = gate::apply((firms, reports), &chosen)?;
        let (bought, built) = gate::split(&chosen);
        let deals_of = (bought.as_slice(), built.as_slice());
        choose::check((firms, &funds), (reports, &books_after), deals_of, month)?;
        let is_founding = |b: &Build| {
            prospects[b.region]
                .get(b.plant)
                .is_some_and(Option::is_some)
        };
        let (taken, built): (Vec<Build>, Vec<Build>) = built.into_iter().partition(is_founding);
        let after = purchase::apply(owners, &bought)?;
        if let Some(buying) = &firm_rules.purchase {
            let rules = ((firm_rules, deals, buying), step);
            purchase::check(
                (owners, &after, selling),
                (sites, &books),
                (firms, &bought),
                rules,
                month,
            )?;
        } else if !bought.is_empty() {
            return Err(CompanyError::Inconsistent("satın alma kuralı yok"));
        }
        let given = growth::grants(owners, &built);
        let locals = firm::give(locals.clone(), &given)?;
        let placed = locals
            .each_ref()
            .map(|l| l.facilities().map(|p| p.company.grant).collect());
        growth::check(
            owners,
            (sites, &placed),
            (firms, &built),
            (building, (step, food.market_price.is_some())),
            month,
        )?;
        Ok((
            (locals, funds, books_after, after),
            bought,
            (built, taken),
            ties,
        ))
    }
}
