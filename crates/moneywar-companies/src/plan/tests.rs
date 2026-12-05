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

/// Pazar fiyatı kuralı, 2.500 / 2.500 / 17.500.
fn market() -> TypeRules {
    rules().with_common(|common| CompanyRules {
        market_price: Some(crate::pricing::MarketPriceRules {
            price_follow_bps: 2_500,
            market_low_bps: 2_500,
            market_high_bps: 17_500,
        }),
        ..common
    })
}

/// Pazar fiyatı kuralında fiyat maliyetin altındayken kapanan işler hatırlanır;
/// fiyat maliyeti karşılayınca talebin istediği kadar beklemeden yeniden açılır
/// (Victoria 3: kârlı olunca hemen işe alır). Fiyat hâlâ maliyetin altındaysa
/// açılmaz. Kural yokken aynı tesis normal hızla (bekleyerek) açar.
#[test]
fn jobs_cut_below_cost_reopen_at_once_when_the_price_covers_cost() {
    let cheap = Company {
        price: 1_069,
        ..company()
    };
    let cut = plan(&cheap, &NOW, &market()).unwrap();
    assert_eq!(
        (cut.jobs, cut.decision, cut.streaks.restarting),
        (95, Decision::BelowCost, 1)
    );
    let after = Company {
        jobs: 95,
        staff: 95,
        streaks: cut.streaks,
        ..company()
    };
    let p = plan(&after, &NOW, &market()).unwrap();
    assert_eq!((p.jobs, p.decision), (100, Decision::Hiring));
    let still = Company {
        price: 1_069,
        ..after.clone()
    };
    let p = plan(&still, &NOW, &market()).unwrap();
    assert_eq!((p.jobs, p.decision), (91, Decision::BelowCost), "açmaz");
    let plain = Company {
        streaks: Streaks::default(),
        ..after
    };
    let p = plan(&plain, &NOW, &rules()).unwrap();
    assert_eq!((p.jobs, p.decision), (95, Decision::Waiting), "kural yok");
}

/// Pazar fiyatı kuralında kasa sınırı da işleri talepten başka bir sebeple
/// kapatır: eksik kasadan sonraki işlerle ölçülür ve para gelince işler bir
/// kerede açılır. Kural yokken kasa sınırı hatırlanmaz; işler adım adım açılır.
#[test]
fn jobs_held_back_by_cash_reopen_at_once_when_money_comes() {
    let poor = Company {
        cash: 90 * NOW.wage,
        ..short(0)
    };
    let held = |rules: &TypeRules| {
        let p = plan(&poor, &NOW, rules).unwrap();
        assert_eq!((p.jobs, p.decision), (90, Decision::CashLimit));
        p.streaks
    };
    let next = |rules: &TypeRules| {
        let company = Company {
            jobs: 90,
            staff: 90,
            streaks: held(rules),
            ..short(0)
        };
        let p = plan(&company, &NOW, rules).unwrap();
        (p.jobs, p.decision, p.streaks.restarting)
    };
    assert_eq!(held(&market()).restarting, 1);
    assert_eq!(next(&market()), (110, Decision::Hiring, 0));
    assert_eq!(held(&rules()).restarting, 0, "kural yok");
    assert_eq!(next(&rules()), (96, Decision::Hiring, 0), "kural yok");
}
