//! Genel işçileri şirket ile diğer genel işler arasında paylaştırır.
//!
//! Toplum kodu işçiyi işverene göre saymaz; bu yüzden paylaşım yaklaşıktır.
//! Önce kalan işçiler eski paylarına göre, sonra yeni girenler boş işlere göre
//! ve maaşa bölünür. Daha çok ödeyen şirkete diğer işlerden de geçilir. İşi kapanan işçi, aynı ay diğer taraftaki boş işe geçebilir.

use crate::{
    CompanyError,
    math::{BPS, add, first_share, mul},
};

/// Şirkette çalışmayan genel işçiler.
pub(crate) fn other_workers(total: u64, staff: u64) -> Result<u64, CompanyError> {
    (total.checked_sub(staff)).ok_or(CompanyError::Inconsistent(
        "şirketin işçileri toplamdan fazla",
    ))
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Workers {
    /// Geçen ayın işçileri: şirket ve bütün genel işler.
    pub staff_before: u64,
    pub total_before: u64,
    pub total: u64,
    /// Bu ay işe girenler.
    pub hired: u64,
}

impl Workers {
    /// Çiftler önceki ve bu aydır. Başka bölgeden gelenlerin işe girişi ayrı
    /// kayıtlı değildir; yalnız net artışları yeni işçi sayılır.
    pub(crate) fn new(
        staff_before: u64,
        locals: (u64, u64),
        guests: (u64, u64),
        local_hires: u64,
    ) -> Result<Self, CompanyError> {
        Ok(Self {
            staff_before,
            total_before: add(locals.0, guests.0)?,
            total: add(locals.1, guests.1)?,
            hired: add(local_hires, guests.1.saturating_sub(guests.0))?,
        })
    }

    /// Geçen ayın diğer genel işçileri.
    pub(crate) fn others_before(&self) -> Result<u64, CompanyError> {
        other_workers(self.total_before, self.staff_before)
    }
}

/// Maaş farkı ve işten işe geçişin hızı.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pull {
    pub premium_bps: u64,
    pub move_bps: u32,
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
pub(crate) fn assign(
    workers: &Workers,
    jobs: u64,
    other_posts: u64,
    pull: &Pull,
    month: u32,
) -> Result<Staffing, CompanyError> {
    let kept = workers
        .total
        .checked_sub(workers.hired)
        .ok_or(CompanyError::Inconsistent("yeni işçiler toplamdan fazla"))?;
    let share = first_share(kept, workers.staff_before, workers.others_before()?, month);
    // Diğer işlere sığmayanlar şirkette, şirkete sığmayanlar diğer işlerde.
    let staff = share.max(kept.saturating_sub(other_posts)).min(jobs);
    let others = kept - staff;
    let (moved, carry) = movers(others, jobs - staff, pull)?;
    let free = jobs - staff - moved;
    let other_free = other_posts
        .checked_sub(others - moved)
        .ok_or(CompanyError::Inconsistent("işçiler işlerden fazla"))?;
    let hired = split_hires(workers.hired, free, other_free, pull.premium_bps, month)?;
    Ok(Staffing {
        staff: staff + moved + hired,
        moved,
        carry,
    })
}

/// Geçenler ve sonraki aya kalan kesir. Boş işe sığmayan tam kişiler
/// sonraki aya kalmaz; yalnız kesir kalır.
fn movers(others: u64, free: u64, pull: &Pull) -> Result<(u64, u64), CompanyError> {
    let whole = u64::from(BPS) * u64::from(BPS);
    let rate = mul(pull.premium_bps, pull.move_bps.into())?;
    let parts = add(mul(others, rate)?, pull.carry)?;
    Ok(((parts / whole).min(free).min(others), parts % whole))
}

/// Yeni işçileri boş iş × maaş² ağırlığıyla böler; şirketin payını verir.
fn split_hires(
    hired: u64,
    free: u64,
    other_free: u64,
    premium_bps: u64,
    month: u32,
) -> Result<u64, CompanyError> {
    if premium_bps == 0 {
        return Ok(first_share(hired, free, other_free, month));
    }
    let full = u64::from(BPS);
    let pay = full + premium_bps;
    let first = mul(free, pay * pay / full)?;
    // Şirketin ağırlığı en az diğerininki kadar; taşabilecek tek taraf şirkettir.
    Ok(first_share(hired, first, mul(other_free, full)?, month).min(free))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const fn pull(premium_bps: u64, carry: u64) -> Pull {
        Pull {
            premium_bps,
            move_bps: 100,
            carry,
        }
    }

    /// 1.000 kişi × %50 prim × %1 = ayda 5 geçiş; küçük bölgede kesir birikir.
    #[test]
    fn higher_pay_moves_a_few_workers_and_keeps_fractions() {
        assert_eq!(movers(1_000, 90, &pull(5_000, 0)).unwrap(), (5, 0));
        assert_eq!(movers(1_000, 3, &pull(5_000, 0)).unwrap(), (3, 0));
        assert_eq!(movers(1_000, 90, &pull(0, 0)).unwrap(), (0, 0));
        // Boş iş yokken de en çok bir kişiden azı birikir.
        assert_eq!(movers(1_030, 0, &pull(5_000, 0)).unwrap(), (0, 15_000_000));
        let mut carry = 0;
        let moved: u64 = (0..10)
            .map(|_| {
                let (moved, rest) = movers(20, 90, &pull(5_000, carry)).unwrap();
                carry = rest;
                moved
            })
            .sum();
        assert_eq!((moved, carry), (1, 0));
    }

    #[test]
    fn higher_pay_attracts_more_hires_but_both_sides_keep_their_limits() {
        let hires =
            |hired, free, other, premium| split_hires(hired, free, other, premium, 7).unwrap();
        assert_eq!(hires(20, 100, 100, 0), 10);
        // Ağırlıklar 2,25 ve 1: 13 × 2,25 / 3,25 = 9.
        assert_eq!(hires(13, 100, 100, 5_000), 9);
        assert_eq!(hires(110, 10, 100, 5_000), 10);
        assert_eq!(hires(110, 100, 10, 5_000), 100);
    }

    fn assigned(before: (u64, u64), total: u64, hired: u64, posts: (u64, u64)) -> u64 {
        let workers = Workers {
            staff_before: before.0,
            total_before: before.0 + before.1,
            total,
            hired,
        };
        assign(&workers, posts.0, posts.1, &pull(0, 0), 7)
            .unwrap()
            .staff
    }

    #[test]
    fn new_workers_follow_open_jobs() {
        assert_eq!(assigned((100, 900), 1_010, 10, (110, 900)), 110);
        assert_eq!(assigned((100, 900), 1_010, 10, (100, 910)), 100);
    }

    #[test]
    fn closed_jobs_lose_their_workers() {
        assert_eq!(assigned((100, 900), 995, 0, (95, 900)), 95);
        assert_eq!(assigned((100, 900), 900, 0, (100, 800)), 100);
    }

    #[test]
    fn only_the_increase_in_guests_counts_as_hiring() {
        let hired = |guests| Workers::new(0, (10, 10), guests, 3).unwrap().hired;
        assert_eq!((hired((4, 9)), hired((9, 4))), (8, 3));
    }

    /// Geçenlerin boşalttığı işler de yeni işçiler için açıktır: 500 kişi geçer,
    /// 200 yeni işçi 100 × 2,25 ve 500 × 1 ağırlıklarıyla bölünür (62 ya da 63).
    #[test]
    fn jobs_left_by_movers_are_open_to_new_hires() {
        let workers = Workers {
            staff_before: 0,
            total_before: 1_000,
            total: 1_200,
            hired: 200,
        };
        let pull = Pull {
            move_bps: 10_000,
            ..pull(5_000, 0)
        };
        let result = assign(&workers, 600, 1_000, &pull, 7).unwrap();
        assert_eq!(result.moved, 500);
        assert!((562..=563).contains(&result.staff), "{}", result.staff);
    }

    proptest! {
        /// Hiçbir taraf işlerini aşmaz, işçi kaybolmaz ya da çoğalmaz.
        #[test]
        fn higher_pay_respects_both_sides(
            before in (0u64..2_000, 0u64..2_000),
            jobs in 0u64..2_000,
            other_posts in 0u64..2_000,
            fill in 0u64..=10_000,
            new in 0u64..=10_000,
            premium in 0u64..=10_000,
            move_bps in 0u32..=10_000,
            month in 1u32..500,
        ) {
            let total = (jobs + other_posts) * fill / 10_000;
            let workers = Workers {
                staff_before: before.0,
                total_before: before.0 + before.1,
                total,
                hired: total * new / 10_000,
            };
            let pull = Pull { premium_bps: premium, move_bps, carry: 0 };
            let result = assign(&workers, jobs, other_posts, &pull, month).unwrap();
            prop_assert!(result.staff <= jobs && result.staff <= total);
            prop_assert!(total - result.staff <= other_posts);
            prop_assert!(result.moved <= result.staff);
        }
    }

    #[test]
    fn impossible_counts_are_errors() {
        let workers = Workers {
            staff_before: 5,
            total_before: 4,
            total: 4,
            hired: 0,
        };
        assert!(assign(&workers, 5, 5, &pull(0, 0), 1).is_err());
    }
}
