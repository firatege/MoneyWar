//! Devlet (`docs/state-plan.md`): kâr payı vergisi ve otomatik gümrük.
//!
//! - Vergi yalnız oyundan çıkan paradan alınır: aynı oyun vergili ve vergisiz,
//!   hazine ve dışarı giden tutar dışında bayt bayt aynıdır.
//! - Hazine her ay: sonu = başı + gümrük + vergi − harcama; hiç eksiye düşmez.
//! - Otomatik gümrük yalnız yerli üreticiyi ithalat yeniyorsa yükselir; yurt içi
//!   rakibe yenilen üreticiyi (Doğu–Güneydoğu petrolü) korumaz.

mod common;

use common::{play, scenario};
use moneywar_companies::{
    CompanyRules, EventKind, History, Kind, Outcome, Section, Simulation, TradeReason, events,
    render_html, trace::trace_game,
};
use moneywar_society::Region;
use serde_json::{Value, json};

const COUNTRY: &str = include_str!("../scenarios/country.json");
const TREE: &str = include_str!("common/tree.json");
const MARKETS: &str = include_str!("common/foreign.json");

/// Ham petrolün türü (tür numarası 6); `Kind`'ın kurucusu crate'e kapalı.
fn oil(history: &History) -> Kind {
    history.reports()[0].facilities[0][6].kind
}

fn policy() -> Value {
    json!({
        "review_months": 6, "step_bps": 500, "min_bps": 0, "max_bps": 5000,
        "scarce_bps": 500, "import_share_bps": 1000, "wait_months": 12, "max_run": 4,
        "hold_months": 60
    })
}

/// Ülke kuralları, `state` anahtarı verilen değerle (ya da hiç yok).
fn country(state: Option<Value>) -> CompanyRules {
    let mut json: Value = serde_json::from_str(COUNTRY).unwrap();
    let object = json.as_object_mut().unwrap();
    object.remove("state");
    if let Some(state) = state {
        object.insert("state".to_owned(), state);
    }
    CompanyRules::from_json(&json.to_string()).unwrap()
}

/// Ağaç + beş pazar, bütün ithalat gümrüğü `import_bps`, otomatik gümrüklü.
fn tree(import_bps: u64) -> CompanyRules {
    let mut json: Value = serde_json::from_str(include_str!("../scenarios/food.json")).unwrap();
    let tree: Value = serde_json::from_str(TREE).unwrap();
    for key in ["goods", "facilities", "regions"] {
        json[key] = tree[key].clone();
    }
    let mut markets: Value = serde_json::from_str(MARKETS).unwrap();
    markets["tariffs"]["default"]["import_bps"] = import_bps.into();
    for (_, tariff) in markets["tariffs"]["goods"].as_object_mut().unwrap() {
        tariff["import_bps"] = import_bps.into();
    }
    json["foreign"] = markets;
    json["state"] = json!({ "tariff_policy": policy() });
    CompanyRules::from_json(&json.to_string()).unwrap()
}

/// Bir değerin JSON'u, verilen yollar silinmiş olarak.
fn without(value: &impl serde::Serialize, paths: &[&[&str]]) -> Value {
    let mut json = serde_json::to_value(value).unwrap();
    for path in paths {
        let (last, parents) = path.split_last().unwrap();
        let mut at = &mut json;
        for key in parents {
            at = &mut at[*key];
        }
        if let Some(object) = at.as_object_mut() {
            object.remove(*last);
        }
    }
    json
}

/// Vergi bütün izi değiştirmez: tesisler, firmalar, toplum, fiyatlar ve dış
/// ticaret aynıdır; yalnız hazine (`treasury` satırı) büyür ve kaydın hazine ve
/// vergi alanları değişir. Hazinenin farkı vergilerin toplamıdır.
#[test]
fn the_dividend_tax_changes_only_the_treasury() {
    const MONTHS: u32 = 120;
    for name in ["baseline", "together"] {
        let world = scenario(name);
        for firms in [true, false] {
            let pick = |rules: CompanyRules| {
                if firms {
                    rules
                } else {
                    common::firm_less(rules)
                }
            };
            let plain = pick(country(None));
            let taxed = pick(country(Some(json!({ "taxes": { "dividend_bps": 1000 } }))));
            let before = trace_game(&world, &plain, MONTHS, true).unwrap();
            let after = trace_game(&world, &taxed, MONTHS, true).unwrap();
            let (before, after) = (before.text().unwrap(), after.text().unwrap());
            let keep = |line: &&str| !line.starts_with("treasury ");
            assert!(
                before.lines().filter(keep).eq(after.lines().filter(keep)),
                "{name}"
            );
            assert_ne!(before, after, "{name}: vergi hazineye girmedi");
            let (x, y) = (play(&world, &plain, MONTHS), play(&world, &taxed, MONTHS));
            let moved: &[&[&str]] = &[
                &["state", "dividend_tax"],
                &["state", "opening"],
                &["state", "closing"],
                &["foreign", "treasury"],
            ];
            for (p, q) in x.reports().iter().zip(y.reports()) {
                assert_eq!(without(p, moved), without(q, moved));
            }
            for (p, q) in x.worlds().iter().zip(y.worlds()) {
                assert_eq!(without(p, &[&["treasury"]]), without(q, &[&["treasury"]]));
            }
            let taxes: u64 = y.reports().iter().map(|r| r.state.dividend_tax).sum();
            assert!(taxes > 0);
            assert_eq!(y.last().treasury(), x.last().treasury() + taxes);
        }
    }
}

/// Hazinenin her ayı: başı önceki ayın sonu; sonu = başı + gümrük + vergi;
/// vergi dışarı giden iki akışın %10'u (aşağı yuvarlanmış); harcama yok.
#[test]
fn the_treasury_books_hold_every_month() {
    let rules = country(Some(json!({ "taxes": { "dividend_bps": 1000 } })));
    let history = play(&scenario("together"), &rules, 120);
    let mut opening = 0;
    for (m, r) in history.reports().iter().enumerate() {
        let s = &r.state;
        let customs = r
            .foreign
            .as_ref()
            .map_or(0, |f| f.import_tariffs + f.export_tariffs);
        assert_eq!(s.opening, opening, "ay {}", m + 1);
        assert_eq!(s.import_tariffs + s.export_tariffs, customs);
        assert_eq!(s.dividend_tax, s.independents_out / 10 + s.owners_out / 10);
        assert_eq!(
            (s.spending, s.closing),
            (0, s.opening + customs + s.dividend_tax)
        );
        assert_eq!(history.worlds()[m + 1].treasury(), s.closing);
        assert_eq!(r.foreign.as_ref().map(|f| f.treasury), Some(s.closing));
        let paid: u64 = r
            .facilities
            .iter()
            .flatten()
            .map(|f| f.company.payout)
            .sum();
        let taken: u64 = r.firms.iter().map(|f| f.payouts).sum();
        let owners: u64 = r.firms.iter().map(|f| f.to_owner).sum();
        assert_eq!((s.independents_out, s.owners_out), (paid - taken, owners));
        opening = s.closing;
    }
    let taxed: Vec<_> = (history.reports().iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::DividendTax)
        .collect();
    assert!(!taxed.is_empty());
}

/// Kural yokken gümrük hiç değişmez; sinyaller yalnız sayılır (`DryRun`).
#[test]
fn without_a_policy_tariffs_never_change() {
    let history = play(&scenario("baseline"), &country(None), 60);
    let good = oil(&history);
    let start = history.worlds()[0].import_tariff(good);
    assert!(start.is_some());
    assert!(
        history
            .worlds()
            .iter()
            .all(|w| w.import_tariff(good) == start)
    );
    let reviews: Vec<_> = history
        .reports()
        .iter()
        .flat_map(|r| &r.state.reviews)
        .collect();
    assert!(!reviews.is_empty());
    assert!(
        reviews
            .iter()
            .all(|v| v.outcome == Outcome::DryRun && v.before == v.after)
    );
}

/// Doğu'nun %30 verimli kuyusu (s12/s13) Güneydoğu'nun yurt içi petrolüne
/// yeniliyor: Doğu'nun alıcıları petrolün çoğunu Güneydoğu'dan alıyor. Kuyu yine
/// kapanır; ham petrol gümrüğü onun için hiç yükselmez. İthalat payı eşiği %10'a
/// indirilir: Doğu'nun alıcılarının ~%15–18'i yurt dışından aldığı için kuyuyu
/// yalnız "yurt içinden gelen yurt dışından gelenden çok" koşulu korur.
#[test]
fn a_well_beaten_by_a_domestic_rival_is_not_protected() {
    let mut low = policy();
    low["import_share_bps"] = 1_000.into();
    let mut rules = country(Some(json!({ "tariff_policy": low })));
    let dogu = rules.regions.get_mut("dogu_anadolu").unwrap();
    dogu.insert(
        "oil".to_owned(),
        moneywar_companies::ResourceRules { yield_bps: 3_000 },
    );
    let history = play(&scenario("baseline"), &rules, 120);
    let good = oil(&history);
    let closed = (1..=120).any(|m| {
        history.worlds()[m].facilities(Region::DoguAnadolu)[6]
            .company
            .capacity
            == 0
    });
    assert!(closed, "Doğu kuyusu kapanmadı");
    let start = history.worlds()[0].import_tariff(good);
    for (m, r) in history.reports().iter().enumerate() {
        for v in r.state.reviews.iter().filter(|v| v.good == good) {
            assert!(!v.is_beaten, "ay {}: {v:?}", m + 1);
            assert_ne!(v.outcome, Outcome::Raised);
        }
        assert!(history.worlds()[m + 1].import_tariff(good) <= start);
    }
}

/// Ağaç + beş pazar, gümrüksüz: ithalat Ege'nin kuyusunu durdurur (alıcıları
/// petrolü yurt dışından alıyor); gümrük inceleme aylarında birer adım yükselir,
/// aynı yöne en çok dört adım, sınırların içinde; değişimler olaya ve sayfaya yazılır.
#[test]
fn a_well_beaten_by_imports_raises_the_tariff_step_by_step() {
    let rules = tree(0);
    let sim = Simulation::new(&scenario("baseline"), &rules).unwrap();
    let history = sim.run(72).unwrap();
    let good = oil(&history);
    let path: Vec<u32> = (history.worlds().iter())
        .map(|w| w.import_tariff(good).unwrap())
        .collect();
    let raised: Vec<_> = (history.reports().iter())
        .flat_map(|r| r.state.reviews.iter().map(move |v| (r.society.month, v)))
        .filter(|(_, v)| v.good == good && v.outcome == Outcome::Raised)
        .collect();
    assert!(!raised.is_empty(), "petrol korunmadı: {path:?}");
    assert!(raised.iter().any(|(_, v)| v.beaten_regions.contains(&1)));
    for (month, v) in &raised {
        assert_eq!(month % 6, 0);
        assert_eq!(v.after, v.before + 500);
    }
    assert!(path.iter().all(|t| *t <= 2_000), "{path:?}");
    // Ticaret ayın gümrüğüyle yapılır: birim gümrük sınırdaki değerin o ayki payı.
    let mut charged = 0;
    for (m, r) in history.reports().iter().enumerate() {
        let routes = r.foreign.as_ref().map_or(&[][..], |f| &f.routes[..]);
        for route in routes.iter().filter(|x| x.good == good) {
            let border = u128::from(route.price + route.sea_freight);
            let due = border * u128::from(path[m]) / 10_000;
            assert_eq!(u128::from(route.tariff), due, "ay {}", m + 1);
            charged += usize::from(path[m] > 0 && route.tariff > 0);
        }
    }
    assert!(charged > 0, "yükselen gümrükle ithalat yok");
    for pair in path.windows(2) {
        assert!(pair[0].abs_diff(pair[1]) <= 500);
    }
    let changes: Vec<_> = (history.reports().iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::TariffChange && e.good == Some(good))
        .collect();
    assert_eq!(
        changes.len(),
        path.windows(2).filter(|p| p[0] != p[1]).count()
    );
    assert!(changes.iter().any(|e| e.reason == Some("protect")));
    let section = Section {
        title: "ağaç",
        text: "",
        regions: vec![Region::Ege],
        names: rules.names(),
        control: sim.control(72).unwrap(),
        history,
    };
    let page = render_html(&[section]);
    assert!(page.contains("Otomatik gümrük") && page.contains("ithalata yeniliyor"));
}

/// Erken sinyal ve tutma (ağaç + beş pazar, ithalat gümrüğü %10): petrolün
/// gümrüğü Ege'nin kuyusu durmadan yükselir (yurt dışı varışı kuyunun fiyatının
/// altında, ithalat Ege'nin alımından pay alıyor); son yenilme sinyalinden 60
/// ay geçmeden sinyalsiz bir inceleme gümrüğü düşürmez.
#[test]
fn protection_comes_early_and_is_held() {
    let history = play(&scenario("baseline"), &tree(1_000), 240);
    let good = oil(&history);
    let reviews: Vec<_> = (history.reports().iter())
        .flat_map(|r| r.state.reviews.iter().map(move |v| (r.society.month, v)))
        .filter(|(_, v)| v.good == good)
        .collect();
    let first = reviews
        .iter()
        .find(|(_, v)| v.outcome == Outcome::Raised && v.beaten_regions.contains(&1))
        .map(|(m, _)| *m)
        .expect("petrol korunmadı");
    let ege = |m: u32| &history.reports()[m as usize - 1].facilities[1][6].company;
    assert!(
        (1..=first).all(|m| ege(m).staff > 0),
        "koruma kuyu durduktan sonra geldi (ay {first})"
    );
    let mut signal = None;
    for (month, v) in &reviews {
        if v.is_beaten {
            signal = Some(*month);
        }
        if v.outcome == Outcome::Drifted && v.after < v.before {
            let last = signal.expect("sinyalsiz koruma");
            assert!(month - last >= 60, "ay {month}: son sinyal {last}");
        }
        if v.outcome == Outcome::Holding {
            assert!(signal.is_some_and(|s| month - s < 60) && v.after == v.before);
        }
    }
    assert!(reviews.iter().any(|(_, v)| v.outcome == Outcome::Holding));
}

fn spending(education: Option<Value>) -> Value {
    let mut state = json!({
        "taxes": { "dividend_bps": 1000 },
        "budget": { "spend_bps": 5000, "reserve_bps": 10000 }
    });
    if let Some(education) = education {
        state["education"] = education;
    }
    state
}

fn education(max_bps: u32) -> Value {
    json!({ "step_bps": 1000, "max_bps": max_bps, "cost_wage_bps": 500 })
}

/// Bütçe kuralı tek başına ve kalite sınırı sıfır olan eğitim hiçbir şey
/// harcamaz: iz ve kayıtlar (tavan ve kasa satırları dışında) aynıdır.
#[test]
fn a_budget_with_nothing_to_buy_changes_nothing() {
    const MONTHS: u32 = 60;
    let world = scenario("together");
    let taxed = country(Some(json!({ "taxes": { "dividend_bps": 1000 } })));
    let plain = trace_game(&world, &taxed, MONTHS, true).unwrap();
    let base = play(&world, &taxed, MONTHS);
    let limits: &[&[&str]] = &[&["state", "allowance"], &["state", "reserve"]];
    for state in [spending(None), spending(Some(education(0)))] {
        let rules = country(Some(state));
        let traced = trace_game(&world, &rules, MONTHS, true).unwrap();
        assert_eq!(plain.text().unwrap(), traced.text().unwrap());
        let history = play(&world, &rules, MONTHS);
        for (p, q) in base.reports().iter().zip(history.reports()) {
            assert_eq!(without(p, limits), without(q, limits));
            assert_eq!(q.state.spending, 0);
        }
        assert!(history.reports()[MONTHS as usize - 1].state.allowance > 0);
    }
}

/// Eğitim harcaması: ilk yıl yok; sonra her ay tavanın içinde, kasa korunur;
/// para kalite olarak toplumun eğitim yatırımına, maaş olarak bölgenin
/// hanelerine gider (ertesi ay ortalama genel maaş yükselir); her bölge-ay bir
/// `state.spend` olayı.
#[test]
fn education_spending_reaches_schools_and_households() {
    const MONTHS: u32 = 120;
    let world = scenario("together");
    let rules = country(Some(spending(Some(education(10_000)))));
    let control = play(&world, &country(Some(spending(None))), MONTHS);
    let history = play(&world, &rules, MONTHS);
    let reports = history.reports();
    let mut total = 0;
    for (m, r) in reports.iter().enumerate() {
        let s = &r.state;
        assert!(s.spending <= s.allowance, "ay {}", m + 1);
        assert!(s.spending == 0 || s.opening - s.spending >= s.reserve);
        if m < 12 {
            assert_eq!((s.allowance, s.spending), (0, 0));
        }
        for (i, school) in s.schools.iter().enumerate() {
            assert_eq!(r.regions[i].state_pay, school.spent);
            assert_eq!(school.spent > 0, school.quality_bps > 0);
        }
        total += s.spending;
    }
    assert!(total > 0);
    // Para aynı ay ortalama maaşın devlet payıyla hanelere gider; ödenmeyen
    // yalnız yuvarlama ve işçi sayısının değişimidir, maaş hesabına girmez.
    let last = &reports[reports.len() - 1].state.schools;
    let paid: u64 = (reports.iter().flat_map(|r| &r.state.schools))
        .map(|s| s.paid)
        .sum();
    let owed: i64 = last.iter().map(|s| s.owed).sum();
    assert_eq!(i128::from(paid) + i128::from(owed), i128::from(total));
    let wage =
        |r: &moneywar_companies::MonthReport| r.regions.iter().map(|g| g.wage_bonus).sum::<u64>();
    assert!(
        reports
            .iter()
            .skip(12)
            .all(|r| (wage(r) > 0) == (r.state.spending > 0))
    );
    let first = &reports[12].state.schools;
    let raised = |r: usize| {
        let at = |h: &moneywar_companies::History| h.reports()[12].regions[r].average_wage;
        at(&history) > at(&control)
    };
    assert!((0..7).filter(|r| first[*r].spent > 0).all(raised));
    let level = |h: &moneywar_companies::History, region| {
        h.worlds()[MONTHS as usize]
            .society()
            .education_level(region)
    };
    assert!(
        Region::ALL
            .iter()
            .any(|r| level(&history, *r) > level(&control, *r))
    );
    let spent: Vec<_> = (reports.iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::StateSpend)
        .collect();
    let counted = (reports.iter().flat_map(|r| &r.state.schools))
        .filter(|s| s.spent > 0)
        .count();
    assert_eq!(spent.len(), counted);
    let sum: i64 = spent.iter().filter_map(|e| e.amount).sum();
    assert_eq!(u64::try_from(sum).unwrap(), total);
}

/// İhracat primi: oranı sıfırsa hiçbir şey değişmez (iz ve kayıtlar aynı).
#[test]
fn an_export_premium_without_a_rate_changes_nothing() {
    const MONTHS: u32 = 60;
    let world = scenario("together");
    let base = country(Some(spending(Some(education(10_000)))));
    let mut state = spending(Some(education(10_000)));
    state["export_support"] = json!({ "max_bps": 0 });
    let zero = country(Some(state));
    let (x, y) = (
        trace_game(&world, &base, MONTHS, true).unwrap(),
        trace_game(&world, &zero, MONTHS, true).unwrap(),
    );
    assert_eq!(x.text().unwrap(), y.text().unwrap());
    let (p, q) = (play(&world, &base, MONTHS), play(&world, &zero, MONTHS));
    for (a, b) in p.reports().iter().zip(q.reports()) {
        assert_eq!(
            serde_json::to_value(a).unwrap(),
            serde_json::to_value(b).unwrap()
        );
    }
}

/// Bir malın bir ayda karşılanmayan talebi var mı (tesislerin girdisi ve
/// haneler, bütün bölgeler)?
fn is_short(report: &moneywar_companies::MonthReport, good: Kind) -> bool {
    let inputs = (report.facilities.iter().flatten()).flat_map(|f| &f.materials);
    let homes = report.regions.iter().flat_map(|r| &r.markets);
    inputs
        .filter(|m| m.good == good)
        .any(|m| m.ordered > m.bought)
        || homes.filter(|m| m.good == good).any(|m| m.demand > m.sold)
}

/// İhracat primi (eğitimsiz bütçe, ülke): prim birim başına üreticinin
/// fiyatının en çok %5'i; geçen ay ülkede kıt olan ya da ithalat gümrüğü kıtlık
/// indirimiyle başlangıcın altında olan mala prim yok; malın primi bütçesinin
/// içinde, harcama tavanın içinde; ihraç eden bölgede o malı kullanan tesis o ay
/// onu başka yerden almaz ve kıtlık çekmez; her ödeme bir `state.premium` olayı.
#[test]
fn export_premiums_follow_their_rules() {
    const MONTHS: u32 = 240;
    let mut state = spending(None);
    state["export_support"] = json!({ "max_bps": 500 });
    state["tariff_policy"] = policy();
    let rules = country(Some(state));
    let history = play(&scenario("together"), &rules, MONTHS);
    let (reports, worlds) = (history.reports(), history.worlds());
    let mut paid = 0;
    for (m, r) in reports.iter().enumerate() {
        let s = &r.state;
        assert!(s.spending <= s.allowance, "ay {}", m + 1);
        for p in &s.premiums {
            assert!(p.paid <= p.budget);
            if p.paid > 0 {
                let before = &reports[m - 1];
                assert!(!is_short(before, p.good), "ay {}: kıt mala prim", m + 1);
                let (now, start) = (
                    worlds[m].import_tariff(p.good),
                    worlds[0].import_tariff(p.good),
                );
                assert!(now >= start, "ay {}: indirimli mala prim", m + 1);
            }
            paid += p.paid;
        }
        let foreign = r.foreign.as_ref().unwrap();
        for route in foreign.routes.iter().filter(|x| x.premium > 0) {
            assert_eq!(route.direction, moneywar_companies::Direction::Export);
            assert_eq!(route.premium, route.price * 500 / 10_000);
            let i = route.region.index();
            for f in &r.facilities[i] {
                for input in f.materials.iter().filter(|x| x.good == route.good) {
                    assert_eq!((input.imported, input.abroad), (0, 0));
                    assert_ne!(input.reason, TradeReason::Shortage, "ay {}", m + 1);
                }
            }
        }
    }
    assert!(paid > 0);
    let events: Vec<_> = (reports.iter())
        .flat_map(|r| events(None, r).unwrap())
        .filter(|e| e.kind == EventKind::ExportPremium)
        .collect();
    let sum: i64 = events.iter().filter_map(|e| e.amount).sum();
    assert_eq!(u64::try_from(sum).unwrap(), paid);
}
