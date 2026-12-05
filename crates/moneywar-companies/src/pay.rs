//! Şirketin maaşı, toplumun gördüğü ortalama maaş ve aradaki fark.
//!
//! Toplum kodu bütün genel işçilere tek maaş öder. Ortalama, geçen ayın
//! kadrosuyla hesaplanır; işverenlerin borcuyla farkı maaş hesabında tutulur
//! ve sonraki ortalamadan düşülür. Böylece para birikerek çoğalmaz ya da kaybolmaz.

use serde::Serialize;

use crate::{
    Company, CompanyError,
    company::{Cut, Streaks, unit_cost},
    kinds::TypeRules,
    math::{BPS, add, mul, ratio, share},
    plan::count,
    rules::MAX_VALUE,
    setup::Conditions,
};

/// Maaş artınca kasa en az bu kadar aylık maaşa yetmeli.
const CASH_MONTHS: u64 = 2;

/// Şirketin bu ayki maaş kararı ve nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PayDecision {
    Steady,
    /// İşler dolmuyor ya da zarar var; kalıcı mı diye bekleniyor.
    Waiting,
    Raised,
    /// İşler uzun süredir dolu.
    Lowered,
    LoweredForLosses,
    /// Boş iş varken kadro indirimdekinin altına düştü; indirim geri alındı.
    Restored,
    /// Artış gerekiyor ama son yıl kâr edilmedi.
    NotProfitable,
    ShortOfCash,
    /// Artış gerekiyor ama yeni maliyeti fiyat karşılamıyor.
    PriceTooLow,
    AtLimit,
}

impl PayDecision {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Steady => "maaş uygun",
            Self::Waiting => "bekliyor",
            Self::Raised => "işçi bulmak için artırdı",
            Self::Lowered => "işler dolu, düşürdü",
            Self::LoweredForLosses => "zarar yüzünden düşürdü",
            Self::Restored => "kadro düştü, indirimi geri aldı",
            Self::NotProfitable => "artıramıyor: son yıl kâr yok",
            Self::ShortOfCash => "artıramıyor: kasada az para var",
            Self::PriceTooLow => "artıramıyor: fiyat maliyete yetmiyor",
            Self::AtLimit => "en yüksek maaşta",
        }
    }
}

/// Toplumun kabul ettiği en büyük maaşı ancak diğer maaş zaten aşıyorsa aşar.
pub(crate) fn company_wage(other_wage: u64, premium_bps: u32) -> Result<u64, CompanyError> {
    let wage = add(other_wage, share(other_wage, premium_bps)?)?;
    Ok(wage.min(MAX_VALUE.max(other_wage)))
}

/// İşçilerin gördüğü gerçek fark. Maaş sınıra takılırsa ya da aşağı
/// yuvarlanırsa primden küçüktür.
pub(crate) fn paid_premium(now: &Conditions) -> Result<u64, CompanyError> {
    match now.other_wage {
        0 => Ok(0),
        other => ratio(now.wage - other, u64::from(BPS), other),
    }
}

/// Ayın başında primi gözden geçirir; doluluk geçen ayın kadrosundandır.
pub(crate) fn review(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    month: u32,
) -> Result<(Company, PayDecision), CompanyError> {
    // Prim genel işçiyi çeker: doluluk genel işlerinkidir (`skills`).
    let fill = match rules.skills.general(company.jobs)? {
        0 => None,
        jobs => Some(ratio(company.staff, u64::from(BPS), jobs)?),
    };
    let is_below = |limit: u32| fill.is_some_and(|f| f < u64::from(limit));
    // Kadro fazlayken doluluk, işler azaldığı için de yükselir. Bu, maaşın
    // fazla olduğunu göstermez; sayılsaydı maaş sürekli inip çıkardı.
    // Ama birikmiş aylar da silinmez: talebi düşüp yıllarca yavaş küçülen
    // tesis yoksa primini hiç indiremez, pahalı kaldıkça daha çok küçülürdü.
    let is_shrinking = company.streaks.extra_staff > 0;
    let is_full = fill.is_some() && !is_below(rules.pay_high_fill_bps);
    // Girdisi kısılmış tesiste (geçen ay) dolu ya da boş işler maaş hakkında
    // bilgi değildir: işler girdi yüzünden kapandı ya da açılamadı. İki sayaç da
    // durur; prim kısıt yüzünden ne artar ne iner.
    let is_limited = company.streaks.limited > 0;
    let filled = if is_limited || (is_full && is_shrinking) {
        company.streaks.filled
    } else {
        count(is_full, company.streaks.filled)
    };
    let unfilled = if is_limited {
        company.streaks.unfilled
    } else {
        count(is_below(raise_fill(rules)), company.streaks.unfilled)
    };
    // Geri alınmış indirimin yasağı, kadro indirimdeki sayıya dönünce kalkar.
    let cut = company
        .streaks
        .cut
        .filter(|cut| !(cut.undone && company.staff >= cut.staff));
    let streaks = Streaks {
        unfilled,
        filled,
        cut,
        ..company.streaks
    };
    let (premium_bps, decision) = choose(company, now, &streaks, rules, month)?;
    let streaks = remember(company, streaks, decision, rules);
    let reviewed = Company {
        premium_bps,
        streaks,
        ..company.clone()
    };
    Ok((reviewed, decision))
}

/// Karardan sonra sayaçlar ve hatırlanan indirim. Yalnız "işler dolu"
/// indirimi hatırlanır; zarar indirimi hafızayı, artış bekleyen indirimi
/// siler. Geri alınınca bekleme baştan başlar.
fn remember(
    company: &Company,
    streaks: Streaks,
    decision: PayDecision,
    rules: &TypeRules,
) -> Streaks {
    match decision {
        PayDecision::Raised => Streaks {
            unfilled: 0,
            cut: streaks.cut.filter(|cut| cut.undone),
            ..streaks
        },
        PayDecision::Lowered => Streaks {
            filled: rules.pay_fall_wait - rules.pay_fall_months,
            cut: Some(Cut {
                staff: company.staff,
                from_bps: company.premium_bps,
                undone: false,
            }),
            ..streaks
        },
        PayDecision::Restored => Streaks {
            filled: 0,
            cut: streaks.cut.map(|cut| Cut {
                undone: true,
                ..cut
            }),
            ..streaks
        },
        PayDecision::LoweredForLosses => Streaks {
            cut: None,
            ..streaks
        },
        PayDecision::Steady
        | PayDecision::Waiting
        | PayDecision::NotProfitable
        | PayDecision::ShortOfCash
        | PayDecision::PriceTooLow
        | PayDecision::AtLimit => streaks,
    }
}

fn choose(
    company: &Company,
    now: &Conditions,
    streaks: &Streaks,
    rules: &TypeRules,
    month: u32,
) -> Result<(u32, PayDecision), CompanyError> {
    let premium = company.premium_bps;
    let lower = premium.saturating_sub(pay_step(rules));
    let wage = company_wage(now.other_wage, premium)?;
    // Ücret tepkisinde zarar eden tesis kasası azalmasını beklemeden indirir.
    let is_pressed = rules.wage_response.is_some() || company.is_short_of_cash(wage, rules)?;
    let has_losses = streaks.loss >= rules.loss_months && is_pressed;
    if premium > 0 && has_losses {
        return Ok(if month.is_multiple_of(rules.pay_rise_months) {
            (lower, PayDecision::LoweredForLosses)
        } else {
            (premium, PayDecision::Waiting)
        });
    }
    // Boş iş varken kadro indirimdekinin altına düştüyse indirim hemen geri
    // alınır; kâr, kasa ve fiyat şartı aranmaz (eski maaşa dönüştür, artış değil).
    if let Some(cut) = streaks.cut {
        let is_losing = company.staff < cut.staff && company.staff < company.jobs;
        if !cut.undone && is_losing && cut.from_bps > premium {
            return Ok((cut.from_bps, PayDecision::Restored));
        }
    }
    let is_blocked = streaks.cut.is_some_and(|cut| cut.undone);
    if premium > 0 && streaks.filled >= rules.pay_fall_wait && !is_blocked {
        return Ok((lower, PayDecision::Lowered));
    }
    let decision = match streaks.unfilled {
        0 => PayDecision::Steady,
        months if months < rules.pay_rise_months => PayDecision::Waiting,
        _ => return raise(company, now, rules),
    };
    Ok((premium, decision))
}

fn raise(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
) -> Result<(u32, PayDecision), CompanyError> {
    let premium = company.premium_bps;
    let higher = (premium + pay_step(rules)).min(rules.max_premium_bps);
    let wage = company_wage(now.other_wage, higher)?;
    if wage <= company_wage(now.other_wage, premium)? {
        return Ok((premium, PayDecision::AtLimit));
    }
    // Maliyet ve maaş yükü bir işin maaşıyla: nitelikli işler toplumun maaşıyla.
    let labor_wage = rules.skills.labor_wage(wage, now.skilled_wages)?;
    let cost = unit_cost(
        labor_wage,
        now.input_cost,
        company.expected_yield_bps,
        rules,
    )?;
    let lowest_price = add(cost, share(cost, rules.min_margin_bps)?)?;
    let payroll = mul(company.jobs, labor_wage)?;
    let year: i128 = company.profits.iter().map(|p| i128::from(*p)).sum();
    Ok(if year <= 0 {
        (premium, PayDecision::NotProfitable)
    } else if company.cash < mul(payroll, CASH_MONTHS)? {
        (premium, PayDecision::ShortOfCash)
    } else if lowest_price > company.price {
        (premium, PayDecision::PriceTooLow)
    } else {
        (higher, PayDecision::Raised)
    })
}

/// Artışı başlatan doluluk eşiği: ücret tepkisinde onunki, yoksa
/// `pay_low_fill_bps`.
fn raise_fill(rules: &TypeRules) -> u32 {
    rules
        .wage_response
        .map_or(rules.pay_low_fill_bps, |w| w.raise_fill_bps)
}

/// Primin bir adımı: ücret tepkisinde onunki, yoksa `pay_step_bps`.
fn pay_step(rules: &TypeRules) -> u32 {
    rules
        .wage_response
        .map_or(rules.pay_step_bps, |w| w.step_bps)
}

/// Bir işverenin işçileri ve ödediği maaş.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Side {
    pub workers: u64,
    pub wage: u64,
}

/// Toplumun göreceği ortalama maaş. `sides`, geçen ayın kadrolarıdır; sonuncusu
/// en düşük maaşı ödeyen diğer işlerdir.
pub(crate) fn average_wage(sides: &[Side], balance: i64) -> Result<u64, CompanyError> {
    let (workers, due) = totals(sides)?;
    let other = sides.last().map_or(0, |side| i128::from(side.wage));
    let highest = sides.iter().map(|s| i128::from(s.wage)).max();
    let average = match i128::from(workers) {
        0 => other,
        all => (i128::from(due) - i128::from(balance) + all / 2).div_euclid(all),
    };
    u64::try_from(average.clamp(other, highest.unwrap_or(other)))
        .map_err(|_| CompanyError::Overflow)
}

/// Maaş hesabının ay sonu: hanelere ödenen − işverenlerin borcu eklenir.
pub(crate) fn close_balance(
    balance: i64,
    average: u64,
    sides: &[Side],
) -> Result<i64, CompanyError> {
    let (workers, due) = totals(sides)?;
    let paid = mul(workers, average)?;
    i64::try_from(i128::from(balance) + i128::from(paid) - i128::from(due))
        .map_err(|_| CompanyError::Overflow)
}

/// Bütün işçiler ve onlara borçlanılan maaş.
fn totals(sides: &[Side]) -> Result<(u64, u64), CompanyError> {
    sides.iter().try_fold((0, 0), |(workers, due), side| {
        Ok((
            add(workers, side.workers)?,
            add(due, mul(side.workers, side.wage)?)?,
        ))
    })
}

#[cfg(test)]
mod tests {
    impl Streaks {
        fn default_with(filled: u32) -> Self {
            Self {
                filled,
                ..Self::default()
            }
        }
    }

    use moneywar_society::{Region, Scenario};

    use super::*;
    use crate::{Kind, Simulation};

    fn rules() -> TypeRules {
        TypeRules::shipped(Kind::FOOD)
    }

    /// 100 iş, kârlı, bol kasalı; `staff` ve sayaçlar testte değişir.
    fn company(staff: u64, premium_bps: u32, streaks: Streaks) -> Company {
        let json = include_str!("../../moneywar-society/scenarios/baseline.json");
        let start = Simulation::new(&Scenario::from_json(json).unwrap(), &rules())
            .unwrap()
            .start();
        Company {
            cash: 10_000_000,
            jobs: 100,
            staff,
            price: 2_000,
            expected_yield_bps: 10_000,
            profits: [1; 12],
            premium_bps,
            streaks,
            ..start
                .facility(Region::Ege, Kind::FOOD)
                .unwrap()
                .company
                .clone()
        }
    }

    fn conditions() -> Conditions {
        Conditions {
            wage: 9_500,
            other_wage: 9_500,
            labor_wage: 9_500,
            skilled_wages: [0, 0],
            input_cost: 730,
            outside_cost: 328,
            priced_outside_cost: 328,
            harvest_bps: 10_000,
            has_materials: true,
            allowed: None,
        }
    }

    fn reviewed(company: &Company) -> (u32, PayDecision) {
        let (next, decision) = review(company, &conditions(), &rules(), 3).unwrap();
        (next.premium_bps, decision)
    }

    #[test]
    fn empty_jobs_raise_pay_every_three_months() {
        let mut now = company(84, 0, Streaks::default());
        let premiums: Vec<u32> = (1..=6)
            .map(|month| {
                now = review(&now, &conditions(), &rules(), month).unwrap().0;
                now.premium_bps
            })
            .collect();
        assert_eq!(premiums, [0, 0, 200, 200, 200, 400]);
    }

    #[test]
    fn full_jobs_lower_pay_after_a_year_then_twice_a_year() {
        let mut now = company(90, 600, Streaks::default());
        let falls: Vec<u32> = (1..=24)
            .filter(|month| {
                let before = now.premium_bps;
                now = review(&now, &conditions(), &rules(), *month).unwrap().0;
                now.premium_bps < before
            })
            .collect();
        assert_eq!(falls, [12, 18, 24]);
        assert_eq!(now.premium_bps, 0);
    }

    #[test]
    fn between_the_limits_pay_waits() {
        let streaks = Streaks {
            unfilled: 2,
            filled: 11,
            ..Streaks::default()
        };
        let (next, decision) =
            review(&company(87, 400, streaks), &conditions(), &rules(), 3).unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Steady));
        assert_eq!((next.streaks.unfilled, next.streaks.filled), (0, 0));
    }

    /// Kadro küçülürken dolu aylar sayılmaz ama birikmiş aylar da silinmez:
    /// yıllarca yavaş küçülen tesis yoksa primini hiç indiremezdi.
    #[test]
    fn full_jobs_do_not_count_while_jobs_are_being_cut() {
        let streaks = Streaks {
            extra_staff: 1,
            filled: 11,
            ..Streaks::default()
        };
        let (next, decision) =
            review(&company(100, 600, streaks), &conditions(), &rules(), 3).unwrap();
        assert_eq!((next.premium_bps, decision), (600, PayDecision::Steady));
        assert_eq!(next.streaks.filled, 11);
        // Küçülme bitince sayım kaldığı yerden sürer ve prim iner.
        let (next, decision) = review(
            &company(100, 600, Streaks::default_with(11)),
            &conditions(),
            &rules(),
            4,
        )
        .unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Lowered));
        // İşler dolmuyorsa küçülürken de sayım sıfırlanır.
        let (next, _) = review(&company(80, 600, streaks), &conditions(), &rules(), 3).unwrap();
        assert_eq!(next.streaks.filled, 0);
    }

    /// Her koşul tek başına artışı durdurur.
    #[test]
    fn a_raise_needs_profit_cash_and_a_high_enough_price() {
        let short = Streaks {
            unfilled: 2,
            ..Streaks::default()
        };
        let ready = company(80, 0, short);
        let wage = 9_690;
        let cost = unit_cost(wage, 730, 10_000, &rules()).unwrap();
        let price = cost + cost * 250 / 10_000;
        let with = |cash, price, profit| Company {
            cash,
            price,
            profits: [profit; 12],
            ..ready.clone()
        };
        let cash = 2 * 100 * wage;
        assert_eq!(reviewed(&with(cash, price, 1)), (200, PayDecision::Raised));
        let cases = [
            (with(cash, price, 0), PayDecision::NotProfitable),
            (with(cash - 1, price, 1), PayDecision::ShortOfCash),
            (with(cash, price - 1, 1), PayDecision::PriceTooLow),
        ];
        for (company, decision) in cases {
            assert_eq!(reviewed(&company), (0, decision));
        }
        let top = company(80, 5_000, short);
        assert_eq!(reviewed(&top), (5_000, PayDecision::AtLimit));
    }

    /// Karışımlı türde artışın fiyat ve kasa şartı bir işin maaşıyla
    /// (`labor_wage`): genel maaşın yettiği fiyat ve kasa artık yetmez.
    #[test]
    fn a_raise_is_costed_with_the_blended_wage_of_a_mixed_plant() {
        let short = Streaks {
            unfilled: 2,
            ..Streaks::default()
        };
        let mixed = TypeRules {
            skills: crate::skills::Skills([2_500, 500]),
            ..rules()
        };
        let now = Conditions {
            skilled_wages: [13_000, 18_000],
            ..conditions()
        };
        let wage = 9_690;
        let blended = mixed.skills.labor_wage(wage, now.skilled_wages).unwrap();
        assert!(blended > wage);
        let at = |wage| {
            let cost = unit_cost(wage, 730, 10_000, &rules()).unwrap();
            (cost + cost * 250 / 10_000, 2 * 100 * wage)
        };
        // 70 genel işin 56'sı dolu (%80): artış eşiğinin altında.
        let ready = company(56, 0, short);
        let with = |(price, cash): (u64, u64)| Company {
            cash,
            price,
            ..ready.clone()
        };
        let decided = |company: &Company| {
            let (next, decision) = review(company, &now, &mixed, 3).unwrap();
            (next.premium_bps, decision)
        };
        let (general_price, general_cash) = at(wage);
        let (price, cash) = at(blended);
        assert!(general_price < price && general_cash < cash);
        assert_eq!(decided(&with((price, cash))), (200, PayDecision::Raised));
        let cases = [
            ((general_price, cash), PayDecision::PriceTooLow),
            ((price, general_cash), PayDecision::ShortOfCash),
        ];
        for (money, decision) in cases {
            assert_eq!(decided(&with(money)), (0, decision));
        }
        let general = TypeRules {
            skills: crate::skills::Skills::default(),
            ..mixed
        };
        let (next, decision) =
            review(&with((general_price, general_cash)), &now, &general, 3).unwrap();
        assert_eq!((next.premium_bps, decision), (200, PayDecision::Raised));
    }

    #[test]
    fn losses_lower_pay_even_when_jobs_are_empty() {
        let streaks = Streaks {
            loss: 3,
            unfilled: 9,
            ..Streaks::default()
        };
        let poor = Company {
            cash: 0,
            ..company(50, 400, streaks)
        };
        assert_eq!(reviewed(&poor), (200, PayDecision::LoweredForLosses));
        let (next, decision) = review(&poor, &conditions(), &rules(), 4).unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Waiting));
    }

    /// Ücret tepkisi: zarar eden tesis kasası bol olsa da primini indirir; artış
    /// kendi eşiğinin (9.000) altında sayılır ve kendi adımıyla (500) yapılır.
    /// Kuralsız tesiste eski kural sürer.
    #[test]
    fn the_wage_response_cuts_on_losses_and_raises_below_its_own_threshold() {
        let responsive = TypeRules {
            common: crate::CompanyRules {
                wage_response: Some(crate::WageResponseRules {
                    raise_fill_bps: 9_000,
                    step_bps: 500,
                }),
                ..rules().common
            },
            ..rules()
        };
        let at = |company: &Company, rules: &TypeRules| {
            let (next, decision) = review(company, &conditions(), rules, 3).unwrap();
            (next.premium_bps, decision)
        };
        let losing = company(
            90,
            800,
            Streaks {
                loss: 3,
                ..Streaks::default()
            },
        );
        assert_eq!(
            at(&losing, &responsive),
            (300, PayDecision::LoweredForLosses)
        );
        assert_eq!(at(&losing, &rules()), (800, PayDecision::Steady));
        // Doluluk %88: eski eşiğin (8.500) üstü, yenisinin altı.
        let short = company(
            88,
            0,
            Streaks {
                unfilled: 2,
                ..Streaks::default()
            },
        );
        let price = Company {
            price: 1_000_000,
            ..short
        };
        assert_eq!(at(&price, &responsive), (500, PayDecision::Raised));
        assert_eq!(at(&price, &rules()), (0, PayDecision::Steady));
    }

    /// Kurallar geçen her ay; `staff` her ayın kadrosu, işler 100.
    fn months(start: &Company, staff: &[u64]) -> (Company, Vec<(u32, PayDecision)>) {
        staff.iter().zip(1..).fold(
            (start.clone(), Vec::new()),
            |(now, decisions), (staff, month)| {
                let (next, decision) = review(
                    &Company {
                        staff: *staff,
                        ..now
                    },
                    &conditions(),
                    &rules(),
                    month,
                )
                .unwrap();
                let decisions = [decisions, vec![(next.premium_bps, decision)]].concat();
                (next, decisions)
            },
        )
    }

    const fn cut(staff: u64, from_bps: u32, undone: bool) -> Cut {
        Cut {
            staff,
            from_bps,
            undone,
        }
    }

    /// "İşler dolu" indiriminde kadro ve önceki prim hatırlanır.
    #[test]
    fn a_full_jobs_cut_remembers_the_staff_and_the_old_pay() {
        let (next, decision) = review(
            &company(95, 600, Streaks::default_with(11)),
            &conditions(),
            &rules(),
            3,
        )
        .unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Lowered));
        assert_eq!(next.streaks.cut, Some(cut(95, 600, false)));
    }

    /// İş boşken kadro indirimdekinin altına düşerse indirim hemen geri
    /// alınır; kâr, kasa ve fiyat şartına bakılmaz, bekleme baştan başlar.
    #[test]
    fn losing_staff_after_a_cut_takes_the_cut_back_at_once() {
        let after_cut = Streaks {
            cut: Some(cut(95, 600, false)),
            filled: 6,
            ..Streaks::default()
        };
        let poor = Company {
            cash: 0,
            price: 0,
            profits: [0; 12],
            ..company(94, 400, after_cut)
        };
        let (next, decision) = review(&poor, &conditions(), &rules(), 4).unwrap();
        assert_eq!((next.premium_bps, decision), (600, PayDecision::Restored));
        assert_eq!(next.streaks.cut, Some(cut(95, 600, true)));
        assert_eq!(next.streaks.filled, 0);
        // Kadro indirimdeki sayıda kaldıkça indirim yerinde kalır.
        assert_eq!(
            reviewed(&company(95, 400, after_cut)),
            (400, PayDecision::Steady)
        );
    }

    /// Kadro azaldı ama boş iş yok: kaybedilen işçi değil, kapanan iştir.
    #[test]
    fn without_open_jobs_a_smaller_staff_does_not_take_the_cut_back() {
        let after_cut = Streaks {
            cut: Some(cut(95, 600, false)),
            ..Streaks::default()
        };
        let closed = Company {
            jobs: 94,
            ..company(94, 400, after_cut)
        };
        assert_eq!(reviewed(&closed), (400, PayDecision::Steady));
    }

    /// Geri alınan indirim, kadro o sayıya dönene dek tekrarlanmaz; döndükten
    /// sonra da geri alındığı aydan başlayan bekleme dolmalıdır.
    #[test]
    fn a_taken_back_cut_waits_for_the_staff_and_the_full_wait() {
        let undone = company(
            94,
            600,
            Streaks {
                cut: Some(cut(95, 600, true)),
                ..Streaks::default()
            },
        );
        let (blocked, decisions) = months(&undone, &[94; 24]);
        assert!(
            decisions.iter().all(|d| *d == (600, PayDecision::Steady)),
            "{decisions:?}"
        );
        assert_eq!(blocked.streaks.cut, Some(cut(95, 600, true)));
        // Kadro döndü: yasak kalkar, bekleme geri alındığı aydan sayılır.
        let restored = company(
            94,
            600,
            Streaks {
                cut: Some(cut(95, 600, true)),
                ..Streaks::default()
            },
        );
        let (_, decisions) = months(&restored, &[95; 12]);
        let falls: Vec<usize> = (decisions.iter().enumerate())
            .filter(|(_, d)| d.1 == PayDecision::Lowered)
            .map(|(i, _)| i + 1)
            .collect();
        assert_eq!(falls, [12]);
    }

    /// Zarar indirimi hafızayı siler; yeni bir artış bekleyen indirimi siler.
    #[test]
    fn a_loss_cut_or_a_raise_forgets_the_cut() {
        let losing = Company {
            cash: 0,
            ..company(
                50,
                400,
                Streaks {
                    loss: 3,
                    cut: Some(cut(95, 600, true)),
                    ..Streaks::default()
                },
            )
        };
        let (next, decision) = review(&losing, &conditions(), &rules(), 3).unwrap();
        assert_eq!(decision, PayDecision::LoweredForLosses);
        assert_eq!(next.streaks.cut, None);
        // İşler arttı, kadro yetmiyor: normal artış; sonra kadro düşse de
        // eski indirim geri alınmaz.
        let grown = Company {
            jobs: 120,
            ..company(
                96,
                400,
                Streaks {
                    unfilled: 2,
                    cut: Some(cut(95, 600, false)),
                    ..Streaks::default()
                },
            )
        };
        let (next, decision) = review(&grown, &conditions(), &rules(), 3).unwrap();
        assert_eq!((next.premium_bps, decision), (600, PayDecision::Raised));
        assert_eq!(next.streaks.cut, None);
        let fewer = Company { staff: 90, ..next };
        let (next, decision) = review(&fewer, &conditions(), &rules(), 4).unwrap();
        assert_ne!(decision, PayDecision::Restored);
        assert_eq!(next.premium_bps, 600);
    }

    /// Girdisi kısılmış tesiste (geçen ay kısıtlı) işlerin dolu ya da boş olması
    /// maaş hakkında bilgi değildir: iki sayaç da durur, prim ne artar ne iner.
    #[test]
    fn input_limited_months_do_not_move_the_pay() {
        let limited = |filled, unfilled, limited| Streaks {
            unfilled,
            filled,
            limited,
            ..Streaks::default()
        };
        let (next, decision) = review(
            &company(100, 600, limited(11, 0, 1)),
            &conditions(),
            &rules(),
            3,
        )
        .unwrap();
        assert_eq!((next.premium_bps, decision), (600, PayDecision::Steady));
        assert_eq!(next.streaks.filled, 11);
        let (next, decision) = review(
            &company(100, 600, limited(11, 0, 0)),
            &conditions(),
            &rules(),
            3,
        )
        .unwrap();
        assert_eq!((next.premium_bps, decision), (400, PayDecision::Lowered));
        let (next, decision) = review(
            &company(80, 0, limited(0, 2, 1)),
            &conditions(),
            &rules(),
            3,
        )
        .unwrap();
        assert_eq!((next.premium_bps, decision), (0, PayDecision::Waiting));
        assert_eq!(next.streaks.unfilled, 2);
        let (next, decision) = review(
            &company(80, 0, limited(0, 2, 0)),
            &conditions(),
            &rules(),
            3,
        )
        .unwrap();
        assert_eq!((next.premium_bps, decision), (200, PayDecision::Raised));
    }

    #[test]
    fn wages_stay_within_what_society_accepts() {
        assert_eq!(company_wage(9_500, 2_000).unwrap(), 11_400);
        assert_eq!(company_wage(900_000, 5_000).unwrap(), MAX_VALUE);
        assert_eq!(company_wage(MAX_VALUE, 5_000).unwrap(), MAX_VALUE);
    }

    /// Şirket %11 fazla ödüyorsa işçiler %50 fazla ödüyor gibi gelmez.
    #[test]
    fn workers_respond_to_the_pay_they_really_get() {
        let paid = |other_wage| {
            let now = Conditions {
                wage: company_wage(other_wage, 5_000).unwrap(),
                other_wage,
                ..conditions()
            };
            paid_premium(&now).unwrap()
        };
        assert_eq!(paid(9_500), 5_000);
        assert_eq!(paid(900_000), 1_111);
        assert_eq!((paid(1), paid(0)), (0, 0));
    }

    fn sides(food: (u64, u64), raw: (u64, u64), other: (u64, u64)) -> [Side; 3] {
        [food, raw, other].map(|(workers, wage)| Side { workers, wage })
    }

    /// Kadro değişince oluşan fark sonraki ay geri alınır.
    #[test]
    fn the_pay_difference_is_returned_next_month() {
        let before = sides((60, 14_250), (40, 11_400), (300, 9_500));
        let average = average_wage(&before, 0).unwrap();
        // (60 × 14.250 + 40 × 11.400 + 300 × 9.500) / 400
        assert_eq!(average, 10_403);
        let after = sides((70, 14_250), (50, 11_400), (280, 9_500));
        let balance = close_balance(0, average, &after).unwrap();
        assert_eq!(
            balance,
            400 * 10_403 - 70 * 14_250 - 50 * 11_400 - 280 * 9_500
        );
        let next = average_wage(&after, balance).unwrap();
        let rest = close_balance(balance, next, &after).unwrap();
        assert!(rest.abs() <= 200, "{balance} → {rest}");
    }

    #[test]
    fn without_a_premium_or_workers_the_average_is_the_other_wage() {
        let cases = [
            sides((100, 9_500), (50, 9_500), (300, 9_500)),
            sides((0, 14_250), (0, 11_400), (0, 9_500)),
            sides((0, 14_250), (0, 11_400), (300, 9_500)),
        ];
        for case in cases {
            assert_eq!(average_wage(&case, 77).unwrap(), 9_500);
        }
    }
}
