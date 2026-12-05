use super::*;

fn firm_parts(holdings: &Holdings) -> Vec<(usize, u32)> {
    holdings.holders().collect()
}

#[test]
fn all_independent_has_no_firm_holder() {
    let all = Holdings::independent(5).unwrap();
    assert_eq!((all.total(), all.independent_levels()), (5, 5));
    assert_eq!(all.levels_of(0), 0);
    assert!(firm_parts(&all).is_empty());
    assert!(all.is_independent());
    assert!(!all.holds(0));
    assert!(Holdings::independent(0).is_err());
}

#[test]
fn all_of_one_firm_has_no_independent_level() {
    let all = Holdings::independent(4)
        .and_then(|h| h.transfer(3, 4))
        .unwrap();
    assert_eq!((all.total(), all.independent_levels()), (4, 0));
    assert_eq!((all.levels_of(3), all.levels_of(2)), (4, 0));
    assert_eq!(firm_parts(&all), vec![(3, 4)]);
    assert!(all.holds(3) && !all.holds(2));
    assert!(!all.is_independent());
}

/// Seviye boyu: başlangıç kapasitesinin %2,5'i, en yakına (yarım yukarı), en az 1.
#[test]
fn a_level_is_the_nearest_share_of_the_start_capacity() {
    let places = |capacity| level_places(capacity, 250).unwrap();
    // Ölçülen en küçük, orta ve en büyük bölge (1. adımın ölçümü).
    assert_eq!((places(257), places(444), places(742)), (6, 11, 19));
    // 60 × 2,5 % = 1,5 → 2; 59 → 1,475 → 1; çok küçük tesiste en az 1.
    assert_eq!((places(60), places(59), places(1)), (2, 1, 1));
    assert_eq!(level_places(444, 10_000).unwrap(), 444);
}

/// Başlangıç kapasitesi en yakın tam seviyeye yuvarlanır (yarım yukarı), en az 1.
#[test]
fn start_capacity_rounds_to_the_nearest_whole_level() {
    let levels = |capacity, places| whole_levels(capacity, places).unwrap();
    assert_eq!(
        (levels(444, 11), levels(257, 6), levels(742, 19)),
        (40, 43, 39)
    );
    // 9 = 1,5 seviye → 2; 8 = 1,33 → 1; seviyeden küçük kapasite → 1.
    assert_eq!((levels(9, 6), levels(8, 6), levels(2, 6)), (2, 1, 1));
    assert!(whole_levels(10, 0).is_err());
    assert_eq!(levelled(444, 250).unwrap(), (11, 440));
    assert_eq!(levelled(257, 250).unwrap(), (6, 258));
    assert_eq!(levelled(742, 250).unwrap(), (19, 741));
    for capacity in 1..2_000 {
        let (places, start) = levelled(capacity, 250).unwrap();
        assert_eq!(start % places, 0, "{capacity}");
        assert!(
            start.abs_diff(capacity) <= places / 2 || start == places,
            "{capacity}"
        );
    }
}

/// Adım: `max(1, ⌊L × 500 / 10.000⌋)` seviye.
#[test]
fn the_growth_step_is_a_whole_number_of_levels() {
    let step = |levels| level_step(levels, 500).unwrap();
    assert_eq!(
        (step(40), step(39), step(20), step(19), step(1)),
        (2, 1, 1, 1, 1)
    );
    assert_eq!((step(60), step(100)), (3, 5));
}

#[test]
fn transfer_moves_independent_levels_to_the_firm() {
    let start = Holdings::independent(5).unwrap();
    let one = start.transfer(1, 2).unwrap();
    assert_eq!(start, Holdings::independent(5).unwrap(), "girdi değişmez");
    assert_eq!((one.total(), one.independent_levels()), (5, 3));
    assert_eq!(firm_parts(&one), vec![(1, 2)]);
    let two = one.transfer(4, 3).unwrap().transfer(1, 0);
    assert!(two.is_err(), "sıfır seviye aktarılmaz");
    let two = one.transfer(4, 3).unwrap();
    assert_eq!(firm_parts(&two), vec![(1, 2), (4, 3)]);
    assert_eq!(two.independent_levels(), 0);
    let more = one.transfer(1, 3).unwrap();
    assert_eq!(firm_parts(&more), vec![(1, 5)]);
    assert!(more.is_valid());
}

#[test]
fn transfer_fails_beyond_the_independent_levels() {
    let start = Holdings::independent(2).unwrap();
    assert!(start.transfer(0, 3).is_err());
    let taken = start.transfer(0, 2).unwrap();
    assert!(taken.transfer(1, 1).is_err(), "bağımsız seviye kalmadı");
}

/// Kapanan tesisin defteri seviyesizdir (eski kural: seviyesiz defter yoktu,
/// dış parayla kurtarmada firmaların seviyeleri bağımsız sahibe dönerdi; yeni
/// kural: kurtarma yok, kadrosuz tesis son seviyesine kadar küçülür ve kapanır).
/// Kapalı defter geçerlidir, kimsenin seviyesi yoktur, bedel kendi bedelidir ve
/// bölünecek bir şey kalmaz.
#[test]
fn a_closed_ledger_has_no_levels_and_no_holder() {
    let closed = Holdings::closed();
    assert_eq!((closed.total(), closed.independent_levels()), (0, 0));
    assert!(closed.is_valid() && closed.is_independent() && !closed.holds(0));
    assert_eq!(closed.blended_bps(9_000, &[9_100]).unwrap(), 9_000);
    assert_eq!(closed.share_of(0, 1_000).unwrap(), 0);
    let split = closed.split(0).unwrap();
    assert!(split.firms.is_empty());
    assert_eq!((split.independent, split.unpaid), (0, 0));
    assert!(closed.transfer(0, 1).is_err(), "satılık seviye yok");
    assert_eq!(closed.grown(Some(2), 0).unwrap(), closed);
    let (still, removed) = closed.shrunk(3).unwrap();
    assert_eq!((still, removed), (Holdings::closed(), 0));
}

#[test]
fn every_value_keeps_its_parts_equal_to_the_total() {
    let values = [
        Holdings::independent(4).unwrap(),
        Holdings::independent(4)
            .and_then(|h| h.transfer(1, 4))
            .unwrap(),
        Holdings::independent(4).unwrap().transfer(1, 1).unwrap(),
        Holdings::independent(4)
            .unwrap()
            .transfer(1, 1)
            .unwrap()
            .transfer(0, 3)
            .unwrap(),
        Holdings::closed(),
    ];
    for value in &values {
        let firms: u32 = value.holders().map(|(_, levels)| levels).sum();
        assert_eq!(firms + value.independent_levels(), value.total());
        assert!(value.is_valid());
        assert!(value.holders().all(|(_, levels)| levels > 0));
    }
    let broken = Holdings {
        total: 5,
        independent: 1,
        firms: [(0, 3)].into_iter().collect(),
        public: 0,
    };
    assert!(!broken.is_valid(), "1 + 3 ≠ 5");
    let empty_part = Holdings {
        total: 3,
        independent: 3,
        firms: [(0, 0)].into_iter().collect(),
        public: 0,
    };
    assert!(!empty_part.is_valid(), "sıfır seviyeli firma kaydı");
    let nothing = Holdings {
        total: 0,
        independent: 1,
        firms: BTreeMap::new(),
        public: 0,
    };
    assert!(!nothing.is_valid(), "seviyesiz tesiste bağımsız seviye");
}

/// 40 seviye: 25 bağımsız, 10 firma A (1), 5 firma B (3).
fn mixed() -> Holdings {
    Holdings::independent(40)
        .unwrap()
        .transfer(1, 10)
        .unwrap()
        .transfer(3, 5)
        .unwrap()
}

/// Firma tabanını alır; kalan bağımsız sahiplere gider, tutar tam dağılır.
#[test]
fn a_split_gives_each_firm_its_floor_and_the_rest_to_independents() {
    let ledger = mixed();
    let split = ledger.split(1_003).unwrap();
    // 1.003 × 10 / 40 = 250,75 → 250; × 5 / 40 = 125,375 → 125; kalan 628.
    assert_eq!(split.firms, vec![(1, 250), (3, 125)]);
    assert_eq!((split.independent, split.unpaid), (628, 0));
    assert_eq!(ledger.share_of(1, 1_003).unwrap(), 250);
    assert_eq!(ledger.share_of(2, 1_003).unwrap(), 0, "seviyesiz firma");
    for amount in [0, 1, 39, 40, 41, 999_999, u64::MAX / 2] {
        let s = ledger.split(amount).unwrap();
        let firms: u128 = s.firms.iter().map(|(_, p)| u128::from(*p)).sum();
        assert_eq!(
            firms + u128::from(s.independent),
            u128::from(amount),
            "{amount}"
        );
        assert_eq!(s.unpaid, 0);
    }
}

/// Bütün seviyeler firmalardaysa kalan tesiste kalır; tek firma tamamını alır.
#[test]
fn without_independents_the_rest_stays_in_the_facility() {
    let firms = Holdings::independent(30)
        .and_then(|h| h.transfer(1, 30))
        .unwrap();
    let two = Holdings::independent(40)
        .unwrap()
        .transfer(1, 25)
        .unwrap()
        .transfer(3, 15)
        .unwrap();
    let split = two.split(1_001).unwrap();
    // 1.001 × 25 / 40 = 625,6 → 625; × 15 / 40 = 375,4 → 375; 1 kuruş kalır.
    assert_eq!(split.firms, vec![(1, 625), (3, 375)]);
    assert_eq!((split.independent, split.unpaid), (0, 1));
    let sole = firms.split(1_001).unwrap();
    assert_eq!(sole.firms, vec![(1, 1_001)]);
    assert_eq!((sole.independent, sole.unpaid), (0, 0));
    let free = Holdings::independent(40).unwrap().split(1_001).unwrap();
    assert!(free.firms.is_empty());
    assert_eq!((free.independent, free.unpaid), (1_001, 0));
}

/// Kendi kasasıyla kurulan seviyeler bağımsızdır; firmanın ödediği seviyeler onundur.
#[test]
fn new_levels_belong_to_their_payer() {
    let own = mixed().grown(None, 2).unwrap();
    assert_eq!((own.total(), own.independent_levels()), (42, 27));
    assert_eq!(firm_parts(&own), vec![(1, 10), (3, 5)]);
    let paid = mixed().grown(Some(3), 2).unwrap();
    assert_eq!((paid.total(), paid.independent_levels()), (42, 25));
    assert_eq!(firm_parts(&paid), vec![(1, 10), (3, 7)]);
    let newcomer = mixed().grown(Some(4), 1).unwrap();
    assert_eq!(firm_parts(&newcomer), vec![(1, 10), (3, 5), (4, 1)]);
    assert_eq!(mixed().grown(Some(4), 0).unwrap(), mixed());
}

/// Önce bağımsız seviyeler gider, sonra en çok seviyesi olan firma.
#[test]
fn removal_takes_independents_first_then_the_largest_firm() {
    let (left, removed) = mixed().shrunk(2).unwrap();
    assert_eq!((removed, left.independent_levels()), (2, 23));
    assert_eq!(firm_parts(&left), vec![(1, 10), (3, 5)]);
    let few = Holdings::independent(10)
        .unwrap()
        .transfer(1, 6)
        .unwrap()
        .transfer(3, 3)
        .unwrap();
    let (left, removed) = few.shrunk(3).unwrap();
    // 1 bağımsız, sonra firma 1 (6 → 4): seviye seviye.
    assert_eq!((removed, left.independent_levels()), (3, 0));
    assert_eq!(firm_parts(&left), vec![(1, 4), (3, 3)]);
    let (left, removed) = few.shrunk(5).unwrap();
    // 1 bağımsız; firma 1 6→3 (3 seviye); 3 ile 3 eşit, kalan 1 < 2 eşit firma.
    assert_eq!((removed, firm_parts(&left)), (4, vec![(1, 3), (3, 3)]));
    assert_eq!(left.total(), 6);
}

/// En çok seviyede eşit firmaların her biri birer seviye kaybeder; kaldırılacak
/// seviye eşit firma sayısından azsa hiçbir firma seviyesi kaldırılmaz.
#[test]
fn tied_largest_firms_each_lose_a_level_or_none_does() {
    let tied = Holdings::independent(3)
        .and_then(|h| h.transfer(0, 3))
        .unwrap()
        .grown(Some(5), 3)
        .unwrap()
        .grown(Some(2), 1)
        .unwrap();
    let (left, removed) = tied.shrunk(1).unwrap();
    assert_eq!(
        (removed, left),
        (0, tied.clone()),
        "bir seviye, iki eşit firma"
    );
    let (left, removed) = tied.shrunk(2).unwrap();
    assert_eq!(
        (removed, firm_parts(&left)),
        (2, vec![(0, 2), (2, 1), (5, 2)])
    );
    let (left, removed) = tied.shrunk(3).unwrap();
    assert_eq!(
        (removed, firm_parts(&left)),
        (2, vec![(0, 2), (2, 1), (5, 2)])
    );
    // 3, 3, 1 → 2, 2, 1 → 1, 1, 1.
    let (left, removed) = tied.shrunk(4).unwrap();
    assert_eq!(
        (removed, firm_parts(&left)),
        (4, vec![(0, 1), (2, 1), (5, 1)])
    );
    // Eski kural: son seviye kaldırılamazdı (hata). Yeni kural: kadrosuz tesis son
    // seviyesini de kaybeder ve kapanır; eşitlik kuralı aynıdır.
    let (left, removed) = tied.shrunk(7).unwrap();
    assert_eq!((removed, left), (7, Holdings::closed()));
    let (left, removed) = Holdings::independent(3).unwrap().shrunk(5).unwrap();
    assert_eq!((removed, left), (3, Holdings::closed()));
    let one_each = Holdings::independent(2)
        .and_then(|h| h.transfer(0, 1))
        .and_then(|h| h.transfer(1, 1))
        .unwrap();
    let (left, removed) = one_each.shrunk(1).unwrap();
    assert_eq!(
        (removed, left),
        (0, one_each),
        "son iki seviye eşit iki firmada"
    );
    let (_, removed) = Holdings::independent(3).unwrap().shrunk(0).unwrap();
    assert_eq!(removed, 0);
}

/// Karışık bedel seviye ağırlıklıdır ve yukarı yuvarlanır; bütün seviyeler
/// bağımsızken tesisin kendi bedelidir.
#[test]
fn the_blended_input_is_the_level_weighted_efficiency_rounded_up() {
    let efficiency = [9_100, 9_325, 9_550, 9_775, 10_000];
    let blended = |held: &Holdings, base| held.blended_bps(base, &efficiency).unwrap();
    assert_eq!(blended(&Holdings::independent(40).unwrap(), 10_000), 10_000);
    assert_eq!(
        blended(
            &Holdings::independent(40)
                .and_then(|h| h.transfer(0, 40))
                .unwrap(),
            10_000
        ),
        9_100
    );
    // 25 × 10.000 + 10 × 9.325 + 5 × 9.775 = 392.125 → 9.803,125 → 9.804.
    assert_eq!(blended(&mixed(), 10_000), 9_804);
    // Kendi bedeli 11.000: ⌈11.000 × 392.125 / 400.000⌉ = ⌈10.783,4⌉.
    assert_eq!(blended(&mixed(), 11_000), 10_784);
    assert!(
        Holdings::independent(2)
            .and_then(|h| h.transfer(9, 2))
            .unwrap()
            .blended_bps(10_000, &efficiency)
            .is_err()
    );
}

/// Kamu seviyeleri: toplam = bağımsız + kamu + Σ firma; kâr payında kamu tabanı
/// hazineye, kalan bağımsızlara (bağımsız yoksa tesiste kalır); verimde
/// bağımsız gibi; satışta firmaya geçer.
#[test]
fn public_levels_share_the_payout_and_can_be_sold() {
    let held = Holdings::independent(10)
        .and_then(|h| h.transfer(0, 3))
        .and_then(|h| h.grown_public(2))
        .unwrap();
    assert_eq!(
        (held.total(), held.public_levels(), held.base_levels()),
        (12, 2, 9)
    );
    assert!(held.is_valid() && !held.is_independent());
    let split = held.split(1_000).unwrap();
    // 1.000 × 2 / 12 = 166,6 → 166; firma 3/12 → 250; kalan 584 bağımsızlara.
    assert_eq!(
        (split.public, split.firms.clone(), split.independent),
        (166, vec![(0, 250)], 584)
    );
    let only = Holdings::independent(4)
        .and_then(|h| h.transfer(1, 4))
        .and_then(|h| h.grown_public(1))
        .unwrap();
    let left = only.split(1_001).unwrap();
    assert_eq!((left.public, left.firms[0].1, left.unpaid), (200, 800, 1));
    // ⌈1.000 × (9 × 10.000 + 3 × 5.000) / (12 × 10.000)⌉ = 875: kamu verimsizdir.
    assert_eq!(held.blended_bps(1_000, &[5_000, 5_000]).unwrap(), 875);
    let sold = held.sold_public(1, 2).unwrap();
    assert_eq!(
        (sold.public_levels(), sold.levels_of(1), sold.total()),
        (0, 2, 12)
    );
    assert!(held.sold_public(1, 3).is_err() && held.sold_public(1, 0).is_err());
    assert_eq!(held.nationalized(7).map(|h| h.public_levels()), Some(9));
    assert!(held.nationalized(8).is_none());
}

/// Kaldırmada önce bağımsızlar gider; sonra devlet de "en çok seviyesi olan
/// sahip" kuralına bir sahip olarak girer.
#[test]
fn the_state_joins_the_removal_order_after_independents() {
    let held = Holdings::independent(1)
        .and_then(|h| h.grown(Some(0), 3))
        .and_then(|h| h.grown_public(3))
        .unwrap();
    // 1 bağımsız + firma 3 + kamu 3: 3 kaldırma → bağımsız 1, sonra eşit iki sahip birer.
    let (after, removed) = held.shrunk(3).unwrap();
    assert_eq!(removed, 3);
    assert_eq!(
        (
            after.independent_levels(),
            after.levels_of(0),
            after.public_levels()
        ),
        (0, 2, 2)
    );
    // Eşit iki sahip, kalan 1 kaldırma: hiçbiri.
    let (same, none) = after.shrunk(1).unwrap();
    assert_eq!((none, same), (0, after.clone()));
    let public_most = Holdings::closed()
        .grown_public(4)
        .and_then(|h| h.grown(Some(2), 1))
        .unwrap();
    let (fewer, one) = public_most.shrunk(1).unwrap();
    assert_eq!((one, fewer.public_levels(), fewer.levels_of(2)), (1, 3, 1));
}
