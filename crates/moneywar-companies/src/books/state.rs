//! Hazinenin hesabı (`docs/state-plan.md` §2.4): dışarı giden kâr payları tesis
//! ve firma kayıtlarından yeniden hesaplanır, vergi oranından; hazine ay sonu =
//! ay başı + gümrük + vergi − harcama; harcama (eğitim + ihracat primi) yalnız
//! eldeki paradan, ayın tavanını aşmadan, kasada kalacak paranın altına
//! inmeden; her bölgenin eğitim bedeli o bölgenin hanelerine verilen paraya
//! eşit; her malın primi primli ihraç gönderilerinin toplamı ve bütçesinin
//! içinde. Kamu tesisleri (§3.3): kamu kâr payı, özelleştirme bedeli ve dönen
//! yapım parası hazineye girer; yatırım havuzdan, kasada kalacak paranın altına
//! inmeden. Devlet alımı (§6.11): bedel teslim edilenin fiyat + taşımasıdır,
//! her mal kendi bütçesinin, hepsi eğitimden kalan paranın içinde; teslim
//! istenenden çok değil.

use crate::{
    CompanyError, CompanyReport, FirmReport, ForeignRoute, Purchase, math::BPS, state::StateReport,
    trade::Direction,
};

use moneywar_society::Region;

/// `state` kaydı tutuyor mu? `plants` ve `firms` ayın son kayıtlarıdır (kâr payı
/// dağıtıldıktan sonra); `to_homes`, bölge kayıtlarından devletin bu ay verdiği,
/// ortalama maaştaki devlet payı ve maaş alan genel işçiler.
pub(crate) fn check_state(
    r: &StateReport,
    (plants, firms): (&[Vec<CompanyReport>; Region::COUNT], &[FirmReport]),
    (tax_bps, to_homes): (u32, &[(u64, u64, u64); Region::COUNT]),
    (routes, purchases, month): (&[ForeignRoute], &[Purchase], u32),
) -> Result<(), CompanyError> {
    let broken = |book| CompanyError::BooksBroken {
        region: "devlet",
        month,
        book,
    };
    let wide = u128::from;
    let (public_in, sales, returned, built) =
        public_lines(r, (plants, purchases)).ok_or(broken("kamu tesisi"))?;
    let paid: u128 = plants.iter().flatten().map(|c| wide(c.payout)).sum();
    let taken: u128 = firms.iter().map(|f| wide(f.payouts)).sum::<u128>() + public_in;
    let owners: u128 = firms.iter().map(|f| wide(f.to_owner)).sum();
    if paid.checked_sub(taken) != Some(wide(r.independents_out)) || owners != wide(r.owners_out) {
        return Err(broken("dışarı giden kâr payı"));
    }
    let part = |amount: u64| wide(amount) * wide(u64::from(tax_bps)) / wide(u64::from(BPS));
    if wide(r.dividend_tax) != part(r.independents_out) + part(r.owners_out) {
        return Err(broken("kâr payı vergisi"));
    }
    let income =
        wide(r.import_tariffs) + wide(r.export_tariffs) + wide(r.dividend_tax) + public_in + sales;
    let held = wide(r.opening) + income + returned + wide(r.firm_income);
    let outlay = crate::failure::state_outlay(plants, firms).ok();
    let from_firms = crate::failure::state_income(firms).ok().map(|(all, _)| all);
    if outlay != Some(r.firm_outlay) || from_firms != Some(r.firm_income) {
        return Err(broken("firmalar için hazine"));
    }
    let out = wide(r.spending) + built + wide(r.firm_outlay);
    if out > held || wide(r.closing) != held - out {
        return Err(broken("hazine"));
    }
    if built > 0 && wide(r.closing) < wide(r.reserve) {
        return Err(broken("kamu yatırımı kasası"));
    }
    if !are_premiums_right(r, routes) {
        return Err(broken("ihracat primi"));
    }
    let premiums: u128 = r.premiums.iter().map(|p| wide(p.paid)).sum();
    let bought = buying_line(r).ok_or(broken("devlet alımı"))?;
    let spent = premiums + bought + r.schools.iter().map(|s| wide(s.spent)).sum::<u128>();
    let given = (r.schools.iter().zip(to_homes)).all(|(s, (pay, bonus, workers))| {
        let owed =
            i128::from(s.carried) + i128::from(s.spent) + i128::from(s.owners) - i128::from(s.paid);
        s.spent == *pay
            && wide(s.paid) == wide(*bonus) * wide(*workers)
            && owed == i128::from(s.owed)
    });
    if spent != wide(r.spending) || !given {
        return Err(broken("eğitim harcaması"));
    }
    if !check_owner_income(r, plants) {
        return Err(broken("sahip geliri"));
    }
    let is_kept = wide(r.opening) >= wide(r.spending) + wide(r.reserve);
    if r.spending > r.allowance || (r.spending > 0 && !is_kept) {
        return Err(broken("bütçe tavanı"));
    }
    Ok(())
}

/// Kamu satırları, tesis kayıtlarından ve satın almalardan: kamu kâr payı,
/// özelleştirme bedeli, dönen yapım parası ve yatırım. Kural yokken (kayıt
/// yok) hepsi sıfır olmalı. Tutmazsa `None`.
fn public_lines(
    r: &StateReport,
    (plants, purchases): (&[Vec<CompanyReport>; Region::COUNT], &[Purchase]),
) -> Option<(u128, u128, u128, u128)> {
    let wide = u128::from;
    let income: u128 = plants.iter().flatten().map(|c| wide(c.public_payout)).sum();
    let returned: u128 = plants
        .iter()
        .flatten()
        .map(|c| wide(c.public_returned))
        .sum();
    let sold = || purchases.iter().filter(|p| p.from_state);
    let sales: u128 = sold().map(|p| wide(p.price)).sum();
    let Some(p) = &r.public else {
        let is_none = income == 0 && returned == 0 && sold().next().is_none();
        return is_none.then_some((0, 0, 0, 0));
    };
    let is_sold_right = sold().all(|d| p.selling.contains(&(d.region, d.plant)))
        && sold().count() <= p.selling.len();
    let built = p.build.map_or(0, |b| wide(b.cost));
    let is_built_right = p.build.is_none_or(|b| b.cost > 0 && b.places > 0);
    (wide(p.income) == income
        && wide(p.sales) == sales
        && wide(p.returned) == returned
        && is_sold_right
        && is_built_right)
        .then_some((income, sales, returned, built))
}

/// Devlet alımının bedeli; kayıt yoksa sıfır. Tutmazsa `None`.
fn buying_line(r: &StateReport) -> Option<u128> {
    let Some(b) = &r.buying else {
        return Some(0);
    };
    let wide = u128::from;
    let cost = |l: &crate::state::BuyLine| wide(l.units) * (wide(l.price) + wide(l.freight));
    let is_good_right = b.budgets.iter().all(|g| {
        let of = b.lines.iter().filter(|l| l.good == g.good);
        of.map(cost).sum::<u128>() <= wide(g.budget)
    });
    let budgets: u128 = b.budgets.iter().map(|g| wide(g.budget)).sum();
    let spent: u128 = b.lines.iter().map(cost).sum();
    let is_line_right =
        (b.lines.iter()).all(|l| l.units <= l.wanted && b.budgets.iter().any(|g| g.good == l.good));
    (is_good_right && is_line_right && budgets <= wide(b.money) && spent == wide(b.spent()?))
        .then_some(spent)
}

/// Her malın primi o malın primli ihraç gönderilerinin toplamıdır ve bütçesini
/// aşmaz; kayıtta olmayan malın primli gönderisi yoktur.
fn are_premiums_right(r: &StateReport, routes: &[ForeignRoute]) -> bool {
    let backed = || (routes.iter()).filter(|x| x.direction == Direction::Export && x.premium > 0);
    let is_recorded = backed().all(|x| r.premiums.iter().any(|p| p.good == x.good));
    is_recorded
        && r.premiums.iter().all(|p| {
            let of = || backed().filter(|x| x.good == p.good);
            let units: u128 = of().map(|x| u128::from(x.units)).sum();
            let paid: u128 = of()
                .map(|x| u128::from(x.units) * u128::from(x.premium))
                .sum();
            units == u128::from(p.units) && paid == u128::from(p.paid) && p.paid <= p.budget
        })
}

/// Sahip geliri, `state::owners` kullanılmadan: ayın geliri dışarı giden kâr
/// payı − vergi; her bölgenin payı `⌊(ay başı + gelir) × ağırlık / toplam
/// ağırlık⌋`, ağırlık bölgenin tesislerinin kamu payı dışındaki kâr payı;
/// dağıtılan + kalan = ay başı + gelir. Kural yoksa hiçbir bölgeye yazılmaz.
pub(crate) fn check_owner_income(
    r: &StateReport,
    plants: &[Vec<CompanyReport>; Region::COUNT],
) -> bool {
    let wide = u128::from;
    let Some(o) = &r.owner_income else {
        return r.schools.iter().all(|s| s.owners == 0);
    };
    let weight = |list: &Vec<CompanyReport>| -> Option<u128> {
        let each = list.iter().map(|c| c.payout.checked_sub(c.public_payout));
        each.map(|w| w.map(wide)).sum()
    };
    let Some(weights) = plants.iter().map(weight).collect::<Option<Vec<u128>>>() else {
        return false;
    };
    let all: u128 = weights.iter().sum();
    let total = wide(o.opening) + wide(o.income);
    let out = wide(r.independents_out) + wide(r.owners_out);
    let is_share = |(s, w): (&crate::state::SchoolReport, &u128)| {
        wide(s.owners) == (total * w).checked_div(all).unwrap_or(0)
    };
    let given: u128 = r.schools.iter().map(|s| wide(s.owners)).sum();
    out.checked_sub(wide(r.dividend_tax)) == Some(wide(o.income))
        && r.schools.iter().zip(&weights).all(is_share)
        && wide(o.given) == given
        && wide(o.closing) + given == total
}
