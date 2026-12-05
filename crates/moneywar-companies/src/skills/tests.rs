use super::*;

fn skills(t: u32, p: u32) -> Skills {
    Skills::new(Some(SkillRules {
        technical_bps: t,
        professional_bps: p,
    }))
    .unwrap()
}

/// Karışım işleri böler: nitelikli paylar aşağı yuvarlanır, kalan geneldir.
#[test]
fn the_mix_splits_the_jobs() {
    let steel = skills(2_500, 500);
    assert_eq!(steel.posts(100).unwrap(), [25, 5]);
    assert_eq!(steel.general(100).unwrap(), 70);
    assert_eq!(steel.posts(7).unwrap(), [1, 0]);
    assert_eq!(steel.general(7).unwrap(), 6);
    let plain = Skills::new(None).unwrap();
    assert_eq!(
        (plain.posts(100).unwrap(), plain.general(100).unwrap()),
        ([0, 0], 100)
    );
}

/// Bir işin maaşı karışımla: nitelikli işler toplumun maaşı (en az tesisinki),
/// yukarı yuvarlanır; işlerin gerçek maaşı `jobs × bu`'yu aşmaz. Karışımsız
/// türde tesisin maaşı.
#[test]
fn a_job_costs_the_mix_of_wages() {
    let steel = skills(2_500, 500);
    let society = [13_000, 18_000];
    // 9.500 × 0,70 + 13.000 × 0,25 + 18.000 × 0,05 = 10.800
    assert_eq!(steel.labor_wage(9_500, society).unwrap(), 10_800);
    // Tesisin maaşı nitelikli maaşı aşınca nitelikli iş de en az onunla sayılır.
    assert_eq!(steel.labor_wage(20_000, society).unwrap(), 20_000);
    assert_eq!(skills(0, 0).labor_wage(9_500, society).unwrap(), 9_500);
    assert_eq!(skills(1, 0).labor_wage(9_500, society).unwrap(), 9_501);
    for jobs in [1, 7, 33, 100] {
        let [t, p] = steel.posts(jobs).unwrap();
        let general = steel.general(jobs).unwrap();
        let paid = general * 9_500 + Skills::skilled_pay([t, p], society).unwrap();
        assert!(paid <= jobs * steel.labor_wage(9_500, society).unwrap());
    }
}

/// Paylar toplamı en çok %50.
#[test]
fn the_mix_is_bounded() {
    let rules = |t, p| {
        Skills::new(Some(SkillRules {
            technical_bps: t,
            professional_bps: p,
        }))
    };
    assert!(rules(4_000, 1_000).is_ok());
    assert!(rules(4_000, 1_001).is_err());
}

/// Bölgenin çalışanları işlerin payına göre bölünür; tesisin payı işini aşmaz,
/// işi olmayan iş türünde dolu iş yoktur.
#[test]
fn the_workers_are_split_by_posts() {
    let market = SkillMarket {
        employed: [900, 0],
        posts: [1_000, 0],
    };
    assert_eq!(market.filled([100, 5]).unwrap(), [90, 0]);
    let full = SkillMarket {
        employed: [1_000, 10],
        posts: [1_000, 10],
    };
    assert_eq!(full.filled([3, 10]).unwrap(), [3, 10]);
}

/// Ülke kuralları, iki türün karışımı yazılmış.
fn country_with_skills() -> crate::CompanyRules {
    let [country, _] = crate::trace::country_rule_sets().unwrap();
    let mix = |id: &str, t, p| {
        let at = country.facilities.iter().position(|f| f.id == id).unwrap();
        (
            at,
            SkillRules {
                technical_bps: t,
                professional_bps: p,
            },
        )
    };
    let mixes = [
        mix("steel_mill", 2_500, 500),
        mix("chemical_plant", 3_000, 1_500),
    ];
    let mut rules = country;
    for (at, m) in mixes {
        rules.facilities[at].skills = Some(m);
    }
    rules
}

/// Tesisin işleri karışımla bölünür: nitelikli payı toplumun teknik ve uzmanlık
/// işlerine, senaryonun sabit işlerinin üstüne yazılır; dolu nitelikli iş işi
/// aşmaz; tesis genel işçisine kendi maaşını, nitelikli işçisine toplumun o
/// işteki maaşını öder (defterler koşuda denetlenir).
#[test]
fn plants_post_skilled_jobs_on_top_of_the_scenario() {
    let rules = country_with_skills();
    let game = &crate::trace::country_games().unwrap()[0];
    let sim = crate::Simulation::new(&game.scenario, &rules).unwrap();
    let history = sim.run(36).unwrap();
    let mut filled = 0;
    for (m, report) in history.reports().iter().enumerate() {
        let month = u32::try_from(m + 1).unwrap();
        let input = game.scenario.input(month);
        for region in moneywar_society::Region::ALL {
            let i = region.index();
            let plants = &report.facilities[i];
            let posted =
                |j: usize| -> u64 { plants.iter().map(|f| f.company.skilled_posts[j]).sum() };
            for (j, job) in SKILLED.iter().enumerate() {
                let scenario = input.regions[i].economy.posts[*job as usize];
                assert_eq!(
                    report.society.labor[i].posts[*job as usize],
                    scenario + posted(j)
                );
            }
            for f in plants {
                let c = &f.company;
                assert!(c.skilled[0] <= c.skilled_posts[0] && c.skilled[1] <= c.skilled_posts[1]);
                let society = SKILLED.map(|job| input.regions[i].economy.wages[job as usize] * 100);
                if c.skilled != [0, 0] {
                    assert_eq!(c.skilled_wages, society);
                }
                let skilled = c.skilled[0] * c.skilled_wages[0] + c.skilled[1] * c.skilled_wages[1];
                assert_eq!(c.wages, c.staff * c.wage + skilled);
                filled += c.skilled[0] + c.skilled[1];
            }
        }
    }
    assert!(filled > 0);
}

/// Karışımı yazılmamış türün tesisi nitelikli iş açmaz.
#[test]
fn general_plants_post_no_skilled_jobs() {
    let [country, _] = crate::trace::country_rule_sets().unwrap();
    let mut country = country;
    for f in &mut country.facilities {
        f.skills = None;
    }
    let game = &crate::trace::country_games().unwrap()[0];
    let sim = crate::Simulation::new(&game.scenario, &country).unwrap();
    let (_, report) = sim.step(&sim.start()).unwrap();
    assert!(
        report
            .facilities
            .iter()
            .flatten()
            .all(|f| { f.company.skilled_posts == [0, 0] && f.company.skilled == [0, 0] })
    );
}
