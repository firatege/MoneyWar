use super::*;
use crate::{finance::tests::ready, finance::tests::rules as food_rules, kinds::Kind};

/// Gönderilen gıda tesisi kuralları, çekirdek kadro `core`.
fn rules(core: u64) -> TypeRules {
    TypeRules {
        core_crew: core,
        ..TypeRules::shipped(Kind::FOOD)
    }
}

/// Kapalı gıda tesisi: seviye 11 iş yeri, beklenen doluluk %95, donmuş fiyatı
/// 2.000.
fn closed() -> Plant {
    Plant {
        kind: Kind::FOOD,
        company: Company {
            price: 2_000,
            capacity: 0,
            level_places: 11,
            jobs: 0,
            staff: 0,
            expected_fill_bps: 9_500,
            streaks: Streaks::default(),
            ..ready()
        },
        materials: Vec::new(),
        input_bps: 10_000,
        base_input_bps: 10_000,
    }
}

/// Maaş 9.500, iş yeri 57.000, dış girdi 328, tahıl (1:1) 402.
fn seen(demand: u64) -> Seen {
    Seen {
        demand,
        sold: 0,
        harvest_bps: 10_000,
        wage: 9_500,
        place_value: 57_000,
        outside_cost: 328,
        inputs: vec![(grain(), Some(402))],
        import_price: None,
    }
}

fn grain() -> Input {
    Input {
        good: Kind::RAW,
        amount_bps: 10_000,
    }
}

fn found(core: u64, seen: &Seen) -> Option<Prospect> {
    prospect(&closed(), seen, &rules(core), true).unwrap()
}

/// İlk adım bir seviyedir (11 iş yeri). Çekirdeksiz: en çok ⌊11 × %95⌋ = 10
/// işçi, 280 birim. Fiyat: işçilik ⌈9.500 / 28⌉ = 340 + 730 = 1.070, × %108,75
/// = 1.163. İş ⌈10 / %95⌉ = 11. Kâr 280 × 1.163 − 11 × 9.500 − 280 × 402 −
/// 280 × 328 = 16.740. Para: yapım 11 × 57.000 + açılış 3 × 104.500.
#[test]
fn the_first_step_is_priced_at_cost_plus_and_pays_all_its_jobs() {
    let p = found(0, &seen(10_000)).unwrap();
    assert_eq!((p.levels, p.places, p.sales, p.jobs), (1, 11, 280, 11));
    assert_eq!((p.price, p.wages, p.materials), (1_163, 104_500, 112_560));
    assert_eq!(p.profit(10_000).unwrap(), 16_740);
    assert_eq!((p.construction, p.start_cash), (627_000, 313_500));
    assert_eq!(p.money().unwrap(), 940_500);
}

/// Satış alıcıların yerelde alamadığıdır (talep − satış).
#[test]
fn sales_are_what_local_buyers_do_not_get() {
    let partly = Seen {
        sold: 9_800,
        ..seen(10_000)
    };
    // 200 birim: 8 yapan, 9 iş; kâr 200 × 1.163 − 9 × 9.500 − 200 × 730 = 1.100.
    let p = found(0, &partly).unwrap();
    assert_eq!(
        (p.sales, p.jobs, p.profit(10_000).unwrap()),
        (200, 9, 1_100)
    );
    let served = Seen {
        sold: 10_000,
        ..seen(10_000)
    };
    assert_eq!(found(0, &served), None);
}

/// Çekirdek kadro fiyata girer (⌈9.500 × 6 / 112⌉ = 509): 112 birimde kâr pozitif.
/// 30 birimde fiyat çekirdeği taşır ama yukarı yuvarlanan işçiler (2 yapan, 9
/// iş) taşınmaz: tesis zarar eder, kurulmaz.
#[test]
fn core_crew_and_rounded_up_workers_are_real_costs() {
    let p = found(6, &seen(10_000)).unwrap();
    assert_eq!((p.sales, p.jobs, p.price), (112, 11, 1_717));
    assert_eq!(p.profit(10_000).unwrap(), 6_044);
    assert_eq!(found(6, &seen(30)), None);
    // Çekirdeksiz de: 30 birim için 3 iş (1,07 işçinin işi) ödenir, kurulmaz.
    assert_eq!(found(0, &seen(30)), None);
}

/// Talep, kapalı tesisin donmuş fiyatıyla ölçüldü: yeni fiyat (1.163) ondan
/// ya da malın dışarıdan varış fiyatından yüksekse kurulmaz.
#[test]
fn a_dearer_new_price_is_not_founded() {
    let plant = |price| Plant {
        company: Company {
            price,
            ..closed().company
        },
        ..closed()
    };
    let at = |price| prospect(&plant(price), &seen(10_000), &rules(0), true).unwrap();
    assert!(at(1_163).is_some());
    assert_eq!(at(1_162), None);
    // Dışarıdan 1.162'ye geliyorsa alıcılar ucuz alımı sürdürür.
    let with_import = |price| Seen {
        import_price: Some(price),
        ..seen(10_000)
    };
    assert!(found(0, &with_import(1_163)).is_some());
    assert_eq!(found(0, &with_import(1_162)), None);
}

/// Mal dışarıdan geliyorsa alıcılar bugün varış fiyatını öder: yeni fiyat
/// (1.163) donmuş fiyattan (1.000) yüksek olsa da varıştan yüksek değilse
/// kurulur. Hiçbir yerden gelmiyorsa sınır yine donmuş fiyattır.
#[test]
fn a_dear_import_lets_a_price_above_the_frozen_one_found() {
    let plant = Plant {
        company: Company {
            price: 1_000,
            ..closed().company
        },
        ..closed()
    };
    let at = |import_price| {
        let seen = Seen {
            import_price,
            ..seen(10_000)
        };
        prospect(&plant, &seen, &rules(0), true).unwrap()
    };
    assert!(at(Some(1_163)).is_some());
    assert_eq!(at(Some(1_162)), None);
    assert_eq!(at(None), None);
}

/// Pazar fiyatı kuralında yeni tesis fiyat alıcıdır: fiyatı ve geliri kapalı
/// pazarın fiyatıdır (varış fiyatı değil); normal fiyat (1.163) pazarın
/// fiyatını aşıyorsa kurulmaz. Kuruluş denetimi aynı hesabı yeniden yapar.
#[test]
fn a_price_taker_is_founded_at_the_market_price() {
    let market = rules(0).with_common(|common| crate::CompanyRules {
        market_price: Some(crate::MarketPriceRules {
            price_follow_bps: 2_500,
            market_low_bps: 2_500,
            market_high_bps: 17_500,
        }),
        ..common
    });
    let at = |price, import_price| {
        let plant = Plant {
            company: Company {
                price,
                ..closed().company
            },
            ..closed()
        };
        let seen = Seen {
            import_price,
            ..seen(10_000)
        };
        let p = prospect(&plant, &seen, &market, true).unwrap();
        let again = rebuilt(&plant, &seen, &market, (None, None));
        assert_eq!(
            p.as_ref().map(|p| (p.price, p.sales)),
            again.map(|r| (r.price, r.sales))
        );
        p
    };
    let p = at(1_500, Some(1_000)).unwrap();
    // Kâr 280 × 1.500 − 11 × 9.500 − 280 × 402 − 280 × 328 = 111.100.
    assert_eq!((p.price, p.profit(10_000).unwrap()), (1_500, 111_100));
    assert!(at(1_163, None).is_some());
    assert_eq!(at(1_162, Some(5_000)), None);
}

/// Hasat yoksa, girdi gelemiyorsa, tür bölgede yoksa ya da tesis açıksa
/// (ya da kuruluyorsa) hesap yoktur.
#[test]
fn only_a_closed_present_facility_that_can_work_is_founded() {
    let barren = Seen {
        harvest_bps: 0,
        ..seen(10_000)
    };
    assert_eq!(found(0, &barren), None);
    let cut_off = Seen {
        inputs: vec![(grain(), None)],
        ..seen(10_000)
    };
    assert_eq!(found(0, &cut_off), None);
    assert_eq!(
        prospect(&closed(), &seen(10_000), &rules(0), false).unwrap(),
        None
    );
    let open = Plant {
        company: Company {
            capacity: 11,
            ..closed().company
        },
        ..closed()
    };
    assert_eq!(
        prospect(&open, &seen(10_000), &rules(0), true).unwrap(),
        None
    );
    let pending = Plant {
        company: Company {
            founding: Some(Founding {
                places: 11,
                money: 1,
                firm: None,
            }),
            ..closed().company
        },
        ..closed()
    };
    assert_eq!(
        prospect(&pending, &seen(10_000), &rules(0), true).unwrap(),
        None
    );
}

fn firm_rules() -> crate::FirmRules {
    food_rules().firms.unwrap()
}

fn deal_rules() -> crate::DealRules {
    firm_rules().deals.unwrap()
}

/// Firmanın kazancı kendi verimiyle (%91: dış girdi 298): 280 × 30 = 8.400 fazla,
/// 25.140; geri ödeme ⌈940.500 / 25.140⌉ + 6 = 44. Kasası yetmeyen teklif vermez.
#[test]
fn a_firm_offer_pays_back_from_the_expected_profit() {
    let p = found(0, &seen(10_000)).unwrap();
    let (firms, deals) = (firm_rules(), deal_rules());
    let build = offer((0, 3, 0, Kind::FOOD), &p, (&firms, &deals, 6))
        .unwrap()
        .unwrap();
    assert_eq!(
        (build.cost, build.gain, build.payback),
        (940_500, 25_140, 44)
    );
    assert_eq!((build.levels, build.places), (1, 11));
    let tight = crate::DealRules {
        payback_months: 43,
        ..deals
    };
    assert_eq!(
        offer((0, 3, 0, Kind::FOOD), &p, (&firms, &tight, 6)).unwrap(),
        None
    );
    let local = Local {
        facilities: vec![closed()],
        pay_balance: 0,
    };
    let locals: [Local; Region::COUNT] = std::array::from_fn(|_| local.clone());
    let prospects: Prospects = std::array::from_fn(|r| vec![(r == 3).then(|| p.clone())]);
    let rich = Firm { fund: 940_500 };
    let poor = Firm { fund: 940_499 };
    let made = offers(&[rich, poor], (&prospects, &locals), (&firms, &deals, 6)).unwrap();
    assert_eq!(
        made.iter().map(|b| (b.firm, b.region)).collect::<Vec<_>>(),
        vec![(0, 3)]
    );
}

fn one_region(prospect: Option<&Prospect>, waiting: u32) -> ([Local; Region::COUNT], Prospects) {
    let plant = Plant {
        company: Company {
            streaks: Streaks {
                waiting,
                ..Streaks::default()
            },
            ..closed().company
        },
        ..closed()
    };
    let local = Local {
        facilities: vec![plant],
        pay_balance: 0,
    };
    let prospects: Prospects = std::array::from_fn(|_| vec![prospect.cloned()]);
    (std::array::from_fn(|_| local.clone()), prospects)
}

fn settled(prospect: Option<&Prospect>, waiting: u32, taken: &[Build]) -> (Company, Vec<Refound>) {
    let (locals, prospects) = one_region(prospect, waiting);
    let efficiency = firm_rules().input_bps;
    let (locals, records) = settle(locals, &prospects, taken, (&efficiency, 6)).unwrap();
    (locals[0].facilities[0].company.clone(), records)
}

/// Kârlı görünen tesisin sayacı artar; 6. ayda kimse kurmadıysa bağımsızlar
/// kurar (para dışarıdan). Kârlı görünmeyende sayaç sıfırlanır.
#[test]
fn independents_found_after_the_wait() {
    let p = found(0, &seen(10_000)).unwrap();
    let (c, records) = settled(Some(&p), 4, &[]);
    assert_eq!((c.streaks.waiting, c.founding, records.len()), (5, None, 0));
    let (c, records) = settled(Some(&p), 5, &[]);
    let founding = Founding {
        places: 11,
        money: 940_500,
        firm: None,
    };
    assert_eq!(c.founding, Some(founding));
    assert_eq!(
        (c.streaks.waiting, c.price, c.expected_demand),
        (0, 1_163, 280)
    );
    assert_eq!(records.len(), Region::COUNT);
    assert_eq!(
        (
            records[0].firm,
            records[0].money,
            records[0].waited,
            records[0].profit
        ),
        (None, 940_500, 6, 16_740)
    );
    let (c, records) = settled(None, 5, &[]);
    assert_eq!((c.streaks.waiting, c.founding, records.len()), (0, None, 0));
}

/// Firmanın seçilen teklifi beklemeden kurar; seviyeler firmanın olacak.
#[test]
fn a_chosen_firm_offer_founds_at_once() {
    let p = found(0, &seen(10_000)).unwrap();
    let (firms, deals) = (firm_rules(), deal_rules());
    let build = Build {
        region: 2,
        ..offer((1, 2, 0, Kind::FOOD), &p, (&firms, &deals, 6))
            .unwrap()
            .unwrap()
    };
    let (locals, prospects) = one_region(Some(&p), 0);
    let (locals, records) = settle(locals, &prospects, &[build], (&firms.input_bps, 6)).unwrap();
    let founding = locals[2].facilities[0].company.founding.unwrap();
    assert_eq!((founding.firm, founding.money), (Some(1), 940_500));
    assert!(locals[0].facilities[0].company.founding.is_none());
    let firm_made: Vec<_> = records.iter().filter(|r| r.firm.is_some()).collect();
    assert_eq!(
        (firm_made.len(), firm_made[0].region, firm_made[0].waited),
        (1, 2, 1)
    );
}

/// İlk adım bir büyüme adımıdır; o adımın iş yerleri çekirdek kadroyla bir
/// yapanı (beklenen dolulukta) tutamıyorsa tutan en küçük seviye sayısı.
/// Seviye 1 iş yeri, çekirdek 2, doluluk %95: ⌈3 / %95⌉ = 4 iş yeri → 4 seviye.
#[test]
fn the_first_step_holds_the_core_crew_and_one_maker() {
    assert_eq!(first_levels(1, 9_500, 2, 1).unwrap(), 4);
    assert_eq!(first_levels(2, 9_500, 2, 1).unwrap(), 2);
    assert_eq!(first_levels(11, 9_500, 6, 1).unwrap(), 1);
    assert_eq!(first_levels(11, 9_500, 0, 3).unwrap(), 3);
    assert_eq!(first_levels(1, 10_000, 0, 1).unwrap(), 1);
    assert!(first_levels(1, 0, 0, 1).is_err());
    assert!(first_levels(0, 9_500, 0, 1).is_err());
    // Seviyesi 2 iş yeri, çekirdeği 2, maaş 1.000: tek seviyeyle yapan yok; iki
    // seviye (4 iş yeri, 3 kişi) bir yapanla 28 birim yapar. Fiyat ⌈1.000/28⌉ +
    // 730 + ⌈2.000/28⌉ = 838 × %108,75 = 911; kâr 28 × 911 − 4 × 1.000 − 28 × 730
    // = 1.068.
    let small = Plant {
        company: Company {
            level_places: 2,
            ..closed().company
        },
        ..closed()
    };
    let cheap = Seen {
        wage: 1_000,
        ..seen(10_000)
    };
    let p = prospect(&small, &cheap, &rules(2), true).unwrap().unwrap();
    assert_eq!((p.levels, p.places, p.sales, p.jobs), (2, 4, 28, 4));
    assert_eq!((p.price, p.profit(10_000).unwrap()), (911, 1_068));
}

/// Ağaç (gönderilen ortak kurallarla), ham petrol yalnız Ege'de; kimya
/// tesisinin iş karışımı `skills` (teknik, uzmanlık bps; yoksa karışımsız).
fn tree_with_oil_only_in_ege(skills: Option<(u32, u32)>) -> crate::CompanyRules {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../../scenarios/food.json")).unwrap();
    let mut tree: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/common/tree.json")).unwrap();
    if let Some((technical, professional)) = skills {
        let facilities = tree["facilities"].as_array_mut().unwrap();
        let chemical = facilities
            .iter_mut()
            .find(|f| f["id"] == "chemical_plant")
            .unwrap();
        chemical["skills"] = serde_json::json!({
            "technical_bps": technical, "professional_bps": professional
        });
    }
    let mut json = shipped.as_object().unwrap().clone();
    for key in ["goods", "facilities", "regions"] {
        json.insert(key.to_owned(), tree[key].clone());
    }
    let mut rules =
        crate::CompanyRules::from_json(&serde_json::Value::Object(json).to_string()).unwrap();
    for (key, resources) in &mut rules.regions {
        if key != "ege" {
            resources.remove("oil");
        }
    }
    rules
}

const OIL: usize = 6;
const CHEMICAL: usize = 7;

/// Bir ay oynanmış ağaçta Ege'nin petrol kuyusu ve kimya tesisi kapatılır;
/// Ege'nin kapalı tesislerinin gördükleri (genel maaş 9.500) ve kimya
/// tesisinin o ayki kaydının nitelikli maaşları.
fn ege_seens(rules: &crate::CompanyRules, abroad: &Abroad) -> (Vec<Option<Seen>>, [u64; 2]) {
    let json = include_str!("../../../moneywar-society/scenarios/baseline.json");
    let scenario = moneywar_society::Scenario::from_json(json).unwrap();
    let sim = crate::Simulation::new(&scenario, rules).unwrap();
    let (world, report) = sim.step(&sim.start()).unwrap();
    let types = Types::new(rules).unwrap();
    let books: [Rulebook; Region::COUNT] =
        std::array::from_fn(|i| Rulebook::new(rules, &types, Region::ALL[i]).unwrap());
    let shut = |plant: &Plant| Plant {
        company: Company {
            capacity: 0,
            project: None,
            ..plant.company.clone()
        },
        ..plant.clone()
    };
    let ege = Region::Ege.index();
    let locals: [Local; Region::COUNT] = std::array::from_fn(|i| {
        let local = world.locals[i].clone();
        if i != ege {
            return local;
        }
        let plants = (local.facilities().enumerate())
            .map(|(k, p)| {
                if k == OIL || k == CHEMICAL {
                    shut(p)
                } else {
                    p.clone()
                }
            })
            .collect();
        local.with_facilities(plants).unwrap()
    });
    let reports: [Vec<CompanyReport>; Region::COUNT] = std::array::from_fn(|i| {
        report.facilities[i]
            .iter()
            .map(|f| f.company.clone())
            .collect()
    });
    let outside = vec![0; types.len()];
    let areas: [Area; Region::COUNT] = std::array::from_fn(|i| Area {
        local: &locals[i],
        reports: &reports[i],
        rules: &books[i],
        wage: 9_500,
        place_value: 57_000,
        outside_costs: &outside,
    });
    let freights = vec![crate::trade::Freights::default(); types.len()];
    let mut seens = seens(&areas, &types, (&freights, abroad)).unwrap();
    let skilled = reports[ege][CHEMICAL].skilled_wages;
    (std::mem::take(&mut seens[ege]), skilled)
}

/// Kapalı tesisin malı ve girdisi yurt dışından da gelir: varış, yurt içi ve
/// yurt dışı varışın en ucuzudur; ikisi de yoksa `None`. Ege'nin petrol kuyusu
/// ve kimya tesisi kapatılır; ülkede başka petrol yok.
#[test]
fn a_closed_plant_sees_foreign_arrivals_for_its_good_and_inputs() {
    let rules = tree_with_oil_only_in_ege(None);
    let seen_with = |abroad: &Abroad| {
        let (seens, _) = ege_seens(&rules, abroad);
        let at = |k: usize| seens[k].clone().unwrap();
        (
            at(OIL).import_price,
            at(CHEMICAL).inputs[0].1,
            at(CHEMICAL).import_price,
        )
    };
    assert_eq!(seen_with(&[]), (None, None, None));
    let types = Types::new(&rules).unwrap();
    let ege = Region::Ege.index();
    let mut abroad = vec![[None; Region::COUNT]; types.len()];
    abroad[OIL][ege] = Some(500);
    abroad[CHEMICAL][ege] = Some(900);
    assert_eq!(seen_with(&abroad), (Some(500), Some(500), Some(900)));
}

/// Kapalı tesisin yeniden kuruluş hesabı bir işin maaşını türün iş
/// karışımıyla görür: kimya tesisinin %30 teknik, %15 uzmanlık işi toplumun o
/// işteki maaşıyla (`Skills::labor_wage`); karışımsız tür (petrol kuyusu) ve
/// karışımsız ağaç genel maaşla (9.500).
#[test]
fn a_closed_plant_with_skilled_jobs_is_costed_with_the_blended_wage() {
    let (plain, _) = ege_seens(&tree_with_oil_only_in_ege(None), &[]);
    let (mixed, skilled) = ege_seens(&tree_with_oil_only_in_ege(Some((3_000, 1_500))), &[]);
    let wage = |seens: &[Option<Seen>], k: usize| seens[k].as_ref().unwrap().wage;
    assert!(skilled[0] > 9_500 && skilled[1] > skilled[0]);
    let blended = crate::skills::Skills([3_000, 1_500])
        .labor_wage(9_500, skilled)
        .unwrap();
    assert!(blended > 9_500);
    assert_eq!(wage(&mixed, CHEMICAL), blended);
    assert_eq!(wage(&mixed, OIL), 9_500);
    assert_eq!((wage(&plain, CHEMICAL), wage(&plain, OIL)), (9_500, 9_500));
}
