//! Türkiye'nin 7 coğrafi bölgesi.

use serde::Deserialize;

use crate::math::split;

/// Bölge. Sıra sabittir; dizilerin indeksi olarak kullanılır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    Marmara,
    Ege,
    Akdeniz,
    IcAnadolu,
    Karadeniz,
    DoguAnadolu,
    GuneydoguAnadolu,
}

/// Kişiler bölünemediği için artan kişiler bir sırayla dağıtılır. Sıra
/// bölgelerin durumundan gelir ve her ay bir kayar; bölgenin listedeki yeri
/// yalnız durumları tam aynı olanlarda kullanılır.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RegionOrder([usize; Region::COUNT]);

impl RegionOrder {
    pub(crate) fn new<K: Ord>(key: impl Fn(usize) -> K, month: u32) -> Self {
        let mut order: [usize; Region::COUNT] = std::array::from_fn(|i| i);
        order.sort_by_key(|i| key(*i));
        let shift = u64::from(month) % Region::COUNT as u64;
        order.rotate_left(usize::try_from(shift).unwrap_or(0));
        Self(order)
    }

    pub(crate) const fn indices(&self) -> [usize; Region::COUNT] {
        self.0
    }

    /// [`split`], ama bölgeler bu sırayla sayılır.
    pub(crate) fn split(
        &self,
        count: u64,
        weights: &[u64; Region::COUNT],
        cut: u64,
    ) -> [u64; Region::COUNT] {
        let parts = split(count, &self.0.map(|region| weights[region]), cut);
        let mut result = [0; Region::COUNT];
        for (region, part) in self.0.into_iter().zip(parts) {
            result[region] = part;
        }
        result
    }
}

impl Region {
    pub const COUNT: usize = 7;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Marmara,
        Self::Ege,
        Self::Akdeniz,
        Self::IcAnadolu,
        Self::Karadeniz,
        Self::DoguAnadolu,
        Self::GuneydoguAnadolu,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// Ekranda görünen ad. Yalnız gösterim içindir, hesaba girmez.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Marmara => "Marmara",
            Self::Ege => "Ege",
            Self::Akdeniz => "Akdeniz",
            Self::IcAnadolu => "İç Anadolu",
            Self::Karadeniz => "Karadeniz",
            Self::DoguAnadolu => "Doğu Anadolu",
            Self::GuneydoguAnadolu => "Güneydoğu Anadolu",
        }
    }
}
