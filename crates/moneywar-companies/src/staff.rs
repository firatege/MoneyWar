//! Genel işçileri gıda tesisleri, ham madde şirketi ve diğer işler arasında
//! paylaştırır.
//!
//! Toplum kodu işçiyi işverene göre saymaz; bu yüzden paylaşım yaklaşıktır.
//! Önce kalan işçiler eski paylarına göre, sonra yeni girenler boş işlere ve
//! maaşa göre bölünür. Daha çok ödeyen şirkete diğer işlerden de geçilir. İşi
//! kapanan işçi, aynı ay başka bir taraftaki boş işe geçebilir.
//!
//! Taraflar hep şirketler, en sonda da diğer işlerdir.

use crate::{
    CompanyError,
    math::{BPS, add, mul, portions, ratio, sum},
};

const FULL: u64 = BPS as u64;

/// Paylar binde bir kişiyle hesaplanır, yalnız en sonda kişiye yuvarlanır.
const PERSON: u64 = 1_000;

/// Şirketlerde çalışmayan genel işçiler.
pub(crate) fn other_workers(total: u64, companies: &[u64]) -> Result<u64, CompanyError> {
    (total.checked_sub(sum(companies)?)).ok_or(CompanyError::Inconsistent(
        "şirketlerin işçileri toplamdan fazla",
    ))
}

#[derive(Debug, Clone)]
pub(crate) struct Workers {
    /// Geçen ayın işçileri, taraflara göre.
    pub before: Vec<u64>,
    pub total: u64,
    /// Bu ay işe girenler.
    pub hired: u64,
}

impl Workers {
    /// Çiftler önceki ve bu aydır. Başka bölgeden gelenlerin işe girişi ayrı
    /// kayıtlı değildir; yalnız net artışları yeni işçi sayılır.
    pub(crate) fn new(
        companies: &[u64],
        locals: (u64, u64),
        guests: (u64, u64),
        local_hires: u64,
    ) -> Result<Self, CompanyError> {
        let others = other_workers(add(locals.0, guests.0)?, companies)?;
        Ok(Self {
            before: companies.iter().copied().chain([others]).collect(),
            total: add(locals.1, guests.1)?,
            hired: add(local_hires, guests.1.saturating_sub(guests.0))?,
        })
    }
}

/// Bir şirketin bu ayki işleri ve işçi çekme gücü.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Team {
    pub jobs: u64,
    /// Aynı işi yapan şirketlerin toplam işi; bu şirket de içindedir.
    pub peer_jobs: u64,
    pub premium_bps: u64,
    /// Geçen aydan kalan geçiş kesri.
    pub carry: u64,
    /// Geçen aydan kalan, bir kişiden az pay.
    pub part: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Staffing {
    pub staff: u64,
    /// Diğer genel işlerden gelenler; `staff` bunları da içerir.
    pub moved: u64,
    pub carry: u64,
    pub part: u64,
}

/// Önce kalanlar, sonra işten işe geçenler, en son yeni işçiler paylaştırılır.
/// Sonuç `teams` ile aynı sıradadır.
pub(crate) fn assign(
    workers: &Workers,
    teams: &[Team],
    other_posts: u64,
    move_bps: u32,
) -> Result<Vec<Staffing>, CompanyError> {
    if workers.before.len() != teams.len() + 1 {
        return Err(CompanyError::Inconsistent("taraf sayısı yanlış"));
    }
    let posts = (teams.iter().map(|team| team.jobs))
        .chain([other_posts])
        .map(|posts| mul(posts, PERSON))
        .collect::<Result<Vec<_>, _>>()?;
    let (mut seated, rest) = keep(workers, &posts)?;
    let others = seated[teams.len()] / PERSON;
    let moves = (teams.iter().zip(free(&posts, &seated)))
        .map(|(team, free)| movers(others, free / PERSON, team, move_bps))
        .collect::<Result<Vec<_>, _>>()?;
    let mut moved: Vec<u64> = moves.iter().map(|(moved, _)| *moved).collect();
    // Hepsinin istediği toplam, diğer işlerdeki herkesi aşamaz.
    if sum(&moved)? > others {
        moved = portions(others, &moved)?;
    }
    for (seated, moved) in seated.iter_mut().zip(&moved) {
        *seated += moved * PERSON;
    }
    seated[teams.len()] -= sum(&moved)? * PERSON;
    let premiums = teams.iter().map(|team| team.premium_bps).chain([0]);
    let pay: Vec<u64> = premiums.map(|premium| FULL + premium).collect();
    // Bölünemeyen son küsurat, şirketlerden kalan olarak diğer işlerdedir.
    let hired = add(mul(workers.hired, PERSON)?, rest)?;
    let (hired, _) = fill(hired, &free(&posts, &seated), &pay)?;
    let shares: Vec<u64> = seated.iter().zip(hired).map(|(a, b)| a + b).collect();
    let staff = whole(&shares, teams, workers.total)?;
    Ok((staff.into_iter().zip(moved).zip(moves))
        .map(|(((staff, part), moved), (_, carry))| Staffing {
            staff,
            moved,
            carry,
            part,
        })
        .collect())
}

/// Payları kişiye yuvarlar ve kalan kesri verir. Her şirketin kesri kendisinde
/// birikir; yoksa payı küçük olan şirket hiç işçi alamazdı. Birikenlerle birlikte
/// bütün işçiler aşılırsa o ay kesirler kullanılmaz.
fn whole(shares: &[u64], teams: &[Team], total: u64) -> Result<Vec<(u64, u64)>, CompanyError> {
    let rounded = (shares.iter().zip(teams))
        .map(|(share, team)| {
            let share = add(*share, team.part)?;
            Ok(((share / PERSON).min(team.jobs), share % PERSON))
        })
        .collect::<Result<Vec<_>, CompanyError>>()?;
    let staff: Vec<u64> = rounded.iter().map(|(staff, _)| *staff).collect();
    if sum(&staff)? <= total {
        return Ok(rounded);
    }
    let parts = teams.iter().map(|team| team.part);
    Ok((shares.iter().map(|share| share / PERSON).zip(parts)).collect())
}

/// Kalanlar eski paylarına göre bölünür; sığmayanlar diğer taraflardaki boş
/// işlere, maaşa bakılmadan dağılır. Yerleşemeyen küsurat da döner.
fn keep(workers: &Workers, posts: &[u64]) -> Result<(Vec<u64>, u64), CompanyError> {
    let kept = (workers.total.checked_sub(workers.hired))
        .ok_or(CompanyError::Inconsistent("yeni işçiler toplamdan fazla"))?;
    let kept = mul(kept, PERSON)?;
    let seated: Vec<u64> = (portions(kept, &workers.before)?.iter().zip(posts))
        .map(|(share, posts)| *share.min(posts))
        .collect();
    let rest = kept - sum(&seated)?;
    let (extra, rest) = fill(rest, &free(posts, &seated), &vec![FULL; posts.len()])?;
    Ok((seated.iter().zip(extra).map(|(a, b)| a + b).collect(), rest))
}

fn free(posts: &[u64], seated: &[u64]) -> Vec<u64> {
    posts.iter().zip(seated).map(|(a, b)| a - b).collect()
}

/// Geçenler ve sonraki aya kalan kesir. Aynı işi yapan şirketler çekimi işlerine
/// göre paylaşır; yoksa bir tesisi bölmek çekilen işçiyi çoğaltırdı. Boş işe sığmayan tam kişiler
/// sonraki aya kalmaz; yalnız kesir kalır.
fn movers(others: u64, free: u64, team: &Team, move_bps: u32) -> Result<(u64, u64), CompanyError> {
    let whole = FULL * FULL;
    let rate = mul(team.premium_bps, move_bps.into())?;
    let pull = mul(others, rate)?;
    let pull = match team.peer_jobs {
        0 => pull,
        peer_jobs => ratio(pull, team.jobs, peer_jobs)?,
    };
    let parts = add(pull, team.carry)?;
    Ok(((parts / whole).min(free).min(others), parts % whole))
}

/// İşçileri boş iş × maaş² ağırlığıyla böler. Dolan tarafın fazlası ve artanlar,
/// kimse yerleşemeyene kadar kalanlara aynı kuralla bölünür. Yerleşemeyenler
/// hep taraf sayısından azdır.
fn fill(count: u64, free: &[u64], pay: &[u64]) -> Result<(Vec<u64>, u64), CompanyError> {
    if count > sum(free)? {
        return Err(CompanyError::Inconsistent("işçiler işlerden fazla"));
    }
    let mut seats = vec![0; free.len()];
    let mut rest = count;
    while rest > 0 {
        let weights = (free.iter().zip(&seats).zip(pay))
            .map(|((free, seats), pay)| mul(free - seats, pay * pay / FULL))
            .collect::<Result<Vec<_>, _>>()?;
        for ((seats, part), free) in (seats.iter_mut().zip(portions(rest, &weights)?)).zip(free) {
            *seats = (*seats + part).min(*free);
        }
        let left = count - sum(&seats)?;
        if left == rest {
            break;
        }
        rest = left;
    }
    Ok((seats, rest))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const fn team(jobs: u64, premium_bps: u64, carry: u64) -> Team {
        Team {
            jobs,
            peer_jobs: jobs,
            premium_bps,
            carry,
            part: 0,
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
        let hires = |hired, free: [u64; 3], premiums: [u64; 2]| {
            let pay = [FULL + premiums[0], FULL + premiums[1], FULL];
            let (seats, rest) = fill(hired, &free, &pay).unwrap();
            assert_eq!(rest, 0);
            seats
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
            before: before.to_vec(),
            total,
            hired,
        };
        let teams = [team(posts[0], 0, 0), team(posts[1], 0, 0)];
        let result = assign(&workers, &teams, posts[2], 100).unwrap();
        [result[0].staff, result[1].staff]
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
        let hired = |guests| Workers::new(&[0, 0], (10, 10), guests, 3).unwrap().hired;
        assert_eq!((hired((4, 9)), hired((9, 4))), (8, 3));
    }

    /// Geçenlerin boşalttığı işler de yeni işçiler için açıktır: 500 kişi geçer,
    /// 200 yeni işçi 100 × 2,25 ve 500 × 1 ağırlıklarıyla bölünür (62 ya da 63).
    #[test]
    fn jobs_left_by_movers_are_open_to_new_hires() {
        let workers = Workers {
            before: vec![0, 0, 1_000],
            total: 1_200,
            hired: 200,
        };
        let teams = [team(600, 5_000, 0), team(0, 0, 0)];
        let result = assign(&workers, &teams, 1_000, 10_000).unwrap();
        assert_eq!(result[0].moved, 500);
        assert!((562..=563).contains(&result[0].staff), "{result:?}");
    }

    /// İki şirket birlikte, diğer işlerdekilerden fazlasını çekemez.
    #[test]
    fn companies_share_the_movers_when_both_want_everyone() {
        let workers = Workers {
            before: vec![0, 0, 100],
            total: 100,
            hired: 0,
        };
        let teams = [team(200, 10_000, 0), team(200, 10_000, 0)];
        let result = assign(&workers, &teams, 100, 10_000).unwrap();
        assert_eq!([result[0].moved, result[1].moved], [50, 50]);
    }

    /// Her şirketin kendi primi işe yarar.
    #[test]
    fn each_company_attracts_workers_with_its_own_pay() {
        let staffing = |hired, food, raw| {
            let workers = Workers {
                before: vec![0, 0, 1_000],
                total: 1_000 + hired,
                hired,
            };
            let teams = [team(100, food, 0), team(100, raw, 0)];
            let result = assign(&workers, &teams, 1_100, 100).unwrap();
            [result[0], result[1]]
        };
        assert_eq!(staffing(0, 0, 5_000).map(|s| s.moved), [0, 5]);
        assert_eq!(staffing(0, 5_000, 0).map(|s| s.moved), [5, 0]);
        let hires = staffing(100, 0, 5_000).map(|s| s.staff - s.moved);
        assert!(hires[1] > hires[0] * 2, "{hires:?}");
    }

    /// Bir tesisi bölmek, aynı primle çekilen işçiyi çoğaltmaz. Pay işe göredir;
    /// kesirler de birikir.
    #[test]
    fn splitting_a_plant_does_not_attract_more_workers() {
        let moved = |jobs: &[u64]| {
            let all = jobs.iter().sum();
            let workers = Workers {
                before: jobs.iter().map(|_| 0).chain([1_000]).collect(),
                total: 1_000,
                hired: 0,
            };
            let mut teams: Vec<_> = (jobs.iter())
                .map(|jobs| Team {
                    peer_jobs: all,
                    ..team(*jobs, 5_000, 0)
                })
                .collect();
            let mut moved = vec![0; jobs.len()];
            for _ in 0..40 {
                let result = assign(&workers, &teams, 1_000, 100).unwrap();
                for ((moved, team), staffing) in moved.iter_mut().zip(&mut teams).zip(result) {
                    *moved += staffing.moved;
                    team.carry = staffing.carry;
                }
            }
            moved
        };
        // 1.000 kişi × %50 prim × %1 = ayda 5 geçiş, 40 ayda 200.
        assert_eq!(moved(&[400]), [200]);
        assert_eq!(moved(&[200, 200]), [100, 100]);
        assert_eq!(moved(&[300, 100]), [150, 50]);
    }

    /// Açıkta kalan eski işçiler boş işlere, maaşa bakılmadan dağılır.
    #[test]
    fn displaced_workers_follow_open_jobs() {
        let workers = Workers {
            before: vec![0, 0, 100],
            total: 100,
            hired: 0,
        };
        let posts = [100, 100, 40].map(|posts| posts * PERSON);
        let people = [30, 30, 40].map(|people| people * PERSON);
        assert_eq!(keep(&workers, &posts).unwrap(), (people.to_vec(), 0));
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
        ) {
            let total = posts.iter().sum::<u64>() * fill / 10_000;
            let hired = total * new / 10_000;
            let workers = Workers { before: before.to_vec(), total, hired };
            let teams = [team(posts[0], premiums[0], 0), team(posts[1], premiums[1], 0)];
            let result = assign(&workers, &teams, posts[2], move_bps).unwrap();
            let staff = [result[0].staff, result[1].staff];
            prop_assert!(staff[0] <= posts[0] && staff[1] <= posts[1]);
            prop_assert!(other_workers(total, &staff).unwrap() < posts[2] + 3);
            prop_assert!(result.iter().all(|s| s.moved <= s.staff));
        }
    }

    /// Payı ayda bir kişiden az olan şirket de zamanla payını alır.
    #[test]
    fn small_shares_add_up_over_time() {
        let (mut teams, mut gained) = ([team(1_000, 0, 0); 2], [0; 2]);
        for _ in 0..200 {
            // Boş işlerin yaklaşık %11'i: şirket başına ayda 0,44 işçi.
            let workers = Workers {
                before: vec![10, 10, 0],
                total: 24,
                hired: 4,
            };
            let result = assign(&workers, &teams, 7_000, 100).unwrap();
            for i in 0..2 {
                gained[i] += result[i].staff - 10;
                teams[i].part = result[i].part;
            }
        }
        // 4 × 990 / 8.980 = 0,441; 200 ayda 88 kişi.
        assert_eq!(gained, [88, 88]);
    }

    /// Kesirler birikince toplam işçi aşılamaz; kesirler bir sonraki aya kalır.
    #[test]
    fn saved_parts_never_create_workers() {
        let teams = [Team {
            part: 900,
            ..team(10, 0, 0)
        }; 2];
        let workers = Workers {
            before: vec![1, 1, 0],
            total: 1,
            hired: 0,
        };
        let result = assign(&workers, &teams, 0, 100).unwrap();
        assert!(result.iter().all(|s| (s.staff, s.part) == (0, 900)));
    }

    proptest! {
        /// Şirketlerin listedeki yeri hiçbir şeyi değiştirmez; eşit şirketler
        /// eşit işçi alır. Son küsurat, taraf sayısından azsa diğer işlere girer.
        #[test]
        fn company_order_does_not_matter(
            sides in prop::collection::vec(
                ((0u64..500, 0u64..500), 0u64..=10_000, 0u64..FULL * FULL, 0..PERSON), 2..9,
            ),
            (other_before, other_posts) in (0u64..4_000, 0u64..4_000),
            (fill, new) in (0u64..=10_000, 0u64..=10_000),
            move_bps in 0u32..=10_000,
        ) {
            let all = sides.iter().map(|s| s.0.1).sum::<u64>() + other_posts;
            let total = all * fill / 10_000;
            let play = |sides: &[((u64, u64), u64, u64, u64)]| {
                let before = sides.iter().map(|s| s.0.0).chain([other_before]).collect();
                let workers = Workers { before, total, hired: total * new / 10_000 };
                let teams: Vec<_> = (sides.iter())
                    .map(|s| Team { part: s.3, ..team(s.0.1, s.1, s.2) })
                    .collect();
                assign(&workers, &teams, other_posts, move_bps).unwrap()
            };
            let first = play(&sides);
            let reversed: Vec<_> = sides.iter().rev().copied().collect();
            let mut second = play(&reversed);
            second.reverse();
            prop_assert_eq!(&first, &second);
            let staff: Vec<u64> = first.iter().map(|s| s.staff).collect();
            prop_assert!(staff.iter().zip(&sides).all(|(staff, side)| *staff <= side.0.1));
            prop_assert!(first.iter().all(|s| s.part < PERSON && s.moved <= s.staff));
            let others = other_workers(total, &staff).unwrap();
            prop_assert!(others < other_posts + sides.len() as u64 + 1);
        }
    }

    #[test]
    fn impossible_counts_are_errors() {
        assert!(Workers::new(&[3, 2], (4, 4), (0, 0), 0).is_err());
        let workers = |total, hired| Workers {
            before: vec![1, 1, 1],
            total,
            hired,
        };
        let teams = [team(5, 0, 0), team(5, 0, 0)];
        let assign = |workers| assign(&workers, &teams, 5, 100);
        assert!(assign(workers(15, 0)).is_ok());
        assert!(assign(workers(16, 0)).is_err());
        assert!(assign(workers(16, 16)).is_err());
        assert!(assign(workers(3, 4)).is_err());
    }
}
