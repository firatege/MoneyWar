use super::*;

fn society() -> State {
    let json = include_str!("../../../../moneywar-society/scenarios/baseline.json");
    let scenario = moneywar_society::Scenario::from_json(json).unwrap();
    State::new(&scenario).unwrap()
}

fn rules(need_months: u32) -> EducationDemand {
    EducationDemand {
        need_months,
        step_bps: 500,
        max_bps: 1_000,
        cost_wage_bps: 1_500,
    }
}

const NEEDS: [Need; N] = [Need {
    students: 1_000,
    wage: 10_000,
    level_bps: BPS,
}; N];

/// Her ay aynı boş işle `months` ay; her ayın kaydı.
fn months(rules: &EducationDemand, vacancies: u64, cap: u64, count: u32) -> Vec<Plan> {
    let state = society();
    let mut book = Book {
        vacancies: [[vacancies; LEVELS]; N],
        ..Book::default()
    };
    (1..=count)
        .map(|month| {
            let plan = plan(rules, (&book, &state), (&NEEDS, cap), (7, month)).unwrap();
            book = Book {
                vacancies: [[vacancies; LEVELS]; N],
                ..plan.book.clone()
            };
            plan
        })
        .collect()
}

/// Açık 12 aylık ortalamayla ölçülür; `need_months` ay üst üste artıysa okul
/// açılır, sayaç sıfırlanır; tavana kadar adım adım.
#[test]
fn a_lasting_gap_opens_schools() {
    let plans = months(&rules(3), 1_000_000, u64::MAX, 30);
    let opened = |p: &Plan| p.report.regions[0][0].opened_bps;
    // 12. ayda ortalama başlar; 12, 13, 14 → 14. ayda açılır.
    assert!(plans[..13].iter().all(|p| opened(p) == 0));
    assert_eq!(plans[11].report.regions[0][0].months, 1);
    assert_eq!(opened(&plans[13]), 500);
    assert_eq!(plans[13].report.regions[0][0].months, 0);
    assert_eq!(opened(&plans[16]), 500);
    // Tavan 1.000: üçüncü adım yok; açılan kapanmaz.
    assert!(plans[17..].iter().all(|p| opened(p) == 0));
    let last = &plans[29];
    assert_eq!(last.report.regions[0][0].shift_bps, 1_000);
    assert_eq!(last.schools[0].lise_bps, 1_000);
    assert_eq!(last.schools[0].higher_bps, 1_000);
    // Bedel: 1.000 öğrenci × 10.000 × %15 × (%10 + 2 × %10).
    assert_eq!(last.schools[0].spent, 450_000);
}

/// Açık yoksa (işsiz boş işten çok) okul açılmaz, para harcanmaz.
#[test]
fn no_gap_no_school() {
    let plans = months(&rules(1), 0, u64::MAX, 30);
    assert!(plans.iter().all(|p| {
        p.schools.iter().all(|s| s.spent == 0 && s.lise_bps == 0)
            && p.report.regions.iter().flatten().all(|l| l.gap <= 0)
    }));
}

/// Tavan adımın bedeline yetmezse açılmaz; açılmış okulların bedeli tavanı
/// aşarsa o ay paylar aynı oranda küçülür.
#[test]
fn the_cap_limits_schools() {
    let plans = months(&rules(1), 1_000_000, 0, 20);
    assert!(plans.iter().all(|p| p.schools.iter().all(|s| s.spent == 0)));
    let rules = rules(1);
    let shift = [[1_000, 0]; N];
    let applied = afford(&rules, &shift, (&NEEDS, 7 * 75_000)).unwrap();
    assert_eq!(applied, [[500, 0]; N]);
    assert!(total(&rules, &applied, &NEEDS).unwrap() <= 7 * 75_000);
}

/// Yeni yetişkinlerin payı temel eğitimden kayar; kayma yoksa girdi aynı.
#[test]
fn schools_shift_the_entrants() {
    let json = include_str!("../../../../moneywar-society/scenarios/baseline.json");
    let scenario = moneywar_society::Scenario::from_json(json).unwrap();
    let input = scenario.input(1);
    let none = [SchoolReport::default(); N];
    assert_eq!(educate(input.clone(), &none), input);
    let some = [SchoolReport {
        lise_bps: 500,
        higher_bps: 300,
        ..SchoolReport::default()
    }; N];
    let [b, l, h] = input.regions[0].economy.entrant_education_bps;
    let out = educate(input, &some);
    assert_eq!(
        out.regions[0].economy.entrant_education_bps,
        [b - 800, l + 500, h + 300]
    );
}

/// Ülkede kural açıkken kalite kuralı harcamaz; her ay kayıt yazılır, açık 12
/// ay dolmadan ölçülmez, okul bedeli bölgenin eğitim harcamasıdır.
#[test]
fn the_rule_replaces_the_quality_rule() {
    let [country, _] = crate::trace::country_rule_sets().unwrap();
    let state = country.state.clone().unwrap();
    let rules = crate::CompanyRules {
        state: Some(crate::StateRules {
            education: Some(super::super::EducationRules {
                step_bps: 1_000,
                max_bps: 10_000,
                cost_wage_bps: 500,
            }),
            education_demand: Some(rules(1)),
            ..state
        }),
        ..country
    };
    let game = &crate::trace::country_games().unwrap()[0];
    let sim = crate::Simulation::new(&game.scenario, &rules).unwrap();
    let history = sim.run(48).unwrap();
    for (m, report) in history.reports().iter().enumerate() {
        let s = &report.state;
        let education = s.education.as_ref().unwrap();
        assert!(s.schools.iter().all(|x| x.quality_bps == 0));
        for (school, levels) in s.schools.iter().zip(&education.regions) {
            assert_eq!(
                [school.lise_bps, school.higher_bps],
                levels.map(|l| l.applied_bps)
            );
            assert!(levels.iter().all(|l| l.applied_bps <= l.shift_bps));
            if m < WINDOW - 1 {
                assert!(levels.iter().all(|l| l.gap == 0 && l.months == 0));
            }
        }
    }
}
