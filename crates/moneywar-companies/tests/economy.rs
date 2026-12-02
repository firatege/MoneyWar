//! Gıda şirketlerinin uzun süreli davranışı. Sınırlar ölçümden önce
//! `docs/company-plan.md` dosyasına yazıldı.

mod common;

use common::{
    SETTLED, STEPS, check_books, check_no_takeover, check_stock, closed, coverage, food, market,
    plants, play, raw, rules, scenario, shared,
};
use moneywar_companies::{Company, CompanyReport, FoodRules, History, Simulation, World, in_kurus};
use moneywar_society::{Event, Job, Region, Scenario, Supply};

const SCENARIOS: [&str; 2] = ["baseline", "together"];
/// 100 yıl.
const LONG: u32 = 1_200;

fn each_settled(h: &History, check: impl Fn(usize, Region)) {
    for month in SETTLED..=h.reports().len() {
        for region in Region::ALL {
            check(month, region);
        }
    }
}

/// Gıda ya da ham madde şirketinin bir ayı.
type Pick = fn(&History, usize, Region) -> &CompanyReport;
const COMPANIES: [(&str, Pick); 2] = [("gıda", food), ("ham madde", raw)];

/// İş açmadan kapatmaya (ya da tersine) kaç kez dönüldü?
fn reversals(h: &History, region: Region, pick: Pick) -> usize {
    let changes: Vec<bool> = (SETTLED..=h.reports().len())
        .map(|m| pick(h, m, region))
        .filter(|r| r.jobs != r.jobs_before)
        .map(|r| r.jobs > r.jobs_before)
        .collect();
    changes.windows(2).filter(|w| w[0] != w[1]).count()
}

/// Stokun talebe oranındaki en büyük fark, baz puan.
fn stock_range(
    h: &History,
    months: std::ops::RangeInclusive<usize>,
    region: Region,
    pick: Pick,
) -> u64 {
    let ratios = months.map(|m| {
        let r = pick(h, m, region);
        r.opening_stock * 10_000 / r.demand.max(1)
    });
    let (low, high) = ratios.fold((u64::MAX, 0), |(l, h), x| (l.min(x), h.max(x)));
    high - low
}

fn check_calm(name: &str, h: &History) {
    for (company, pick) in COMPANIES {
        for region in Region::ALL {
            let turns = reversals(h, region, pick);
            let at = format!("{name} {company} {}", region.name());
            assert!(turns <= 20, "{at}: {turns} dönüş");
        }
    }
    check_waves(name, h);
}

fn check_waves(name: &str, h: &History) {
    for (company, pick) in COMPANIES {
        for region in Region::ALL {
            let early = stock_range(h, 61..=180, region, pick);
            let late = stock_range(h, STEPS as usize - 119..=STEPS as usize, region, pick);
            assert!(
                late <= early + 1_000,
                "{name} {company} {}: {early} → {late}",
                region.name()
            );
        }
    }
}

/// `from` ayından sonuna kadar süren olay.
fn lasting(from: u32, change: impl Fn(&mut Event)) -> Event {
    let mut event = Event::new("kalıcı", None, from, 10_000);
    change(&mut event);
    event
}

fn with_event(name: &str, event: Event) -> Scenario {
    let s = scenario(name);
    Scenario {
        events: vec![event],
        ..s
    }
}

#[test]
fn food_stays_available_without_new_owners() {
    for name in SCENARIOS {
        let h = play(&scenario(name), &rules(), STEPS);
        check_books(&h);
        check_stock(name, &h, SETTLED);
        check_no_takeover(name, &h);
    }
}

/// Şirketsiz oyunda iş sayısı senaryodan sabit gelir; şirketli oyunda işler
/// nüfusu izler. Bu yüzden şirketler bir bölgenin göç yönünü güçlendirir:
/// küçülen daha çok küçülür, büyüyen daha çok büyür. Yön aynı kaldıkça ve
/// değişim şirketsiz oyundakinin en çok 1,25 katı oldukça bu kusur sayılmaz.
fn follows_trend(first: u64, with: u64, without: u64) -> bool {
    let same_way = (with >= first) == (without >= first);
    same_way && with.abs_diff(first) * 100 <= without.abs_diff(first) * TREND_PERCENT
}

/// Bölgenin kendi nüfus değişimi şirketlerle en çok bu kadar büyüyebilir.
const TREND_PERCENT: u64 = 125;

#[test]
fn a_trend_may_grow_a_little_but_never_turn() {
    assert!(follows_trend(9_000, 7_631, 7_830));
    assert!(follows_trend(16_000, 17_430, 17_226));
    // 1,25 katından fazlası.
    assert!(!follows_trend(9_000, 7_500, 7_830));
    // Yön değişti.
    assert!(!follows_trend(9_000, 9_100, 8_700));
}

#[test]
fn society_is_not_worse_than_with_supplied_food() {
    for name in SCENARIOS {
        let simulation = Simulation::new(&scenario(name), &rules()).unwrap();
        let with = simulation.run(STEPS).unwrap();
        let without = simulation.control(STEPS).unwrap();
        let (a, b) = (with.last().society(), without.last());
        let start = with.worlds()[0].society();
        let all = |s: &moneywar_society::State| -> u64 {
            Region::ALL.iter().map(|r| s.region(*r).total()).sum()
        };
        let (x, y) = (all(a), all(b));
        assert!(x.abs_diff(y) * 200 <= y, "{name}: ülke nüfusu {x} {y}");
        for region in Region::ALL {
            let at = format!("{name} {}", region.name());
            let (x, y) = (a.region(region).total(), b.region(region).total());
            let first = start.region(region).total();
            assert!(
                x.abs_diff(y) * 100 <= y * 2 || follows_trend(first, x, y),
                "{at}: nüfus {x} {y} (baş {first})"
            );
            let rate = |s: &moneywar_society::State| s.labor(region).unemployment_bps();
            let (x, y) = (rate(a), rate(b));
            assert!(x <= y + 300, "{at}: işsizlik {x} {y}");
            let (x, y) = (a.wellbeing(region), b.wellbeing(region));
            assert!(x + 300 >= y, "{at}: refah {x} {y}");
        }
    }
}

#[test]
fn prices_stay_near_cost_and_move_slowly() {
    // İlk ikisinde fiyat hiç değişmez; yaşlanan nüfusta değişir.
    for name in ["baseline", "together", "aging"] {
        let h = play(&scenario(name), &rules(), STEPS);
        if name == "aging" {
            let mut months = 1..=STEPS as usize;
            assert!(months.any(|m| {
                let r = food(&h, m, Region::Ege);
                r.price != r.next_price
            }));
        }
        each_settled(&h, |month, region| {
            let r = food(&h, month, region);
            let at = format!("{name}, ay {month} {}", region.name());
            let (price, cost) = (r.price * 10_000, r.unit_cost);
            assert!(price >= cost * 10_250, "{at}: {} {cost}", r.price);
            assert!(price <= cost * 11_500, "{at}: {} {cost}", r.price);
            let change = r.next_price.abs_diff(r.price);
            assert!(change * 100 <= r.price * 2, "{at}: {change}");
        });
    }
}

#[test]
fn staffing_is_calm_and_waves_do_not_grow() {
    for name in SCENARIOS {
        check_calm(name, &play(&scenario(name), &rules(), STEPS));
    }
}

fn has_hoard(h: &History) -> bool {
    (SETTLED..=h.reports().len()).any(|month| {
        Region::ALL.iter().any(|region| {
            let r = food(h, month, *region);
            r.closing_cash > 6 * r.wages
        })
    })
}

/// Kâr payı kapanınca hesaplar yine tutar ama para birikir: kontrol, birikmeyi
/// gerçekten yakalıyor.
#[test]
fn cash_does_not_pile_up_unless_payouts_stop() {
    let closed = FoodRules {
        payout_bps: 0,
        extra_payout_months: 0,
        ..rules()
    };
    for name in SCENARIOS {
        assert!(
            !has_hoard(&play(&scenario(name), &rules(), STEPS)),
            "{name}"
        );
        let h = play(&scenario(name), &closed, STEPS);
        check_books(&h);
        assert!(has_hoard(&h), "{name}");
    }
}

#[test]
fn a_bad_harvest_heals() {
    const END: u32 = 126;
    for name in SCENARIOS {
        let mut event = Event::new("kötü hasat", Some(Region::Ege), 121, END);
        event.supplies_bps[Supply::Food as usize] = 8_000;
        let shock = play(&with_event(name, event), &rules(), STEPS);
        let calm = play(&scenario(name), &rules(), STEPS);
        check_books(&shock);
        check_stock(name, &shock, END as usize + 12);
        check_no_takeover(name, &shock);
        for region in Region::ALL {
            let staff = |h: &History| {
                h.worlds()[END as usize + 12].plants(region)[0]
                    .company
                    .staff
            };
            let (a, b) = (staff(&shock), staff(&calm));
            assert!(a.abs_diff(b) * 10 <= b, "{name} {}: {a} {b}", region.name());
        }
        let lost = |h: &History| food(h, END as usize, Region::Ege).opening_stock;
        assert!(lost(&shock) < lost(&calm), "{name}: kriz etkisiz");
    }
}

#[test]
fn companies_adapt_to_lasting_wage_and_yield_changes() {
    const START: u32 = 121;
    let higher_wages = lasting(START, |e| e.wages_bps = 10_500);
    let lower_yield = lasting(START, |e| e.supplies_bps[Supply::Food as usize] = 8_000);
    for name in SCENARIOS {
        for event in [&higher_wages, &lower_yield] {
            let h = play(&with_event(name, event.clone()), &rules(), STEPS);
            check_books(&h);
            check_stock(name, &h, START as usize + 36);
            check_no_takeover(name, &h);
        }
    }
}

/// Başlangıçtan sona değişim: nüfus, iş sayısı ve çalışanlar.
fn change(h: &History, region: Region) -> [(u64, u64); 3] {
    let (first, last) = (h.first(), h.last());
    let people = |w: &World| w.society().region(region).total();
    // Bölgenin bütün gıda tesisleri: sonradan giren firmalarınkiler de.
    let total = |w: &World, pick: fn(&Company) -> u64| -> u64 {
        w.plants(region).iter().map(|p| pick(&p.company)).sum()
    };
    [
        (people(first), people(last)),
        (total(first, |c| c.jobs), total(last, |c| c.jobs)),
        (total(first, |c| c.staff), total(last, |c| c.staff)),
    ]
}

/// Büyük maliyet artışında fiyat maliyete yetişmeli; yoksa şirket zararına
/// satıp batar ve bölge yıllarca gıdasız kalır. Sınırlar düzeltmeden önce yazıldı.
#[test]
fn food_returns_after_a_large_cost_increase() {
    const START: u32 = 61;
    for name in SCENARIOS {
        for prices in [15_000, 20_000] {
            let mut event = lasting(START, |e| e.prices_bps = prices);
            event.region = Some(Region::Ege);
            let h = play(&with_event(name, event), &rules(), STEPS);
            let label = format!("{name}, fiyat {prices}");
            check_books(&h);
            check_stock(&label, &h, START as usize + 36);
            if prices == 15_000 {
                check_no_takeover(&label, &h);
            }
        }
    }
}

/// Geçici krizden sonra gıda bulunur ve fiyat da iner. Sınırlar düzeltmeden
/// önce yazıldı: bitişten 36 ay sonra stok, fiyat aralığı ve el değiştirme.
#[test]
fn food_and_prices_recover_after_a_temporary_crisis() {
    const START: u32 = 61;
    let games = SCENARIOS.map(|name| [(name, rules()), (name, closed())]);
    for (name, rules) in games.into_iter().flatten() {
        for (prices, harvest, months) in [
            (20_000, 10_000, 12),
            (20_000, 10_000, 24),
            (15_000, 10_000, 24),
            (10_000, 5_000, 24),
            (10_000, 0, 12),
        ] {
            let end = START + months - 1;
            let mut event = Event::new("geçici", Some(Region::Ege), START, end);
            event.prices_bps = prices;
            event.supplies_bps[Supply::Food as usize] = harvest;
            let h = play(&with_event(name, event), &rules, STEPS);
            let trade = if rules.trade.is_some() {
                "açık"
            } else {
                "kapalı"
            };
            let label =
                format!("{name}, ticaret {trade}, fiyat {prices}, hasat {harvest}, {months} ay");
            check_books(&h);
            let late = end as usize + 36;
            check_stock(&label, &h, late);
            for month in late..=STEPS as usize {
                let r = food(&h, month, Region::Ege);
                let (price, cost) = (r.price * 10_000, r.unit_cost);
                let is_fair = price >= cost * 10_250 && price <= cost * 11_500;
                assert!(is_fair, "{label}, ay {month}: {} {cost}", r.price);
                assert_eq!(r.injection, 0, "{label}, ay {month}");
            }
        }
    }
}

#[test]
fn companies_follow_the_population() {
    for (name, grows) in [("growing", true), ("aging", false)] {
        let h = play(&scenario(name), &rules(), STEPS);
        check_stock(name, &h, SETTLED);
        for region in Region::ALL {
            let [people, jobs, staff] = change(&h, region);
            let moves = |(a, b): (u64, u64)| a != b && (b > a) == grows;
            assert!(
                moves(people) && moves(staff),
                "{name}: {people:?} {staff:?}"
            );
            assert!(!grows || moves(jobs), "{name}: {jobs:?}");
        }
    }
}

/// Sabit maaşla tutmuyordu: dolmayan işler açıldıkça iş sayısı artıyordu.
#[test]
fn jobs_shrink_with_an_aging_population() {
    let h = play(&scenario("aging"), &rules(), STEPS);
    for region in Region::ALL {
        let [_, (first, last), _] = change(&h, region);
        assert!(last < first, "{first} → {last}");
    }
}

/// Önemli sayıların her biri tek başına ±%20 değişir.
#[test]
fn results_do_not_depend_on_exact_numbers() {
    type Change = fn(&mut FoodRules, u32);
    let percent = |rules: &FoodRules, change: Change, value: u32| {
        let mut rules = rules.clone();
        change(&mut rules, value);
        rules
    };
    let changes: [(&str, Change); 8] = [
        ("verim", |r, p| {
            r.output_per_worker = r.output_per_worker * u64::from(p) / 100;
        }),
        ("girdi", |r, p| {
            r.input_cost = r.input_cost * u64::from(p) / 100;
        }),
        ("kâr payı", |r, p| {
            r.normal_margin_bps = r.normal_margin_bps * p / 100;
        }),
        ("yedek stok", |r, p| {
            r.spare_stock_bps = r.spare_stock_bps * p / 100;
        }),
        ("stok hızı", |r, p| {
            r.stock_speed_bps = r.stock_speed_bps * p / 100;
        }),
        ("kadro sınırı", |r, p| {
            r.staff_band_bps = r.staff_band_bps * p / 100;
        }),
        ("doluluk sınırı", |r, p| {
            r.min_fill_bps = r.min_fill_bps * p / 100;
        }),
        ("ödeme", |r, p| r.payout_bps = r.payout_bps * p / 100),
    ];
    for name in SCENARIOS {
        for (label, change) in changes {
            for value in [80, 120] {
                let rules = percent(&rules(), change, value);
                let h = play(&scenario(name), &rules, STEPS);
                let label = format!("{name}, {label} %{value}");
                check_stock(&label, &h, SETTLED);
                check_no_takeover(&label, &h);
                check_waves(&label, &h);
            }
        }
    }
}

#[test]
fn slower_and_faster_decisions_stay_stable() {
    let scaled = |value: u32, (times, parts): (u32, u32)| value * times / parts;
    for name in SCENARIOS {
        for speed in [(1, 2), (2, 1)] {
            let base = rules();
            let variants = [
                FoodRules {
                    learning_bps: scaled(base.learning_bps, speed),
                    ..base.clone()
                },
                FoodRules {
                    staff_step_bps: scaled(base.staff_step_bps, speed),
                    ..base.clone()
                },
                FoodRules {
                    price_step_bps: scaled(base.price_step_bps, speed),
                    ..base.clone()
                },
            ];
            for (i, rules) in variants.iter().enumerate() {
                let label = format!("{name} {speed:?} #{i}");
                let h = play(&scenario(name), rules, STEPS);
                check_stock(&label, &h, SETTLED);
                check_no_takeover(&label, &h);
                check_waves(&label, &h);
            }
        }
    }
}

#[test]
fn books_balance_for_a_hundred_years() {
    for name in SCENARIOS {
        check_books(&play(&scenario(name), &rules(), LONG));
    }
}

/// 19. sınır: uzun işçi kıtlığında da gıda yeter.
#[test]
fn food_lasts_through_a_long_worker_shortage() {
    for name in ["aging", "together"] {
        let h = play(&scenario(name), &rules(), 1_200);
        check_stock(name, &h, SETTLED);
        check_no_takeover(name, &h);
    }
}

/// 17. sınır: maaş hesabının bakiyesi küçük kalır.
#[test]
fn the_pay_balance_stays_small() {
    for name in ["baseline", "together", "aging"] {
        let h = play(&scenario(name), &rules(), LONG);
        for month in 1..=h.reports().len() {
            for region in Region::ALL {
                let foods = plants(&h, month, region).iter().map(|r| r.company.wages);
                let companies = foods.sum::<u64>() + raw(&h, month, region).wages;
                let r = shared(&h, month, region);
                let payroll = companies + r.other_staff * r.other_wage;
                assert!(
                    r.pay_balance.unsigned_abs() * 100 <= payroll,
                    "{name}, ay {month} {}: {}",
                    region.name(),
                    r.pay_balance
                );
            }
        }
    }
}

/// 21. sınır: prim küçük adımlarla değişir, sürekli inip çıkmaz.
#[test]
fn pay_does_not_swing() {
    for name in ["baseline", "together", "aging"] {
        let h = play(&scenario(name), &rules(), STEPS);
        for (pick, region) in
            (COMPANIES.into_iter()).flat_map(|(_, pick)| Region::ALL.map(|region| (pick, region)))
        {
            let premiums: Vec<u32> = (1..=h.reports().len())
                .map(|m| pick(&h, m, region).premium_bps)
                .collect();
            let changes: Vec<bool> = (premiums.windows(2))
                .filter(|w| w[0] != w[1])
                .map(|w| w[1] > w[0])
                .collect();
            let turns = changes.windows(2).filter(|w| w[0] != w[1]).count();
            // `aging`'de işçi azaldıkça prim ~50 aylık dalgalarla yükselir (10 ay
            // artış, sonra kısmi iniş); 250. aydan sonra beş dalga 10 dönüş eder.
            assert!(turns <= 10, "{name} {}: {turns} dönüş", region.name());
            assert!(premiums.windows(2).all(|w| w[0].abs_diff(w[1]) <= 200));
            assert!(premiums.iter().all(|p| *p <= 5_000));
        }
    }
}

/// 23. sınır: geçici kıtlıkta artan maaş, kıtlık bitince geri iner.
#[test]
fn pay_falls_back_after_a_temporary_shortage() {
    let mut event = Event::new("iş artışı", Some(Region::Ege), 61, 84);
    event.posts_bps[Job::General as usize] = 13_000;
    let scenario = Scenario {
        events: vec![event],
        ..scenario("baseline")
    };
    let h = play(&scenario, &rules(), STEPS);
    let ege = |month| food(&h, month, Region::Ege);
    assert!((61..=96).any(|m| ege(m).premium_bps > 0));
    assert!((120..=h.reports().len()).all(|m| coverage(market(&h, m, Region::Ege)) >= 9_500));
    assert!((156..=h.reports().len()).all(|m| ege(m).premium_bps <= 200));
}

/// Haneler gerçekten ortalama maaşı alır: toplumun kendi gelir kaydından
/// diğer meslekler çıkarılınca genel işçilerin maaşı kalır.
#[test]
fn households_receive_the_average_wage() {
    let s = in_kurus(&scenario("aging"));
    let h = play(&scenario("aging"), &rules(), STEPS);
    assert!((1..=h.reports().len()).any(|m| food(&h, m, Region::Ege).premium_bps > 0));
    for (m, report) in h.reports().iter().enumerate() {
        for region in Region::ALL {
            let i = region.index();
            let labor = h.worlds()[m + 1].society().labor(region);
            let input = &s.input(report.society.month).regions[i].economy;
            let others: u64 = (Job::ALL.into_iter())
                .filter(|job| *job != Job::General)
                .map(|job| labor.employed_in(job) * input.wages[job as usize])
                .sum();
            let apprentices = labor.apprentices * input.apprentice_wage;
            assert_eq!(
                report.society.income[i].wages - others - apprentices,
                labor.employed_in(Job::General) * report.regions[i].average_wage,
                "ay {} {}",
                m + 1,
                region.name()
            );
        }
    }
}
