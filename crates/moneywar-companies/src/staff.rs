//! Genel işçileri gıda şirketi, ham madde şirketi ve diğer işler arasında
//! paylaştırır.
//!
//! Toplum kodu işçiyi işverene göre saymaz; bu yüzden paylaşım yaklaşıktır.
//! Önce kalan işçiler eski paylarına göre, sonra yeni girenler boş işlere ve
//! maaşa göre bölünür. Daha çok ödeyen şirkete diğer işlerden de geçilir. İşi
//! kapanan işçi, aynı ay başka bir taraftaki boş işe geçebilir.

use crate::{
    CompanyError,
    math::{BPS, add, mul, split},
};

/// Gıda, ham madde ve diğer işler; bu sırayla.
pub(crate) const SIDES: usize = 3;
const FULL: u64 = BPS as u64;

/// Şirketlerde çalışmayan genel işçiler.
pub(crate) fn other_workers(total: u64, companies: [u64; 2]) -> Result<u64, CompanyError> {
    (total.checked_sub(add(companies[0], companies[1])?)).ok_or(CompanyError::Inconsistent(
        "şirketlerin işçileri toplamdan fazla",
    ))
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Workers {
    /// Geçen ayın işçileri, taraflara göre.
    pub before: [u64; SIDES],
    pub total: u64,
    /// Bu ay işe girenler.
    pub hired: u64,
}

impl Workers {
    /// Çiftler önceki ve bu aydır. Başka bölgeden gelenlerin işe girişi ayrı
    /// kayıtlı değildir; yalnız net artışları yeni işçi sayılır.
    pub(crate) fn new(
        companies: [u64; 2],
        locals: (u64, u64),
        guests: (u64, u64),
        local_hires: u64,
    ) -> Result<Self, CompanyError> {
        let others = other_workers(add(locals.0, guests.0)?, companies)?;
        Ok(Self {
            before: [companies[0], companies[1], others],
            total: add(locals.1, guests.1)?,
            hired: add(local_hires, guests.1.saturating_sub(guests.0))?,
        })
    }
}

/// Bir şirketin bu ayki işleri ve işçi çekme gücü.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Team {
    pub jobs: u64,
    pub premium_bps: u64,
    /// Geçen aydan kalan geçiş kesri.
    pub carry: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Staffing {
    pub staff: u64,
    /// Diğer genel işlerden gelenler; `staff` bunları da içerir.
    pub moved: u64,
    pub carry: u64,
}

/// Önce kalanlar, sonra işten işe geçenler, en son yeni işçiler paylaştırılır.
/// `teams`, gıda ve ham madde şirketidir.
pub(crate) fn assign(
    workers: &Workers,
    teams: &[Team; 2],
    other_posts: u64,
    move_bps: u32,
    month: u32,
) -> Result<[Staffing; 2], CompanyError> {
    let posts = [teams[0].jobs, teams[1].jobs, other_posts];
    let kept = keep(workers, posts, month)?;
    let moves = [
        movers(kept[2], posts[0] - kept[0], &teams[0], move_bps)?,
        movers(kept[2], posts[1] - kept[1], &teams[1], move_bps)?,
    ];
    let mut moved = [moves[0].0, moves[1].0];
    // İkisinin istediği toplam, diğer işlerdeki herkesi aşamaz.
    if add(moved[0], moved[1])? > kept[2] {
        moved = split(kept[2], moved, month)?;
    }
    let seated = [
        kept[0] + moved[0],
        kept[1] + moved[1],
        kept[2] - moved[0] - moved[1],
    ];
    let pay = [teams[0].premium_bps, teams[1].premium_bps, 0].map(|premium| FULL + premium);
    let hired = fill(workers.hired, free(posts, seated), pay, month)?;
    Ok([0, 1].map(|i| Staffing {
        staff: seated[i] + hired[i],
        moved: moved[i],
        carry: moves[i].1,
    }))
}

/// Kalanlar eski paylarına göre bölünür; sığmayanlar diğer taraflardaki boş
/// işlere, maaşa bakılmadan dağılır.
fn keep(workers: &Workers, posts: [u64; SIDES], month: u32) -> Result<[u64; SIDES], CompanyError> {
    let kept = (workers.total.checked_sub(workers.hired))
        .ok_or(CompanyError::Inconsistent("yeni işçiler toplamdan fazla"))?;
    let shares = split(kept, workers.before, month)?;
    let seated: [u64; SIDES] = std::array::from_fn(|i| shares[i].min(posts[i]));
    let rest = kept - seated.iter().sum::<u64>();
    let extra = fill(rest, free(posts, seated), [FULL; SIDES], month)?;
    Ok(std::array::from_fn(|i| seated[i] + extra[i]))
}

fn free(posts: [u64; SIDES], seated: [u64; SIDES]) -> [u64; SIDES] {
    std::array::from_fn(|i| posts[i] - seated[i])
}

/// Geçenler ve sonraki aya kalan kesir. Boş işe sığmayan tam kişiler
/// sonraki aya kalmaz; yalnız kesir kalır.
fn movers(others: u64, free: u64, team: &Team, move_bps: u32) -> Result<(u64, u64), CompanyError> {
    let whole = FULL * FULL;
    let rate = mul(team.premium_bps, move_bps.into())?;
    let parts = add(mul(others, rate)?, team.carry)?;
    Ok(((parts / whole).min(free).min(others), parts % whole))
}

/// İşçileri boş iş × maaş² ağırlığıyla böler. Dolan tarafın fazlası kalanlara
/// aynı kuralla bölünür. Her turda ya herkes yerleşir ya da en az bir taraf
/// dolar; bu yüzden taraf sayısı kadar tur yeter.
fn fill(
    count: u64,
    free: [u64; SIDES],
    pay: [u64; SIDES],
    month: u32,
) -> Result<[u64; SIDES], CompanyError> {
    let mut seats = [0; SIDES];
    let mut rest = count;
    for _ in 0..SIDES {
        let mut weights = [0; SIDES];
        for (i, weight) in weights.iter_mut().enumerate() {
            *weight = mul(free[i] - seats[i], pay[i] * pay[i] / FULL)?;
        }
        let parts = split(rest, weights, month)?;
        seats = std::array::from_fn(|i| (seats[i] + parts[i]).min(free[i]));
        rest = count - seats.iter().sum::<u64>();
    }
    match rest {
        0 => Ok(seats),
        _ => Err(CompanyError::Inconsistent("işçiler işlerden fazla")),
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const fn team(jobs: u64, premium_bps: u64, carry: u64) -> Team {
        Team {
            jobs,
            premium_bps,
            carry,
        }
    }

    /// 1.000 kişi × %50 prim × %1 = ayda 5 geçiş; küçük bölgede kesir birikir.
    #[test]
    fn higher_pay_moves_a_few_workers_and_keeps_fractions() {
        let movers = |others, free, premium, carry| {
            movers(others, free, &team(0, premium, carry), 100).unwrap()
        };
        assert_eq!(movers(1_000, 90, 5_000, 0), (5, 0));
        assert_eq!(movers(1_000, 3, 5_000, 0), (3, 0));
        assert_eq!(movers(1_000, 90, 0, 0), (0, 0));
        // Boş iş yokken de en çok bir kişiden azı birikir.
        assert_eq!(movers(1_030, 0, 5_000, 0), (0, 15_000_000));
        let mut carry = 0;
        let moved: u64 = (0..10)
            .map(|_| {
                let (moved, rest) = movers(20, 90, 5_000, carry);
                carry = rest;
                moved
            })
            .sum();
        assert_eq!((moved, carry), (1, 0));
    }

    #[test]
    fn higher_pay_attracts_more_hires_but_all_sides_keep_their_limits() {
        let hires = |hired, free, premiums: [u64; 2]| {
            let pay = [FULL + premiums[0], FULL + premiums[1], FULL];
            fill(hired, free, pay, 7).unwrap()
        };
        assert_eq!(hires(30, [100; 3], [0, 0]), [10, 10, 10]);
        // Ağırlıklar 2,25, 1 ve 1.
        assert_eq!(hires(17, [100; 3], [5_000, 0]), [9, 4, 4]);
        assert_eq!(hires(17, [100; 3], [0, 5_000]), [4, 9, 4]);
        // Gıda dolar; fazlası kalan boş işlere bölünür.
        assert_eq!(hires(60, [10, 100, 100], [10_000, 0]), [10, 25, 25]);
        assert_eq!(hires(120, [10, 100, 10], [0, 10_000]), [10, 100, 10]);
    }

    fn assigned(before: [u64; 3], total: u64, hired: u64, posts: [u64; 3]) -> [u64; 2] {
        let workers = Workers {
            before,
            total,
            hired,
        };
        let teams = [team(posts[0], 0, 0), team(posts[1], 0, 0)];
        let result = assign(&workers, &teams, posts[2], 100, 7).unwrap();
        result.map(|s| s.staff)
    }

    #[test]
    fn new_workers_follow_open_jobs() {
        let before = [100, 50, 850];
        assert_eq!(assigned(before, 1_010, 10, [110, 50, 850]), [110, 50]);
        assert_eq!(assigned(before, 1_010, 10, [100, 60, 850]), [100, 60]);
        assert_eq!(assigned(before, 1_010, 10, [100, 50, 860]), [100, 50]);
    }

    #[test]
    fn closed_jobs_lose_their_workers() {
        let before = [100, 50, 850];
        assert_eq!(assigned(before, 995, 0, [95, 50, 850]), [95, 50]);
        assert_eq!(assigned(before, 900, 0, [100, 50, 750]), [100, 50]);
    }

    #[test]
    fn only_the_increase_in_guests_counts_as_hiring() {
        let hired = |guests| Workers::new([0, 0], (10, 10), guests, 3).unwrap().hired;
        assert_eq!((hired((4, 9)), hired((9, 4))), (8, 3));
    }

    /// Geçenlerin boşalttığı işler de yeni işçiler için açıktır: 500 kişi geçer,
    /// 200 yeni işçi 100 × 2,25 ve 500 × 1 ağırlıklarıyla bölünür (62 ya da 63).
    #[test]
    fn jobs_left_by_movers_are_open_to_new_hires() {
        let workers = Workers {
            before: [0, 0, 1_000],
            total: 1_200,
            hired: 200,
        };
        let teams = [team(600, 5_000, 0), team(0, 0, 0)];
        let result = assign(&workers, &teams, 1_000, 10_000, 7).unwrap();
        assert_eq!(result[0].moved, 500);
        assert!((562..=563).contains(&result[0].staff), "{result:?}");
    }

    /// İki şirket birlikte, diğer işlerdekilerden fazlasını çekemez.
    #[test]
    fn companies_share_the_movers_when_both_want_everyone() {
        let workers = Workers {
            before: [0, 0, 100],
            total: 100,
            hired: 0,
        };
        let teams = [team(200, 10_000, 0), team(200, 10_000, 0)];
        let result = assign(&workers, &teams, 100, 10_000, 7).unwrap();
        assert_eq!(result.map(|s| s.moved), [50, 50]);
    }

    /// Her şirketin kendi primi işe yarar.
    #[test]
    fn each_company_attracts_workers_with_its_own_pay() {
        let staffing = |hired, food, raw| {
            let workers = Workers {
                before: [0, 0, 1_000],
                total: 1_000 + hired,
                hired,
            };
            let teams = [team(100, food, 0), team(100, raw, 0)];
            assign(&workers, &teams, 1_100, 100, 7).unwrap()
        };
        assert_eq!(staffing(0, 0, 5_000).map(|s| s.moved), [0, 5]);
        assert_eq!(staffing(0, 5_000, 0).map(|s| s.moved), [5, 0]);
        let hires = staffing(100, 0, 5_000).map(|s| s.staff - s.moved);
        assert!(hires[1] > hires[0] * 2, "{hires:?}");
    }

    /// Açıkta kalan eski işçiler boş işlere, maaşa bakılmadan dağılır.
    #[test]
    fn displaced_workers_follow_open_jobs() {
        let workers = Workers {
            before: [0, 0, 100],
            total: 100,
            hired: 0,
        };
        assert_eq!(keep(&workers, [100, 100, 40], 7).unwrap(), [30, 30, 40]);
    }

    proptest! {
        /// Hiçbir taraf işlerini aşmaz, işçi kaybolmaz ya da çoğalmaz.
        #[test]
        fn higher_pay_respects_all_sides(
            before in prop::array::uniform3(0u64..2_000),
            posts in prop::array::uniform3(0u64..2_000),
            fill in 0u64..=10_000,
            new in 0u64..=10_000,
            premiums in prop::array::uniform2(0u64..=10_000),
            move_bps in 0u32..=10_000,
            month in 1u32..500,
        ) {
            let total = posts.iter().sum::<u64>() * fill / 10_000;
            let workers = Workers { before, total, hired: total * new / 10_000 };
            let teams = [team(posts[0], premiums[0], 0), team(posts[1], premiums[1], 0)];
            let result = assign(&workers, &teams, posts[2], move_bps, month).unwrap();
            let staff = result.map(|s| s.staff);
            prop_assert!(staff[0] <= posts[0] && staff[1] <= posts[1]);
            prop_assert!(other_workers(total, staff).unwrap() <= posts[2]);
            prop_assert!(result.iter().all(|s| s.moved <= s.staff));
        }
    }

    #[test]
    fn impossible_counts_are_errors() {
        assert!(Workers::new([3, 2], (4, 4), (0, 0), 0).is_err());
        let workers = |total, hired| Workers {
            before: [1, 1, 1],
            total,
            hired,
        };
        let teams = [team(5, 0, 0), team(5, 0, 0)];
        let assign = |workers| assign(&workers, &teams, 5, 100, 1);
        assert!(assign(workers(15, 0)).is_ok());
        assert!(assign(workers(16, 0)).is_err());
        assert!(assign(workers(16, 16)).is_err());
        assert!(assign(workers(3, 4)).is_err());
    }
}
