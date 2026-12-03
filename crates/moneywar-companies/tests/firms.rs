//! Firmalar ve tesis seviyeleri: her bölgede tek tesis, seviyeleri bağımsız
//! sahiplerin ya da firmaların. Firmalar bağımsız seviye satın alır ya da tesisin
//! büyüme adımını kendi kasasından kurdurur. Sınırlar koddan önce
//! `docs/company-rivals-plan.md` dosyasına yazıldı.

mod common;
use common::Shipped;

use common::{equal, facilities, facility_reports, play, rules, scenario};
use moneywar_companies::{
    CompanyReport, CompanyRules, FirmRules, History, Holdings, Kind, MonthReport, World,
};
use moneywar_society::Region;

const MONTHS: u32 = 300;
const SCENARIOS: [&str; 10] = common::ALL_SCENARIOS;

/// Firmalı ama işsiz kurallar: firmalar hiçbir seviye almaz ve kurdurmaz.
fn idle_firms() -> CompanyRules {
    let firms = rules().firms.map(|firms| FirmRules {
        deals: None,
        purchase: None,
        ..firms
    });
    CompanyRules { firms, ..equal() }
}

/// Firmasız kurallar: karşılaştırma oyunu.
fn without_firms() -> CompanyRules {
    CompanyRules {
        firms: None,
        ..equal()
    }
}

/// Firma hesabı dışındaki her şey.
fn same_game(a: &History, b: &History) {
    for (month, (x, y)) in a.reports().iter().zip(b.reports()).enumerate() {
        assert_eq!(x.society, y.society, "ay {}", month + 1);
        assert_eq!(x.facilities, y.facilities, "ay {}", month + 1);
        assert_eq!(x.regions, y.regions, "ay {}", month + 1);
        assert_eq!(x.routes, y.routes, "ay {}", month + 1);
    }
    for (x, y) in a.worlds().iter().zip(b.worlds()) {
        assert_eq!(x.society(), y.society());
        for region in Region::ALL {
            assert_eq!(x.food_plants(region), y.food_plants(region));
            assert_eq!(x.raw_plant(region).company, y.raw_plant(region).company);
        }
    }
}

/// İşi olmayan firmalar oyunu değiştirmez: bütün seviyeler bağımsız kalır, tesis
/// kendi bedeliyle çalışır ve kâr payı bütünüyle bağımsız sahiplere gider.
#[test]
fn idle_firms_do_not_change_the_game() {
    for name in ["baseline", "crisis"] {
        let s = scenario(name);
        let (idle, none) = (
            play(&s, &idle_firms(), MONTHS),
            play(&s, &without_firms(), MONTHS),
        );
        same_game(&idle, &none);
        assert!(none.last().firms().is_empty());
        for report in idle.reports() {
            assert!(
                report
                    .firms
                    .iter()
                    .all(|f| f.payouts == 0 && f.levels == 0 && f.type_levels[1] == 0)
            );
            assert!(report.purchases.is_empty() && report.builds.is_empty());
        }
        let all = Region::ALL
            .into_iter()
            .flat_map(|r| facilities(idle.last(), r));
        assert!(all.clone().all(|(_, h)| h.is_independent()));
    }
}

/// Oyun başında bütün seviyeler bağımsızdır; tesis kendi bedeliyle çalışır;
/// 5 firmanın yalnız başlangıç parası vardır.
#[test]
fn every_level_starts_independent_and_firms_start_with_money_only() {
    let shipped = rules();
    let firms = shipped.firms.clone().unwrap();
    let start = common::facility(&shipped, "food_plant").start;
    assert_eq!((start.size_bps, start.own_input_bps), (10_000, 10_000));
    assert_eq!(firms.input_bps.len(), 5);
    let world = moneywar_companies::Simulation::new(&scenario("baseline"), &shipped)
        .unwrap()
        .start();
    assert!(world.firms().iter().all(|f| f.fund == firms.start_fund));
    for region in Region::ALL {
        let all = facilities(&world, region);
        assert_eq!(all.len(), 2, "gıda ve ham madde tesisi");
        for (plant, ledger) in all {
            assert!(ledger.is_independent());
            assert_eq!(u64::from(ledger.total()), plant.company.levels().unwrap());
            assert_eq!(plant.input_bps, plant.base_input_bps);
        }
    }
}

/// Defterin bir ayı, kodun kontrolünden bağımsız olarak seviye seviye: önce biten
/// yapımın seviyeleri ödeyene (ödeyen yoksa bağımsızlara), sonra her kaldırılan
/// seviye bağımsızlardan; bağımsız kalmadıysa en çok seviyesi olan firmaların her
/// biri birer seviye kaybeder, eşit firma sayısı kalandan çoksa hiçbiri.
/// Kurtarılan tesiste firmalar seviyelerini kaybeder. Gıda ve ham madde
/// tesislerinde aynıdır.
fn rebuilt_ledger(was: &Holdings, c: &CompanyReport, level: u64) -> Holdings {
    let levels = |places: u64| {
        assert_eq!(places % level, 0, "tam seviye");
        u32::try_from(places / level).unwrap()
    };
    let mut independent = was.independent_levels();
    let mut firms: Vec<(usize, u32)> = was.holders().collect();
    let opened = levels(c.opened_places);
    match c.opened_for {
        Some(firm) => match firms.iter_mut().find(|(f, _)| *f == firm) {
            Some(entry) => entry.1 += opened,
            None => firms.push((firm, opened)),
        },
        None => independent += opened,
    }
    let mut left = levels(c.closed_places);
    while left > 0 {
        if independent > 0 {
            (independent, left) = (independent - 1, left - 1);
            continue;
        }
        let most = firms.iter().map(|(_, k)| *k).max().unwrap_or(0);
        let tied = u32::try_from(firms.iter().filter(|(_, k)| *k == most).count()).unwrap();
        assert!(most > 0 && tied <= left, "kaldırma sırası izin vermiyor");
        for entry in firms.iter_mut().filter(|(_, k)| *k == most) {
            entry.1 -= 1;
        }
        left -= tied;
    }
    let held: u32 = firms.iter().map(|(_, k)| *k).sum();
    let start = Holdings::independent(independent + held).unwrap();
    let next = (firms.iter().filter(|(_, k)| *k > 0))
        .fold(start, |h, (firm, k)| h.transfer(*firm, *k).unwrap());
    if c.injection > 0 {
        next.release_all()
    } else {
        next
    }
}

/// Seviye cinsinden büyüme adımı: `max(1, ⌊L × adım / 10.000⌋)`.
fn step(total: u32, step_bps: u32) -> u32 {
    (total * step_bps / 10_000).max(1)
}

/// Bölgenin tesislerinin ay sonu defterleri (satın almadan önce), kodun
/// kontrolünden bağımsız.
fn rebuilt(old: &World, report: &MonthReport, region: Region) -> Vec<Holdings> {
    let reports = facility_reports(report, region.index());
    let all = facilities(old, region);
    assert_eq!(reports.len(), all.len());
    (all.iter().zip(reports))
        .map(|((plant, held), c)| rebuilt_ledger(held, c, plant.company.level_places))
        .collect()
}

/// Sıra numarasının türü: son tesis ham madde tesisidir.
fn kind_at(world: &World, region: usize, plant: usize) -> Kind {
    let count = world.food_plants(Region::ALL[region]).len() + 1;
    assert!(plant < count, "tesis yok");
    if plant + 1 == count {
        Kind::RAW
    } else {
        Kind::FOOD
    }
}

/// Bir ayın satın almaları: fiyat, adım, geri ödeme ve tür.
fn check_purchases(at: &str, (old, report): (&World, &MonthReport), rules: &CompanyRules) {
    let firm_rules = rules.firms.as_ref().unwrap();
    let deals = firm_rules.deals.as_ref().unwrap();
    let price_bps = firm_rules.purchase.as_ref().map_or(0, |p| p.price_bps);
    for deal in &report.purchases {
        let region = Region::ALL[deal.region];
        assert_eq!(
            deal.kind,
            kind_at(old, deal.region, deal.plant),
            "{at}: tür"
        );
        let ledger = &rebuilt(old, report, region)[deal.plant];
        assert_eq!(deal.total, ledger.total(), "{at}");
        let k = step(ledger.total(), rules.capacity_step_bps).min(ledger.independent_levels());
        assert_eq!(deal.levels, k, "{at}: adım");
        let wide = u128::from(deal.worth) * u128::from(k) * u128::from(price_bps);
        let price = wide.div_ceil(u128::from(ledger.total()) * 10_000);
        assert_eq!(u128::from(deal.price), price, "{at}: fiyat");
        assert!(
            deal.gain > 0 && deal.payback <= deals.payback_months,
            "{at}"
        );
        assert_eq!(
            u64::from(deal.payback),
            deal.price.div_ceil(deal.gain),
            "{at}"
        );
    }
}

/// Bir ayın kurdurmaları: bedel, geri ödeme, tür ve gelecek ayın yapım parası.
fn check_builds(
    at: &str,
    (old, report, next): (&World, &MonthReport, Option<&MonthReport>),
    rules: &CompanyRules,
) {
    let deals = rules.firms.as_ref().unwrap().deals.as_ref().unwrap();
    for deal in &report.builds {
        assert_eq!(
            deal.kind,
            kind_at(old, deal.region, deal.plant),
            "{at}: tür"
        );
        let facility = facility_reports(report, deal.region)[deal.plant];
        assert_eq!(deal.cost, deal.places * facility.place_value, "{at}: bedel");
        assert!(deal.payback <= deals.payback_months, "{at}");
        let wait = u64::from(rules.build_months);
        assert_eq!(
            u64::from(deal.payback),
            deal.cost.div_ceil(deal.gain) + wait,
            "{at}"
        );
        if let Some(next) = next {
            let c = facility_reports(next, deal.region)[deal.plant];
            assert_eq!(c.grant_firm, Some(deal.firm), "{at}: yapım parası kimin");
            assert_eq!(c.grant + c.returned, deal.cost, "{at}: yapım parası");
        }
    }
}

/// Bir firma ayda en çok bir iş; bir tesiste ayda en çok bir iş.
fn check_once(at: &str, report: &MonthReport) {
    let mut firms: Vec<usize> = (report.purchases.iter().map(|d| d.firm))
        .chain(report.builds.iter().map(|d| d.firm))
        .collect();
    let mut sites: Vec<(usize, usize)> = (report.purchases.iter().map(|d| (d.region, d.plant)))
        .chain(report.builds.iter().map(|d| (d.region, d.plant)))
        .collect();
    let count = firms.len();
    firms.sort_unstable();
    firms.dedup();
    sites.sort_unstable();
    sites.dedup();
    assert_eq!(
        (firms.len(), sites.len()),
        (count, count),
        "{at}: ayda bir iş"
    );
}

/// Ay sonu defterleri ve firmaların seviyeleri: önceki defter, biten yapım,
/// kaldırma sırası, kurtarma (firmanın kâr payı seviyeleri), sonra satın alma.
fn check_ledgers(at: &str, (old, new, report): (&World, &World, &MonthReport)) {
    let mut levels = vec![(0u32, 0u32); report.firms.len()];
    for region in Region::ALL {
        let r = region.index();
        let ledgers = rebuilt(old, report, region);
        let after: Vec<Holdings> = (ledgers.iter().enumerate())
            .map(|(plant, ledger)| {
                let bought = report.purchases.iter();
                (bought.filter(|d| (d.region, d.plant) == (r, plant)))
                    .fold(ledger.clone(), |l, d| l.transfer(d.firm, d.levels).unwrap())
            })
            .collect();
        let now: Vec<Holdings> = facilities(new, region)
            .into_iter()
            .map(|(_, h)| h.clone())
            .collect();
        assert_eq!(now, after, "{at} {}: defter", region.name());
        let raw = ledgers.len() - 1;
        for (plant, ledger) in ledgers.iter().enumerate() {
            for (firm, k) in ledger.holders() {
                levels[firm].0 += k;
                if plant == raw {
                    levels[firm].1 += k;
                }
            }
        }
    }
    let told: Vec<(u32, u32)> = report
        .firms
        .iter()
        .map(|f| (f.levels, f.type_levels[1]))
        .collect();
    assert_eq!(told, levels, "{at}: firmaların seviyeleri");
}

/// Firma işleri ve seviye defterleri, kodun kendi kontrolünden bağımsız olarak,
/// gıda ve ham madde tesislerinde aynı kurallarla:
/// - defter: önceki defter, biten yapım, kaldırma sırası, kurtarma ve satın alma;
/// - satın alma: ilk 12 ayda yok; bir büyüme adımı (ya da kalan bağımsız seviye);
///   fiyat `⌈değer × k × fiyat_bps / (L × 10.000)⌉`; kasa yeter; geri ödeme sınırda;
/// - kurdurma: bedel iş yeri × o ayın iş yeri değeri; parası gelecek ay tesise o
///   firmanın yapım parası olarak geçer, kullanılmayanı yine ona döner;
/// - biten yapımın seviyeleri, yapımın başladığı ay parayı verenindir: firmanın
///   yapım parasıyla başladıysa o firmanın, tesisin kendi kasasıyla başladıysa
///   bağımsızların;
/// - bir firma ayda en çok bir iş, bir tesiste ayda en çok bir iş;
/// - firmanın seviyeleri (ve ham madde kısmı) ay sonu defterlerinin toplamı.
///
/// Firma parası `common::check_books` içindedir.
///
/// Tür başına (gıda, ham madde) satın alma ve kurdurma sayılarını döner.
fn check_firms(name: &str, history: &History, rules: &CompanyRules) -> [(usize, usize); 2] {
    let mut counts = [(0, 0); 2];
    let mut payers: Vec<Vec<Option<usize>>> = Vec::new();
    for (m, report) in history.reports().iter().enumerate() {
        let at = format!("{name} ay {}", m + 1);
        let (old, new) = (&history.worlds()[m], &history.worlds()[m + 1]);
        assert!(m + 1 >= 12 || report.purchases.is_empty(), "{at}: ilk yıl");
        payers.resize_with(Region::COUNT, Vec::new);
        for (r, payer) in payers.iter_mut().enumerate() {
            let reports = facility_reports(report, r);
            payer.resize(reports.len(), None);
            for (paid, c) in payer.iter_mut().zip(reports) {
                if c.opened_places > 0 {
                    assert_eq!(c.opened_for, *paid, "{at}: biten yapımın sahibi");
                }
                if c.construction > 0 {
                    *paid = (c.grant > 0).then_some(c.grant_firm).flatten();
                }
            }
        }
        check_purchases(&at, (old, report), rules);
        check_builds(&at, (old, report, history.reports().get(m + 1)), rules);
        check_once(&at, report);
        check_ledgers(&at, (old, new, report));
        for d in &report.purchases {
            counts[usize::from(d.kind == Kind::RAW)].0 += 1;
        }
        for d in &report.builds {
            counts[usize::from(d.kind == Kind::RAW)].1 += 1;
        }
    }
    counts
}

/// Gönderilen kurallar bütün senaryolarda, 500 ay boyunca (seviye kaldırma
/// 240. aydan sonra olur), bağımsız hesap ve firma kontrolünden geçer.
#[test]
fn the_shipped_rules_keep_the_books_in_every_scenario() {
    let shipped = rules();
    for name in SCENARIOS {
        let history = play(&scenario(name), &shipped, common::STEPS);
        common::check_books(&history);
        check_firms(name, &history, &shipped);
    }
}

/// Gönderilen kurallarla firmalar seviye edinir: satın alır ya da kurdurur ve
/// 500. ayda seviyeleri vardır; gıda ve ham madde tesislerinde.
#[test]
fn firms_acquire_levels() {
    let shipped = rules();
    let history = play(&scenario("baseline"), &shipped, common::STEPS);
    let [food, raw] = check_firms("baseline", &history, &shipped);
    assert!(food.0 + food.1 > 0, "gıdada hiç iş yok");
    assert!(raw.0 + raw.1 > 0, "ham maddede hiç iş yok");
    let held = |h: &Holdings| h.total() - h.independent_levels();
    let food_held: u32 = (Region::ALL.iter())
        .flat_map(|r| history.last().food_ledgers(*r))
        .map(held)
        .sum();
    let raw_held: u32 = (Region::ALL.iter())
        .map(|r| held(history.last().raw_ledger(*r)))
        .sum();
    assert!(food_held > 0 && raw_held > 0, "{food_held} {raw_held}");
}

/// Firmanın verimi ham madde fiyatına ve ticarete sızmaz: ham madde fiyatı
/// tesisin kendi bedelinden kurulur. Firmalı oyunun ortalama ham madde fiyatı,
/// ve bölgeler arası ticaret hacmi firmasız oyunla aynıdır (ölçülen: üç
/// senaryoda birebir). Gıda fiyatı sınırı `firms_do_not_make_food_dearer`.
#[test]
fn raw_ownership_does_not_move_raw_price_or_trade() {
    let measured = |history: &History| -> (u128, u128) {
        let months = || common::SETTLED + 1..=history.reports().len();
        let raws = || months().flat_map(|m| Region::ALL.map(|r| common::raw(history, m, r)));
        let paid: u128 = raws().map(|c| u128::from(c.sales)).sum();
        let sold: u128 = raws().map(|c| u128::from(c.sold)).sum();
        let traded: u128 = (history.reports().iter())
            .flat_map(|r| &r.routes)
            .map(|r| u128::from(r.units))
            .sum();
        (paid * 10_000 / sold, traded)
    };
    let without = CompanyRules {
        firms: None,
        ..rules()
    };
    for name in ["baseline", "together", "aging"] {
        let firms = play(&scenario(name), &rules(), common::STEPS);
        let held: u32 = (Region::ALL.iter())
            .map(|r| firms.last().raw_ledger(*r))
            .map(|h| h.total() - h.independent_levels())
            .sum();
        assert!(held > 0, "{name}: firmaların ham madde seviyesi yok");
        let (price, traded) = measured(&firms);
        let (base, base_traded) = measured(&play(&scenario(name), &without, common::STEPS));
        assert_eq!(price, base, "{name}: ham madde fiyatı");
        assert_eq!(traded, base_traded, "{name}: ticaret");
    }
}

/// Plandaki sınır: firmalar yarışırken halk kaybetmez. Ortalama gıda fiyatı
/// firmasız oyundan en çok %1 yüksektir (çekirdek kadro iki oyunda da vardır).
#[test]
fn firms_do_not_make_food_dearer() {
    let price = |history: &History| -> u128 {
        let markets = || {
            (common::SETTLED + 1..=history.reports().len())
                .flat_map(|m| Region::ALL.map(|region| common::market(history, m, region)))
        };
        let paid: u128 = markets().map(|m| u128::from(m.paid)).sum();
        let sold: u128 = markets().map(|m| u128::from(m.sold)).sum();
        paid * 10_000 / sold
    };
    let without = CompanyRules {
        firms: None,
        ..rules()
    };
    for name in ["baseline", "together", "aging"] {
        let with = price(&play(&scenario(name), &rules(), common::STEPS));
        let base = price(&play(&scenario(name), &without, common::STEPS));
        assert!(with * 100 <= base * 101, "{name}: fiyat {with} {base}");
    }
}

/// Bölgenin tek tesis listesi: tür sırasıyla gıda, sonra tarla; tür erişimcileri
/// ve eski erişimciler aynı tesisi ve aynı defteri verir.
#[test]
fn a_region_lists_its_facilities_by_kind() {
    let history = play(&scenario("baseline"), &rules(), 24);
    for world in [history.worlds().first(), history.last().into()]
        .into_iter()
        .flatten()
    {
        for region in Region::ALL {
            let list = world.facilities(region);
            let kinds: Vec<Kind> = list.iter().map(|p| p.kind).collect();
            assert_eq!(kinds, vec![Kind::FOOD, Kind::RAW]);
            assert_eq!(world.ledgers(region).len(), list.len());
            assert_eq!(
                world.facility(region, Kind::FOOD),
                world.food_plants(region).first()
            );
            assert_eq!(
                world.facility(region, Kind::RAW),
                Some(world.raw_plant(region))
            );
            assert_eq!(
                world.ledger(region, Kind::FOOD),
                world.food_ledgers(region).first()
            );
            assert_eq!(
                world.ledger(region, Kind::RAW),
                Some(world.raw_ledger(region))
            );
            assert_eq!(world.ledgers(region)[1], *world.raw_ledger(region));
        }
    }
}
