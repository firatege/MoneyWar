# Şirket oyununu canlıya alma ve oyun kaydı veritabanı (plan, 2026-12-04; koddan önce yazıldı)

**Durum (güncel):** 4.2–4.3'ün saf olay modülü, SQLite yazıcısı ve `company-log` ikilisi
ile 3.1'in imaj değişikliği **uygulandı** (bkz. 7. bölüm). Deploy, etiket, sürüm artışı,
`master`'a birleştirme ve küme değişikliği **yapılmadı**. 1–6. bölümler koddan önce yazılan
plandır, olduğu gibi bırakıldı.

**İlk durum:** yalnız plan. Kod, derleme, deploy ve küme erişimi **yok**; bu belge okunarak
yazıldı. Kullanıcı iki şey istedi: (1) yeni şirket simülasyonunu canlı web ürününe bağlamak,
(2) her hamlenin sonradan incelenebileceği bir oyun kaydı veritabanı.

Yazım kuralı (`goods-chains-plan.md` ile aynı): **Doğrulandı** yazan cümleler koddan ya da
git'ten okundu ve `dosya:satır` verir (satırlar `feat/companies` çalışma ağacına göredir).
**Öneri** yazanlar benim önerimdir, ölçülmedi. **Bilinmiyor** yazanlar küme erişimi ya da
derleme olmadan öğrenilemez.

---

## 1. Bugün canlıda ne var (A)

### 1.1 Uygulama

- **Doğrulandı.** Canlı ürün tek bir actix sunucusu: `crates/moneywar-web` (bin
  `src/main.rs`). Eski motoru (`moneywar-engine` + `moneywar-npc`) sonsuz sezonla oynatır:
  500 tick × 3 sn (`crates/moneywar-web/src/lib.rs:26`, `:28`), zorluk `Hard` (`:32`),
  seed `MONEYWAR_SEED` ya da `DEFAULT_SEED` (`main.rs:84-87`).
- **Doğrulandı.** Arka plan döngüsü her tick `SimDriver` üzerinde yazma kilidiyle bir adım
  atar, anlık görüntüyü WS'ye yayar (`main.rs:194-225`).
- **Doğrulandı.** Yollar (`main.rs:155-167`): `GET /api/snapshot`, `/api/series`,
  `/api/log`, `/api/seasons`, `/api/audit`, `/api/city/{slug}`,
  `/api/bucket/{city}/{product}`, `/api/history`, `/api/firm/{id}`, `/api/factory/{id}`,
  `/api/relations`, `POST /api/reset`, `GET /ws`. Sonra `/assets` (sonsuz önbellek) ve
  `/` altında `Files` ile `web/dist` (`main.rs:169-184`).
- **Doğrulandı.** `POST /api/reset` kimlik doğrulamasız; herkes sezonu sıfırlayabilir
  (`main.rs:329-339`). Bugünkü bir risk, bu planın konusu değil.
- **Doğrulandı.** Güvenlik başlıkları her yanıtta; CSP `style-src 'self' 'unsafe-inline'`,
  `script-src 'self'`, `img-src 'self' data:` (`main.rs:31-39`).
- **Doğrulandı.** Ön yüz: `web/` (Vite + React 18 + react-router). Tek sayfa:
  `web/src/main.tsx:20-21` her yolu `DashboardPage`'e verir. Alt bilgide `/api/log`
  bağlantısı var (`web/src/components/footer/Footer.tsx:42`). `@playwright/test` dev
  bağımlılığı var (`web/package.json`), yapılandırma dosyası yok.

### 1.2 Veri nerede duruyor

- **Doğrulandı.** Veritabanı **yok**. `Cargo.lock`'ta `sqlx`, `rusqlite`,
  `tokio-postgres`, `diesel` yok. Postgres yalnız planlarda: `docs/architecture.md:18`
  ("PostgreSQL (sqlx) başından"), `docs/features.md:183` (💭, yapılmadı).
- **Doğrulandı.** Her şey bellekte: oyun durumu `SimDriver`'da, işlem defteri halka tampon
  (`crates/moneywar-web/src/ledger.rs:20-25`, 8.000 eşleşme + 4.000 üretim), tick log'u
  halka tampon + `/app/debug/economy.log` (`main.rs:103-113`).
- **Doğrulandı.** Sezon arşivi `MONEYWAR_ARCHIVE` (yoksa `/app/debug/seasons`) altına sezon
  başına ~10 KB JSON + MD yazar (`main.rs`, `src/archive.rs`).
- **Düzeltme (2026-12-04, `kubectl` ile doğrulandı).** Bu bölümün ilk hali yanlıştı: canlı
  Deployment repodaki `k8s.yaml`'dan sapmıştı. Canlıda `MONEYWAR_ARCHIVE=/app/archive/seasons`
  ve `/app/archive`'a bağlı **kalıcı disk** var: PVC `moneywar-archive-pvc-local`
  (`local-path`, RWO, 1Gi, düğüm `hw-0`). `/app/debug` hâlâ `emptyDir`. Arşivde 1944 dosya
  (16 MB, sezon 972'ye kadar): **deploy arşivi silmiyor**, yalnız bellekteki canlı sezonu.
  Kümede ayrıca kullanılmayan `moneywar-archive-pvc` (elle PV) var. Tek kopya, strateji
  `RollingUpdate`, sınırlar 500m CPU / 512Mi. `k8s.yaml` ve `k8s/archive-pvc.yaml` canlıya
  göre güncellendi (8. bölüm).

### 1.3 Paketleme ve deploy

- **Doğrulandı.** `Dockerfile`: 1. aşama `rust:1.96-bookworm`, `COPY . .`,
  `cargo build --release -p moneywar-web`; 2. aşama `node:22`, `npm ci` + `npm run build`;
  3. aşama `debian:bookworm-slim`, ikili + `web/dist`. `.dockerignore` yalnız `target/`,
  `debug/`, `.git/`, `*.log` dışlar: **çalışma ağacındaki commit edilmemiş dosyalar imaja
  girer.**
- **Doğrulandı.** `deploy.sh`: sürümü `Cargo.toml`'dan okur, yamayı artırır (varsayılan
  `patch`; `minor`/`major` argümanı), `git add Cargo.toml Cargo.lock` + `git commit` +
  `git tag vX.Y.Z` (`deploy.sh:31-33`), `docker build` ile iki etiket (`X.Y.Z` ve `latest`),
  ikisini de iter (`:37-41`), `kubectl set image ... -n feb` + `rollout restart` +
  `rollout status` (`:45-47`), en sonda `git push && git push --tags` (`:50`).
- **Doğrulandı.** Kayıt yeri `hub.umceko.com/byfeb/moneywar`, ad alanı `feb`, Deployment
  `moneywar`, 1 kopya (`k8s.yaml:36`), istek 128Mi/50m, sınır **512Mi/500m**
  (`k8s.yaml:54-58`), `imagePullSecrets: regcred`. Alan adı `moneywar.byfeb.com`
  (cert-manager + Gateway API, HTTPRoute `/` → `moneywar-service:80`, `k8s.yaml:80-98`).
- **Doğrulandı.** `k8s.yaml:49` imajı `:latest` olarak verir; `deploy.sh` ise sürüm
  etiketini `set image` ile koyar. Biri ileride `kubectl apply -f k8s.yaml` yaparsa
  Deployment `latest`'e döner.

### 1.4 Dallar

| Dal | master'a göre | İçerik | Uzakta |
|---|---|---|---|
| `master` | — | `2a11d19 release: v0.17.4` (2026-07-29); en yeni etiket `v0.17.4` | eşit |
| `fix/fair-race` | +1, −0 | `8e5569a` adil yarış: `moneywar-web` (`archive.rs`, `driver.rs`, `main.rs`, `tests/fairness.rs`) ve motor/NPC değişir | eşit |
| `feat/society` | +1, −0 | `c3281a1` toplum crate'i | var |
| `feat/companies` | +12, −0 | `feat/society` + 11 şirket commit'i (son `83256fd`) + **commit edilmemiş büyük çalışma** (40+ değişmiş dosya, yeni `found.rs`, `tests/closing.rs`, `tests/tree.rs`) | uzak dal `04766fa`'da; **5 commit gönderilmemiş** (`53bf94e`…`83256fd`) |

- **Doğrulandı.** `fix/fair-race`, `feat/companies`'in atası **değil**
  (`git merge-base --is-ancestor` olumsuz). `feat/companies`'ten deploy, adil yarışı
  **içeri çekmez**.
- **Doğrulandı.** `git diff master feat/companies` `moneywar-companies` ve
  `moneywar-society` dışında yalnız `Cargo.toml` (+9, iki üye), `Cargo.lock` ve belgeleri
  değiştirir. Canlı oyunun kodu (`moneywar-web`, motor, NPC) `feat/companies`'te master ile
  **birebir aynı**. Yani bugün `feat/companies`'ten imaj çıksa canlı oyun v0.17.4 gibi
  davranır; yeni crate'ler derlenir ama kullanılmaz.
- **Bilinmiyor:** canlıda hangi imajın koştuğu. Repoya ve notlara göre `v0.17.4`
  (`fix/fair-race` için "merge, deploy yok" notu var). Doğrulamak için
  `kubectl get deploy moneywar -n feb -o jsonpath='{..image}'` gerekir.

---

## 2. Şirket crate'i web katmanına ne veriyor (B)

- **Doğrulandı.** Dış yüz `crates/moneywar-companies/src/lib.rs:41-66`: `Simulation`,
  `World`, `CompanyRules`, `MonthReport`, `FacilityReport`, `CompanyReport`,
  `MaterialsReport`, `MarketReport`, `RegionReport`, `FirmReport`, `Purchase`, `Build`,
  `Refound`, `Route`, `RouteKind`, `TradeReason`, `Decision`, `PayDecision`, `Ties`,
  `History`, `Kind`, `Names`, `Section`, `render_html`, `in_kurus`, `trace` modülü.
- **Doğrulandı.** `Simulation::new(&Scenario, &CompanyRules)` (`src/world.rs:109`),
  `start()` (`:203`), `run(months) -> History` (`:213-225`, bütün dünyaları bellekte tutar),
  `step(&World) -> (World, MonthReport)` (`:233`, saf: girdi alır, yeni dünya ve kayıt
  döner). `control(months)` şirketsiz toplum eşi (`:208`).
- **Doğrulandı.** Rastgelelik yok, tam sayı aritmetiği, para kuruş (`lib.rs:7-9`).
  Eşitlik kurası kurallardaki `tie_seed` ile (`src/rules.rs:59`; `scenarios/food.json:101`
  = 47). Oyunun kimliği = kod sürümü + toplum senaryosu JSON'u + kural JSON'u (+ krizler).
  Kanonik iz ve FNV-1a karması zaten var (`src/trace.rs`, `worlds/trace.json`):
  "aynı oyun" iddiası bununla kanıtlanabiliyor.
- **Doğrulandı.** Bütün kayıt yapıları `Serialize` türetir (`src/report.rs`, `firm.rs:81`,
  `trade.rs:34`, `plan.rs:18`), hiçbiri `Deserialize` değil. `Decision` ve `TradeReason`
  `snake_case` yazılır; `Route.from/to` bölge adıyla (`trade.rs:38-41`); `Kind` çıplak sayı
  (`kinds.rs:24`). `History` serileşir ama içindeki 500+ `World` ile çok büyük olur.
- **Doğrulandı.** `render_html(&[Section]) -> String` tek dosyalık sayfa üretir: satır içi
  `<style>` (`report.css`), satır içi SVG grafikler, `<script>` yok, dış kaynak yok
  (`src/html.rs:25-61`, `src/chart.rs:116`). Bugünkü CSP ile uyumlu (`unsafe-inline`
  stil, `data:` simge).
- **Doğrulandı.** Rapor bölümleri (senaryo + kriz + bölge seçimi) kütüphanede değil,
  ikilide tanımlı (`src/bin/company_report.rs:31-165`): 7 bölüm, 500/240/1.200 ay. Çıktı
  `target/companies/report.html` (`:16`).
- **Doğrulandı.** Gönderilen oyun (`scenarios/food.json`): 2 tür (gıda tesisi, tarla),
  bölge başına her türden 1 tesis → 14 tesis; 5 firma (`firms.input_bps` 5 öğe); ticaret açık.
- **Bilinmiyor (ölçülmedi):** 500 aylık bir oyunun süresi ve bellek tepesi. Kodda ya da
  belgelerde ölçülmüş sayı bulamadım. Deploy'dan önce `time` ile bir kez ölçülmeli
  (bu belge yazılırken derleme yasaktı).
- **Eksik (servis için):**
  1. Kararlı bir JSON biçimi yok. İç yapılar her aşamada değişiyor (şu an 40+ dosya
     commit'siz). Web'e iç yapıyı değil, sürümlü bir DTO (`"schema": 1`) vermek gerekir.
  2. Rapor bölümleri kütüphanede değil; web yeniden kullanırsa kopyalanır (sapma).
  3. Senaryo seçimi isimle yok: toplum senaryoları `include_str!` ile ikiliye gömülü;
     `trace::SCENARIOS` (`trace.rs:27-38`) yalnız isim listesi.
  4. Olay (event) listesi yok: hamleler `MonthReport` alanlarından çıkarılmak zorunda (4.1).

---

## 3. Canlıya bağlamanın en küçük güvenli yolu (C)

### 3.1 1. adım: salt okunur rapor sayfası, imaj yapılırken üretilir (Öneri)

Canlı oyuna ve `moneywar-web` Rust koduna **hiç dokunmadan**: rapor, Docker derlemesinde bir
kez üretilir ve mevcut `Files` servisiyle `/sirketler/` altında sunulur.

- `Dockerfile` 1. aşama, `cargo build` satırından sonra:
  `RUN cargo run --release -p moneywar-companies --bin company-report`
  (çıktı `/app/target/companies/report.html`).
- 3. aşama: `COPY --from=rust-builder /app/target/companies/report.html
  /app/web/dist/sirketler/index.html`.
- `main.rs:183` zaten `Files::new("/", static_dir).index_file("index.html")`; API yolları
  önce kaydedildiği için çakışma yok.
- İsteğe bağlı: alt bilgiye düz `<a href="/sirketler/">şirket oyunu</a>`
  (`Footer.tsx`). React Router `<Link>` **kullanılmaz**: tıklama SPA'nın `*` yoluna düşer.

Neden bu: pod'da CPU/bellek harcamaz (500m sınırlı pod, her 3 sn yazma kilitli tick);
kullanıcı girdisi yok → kötüye kullanım yüzeyi yok; deterministik olduğu için her
ziyaretçi aynı sayfayı görür; geri almak eski imaja dönmekle biter.

Bedeli: Docker derlemesi bir ikili ve rapor çalıştırması kadar uzar (süre **bilinmiyor**;
bölümler arasında 1.200 aylık oyun ve şirketsiz eşi var). Sayfa yalnız deploy'da değişir.

Testler (Öneri):
- Mevcut `company_report.rs::tests::writes_the_whole_report` sayfanın tamlığını zaten
  denetliyor; `cargo test -p moneywar-companies --bin company-report`.
- Yerel duman testi (aşağıda 3.4).

### 3.2 2. adım: canlı uç nokta, sınırlı ve önbellekli (Öneri, sonra)

Ziyaretçi senaryo ve ay seçebilsin diye:

- `moneywar-companies`'e `src/showcase.rs` (bugünkü ikilideki bölüm tanımları buraya taşınır;
  ikili ve web aynı tanımı kullanır) ve `src/view.rs` (sürümlü özet DTO: bölge × tür
  tablosu, firmalar, fiyat serisi, ticaret yolları; dünyaların tamamı değil).
- `moneywar-web/Cargo.toml`'a `moneywar-companies` bağımlılığı; `src/companies.rs`:
  `GET /api/companies/run?scenario=<ad>&months=<n>`:
  - `scenario` yalnız `trace::SCENARIOS` listesinden; `months` 1–500; dışı 400.
  - Sonuç `(senaryo, ay)` anahtarıyla bellekte önbellek (deterministik; en çok 10 × birkaç
    ay sınıfı). Hesap `web::block` / `spawn_blocking` içinde, aynı anda **en çok 1**
    (semafor), `step` ile ay ay; `History` tutulmaz.
  - Yanıt `{"schema":1,"version":..., ...}`.
- Ön yüzde ayrı sayfa (`/sirketler` React yolu) ancak bundan sonra.

Testler: DTO için birim testi (alan sayıları, kuruş, bölge sırası), uç nokta için
`actix_web::test` ile 200/400 ve önbellek isabeti; Playwright ile sayfa açılışı.

### 3.3 Hangi koddan deploy (Öneri; kullanıcı onayı gerekir)

Sorunlar (hepsi **Doğrulandı**):
- Çalışma ağacı kirli ve başka bir ajan şu an orada derliyor; `COPY . .` yarım işi imaja
  koyar.
- `deploy.sh` o anki dalda commit + etiket atar ve **o dalı** iter. `feat/companies`'te
  çalışırsa `v0.17.5` etiketi master'da olmayan bir commit'e düşer; master'dan bir sonraki
  deploy yine `v0.17.5` üretmeye çalışır (bu repoda daha önce etiket çakışması yaşandı).
- `git push` `feat/companies`'in gönderilmemiş 5 commit'ini de gönderir.
- `deploy.sh` `git add` öncesinde sahnede (stage) ne varsa o commit'e katar.

Önerilen sıra:
1. Diğer ajanın işi bitip commit'lenene ya da şu anki `83256fd`'de kalmaya karar verilene
   kadar bekle. Rapor hangi commit'ten çıkacaksa testleri o commit'te yeşil olmalı.
2. Kullanıcıdan açık onayla `master`'ı `feat/companies`'in seçilen commit'ine
   **hızlı ileri sar** (master 0 commit geride; adil yarış dahil olmaz). Onay yoksa:
   ayrı bir `git worktree` içinde o commit'ten elle derle ve elle etiketle (`v0.18.0`).
3. Dockerfile değişikliğini (3.1) ayrı bir commit olarak ekle.
4. Temiz bir worktree'den deploy et (kirli ağaçtan değil).

### 3.4 Yerel doğrulama (deploy'dan önce)

```sh
# temiz ağaç
git worktree add ../mw-release <commit>
cd ../mw-release
nice -n 19 cargo test -p moneywar-companies -j 6
nice -n 19 cargo build --release -p moneywar-web -j 6
docker build -t moneywar:check .
docker run --rm -p 8080:8080 moneywar:check
curl -fsS localhost:8080/api/snapshot | head -c 200    # eski oyun yaşıyor mu
curl -fsS localhost:8080/sirketler/ | grep -c '<svg'    # rapor geldi mi
curl -sI  localhost:8080/sirketler/ | grep -i content-security-policy
```

Playwright (`web/` içinde kurulu) ile iki ekran görüntüsü: `/` (pano canlı akıyor) ve
`/sirketler/` (tarayıcı konsolunda CSP ihlali yok).

### 3.5 Deploy komutları (repoda kullanılan; bu belgede çalıştırılmadı)

```sh
./deploy.sh            # patch: v0.17.4 -> v0.17.5
./deploy.sh minor      # v0.18.0 (yeni sayfa için daha doğru)
```

`deploy.sh` yalnız imajı değiştirir. Hacim/kaynak değişikliği (4. bölümdeki disk) için ayrıca
`kubectl apply -f k8s/archive-pvc.yaml` ve değişmiş `k8s.yaml` gerekir.

Elle eşdeğeri (temiz worktree'de, `deploy.sh`'in git adımları olmadan):

```sh
docker build -t hub.umceko.com/byfeb/moneywar:0.18.0 .
docker push hub.umceko.com/byfeb/moneywar:0.18.0
kubectl set image deployment/moneywar moneywar=hub.umceko.com/byfeb/moneywar:0.18.0 -n feb
kubectl rollout status deployment/moneywar -n feb
```

(`latest` etiketine dokunmamak geri dönüşü kolaylaştırır.)

### 3.6 Geri alma

```sh
kubectl rollout undo deployment/moneywar -n feb
# ya da açık sürümle:
kubectl set image deployment/moneywar moneywar=hub.umceko.com/byfeb/moneywar:0.17.4 -n feb
kubectl rollout status deployment/moneywar -n feb
```

`latest` itildiyse onu da eski imaja geri etiketle (`docker tag ...:0.17.4 ...:latest` +
push), yoksa ileride `kubectl apply -f k8s.yaml` yeni imajı geri getirir. Her pod yeniden
başlangıcı canlı sezonu ve `emptyDir`'deki arşivi siler (deploy da, geri alma da).

---

## 4. Oyun kaydı veritabanı (D)

### 4.1 Hangi hamleler var (koddan)

| Grup | Kaynak | Olay türü |
|---|---|---|
| Firma alımı | `Purchase` (`src/purchase.rs:34-52`): firma, bölge, tesis, tür, seviye/toplam, defter değeri, fiyat, beklenen kazanç, geri ödeme | `firm.purchase` |
| Firma kurdurması | `Build` (`src/growth.rs:25-41`): seviye, iş yeri, bedel, kazanç, geri ödeme | `firm.build` |
| Yeniden kuruluş | `Refound` (`src/found.rs:52-75`): firma ya da bağımsız (`None`), seviye, iş yeri, tahmini satış/fiyat/iş/kâr, yapım, açılış kasası, bekleme | `firm.refound` / `independent.refound` |
| Firma ayı | `FirmReport` (`src/firm.rs:82-110`): açılış/kapanış kasası, seviye, kâr payı, yatırım, alım, fazlalık, sahibe giden | `firm.month` (durum satırı) |
| Kadro kararı | `CompanyReport.decision` (`src/plan.rs:20-45`): `steady`, `no_workers`, `waiting`, `hiring`, `cutting`, `no_materials`, `not_profitable`, `saving_cash`, `no_places`, `cutting_losses`, `cash_limit`, `idle`, `closed` + `jobs_before → jobs` | `facility.hire`, `facility.cut`, `facility.hold` (neden = karar), `facility.idle`, `facility.close` |
| Maaş kararı | `CompanyReport.pay_decision` (`src/pay.rs:25-41`): `Steady`, `Waiting`, `Raised`, `Lowered`, `LoweredForLosses`, `Restored`, `NotProfitable`, `ShortOfCash`, `PriceTooLow`, `AtLimit` + `wage`, `premium_bps` | `facility.pay_change` (Raised/Lowered/…/Restored), `facility.pay_hold` (neden) |
| Fiyat | `price → next_price`, `unit_cost` (`src/report.rs:37-40`) | `facility.price_change` |
| Büyüme/küçülme | `opened_places` + `opened_for`, `grant`, `returned` + `grant_firm`, `closed_places`, `scrapped` (`report.rs:52-76`) | `facility.grow`, `facility.grant_return`, `facility.shrink`, `facility.scrap` |
| Kuruluş parası | `founding` + `founding_firm` (`report.rs:61-62`) | `facility.founded` |
| Girdi alımı | `MaterialsReport` (`report.rs:81-104`): kullanılan, eksik, sipariş, alınan, ithal, ucuz, ithal bedeli, navlun, neden (`TradeReason`, `src/trade.rs:61-75`), hurda | `facility.materials` (eksik > 0 ise `facility.shortage`) |
| Ticaret | `Route` (`src/trade.rs:35-51`): mal, nereden, nereye, alan tesis, `cheap`/`shortage`, birim, fiyat, navlun | `trade.shipment` |
| Pazar | `MarketReport` (`report.rs:117-131`), `RegionReport.exported` | `market.month` (durum satırı) |
| Eşitlik | `Ties` (`report.rs:174-182`) | `ties` (yalnız sıfırdan farklıysa) |
| Sonra | dış ticaret (`docs/foreign-trade-plan.md`, commit'siz), devlet | `state.*`, `foreign.*` — şema değişmeden eklenir |

"Kapanma", "durma" ve "boşta" ayrı alan değil, kararın değişmesiyle görünür
(`decision` önceki ay `closed` değilken `closed` olunca `facility.close`). Bu yüzden olay
üretimi **önceki ayın kaydına** da bakar.

### 4.2 Saflık (Öneri)

- `moneywar-companies`'e saf bir modül: `src/events.rs`,
  `pub fn events(prev: Option<&MonthReport>, report: &MonthReport, names: &Names) -> Vec<Event>`.
  `Event` serileşebilir bir veri yapısıdır; dosya, ağ, saat yok. Oyun yine `step` ile
  ilerler; olaylar kayıttan türetilir, motor değişmez, kanonik iz (`trace.json`) etkilenmez.
- Yazıcı ayrı: web'de `src/eventlog.rs` (ya da ayrı ikili `company-events`). Kanal +
  tek yazıcı iş parçacığı; ay başına tek işlem (transaction). Yazma hatası oyunu durdurmaz,
  `tracing::warn` ile loglanır (arşivdeki davranışla aynı: `archive.rs`).
- Oyun deterministik olduğundan veritabanı **gerçeğin kaynağı değil, dizindir**: aynı
  (sürüm, senaryo karması, kural karması) yeniden oynatılınca aynı olaylar çıkar. Bu,
  saklama süresini ve yedek ihtiyacını küçültür; şemayı bozan bir değişiklikte tablo
  silinip yeniden üretilebilir.
- Test: aynı oyun iki kez → aynı olay listesi; her `Purchase/Build/Refound/Route` tam bir
  olaya karşılık gelir; kuruş toplamları `MonthReport` ile tutar (crate'in "hesaplı"
  ilkesi).

### 4.3 Şema (Öneri; SQLite ve Postgres'te aynı SQL)

```sql
CREATE TABLE games (
  game_id        INTEGER PRIMARY KEY,
  started_at     TEXT    NOT NULL,           -- yalnız yazıcı doldurur, oyun saati değil
  app_version    TEXT    NOT NULL,           -- Cargo sürümü + git commit
  scenario       TEXT    NOT NULL,           -- 'together', 'baseline', ...
  scenario_hash  TEXT    NOT NULL,           -- FNV-1a 64 (trace::fnv1a), senaryo JSON'u
  rules_hash     TEXT    NOT NULL,           -- kural JSON'u
  tie_seed       INTEGER,                    -- rules.firms.tie_seed
  months         INTEGER NOT NULL,
  trace_hash     TEXT,                       -- bitince kanonik iz karması
  status         TEXT    NOT NULL CHECK (status IN ('running','done','failed')),
  UNIQUE (app_version, scenario_hash, rules_hash, months)
);

CREATE TABLE events (
  game_id      INTEGER NOT NULL REFERENCES games(game_id),
  month        INTEGER NOT NULL,
  seq          INTEGER NOT NULL,             -- ay içinde sıra (olay üretim sırası)
  actor_kind   TEXT    NOT NULL,             -- 'firm','facility','independent','region','state','foreign'
  actor_id     INTEGER,                      -- firma no; tesiste NULL
  region       INTEGER,                      -- Region::index
  facility_kind INTEGER,                     -- Kind
  event_type   TEXT    NOT NULL,             -- 4.1'deki adlar
  reason       TEXT,                         -- Decision / PayDecision / TradeReason / RouteKind
  amount       INTEGER,                      -- kuruş (fiyat, bedel, maaş ...)
  units        INTEGER,                      -- iş, iş yeri, seviye, mal birimi
  before_value INTEGER,
  after_value  INTEGER,
  counterpart_region INTEGER,               -- ticarette diğer uç
  payload      TEXT    NOT NULL,             -- JSON: kaynak yapının tamamı
  PRIMARY KEY (game_id, month, seq)
) ;                                          -- SQLite'ta WITHOUT ROWID

-- her tesisin her ayı: "hiç olay yoksa ne durumdaydı" sorusu için
CREATE TABLE facility_months (
  game_id INTEGER NOT NULL, month INTEGER NOT NULL,
  region INTEGER NOT NULL, facility_kind INTEGER NOT NULL,
  decision TEXT NOT NULL, pay_decision TEXT NOT NULL,
  jobs INTEGER, staff INTEGER, wage INTEGER, price INTEGER, sold INTEGER,
  produced INTEGER, profit INTEGER, closing_cash INTEGER,
  PRIMARY KEY (game_id, region, facility_kind, month)
);

CREATE INDEX events_actor  ON events (game_id, actor_kind, actor_id, month);
CREATE INDEX events_place  ON events (game_id, region, facility_kind, month);
CREATE INDEX events_type   ON events (game_id, event_type, month);
```

Yalnız ekleme: `UPDATE`/`DELETE` yok (bir oyunun yeniden üretimi = eski `game_id`'yi
bırakıp yenisini yazmak; temizlik ayrı bir bakım işi). Para hep kuruş, `INTEGER`.

Okuma örnekleri:

```sql
-- 2 numaralı firmanın bütün hamleleri
SELECT month, event_type, region, facility_kind, amount, units, payload
FROM events WHERE game_id = ?1 AND actor_kind = 'firm' AND actor_id = 2
ORDER BY month, seq;

-- Ege'deki gıda tesisinin geçmişi (olaylar + aylık durum)
SELECT * FROM events          WHERE game_id=?1 AND region=1 AND facility_kind=0 ORDER BY month, seq;
SELECT * FROM facility_months WHERE game_id=?1 AND region=1 AND facility_kind=0 ORDER BY month;

-- bütün kapanışlar
SELECT month, region, facility_kind, before_value AS jobs_before, payload
FROM events WHERE game_id=?1 AND event_type='facility.close' ORDER BY month;
```

### 4.4 Hacim (Öneri; ölçülmedi, üst sınır hesabı)

Bugünkü oyun: 14 tesis, 5 firma, 7 bölge, 500 ay.

- `facility_months`: 14 × 500 = **7.000 satır/oyun**.
- `events`: tesis başına ayda en çok ~5 (kadro, maaş, fiyat, girdi, büyüme) → 70; ticaret
  yolu ayda en çok ~15; firma ayı 5; pazar 7; anlaşmalar seyrek → ayda **≤ ~100**,
  oyunda **≤ ~50.000** olay. Kararlı tesislerde fiyat/kadro her ay değişmez, gerçek sayı
  büyük olasılıkla bunun altında.
- Satır başına ~120 bayt sütun + ~200–400 bayt JSON + dizinler → oyun başına
  **~10–30 MB** üst sınır.
- `goods-chains-plan.md`'deki 21 malın hepsi gelirse tesis sayısı ~10 kat: oyun başına
  ~100–300 MB. O zaman `payload` yalnız anlaşmalar ve ticaret için tutulmalı, kararlı
  aylar için olay yazılmamalı (zaten yalnız değişiklik yazılıyor).
- Canlı vitrin 1. adımda sabit 7 bölüm → bir kerelik ~100–200 MB üst sınır; 1Gi disk yeter.

### 4.5 Hangi veritabanı (Öneri)

**SQLite, PVC üzerinde tek dosya** (`/app/data/games.sqlite`, WAL kipi), Rust tarafında
`rusqlite` (`bundled` özelliği; `rust:1.96-bookworm` C derleyicisini içerir).

Gerekçeler:
- Bugün hiçbir veritabanı yok (1.2); kümede Postgres olup olmadığı **bilinmiyor**.
  Postgres yeni bir servis, gizli bilgi (secret), ağ, göç ve yedek ister; gece gözetimsiz
  kurulacak iş değil.
- Tek kopya Deployment (`replicas: 1`), tek yazıcı, ekleme ağırlıklı yük: SQLite'ın tam
  alanı. Oyun yeniden üretilebilir olduğu için dosyanın kaybı veri kaybı değildir.
- Şema düz SQL; `docs/architecture.md:18`'deki Postgres kararına sonra geçmek tablo
  tanımlarını değiştirmez (`WITHOUT ROWID` ve tür adları dışında). Notlardaki altyapı
  sırası (önce Postgres, Redis/NATS yok) bozulmaz: kuyruk ya da önbellek eklenmiyor.
- Okuma: önce `kubectl cp` + `sqlite3` ile; sonra salt okunur `GET /api/companies/events`
  (parametreli sorgu, sayfalama, `game_id` + süzgeç).

Kubernetes değişikliği: `k8s/data-pvc.yaml` (ya da var olan `archive-pvc` genişletilir),
`k8s.yaml`'da `emptyDir` yerine PVC bağlanır **ve** `strategy: Recreate` eklenir
(RWO disk + varsayılan `RollingUpdate` = yeni pod eski pod bırakmadan diski bağlayamaz,
yayın takılır). Bu `deploy.sh`'in yapmadığı bir `kubectl apply` ister.

Sıra: önce 3.1 (vitrin, veritabanısız), sonra 4.2'deki saf `events` modülü + testleri,
sonra yerelde SQLite yazıcı + sorgular, en son PVC ve deploy.

---

## 5. Riskler ve gözetimsiz yapılmaması gerekenler (E)

| Risk | Neden | Ne yapılmalı |
|---|---|---|
| Yarım kod imaja girer | `COPY . .` + kirli ağaç, başka ajan derliyor | Temiz worktree, seçilmiş commit |
| Etiket/dal karmaşası | `deploy.sh` o dalda commit/etiket atar, dalı iter | Önce master'ı ileri sar (onayla) ya da elle etiket |
| Adil yarışın kaçması | Yalnız yanlış dal birleştirilirse | `fix/fair-race`'i birleştirme; `git merge-base` ile kontrol |
| Canlı sezon kaybı | Her pod başlangıcı belleği ve `emptyDir`'i siler | Kabul edilmiş bedel; kullanıcıya söyle |
| Pod CPU'su | 500m sınır; çalışma zamanında 500 aylık hesap tick'i geciktirebilir | 1. adımda hesap imaj yapılırken; 2. adımda semafor + önbellek |
| Bellek | `History` 500+ dünya tutar; 512Mi sınır | Pod'da `run` değil `step`; `History` tutma |
| Derleme süresi/yük | Docker derlemesi bütün çekirdekleri kullanır, diğer ajan da derliyor | Diğer ajan bitince; notlardaki tercih `nice 19`, ≤6 iş |
| `latest` sürüklenmesi | `k8s.yaml` `:latest` diyor | Geri almada `latest`'i de geri etiketle |
| RWO + RollingUpdate | Disk eklenince yayın takılabilir | `strategy: Recreate` aynı değişiklikte |
| CSP | Rapor sayfası `<script>` eklerse engellenir | Bugün yok; testte konsolu kontrol et |
| `POST /api/reset` açık | Bugünkü durum | Bu planın dışında; ayrı iş |

Gözetimsiz **yapılabilir**: 3.1'in kodu (Dockerfile + alt bilgi bağlantısı) ayrı dalda,
yerel derleme, yerel Docker duman testi, Playwright ekran görüntüleri; 4.2'nin saf
`events` modülü ve testleri (motoru değiştirmez).

Gözetimsiz **yapılmamalı**: commit'siz çalışma ağacından deploy; `master`'a birleştirme ya da
ileri sarma (açık onay yok); `deploy.sh`'i `feat/companies`'te çalıştırmak (etiket ve itme
yan etkileri); `k8s.yaml`/PVC/`strategy` değişikliğini `kubectl apply` ile uygulamak
(geri dönüşü hacimli, kimse izlemiyor); kümede Postgres kurmak; `fix/fair-race`'e dokunmak.
İmaj değiştiren bir deploy yapılacaksa: yerel duman testi geçmiş, geri alma komutu hazır,
ardından `/api/snapshot` ve `/sirketler/` canlıda kontrol edilmiş olmalı.

## 6. Küme erişimi olmadan bilinemeyenler

2026-12-04'te `kubectl` ile cevaplandı (1.2'deki düzeltme ve 8.1): imaj `0.18.0`; arşiv
PVC'si var ve bağlı (`local-path`, `best-storage` değil); tek düğüm `hw-0`; pod boşta ~6m
CPU, ~22Mi bellek. Depolama sınıflarını listeleme yetkisi yok (`feb-sa`). Postgres sorusu
açık ama artık gerekli değil (SQLite PVC'de).

---

## 7. Uygulanan (2026-12-04, gözetimsiz)

### 7.1 Olaylar (`crates/moneywar-companies/src/events.rs`)

`events(prev: Option<&MonthReport>, report: &MonthReport) -> Result<Vec<Event>, CompanyError>`:
saf, deterministik; dosya, ağ, saat ve karma tablosu sırası yok. Sıra: firmaların işleri
(alım, kurdurma, yeniden kuruluş; kayıttaki sırayla), bölge sırasıyla tesisler (bölgedeki
sırayla), yurt içi gönderiler, dış ticaret ve hazine, firmaların kâr payları. Motor
değişmedi; tek ek `MaterialsReport.good` (girdinin malı): iz biçimi alanları tek tek okur,
iki iz de aynı kaldı (gıda 100/100, ülke 20/20).

Plandan farklar: `payload` JSON sütunu yok (bütün alanlar sütunda); tesis kararı yapanı
`facility`; ilk ayda (karşılaştırılacak önceki ay yok) karar değişimi yazılmaz, kapalı
başlayan tesisler "kapandı" sayılmaz (başlangıç durumu `facility_months`'ta).

Sayı alanlarının anlamı türe göredir. `—` boş (NULL). Para kuruş.

| Tür | Yapan | Bölge / diğer uç | `reason` | `amount` | `units` | `price` | `extra` | `before` | `after` |
|---|---|---|---|---|---|---|---|---|---|
| `firm.purchase` | firma | tesisin bölgesi | — | ödenen fiyat (bağımsızlara) | alınan seviye | beklenen aylık kazanç | geri ödeme (ay) | defter değeri | tesisin bütün seviyeleri |
| `firm.build` | firma | tesisin bölgesi | — | yapım bedeli | iş yeri | beklenen kazanç | geri ödeme | — | seviye |
| `facility.refound` | firma ya da `independent` | tesisin bölgesi | — | getirilen para (yapım + açılış kasası) | iş yeri | beklenen fiyat | beklenen aylık kâr | kârlı görünen ay | seviye |
| `facility.founded` | firma ya da `independent` | — | — | kasaya giren kuruluş parası | — | — | — | — | — |
| `facility.grow` | parayı ödeyen firma ya da `independent` (tesisin kasası) | — | — | bu ay kullanılan yapım payı | açılan iş yeri | — | — | — | — |
| `firm.grant_return` | yapımı ödeyen firma | — | — | kullanılmayıp dönen | — | — | — | — | — |
| `facility.decision` / `.close` / `.idle` / `.input_limited` | tesis | — | yeni kadro kararı (`previous`: eski) | — | — | — | — | — | — |
| `facility.hire` / `.fire` | tesis | — | kadro kararı | işçi sayısı | iş farkı | — | — | önceki iş | yeni iş |
| `facility.stop` | tesis | — | kadro kararı (açık ama işsiz ve işçisiz kaldı) | — | — | — | — | — | — |
| `facility.pay_raise` / `.pay_cut` / `.pay_restore` | tesis | — | maaş kararı (`raised`, `lowered`, `lowered_for_losses`, `restored`) | yeni maaş | — | önceki maaş | — | önceki prim (bps) | yeni prim |
| `facility.price` | tesis | — | — | — | — | — | birim maliyet | bu ayın fiyatı | gelecek ayın fiyatı |
| `facility.shortage` | tesis (mal = girdi) | — | ticaret nedeni (`no_surplus`, `no_cash`, …) | — | yapılamayan çıktı | — | — | sipariş | alınan |
| `facility.shrink` | tesis | — | — | — | kapanan iş yeri | — | — | — | — |
| `facility.scrap` | tesis (mal = çıktı ya da girdi) | — | — | — | hurdaya çıkan | girdinin birim değeri | — | — | — |
| `facility.dividend` | tesis | — | — | kâr payı | — | — | — | aylık kâr | kapanış kasası |
| `facility.dividend_withheld` | tesis | — | `loss` (zarar/sıfır kâr; açık, kasalı tesis) | — | — | — | — | aylık kâr | kapanış kasası |
| `trade.shipment` | alan tesis | varış / çıkış | `cheap` / `shortage` | birim × (fiyat + taşıma) | birim | fiyat | birim taşıma | — | — |
| `foreign.import` / `.export` | `state` (ofis), `partner` = pazar | bölge / kapı | ithalatta `cheap` / `shortage` | ödenen gümrük | birim | fiyat | birim gümrük | birim deniz taşıması | birim iç taşıma |
| `state.treasury` | `state` | — | — | değişim | — | — | — | önceki hazine | yeni hazine |
| `firm.dividend` | firma | — | — | tesislerinden gelen kâr payı | seviyeleri | — | — | açılış kasası | kasada kalan |
| `firm.to_owner` | firma | — | — | sahibine giden | — | — | sınırı aşan fazla | — | kapanış kasası |

Testler (`src/events/tests.rs`, kısa ülke oyunu, 120 ay): her tür elle değiştirilmiş bir
kayıttan; her `Purchase`/`Build`/`Refound`/gönderi tam bir olay; defter: ay başına gönderi
birimleri = `Σ imported`, gönderi tutarları = `Σ (import_cost + freight)`, kâr payları =
`Σ payout`, firma payları = `Σ FirmReport.payouts`, gümrük = `import_tariffs +
export_tariffs`, hazine olayı = hazinenin farkı; aynı kayıtlar aynı liste; ilk ayda karar
değişimi yok.

### 7.2 Veritabanı (`crates/moneywar-companies-log`)

Ayrı crate; simülasyon crate'i `rusqlite`'tan habersiz. `rusqlite` 0.37 (`bundled`; 0.43
MSRV 1.89 istiyor, çalışma alanı MSRV'si 1.88), WAL, `synchronous = NORMAL`,
`foreign_keys = ON`, yalnız parametreli sorgu, ay başına tek işlem (olaylar + tesis
satırları). Yalnız ekleme; tek `UPDATE` oyun bitince `games.status`/`events`.

```sql
schema_version (version)                                   -- şimdi 1; farklıysa açılmaz
games (game_id PK, started_at, app_version, rules_set, rules_hash, has_firms, tie_seed,
       world, months, status CHECK running|done|failed, events)
kinds   (game_id, kind, facility, good)    PK (game_id, kind)     WITHOUT ROWID
markets (game_id, partner, name)           PK (game_id, partner)  WITHOUT ROWID
events  (game_id, month, seq, kind, actor, actor_id, region, other_region, facility, good,
         partner, reason, previous, amount, units, price, extra, value_before, value_after)
         PK (game_id, month, seq) WITHOUT ROWID
  INDEX events_kind  (game_id, kind, month)
  INDEX events_place (game_id, region, facility, month)
  INDEX events_actor (game_id, actor, actor_id, month)
facility_months (game_id, month, region, facility, levels, independent, places, jobs, staff,
                 wage, premium_bps, price, stock, produced, sold, sales, profit, payout,
                 cash, decision, pay_decision)
         PK (game_id, region, facility, month) WITHOUT ROWID
```

`started_at` yazıcının verdiği değerdir (ikili: Unix saniyesi; testler sabit metin);
saf kodda saat yok. `rules_hash` kural JSON'unun FNV-1a 64'ü; `world` toplum senaryosunun
ya da geliştirme dünyasının adı. `before`/`after` SQL anahtar kelimesi olduğu için sütunlar
`value_before`/`value_after`.

Testler (`tests/roundtrip.rs`): 36 aylık ülke oyunu geçici dosyaya yazılır, geri okunan
her satır saf listeyle alan alan aynı; süzgeçler (tür, ay aralığı, bölge, yapan, sınır);
aynı oyun iki boş dosyaya → beş tablo satır satır aynı; tesis geçmişi ay başına bir satır;
şema ikinci açılışta bozulmaz, başka sürüm reddedilir, kip `wal`.

### 7.3 Komutlar

```sh
# kayıt (varsayılan veritabanı target/companies/games.db; .db dosyaları git dışında)
nice -n 19 cargo run --release -j 6 -p moneywar-companies-log --bin company-log -- \
    record country --games 3 --months 500          # food | country; --db <yol>

L=target/release/company-log
$L summary                                          # oyunlar, tür başına sayılar
$L events --game 1 --kind firm.purchase --month 100..200
$L events --game 1 --region Ege --type "gıda tesisi" --limit 50
$L events --game 1 --actor firm:2                   # firm:F | independent | state | facility
$L facility --game 1 --region Ege --type "gıda tesisi" --month 120..131
```

Bölge numara (0–6) ya da Türkçe adıyla; tür numara ya da tesis/mal adıyla. `events`
varsayılan 200 satır gösterir, toplamı yazar (`--limit`).

### 7.4 Gerçek koşu (ülke, ilk 3 senaryo × 500 ay, firmalı)

17,5 s duvar saati (oyun başına ~5,8 s), en çok 18,8 MB bellek, dosya **88,0 MB** (olaylar
35,3 MB + dizinler 34,3 MB + tesis satırları 14,3 MB). 508.530 olay, 210.000 tesis satırı
(140 tesis × 500 ay × 3).

| Tür | Sayı | Tür | Sayı |
|---|---|---|---|
| `trade.shipment` | 256.878 | `firm.dividend` | 7.305 |
| `facility.dividend` | 158.575 | `firm.to_owner` | 7.305 |
| `foreign.import` | 31.473 | `firm.purchase` | 6.385 |
| `facility.price` | 11.925 | `facility.dividend_withheld` | 2.921 |
| `facility.decision` | 9.010 | `facility.fire` | 1.895 |
| `foreign.export` | 8.784 | `state.treasury` | 1.500 |
| `facility.hire` | 1.031 | `facility.pay_cut` | 842 |
| `facility.pay_restore` | 691 | `facility.grow` | 675 |
| `facility.pay_raise` | 611 | `firm.build` | 460 |
| `facility.shrink` | 223 | `facility.shortage` | 24 |
| `facility.input_limited` | 17 | | |

Bu üç oyunda hiç çıkmayanlar (yalnız birim testinde üretiliyor): `facility.refound`,
`facility.founded`, `facility.close`, `facility.idle`, `facility.stop`, `facility.scrap`,
`firm.grant_return`. Gönderiler ve tesis kâr payları olayların %82'si: 21 mallı oyunda
hacim büyürse ilk kısılacak yer bunlar (ör. kâr payını yalnız `facility_months`'ta tutmak).

### 7.5 Bilinen boşluklar

- Reddedilen alım/kurdurma teklifleri ve çözülemeyen eşitlikler (`Ties`) yazılmaz
  (hamle değil).
- Girdinin **yerel** alımı (aynı bölgenin üreticisinden) olay değil; yalnız bölgeler arası
  ve dış gönderiler olay. Miktar `facility_months`'ta da yok (`MaterialsReport.bought −
  imported − abroad` ile türetilebilir; yazılmadı).
- Bir tesisteki seviyelerin **firma başına** dağılımı yazılmıyor (`facility_months`'ta
  toplam ve bağımsız seviye var); `World.ledgers` ile eklenebilir.
- Maaşın karar olmadan, genel maaşla birlikte değişmesi olay değil (`facility_months.wage`).
- Hane pazarları (`MarketReport`), bölge kayıtları ve toplum (göç, eğitim) yazılmıyor.
- `games`'te senaryo karması yok: toplum `Scenario` serileşmiyor; kimlik = `app_version` +
  `rules_hash` + `world`. Krizli (olaylı) senaryolar `record`'da seçilemiyor (yalnız
  `trace` oyun listeleri, firmalı kurallar).
- Web'den okuma yok; dosya yerelde kalır, imaja girmez.

### 7.6 Canlı sayfa (3.1), deploy edilmedi

Gerçekler (2026-12-04):
- `git diff --stat master...HEAD -- crates/moneywar-web Dockerfile deploy.sh web` **boş**
  (bu işten önce): dalın web uygulaması canlıdakiyle aynı koddan.
- Canlı: `curl -sI https://moneywar.byfeb.com` → 200, `last-modified: Tue, 28 Jul 2026
  22:59:07 GMT` (index.html), CSP plandaki gibi. Son etiket `v0.17.4` (`2a11d19`,
  2026-07-29), `Cargo.toml` sürümü 0.17.4. Kümedeki imaj etiketi doğrulanmadı (kubectl
  çalıştırılmadı); tarih v0.17.4 ile uyumlu.

Yapılan:
- `company-report site <dizin>`: ülke sayfası `index.html` (başlık "Şirket oyunu: ülke
  senaryosu"), gıda sayfası `gida.html` ("Şirket oyunu: gıda senaryosu"); en üstte canlı
  oyuna ve iki sayfaya mutlak bağlantılar (`/`, `/sirketler/`, `/sirketler/gida.html`).
  Betik ve dış kaynak yok.
- `Dockerfile`: 1. aşamada `cargo run --release -p moneywar-companies --bin company-report
  -- site /app/target/companies/sirketler`, 3. aşamada `web/dist/sirketler`'e kopya.
  `moneywar-web` kodu değişmedi: `Files::new("/", web/dist).index_file("index.html")` alt
  dizinin `index.html`'ini zaten veriyor.

Yerel doğrulama (commit `f9b6815`'in temiz worktree'sinden; `nice -n 19 podman build
--env CARGO_BUILD_JOBS=6`, 3 dk 26 s; rootless podman'da `--cpuset-cpus` çalışmıyor):
imaj 98,5 MB (sayfalar 2,8 MB; öncesi tahminen ~95,7 MB, ayrıca ölçülmedi). Kapsayıcıda:
`/` 200 "MoneyWar — Canlı Ekonomi Borsası"; `/sirketler/` 200 (1,87 MB) "Şirket oyunu: ülke
senaryosu"; `/sirketler` (eğik çizgisiz) de 200 aynı sayfa; `/sirketler/gida.html` 200
(0,97 MB) "Şirket oyunu: gıda senaryosu"; `/api/snapshot` 200 (sezon 1, tick ilerliyor);
sayfada `<script>` yok, CSP başlığı aynı. Tarayıcıda açılıp konsol denetlenmedi.

Deploy edilirse ne olur (çalıştırılmadı):
1. Temiz worktree'de (bu daldaki commit'ten) `./deploy.sh minor` ya da 3.5'teki elle
   eşdeğeri. `deploy.sh` bulunduğu dalda sürümü artırıp commit + `vX.Y.Z` etiketi atar,
   `docker build` + iki etiket (`X.Y.Z`, `latest`) iter, `kubectl set image` +
   `rollout restart` + `rollout status`, en sonda dalı ve etiketleri iter.
2. **Silinenler:** pod yeniden başladığı için canlı sezonun bellekteki bütün durumu (tick,
   firmalar, defter halka tamponları, seri), `/app/debug` `emptyDir`'indeki
   `economy.log` ve sezon arşivleri (`/app/debug/seasons`). Yeni sezon `MONEYWAR_SEED`
   ile baştan başlar. Kalıcı disk yok, veritabanı yok.
3. Kalanlar: kod davranışı aynı (web kodu değişmedi); eklenen yalnız `/sirketler/`.
4. Geri alma 3.6'daki gibi.

---

## 8. Oyun kaydı canlıda (2026-12-04, sahibin onayıyla)

İstek: oyun kaydı veritabanı canlı sitede kalıcı olsun; her hamle izlenebilsin.

### 8.1 Küme gerçekleri (`kubectl`, salt okunur)

- Deployment `feb/moneywar`: imaj `hub.umceko.com/byfeb/moneywar:0.18.0`, `replicas: 1`,
  strateji `RollingUpdate` (25%/25%), sınırlar 500m CPU / 512Mi, istek 50m / 128Mi.
- Birimler: `/app/debug` `emptyDir`; `/app/archive` → PVC `moneywar-archive-pvc-local`
  (`local-path`, RWO, 1Gi, düğüm `hw-0`), `MONEYWAR_ARCHIVE=/app/archive/seasons`.
  Repodaki `k8s.yaml` bunları içermiyordu (elle değiştirilmiş); düzeltildi.
- Tek düğüm (`hw-0`, bütün pod'lar orada). `local-path` RWO disk düğüme bağlı; iki pod
  aynı düğümde aynı diski bağlayabildiği için `RollingUpdate` bugüne dek çalıştı (155
  sürüm). Boşta pod ~6m CPU, ~22Mi.
- Kümede eski bir `moneywar-archive-pvc` ve `ContainerStatusUnknown` durumda eski bir pod
  (`moneywar-658ccf4bc8-prg69`) var; dokunulmadı.

### 8.2 Karar: yeni disk yok, var olan kalıcı disk

Veritabanı `/app/archive/companies/games.db` (aynı PVC). Küme nesnesi eklenmedi ve
değiştirilmedi; `Recreate`'e geçilmedi (gerekmiyor, bkz. 8.1). İki pod'un aynı anda kayıt
yazmasını uygulama önler: kayıt yan dosyada (`games.db.recorder-lock`) `BEGIN EXCLUSIVE`
kilidi tutar; kilidi işletim sistemi tutar, süreç ölünce bırakılır. Kilit alındığında
`running` kalmış oyun ölü bir sürecindir, silinir. **Düğüm eklenirse** `local-path` disk
pod'u `hw-0`'a bağlar; o zaman da çalışır ama `Recreate` daha doğru olur.

### 8.3 Ne yapıldı

- `moneywar-companies-log`:
  - `live.rs`: `RecorderLock`, `LivePlan` (varsayılan ülke, 3 oyun × 500 ay, bu sürüm +
    en yeni 2 eski sürüm), `record_missing` (bakım + eksik oyunlar; zaten kayıtlı olanı
    yeniden kaydetmez).
  - `keep.rs`: saf `removals` kararı: bitmemiş (`running`/`failed`), bu sürümde istenmeyen
    (başka kural karması, ay sayısı, dünya) ya da yinelenen oyun ve saklanan sürümler
    dışındakiler silinir. `Log::remove_game` (tek işlem), `Log::checkpoint` (WAL kısaltılır).
  - `params.rs`: süzgeç değerlerinin sınırlı ayrıştırılması (bölge, yapan, olay türü
    yalnız `EventKind::ALL`'dan, ay 0–100.000, sayılar, metin ≤64 bayt); CLI ve web aynı.
  - `read.rs`: `open_read_only` (salt okunur bayrak + `query_only` + şema denetimi; dosya
    kurmaz), `offset`, tesis geçmişinde ay aralığı SQL'de, `game`, `kinds`, `markets`,
    `firms`.
  - `record_game_with`: her aydan sonra çağrılan kanca (işlemci payı için).
- `moneywar-web` (`src/companies/`):
  - Ortam değişkeni `COMPANY_LOG_DB`: yol ya da `off`. Yoksa `/app/archive` varsa
    `/app/archive/companies/games.db`, yoksa kapalı.
  - Kaydedici kendi iş parçacığında (actix/tokio dışında), açılışı bekletmez. Her aydan
    sonra ayın iş süresinin 3 katı uyur: bir çekirdeğin en çok %25'i. Yol yazılamazsa tek
    `ERROR` satırı, durum `failed`, site çalışır.
  - Uç noktalar (`/api/companies/` kapsamı, bozuk sorgu metni de JSON hata):
    - `GET games` → `{"recorder":{"state":"disabled|waiting|recording|ready|failed"},"games":[…]}`
    - `GET summary?game=` → oyun, bölgeler, türler, pazarlar, firmalar, tür başına sayı
    - `GET events?game=&kind=&region=&actor=&type=&from=&to=&limit=&offset=` →
      `{"total","limit","offset","events":[…]}`; `limit` varsayılan 100, en çok 500;
      `offset` en çok 1.000.000
    - `GET facility?game=&region=&type=&from=&to=` → ay ay satırlar
    - Hatalar `{"error": "..."}`: 400 (değer), 404 (oyun yok), 503 (kapalı, henüz yok,
      meşgul), 500 (ayrıntı yalnız sunucu log'unda). SQLite işi `web::block` içinde, aynı
      anda en çok 4 sorgu (5 s bekleme, sonra 503).
- Görüntüleyici `web/public/sirketler/kayit.html` + `kayit.js` (Vite `public/` → `dist`):
  oyun seçimi, süzgeçler, 100'lük sayfalar, tesis geçmişi; süzgeçler adres çubuğunda.
  Betik ayrı dosya (CSP `script-src 'self'`), DOM'a yalnız `textContent`/`option.text`.
  İki rapor sayfasının üst bağlantılarına "Oyun kaydı" eklendi (`company_report.rs`).

### 8.4 Güvenlik denetimi (yeni uç noktalar)

- Enjeksiyon: bütün değerler bağlanır; SQL'e eklenen metinler yalnız sabit parçalar
  (`EventFilter::clause` terimleri, `remove_game` tablo adları). Testte `1 OR 1=1`,
  `x' OR '1'='1` → 400.
- Sınırsız sorgu: `limit`/`offset`/ay sınırlı, her sorgu bir oyunla sınırlı (`game`
  zorunlu); oyun sayısı budamayla ≤ ~9; tesis geçmişi ≤ oyunun ayı. Yerelde en ağır
  süzgeç (tür + sayım) ~13–18 ms.
- Yol: veritabanı yolu yalnız ortam değişkeninden; istekten yol alınmaz. Okuma dosya
  kurmaz (testte doğrulandı).
- Hata sızıntısı: yanıtlarda yol ve SQL yok (test her gövdede `SELECT` ve `/tmp` arar).
- Yazma: salt okunur bağlantıda `DELETE` hata verir (test).
- XSS: JSON yanıt + `nosniff`; sayfada `innerHTML` yok.
- **Boşluk:** IP başına hız sınırı yok; uygulamada hazır kalıp yok. Yalnız eşzamanlı
  sorgu sınırı (4) var. Gerekirse gateway'de ya da `actix-governor` ile eklenmeli.

### 8.5 Yerel doğrulama (podman, `--cpus 0.5 --memory 512m`, `/app/archive` = yerel dizin)

İmaj 4 dk 9 s, 102 MB. Kayıt 3 oyun × 500 ay: **29 s** (yarıda öldürülüp yeniden
başlatılınca 34 s), 508.530 olay (7.4 ile aynı), dosya 88 MB, WAL sonda 0. Kayıt
sırasında CPU sabit ~%25 (tek çekirdek), bellek 64→103 MB; bu yerel dizin `tmpfs`
olduğundan dosyanın kendisi kapsayıcı belleğine sayılıyor; yeniden başlatmadan sonra
boşta 6 MB, ~%1 CPU. Yeniden başlatma: `kept=3 recorded=0`, dosya karması aynı. Yarıda
öldürme: `removed=1 recorded=3`. Yazılamayan yol: tek `ERROR`, site 200, `games` → `failed`.
Tarayıcıda (375 px): oyunlar, süzgeçler, sayfalama (`101–200`), tesis geçmişi (500 ay)
çalışıyor, sayfa yatay taşmıyor, konsolda CSP ihlali yok (yalnız favicon 404'ü vardı,
bağlantı eklendi).

### 8.6 Geri alma

- İmaj: `kubectl -n feb set image deployment/moneywar moneywar=hub.umceko.com/byfeb/moneywar:0.18.0`
  + `rollout status` (`latest` de itildiyse 3.6'daki gibi geri etiketle).
- Veritabanı: eski imaj dosyaya dokunmaz. Silmek için
  `kubectl -n feb exec deploy/moneywar -- rm -rf /app/archive/companies`.
- Kaydı kapatmak (imajı değiştirmeden): `kubectl -n feb set env deployment/moneywar COMPANY_LOG_DB=off`.
- PVC değişmedi; geri alınacak küme nesnesi yok.

## 9. Oyun artık ülke senaryosu (2026-12-04, sahibin kararı)

- `company-report` argümansız çalışınca ülke sayfasını (`target/companies/country.html`)
  yazar; `food` argümanıyla gıda sayfası (`report.html`) eskisi gibi yazılır. Sitenin
  `index.html`'i zaten ülkeydi (7.6), değişmedi.
- Canlı kayıt (`LivePlan`) zaten ülke senaryosunu kayıt ediyordu (8.3). `company-log record`
  senaryoyu argümansız kabul etmez (`food | country` zorunlu); bu yüzden orada seçilecek
  bir varsayılan yok, değişmedi.
- Gıda senaryosu ve 100 oyunluk izi (`worlds/trace.json`) regresyon tabanı olarak
  değişmeden kalır; `company-trace check` iki takımı da denetler.
