use super::*;

/// Eski başlangıç: 7 firma, ilk tesisler kaymayla dağıtılır.
fn rules() -> FirmRules {
    FirmRules {
        shift: Some(1),
        start_fund: 0,
        keep_bps: 5_000,
        cap_months: 24,
        cap_payout_months: 12,
        input_bps: vec![10_000; 7],
        entry: None,
        purchase: None,
    }
}

fn pay(payout: u64, costs: u64) -> PlantPay {
    PlantPay {
        payout,
        costs,
        taken_over: false,
        request: None,
        returned: 0,
    }
}

/// İki tesisli yedi bölge; tesis `k`'nın payı `payouts[k]`, maaşı 100.
fn region_pays(payouts: [u64; 2]) -> Pays {
    std::array::from_fn(|_| payouts.iter().map(|p| pay(*p, 100)).collect())
}

fn funds(funds: [u64; 7]) -> Vec<Firm> {
    funds.iter().map(|fund| Firm { fund: *fund }).collect()
}

#[test]
fn each_firm_owns_one_plant_in_two_regions() {
    let owners = first_owners(Some(&rules()), 2);
    assert_eq!(owners[0], vec![Some(0), Some(6)]);
    assert_eq!(owners[3], vec![Some(3), Some(2)]);
    let three = FirmRules {
        shift: Some(3),
        ..rules()
    };
    assert_eq!(first_owners(Some(&three), 2)[1], vec![Some(1), Some(5)]);
    for firm in 0..7 {
        let regions: Vec<usize> = (0..7)
            .filter(|r| owners[*r].contains(&Some(firm)))
            .collect();
        assert_eq!(regions.len(), 2, "firma {firm}");
    }
    assert!(first_owners(None, 2).iter().all(|r| *r == vec![None, None]));
}

#[test]
fn half_of_the_payout_stays_in_the_fund() {
    let owners = first_owners(Some(&rules()), 2);
    let (next, reports, _) = settle(
        &funds([0; 7]),
        (&owners, &owners),
        &region_pays([101, 40]),
        &rules(),
    )
    .unwrap();
    // Her firma bir bölgede 101, bir bölgede 40 alır: 50 + 20 kalır.
    assert!(next.iter().all(|firm| firm.fund == 70));
    let first = &reports[0];
    assert_eq!(
        (first.payouts, first.kept, first.to_owner, first.excess),
        (141, 70, 71, 0)
    );
    assert_eq!(
        (first.costs, first.plants, first.opening, first.closing),
        (200, 2, 0, 70)
    );
}

#[test]
fn a_fund_above_24_months_of_costs_pays_out_a_twelfth_of_the_excess() {
    let owners = first_owners(Some(&rules()), 2);
    // Sınır 24 × 200 = 4.800.
    let start = funds([4_800, 4_830, 5_000, 4_800, 4_800, 4_800, 4_800]);
    let (next, reports, _) =
        settle(&start, (&owners, &owners), &region_pays([0, 0]), &rules()).unwrap();
    assert_eq!(next[0].fund, 4_800);
    assert_eq!((reports[1].excess, next[1].fund), (2, 4_828));
    assert_eq!((reports[2].excess, next[2].fund), (16, 4_984));
    assert_eq!(reports[2].to_owner, 16);
}

#[test]
fn a_taken_over_plant_leaves_its_firm_and_pays_outside() {
    let owners = first_owners(Some(&rules()), 2);
    let mut pays = region_pays([100, 100]);
    pays[0][0].taken_over = true;
    let owners = after_takeovers(&owners, &pays).unwrap();
    assert_eq!(owners[0], vec![None, Some(6)]);
    assert_eq!(
        after_takeovers(&owners, &region_pays([1, 1])).unwrap(),
        owners
    );
    let (next, reports, _) = settle(&funds([0; 7]), (&owners, &owners), &pays, &rules()).unwrap();
    assert_eq!(
        (next[0].fund, reports[0].plants, reports[0].costs),
        (50, 1, 100)
    );
    assert_eq!(next[6].fund, 100);
}

#[test]
fn renumbering_firms_renumbers_their_results() {
    let owners = first_owners(Some(&rules()), 2);
    let pays: Pays = std::array::from_fn(|r| vec![pay(10 * r as u64, 7), pay(3, 9 * r as u64)]);
    let start = funds([1, 2, 3, 4, 5, 6, 7]);
    let (next, reports, _) = settle(&start, (&owners, &owners), &pays, &rules()).unwrap();
    // Firma f'nin yeni adı 6 − f olsun.
    let renamed: Owners = owners
        .each_ref()
        .map(|r| r.iter().map(|o| o.map(|f| 6 - f)).collect());
    let reversed: Vec<Firm> = start.iter().rev().cloned().collect();
    let (other, other_reports, _) =
        settle(&reversed, (&renamed, &renamed), &pays, &rules()).unwrap();
    for f in 0..7 {
        assert_eq!(next[f], other[6 - f]);
        assert_eq!(reports[f], other_reports[6 - f]);
    }
}

#[test]
fn the_check_rebuilds_the_books_from_plants() {
    let owners = first_owners(Some(&rules()), 2);
    let pays = region_pays([101, 40]);
    let start = funds([9_000, 9, 9, 9, 9, 9, 9]);
    let (_, reports, _) = settle(&start, (&owners, &owners), &pays, &rules()).unwrap();
    let ok = |owners: &Owners, reports: &[FirmReport], pays: &Pays| {
        let none: Grants = pays.each_ref().map(|r| vec![None; r.len()]);
        let sides = (&first_owners(Some(&rules()), 2), owners);
        check(&start, sides, (pays, &none), reports, Some(&rules()), 1).is_ok()
    };
    assert!(ok(&owners, &reports, &pays));
    assert!(reports[0].excess > 0);
    let changes: [fn(&mut FirmReport); 10] = [
        |r| r.kept += 1,
        |r| r.closing += 1,
        |r| r.payouts += 1,
        |r| r.to_owner += 1,
        |r| r.opening += 1,
        |r| r.costs += 1,
        |r| r.plants += 1,
        // Hesap tutsa da kurala uymayan sayılar.
        |r| (r.excess, r.closing) = (r.excess + 1, r.closing - 1),
        |r| (r.kept, r.closing, r.to_owner) = (r.kept + 1, r.closing + 1, r.to_owner - 1),
        |r| (r.excess, r.closing, r.to_owner) = (r.excess + 1, r.closing - 1, r.to_owner + 1),
    ];
    for (n, change) in changes.iter().enumerate() {
        for firm in [0, 2] {
            let mut broken = reports.clone();
            change(&mut broken[firm]);
            assert!(!ok(&owners, &broken, &pays), "değişiklik {n}, firma {firm}");
        }
    }
    let mut short = reports.clone();
    short.pop();
    assert!(!ok(&owners, &short, &pays));
    // Devralınmayan tesisin sahibi değişemez; devralınanın sahibi kalamaz.
    let mut moved = owners.clone();
    moved[0][0] = Some(1);
    assert!(!ok(&moved, &reports, &pays));
    let mut taken = pays.clone();
    taken[0][0].taken_over = true;
    assert!(!ok(&owners, &reports, &taken));
    // Sahip listesi tesislerden kısa olamaz.
    let mut fewer = owners.clone();
    fewer[3].pop();
    assert!(!ok(&fewer, &reports, &pays));
    assert!(after_takeovers(&fewer, &pays).is_err());
    assert!(settle(&start, (&fewer, &fewer), &pays, &rules()).is_err());
}

fn asking(pays: &Pays, asks: &[(usize, usize, u64)]) -> Pays {
    let mut pays = pays.clone();
    for (region, plant, money) in asks {
        pays[*region][*plant].request = Some(Grant {
            places: 5,
            money: *money,
        });
    }
    pays
}

/// D1: kasa yetiyorsa firmanın bütün istekleri onaylanır, yetmiyorsa hepsi bekler.
#[test]
fn a_firm_pays_for_all_its_projects_or_none() {
    let owners = first_owners(Some(&rules()), 2);
    // Firma 0: bölge 0'daki ilk tesis ve bölge 1'deki ikinci tesis.
    let pays = asking(
        &region_pays([0, 0]),
        &[(0, 0, 600), (1, 1, 400), (1, 0, 1_001)],
    );
    let start = funds([1_000, 1_000, 9, 9, 9, 9, 9]);
    let (next, reports, grants) = settle(&start, (&owners, &owners), &pays, &rules()).unwrap();
    assert_eq!(
        (reports[0].invested, reports[0].projects, next[0].fund),
        (1_000, 2, 0)
    );
    assert_eq!(grants[0][0].map(|g| g.money), Some(600));
    assert_eq!(grants[1][1].map(|g| g.money), Some(400));
    // Firma 1 1.001 istiyor, kasası 1.000: bekler, para yerinde kalır.
    assert_eq!(
        (reports[1].invested, reports[1].projects, next[1].fund),
        (0, 0, 1_000)
    );
    assert_eq!(grants[1][0], None);
    assert!(grants.iter().flatten().filter(|g| g.is_some()).count() == 2);
    let given: Grants = grants.clone();
    let sides = (&owners, &owners);
    assert!(check(&start, sides, (&pays, &given), &reports, Some(&rules()), 1).is_ok());
    // Onaylanmayan pay verilemez, onaylanan eksik bırakılamaz.
    let mut extra = given.clone();
    extra[1][0] = pays[1][0].request;
    assert!(check(&start, sides, (&pays, &extra), &reports, Some(&rules()), 1).is_err());
    let mut missing = given.clone();
    missing[1][1] = None;
    assert!(
        check(
            &start,
            sides,
            (&pays, &missing),
            &reports,
            Some(&rules()),
            1
        )
        .is_err()
    );
    let mut cheap = reports.clone();
    (cheap[0].invested, cheap[0].closing) = (900, 100);
    assert!(check(&start, sides, (&pays, &given), &cheap, Some(&rules()), 1).is_err());
}

/// Yatırımdan sonra kalan kasa sınırı aşarsa fazlası yine dağıtılır.
#[test]
fn the_cap_counts_the_fund_after_investing() {
    let owners = first_owners(Some(&rules()), 2);
    // Gider 2 × 100; sınır 24 × 200 = 4.800.
    let pays = asking(&region_pays([0, 0]), &[(0, 0, 1_200)]);
    let start = funds([6_000, 0, 0, 0, 0, 0, 0]);
    let (next, reports, _) = settle(&start, (&owners, &owners), &pays, &rules()).unwrap();
    assert_eq!(
        (reports[0].invested, reports[0].excess, next[0].fund),
        (1_200, 0, 4_800)
    );
    let without = settle(&start, (&owners, &owners), &region_pays([0, 0]), &rules()).unwrap();
    assert_eq!(without.1[0].excess, 100);
}

/// Kullanılmayan pay, tesis el değiştirse de geçen ayın sahibi olan firmaya döner.
#[test]
fn an_unused_grant_returns_to_last_months_firm() {
    let before = first_owners(Some(&rules()), 2);
    let mut pays = region_pays([0, 0]);
    pays[0][1].taken_over = true;
    pays[0][1].returned = 700;
    let owners = after_takeovers(&before, &pays).unwrap();
    assert_eq!(owners[0][1], None);
    let start = funds([0; 7]);
    let (next, reports, _) = settle(&start, (&before, &owners), &pays, &rules()).unwrap();
    // Bölge 0'ın ikinci tesisi kayma 1 ile firma 6'nındı.
    assert_eq!((reports[6].returned, next[6].fund), (700, 700));
    assert_eq!(reports.iter().map(|r| r.returned).sum::<u64>(), 700);
    let none: Grants = pays.each_ref().map(|r| vec![None; r.len()]);
    let ok = |reports: &[FirmReport], pays: &Pays| {
        check(
            &start,
            (&before, &owners),
            (pays, &none),
            reports,
            Some(&rules()),
            1,
        )
        .is_ok()
    };
    assert!(ok(&reports, &pays));
    let mut lost = reports.clone();
    (lost[6].returned, lost[6].closing) = (0, 0);
    assert!(!ok(&lost, &pays));
    // Firmasız tesisten pay dönemez.
    let mut stray = pays.clone();
    stray[0][1].returned = 0;
    stray[3][0].returned = 1;
    let independent: Owners = before.each_ref().map(|r| vec![None; r.len()]);
    assert!(settle(&start, (&independent, &independent), &stray, &rules()).is_err());
}
