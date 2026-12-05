# Bölge haritası planı

Durum: 1. aşama ve ay kaydırıcısı (2. aşama) uygulandı, 3. aşamanın bağlantısı da var
(2026-12-04; ayrıntı en altta "Uygulanan"). Araştırma ve prototip aşağıda olduğu gibi duruyor.

Amaç: şirket oyununun yedi bölgesini gerçek Türkiye haritası üstünde göstermek.
Bölgeye tıklayınca o bölgenin sayıları görünür. Oyun henüz oynanmıyor, sayfa yalnız izlemek için.

## 1. Harita verisi ve lisans

### Seçilen: Natural Earth, 1:10m il sınırları (admin-1)

- Dosya: `https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_1_states_provinces.geojson`
  (sürüm 5.2.0-pre; bütün dünya, 40,7 MB). Türkiye'nin 81 ili içinde, `adm0_a3 = "TUR"`, il kodu `iso_3166_2` (TR-01 … TR-81), Türkçe ad `name_tr`.
- Komşu ülkeler için aynı yerden `ne_10m_admin_0_countries.geojson` (13,3 MB).
- Lisans: **kamu malı** (public domain). Ticari kullanım, değiştirme, yayınlama serbest; atıf zorunlu değil.
- Sayfada yine de kısa bir kaynak satırı gösterelim:
  > Sınırlar: Natural Earth (kamu malı). Bölgeler il sınırlarından birleştirildi.
- Doğruluk: 1:10 milyon ölçek. 1000 piksel genişlikte kıyılar, adalar (Gökçeada, Bozcaada, Ege adaları) ve il sınırları düzgün görünüyor. Bir ilin içini göstermeye yetmez, bize gerek yok.

### Bakılan diğer kaynaklar

| Kaynak | Lisans | Neden seçilmedi |
|---|---|---|
| geoBoundaries `gbOpen/TUR/ADM1` (`https://www.geoboundaries.org/api/current/gbOpen/TUR/ADM1/`) | Kendi kaydında "CC BY-SA 2.0", kaynağı OpenStreetMap | Daha ayrıntılı ama "aynı lisansla paylaş" şartı var; atıf zorunlu. Bize ayrıntı fazla. |
| OpenStreetMap (doğrudan) | ODbL | Atıf + veri tabanı için aynı lisans şartı; dışa aktarma ve temizleme işi büyük. |
| GADM 4.1 | Yalnız ticari olmayan kullanım | Açık sitede yeniden dağıtım için uygun değil. |
| Wikimedia Commons'taki hazır bölge SVG'leri | Çoğu CC BY-SA, tek tek farklı | Elle çizilmiş olanların doğruluğu belirsiz; tek tek lisansa bakmak gerekir. Tek tek denetlenmedi. |

### Önemli not: bölgeler gerçekte il sınırına uymaz

Yedi coğrafi bölge 1941'de doğal sınırlara göre çizildi; bölge sınırına yakın birçok ilin bir kısmı komşu bölgede kalır. Hangi ilin ne kadarının nerede kaldığı bu çalışmada tek tek denetlenmedi. Resmî istatistikler, okul kitapları ve haritaların çoğu **il bazlı** atamayı kullanır: her il, toprağının çoğunun kaldığı bölgeye sayılır. Biz de bunu kullandık. Sınırlar "ilçe ilçe gerçek" değil, "il il yaygın kabul"dür. Sayfadaki kaynak satırı bunu söyler.

## 2. İl → bölge tablosu (81 il)

Oyundaki kimlikler `country.json` ile aynı: `marmara`, `ege`, `akdeniz`, `ic_anadolu`, `karadeniz`, `dogu_anadolu`, `guneydogu_anadolu`.

| Bölge | İl sayısı | İller (plaka) |
|---|---|---|
| Marmara | 11 | Edirne 22, Kırklareli 39, Tekirdağ 59, İstanbul 34, Kocaeli 41, Yalova 77, Sakarya 54, Bilecik 11, Bursa 16, Balıkesir 10, Çanakkale 17 |
| Ege | 8 | İzmir 35, Manisa 45, Aydın 09, Denizli 20, Muğla 48, Afyonkarahisar 03, Kütahya 43, Uşak 64 |
| Akdeniz | 8 | Antalya 07, Isparta 32, Burdur 15, Mersin 33, Adana 01, Hatay 31, Osmaniye 80, Kahramanmaraş 46 |
| İç Anadolu | 13 | Ankara 06, Konya 42, Kayseri 38, Eskişehir 26, Sivas 58, Kırıkkale 71, Aksaray 68, Karaman 70, Kırşehir 40, Niğde 51, Nevşehir 50, Yozgat 66, Çankırı 18 |
| Karadeniz | 18 | Bolu 14, Düzce 81, Zonguldak 67, Karabük 78, Bartın 74, Kastamonu 37, Sinop 57, Çorum 19, Amasya 05, Samsun 55, Tokat 60, Ordu 52, Giresun 28, Gümüşhane 29, Trabzon 61, Bayburt 69, Rize 53, Artvin 08 |
| Doğu Anadolu | 14 | Erzurum 25, Erzincan 24, Kars 36, Ağrı 04, Ardahan 75, Iğdır 76, Malatya 44, Elazığ 23, Tunceli 62, Bingöl 12, Muş 49, Bitlis 13, Van 65, Hakkâri 30 |
| Güneydoğu Anadolu | 9 | Gaziantep 27, Adıyaman 02, Kilis 79, Şanlıurfa 63, Diyarbakır 21, Mardin 47, Batman 72, Siirt 56, Şırnak 73 |

Toplam 81. Makinece okunan hâli: `tools/map/regions.csv` (önerilen yer, bkz. 3).

## 3. Harita nasıl üretildi (yeniden üretmek için)

Gerekenler: `python3` (yalnız standart kütüphane) ve `node` + `npx` (mapshaper 0.6.102'yi npm'den indirir). Sistem paketi gerekmez; GDAL/shapely kullanılmadı.

Önerilen yer: araçlar `tools/map/` altına, üretilen SVG `crates/moneywar-companies/assets/turkiye-bolgeler.svg` olarak repoya girsin (60 KB, sıkıştırılmış 16 KB). İndirilen 54 MB'lık veri repoya girmez; gerekince yeniden indirilir.

```sh
# 1) Veriyi indir (her dosya kendi boş klasörüne; güvenilmeyen veri)
mkdir -p /tmp/ne && cd /tmp/ne
curl -L -o admin1.geojson https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_1_states_provinces.geojson
curl -L -o admin0.geojson https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_0_countries.geojson

# 2) Üret
tools/map/build.sh /tmp/ne /tmp/map-out
cp /tmp/map-out/turkiye-bolgeler.svg crates/moneywar-companies/assets/
```

`build.sh` adımları:

1. `extract_tr.py`: dünya dosyasından 81 ili ayırır, yalnız `name_tr` ve `iso_3166_2` kalır.
2. mapshaper: komşu ülkeleri çerçeveye kırpar; Kıbrıs'ın parçalarını tek ada yapar (adada iç çizgi ve ad yok).
3. mapshaper, tek çalıştırmada:
   - izdüşüm: Lambert konik (`+proj=lcc +lat_1=36.5 +lat_2=41.5 +lat_0=39 +lon_0=35`), Türkiye düz ve doğru oranlı görünür;
   - `regions.csv` ile il → bölge eşleme (`-join`);
   - sadeleştirme `-simplify 18% weighted keep-shapes`, 4 km²'den küçük adacıklar atılır;
   - katmanlar: 7 bölge (`-dissolve region`), il iç çizgileri (`-innerlines`), bölge iç çizgileri, kıyı ve kara sınırı, bölge etiket noktaları (`-points inner`), şehirler;
   - çerçeve Türkiye'nin kapladığı alan + kenar payı (`-rectangle … fit-extent=frame`), genişlik 1000 birim.
4. `clean_svg.py`: ham SVG'yi sayfaya gömülecek temiz SVG'ye çevirir. Renk yok, yalnız sınıflar var (renkler CSS'ten gelir). Her bölge `<a href="#bolge-<kimlik>" data-region="<kimlik>">` içinde, böylece betik olmadan da tıklanır ve klavyeyle (Tab, Enter) seçilir. Deniz, komşu ve şehir adları ile etiket kaydırmaları bu dosyada elle ayarlı.

Çıktı: `viewBox="0 0 1000 448"`, 60 KB. İçinde: deniz taraması, komşular, 7 bölge, il çizgileri (ince), bölge sınırları (kesikli), kıyı, 14 büyük şehir, deniz ve komşu adları, bölge adları (dar ekran için kısa adlarıyla).

## 4. Sayfa nerede durmalı

**Öneri: yeni sayfa `/sirketler/harita.html`, `company-report site` üretir.** Diğer iki sayfa (`index.html`, `gida.html`) gibi imaj yapılırken bir kez yazılır.

- SVG, Rust'ta `include_str!("../assets/turkiye-bolgeler.svg")` ile sayfanın içine gömülür (ayrı dosya olarak `<img>` ile verilirse tıklanamaz ve CSS ile boyanamaz).
- CSS ve JS ayrı dosya: `web/public/sirketler/harita.css`, `web/public/sirketler/harita.js` (`kayit.js` ile aynı yol; Vite `public/` klasörünü `dist/`e kopyalar, Dockerfile üretilen sayfaları aynı klasöre ekler).
- Bölge sayıları sayfaya **gömülü JSON** olarak girer: `<script type="application/json" id="harita-veri">…</script>`.

Neden gömülü JSON, neden API değil:

- CSP `script-src 'self'`: satır içi *çalışan* betik yasak, ama `type="application/json"` bloğu çalıştırılmaz, yalnız `textContent` ile okunur. CSP buna karışmaz. JS kodu ayrı dosyada (`'self'`) olduğu için kural tutar. `style-src 'unsafe-inline'` zaten açık; renk için `style` özelliği de sorun değil.
- Sayfa, öbür `/sirketler/` sayfaları gibi tek bir simülasyon geçmişinden (`History`) çıkıyor. Bu geçmiş imaj yapılırken elimizde; API'nin okuduğu kayıt veritabanında ise nüfus, işsizlik, refah gibi toplum sayıları yok (`facility_months` yalnız tesis satırları).
- Veri tutarlı kalır: harita ile sayfadaki sayılar aynı koşudan gelir; canlı sunucuya ek yük ve hata yolu yok.
- `connect-src 'self'` sayesinde API'ye geçmek sonra da mümkün (3. aşama ve kayıtlı oyunlar için).

Boyut: prototipteki örnek veri 25 anlık görüntüyle 247 KB (gzip'le 32 KB). Gerçek sayfada 500 ay için 12 ayda bir görüntü (42 tane) yaklaşık 400 KB olur. Sunucuda sıkıştırma yok (`Compress` kullanılmıyor), o yüzden 1. aşamada yalnız son ay, 2. aşamada 12 ayda bir görüntü önerilir.

## 5. Bölge başına ilk gösterilecek sayılar

Paneldeki sıra (prototipte böyle):

1. Nüfus (`State::region(r).total()`), işsizlik % (`labor(r).unemployment_bps()`), refah 0–100 (`wellbeing(r)`).
2. Ortalama maaş (`RegionReport::average_wage`), sepet (`RegionReport::basket`).
3. Gıda stoğu: gıda tesisinin ay sonu stoğu ve kaç aylık satışa yettiği.
4. Tesisler tablosu: tesis adı (`Names::facility`), seviye, çalışan / iş (`staff` / `jobs`), fiyat (`price`), kâr (`profit`).
5. En büyük sahipler: firmaların bölgedeki seviye toplamı + bağımsız seviyeler (`render_owners`'daki `Holdings` hesabı).
6. Ticaret: başka bölgelere satılan (`RegionReport::exported`), yurt dışına satılan (`exported_abroad`), ithalat (`ForeignReport::routes`, `direction = Import`, `region = r`).

Haritadaki renk (koroplet) seçenekleri: nüfus, işsizlik, refah, ortalama maaş, gıda stoğu (ay), toplam tesis seviyesi. Renk sınıfları bütün ayların en küçük ve en büyük değerine göre 5 eşit aralık, böylece ay kaydırılınca lejant değişmez.

## 6. Yapım aşamaları

1. **Durağan harita + liste, son ay.** `company-report site` `harita.html` yazar. SVG gömülü, bölgeler Rust tarafında son aya göre renklenir (`data-class`). Her bölge için panel HTML'i Rust'ta yazılır (`<section id="bolge-marmara">` …); CSS `:target` ile tıklanan bölgenin paneli görünür. **Bu aşamada JS gerekmez.** Altta yedi bölgenin sıralı listesi.
2. **Ay kaydırıcısı ve renk seçimi.** Gömülü JSON'a 12 ayda bir görüntü eklenir; `harita.js` paneli ve renkleri JSON'dan çizer (prototipteki kod). JS yoksa 1. aşamadaki son ay görünümü kalır.
3. **Bölgeden olaylara bağlantı.** Panelde "Bu bölgenin olayları" bağlantısı: `/sirketler/kayit.html?bolge=<numara>` (kayıt görüntüleyicisi ve `/api/companies/events` bölgeye göre süzmeyi desteklemeli; olay tablosunda `region` sütunu zaten var).

## 7. Rust tarafına eklenecekler

- `crates/moneywar-companies/assets/turkiye-bolgeler.svg` (üretilmiş, repoda).
- `html.rs` yanına yeni modül, örneğin `map.rs`:
  - `RegionSummary` (serde ile JSON'a yazılan küçük yapı: yukarıdaki alanlar; para kuruş, oranlar baz puan);
  - `summaries(history, control, names, month) -> [RegionSummary; Region::COUNT]`;
  - `render_map_page(section) -> String`: SVG'yi gömer, `data-class` değerlerini yazar, 1. aşamada panelleri HTML olarak, 2. aşamada JSON bloğunu ekler. JSON metnindeki `</` dizisi `<\/` yapılmalı ki blok erken kapanmasın.
- `company_report.rs`: `generate_site` sayfa listesine `("harita.html", "Şirket oyunu: bölge haritası", …)`; `SITE_NAV`'a "Harita" bağlantısı.
- SVG'deki bölge kimlikleri ile `Region` adlarını eşleyen bir test (7 kimlik, 7 bölge; eksik ya da fazla yok) ve sayfanın gömülü metni kaçırdığını denetleyen test (`html.rs`'teki `text_cannot_break_out_of_html` gibi).
- Web tarafı: `web/public/sirketler/harita.css` ve `harita.js`. Sunucu kodu ve CSP değişmez.

## 8. Açık sorular (öneriyle)

1. **Haritada hangi senaryo?** Öneri: ülke senaryosu, firmalı koşu (`index.html`'in ilk bölümü). Petrol şoku bölümü yalnız iki bölgeyi gösteriyor, haritaya uymuyor.
2. **Açılışta renk hangi sayıya göre?** Öneri: işsizlik. Ekonominin sağlığını tek bakışta en iyi o anlatıyor; nüfus zaten neredeyse sabit sırada.
3. **İl bazlı bölge sınırı yeterli mi?** Öneri: evet. Gerçeğe en yakın ve yaygın olanı bu; ilçe bazlı bölmek için ayrı ve lisansı daha sıkı veri gerekir.
4. **Komşu ülke adları ve şehirler kalsın mı?** Öneri: kalsın, soluk ve küçük. Kıbrıs adası adsız ve iç çizgisiz (prototipte böyle). Dar ekranda (375 px) şehir ve komşu adları gizleniyor, bölge adları kısalıyor.

## Dosyalar (geçici çalışma klasörü, repoda değil)

Kök: `/tmp/claude-1000/s/469475161180/scratchpad/map/`

- `out/turkiye-bolgeler.svg`: üretilen harita.
- `tools/`: `build.sh`, `extract_tr.py`, `clean_svg.py`, `regions.csv`, `cities.geojson`, `gen_sample.py` (örnek veri), `assemble.py` (prototip sayfasını birleştirir).
- `proto/index.html` (+ `harita.css`, `harita.js`, `data.json`): bağımsız prototip, dış kaynak yok. Veri **örnek**, gerçek oyun çıktısı değil; alan adları `MonthReport`'tan.
- `shots/`: 1440 ve 375 piksel ekran görüntüleri, klavye odak görüntüsü.

## Uygulanan (2026-12-04)

- Harita `crates/moneywar-companies/assets/turkiye-bolgeler.svg` (prototiptekinin aynısı),
  araçlar `crates/moneywar-companies/assets/map-tools/` (`build.sh`, `extract_tr.py`,
  `clean_svg.py`, `regions.csv`, `cities.geojson`, Türkçe `README.md`). Plandaki
  `tools/map/` yerine burası seçildi. `gen_sample.py` ve `assemble.py` alınmadı (örnek veri).
- `src/map.rs`: `map_data`, `summaries`, `snapshot_months`; `src/map/page.rs`:
  `render_map_page(history, names, senaryo)`. Veri ülke senaryosunun firmalı oyunundan
  (`together` + `country.json`, 500 ay; ülke sayfasının ilk bölümüyle aynı `History`).
- Anlık görüntü 12 ayda bir + son ay (12, 24, …, 492, 500: 42 tane). Tesis satırları JSON'da
  dizi (`facility_fields`), sayfa ~400 KB (gzip ~76 KB); kaydırıcı bu yüzden 1. aşamayla
  birlikte geldi.
- Betiksiz: SVG bölgeleri ve sıralı listedeki bölgeler `#bolge-<kimlik>` bağlantısı;
  her bölgenin son ay paneli Rust'ta yazılır, CSS `:target` ile açılır; renk işsizlik.
  Betikle (`web/public/sirketler/harita.js`): renk seçimi, ay kaydırıcısı, panel JSON'dan.
- Panelde "Bu bölgenin olayları" → `/sirketler/kayit.html?region=<numara>` (kayıt
  görüntüleyicisinin okuduğu süzgeç adı; numara `Region::ALL` sırası). Kayıttaki oyunlar
  haritanın oyunuyla aynı değildir (kayıt `LivePlan`'ın oyunlarıdır).
- Sayılar (hepsi simülasyondan): nüfus, işsizlik, refah (`State`); ortalama maaş, sepet,
  bölgeler arası satış (`RegionReport`); tesisin seviyesi (`Holdings::total`), çalışan / iş,
  fiyat, aylık kâr (`CompanyReport`); gıda tesisinin ay sonu stoğu (`Company::stock`) ve
  ayın satışına göre kaç ay yettiği; sahipler (`Holdings::holders` +
  `independent_levels`, bölgedeki bütün tesislerin toplamı); yurt dışına satış ve ithalat
  (`ForeignReport::routes`, mal × pazar). Listeler en büyük 5 kalem + toplam.
- Prototipten düşen ya da değişen: bölgeler arası satışta varış bölgesi yok (yalnız mal;
  `RegionReport::exported` mal başına); tesis seviyesinin yanındaki çubuk işaretleri
  (en çok 10) kalktı, gerçek seviyeler 18–121 olduğundan hepsi dolu görünüyordu.
- Renk ölçeği (5. bölümdeki kuraldan sapma): bütün anlık görüntülerin değerlerinden
  **eşit sayılı** beş sınıf (beşte birlikler), eşit aralık değil. Eşit aralıkta ilk
  yılların yüksek işsizliği (%17,7'ye kadar) yüzünden son ayda yedi bölgenin hepsi aynı
  sınıfa düşüyordu. Ölçek yine bütün aylardan, lejant kaydırınca değişmez; aynı sınır
  bir kez sayılır (gıda stoğu gibi dar aralıklarda sınıf beşten az olur, renkler uçlara
  yayılır). Kural Rust'ta (`Scale`) ve `harita.js`'te aynı.
