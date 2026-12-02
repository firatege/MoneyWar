use super::*;
use crate::{Company, Materials, Plant, entry::empty_company};

fn gone(region: usize, capacity: u64, firm: Option<usize>) -> Closed {
    Closed {
        region,
        plant: 0,
        firm,
        state: Plant {
            company: Company {
                capacity,
                ..empty_company()
            },
            materials: Materials { stock: 0, cost: 0 },
            points: 0,
            input_bps: 10_000,
            base_input_bps: 10_000,
            was_short: false,
        },
        to_outside: 0,
    }
}

const fn pool(region: usize, capacity: u64, months_left: u32) -> Vacancy {
    Vacancy {
        region,
        capacity,
        seller: Some(1),
        months_left,
    }
}

fn bought(region: usize, reused: u64) -> Entry {
    Entry {
        firm: 0,
        region,
        months_left: 1,
        paid: 0,
        place: 0,
        goods: 0,
        reused,
        to_seller: 0,
        seller: Some(1),
        full_paid: 0,
        payback: 1,
        plant: gone(region, reused, None).state,
    }
}

#[test]
fn a_closed_plant_puts_its_places_on_sale_for_the_set_months() {
    // Arrange
    let closed = [gone(2, 40, Some(3))];
    // Act
    let mut pools = after_closures(&[], &closed, 3);
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.push(in_region(&pools, 2));
        pools = after_closures(&pools, &[], 3);
    }
    // Assert: kapanış ayı dahil üç ay satılık, sonra yok olur.
    let open = Some(Vacancy {
        region: 2,
        capacity: 40,
        seller: Some(3),
        months_left: 3,
    });
    assert_eq!(seen[0], open);
    assert_eq!(seen[1].map(|p| p.months_left), Some(2));
    assert_eq!(seen[2].map(|p| p.months_left), Some(1));
    assert_eq!(seen[3], None);
}

#[test]
fn zero_sale_months_means_nothing_is_for_sale() {
    let pools = after_closures(&[pool(2, 40, 5)], &[gone(2, 40, Some(3))], 0);
    assert!(pools.is_empty());
}

#[test]
fn the_newest_closure_replaces_the_pool_and_two_at_once_clear_it() {
    // Arrange
    let old = [pool(2, 40, 5), pool(4, 10, 5)];
    // Act
    let newer = after_closures(&old, &[gone(2, 7, None)], 9);
    let both = after_closures(&old, &[gone(2, 7, None), gone(2, 8, Some(0))], 9);
    // Assert
    assert_eq!(
        in_region(&newer, 2).map(|p| (p.capacity, p.seller)),
        Some((7, None))
    );
    assert_eq!(in_region(&newer, 4).map(|p| p.months_left), Some(4));
    assert_eq!(in_region(&both, 2), None);
    assert_eq!(in_region(&both, 4).map(|p| p.capacity), Some(10));
}

#[test]
fn bought_places_leave_the_pool() {
    // Arrange
    let pools = [pool(2, 40, 5), pool(4, 10, 5)];
    // Act
    let some = after_entries(&pools, &[bought(2, 15), bought(5, 0)]).unwrap();
    let all = after_entries(&pools, &[bought(4, 10)]).unwrap();
    // Assert
    assert_eq!(in_region(&some, 2).map(|p| p.capacity), Some(25));
    assert_eq!(in_region(&some, 4).map(|p| p.capacity), Some(10));
    assert_eq!(in_region(&all, 4), None);
}

#[test]
fn buying_more_than_the_pool_is_an_error() {
    let pools = [pool(2, 40, 5)];
    assert!(after_entries(&pools, &[bought(2, 41)]).is_err());
    assert!(after_entries(&pools, &[bought(3, 1)]).is_err());
}
