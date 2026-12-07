//! İnşaat siparişi: bütün yapımların (firma girişimi, tesisin kendi büyümesi,
//! yeniden kuruluş, devlet yapımı) geçtiği fiş yeri (`docs/firm-moves-plan.md`
//! §3.6, §9). Bugün inşaat kapasitesi sınırsızdır: her sipariş verildiği ay
//! tamamen başlar ve parası "yapım" olarak çıkar (kimseye gitmez). Sonraki işte
//! (inşaat sektörü) bölgenin aylık kapasitesi, malzeme alımı ve sıra (önce teklif
//! fiyatı, sonra tohumlu kura) bu adımın içine girer; çağıranlar değişmez.

/// Bir siparişin istediği: başlayacak yapım ve bedeli. Bugün aynen verilir.
pub(crate) fn order<T>(wanted: Option<(T, u64)>) -> Option<(T, u64)> {
    wanted
}
