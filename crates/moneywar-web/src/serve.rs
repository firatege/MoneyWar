//! Statik dosya servisi ve yanıt sıkıştırma.
//!
//! Şirket raporu `/sirketler/index.html` ~1,9 MB tek dosya. Sunucu onu
//! milisaniyede verir (pod içinden 6 ms ölçüldü) ama sıkıştırmasız gidince
//! ağ yolunda saniyeler, kötü anlarda yarım dakika sürüyordu. gzip ile ~250 KB,
//! brotli ile ~100 KB'a iner. `Compress` istemcinin `Accept-Encoding`'ine göre
//! seçer; WebSocket el sıkışması (101) ve boş yanıtlar sıkıştırılmaz.

use actix_files::Files;
use actix_web::middleware::{Compress, DefaultHeaders};
use actix_web::web;

/// Bütün uygulamayı saran sıkıştırma katmanı (canlı sunucu ve testler aynısını kullanır).
#[must_use]
pub fn compress() -> Compress {
    Compress::default()
}

/// Frontend `dist` dizinini ve içindeki `/sirketler/` raporlarını bağlar.
///
/// İçerik-hash'li asset'ler (assets/index-<hash>.js) sonsuza dek
/// önbelleklenebilir: içerik değişirse dosya adı da değişir. Scope içteki
/// middleware olduğu için başlığı önce o koyar; app seviyesindeki `no-cache`
/// varsayılanı üstüne yazmaz (`DefaultHeaders` yalnız eksik başlığı ekler).
pub fn configure_static(static_dir: &str) -> impl FnOnce(&mut web::ServiceConfig) + '_ {
    move |cfg| {
        cfg.service(
            web::scope("/assets")
                .wrap(
                    DefaultHeaders::new()
                        .add(("Cache-Control", "public, max-age=31536000, immutable")),
                )
                .service(Files::new("", format!("{static_dir}/assets"))),
        );
        cfg.service(Files::new("/", static_dir).index_file("index.html"));
    }
}
