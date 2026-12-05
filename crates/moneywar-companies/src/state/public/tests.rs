use super::*;
use crate::holdings::Holdings;

fn rules() -> PublicPlants {
    PublicPlants {
        max: 3,
        every_months: 60,
        scarce_months: 12,
        sell_after_profit_months: 24,
        sell_every_months: 12,
    }
}

/// Her bölgede iki tesis: ilki 10 seviyeli, `public` kadarı kamunun.
fn owners(public: [[u32; 2]; N]) -> Owners {
    std::array::from_fn(|r| {
        (public[r].iter())
            .map(|k| {
                let held = Holdings::independent(10).unwrap();
                held.nationalized(*k).unwrap()
            })
            .collect()
    })
}

fn book(profitable: [[u32; 2]; N], last_sale: Option<u32>) -> Book {
    Book {
        profitable: profitable.map(|p| p.to_vec()),
        last_sale,
        ..Book::default()
    }
}

/// Satılık olan tek tesis: kamu seviyesi olan ve en uzun süre üst üste kâr
/// eden; süre dolmadan ya da son satıştan `sell_every_months` geçmeden yok.
#[test]
fn the_longest_profitable_public_plant_is_for_sale_once_a_year() {
    let mut public = [[0; 2]; N];
    public[2] = [3, 0];
    public[5] = [0, 1];
    let held = owners(public);
    let mut months = [[0; 2]; N];
    months[2] = [30, 50];
    months[5] = [0, 24];
    let pick = |book: &Book, month| selling(rules(), book, &held, (7, month));
    // Bölge 2'nin ikinci tesisi daha uzun kâr ediyor ama kamu seviyesi yok.
    assert_eq!(pick(&book(months, None), 40), vec![(2, 0)]);
    assert_eq!(pick(&book(months, Some(30)), 40), Vec::new());
    assert_eq!(pick(&book(months, Some(28)), 40), vec![(2, 0)]);
    months[2][0] = 23;
    assert_eq!(pick(&book(months, None), 40), vec![(5, 1)]);
    months[5][1] = 23;
    assert!(pick(&book(months, None), 40).is_empty());
}

/// Eşit süreli adaylar arasında kura bölge ve sırayla belirlenir; aynı tohum
/// ve ay aynı sonucu verir.
#[test]
fn ties_are_broken_by_a_seeded_lot() {
    let mut public = [[0; 2]; N];
    public[1] = [1, 0];
    public[4] = [1, 0];
    let held = owners(public);
    let mut months = [[0; 2]; N];
    months[1][0] = 24;
    months[4][0] = 24;
    let picks: Vec<_> = (0..40)
        .map(|month| selling(rules(), &book(months, None), &held, (7, month)))
        .collect();
    assert!(picks.iter().all(|p| p.len() == 1));
    assert!(picks.iter().any(|p| p[0] == (1, 0)) && picks.iter().any(|p| p[0] == (4, 0)));
    let again = selling(rules(), &book(months, None), &held, (7, 3));
    assert_eq!(again, picks[3]);
}

/// Yatırım ancak havuz bedeli ve kasada kalacak parayı karşılarsa yapılır.
#[test]
fn a_build_keeps_the_reserve() {
    let build = PublicBuild {
        region: 0,
        plant: 0,
        kind: crate::Kind::FOOD,
        places: 2,
        cost: 100,
        unemployed: 10,
        unmet: 5,
    };
    assert_eq!(afford(Some(build), 1_100, 1_000), Some(build));
    assert_eq!(afford(Some(build), 1_099, 1_000), None);
    assert_eq!(afford(None, 10_000, 0), None);
}
