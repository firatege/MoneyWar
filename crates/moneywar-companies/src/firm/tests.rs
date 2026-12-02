use super::*;

const RULES: FirmRules = FirmRules {
    shift: 1,
    keep_bps: 5_000,
    cap_months: 24,
    cap_payout_months: 12,
};

fn pay(payout: u64, costs: u64) -> PlantPay {
    PlantPay {
        payout,
        costs,
        taken_over: false,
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
    let owners = first_owners(Some(&RULES), 2);
    assert_eq!(owners[0], vec![Some(0), Some(6)]);
    assert_eq!(owners[3], vec![Some(3), Some(2)]);
    let three = FirmRules { shift: 3, ..RULES };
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
    let owners = first_owners(Some(&RULES), 2);
    let (next, reports) = settle(&funds([0; 7]), &owners, &region_pays([101, 40]), &RULES).unwrap();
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
    let owners = first_owners(Some(&RULES), 2);
    // Sınır 24 × 200 = 4.800.
    let start = funds([4_800, 4_830, 5_000, 4_800, 4_800, 4_800, 4_800]);
    let (next, reports) = settle(&start, &owners, &region_pays([0, 0]), &RULES).unwrap();
    assert_eq!(next[0].fund, 4_800);
    assert_eq!((reports[1].excess, next[1].fund), (2, 4_828));
    assert_eq!((reports[2].excess, next[2].fund), (16, 4_984));
    assert_eq!(reports[2].to_owner, 16);
}

#[test]
fn a_taken_over_plant_leaves_its_firm_and_pays_outside() {
    let owners = first_owners(Some(&RULES), 2);
    let mut pays = region_pays([100, 100]);
    pays[0][0].taken_over = true;
    let owners = after_takeovers(&owners, &pays).unwrap();
    assert_eq!(owners[0], vec![None, Some(6)]);
    assert_eq!(
        after_takeovers(&owners, &region_pays([1, 1])).unwrap(),
        owners
    );
    let (next, reports) = settle(&funds([0; 7]), &owners, &pays, &RULES).unwrap();
    assert_eq!(
        (next[0].fund, reports[0].plants, reports[0].costs),
        (50, 1, 100)
    );
    assert_eq!(next[6].fund, 100);
}

#[test]
fn renumbering_firms_renumbers_their_results() {
    let owners = first_owners(Some(&RULES), 2);
    let pays: Pays = std::array::from_fn(|r| vec![pay(10 * r as u64, 7), pay(3, 9 * r as u64)]);
    let start = funds([1, 2, 3, 4, 5, 6, 7]);
    let (next, reports) = settle(&start, &owners, &pays, &RULES).unwrap();
    // Firma f'nin yeni adı 6 − f olsun.
    let renamed: Owners = owners
        .each_ref()
        .map(|r| r.iter().map(|o| o.map(|f| 6 - f)).collect());
    let reversed: Vec<Firm> = start.iter().rev().cloned().collect();
    let (other, other_reports) = settle(&reversed, &renamed, &pays, &RULES).unwrap();
    for f in 0..7 {
        assert_eq!(next[f], other[6 - f]);
        assert_eq!(reports[f], other_reports[6 - f]);
    }
}

#[test]
fn the_check_rebuilds_the_books_from_plants() {
    let owners = first_owners(Some(&RULES), 2);
    let pays = region_pays([101, 40]);
    let start = funds([9_000, 9, 9, 9, 9, 9, 9]);
    let (_, reports) = settle(&start, &owners, &pays, &RULES).unwrap();
    let ok = |owners: &Owners, reports: &[FirmReport], pays: &Pays| {
        check(
            &start,
            (&first_owners(Some(&RULES), 2), owners),
            pays,
            reports,
            Some(&RULES),
            1,
        )
        .is_ok()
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
    assert!(settle(&start, &fewer, &pays, &RULES).is_err());
}
