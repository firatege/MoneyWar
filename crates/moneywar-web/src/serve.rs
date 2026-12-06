//! Statik dosya servisi ve yanıt sıkıştırma.
//!
//! Şirket raporu `/sirketler/index.html` ~1,9 MB tek dosya. Sıkıştırmasız
//! gidince ağ yolunda saniyeler, kötü anlarda yarım dakika sürüyordu; anında
//! sıkıştırma da çare olmadı: deploy sonrası şirket kaydı pod'un bütün
//! işlemcisini yerken brotli aç kalıyor, sayfa 83 sn'ye çıkıyordu.
//!
//! Bu yüzden büyük statik dosyaların `.br` ve `.gz` kardeşleri imaj yapılırken
//! bir kez üretilir (Dockerfile, `static-compress` aşaması) ve burada olduğu
//! gibi verilir: istek başına işlemci harcanmaz. Kardeşi olmayan dosyalar ve
//! dinamik yanıtlar (API JSON) için `Compress` anında sıkıştırmaya devam eder;
//! `Content-Encoding` başlığı taşıyan yanıta dokunmaz, yani hazır dosya iki
//! kez sıkıştırılmaz. WebSocket el sıkışması (101) sıkıştırılmaz.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use actix_files::{Files, NamedFile};
use actix_web::body::{EitherBody, MessageBody};
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::Method;
use actix_web::http::header::{
    self, AcceptEncoding, ContentEncoding, Encoding, Header as _, HeaderValue,
};
use actix_web::middleware::{Compress, DefaultHeaders, Next, from_fn};
use actix_web::{Error, web};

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
/// Hazır sıkıştırılmış dosya katmanı `DefaultHeaders`'ın içinde kalır ki
/// kestirme yanıtı da aynı önbellek başlığını alsın.
pub fn configure_static(static_dir: &str) -> impl FnOnce(&mut web::ServiceConfig) + '_ {
    move |cfg| {
        let assets_root = Rc::new(PathBuf::from(format!("{static_dir}/assets")));
        cfg.service(
            web::scope("/assets")
                .wrap(from_fn(move |req, next| {
                    serve_precompressed(Rc::clone(&assets_root), "/assets", req, next)
                }))
                .wrap(
                    DefaultHeaders::new()
                        .add(("Cache-Control", "public, max-age=31536000, immutable")),
                )
                .service(Files::new("", format!("{static_dir}/assets"))),
        );
        let root = Rc::new(PathBuf::from(static_dir));
        cfg.service(
            web::scope("")
                .wrap(from_fn(move |req, next| {
                    serve_precompressed(Rc::clone(&root), "", req, next)
                }))
                .service(Files::new("", static_dir).index_file("index.html")),
        );
    }
}

/// Önceden sıkıştırılmış kardeşler, tercih sırasıyla: (kodlama, uzantı).
const SIBLINGS: [(ContentEncoding, &str); 2] = [
    (ContentEncoding::Brotli, "br"),
    (ContentEncoding::Gzip, "gz"),
];

/// İstemci kabul ediyorsa ve taze bir kardeş varsa onu verir; yoksa isteği
/// olduğu gibi `Files`'a bırakır.
async fn serve_precompressed(
    root: Rc<PathBuf>,
    mount: &'static str,
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<EitherBody<impl MessageBody>>, Error> {
    if let Some(file) = precompressed_file(&root, mount, &req) {
        let (http_req, _payload) = req.into_parts();
        let mut res = file.into_response(&http_req);
        res.headers_mut()
            .append(header::VARY, HeaderValue::from_static("accept-encoding"));
        return Ok(ServiceResponse::new(http_req, res).map_into_right_body());
    }
    Ok(next.call(req).await?.map_into_left_body())
}

/// İsteğe uyan hazır sıkıştırılmış dosyayı açar.
///
/// Yalnız GET/HEAD, `Range` taşımayan ve yolu basit karakterlerden oluşan
/// istekler için bakılır; gerisi (`..`, yüzde-kodlu adlar, kısmi içerik) her
/// zaman `Files`'a düşer, yol çözümü ve güvenlik denetimi orada kalır.
fn precompressed_file(root: &Path, mount: &str, req: &ServiceRequest) -> Option<NamedFile> {
    if !matches!(*req.method(), Method::GET | Method::HEAD)
        || req.headers().contains_key(header::RANGE)
    {
        return None;
    }
    let plain = resolve(root, req.path().strip_prefix(mount)?)?;
    let plain_modified = std::fs::metadata(&plain)
        .ok()
        .filter(std::fs::Metadata::is_file)?
        .modified()
        .ok()?;
    let accept = AcceptEncoding::parse(req.request()).ok()?;

    // Bayat kardeş (düz dosyadan eski) asla verilmez.
    let fresh: Vec<(ContentEncoding, PathBuf)> = SIBLINGS
        .iter()
        .map(|&(enc, ext)| (enc, sibling(&plain, ext)))
        .filter(|(_, path)| {
            std::fs::metadata(path)
                .ok()
                .filter(std::fs::Metadata::is_file)
                .and_then(|md| md.modified().ok())
                .is_some_and(|m| m >= plain_modified)
        })
        .collect();
    let supported: Vec<Encoding> = fresh.iter().map(|(enc, _)| Encoding::Known(*enc)).collect();
    let chosen = accept.negotiate(supported.iter())?;
    let (enc, path) = fresh
        .into_iter()
        .find(|(enc, _)| Encoding::Known(*enc) == chosen)?;

    // Tür ve `Content-Disposition` düz dosyanın adından, baytlar kardeşten.
    let file = File::open(&path).ok()?;
    Some(
        NamedFile::from_file(file, &plain)
            .ok()?
            .set_content_encoding(enc),
    )
}

/// Bağlama noktasına göreli yolu diskteki dosyaya çevirir; `/` ile biten yol
/// dizinin `index.html`'i olur. Yalnız `[A-Za-z0-9._-]` parçaları kabul eder,
/// noktayla başlayan parça (gizli dosya, `..`) ya da boş parça varsa `None`.
fn resolve(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.strip_prefix('/').unwrap_or(rel);
    let (dir, name) = match rel.rsplit_once('/') {
        Some((dir, name)) => (Some(dir), name),
        None => (None, rel),
    };
    let mut path = root.to_path_buf();
    for segment in dir.into_iter().flat_map(|d| d.split('/')) {
        if !is_plain_segment(segment) {
            return None;
        }
        path.push(segment);
    }
    if name.is_empty() {
        path.push("index.html");
    } else if is_plain_segment(name) {
        path.push(name);
    } else {
        return None;
    }
    Some(path)
}

fn is_plain_segment(segment: &str) -> bool {
    !segment.is_empty()
        && !segment.starts_with('.')
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// `index.html` → `index.html.br`.
fn sibling(plain: &Path, ext: &str) -> PathBuf {
    let mut name = plain.as_os_str().to_owned();
    name.push(".");
    name.push(ext);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_accepts_plain_paths_and_index() {
        let root = Path::new("/r");
        assert_eq!(resolve(root, "/"), Some(PathBuf::from("/r/index.html")));
        assert_eq!(resolve(root, ""), Some(PathBuf::from("/r/index.html")));
        assert_eq!(
            resolve(root, "/sirketler/"),
            Some(PathBuf::from("/r/sirketler/index.html"))
        );
        assert_eq!(
            resolve(root, "/sirketler/harita.js"),
            Some(PathBuf::from("/r/sirketler/harita.js"))
        );
    }

    #[test]
    fn resolve_rejects_traversal_hidden_and_encoded_paths() {
        let root = Path::new("/r");
        for bad in [
            "/../etc/passwd",
            "/a/../b",
            "/.git/config",
            "/a//b",
            "/%2e%2e/x",
            "/a b",
            "/ş.html",
        ] {
            assert_eq!(resolve(root, bad), None, "{bad}");
        }
    }

    #[test]
    fn sibling_appends_extension() {
        assert_eq!(
            sibling(Path::new("/r/index.html"), "br"),
            PathBuf::from("/r/index.html.br")
        );
    }
}
