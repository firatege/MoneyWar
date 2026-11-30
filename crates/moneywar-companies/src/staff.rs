//! Genel işçileri şirket ile diğer genel işler arasında paylaştırır.
//!
//! Toplum kodu işçiyi işverene göre saymaz; bu yüzden paylaşım yaklaşıktır.
//! Önce kalan işçiler eski paylarına göre, sonra yeni girenler boş işlere göre
//! bölünür. İşi kapanan işçi, aynı ay diğer taraftaki boş işe geçebilir.

use crate::{
    CompanyError,
    math::{add, first_share},
};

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
}

/// Şirketin yeni işçi sayısı.
pub(crate) fn assign(
    workers: &Workers,
    jobs: u64,
    other_posts: u64,
    month: u32,
) -> Result<u64, CompanyError> {
    let others_before = workers
        .total_before
        .checked_sub(workers.staff_before)
        .ok_or(CompanyError::Inconsistent(
            "şirketin işçileri toplamdan fazla",
        ))?;
    let kept = workers
        .total
        .checked_sub(workers.hired)
        .ok_or(CompanyError::Inconsistent("yeni işçiler toplamdan fazla"))?;
    let share = first_share(kept, workers.staff_before, others_before, month);
    // Diğer işlere sığmayanlar şirkette, şirkete sığmayanlar diğer işlerde.
    let staff = share.max(kept.saturating_sub(other_posts)).min(jobs);
    let others = kept - staff;
    let free = other_posts
        .checked_sub(others)
        .ok_or(CompanyError::Inconsistent("işçiler işlerden fazla"))?;
    Ok(staff + first_share(workers.hired, jobs - staff, free, month))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assigned(before: (u64, u64), total: u64, hired: u64, posts: (u64, u64)) -> u64 {
        let workers = Workers {
            staff_before: before.0,
            total_before: before.0 + before.1,
            total,
            hired,
        };
        assign(&workers, posts.0, posts.1, 7).unwrap()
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

    #[test]
    fn impossible_counts_are_errors() {
        let workers = Workers {
            staff_before: 5,
            total_before: 4,
            total: 4,
            hired: 0,
        };
        assert!(assign(&workers, 5, 5, 1).is_err());
    }
}
