# Toplum Simülasyonu — 7 Bölge, İlk Aşama

Durum: **1. aşama yenilendi, 2–3 ve basit 4–8. aşamalar yazıldı
(2026-11-30, commit ve deploy yok). 8'in sonuçları ve bilinen sınırları düzeltme 11'dedir.**

**Tolerans kuralı (3. aşama, düzeltildi):** bir aylık tolerans yalnız arz
eksiği para eksiğinden büyükse uygulanır. Önceden, asıl sorun parasızlıkken hiç
bitmiyor ve gıdanın öncelik kaybını her ay siliyordu.

**Öncelik sırası:** `docs/society-research.md` bölüm 3–5 → aşağıdaki düzeltmeler
→ İngilizce plan. Araştırma, düzeltme 1'deki doğum/ölüm kuralının yerine geçer
(kalıcı doğum bonusu yok). "Bakım" temel sağlık ve yaşlı bakımıdır.
 Mevcut ekonomi, 5 şehir ve
canlı oyun bu aşamada değişmez. `docs/population-plan.md` araştırma
kaynağıdır; oradaki 5 şehirli tasarım bu aşamada uygulanmaz.

## Planner planına eklenen düzeltmeler

Aşağıdaki planla çelişirse **bu bölüm geçerlidir**. Sayılar denenecek oyun
dengesi değerleridir, gerçek istatistik değildir.

1. **Nüfus artışı koşullara bağlanır (3. aşama).** Plandaki "wellbeing doesn't
   affect births or deaths" kuralı genel refah için kalır; refah puanı doğrudan
   kullanılmaz. Onun yerine:
   - Doğum oranı; gıda, barınma, bakım ve gelir karşılamasının **12 aylık
     ortalamasına** göre temel oranın %80–120'si arasında değişir.
   - Ölüm oranı gıda ve bakım eksikliğinin 12 aylık ortalamasıyla en fazla %25
     artar; kısa bir kesinti ani nüfus kaybı yaratmaz.
   - Etkiler yılda bir, küçük adımlarla değişir. Sebepleri kaydedilir.
   - 3. aşamada nüfus denge sınırları, bu etki açık/kapalı karşılaştırılarak
     yeniden ölçülür. Sınırlar kullanıcıya gösterilmeden gevşetilmez.
   - Gıda şoku testindeki "kontrole göre nüfus farkı en fazla %2" sınırı korunur.
2. **1. aşamada üç senaryo olur:** dengeli, büyüyen ve yaşlanan nüfus. Son ikisi
   başlangıç yaş dağılımı ve/veya doğum oranıyla kurulur, bölge adıyla değil.
   ±%10 nüfus sınırı yalnız **dengeli** senaryoya uygulanır. Büyüyen senaryo
   500 adımda artmalı, yaşlanan senaryoda yaşlı payı yükselmelidir. 1. aşamada
   oranlar sabittir; koşullara bağlı artış 3. aşamada gelir.
3. **Öncelikler davranışı da etkiler:** 3. aşamada refah hedefini, 7. aşamada
   göç puanını değiştirir. Öncelikler bölge adından ya da kimlikten türemez.
4. **Açık sınır:** 6. aşamada başka bölgede çalışan kişinin kendi refahı
   hesaplanmaz; ekranda bu açıkça yazılır.
5. **4. aşama basit eğitimdir** (kullanıcı ayrıntılı tasarımı istemedi).
   Aşağıdaki okul sınıfları, okul yılı sayaçları, mezuniyet, 48 ay ve %90
   testleri **uygulanmaz**. Daha iyi işe geçiş de yoktur.
   - Her bölgede tek sayı: `education_level_bps` (0–20.000, başlangıç 10.000).
     `hedef = yatırım × okul karşılaması / 10.000`. Seviye ayda en fazla 42
     baz puan değişir; +50 puan 10 yıl sürer (oyun değeri).
   - Seviye yalnız **sonraki ayın yeni yetişkinlerini** etkiler. Lise üstü
     toplam ve yükseköğretim payı seviyeyle çarpılır, kalan temel eğitimdir.
     Maaş, doğum ve ölüme doğrudan etkisi yoktur.
   - Yatırım, olaylardaki `education_bps` ile değişir. Okul yeri açmaz.
   - Adil karşılaştırma: "eğitim + iş", yalnız iş ile; "eğitim", hiçbir şey
     değişmeyen durumla karşılaştırılır. Sınırlar `tests/education.rs` içinde.
   - Katılım eğitime göre değiştiği için eğitim, iş olmadan da işgücünü
     büyütür. Ortalama gelir bunu gizler; işsizlik ve korunan gelire bakılır.
   - Gelir grupları yalnız raporda gösterilir. Gelire göre değişen istekler ve
     birikim, şirket ekonomisine bağlanırken ele alınır.
   - Sınırlar: mezuniyet yaşı ve okurken kaybedilen gelir yok, emeklilik
     eğitime göre ayrılmıyor.
6. **5. aşama basit zanaattır** (kullanıcı 5 yeni grubu seçti; bölge başına 85
   grup). Aşağıdaki 9 yeterlik, yıllık çıraklık basamakları, kalfa basamağı ve
   yılda %10 ustalaşma **uygulanmaz**.
   - Gruplar: çırak; işsiz, iş aramayan, zanaat işinde ve genel işte usta.
   - Yalnız Temel eğitimli işsizler çırak olur. Çıraklar her ay 1/36 oranında
     usta olur (ortalama 3 yıl, birkaçı erken bitirir) ve gelecek ay işe
     girebilir. Çıraklar ücret alır ama iş sayısından yer almaz.
   - `yer = 2 × zanaat işindeki usta + eğitim merkezi`. Planın bu kuralı tek
     başına usta fazlası üretir; bu yüzden yeni çırak sayısını **usta açığı**
     da sınırlar: `zanaat işi − işgücündeki usta − çırak`.
   - Çıraklık işe alımdan **önce** hesaplanır. Sonra hesaplanınca genel işler
     bütün Temel eğitimli adayları aldı ve zanaat 20. yıldan sonra söndü
     (zanaat işindeki usta 78 → 49).
   - Ustalar ve çıraklar katılımda Temel sayılır; usta olmak tek başına işgücünü
     büyütmez.
   - Zanaat, senaryodaki isteğe bağlı `craft` alanıyla açılır
     (`scenarios/craft.json`). Olaylar `craft_posts_bps` ile zanaat işlerini
     değiştirir. Eski senaryoların eski değerleri aynıdır.
   - Adil karşılaştırma: aynı zanaat işleri, çıraklık var/yok. Sınırlar
     `tests/craft.rs` içindedir.
   - Araştırma (yalnız arama özetleri okundu): çırak alımı durgunlukta hafifçe
     azalma eğiliminde (<https://www.iza.org/de/publications/dp/4326>); İsviçre'de
     etki küçük ve geçici (<https://www.iza.org/publications/dp/11374>). MEB,
     3 yıl çıraklık ve 1 yıl kalfalıktan söz ediyor
     (<https://www.meb.gov.tr/mesleki-egitim-merkezlerimiz-ilk-lise-diplomali-mezunlarini-verdi/haber/23603/tr>).
     Oyundaki 3 yıl ve diğer sayılar yine de oyun değeridir.
7. **Farklı başlayan bölgeler** ayrı bir senaryodur (`scenarios/mixed.json`).
   Büyüklük, iş sayısı, ücret, geçim maliyeti, iklim ve kent payı farklıdır;
   Marmara ve Ege'de bütün arzlar ayrıca %5 fazladır. Nüfus yapısı ve eğitim
   aynıdır. Sayılar oyun değeridir. Sınırlar `tests/mixed.rs` içinde.
8. **6. aşama basittir** (`scenarios/away.json` = farklı bölgeler + bu kural).
   Aşağıdaki 24 yol sayacı, şans puanı ve ayda %25 dönüş kuralı **uygulanmaz**.
   - Tek kayıt `Labor.away[gidilen bölge][çalışan grubu]`dur; ayrı sayaç yoktur.
     Bölge başına en çok 48 ek grup (6 bölge × 8), yani 85 + 48 = 133.
   - `ücret = gidilen yerde geçim + yol + eve gönderilen` (tam eşitlik).
   - **Gitme:** eve gidecek para − işsizlik desteği ≥ `min_gain`. **Kalma:** para
     destekten az değilse. Aradaki pay git-geli önler.
   - **Dönüş (işsiz olarak):** normal ayrılma, iş kapanması (yerel halkla orantılı)
     ya da kazançsızlık. Dönen kişi en erken gelecek ay iş bulur.
   - Önce yerel işe alım; yalnız dolma hızının kalan kısmı açılır. Boş konut ve
     evdeki işgücü payı (`max_share_bps`) da sınırdır.
   - Gidenler evlerinin işgücünde ve nüfusunda kalır. Gıda, konut, ısınma ve
     bakım gittikleri yerde sayılır. Kendi refahları hesaplanmaz.
   - **Adil sıra:** artan kişiler bölgelerin durumuna göre sıralanıp her ay bir
     kaydırılarak dağıtılır. Sabit liste sırası, yer değiştirme testinde
     bölgelerin sayısını kalıcı olarak değiştiriyordu.
   - Sınırlar `tests/away.rs` içindedir.
9. **7. aşama (göç) basittir** (`scenarios/migration.json` = başka bölgede
   çalışma + bu kural). Aşağıdaki `O`, `L`, kalabalık puanı, üç aylık hesap ve
   12 aylık ters yön yasağı **uygulanmaz**.
   - **Puan, her yeterlik için ayrı:** `(yerel çalışan ücretleri + işsizlik
     desteği) / yerel işgücü / sepet × fiziksel karşılama`. İşsizler ortalamada
     olduğu için ücret ve iş bulma şansı tek sayıdır. Fiziksel karşılama yalnız
     `supply_gap` kullanır (gıda, konut, ısınma, bakım, öğrenme); para eksiği girmez, yani para iki kez sayılmaz.
     Çıraklar ve başka bölgede çalışanlar puana girmez.
   - **Karar:** puanların 12 aylık ortalaması karşılaştırılır. Artış, evdeki
     puanın **yüzdesidir** ve `min_gap_bps` değerini aşmalıdır. Taşınma hızı
     eşiği aşan kısma göre artar (`speed_bps`). İlk denemede fark sepet
     cinsindendi; eşik yüksek gelirlilerde %15 yerine ~%4 oluyordu. Kısa
     kriz göç başlattı ve Ege işsizliği 64. ayda 3 puan sınırını aştı.
   - **8. aşamada ele alındı (düzeltme 11):** göç, başka bölgede çalışmanın yerini alıyor
     (233 → 15 kişi 240. ayda, 287 → 0 kişi 500. ayda). Göçenler Marmara'daki
     işçi açığını kapatıyor. Eşik 1500–2500 ve hız 250–500 denendi, 500. ayda en
     çok 17 kişi kaldı. İş sayısı sabit olduğu için ayarla gizlenmedi.
   - **Bilinen sınır:** puan ortalama işsizliği kullanır, boş iş aramaz. Ücret
     farkı eşikten çok büyükse insanlar işsizliğin yüksek olduğu yere de gidebilirdi. (8. aşamada
     kapatıldı, düzeltme 11.)
   - **Kim:** işsizler başlatır; işgücüne düşen paylarıyla çocuklar ve iş
     aramayanlar da gider. Giden yetişkinler 15–44 yaşındadır. 65+ kalır.
   - **Sınırlar:** boş konut, bölge nüfusunun aylık en çok `max_share_bps`
     kadarı (gidenler ve gelenler ayrı). Kişi sayısı aşılmasın diye aile
     büyüklüğü yukarı yuvarlanır; bu yüzden gerçek akış biraz daha azdır,
     aylık payı bir aileden küçük olan bölgeden kimse gidemez. Gelenler bölgeyi
     nüfus sınırının üstüne çıkaramaz (aynı ayki doğumlar çıkarabilir).
   - **Zaman:** ay başında, önceki ayların puanlarıyla. Taşınan işsiz o ay yeni
     bölgesinde iş arayabilir.
   - **Araştırma** (yalnız arama özetleri okundu): gelir çeker, pahalı konut
     caydırır (<https://one.oecd.org/document/ECO/WKP(2021)42/en/pdf>,
     <https://www.nber.org/system/files/working_papers/w32123/w32123.pdf>).
     İşsizliğin etkisi çalışmadan çalışmaya değişiyor
     (<https://diposit.ub.edu/dspace/bitstream/2445/196301/1/717127.pdf>).
     Beklenen gelir modeli tek başına zayıf; konut eklenince daha iyi
     (<https://publications.iadb.org/en/rural-urban-migration-high-urbanization-levels>).
     2025'te aileye bağımlı göç ve 20–24 yaş öne çıkıyor; sayılar haberlerden,
     TÜİK bülteninden doğrulanmadı
     (<https://www.yeniankara.com.tr/guncel/tuik-acikladi-turkiyenin-2025-goc-haritasi-belli-oldu-175498>).
     Oyundaki bütün sayılar yine de oyun değeridir.
   - Sınırlar `tests/migration.rs` içindedir.
10. **Testler:** toplum crate'i testte `opt-level = 1` ile derlenir (taşma
   kontrolleri açık). `tests/golden.rs` eski senaryoların sonuçlarını korur;
   `golden.json` yalnız bilerek yapılan ve açıklanan değişiklikte yenilenir.
11. **8. aşama (hepsi birlikte):** `scenarios/together.json`, `tests/together.rs`.
   Göç senaryosu + zanaat + yalnız Marmara'da yılda %0,75 iş ve arz artışı.
   Diğer bölgelerde artış yok. Zanaat işleri genel işlerin **yerine** geçer;
   her bölgede başlangıçtaki toplam iş göç senaryosundakiyle aynıdır.
   - **Neden:** ilk sürümde (her yere 100 ek iş, Marmara'da %0,5, diğerlerinde
     eski artış) işçi yetmedi: bütün bölgelerde işsizlik ~%6,3'e indi, 500. ayda
     Marmara'da 1.209 boş iş kaldı, dışarıda çalışan 534'ten 296'ya düştü.
   - **%0,75 seçimi:** %0,30–0,75 arasındaki altı değer denendi. Normal ayarda
     %0,37–0,75 sınırları geçti; 7 önemli sayı ±%20 değişince **yalnız %0,75**.
     Daha yükseği denenmedi. Sınırlar değişmedi.
   - **Sonuç:** dışarıda çalışan 372 (120. ay) → 1.092 (500. ay); göç toplam
     1.065. Marmara'da boş iş 500. ayda 580. Merkez hiç büyümezse başka
     bölgede çalışma söner (testi var).
   - **100 ve 200 yıl:** hata yok. 100. yılda dışarıda 468 kişi, son 100 ayda
     41 göç (testi var). 200. yılda dışarıda 14 kişi: nüfus 68.199'a inerken
     Marmara'nın işleri artmaya devam ediyor (8.877 boş iş). İşler dışarıdan
     verildiği için buna kural eklenmedi; şirketler gelince çözülmeli.
   - **Zanaat ücreti bölgeye göredir** (genel ücretin 120/95'i, çırak 60/95).
     Her yerde 120 iken Marmara'dan Güneydoğu'ya ters göç oluyordu.
   - **Göçte iş şansı:** kişi, kendi yeterliğindeki 12 aylık işsizliğin kendi
     bölgesinden yüksek olduğu yere taşınmaz; ücret ne olursa olsun. Yeterlikte
     kimse yoksa bölge ortalaması kullanılır. Göç senaryosunun sonucu değişmedi.
     Küçük farklar da sayılır: eşik yoktur.
   - **Karadeniz:** göçle işsizliğin artması yeni işsizden değil. Yerel çalışan
     sayısı aynı (500. ayda 2.732); dışarıda çalışan 49 → 0, işsiz 301 → 350.
     Marmara'daki işleri göçenler doldurunca dışarıda çalışanlar dönüyor.
     `together` merkezi büyüttüğü için 500. ayda Karadeniz %6,3.
   - **Refah hızı:** puan ayda farkın 1/6'sı yerine 1/4'ü kadar ilerler; ayda
     en çok 3 düşüş, 2 artış aynı. 1/5 denendi, yetmedi (Marmara 3,16). Eski 11
     JSON dosyasında (9 senaryo + 2 kriz kontrolü) yalnız refah puanı değişti.
   - **Çifte kriz** (gıda −%40, işler −%30, 6 ay): 12 ay sonra fark ≤3 puan
     sınırı artık tutuyor; sınır değişmedi, test `ignore` değil. En büyük fark
     2,33 (eski hızla 4,01). Gecikmede refah hızı kadar iş piyasasının
     toparlanması da var. Ayar dışı denemeler: 25. veya 301. ayda başlayınca ya
     da 3 ay sürünce en çok 2,37. **Bilinen sınır:** gıda −%60 ve işler −%50'de
     3,41; 12 ay süren krizde 5,79 (eskisi 5,46; üç bölgede biraz kötü).
     Çifte kriz diğer bölgelere yayılmıyor.

---

## Planner planı (İngilizce)

### Implementation Plan: Seven-Region Society, Stage 1

Read only the root and engine `Cargo.toml` files and `docs/population-plan.md`. No files changed, nothing run. Unless marked **[scenario]**, rules and numbers are my proposals. **All numbers are placeholders to tune**, including pass limits.

## 1. Requirements and scope

Build a deterministic society for Marmara, Ege, Akdeniz, İç Anadolu, Karadeniz, Doğu Anadolu and Güneydoğu Anadolu.

**Interpretations [inferred; please check]**
- **Zanaatkârlık:** apprentice → skilled worker → master.
- **Working elsewhere:** home stays put, the worker lives near the job and sends income home. Posts are seasonal or year-round; daily travel isn't modelled.
- **Permanent migration:** home changes. This is separate from working elsewhere.

| Simulated | **[scenario]**, by month |
|---|---|
| People, qualifications, work, derived income, needs, wellbeing, internal moves | Posts, wages, basket cost, support payments, food, heating, care and housing capacity, school seats, training places, travel/living costs, climate, rural/urban mix, participation, external flows |

Income is a monthly calculation: no wallets, savings, prices, production or firms. Rural/urban mix stays fixed. Adults can't return to school.

**Out of scope:** existing game, live site, saves, real statistics and integration. **Future boundary:** an adapter could supply these inputs and read results; timing and feedback need a separate decision.

## 2. Data model

Store people in **mutually exclusive cells covering only valid combinations**. Education (Basic, Secondary, Higher) and craft (None, Apprentice, Skilled, Master) give 9 qualifications: Basic/Secondary × 4, plus Higher/None. Higher-educated people can't enter crafts in v1.

| Job | Eligible |
|---|---|
| General | All 9 |
| Technical | Secondary or Higher |
| Professional | Higher |
| Craft | Skilled or Master |
| Apprentice post | Basic/Secondary apprentices |

| People cells per region | Count |
|---|---:|
| Children, single ages 0–14 | 15 |
| Students: Secondary years 1–4, Higher years 1–4 | 8 |
| Local workers: 19 valid non-apprentice pairs + 2 education levels × 3 apprentice years | 25 |
| Workers elsewhere: the same 19 pairs | 19 |
| Unemployed / inactive, by qualification | 9 + 9 |
| Elderly (65+) | 1 |
| **Total** | **86 (602 nationally)** |

Classes are display labels derived from these cells. The alternatives:
- **Full cross:** 3 ages × 3 education × 4 craft × 5 jobs × 5 statuses = 900 cells per region, many invalid.
- **Fully separate totals:** smaller, but can't prove eligibility.

Non-person counters:
- **Work elsewhere:** 6 destinations × 4 jobs = 24 per home region. For each job, their sum equals the workers-elsewhere cells. Every death, retirement, hire or return updates both.
- **Schooling:** 9 totals of completed school-years. At the start of age `a`, `learned[a] ≤ children[a] × (a−6)` for ages 6–14. Credit for the completed year is added before ageing. Deaths and moves take a proportional share.

`workforce = local + elsewhere + unemployed`, so **employed ≤ workforce** by construction. Invalid job pairs have no cell. Local + incoming workers ≤ posts is checked separately.

Use fixed arrays, `u64` counts and checked `i128` intermediates, with validated input limits. `step(&State, &MonthInput) -> Result<(State, StepReport)>` leaves its input unchanged. V1 uses **no randomness**: a stored seed is metadata only.

## 3. Rules

**Time:** 1 step = 1 month, 12 = 1 year. Thus 500 steps = 41 years 8 months. At today's pace, a year would take 36 seconds: newborns reach 15 after about 9 minutes, so their own children can appear. This doesn't decide integration.

**Rounding:** rates use basis points (bps; 10,000 = 100%):

`n = (count × rate + carry) / 10000`; save the remainder.

Each cell/rate pair has its own carry. Competing exits run in sequence, so none overdraws. Shared limits use largest remainders; ties start from `month % item_count`.

### Order each month
1. Validate inputs; apply external flows (off by default). Outflows are limited to available people, and any shortfall is reported.
2. From month 12, every 12 months: credit the completed school year → deaths → retirement → craft promotions → graduation and ageing → Secondary, Higher and apprentice entry → births.
3. Adjust participation; end excess jobs; match local jobs; review work elsewhere.
4. Calculate income, needs, priorities and wellbeing.
5. Every 3 months: calculate all migration from one snapshot and apply it together.
6. Check invariants; publish opening, calculation-time and closing populations, plus causes.

### People and learning
- **Births/year:** 230 bps of all people aged 15–64. **Deaths:** child 10, working-age 30, elderly 600. **Retirement:** 200, excluding students and apprentices. Wellbeing doesn't affect births or deaths. Retirees elsewhere return home.
- Retirement by rate means **exact adult ages aren't tracked**; a recent graduate could retire. Add adult age bands only if results need them.
- `served = min(children aged 6–14, basic seats)`, shared across ages. At 15, `ready = min(cohort, learned/9)`. Pooling school-years is an approximation.
- Secondary entry is `min(ready, free seats)`. Higher entry is limited by Secondary graduates and free seats. Each takes 4 annual steps. Seat cuts affect only new entrants. Everyone else becomes an unemployed adult with their completed education; participation then applies.

### Craft
- `new apprentices = min(eligible unemployed, free posts, free training capacity, 1% of eligible unemployed)`
- `training capacity = 2 × masters in local Craft jobs + training-centre places [scenario]`

Training centres prevent a "no masters → no apprentices" trap. Losing masters limits only new entry; post cuts can remove apprentices. Apprentices complete 3 annual steps, then look for Skilled work. Anyone who loses a post keeps their status but restarts training.

Skilled → master is 1,000 bps/year, only in local Craft work (**10-year average, not a minimum**). Craft wages **[scenario]** can include a master premium. Masters also expand training.

### Jobs and income
- Participation moves ≤1% of the source group/month between unemployed and inactive, towards **[scenario]**. Low wellbeing doesn't discourage job seeking.
- Cuts remove excess local and incoming workers proportionally. They become unemployed in their home region.
- Match Professional → Craft → Technical → General. Per job, monthly hires are limited to `min(seekers, ceil(vacancies/4))`. Apprentice entry is separate. After unemployed seekers, ≤2% of existing local workers may switch to an eligible vacancy paying ≥5% more, within the same hiring limit; apprentices are excluded.
- `income per person at home = (local residents' wages + money sent home + support to non-workers) / people at home`
- `sent = floor(worker's wage × sent-share / 10000)`; `kept = wage − sent`. Kept income isn't counted elsewhere.

### Working elsewhere
Local matching goes first. Remaining non-apprentice vacancies are offered to other regions' unemployed, within the same hiring limit.

`net gain (bps) = (chance × wage − destination living cost − travel − home support) × 10000 / home basket`

Convert chance from bps first. Offers start at a gain ≥1,500. When gain falls below 500, ≤25% of those workers return monthly; post cuts return excess workers immediately. At most 10% of the home workforce may be elsewhere. New arrivals must fit destination housing. Workers count in their home population, but their food, care, heating and housing needs count at their destination. Home wellbeing covers people at home; workers' own wellbeing isn't modelled in v1.

### Needs, priorities and wellbeing

| Need | Base weight | Coverage | Can raise the weight |
|---|---:|---|---|
| Food | 3,000 | supply / need | Low income |
| Housing | 1,500 | capacity / people present | Urban share |
| Work | 1,500 | employed / workforce | Unused qualifications, seasonal-job share |
| Income | 1,500 | income / basket | Child + elderly share |
| Care | 1,000 | capacity / age-weighted need | Elderly or rural share |
| Learning | 1,000 | basic seats / pupils | Child share |
| Heating | 500 | supply / climate need | Climate |

Coverage is capped at 10,000; zero need means 10,000. Food measures supply; Income measures affordability, avoiding double counting. No region name enters a formula.

- `weight = base + min(base/4, Σ(feature × modifier)/10000)`; modifiers ≥0
- `target = max(0, 10000 − Σ(weight × deficit)/10000)`
- `change = clamp((target − wellbeing)/6, −300, +200)`; use ±1 if a non-zero gap rounds to 0

Weights **aren't rescaled to a fixed total**, so a higher priority can't hide another shortage. Recalculate priorities yearly from 12-month averages (starting values in year one). Current urgency is `weight × deficit`.

Food/heating shortages have a one-month grace period, renewed only after 2 normal months. Other needs rely on smoothing. Wellbeing doesn't reduce jobs or supply.

### Permanent migration
Only unemployed adults initiate moves, taking a proportional share of home children. Other adults and elderly people stay. This avoids emptying workplaces, but **may split households and leave older communities**, so track both.

- `chance = min(10000, vacancies × 10000 / max(1, eligible unemployed))`
- `O = best eligible chance × min(10000, wage × 10000 / basket) / 10000`, smoothed over 6 months
- `L = max(0, 10000 − Σ Food/Care/Learning/Heating (weight × deficit)/5500)`
- `score = (O + L)/2 − crowding`
- `crowding = min(3000, max(0, occupancy − 9000))`

Compare each region pair using the origin's unemployed qualification mix. Start at a gap ≥1,500 for 3 months; stop at ≤700. Only qualifications whose own gap is above 700 may move.

`desired adults = unemployed × min(gap, 5000) × 500 / 100,000,000`, with carry.

Each quarter, total arrivals and departures, including children, are each capped at **1% of that region's opening home population**. Adults must also fit suitable vacancies, and everyone must fit free housing. Reverse flows between a pair are blocked for 12 months.

### Causes
Save causes **during calculation**, in bounded monthly records:
- **Wellbeing:** inputs, coverage, weights, exact loss numerators, target, rounding, smoothing, grace and caps.
- **Work elsewhere/migration:** origin, destination, people, score or gain parts, thresholds and binding limits.
- **Class/status changes:** from, to, count and reason, including hiring, layoff, graduation, promotion and retirement.

The UI reads these records rather than guessing later.

## 4. Build phases

Use a **new crate**, `crates/moneywar-society`, with no `moneywar-*` dependencies. A module would tie it to an existing crate. The trade-off is a new member in `Cargo.toml` and an entry in `Cargo.lock`. The lockfile already has uncommitted changes: preserve them, allow no dependency upgrades, and don't deploy. Docker handling is unverified; check it before any release.

Paths below are relative to that crate. Every phase updates `src/{lib,state,step,scenario,report,cause}.rs`, adds its scenarios, and can be merged independently. Saves needn't stay compatible between phases. Before coding, do the required reuse search; follow RED → GREEN → refactor, ≥80% coverage and code review. Add a security review for file handling.

| Phase / goal | New files | RED tests first | Accept / visible result | Depends; risk; complexity |
|---|---|---|---|---|
| **1. People + report** (17 cells: 15 child, 1 adult, 1 elderly) | `Cargo.toml`, the shared `src/` files above, `src/{region,error,math,demography,html}.rs`, `src/bin/society_report.rs`, `scenarios/baseline.json`, `tests/demography.rs`, `tests/report.rs` | Conservation, carry, ageing, invalid input, escaped HTML | 500 repeatable steps; population ±10%; **7 regions, age charts and births/deaths** | None; LOW; M |
| **2. Local jobs + income** (28) | `src/jobs.rs`, `tests/jobs.rs` | Eligibility, cuts, gradual hiring | No overfilled posts; **job/class flows and reasons** | 1; MED; M |
| **3. Needs + wellbeing** (28) | `src/needs.rs`, `tests/needs.rs` | Zero need, grace, caps, exact causes | Shortage recovers; **priorities and losses** | 2; MED; M |
| **4. Education** (36) | `src/education.rs`, `tests/education.rs` | School credit, delay, seat cuts | Delayed payoff; **student pipeline and unused skills** | 3; MED; M |
| **5. Craft** (67) | `src/craft.rs`, `tests/craft.rs` | 3-year delay, no-master recovery | Masters expand training; **craft ladder** | 4; MED; M |
| **6. Work elsewhere** (86) | `src/away.rs`, `tests/away.rs` | Counter match, return, exact pay split | Home unchanged; **worker and income flows** | 5; HIGH; L |
| **7. Migration** (86) | `src/migration.rs`, `tests/migration.rs` | Snapshot, zero-sum, caps, thresholds | Limits pass; **7×7 moves and causes** | 6; HIGH; L |
| **8. Combined check** | `tests/interactions.rs` | Failing combined-shock limits | Full suite passes; **side-by-side comparison** | 7; HIGH; M |

Phase 2 starts with 3 education levels as **[scenario]**; until Phase 4, new adults have Basic education. Phase 3 measures seat coverage, not attainment.

**Smallest first build: Phase 1.** Phases 1–3 form the first useful society; no requested feature is dropped. Stop for user review after each phase.

Proposed command (the binary name is set in the new manifest):

`nice -n 19 cargo run -j 6 -p moneywar-society --bin society-report -- --scenario baseline --steps 500`

It will write self-contained Turkish HTML and JSON under `target/society/`. The HTML will use a data-atlas style and inline SVG, with no scripts or network access and a restrictive CSP. Label every number **[scenario]**, simulated or derived. Check 320/768/1024/1440 px layouts, keyboard use and contrast.

## 5. Scenarios and tests

The baseline starts with **10,000 game-balance people per region**, identical inputs, 21% children / 59% working-age / 20% elderly, and equal child-age groups.

Compare every shock with a **paired control run**. Each scenario runs from the phase that adds its required systems; Phase 8 runs all with everything enabled.

| Scenario | Proposed pass limits |
|---|---|
| Baseline, 500 steps | Population ±10%; after month 60, each region's wellbeing range ≤500 bps; **exactly zero** work-elsewhere and migration flows |
| One region's food −40% for 6 months | No food loss in month 1, loss in month 2; wellbeing within 300 bps of control 12 months after supply returns; population difference ≤2% |
| General posts −30%, or new posts | Closure: layoffs equal excess workers. Opening, with enough continuing eligible seekers: ≥80% of new posts filled in 12 months |
| Secondary seats +50%, enough ready pupils | No extra graduates for 48 months; ≥90% of the extra first intake graduates by month 60. With suitable better-paid vacancies, income is higher by year 10. Without them, unused skills rise; with work elsewhere and migration off, income differs ≤1% |
| Four-month seasonal jobs, sufficient gain and housing | Some workers go; none remain in ended posts. Home populations match control with migration off; sent + kept = wages |
| One region: posts ×2, wages and housing +20% | Migration occurs; year-40 shares 8–25%, with ≤1 point change over the last 5 years; no pair reverses within 12 months; ≤2 net-direction changes/region/decade. Without crowding costs, the peak share must be higher; otherwise redesign the test or rule |

**Invariant/property tests** (256 generated cases × 120 steps):
- Each region: `closing = opening + births − deaths + external in − external out + internal in − internal out`. National internal flows sum to zero.
- No negative counts; posts, schooling and work-elsewhere counters stay within bounds.
- Identical inputs give byte-identical JSON. Swapping region names without ties only swaps results, **guarding against identity-based rules**.
- With other inputs and weights fixed, reducing any supply can't raise target wellbeing.
- Cause totals match changes exactly, including rounding.

**Balance checks:** run each new system on/off in the baseline. Limits: population ±1%, employment ±2 points, average wellbeing ±300 bps. Review intended changes; never loosen a limit automatically. In single-region shocks, every other region's wellbeing must stay within 500 bps of control. Rerun all earlier scenarios, combine food + closure and school + migration, and vary key numbers by ±20%. **Extra seeds prove nothing while v1 has no randomness.**

Test with `nice -n 19 cargo test -j 6 -p moneywar-society -- --test-threads=6`. The engine is single-threaded. Run experiments one at a time with ≤6 threads. Also run fmt and Clippy with warnings denied, using low priority and ≤6 build jobs.

## 6. Risks and decisions

| Risk | Mitigation |
|---|---|
| **HIGH:** concentration or back-and-forth moves | Crowding costs, vacancy limits, thresholds, reverse-flow block; stop if limits fail |
| **HIGH:** work-elsewhere counters drift | One shared transition path, property tests |
| **HIGH:** scenario inputs become a hidden economy | Fixed inputs, no prices/wallets/production, clear labels |
| **MEDIUM:** average income hides inequality; adult ages are approximate; only unemployed adults start moves | Show limits; track class mix, age mix and people left behind; refine only with evidence |
| **MEDIUM:** tuning hides a broken rule | Paired controls, unchanged limits, one system at a time |
| **MEDIUM:** regional stereotypes or invented facts | Material inputs, name-swap test, balance labels |
| **LOW:** runtime or report size | Fixed cells, bounded records; measure first |

**Decisions needed**
1. **Regional values?** Default: identical game-balance baseline; differences only in named test scenarios. Any TÜİK data would be a separate, cited and approved task.
2. **Time scale?** Default: 1 step = 1 month, for this standalone simulation only.
3. **Are the craft and work-elsewhere interpretations right?** Default: yes; migration stays separate.
4. **Who starts permanent moves in v1?** Default: unemployed adults, with a share of children. Including workers or whole households needs additional rules.
5. **How much to approve?** Default: Phase 1 only, then review its report before Phase 2.

**Durum: 1–3 onaylandı. 4. aşama ayrı onay ister.**
