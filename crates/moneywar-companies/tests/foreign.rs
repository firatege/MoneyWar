//! Dış ticaret (`docs/foreign-trade-plan.md`): tam mal ağacı + beş dış pazar
//! (`common/foreign.json`). Kodun aylık defter denetimi her ay çalışır; burada
//! testin kendi hesabı: hazine yalnız gümrükle büyür, ödenen girdi bedeli
//! gönderilerin toplamıdır, derinlik aşılmaz, kasa tutar; pazar listesi boşsa
//! oyun dış ticaretsiz oyunla aynıdır; pazarların sırası sonucu değiştirmez;
//! ülkede hiç olmayan mal yurt dışından gelir.

mod common;

use std::collections::BTreeMap;

use common::{play, scenario};
use moneywar_companies::{
    CompanyRules, Direction, ForeignRules, History, Section, Simulation, TradeReason, render_html,
    trace::trace_game,
};
use moneywar_society::Region;

const MONTHS: u32 = 60;
const TREE: &str = include_str!("common/tree.json");
const MARKETS: &str = include_str!("common/foreign.json");

/// Gönderilen ortak kurallar; `goods`/`facilities`/`regions` ağaçtan.
fn tree() -> CompanyRules {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../scenarios/food.json")).unwrap();
    let tree: serde_json::Value = serde_json::from_str(TREE).unwrap();
    let mut json = shipped.as_object().unwrap().clone();
    for key in ["goods", "facilities", "regions"] {
        json.insert(key.to_owned(), tree[key].clone());
    }
    CompanyRules::from_json(&serde_json::Value::Object(json).to_string()).unwrap()
}

fn markets() -> ForeignRules {
    serde_json::from_str(MARKETS).unwrap()
}

fn with_foreign(rules: CompanyRules, foreign: ForeignRules) -> CompanyRules {
    CompanyRules {
        foreign: Some(foreign),
        ..rules
    }
}

fn wide(value: u64) -> u128 {
    u128::from(value)
}

/// Bir ayın kendi hesabı: hazine, gümrük, tesislerin yurt dışı alımları,
/// bölgelerin yurt dışı satışı, derinlik ve tesislerin kasası.
fn check_month(history: &History, m: usize) {
    let report = &history.reports()[m];
    let (old, new) = (&history.worlds()[m], &history.worlds()[m + 1]);
    let at = format!("ay {}", m + 1);
    let foreign = report.foreign.as_ref().expect("dış ticaret kaydı");
    let tariffs: u128 = foreign
        .routes
        .iter()
        .map(|r| wide(r.units) * wide(r.tariff))
        .sum();
    assert_eq!(
        wide(foreign.import_tariffs) + wide(foreign.export_tariffs),
        tariffs,
        "{at}"
    );
    assert_eq!(
        wide(old.treasury()) + tariffs,
        wide(new.treasury()),
        "{at}: hazine"
    );
    assert_eq!(foreign.treasury, new.treasury(), "{at}");
    for q in &foreign.quotes {
        let sent: u64 = (foreign.routes.iter())
            .filter(|r| r.partner == q.partner && r.good == q.good && r.direction == q.direction)
            .map(|r| r.units)
            .sum();
        assert!(sent <= q.depth, "{at}: derinlik {sent} > {}", q.depth);
    }
    for region in Region::ALL {
        let i = region.index();
        let mine = |d: Direction| {
            foreign
                .routes
                .iter()
                .filter(move |r| r.region == region && r.direction == d)
        };
        let paid: u128 = mine(Direction::Import)
            .map(|r| {
                wide(r.units)
                    * (wide(r.price)
                        + wide(r.sea_freight)
                        + wide(r.inland_freight)
                        + wide(r.tariff))
            })
            .sum();
        let units: u128 = mine(Direction::Import).map(|r| wide(r.units)).sum();
        let materials = report.facilities[i].iter().flat_map(|f| &f.materials);
        let (recorded, bought) = materials.fold((0, 0), |(p, u), m| {
            let cost = wide(m.abroad_cost) + wide(m.abroad_freight) + wide(m.tariff);
            (p + cost, u + wide(m.abroad))
        });
        assert_eq!(
            (recorded, bought),
            (paid, units),
            "{at} {}: ithalat",
            region.name()
        );
        let exported = &report.regions[i].exported_abroad;
        for (good, units) in exported.iter().enumerate() {
            let sent: u64 = mine(Direction::Export)
                .filter(|r| r.good.index() == good)
                .map(|r| r.units)
                .sum();
            assert_eq!(*units, sent, "{at} {}: ihracat", region.name());
        }
        for ((before, after), plant) in (old.facilities(region).iter())
            .zip(new.facilities(region))
            .zip(&report.facilities[i])
        {
            let (was, now, r) = (&before.company, &after.company, &plant.company);
            assert_eq!(
                was.stock + r.produced,
                r.sold + r.scrapped + now.stock,
                "{at}: mal"
            );
            assert_eq!(
                was.cash + r.sales + r.grant,
                r.wages + r.inputs + r.purchases + r.construction + r.payout + now.cash,
                "{at}: kasa"
            );
        }
    }
}

/// Beş pazarlı ağaç, baseline, 60 ay: kodun ve testin bütün hesapları her ay
/// tutar; ithalat da ihracat da olur.
#[test]
fn foreign_trade_keeps_every_book() {
    let history = play(
        &scenario("baseline"),
        &with_foreign(tree(), markets()),
        MONTHS,
    );
    for m in 0..history.reports().len() {
        check_month(&history, m);
    }
    let total = |d: Direction| -> u64 {
        (history.reports().iter())
            .flat_map(|r| r.foreign.as_ref().map(|f| f.value(d).0).into_iter())
            .map(|u| u64::try_from(u).unwrap())
            .sum()
    };
    let (imports, exports) = (total(Direction::Import), total(Direction::Export));
    println!(
        "ithalat {imports} birim, ihracat {exports} birim, hazine {}",
        history.last().treasury()
    );
    assert!(imports > 0 && exports > 0);
}

/// Pazarsız dış ticaret oyunu değiştirmez: iz bayt bayt aynıdır.
#[test]
fn an_empty_market_list_is_the_same_game() {
    let empty = ForeignRules {
        markets: Vec::new(),
        ..markets()
    };
    let hash = |rules: &CompanyRules| {
        trace_game(&scenario("baseline"), rules, 24, false)
            .unwrap()
            .hash()
    };
    assert_eq!(hash(&tree()), hash(&with_foreign(tree(), empty)));
}

/// Pazarların veri sırası sonucu değiştirmez: dünyalar aynı, gönderiler pazar
/// kimliğiyle aynı.
#[test]
fn the_market_order_does_not_change_the_game() {
    let forward = markets();
    let reversed = ForeignRules {
        markets: forward.markets.iter().rev().cloned().collect(),
        ..forward.clone()
    };
    let run = |foreign: ForeignRules| {
        let ids: Vec<String> = foreign.markets.iter().map(|m| m.id.clone()).collect();
        let history = play(&scenario("baseline"), &with_foreign(tree(), foreign), 36);
        let worlds: Vec<String> = (history.worlds().iter())
            .map(|w| serde_json::to_string(w).unwrap())
            .collect();
        let routes: Vec<BTreeMap<String, u64>> = (history.reports().iter())
            .map(|r| {
                let mut sent = BTreeMap::new();
                for route in &r.foreign.as_ref().unwrap().routes {
                    let key = format!("{} {route:?}", ids[route.partner])
                        .replace(&format!("partner: {}", route.partner), "");
                    *sent.entry(key).or_insert(0) += route.units;
                }
                sent
            })
            .collect();
        (worlds, routes)
    };
    let a = run(forward);
    assert!(a.1.iter().any(|m| !m.is_empty()));
    assert!(a == run(reversed));
}

/// Ham petrol hiçbir bölgede yok: dış pazarı olmadan oyun kurulmaz; varken
/// petrol kuyuları kapalıdır, kimya tesisi petrolünü yurt dışından alır ve
/// kimyasal üretilir.
#[test]
fn a_good_missing_in_the_whole_country_is_imported() {
    const OIL: usize = 6;
    const CHEMICAL: usize = 7;
    let mut rules = tree();
    for key in common::REGION_KEYS {
        rules.regions.get_mut(key).unwrap().remove("oil");
    }
    assert!(Simulation::new(&scenario("baseline"), &rules).is_err());
    let history = play(
        &scenario("baseline"),
        &with_foreign(rules, markets()),
        MONTHS,
    );
    let mut made = 0;
    for m in 0..history.reports().len() {
        check_month(&history, m);
        let report = &history.reports()[m];
        for region in Region::ALL {
            let world = &history.worlds()[m + 1];
            assert_eq!(world.facilities(region)[OIL].company.capacity, 0);
            let plant = &report.facilities[region.index()][CHEMICAL];
            let oil = &plant.materials[0];
            assert_eq!(oil.abroad, oil.bought, "ay {} {}", m + 1, region.name());
            made += plant.company.produced;
        }
    }
    println!("kimyasal {made}");
    assert!(made > 0);
}

/// İhracat yalnız artan maldan: bir malı ihraç eden bölgede o malı kullanan
/// tesisler o ay onu başka yerden almaz ve kıtlık çekmez (beş pazarlı ağaç,
/// eksik kaynaklı ağaç; ağaç ihracat primiyle de: primli ihracat da yalnız
/// artandan). Pazarların isteği üreticinin talebine girer.
#[test]
fn exports_leave_no_shortage_at_home() {
    let backed = {
        let mut rules = with_foreign(tree(), markets());
        rules.state = Some(
            serde_json::from_value(serde_json::json!({
                "budget": { "spend_bps": 10000, "reserve_bps": 0 },
                "export_support": { "max_bps": 500 }
            }))
            .unwrap(),
        );
        rules
    };
    let mut absent = tree();
    for (resource, regions) in [("oil", &[1, 2, 3, 4, 5][..]), ("timber", &[5, 6][..])] {
        for r in regions {
            absent
                .regions
                .get_mut(common::REGION_KEYS[*r])
                .unwrap()
                .remove(resource);
        }
    }
    let mut backed_units = 0;
    for rules in [
        with_foreign(tree(), markets()),
        with_foreign(absent, markets()),
        backed,
    ] {
        let history = play(&scenario("baseline"), &rules, MONTHS);
        let mut exported = 0;
        for report in history.reports() {
            let foreign = report.foreign.as_ref().unwrap();
            for route in foreign
                .routes
                .iter()
                .filter(|r| r.direction == Direction::Export)
            {
                exported += route.units;
                if route.premium > 0 {
                    backed_units += route.units;
                }
                let i = route.region.index();
                let wanted = report.regions[i].abroad_wanted[route.good.index()];
                assert!(wanted >= route.units);
                let seller = &report.facilities[i][route.good.index()].company;
                assert!(seller.demand >= wanted, "isteği talebe girer");
                for f in &report.facilities[i] {
                    for (m, input) in f.materials.iter().zip(INPUTS[f.kind.index()]) {
                        if *input == route.good.index() {
                            assert_eq!((m.imported, m.abroad), (0, 0));
                            assert_ne!(m.reason, TradeReason::Shortage);
                        }
                    }
                }
            }
        }
        assert!(exported > 0);
    }
    assert!(backed_units > 0, "primli ihracat yok");
}

/// Türün girdileri, mal numarasıyla (`common/tree.json` sırası).
const INPUTS: [&[usize]; 20] = [
    &[1, 2],
    &[8, 12],
    &[8, 12],
    &[4],
    &[9],
    &[9],
    &[],
    &[6],
    &[7],
    &[7],
    &[7],
    &[5, 4],
    &[11],
    &[11, 10],
    &[8, 12],
    &[14],
    &[15],
    &[],
    &[17],
    &[18, 11],
];

/// Kapıdaki fiyat kapı bölgesinin sepet endeksiyle yürür: Karadeniz'deki
/// pahalılıkta (`price_crisis`, 61–72. ay) aynı teklifin Karadeniz kapısı Marmara
/// kapısından, iki bölgenin sepet endekslerinin oranı kadar pahalıdır (senaryodan
/// bağımsız hesap; tamsayı için %1 pay). Toparlanma ayları (73–78) oranda
/// sayılmaz: senaryonun sepeti orada tam liraya yuvarlanmış ara değerdir, oyun
/// kuruşla yürütür (76. ayda 48/40 = 1,200, oyunda 586/483 = 1,213).
#[test]
fn a_gate_price_follows_its_own_region_s_basket() {
    let s = scenario("price_crisis");
    let history = play(&s, &with_foreign(tree(), markets()), 80);
    let basket =
        |m: u32, region: Region| u128::from(s.input(m).regions[region.index()].economy.basket);
    let index = |m: u32, region: Region| (basket(m, region), basket(1, region));
    let mut checked = 0;
    for (at, report) in history.reports().iter().enumerate() {
        let m = u32::try_from(at + 1).unwrap();
        for q in &report.foreign.as_ref().unwrap().quotes {
            let gate = |r: Region| {
                q.gates
                    .iter()
                    .find(|g| g.gateway == r.index())
                    .map(|g| u128::from(g.price))
            };
            let (Some(sea), Some(home)) = (gate(Region::Karadeniz), gate(Region::Marmara)) else {
                continue;
            };
            let ((kn, ks), (mn, ms)) = (index(m, Region::Karadeniz), index(m, Region::Marmara));
            // sea / home ≈ (kn / ks) / (mn / ms)
            let (left, right) = (sea * ks * mn, home * kn * ms);
            let recovering = (73..=78).contains(&m);
            assert!(
                recovering || left.abs_diff(right) * 100 <= right,
                "ay {m}: {sea} / {home}"
            );
            if (61..=72).contains(&m) {
                assert!(sea * 10 >= home * 13, "ay {m}: pahalılık kapıya yansır");
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

/// Sayfa: dış pazar varken "Dış ticaret" bölümü pazar ve mal adlarını veriden
/// yazar; yoksa bölüm yoktur.
#[test]
fn the_page_shows_foreign_trade_only_when_there_is_some() {
    let page = |rules: CompanyRules| {
        let simulation = Simulation::new(&scenario("baseline"), &rules).unwrap();
        let section = Section {
            title: "dış ticaret",
            text: "",
            regions: vec![Region::Marmara],
            names: rules.names(),
            history: simulation.run(24).unwrap(),
            control: simulation.control(24).unwrap(),
        };
        render_html(&[section])
    };
    let mut renamed = markets();
    renamed.markets[0].name = "Avrupa <&> pazarı".to_owned();
    let with = page(with_foreign(tree(), renamed));
    assert!(with.contains("Dış ticaret, bütün oyun"));
    assert!(with.contains("Avrupa &lt;&amp;> pazarı") && with.contains("Rusya"));
    assert!(with.contains("ithalat") && with.contains("hazine"));
    let without = page(tree());
    assert!(!without.contains("Dış ticaret, bütün oyun"));
}

/// Ham petrol yalnız Ege'de, az verimle; ucuz ithalat kuyuyu kapatır. Dış fiyat
/// ucuzken kuyu yeniden kurulmaz (maliyet artı fiyatı ithalatın varış
/// fiyatından yüksek); 120. aydan sonra petrol satan pazarlarda fiyat dört katına
/// çıkınca kuyu yeniden kurulur, açık kalır ve ülke petrolsüz kalmaz (Victoria 3:
/// ithalata yenilen bina kapanır, kârlı olunca yeniden yapılır).
#[test]
fn a_well_closed_by_imports_is_refounded_when_imports_get_dear() {
    const OIL: usize = 6;
    const CHEMICAL: usize = 7;
    const DEAR: usize = 120;
    let mut rules = tree();
    for key in common::REGION_KEYS.iter().filter(|k| **k != "ege") {
        rules.regions.get_mut(*key).unwrap().remove("oil");
    }
    let mut foreign = markets();
    for market in &mut foreign.markets {
        if market.sells.contains_key("crude_oil") {
            market.moves.shocks = vec![moneywar_companies::Shock {
                from: u32::try_from(DEAR).unwrap(),
                to: 1_000,
                bps: 40_000,
            }];
        }
    }
    let history = play(&scenario("baseline"), &with_foreign(rules, foreign), 240);
    let open = |m: usize| {
        history.worlds()[m].facilities(Region::Ege)[OIL]
            .company
            .capacity
            > 0
    };
    let founded: Vec<usize> = (history.reports().iter().enumerate())
        .filter(|(_, r)| r.refounds.iter().any(|f| (f.region, f.plant) == (1, OIL)))
        .map(|(m, _)| m + 1)
        .collect();
    let closed = (1..DEAR)
        .find(|m| !open(*m))
        .expect("ucuz ithalat kuyuyu kapatır");
    println!("kapandı {closed}, kuruldu {founded:?}");
    assert!(founded.iter().all(|m| *m >= DEAR), "ucuz ithalatta kuruldu");
    let first = *founded.first().expect("pahalı ithalatta yeniden kurulmadı");
    assert!(first < DEAR + 24, "{first}");
    assert!((first + 12..=240).all(open), "yeniden kurulan kuyu kapandı");
    let missing: u64 = (history.reports()[200..].iter())
        .flat_map(|r| &r.facilities)
        .map(|f| f[CHEMICAL].materials[0].missing)
        .sum();
    let made: u64 = (history.reports()[200..].iter())
        .flat_map(|r| &r.facilities)
        .map(|f| f[OIL].company.produced)
        .sum();
    println!("201–240. ay: petrol {made}, kimya eksiği {missing}");
    assert!(made > 0);
}
