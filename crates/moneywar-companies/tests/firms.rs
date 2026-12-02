//! Firmalar, yatırım kasası (D0) ve firma parasıyla büyüme (D1). Sınırlar
//! koddan önce `docs/company-rivals-plan.md` dosyasına yazıldı. Sınırlar koddan önce
//! `docs/company-rivals-plan.md` dosyasına yazıldı.

mod common;

use common::{equal, play, rules, scenario};
use moneywar_companies::{Closed, EntryRules, FirmRules, FoodRules, History};
use moneywar_society::Region;

const MONTHS: u32 = 300;

fn without_firms() -> FoodRules {
    FoodRules {
        firms: None,
        ..equal()
    }
}

/// Tesisin kimden para beklediği işareti dışında her şey.
fn without_owner(plants: &[moneywar_companies::Plant]) -> serde_json::Value {
    let mut value = serde_json::to_value(plants).unwrap();
    for plant in value.as_array_mut().unwrap() {
        plant["company"].as_object_mut().unwrap().remove("by_firm");
    }
    value
}

/// Firma hesabı dışındaki her şey.
fn same_game(a: &History, b: &History) {
    for (month, (x, y)) in a.reports().iter().zip(b.reports()).enumerate() {
        assert_eq!(x.society, y.society, "ay {}", month + 1);
        assert_eq!(x.plants, y.plants, "ay {}", month + 1);
        assert_eq!(x.raw, y.raw, "ay {}", month + 1);
        assert_eq!(x.regions, y.regions, "ay {}", month + 1);
        assert_eq!(x.routes, y.routes, "ay {}", month + 1);
    }
    for (x, y) in a.worlds().iter().zip(b.worlds()) {
        assert_eq!(x.society(), y.society());
        for region in Region::ALL {
            assert_eq!(
                without_owner(x.plants(region)),
                without_owner(y.plants(region))
            );
            assert_eq!(x.raw_company(region), y.raw_company(region));
            assert_eq!(x.shop(region), y.shop(region));
        }
    }
}

/// Büyümeyen dünyada firmalar oyunu değiştirmez (D0 kabulü 1, D1'den sonra).
#[test]
fn firms_do_not_change_a_world_without_growth() {
    for name in ["baseline", "craft", "crisis"] {
        let s = scenario(name);
        same_game(
            &play(&s, &equal(), MONTHS),
            &play(&s, &without_firms(), MONTHS),
        );
    }
}

/// D0 kabulü (2): kâr payının dörtte üçü kalır, kasa her ay tutar.
#[test]
fn most_of_every_payout_stays_with_the_firm() {
    let history = play(&scenario("baseline"), &equal(), MONTHS);
    assert!(
        play(&scenario("baseline"), &without_firms(), 1)
            .last()
            .firms()
            .is_empty()
    );
    let mut kept = 0;
    for report in history.reports() {
        let plants: u64 = (report.plants.iter().flatten())
            .map(|p| p.company.payout)
            .sum();
        let firms: u64 = report.firms.iter().map(|f| f.payouts).sum();
        assert_eq!(plants, firms, "bütün tesisler firmalarındır");
        for firm in &report.firms {
            assert_eq!(firm.plants, 2);
            let three_quarters = firm.payouts * 3 / 4;
            assert!(firm.kept <= three_quarters && three_quarters <= firm.kept + 2);
            assert_eq!(
                firm.opening + firm.kept + firm.returned + firm.sold + firm.recovered,
                firm.invested + firm.excess + firm.closing
            );
            kept += firm.kept;
        }
    }
    let funds: u64 = history.last().firms().iter().map(|f| f.fund).sum();
    let spent: u64 = (history.reports().iter())
        .flat_map(|r| &r.firms)
        .map(|f| f.excess + f.invested)
        .sum();
    let returned: u64 = (history.reports().iter())
        .flat_map(|r| &r.firms)
        .map(|f| f.returned)
        .sum();
    assert!(kept > 0);
    assert_eq!(funds + spent, kept + returned);
}

/// D1: firmanın tesisi yalnız firma parasıyla, firmanın verdiği kadar yapar.
#[test]
fn firm_plants_build_only_with_firm_money() {
    let history = play(&scenario("growing"), &equal(), 500);
    let (mut grants, mut invested, mut projects) = (0, 0, 0);
    for (world, report) in history.worlds().iter().zip(history.reports()) {
        for region in Region::ALL {
            let owners = world.owners(region);
            for (owner, plant) in owners.iter().zip(&report.plants[region.index()]) {
                let c = &plant.company;
                if owner.is_some() {
                    assert!(c.construction == 0 || c.grant > 0, "parasız yapım");
                }
                grants += c.grant + c.returned;
                projects += u32::from(c.grant > 0);
            }
        }
        invested += report.firms.iter().map(|f| f.invested).sum::<u64>();
    }
    // Son ayın onayı gelecek aya kalır.
    let pending: u64 = (history.reports().last().unwrap().firms.iter())
        .map(|f| f.invested)
        .sum();
    assert_eq!(grants, invested - pending);
    assert!(projects > 20, "yapım {projects}");
}

/// D1 kabulü (b): büyüme eski kuralla ±%5 içinde sürer.
#[test]
fn growth_keeps_up_with_the_old_rule() {
    let capacity = |rules: &FoodRules| {
        let history = play(&scenario("growing"), rules, 500);
        (Region::ALL.iter())
            .flat_map(|r| history.last().plants(*r))
            .map(|p| p.company.capacity)
            .sum::<u64>()
    };
    let (new, old) = (capacity(&equal()), capacity(&without_firms()));
    assert!(
        new * 100 >= old * 95 && new * 100 <= old * 105,
        "{new} {old}"
    );
}

/// D2b: firmanın verimi her tesisinin dış girdisini ucuzlatır ya da pahalılaştırır.
#[test]
fn a_firms_efficiency_follows_its_plants() {
    let input_bps = [9_100, 9_400, 9_700, 10_000, 10_300, 10_600, 10_900];
    let firms = FirmRules {
        input_bps,
        ..equal().firms.unwrap()
    };
    let rules = FoodRules {
        firms: Some(firms),
        ..equal()
    };
    let history = play(&scenario("baseline"), &rules, 120);
    common::check_books(&history);
    for region in Region::ALL {
        let owners = history.first().owners(region);
        let plants = history.first().plants(region);
        for (owner, plant) in owners.iter().zip(plants) {
            assert_eq!(plant.input_bps, input_bps[owner.unwrap()]);
        }
        // Verimli firmanın tesisi ucuz satar ve daha çok müşterisi olur.
        let report = &history.reports()[119].plants[region.index()];
        let (a, b) = (owners[0].unwrap(), owners[1].unwrap());
        let (cheap, dear) = if a < b { (0, 1) } else { (1, 0) };
        assert!(report[cheap].company.price < report[dear].company.price);
        assert!(report[cheap].points > report[dear].points);
    }
}

const SPREAD: [u32; 7] = [9_100, 9_400, 9_700, 10_000, 10_300, 10_600, 10_900];

fn entry_rules() -> EntryRules {
    EntryRules {
        size_bps: 5_000,
        build_months: 6,
        forecast_months: 120,
        payback_months: 96,
        bad_payback_months: 120,
        bad_demand_bps: 9_000,
        bad_place_bps: 11_000,
        scrap_bps: 5_000,
        handover_months: 1,
        sale_months: 0,
    }
}

fn with_entry(input_bps: [u32; 7]) -> FoodRules {
    let firms = FirmRules {
        input_bps,
        entry: Some(entry_rules()),
        ..equal().firms.unwrap()
    };
    FoodRules {
        firms: Some(firms),
        ..equal()
    }
}

/// D2c: giriş parası yalnız firma kasasından çıkar ve tesis yapım bitince açılır.
fn check_entries(history: &History) {
    for (month, report) in history.reports().iter().enumerate() {
        let (before, after) = (&history.worlds()[month], &history.worlds()[month + 1]);
        for (id, firm) in report.firms.iter().enumerate() {
            assert_eq!(
                firm.opening + firm.kept + firm.returned + firm.sold + firm.recovered,
                firm.invested + firm.entered + firm.excess + firm.closing
            );
            assert_eq!(after.firms()[id].fund, firm.closing);
            let paid: u64 = (report.entries.started.iter())
                .filter(|e| e.firm == id)
                .map(|e| e.paid)
                .sum();
            assert_eq!(firm.entered, paid, "ay {}", month + 1);
            let sold: u64 = (report.entries.started.iter())
                .filter(|e| e.seller == Some(id))
                .map(|e| e.to_seller)
                .sum();
            assert_eq!(firm.sold, sold, "ay {}", month + 1);
            let recovered: u64 = (report.closed.iter())
                .filter(|c| c.firm == Some(id))
                .map(|c| c.state.company.cash)
                .sum();
            assert_eq!(firm.recovered, recovered, "ay {}", month + 1);
        }
        // Bağımsız sahibe giden satış parası oyundan çıkar ve kayıtlıdır.
        let outside: u64 = (report.entries.started.iter())
            .filter(|e| e.seller.is_none())
            .map(|e| e.to_seller)
            .sum();
        assert_eq!(report.entries.to_outside, outside, "ay {}", month + 1);
        // Kasa, satılık yer olmasaydı ödenecek tam bedele yetmiştir.
        for entry in &report.entries.started {
            let firm = &report.firms[entry.firm];
            assert!(entry.paid <= entry.full_paid);
            assert!(entry.full_paid <= firm.closing + firm.entered - firm.sold);
        }
        for region in Region::ALL {
            let i = region.index();
            let opened = (report.entries.opened.iter())
                .filter(|e| e.region == i)
                .count();
            let started = (report.entries.started.iter()).filter(|e| e.region == i);
            assert!(started.count() <= 1);
            let closed = report.closed.iter().filter(|c| c.region == i).count();
            assert_eq!(
                after.plants(region).len() + closed,
                before.plants(region).len() + opened
            );
            assert_eq!(after.plants(region).len(), after.owners(region).len());
        }
        // Karar ayından tam `build_months` ay sonra açılır.
        for opened in &report.entries.opened {
            // Devralınan tesis bir ayda açılır.
            let wait = if opened.reused > 0 { 1 } else { 6 };
            let decided = &history.reports()[month - wait].entries.started;
            assert!(
                decided
                    .iter()
                    .any(|e| (e.firm, e.region) == (opened.firm, opened.region))
            );
        }
        let building = before.entries().len() + report.entries.started.len();
        assert_eq!(
            after.entries().len() + report.entries.opened.len(),
            building
        );
    }
}

/// D2c kabul: eşit firmalar hiçbir yere girmez; oyun girişsiz hâliyle aynıdır.
#[test]
fn equal_firms_never_enter() {
    for name in ["baseline", "growing"] {
        let history = play(&scenario(name), &with_entry([10_000; 7]), MONTHS);
        check_entries(&history);
        let started: usize = (history.reports().iter())
            .map(|r| r.entries.started.len())
            .sum();
        assert_eq!(started, 0, "{name}");
        let plain = play(&scenario(name), &equal(), MONTHS);
        for region in Region::ALL {
            assert_eq!(history.last().plants(region), plain.last().plants(region));
        }
    }
}

/// D2c kabul: verimli firma pahalı rakiplerin bölgesine girer, en verimsiz
/// giremez ve kimse pazarın yarısını geçmez.
#[test]
fn efficient_firms_enter_dear_regions() {
    // `aging`: işçi azalınca maaş primi artar; tahmin primsiz maaşa bakarsa
    // bütün firmalar her yere girer.
    for name in ["baseline", "growing", "aging"] {
        let history = play(&scenario(name), &with_entry(SPREAD), 500);
        common::check_books(&history);
        check_entries(&history);
        let starts = |from: usize, to: usize| -> Vec<usize> {
            (history.reports()[from..to].iter())
                .flat_map(|r| &r.entries.started)
                .map(|e| e.firm)
                .collect()
        };
        assert!(
            starts(0, 120).contains(&0),
            "{name}: en verimli firma girmedi"
        );
        assert!(
            !starts(0, 500).contains(&6),
            "{name}: en verimsiz firma girdi"
        );
        let (history, late) = (&history, 440);
        let sales = |firm: Option<usize>| -> u64 {
            let mut sum = 0;
            for (month, report) in history.reports().iter().enumerate().skip(late) {
                for region in Region::ALL {
                    let owners = history.worlds()[month + 1].owners(region);
                    sum += (report.plants[region.index()].iter().zip(owners))
                        .filter(|(_, owner)| firm.is_none() || **owner == firm)
                        .map(|(plant, _)| plant.company.sales)
                        .sum::<u64>();
                }
            }
            sum
        };
        let all = sales(None);
        for firm in 0..7 {
            assert!(
                sales(Some(firm)) * 2 < all,
                "{name}: firma {firm} yarıyı geçti"
            );
        }
    }
}

/// Plandaki 53. sınır: firmalar yarışırken halk kaybetmez. Ortalama gıda fiyatı eşit
/// firmalı, girişsiz oyundan en çok %1 yüksek, en düşük stok en çok 5 puan düşüktür.
/// Karşılaştırılan oyunda da çekirdek kadro vardır; yoksa yarışın değil, kadronun
/// maliyeti ölçülürdü.
#[test]
fn competition_does_not_hurt_people() {
    let measure = |history: &History| -> (u128, u64) {
        let markets = || {
            (common::SETTLED + 1..=history.reports().len())
                .flat_map(|m| Region::ALL.map(|region| common::market(history, m, region)))
        };
        let paid: u128 = markets().map(|m| u128::from(m.paid)).sum();
        let sold: u128 = markets().map(|m| u128::from(m.sold)).sum();
        let lowest = markets().map(common::coverage).min().unwrap();
        (paid * 10_000 / sold, lowest)
    };
    for name in ["baseline", "together", "aging"] {
        let (price, stock) = measure(&play(&scenario(name), &rules(), 500));
        let base = FoodRules {
            core_crew: rules().core_crew,
            ..equal()
        };
        let (old_price, old_stock) = measure(&play(&scenario(name), &base, 500));
        assert!(
            price * 100 <= old_price * 101,
            "{name}: fiyat {price} {old_price}"
        );
        assert!(stock + 500 >= old_stock, "{name}: stok {stock} {old_stock}");
    }
}

/// Plandaki 50. sınırın küçülme kolu: müşteri kaybeden tesis batmadan küçülür. Hiçbir
/// tesis 24 ay üst üste zarar etmez, el değiştirmez; gıda eksilmez.
#[test]
fn losing_plants_shrink_without_failing() {
    for name in ["baseline", "aging"] {
        let history = play(&scenario(name), &rules(), 500);
        let mut shrunk = 0;
        for region in Region::ALL {
            let i = region.index();
            let entered = history.last().plants(region).len() > 2;
            for plant in 0..2 {
                let capacity =
                    |w: &moneywar_companies::World| w.plants(region)[plant].company.capacity;
                shrunk +=
                    usize::from(entered && capacity(history.last()) < capacity(history.first()));
            }
            let count = history.last().plants(region).len();
            for plant in 0..count {
                let mut streak = 0;
                for report in history.reports() {
                    let Some(r) = report.plants[i].get(plant) else {
                        continue;
                    };
                    streak = if r.company.profit < 0 { streak + 1 } else { 0 };
                    assert!(streak < 24, "{name} {}: tesis {plant}", region.name());
                    assert_eq!(r.company.injection, 0, "{name} {}", region.name());
                }
            }
            for month in common::SETTLED + 1..=500 {
                let market = common::market(&history, month, region);
                assert!(common::coverage(market) >= 9_500, "{name} ay {month}");
            }
        }
        assert!(shrunk > 0, "{name}: girişten sonra küçülen eski tesis yok");
    }
}

/// Gerçek kurallar (verim farkı ve giriş) bütün senaryolarda bağımsız hesap
/// kontrolünden geçer.
#[test]
fn the_real_rules_keep_the_books_in_every_scenario() {
    let names = [
        "aging",
        "away",
        "baseline",
        "craft",
        "crisis",
        "growing",
        "migration",
        "mixed",
        "price_crisis",
        "together",
    ];
    for name in names {
        let history = play(&scenario(name), &rules(), 300);
        common::check_books(&history);
        check_entries(&history);
        let entries: usize = (history.reports().iter())
            .map(|r| r.entries.started.len())
            .sum();
        assert!(entries > 0, "{name}: giriş yok");
    }
}

/// Kapanan her tesis gerçekten batmıştır, bölgesinde rakibi kalır, sahiplik
/// listesinden çıkar ve gıda eksilmez. Kapanış, bağımsız hesap kontrolünden geçer.
fn check_closings(name: &str, history: &History) -> usize {
    let mut count = 0;
    for (month, report) in history.reports().iter().enumerate() {
        let (before, after) = (&history.worlds()[month], &history.worlds()[month + 1]);
        for gone in &report.closed {
            let region = Region::ALL[gone.region];
            let at = format!("{name}, ay {} {}", month + 1, region.name());
            let played = &report.plants[gone.region];
            let company = &gone.state.company;
            let crew = (company.capacity / 10).max(1);
            assert!(
                company.cash < crew * played[gone.plant].company.wage,
                "{at}"
            );
            assert!(company.project.is_none(), "{at}: yapımı süren tesis");
            assert_eq!(before.owners(region)[gone.plant], gone.firm, "{at}");
            assert!(played.len() >= 2, "{at}: son tesis kapandı");
            assert!(!after.plants(region).is_empty(), "{at}");
            assert_eq!(after.plants(region).len(), after.owners(region).len());
            let same = (report.closed.iter())
                .filter(|c| (c.region, c.plant) == (gone.region, gone.plant))
                .count();
            assert_eq!(same, 1, "{at}: iki kez kapandı");
            // Kalan kasa sahibine: firmanınsa kasasına (`recovered`), bağımsız
            // sahibinse oyundan çıkar.
            let outside = if gone.firm.is_some() { 0 } else { company.cash };
            assert_eq!(gone.to_outside, outside, "{at}");
            count += 1;
        }
        if month >= common::SETTLED {
            for region in Region::ALL {
                let market = common::market(history, month + 1, region);
                assert!(common::coverage(market) >= 10_000, "{name}: gıda eksik");
            }
        }
    }
    count
}

/// Bölgenin satılık yerleri: `(yerler, satıcı, kalan ay)`.
type Pool = Option<(u64, Option<usize>, u32)>;

/// Satılık yerler, oyunun kendi havuzu kullanılmadan kapanışlardan yeniden
/// kurulur: kapanan tesisin yerleri `months` ay satılıktır; bölgedeki yeni kapanış
/// eski havuzu siler, aynı ay iki kapanış hiçbir yeri satılığa çıkarmaz.
fn rebuilt_pools(
    old: [Pool; Region::COUNT],
    closed: &[Closed],
    months: u32,
) -> [Pool; Region::COUNT] {
    std::array::from_fn(|region| {
        let gone: Vec<&Closed> = closed.iter().filter(|c| c.region == region).collect();
        match gone.as_slice() {
            _ if months == 0 => None,
            [] => old[region]
                .filter(|p| p.2 > 1)
                .map(|(n, seller, left)| (n, seller, left - 1)),
            [one] => Some((one.state.company.capacity, one.firm, months)).filter(|p| p.0 > 0),
            _ => None,
        }
    })
}

/// Satılık yerleri devralan her giriş: bölgede o ay satılık yer vardır, alıcı
/// eski sahibi değildir, devralınan yerler havuzu ve tesisi aşmaz, yarı fiyatına
/// eski sahibine ödenir ve havuzdan düşer. Tam bedel, hiçbir yer satılık
/// değilmiş gibi hesaplanır. Satışların ve satılık yer olan bölge-ayların
/// sayısını döner.
fn check_sales(name: &str, history: &History, months: u32) -> (usize, usize) {
    let (mut count, mut open) = (0, 0);
    let mut pools: [Pool; Region::COUNT] = [None; Region::COUNT];
    for (month, report) in history.reports().iter().enumerate() {
        pools = rebuilt_pools(pools, &report.closed, months);
        for entry in &report.entries.started {
            let at = format!("{name}, ay {} bölge {}", month + 1, entry.region);
            let value = (report.plants[entry.region].iter())
                .map(|p| p.company.place_value)
                .max()
                .unwrap();
            let capacity = entry.plant.company.capacity;
            let rest = entry.paid - entry.place;
            assert_eq!(entry.full_paid, rest + capacity * value, "{at}: tam bedel");
            let pool = &mut pools[entry.region];
            let buys = pool.is_some_and(|(_, seller, _)| seller != Some(entry.firm));
            if !buys {
                assert_eq!(
                    (entry.reused, entry.to_seller, entry.seller),
                    (0, 0, None),
                    "{at}"
                );
                assert_eq!(entry.months_left, 6, "{at}");
                continue;
            }
            let (left, seller, _) = pool.as_mut().unwrap();
            assert_eq!(entry.reused, capacity.min(*left), "{at}");
            assert_eq!(entry.seller, *seller, "{at}");
            assert_ne!(*seller, Some(entry.firm), "{at}: kendi yerini aldı");
            assert_eq!(entry.to_seller, entry.reused * (value / 2), "{at}");
            assert_eq!(
                entry.place,
                entry.to_seller + (capacity - entry.reused) * value,
                "{at}"
            );
            assert_eq!(entry.months_left, 1, "{at}");
            *left -= entry.reused;
            if *left == 0 {
                *pool = None;
            }
            count += 1;
        }
        let after = &history.worlds()[month + 1];
        let mut seen: [Pool; Region::COUNT] = [None; Region::COUNT];
        for pool in after.for_sale() {
            assert!(seen[pool.region].is_none(), "{name}: iki havuz");
            seen[pool.region] = Some((pool.capacity, pool.seller, pool.months_left));
        }
        assert_eq!(seen, pools, "{name}, ay {}", month + 1);
        open += after.for_sale().len();
    }
    (count, open)
}

fn sale_months(rules: &FoodRules) -> u32 {
    (rules.firms.as_ref())
        .and_then(|f| f.entry.as_ref())
        .map_or(0, |e| e.sale_months)
}

/// Plandaki 50. sınırın batma kolu: çekirdek kadro yüzünden tutunamayan yeni tesis
/// kapanır. Kural kapalıyken aynı oyunda hiçbir tesis kapanmaz. Gönderilen
/// kurallarda satış kapalıdır (`sale_months: 0`): hiçbir yer satılığa çıkmaz.
#[test]
fn broke_plants_close_and_their_regions_keep_food() {
    let mut closed = 0;
    assert_eq!(sale_months(&rules()), 0);
    for name in ["baseline", "together", "aging", "growing", "migration"] {
        let history = play(&scenario(name), &rules(), 500);
        common::check_books(&history);
        check_entries(&history);
        closed += check_closings(name, &history);
        assert_eq!(check_sales(name, &history, 0), (0, 0), "{name}");
        let off = FoodRules {
            closes_broke: false,
            ..rules()
        };
        let open = play(&scenario(name), &off, 500);
        assert!(open.reports().iter().all(|r| r.closed.is_empty()), "{name}");
    }
    assert!(closed > 0, "hiç kapanış yok");
}

/// Satış açıkken kapanan tesisin yerleri satılığa çıkar, süresi bitince yok
/// olur ve hesaplar tutar. Ölçümde tam bedelle giren rakip çıkmadığı için satış
/// sayısı sınanmaz; satışın kendisi birim testlerindedir.
#[test]
fn vacant_places_stay_on_sale_for_the_set_months() {
    let mut open = 0;
    for name in ["together", "growing", "migration"] {
        let mut rules = rules();
        let entry = rules.firms.as_mut().and_then(|f| f.entry.as_mut()).unwrap();
        entry.sale_months = 24;
        let history = play(&scenario(name), &rules, 500);
        common::check_books(&history);
        check_entries(&history);
        check_closings(name, &history);
        open += check_sales(name, &history, 24).1;
    }
    assert!(open > 0, "hiç satılık yer yok");
}
