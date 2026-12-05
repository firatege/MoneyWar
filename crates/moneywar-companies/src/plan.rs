//! Üretim hedefi ve kadro kararı.
//!
//! Alma ve çıkarma sınırları ayrıdır; aradaki durumda şirket bekler. Kararlar
//! birkaç ay bekler ve küçük adımlarla uygulanır; böylece "çıkar, geri al"
//! döngüsü oluşmaz.

use serde::Serialize;

use crate::{
    Company, CompanyError,
    company::{Streaks, jobs_for, unit_cost},
    kinds::TypeRules,
    math::{BPS, add, mul, ratio, share, step_size},
    setup::Conditions,
};

/// Şirketin bu ayki kadro kararı ve nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// Kadro yeterli.
    Steady,
    /// Yeterince iş açık ama çoğu dolmuyor.
    NoWorkers,
    /// Fark var ama kalıcı mı diye bekleniyor.
    Waiting,
    Hiring,
    Cutting,
    /// İşçi gerekiyor ama elde bir aylık ham madde yok.
    NoMaterials,
    /// İşçi gerekiyor ama yeni işler kârlı değil.
    NotProfitable,
    /// İşçi gerekiyor ama zarar sürüyor ve kasa az.
    SavingCash,
    /// İşçi gerekiyor ama boş iş yeri yok.
    NoPlaces,
    /// Uzun süren zarar yüzünden kadro küçülüyor.
    CuttingLosses,
    /// Pazar fiyatı birim değişken maliyetin altında: kadro küçülüyor (yalnız
    /// pazar fiyatı kuralında).
    BelowCost,
    /// Kasadaki para daha fazla maaşa yetmiyor.
    CashLimit,
    /// Bu ay üretemiyor (hasat ya da girdi yok): yalnız çekirdek kadro kalır.
    /// Girdi sınırının sıfır ucu.
    Idle,
    /// Girdisi kısıldı: yalnız girdinin bu ay yettiği kadar iş tutar.
    InputLimited,
    /// Tesis kapalı: seviyesi yok, iş açmaz.
    Closed,
}

impl Decision {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Steady => "kadro yeterli",
            Self::Idle => "üretemiyor, yalnız çekirdek kadro",
            Self::InputLimited => "girdinin yettiği kadar çalışıyor",
            Self::NoWorkers => "işçi bulunamıyor",
            Self::Waiting => "bekliyor",
            Self::Hiring => "iş açıyor",
            Self::Cutting => "kadro fazla, küçülüyor",
            Self::NoMaterials => "ham madde yetmiyor",
            Self::NotProfitable => "yeni iş kârlı değil",
            Self::SavingCash => "kasada az para var",
            Self::NoPlaces => "boş iş yeri yok",
            Self::CuttingLosses => "zarar yüzünden küçülüyor",
            Self::BelowCost => "fiyat maliyetin altında, küçülüyor",
            Self::CashLimit => "para maaşa yetmiyor",
            Self::Closed => "kapalı",
        }
    }
}

/// Bu ayın kadro planı.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plan {
    pub jobs: u64,
    /// Üretim hedefi için gereken iş sayısı; hepsinin dolmayacağı hesaba katılır.
    pub needed: u64,
    pub decision: Decision,
    pub streaks: Streaks,
}

/// Beklenen talep ve stok farkının bir kısmı. `left`, satıştan sonra kalan
/// (ya da kalması beklenen) stoktur; eksiye düşebilir.
pub(crate) fn target_output(
    expected: u64,
    left: i128,
    rules: &TypeRules,
) -> Result<u64, CompanyError> {
    restock(expected, left, rules.spare_stock_bps, rules.stock_speed_bps)
}

/// Beklenen talep + stok farkının `speed_bps` kadarı.
pub(crate) fn restock(
    expected: u64,
    left: i128,
    spare_bps: u32,
    speed_bps: u32,
) -> Result<u64, CompanyError> {
    let spare = i128::from(share(expected, spare_bps)?);
    let correction = (spare - left) * i128::from(speed_bps) / i128::from(BPS);
    let target = (i128::from(expected) + correction).max(0);
    u64::try_from(target).map_err(|_| CompanyError::Overflow)
}

pub(crate) fn plan(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
) -> Result<Plan, CompanyError> {
    if company.is_closed() {
        return Ok(Plan {
            jobs: 0,
            needed: 0,
            decision: Decision::Closed,
            streaks: company.streaks,
        });
    }
    let expected = company.expected_demand;
    let left = i128::from(company.stock) - i128::from(expected);
    let output = mul(rules.output_per_worker, company.expected_yield_bps)?;
    if output == 0 {
        return Err(CompanyError::Inconsistent("beklenen verim sıfır"));
    }
    let target = target_output(expected, left, rules)?;
    let makers = mul(target, u64::from(BPS))?.div_ceil(output);
    let workers = add(makers, rules.core_crew)?;
    let needed = jobs_for(workers, company.expected_fill_bps)?;
    let band = step_size(company.jobs, rules.staff_band_bps)?;
    let streaks = Streaks {
        short_staff: count(
            needed > add(company.jobs, band)?,
            company.streaks.short_staff,
        ),
        extra_staff: count(
            add(needed, band)? < company.jobs,
            company.streaks.extra_staff,
        ),
        ..company.streaks
    };
    let (wanted, decision) = choose(company, now, rules, needed, &streaks)?;
    let (wanted, decision) = limited(company, now, rules, target, (wanted, decision))?;
    // Kısıtlı ay sayılır; girdi yüzünden kapanan işler son maaş indiriminin
    // hafızasını geçersiz kılar (kadro maaş yüzünden düşmedi).
    let is_limited = matches!(decision, Decision::Idle | Decision::InputLimited);
    let was_limited = streaks.limited > 0 || streaks.restarting > 0;
    let is_short = add(wanted, band)? < needed;
    let streaks = Streaks {
        limited: count(is_limited, streaks.limited),
        restarting: count(!is_limited && was_limited && is_short, streaks.restarting),
        cut: streaks.cut.filter(|_| !is_limited),
        ..streaks
    };
    let affordable = company.cash.checked_div(now.labor_wage).unwrap_or(u64::MAX);
    let (jobs, decision) = if affordable < wanted {
        (affordable, Decision::CashLimit)
    } else {
        (wanted, decision)
    };
    Ok(Plan {
        jobs,
        needed,
        decision,
        streaks,
    })
}

/// Koşul sürüyorsa sayacı artırır, bozulduysa sıfırlar.
pub(crate) fn count(is_true: bool, months: u32) -> u32 {
    if is_true { months.saturating_add(1) } else { 0 }
}

fn choose(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    needed: u64,
    streaks: &Streaks,
) -> Result<(u64, Decision), CompanyError> {
    let jobs = company.jobs;
    let step = step_size(jobs, rules.staff_step_bps)?.min(jobs.abs_diff(needed));
    let is_short_of_cash = company.is_short_of_cash(now.labor_wage, rules)?;
    // İşi ve işçisi olmayan açık tesis (yeni açılan) işlerini oyun başındaki
    // gibi bir kerede açar; parası yetmezse (durmuş tesis) kasa sınırı keser.
    if jobs == 0 && company.staff == 0 && company.capacity > 0 {
        return Ok((needed.min(company.capacity), Decision::Hiring));
    }
    // Girdi kısıtı yüzünden kapanan işler girdi döndükçe beklemeden yeniden
    // açılır (yeni işe alma değil; işçiler iş piyasasından gelir). Sınırı
    // girdinin yettiği (`limited`) ve iş yerleri çizer.
    let was_limited = streaks.limited > 0 || streaks.restarting > 0;
    if was_limited && needed > jobs {
        return Ok((needed.min(company.capacity), Decision::Hiring));
    }
    let keep = core_jobs(company, rules)?;
    if streaks.loss >= rules.loss_months && (is_short_of_cash || !now.has_materials) {
        // Zarar kesintisi çekirdek kadronun altına inmez (tesis durmaz).
        let cut = step_size(jobs, rules.staff_step_bps)?;
        let floor = keep.min(jobs);
        return Ok((jobs.saturating_sub(cut).max(floor), Decision::CuttingLosses));
    }
    if is_below_cost(company, now, rules)? {
        // Victoria 3: fiyatı girdi ve ücreti karşılamayan bina ücret ödeyemez,
        // işçi kaybeder; zarar kesintisiyle aynı adım ve aynı taban.
        let cut = step_size(jobs, rules.staff_step_bps)?;
        return Ok((
            jobs.saturating_sub(cut).max(keep.min(jobs)),
            Decision::BelowCost,
        ));
    }
    if streaks.extra_staff >= rules.cut_months {
        return Ok((jobs.saturating_sub(step), Decision::Cutting));
    }
    if streaks.short_staff < rules.hire_months {
        let is_waiting = streaks.short_staff + streaks.extra_staff > 0;
        let decision = if is_waiting {
            Decision::Waiting
        } else {
            Decision::Steady
        };
        return Ok((jobs, decision));
    }
    let cost = unit_cost(
        now.labor_wage,
        now.input_cost,
        company.expected_yield_bps,
        rules,
    )?;
    let decision = if !now.has_materials {
        Decision::NoMaterials
    } else if cost >= company.price {
        Decision::NotProfitable
    } else if streaks.loss > 0 && is_short_of_cash {
        Decision::SavingCash
    } else if jobs >= company.capacity {
        Decision::NoPlaces
    } else {
        let step = step_size(company.capacity, rules.staff_step_bps)?;
        let opened = add(jobs, step)?.min(needed).min(company.capacity);
        return Ok((opened, Decision::Hiring));
    };
    Ok((jobs, decision))
}

/// Pazar fiyatı kuralında: fiyat, bir birimin değişken maliyetinin (girdi +
/// ücret, çekirdek kadro hariç) altında mı? Kural yokken fiyat maliyet-artıdır,
/// hiç sorulmaz.
fn is_below_cost(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
) -> Result<bool, CompanyError> {
    if rules.market_price.is_none() {
        return Ok(false);
    }
    let cost = unit_cost(
        now.labor_wage,
        now.input_cost,
        company.expected_yield_bps,
        rules,
    )?;
    Ok(company.price < cost)
}

/// Çekirdek kadronun işleri, beklenen dolulukla; en az bir (bekçi).
fn core_jobs(company: &Company, rules: &TypeRules) -> Result<u64, CompanyError> {
    Ok(jobs_for(rules.core_crew, company.expected_fill_bps)?.max(1))
}

/// Girdilerin ve hasadın bu ay izin verdiği iş ve hiç üretemiyor mu. İş:
/// çekirdek kadro + izin verilen çıktıyı yapan işçiler, beklenen dolulukla
/// (yukarı); en az çekirdek kadro (en az bir). İzin verilen çıktı iki sınırın
/// küçüğüdür:
/// - *girdi:* girdilerin ay başı stoğunun yettiği (`Conditions::allowed`;
///   girdisiz türde sınır yok);
/// - *hasat:* kötü hasatta (normalin altında) toprağın verdiği ürün,
///   hedef × hasat (`market::crop`). Kötü hasatta işçi verimi normaldir ama
///   ürün azdır: fazla el daha çok ürün getirmez (Victoria 3: kıt girdi
///   istihdamı düşürür). Hasat 0 ise hiç üretemez.
pub(crate) fn input_limit(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    target: u64,
) -> Result<(u64, bool), CompanyError> {
    let keep = core_jobs(company, rules)?;
    let per_worker = crate::market::per_worker(now.harvest_bps, rules)?;
    if per_worker == 0 {
        return Ok((keep, true));
    }
    let crop = crate::market::crop(target, now.harvest_bps)?
        .map(|crop| crop.div_ceil(rules.output_per_worker));
    let input = match now.allowed {
        None => None,
        Some(allowed) => {
            let makers = (u128::from(allowed) * u128::from(BPS)).div_ceil(u128::from(per_worker));
            Some(u64::try_from(makers).map_err(|_| CompanyError::Overflow)?)
        }
    };
    let Some(makers) = crop.into_iter().chain(input).min() else {
        return Ok((u64::MAX, false));
    };
    let jobs = jobs_for(add(makers, rules.core_crew)?, company.expected_fill_bps)?;
    Ok((jobs.max(keep), input == Some(0)))
}

/// Kadro kararının girdi sınırı (Victoria 3: bina girdisinin izin verdiği kadar
/// çalıştırır; girdi kıtlığı üretimi ve istihdamı düşürür, bina yaşar). Hiç
/// üretemeyen tesis çekirdek kadroya iner ama işini artırmaz (`Idle`); girdisi
/// ya da hasadı kısılan tesisin işleri izin verilene iner (`InputLimited`).
/// Girdi dönünce kısıt yüzünden kapanan işler yeniden açılır (`choose`).
fn limited(
    company: &Company,
    now: &Conditions,
    rules: &TypeRules,
    target: u64,
    (wanted, decision): (u64, Decision),
) -> Result<(u64, Decision), CompanyError> {
    Ok(match input_limit(company, now, rules, target)? {
        (limit, true) => (wanted.min(limit), Decision::Idle),
        (limit, false) if limit < wanted => (limit, Decision::InputLimited),
        _ => (wanted, decision),
    })
}

/// Kadronun, kapasitenin ne kadarını istediğine göre büyüme ve küçülme sayaçları.
/// Kapalı tesiste (iş yeri ve yapımı yok) sayaçlar değişmez. Girdisi kısılmış
/// tesis büyümek istemez (dolu sayacı sıfırlanır) ve boş kapasitesi kaldırılacak
/// boşluk sayılmaz (boşluk sayacı durur): talebi var, girdisi yok.
pub(crate) fn capacity_streaks(
    company: &Company,
    needed: u64,
    streaks: &Streaks,
    rules: &TypeRules,
) -> Result<Streaks, CompanyError> {
    let capacity = company.planned_capacity()?;
    if capacity == 0 {
        return Ok(*streaks);
    }
    if streaks.limited > 0 {
        return Ok(Streaks {
            busy: 0,
            ..*streaks
        });
    }
    let used = ratio(needed, u64::from(BPS), capacity)?;
    Ok(Streaks {
        busy: count(used >= u64::from(rules.busy_use_bps), streaks.busy),
        idle: count(used < u64::from(rules.idle_use_bps), streaks.idle),
        ..*streaks
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CompanyRules, Kind, Project, company::PROFIT_MONTHS};

    /// Bu testlerin sayıları çekirdek kadrosuz tesise göredir.
    fn rules() -> TypeRules {
        TypeRules {
            core_crew: 0,
            ..TypeRules::shipped(Kind::FOOD)
        }
    }

    const NOW: Conditions = Conditions {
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
    };

    /// Çekirdek kadro iş açar, mal üretmez ve az satan tesisin malını
    /// pahalılaştırır.
    #[test]
    fn the_core_crew_adds_jobs_and_cost_but_no_output() {
        let (none, core) = (
            rules(),
            TypeRules {
                core_crew: 6,
                ..rules()
            },
        );
        let needed = |rules| plan(&company(), &NOW, rules).unwrap().needed;
        assert_eq!(needed(&core), needed(&none) + 6);
        let made = |rules| {
            let cash = u64::MAX / 2;
            crate::market::produce(&company(), &NOW, 100, 0, cash, 9_000, rules)
                .unwrap()
                .made
        };
        assert_eq!((made(&none), made(&core)), (2_800, 94 * 28));
        let cost = |demand, rules: &TypeRules| {
            let company = Company {
                expected_demand: demand,
                ..company()
            };
            crate::market::learn(&company, &NOW, demand, rules)
                .unwrap()
                .unit_cost
        };
        let plain = cost(2_800, &none);
        assert_eq!(cost(280, &none), plain);
        assert_eq!(cost(2_800, &core), plain + (6 * NOW.wage).div_ceil(2_800));
        assert_eq!(cost(280, &core), plain + (6 * NOW.wage).div_ceil(280));
    }

    /// 100 işi ve tam 100 işçilik talebi olan şirket.
    fn company() -> Company {
        Company {
            cash: 100 * NOW.wage * 3,
            stock: 4_200,
            jobs: 100,
            staff: 100,
            skilled: 0,
            capacity: 120,
            level_places: 1,
            project: None,
            price: 1_163,
            expected_demand: 2_800,
            expected_yield_bps: 10_000,
            expected_fill_bps: 10_000,
            streaks: Streaks::default(),
            profits: [0; PROFIT_MONTHS],
            premium_bps: 0,
            move_carry: 0,
            staff_part: 0,
            wanted: None,
            grant: None,
            founding: None,
            public_grant: None,
        }
    }

    /// Talep 110 işçilik; işçi eksiği `months` aydır sürüyor.
    fn short(months: u32) -> Company {
        Company {
            expected_demand: 3_080,
            stock: 4_620,
            streaks: Streaks {
                short_staff: months,
                ..Streaks::default()
            },
            ..company()
        }
    }

    fn decide(company: &Company) -> (u64, Decision) {
        let plan = plan(company, &NOW, &rules()).unwrap();
        (plan.jobs, plan.decision)
    }

    /// Yeni açılan (işi ve işçisi olmayan) tesis gereken işleri bir kerede, iş
    /// yeri kadar açar; parası yetmeyen (durmuş) tesis açamaz. Kapalı tesis açmaz.
    #[test]
    fn a_newly_opened_facility_opens_its_jobs_at_once() {
        let opened = Company {
            jobs: 0,
            staff: 0,
            ..short(0)
        };
        assert_eq!(decide(&opened), (110, Decision::Hiring));
        let small = Company {
            capacity: 44,
            ..opened.clone()
        };
        assert_eq!(decide(&small), (44, Decision::Hiring));
        let broke = Company {
            cash: NOW.wage - 1,
            ..opened.clone()
        };
        assert_eq!(decide(&broke), (0, Decision::CashLimit));
        let shut = Company {
            capacity: 0,
            ..opened
        };
        assert_eq!(decide(&shut), (0, Decision::Closed));
    }

    /// Üretemeyen tesis (hasat ya da girdi yok) yalnız çekirdek kadroyu (en az
    /// bir kişi) tutar: girdi sınırının sıfır ucu. Eski metin: "üretim dönünce
    /// boşalmış şirket gibi iş açar"; yeni kural: normal hızla açar
    /// (`a_limited_plant_rehires_at_the_normal_speed`).
    #[test]
    fn a_facility_that_cannot_make_anything_keeps_only_its_core() {
        let idle_now = Conditions {
            allowed: Some(0),
            ..NOW
        };
        let idle = |company: &Company, rules: &TypeRules| {
            let p = plan(company, &idle_now, rules).unwrap();
            (p.jobs, p.decision)
        };
        assert_eq!(idle(&company(), &rules()), (1, Decision::Idle));
        let core = TypeRules {
            core_crew: 6,
            ..rules()
        };
        assert_eq!(idle(&company(), &core), (6, Decision::Idle));
        let tiny = Company {
            jobs: 3,
            staff: 3,
            ..company()
        };
        assert_eq!(idle(&tiny, &core), (3, Decision::Idle), "artmaz");
        let barren = Conditions {
            harvest_bps: 0,
            ..NOW
        };
        let p = plan(&company(), &barren, &core).unwrap();
        assert_eq!((p.jobs, p.decision), (6, Decision::Idle), "hasat yok");
    }

    /// Girdisi kısılan tesis yalnız girdisinin bu ay yettiği kadar iş tutar:
    /// çekirdek kadro + girdinin yettiği çıktıyı bu ayın hasadıyla yapan
    /// işçiler, beklenen dolulukla (yukarı). Girdisi yetiyorsa karar değişmez.
    #[test]
    fn a_plant_employs_only_as_far_as_its_inputs_allow() {
        let with = |company: &Company, now: Conditions, rules: &TypeRules| {
            let p = plan(company, &now, rules).unwrap();
            (p.jobs, p.decision)
        };
        let allowed = |units| Conditions {
            allowed: Some(units),
            ..NOW
        };
        let limited = Decision::InputLimited;
        assert_eq!(with(&company(), allowed(1_120), &rules()), (40, limited));
        assert_eq!(with(&company(), allowed(1_121), &rules()), (41, limited));
        assert_eq!(
            with(&company(), allowed(2_800), &rules()),
            (100, Decision::Steady)
        );
        let core = TypeRules {
            core_crew: 6,
            ..rules()
        };
        assert_eq!(with(&company(), allowed(1_120), &core), (46, limited));
        let half = Conditions {
            harvest_bps: 5_000,
            ..allowed(1_120)
        };
        assert_eq!(
            with(&company(), half, &rules()),
            (40, limited),
            "verim normal"
        );
        let poor = Conditions {
            harvest_bps: 2_000,
            ..allowed(1_120)
        };
        assert_eq!(
            with(&company(), poor, &rules()),
            (20, limited),
            "ürün sınırlar"
        );
        let unfilled = Company {
            expected_fill_bps: 8_000,
            ..company()
        };
        assert_eq!(with(&unfilled, allowed(1_120), &rules()), (50, limited));
    }

    /// Kötü hasatta tesis eksik verimi daha çok işçiyle kapatmaya çalışmaz:
    /// işi, hedef × hasat kadar ürünü normal verimle toplayan işçidir (yarım
    /// hasatta hedefin yarısı); hasat normalken karar değişmez.
    #[test]
    fn a_bad_harvest_adds_no_hands() {
        let farm = |yield_bps| Company {
            capacity: 300,
            price: 3_000,
            expected_yield_bps: yield_bps,
            streaks: Streaks {
                short_staff: 5,
                ..Streaks::default()
            },
            ..short(5)
        };
        let half = Conditions {
            harvest_bps: 5_000,
            ..NOW
        };
        let decide = |company: &Company, now: &Conditions| {
            let p = plan(company, now, &rules()).unwrap();
            (p.jobs, p.decision, p.needed)
        };
        let crop = (55, Decision::InputLimited, 220);
        assert_eq!(decide(&farm(5_000), &half), crop);
        let normal = (110, Decision::Hiring, 110);
        assert_eq!(decide(&farm(10_000), &NOW), normal);
    }

    /// Kısıt ayı sayılır ve son "işler dolu" indirimi unutulur: girdi yüzünden
    /// kapanan işler maaşın geri alınmasını tetiklemez.
    #[test]
    fn a_limited_month_is_counted_and_forgets_the_pay_cut() {
        let cut = crate::company::Cut {
            staff: 95,
            from_bps: 600,
            undone: false,
        };
        let remembered = Company {
            streaks: Streaks {
                cut: Some(cut),
                ..Streaks::default()
            },
            ..company()
        };
        let limited = Conditions {
            allowed: Some(1_120),
            ..NOW
        };
        let p = plan(&remembered, &limited, &rules()).unwrap();
        assert_eq!((p.streaks.limited, p.streaks.cut), (1, None));
        let p = plan(&remembered, &NOW, &rules()).unwrap();
        assert_eq!((p.streaks.limited, p.streaks.cut), (0, Some(cut)));
    }

    /// Girdi dönünce kısıt yüzünden kapanan işler beklemeden, girdinin yettiği
    /// kadar yeniden açılır (iş yerleriyle sınırlı); kısıtı hiç olmamış tesis
    /// normal hızla açar.
    #[test]
    fn a_limited_plant_reopens_its_jobs_as_inputs_return() {
        let limited = Company {
            jobs: 40,
            staff: 40,
            streaks: Streaks {
                short_staff: 5,
                limited: 5,
                ..Streaks::default()
            },
            ..company()
        };
        let p = plan(&limited, &NOW, &rules()).unwrap();
        assert_eq!(
            (p.jobs, p.decision, p.streaks.limited),
            (100, Decision::Hiring, 0)
        );
        let partly = Conditions {
            allowed: Some(1_960),
            ..NOW
        };
        let p = plan(&limited, &partly, &rules()).unwrap();
        assert_eq!((p.jobs, p.decision), (70, Decision::InputLimited));
        let small = Company {
            capacity: 60,
            ..limited.clone()
        };
        let p = plan(&small, &NOW, &rules()).unwrap();
        assert_eq!((p.jobs, p.streaks.restarting), (60, 1), "iş yeri yetmiyor");
        let restarting = Company {
            streaks: Streaks {
                short_staff: 5,
                restarting: 2,
                ..Streaks::default()
            },
            ..limited.clone()
        };
        let p = plan(&restarting, &NOW, &rules()).unwrap();
        assert_eq!((p.jobs, p.streaks.restarting), (100, 0));
        let never = Company {
            streaks: Streaks {
                short_staff: 5,
                ..Streaks::default()
            },
            ..limited
        };
        let p = plan(&never, &NOW, &rules()).unwrap();
        assert_eq!((p.jobs, p.decision), (46, Decision::Hiring), "normal hız");
        assert_eq!(p.streaks.restarting, 0, "kısıtı olmamış");
    }

    #[test]
    fn small_gaps_are_ignored_and_large_gaps_must_last() {
        assert_eq!(decide(&company()), (100, Decision::Steady));
        assert_eq!(decide(&short(0)), (100, Decision::Waiting));
        assert_eq!(decide(&short(1)), (106, Decision::Hiring));
        let extra = |months| Company {
            expected_demand: 2_520,
            stock: 3_780,
            streaks: Streaks {
                extra_staff: months,
                ..Streaks::default()
            },
            ..company()
        };
        assert_eq!(decide(&extra(1)), (100, Decision::Waiting));
        assert_eq!(decide(&extra(2)), (95, Decision::Cutting));
    }

    #[test]
    fn unfilled_jobs_are_expected() {
        let company = Company {
            expected_fill_bps: 8_000,
            ..company()
        };
        assert_eq!(plan(&company, &NOW, &rules()).unwrap().needed, 125);
    }

    #[test]
    fn hiring_needs_profit_cash_and_places() {
        let cheap = Company {
            price: 1_070,
            ..short(1)
        };
        assert_eq!(decide(&cheap), (100, Decision::NotProfitable));
        let full = Company {
            capacity: 100,
            ..short(1)
        };
        assert_eq!(decide(&full), (100, Decision::NoPlaces));
        let poor = Company {
            cash: 99 * NOW.wage - 1,
            ..company()
        };
        assert_eq!(decide(&poor), (98, Decision::CashLimit));
    }

    /// Ham madde yokken daha çok işçi daha çok gıda yapamaz.
    #[test]
    fn hiring_needs_materials() {
        let now = Conditions {
            has_materials: false,
            ..NOW
        };
        let plan = plan(&short(1), &now, &rules()).unwrap();
        assert_eq!((plan.jobs, plan.decision), (100, Decision::NoMaterials));
    }

    #[test]
    fn losses_matter_only_when_cash_is_low() {
        let rules = rules().with_common(|common| CompanyRules {
            reserve_months: 4,
            ..common
        });
        let with = |loss, months: u64| {
            let mut company = short(1);
            company.cash = months * 100 * NOW.wage + NOW.wage / 2;
            company.streaks.loss = loss;
            let plan = plan(&company, &NOW, &rules).unwrap();
            (plan.jobs, plan.decision)
        };
        assert_eq!(with(1, 1), (100, Decision::SavingCash));
        assert_eq!(with(3, 1), (95, Decision::CuttingLosses));
        assert_eq!(with(3, 2), (106, Decision::Hiring));
    }

    /// Girdisi kısılmış tesis büyümek istemez (dolu sayılmaz) ve boş kapasitesi
    /// kaldırılacak boşluk sayılmaz (boşluk sayacı durur).
    #[test]
    fn a_limited_plant_neither_grows_nor_counts_as_idle() {
        let before = Streaks {
            busy: 5,
            idle: 7,
            ..Streaks::default()
        };
        let limited = Streaks {
            limited: 1,
            ..before
        };
        let at = |needed, streaks: &Streaks| {
            let s = capacity_streaks(&company(), needed, streaks, &rules()).unwrap();
            (s.busy, s.idle)
        };
        assert_eq!(at(115, &before), (6, 0));
        assert_eq!(at(115, &limited), (0, 7));
        assert_eq!(at(10, &before), (0, 8));
        assert_eq!(at(10, &limited), (0, 7));
    }

    /// Yapımı süren iş yerleri sayılmazsa şirket gereğinden fazla büyür.
    #[test]
    fn unfinished_places_count_as_capacity() {
        let busy = |company: &Company| {
            let streaks = capacity_streaks(company, 110, &Streaks::default(), &rules());
            streaks.unwrap().busy
        };
        let building = Company {
            project: Some(Project {
                places: 6,
                months_left: 3,
                firm: None,
                public: false,
            }),
            ..company()
        };
        assert_eq!((busy(&company()), busy(&building)), (1, 0));
    }

    /// Parasızlıktan boşalan şirket, para gelince iş yerlerinin %5'i kadar
    /// hızla iş açar; o anki iş sayısına bağlı olsaydı ayda 1 iş açardı.
    #[test]
    fn an_emptied_company_hires_by_its_size() {
        let empty = Company {
            jobs: 1,
            staff: 1,
            capacity: 200,
            streaks: Streaks {
                short_staff: 10,
                ..Streaks::default()
            },
            ..company()
        };
        let planned = plan(&empty, &NOW, &rules()).unwrap();
        assert_eq!((planned.jobs, planned.decision), (11, Decision::Hiring));
    }

    /// Ham madde yokken süren zararda kasanın erimesi beklenmez; yoksa son para
    /// maaşa gider ve gelen ham madde işlenemez.
    #[test]
    fn losses_without_materials_cut_jobs_before_cash_runs_out() {
        let decide = |loss, has_materials| {
            let mut company = company();
            company.cash = 100 * 100 * NOW.wage;
            company.streaks.loss = loss;
            let now = Conditions {
                has_materials,
                ..NOW
            };
            let plan = plan(&company, &now, &rules()).unwrap();
            (plan.jobs, plan.decision)
        };
        assert_eq!(decide(3, false), (95, Decision::CuttingLosses));
        assert_eq!(decide(2, false), (100, Decision::Steady));
        assert_eq!(decide(3, true), (100, Decision::Steady));
    }

    /// Pazar fiyatı kuralında fiyatı birim değişken maliyetin (girdi + ücret;
    /// burada 1.070) altında kalan tesis kadroyu adım adım küçültür; çekirdek
    /// kadronun altına inmez. Kural yokken (maliyet-artı fiyat) hiçbir şey
    /// değişmez.
    #[test]
    fn a_price_taker_below_its_variable_cost_cuts_staff() {
        let market = rules().with_common(|common| CompanyRules {
            market_price: Some(crate::pricing::MarketPriceRules {
                price_follow_bps: 2_500,
                market_low_bps: 2_500,
                market_high_bps: 17_500,
            }),
            ..common
        });
        let at = |price, rules: &TypeRules| {
            let company = Company { price, ..company() };
            let plan = plan(&company, &NOW, rules).unwrap();
            (plan.jobs, plan.decision)
        };
        assert_eq!(at(1_069, &market), (95, Decision::BelowCost));
        assert_eq!(at(1_070, &market), (100, Decision::Steady));
        assert_eq!(at(1_069, &rules()), (100, Decision::Steady));
        let core = TypeRules {
            core_crew: 98,
            ..market
        };
        assert_eq!(at(1_069, &core).1, Decision::BelowCost);
        assert_eq!(at(1_069, &core).0, 98, "çekirdek kadronun altına inmez");
    }

    /// Kapalı tesis (seviyesiz, yapımsız) iş açmaz; kasası olsa da.
    #[test]
    fn a_closed_facility_opens_no_jobs() {
        let closed = Company {
            capacity: 0,
            jobs: 0,
            staff: 0,
            ..company()
        };
        let planned = plan(&closed, &NOW, &rules()).unwrap();
        assert_eq!((planned.jobs, planned.decision), (0, Decision::Closed));
        let streaks = capacity_streaks(&closed, 10, &closed.streaks, &rules()).unwrap();
        assert_eq!(streaks, closed.streaks, "kapalı tesisin sayaçları durur");
        let building = Company {
            project: Some(crate::Project {
                places: 10,
                months_left: 2,
                firm: None,
                public: false,
            }),
            ..closed
        };
        assert_ne!(
            plan(&building, &NOW, &rules()).unwrap().decision,
            Decision::Closed
        );
    }
}
