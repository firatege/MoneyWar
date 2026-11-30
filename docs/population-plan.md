# Yaşayan Halk — Tasarım Taslağı

Durum: **bu aşamada uygulanmayacak, kod yok** (2026-11-29). Kullanıcı toplumu
baştan ve 7 bölgeyle kurmak istedi; güncel plan: `docs/society-plan.md`.
Araştırma ve ölçümler kaynak olarak duruyor.

Hedef döngü: iş → maaş → alışveriş → refah → göç → işgücü → şirketler.
Halk, ileride gelecek "farklı şehirlere yatırım yapan şirket" oyununun
zeminidir: şehirler işçisi, talebi ve ücretiyle birbirinden ayrışmalı.

Aşağıdaki oran ve ağırlıklar **başlangıç önerisidir**; kopyada süpürülmeden
koda girmez. Dünya, isimler ve görseller MoneyWar'a özgüdür; başka oyunların
kodu, tabloları ve içeriği kopyalanmaz.

## 1. Bugün (ölçüldü)

A (adil yarış) değişikliklerini içeren kopya, 60 sezon × 500 tick.

| Konu | Bulgu |
|---|---|
| Hane | 10 Alıcı; evleri yok, 5 şehirden alıyorlar, gelir eşit bölünüyor |
| İşgücü | Saate bağlı: 110 → 1.110 (`balance::labor_pool_at`) |
| İşsizlik | t100 %63, t500 %37; hiçbir etkisi yok |
| İşlerin dağılımı | Ortalamada her şehir ~%20; t500'de sezon içi en büyük/en küçük ortalama %22 / %18 |
| Hane alımı | Ortalamada her şehir ~%20 |
| Tarla işçisi | t500'de bütün fabrika + tarla işçilerinin %28'i |
| Hane PnL'i | Neredeyse kiler değeri; **refah ölçütü değildir** |

100 **çalışabilir** kişi başına tick'te tüketilen birim:

| Basamak | t1–100 | t101–250 | t251–500 | İlk → son |
|---|---:|---:|---:|---:|
| Temel | 28,97 | 15,46 | 9,47 | −%67 |
| Konfor | 17,95 | 11,82 | 9,65 | −%46 |
| Lüks | 16,86 | 9,56 | 8,01 | −%52 |

Toplam tüketim artıyor (Temel 61 → 82 birim/tick), ama işgücü saatle çok
daha hızlı büyüyor. **Bu nüfusla sabit kişi başı ihtiyaç, ekonomi büyürken
bile yapay kıtlık üretir.** Nüfus, ihtiyaçlar alışverişi etkilemeden önce
saatten koparılmalı.

Şehirler bugün neredeyse aynı. Halk tek başına farklı yatırım yerleri
yaratmayabilir; bunu sınırlı ve farklı bölge kaynakları tamamlamalı.

Bilinen küçük hatalar:
- `pay_factory_wages` bölümden artan kuruşları kaybediyor.
- `city_detail` çalışan toplamına tarla işçilerini katmıyor.

## 2. Araştırmadan çıkanlar

Oyunlardaki tam formüllerin çoğu yayımlanmamış, bazı oyun wikileri de
açılamadı. Oyuncu yorumları birkaç tartışmaya dayanıyor; genel oyuncu
görüşü sayılmaz. Çıkış öncesi yazılar güncel oyunla farklı olabilir.

| Kaynak | Bulgu | Bizdeki karşılığı (yorum) |
|---|---|---|
| Victoria 3, [DD76](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-76-performance) | İstihdam güncellemesinin yükü kişi sayısına değil, grup sayısına bağlı | Sabit sayıda grup; göç yeni grup açmaz |
| Victoria 3, [DD13 (2021)](https://steamcommunity.com/games/529340/announcements/detail/2965045886379003737) | Servete göre sepet, yerel fiyat, ikame | Kişi başı sepet; servet basamakları ve ikame sonra |
| Victoria 3, [DD131 (1.8 planı)](https://store.steampowered.com/news/app/529340/view/6660352202742250845) | Sert açlık sınırı yerine gıdanın bütçe payı + eksiklik | "Param yetmiyor" ile "malı bulamıyorum" ayrı ölçülür |
| Victoria 3, [DD110 (2024)](https://store.steampowered.com/news/app/529340/view/4187858160658185053) | İşletme sahibi başka yerde olabilir | Maaş iş yerine, ileride kâr payı sahibin şehrine |
| Victoria 2, [tasarımcı yazısı](https://www.gamedeveloper.com/design/deep-dive-modeling-the-global-economy-in-victoria-3) | Kapalı ekonomide küçük uyumsuzluklar birikebiliyor | Paranın toplamı kadar **nerede biriktiği** de izlenir |
| Anno 1800, [çıkış öncesi yazı](https://www.anno-union.com/en/devblog-happiness/) | Nüfus ihtiyaçları ile mutluluk ihtiyaçları ayrı | Temel ihtiyaç ayrı, refah ayrı |
| Manor Lords, Update 5 (Steam duyurusu, Aralık 2025) | 30 gün başlangıç payı; olayların etkisi 365 → 90 gün | Başta alışma süresi, uzun süreli değil yumuşatılmış hafıza |
| Songs of Syx, 26 Kasım 2026 anketi (Steam duyurusu) | Büyüme hizmetleri aşıyor; gösterilen etkiler gözden kaçıyor. Katılımcı sayısı yok | Büyüme kapasiteye bağlı, sebepler ana kartta |
| Patrician 3, [hayran çözümlemesi](https://p3modding.github.io/towns/population/satisfaction.html) | 100 kişilik sepet; memnuniyet güncellemede +2/−1 | Yavaş ve sınırlı değişim |
| Capitalism Lab, [SSS](https://www.capitalismlab.com/?p=10417) | Büyümede iş, yaşam kalitesi ve konut; yıllık göç sınırı | İş + gıda + barınma, hız sınırı |
| [Stone-Geary / LES](https://lockyxliu.github.io/MyWebsite/LES.pdf) | Önce asgari ihtiyaç, sonra kalan bütçenin payları | İhtiyaç alışverişin **tavanı değil tabanı** |
| [Harris–Todaro ve Day vd.](https://ageconsearch.umn.edu/record/296049/files/usc014R.pdf) | Beklenen gelir farkı göçü sürer; hızlı tepki salınım ya da kaos yaratabilir | Yavaş göç, asgari fark |
| [Krugman 1991](https://stonecenter.gc.cuny.edu/files/1991/06/krugman-increasing-returns-and-economic-geography-1991.pdf) | Göç bazı koşullarda tek bölgede toplanma yaratır | Yavaşlatmak yetmez; kalabalığın bir bedeli olmalı |

Açık kaynak: incelenen projelerden hiçbiri bağımlılık olarak önerilmiyor.
En yakın örnek `economy-simulator`'ın lisansı bulunamadı; kodu kullanılmaz.

## 3. Model

### 3.1 Yapı
- Şehir başına **bir halk grubu** (5). Sınıflar, gelirleri ya da ihtiyaçları
  gerçekten farklılaşınca eklenir.
- Mevcut Alıcılar silinmez: grubun **cüzdanı ve kileri** olurlar. Piyasa,
  emir ve para akışı aynı altyapıda kalır. Nüfus ayrı tutulur.
- Ev şehri, ID sırasına dizilmiş Alıcılardan hesaplanır (`sıra % 5`). Web,
  sunucu ve CLI dünyaları aynı kuralı kullanır. Bu eşleme, hane sayısı
  sezon boyunca değişmediği sürece geçerlidir (test edilecek).
- Para, nüfus ve oranlar tam sayıdır. Bölümden kalanlar taşınır, eşitlikte
  şehir sırası kullanılır, RNG tüketilmez.
- Yeni `GameState` alanı postcard düzenini bozar: 4. adımdan itibaren sunucu
  ve istemciler aynı sürümü kullanmalıdır. `serde(default)` bunu çözmez.

### 3.2 Para
- Fabrika ve tarla maaşı işin şehrine gider. Sahibin parası yetmezse ödeme,
  şehirlere borçla orantılı bölünür.
- Çiftçi ekibinin şehri, hasattaki şehir kuralından gelir. Kervan mürettebatı
  **ortak havuzda** kalır: yoldaki kervanın şehri yoktur.
- Vergi, bakım ve yatırım ödemeleri ilk sürümde bugünkü gibi bütün
  hanelere dağıtılır. Aynı anda tek şey değişsin.
- Şehirde cüzdan yoksa ödeme ortak havuza döner. Hiç hane yoksa maaş
  bugünkü gibi hiç kesilmez; diğer ödemelerin mevcut kuralı bu planda
  değişmez.
- Değişmez: **kesilen maaş = hanelere geçen maaş**, kuruşu kuruşuna.

### 3.3 İhtiyaç ve alışveriş
Üç sayı ayrı tutulur: **ihtiyaç**, **satın alma**, **gerçek tüketim**.

```text
ihtiyaç      = nüfus × 1000 kişilik ihtiyaç / 1000   (kalan taşınır)
karşılama %  = min(gerçek tüketim, ihtiyaç) × 100 / ihtiyaç
```

İhtiyaç sıfırsa karşılama %100 sayılır.

1. Bütçe önce Temel'e, sonra Konfor'a ayrılır. Temel içindeki mallar
   (ekmek, un, zeytinyağı) birbirinin yerini kısmen tutabilir.
2. Kalan paranın bir bölümü **ihtiyacın üstündeki** alıma ve lükse gider,
   gerisi birikir. İhtiyaç hiçbir zaman alım tavanı olmaz.
3. Teklif üst sınırı yalnız son işlemlere bağlanmaz; bugünkü çapalı fiyat
   korunur (pay-as-bid + yürüyen ortalama bileşik enflasyon üretmişti).
4. Eksiklik iki sebebe ayrılır: **para yetmedi / mal bulunamadı**.

### 3.4 Refah (0–100)
Hedef puanın başlangıç ağırlıkları: Temel 45, iş 25, Konfor 20, lüks 10.
Her bileşen 0–100 arasıdır. Alım gücü ayrıca puanlanmaz: Temel ve Konfor
karşılamasını zaten etkiler, ayrı puan onu iki kez sayardı. Kartta sebep
olarak gösterilir ("param yetmedi").

```text
adım  = sınırla((hedef − refah) / YUMUŞATMA, −AZAMİ_DÜŞÜŞ, +AZAMİ_ARTIŞ)
refah = sınırla(refah + adım, 0, 100)
```

- Refah baz puanla (0–10.000) tutulur, yoksa tam sayı bölmesi küçük
  farkları sıfırlar.
- Sezon başında alışma süresi var. Eksiklik önce kileri tüketir.
- Her bileşenin katkısı **hesaplanırken kaydedilir**; ekran bu kaydı gösterir.
- Refah ilk sürümde **üretimi düşürmez**: "kıtlık → az işçi → az üretim →
  daha çok kıtlık" döngüsü kurulmaz.

### 3.5 Nüfus, işgücü ve göç
- `işgücü = nüfus × katılım / 10000`. Başlangıç nüfusu ilk işgücünü
  korur (ör. %50 katılımla 220 kişi, 110 işgücü).
- Nüfus **işe, gıdaya ve barınma kapasitesine** göre yavaş büyür. Ülke dışından
  gelenler şehirler arası göçten ayrı sayılır, yanlarında **para getirmez**.
  Yaşlanma yok.
- Göç seyrek hesaplanır (ör. 25 tick). Çekicilik: iş bulma oranı × ücret /
  sepet maliyeti, ihtiyaç karşılama ve kalabalık cezası.
- Asgari fark olmadan göç yok; başlama ve durma eşikleri ayrı. Çıkış ve
  varış ayrı ayrı sınırlı. Bütün akışlar aynı andaki durumdan hesaplanıp
  birlikte uygulanır.
- İlk sürümde **yalnız işsizler** göç eder. Böylece `istihdam ≤ işgücü`
  göçle bozulmaz ve kadrolu fabrika bir anda boşalmaz.
- Göçenler paylarına düşen nakit ve kileri götürür; toplam kişi, para ve mal
  değişmez. Malın taşıma ücreti olmadan yer değiştirmesi bedava lojistik
  yaratabilir; miktarı ölçülür.

## 4. Ekran

Örnek (sayılar temsilî):

```text
KONYA              Nüfus 412 ▲   İşsizlik %12
Refah 68 ↓ (gidişat 61)
Temel  ████████░░ %82   Konfor ██████░░░░ %61   Lüks ███░░░░░░░ %34
Refah farkını en çok etkileyenler
  −5  ekmek bulunamadı (11 tick)
  −3  un almaya para yetmedi
  +1  31 yeni iş
Göç: Bursa'ya 4 kişi; orada iş bulma şansı daha yüksek
⚠ Gıda eksikliği sürerse göç artabilir. Düzelmesi için: ekmek arzı
```

- Ana kartta en önemli üç sebep; ayrıntı sayfasında tamamı.
- Uyarı üç kademeli; sebebi, süreyi, sonucu ve düzelme koşulunu söyler.
- Haberler gerçek olaylardan üretilir ve art arda tekrarlanmaz. Simülasyonda
  olmayan tek tek kişiler uydurulmaz.
- 1. adımda yalnız bugün gerçekten bilinenler gösterilir: şehrin fabrika ve
  tarla işleri, boş kadrolar, mal bulunabilirliği, fiyatlar. Şehir işsizliği
  ve refah, verisi oluşunca eklenir.

## 5. Adımlar

Her adım ayrı uygulanır, ölçülür ve onaylanır. 2–6 önce kopyada denenir.
Bir adım ölçütleri geçmezse sonraki adıma geçilmez.

| # | Adım | Ekonomiye etkisi |
|---|---|---|
| 1 | **İzle:** şehir göstergeleri, tarla işçisi hatasının düzeltilmesi | Yok (birebir aynı oyun) |
| 2 | **Yerleştir:** (a) kuruş kaybını düzelt, (b) maaş iş yerine, (c) evden alışveriş | Var; a, b, c ayrı ölçülür |
| 3 | **İhtiyacı ölç:** ihtiyacı, karşılamayı ve refahı hesapla, yalnız göster | Yok (2. adımla birebir aynı oyun) |
| 4 | **Nüfus:** (a) bugünkü işgücü eğrisini nüfustan üret, (b) işgücünü şehirlere böl, (c) büyümeyi kapasiteye bağla | a birebir aynı ekonomi; b ve c etkili |
| 5 | **İhtiyaç alışverişi yönlendirsin:** ihtiyaç taban, kalan bütçe serbest | Var, **en riskli** |
| 6 | **Göç** | Var |
| Sonra | Ücret rekabeti, kira, sınıflar, grev | — |

Önceki taslakta gerçek ihtiyaç nüfustan önce geliyordu. Sıra, bölüm 1'deki
kişi başı tüketim ölçümü yüzünden değişti. 3. adımdaki ihtiyaç ve refah 4c
bitene kadar **geçicidir**: nüfus hâlâ saatle büyüdüğü için gerçek kıtlık
diye yorumlanmaz.

## 6. Testler ve kabul

Önce test (RED), sonra kod. İlk adımın testleri:
1. Şehirlerdeki fabrika + tarla işlerinin toplamı ülke geneli istihdama eşit.
2. Görünümü hesaplamak `GameState`'i değiştirmez.
3. İşletmesi olmayan şehir sıfır iş gösterir, hata vermez; satış emri olmayan
   mal "bulunamıyor" görünür, uydurma fiyat göstermez.
4. Şehir sayfası ile ana ekranın ortak sayıları aynıdır.

Sonraki adımların değişmezleri: aynı seed aynı oyun; ödenen maaş = alınan
maaş; göçte kişi, para ve mal korunur; hiçbir şehirde istihdam işgücünü
aşmaz; hanesiz şehirde maaş kaybolmaz; 5'ten az haneyle ve 10'dan farklı
hane sayısıyla da çalışır.

Ekonomiyi değiştiren her adım **aynı 240 yeni seed'de**, bir önceki adımla
karşılaştırılır:

| Ölçüt | Sınır |
|---|---|
| Üretilen birim, toplam tüketim, Temel tüketim | en fazla %5 düşüş |
| Hayat pahalılığı | en fazla %5 artış |
| İflas | artmaz |
| Alım gücü (maaş / sepet) | en fazla %5 düşüş |
| A'nın adalet ölçütleri | korunur |
| Para | yeni kayıp yok; hane, şirket ve diğer rollerin payları izlenir |

Çok gürültülü ölçütlerde fark, standart hatasıyla birlikte raporlanır.

4c'den itibaren ayrıca **kişi başı tüketim ve ihtiyaç karşılama** izlenir.
Bu iki ölçüt, nüfus eğrisi değiştiği için bir önceki adımla doğrudan
karşılaştırılamaz; sınırları 4c ölçümünden sonra belirlenir. 6. adımda ayrıca:
hiçbir şehir nüfusun %10'unun altına ya da %35'inin üstüne çıkmaz, göç sürekli
ileri geri gitmez ve tamamen durmaz. Arz şoku (ör. 50 tick boyunca tek şehirde
gıda kesintisi) sonrası toparlanma da test edilir. %10/%35 öneridir.

Hane PnL'i kabul ölçütü **değildir**. Deneyler en çok 6 iş parçacığı ve
`nice -n 19` ile yürür.

## 7. Riskler

| Risk | Önlem |
|---|---|
| Talebi kısınca ekonomi küçülür (geçmişte defalarca oldu, bkz. `alici.rs`) | İhtiyaç taban; lüks miktar sınırsız; 5. adım kopyada |
| Evden alışveriş talebi çökertir: `alici.rs::bucket_budget` nakdi 35 pazara (5 şehir × 7 mal) bölüyor; pazar sayısı 7'ye inip bölen 35 kalırsa her turdaki harcama bütçesi yaklaşık beşte bire düşer | 2c ayrı; bölen ve kiler hedefleri birlikte ayarlanır, toplam harcama karşılaştırılır |
| Kadro tek ülke yerine şehir havuzuyla sınırlanır | 4b ayrı; kadrosuz fabrika oranı ölçülür |
| Kapasiteye bağlı büyüme kısır döngüye girer (iş yok → nüfus yok → iş yok) | Taban büyüme, kıtlık şoku testi |
| Tek şehre yığılma ya da göç salınımı | Kalabalık cezası, eşikler, hız sınırı |
| Para bir rolde birikir | Rol ve şehir bazında para payı |
| Şehirler aynı kalır, yatırım kararı anlamsızlaşır | Sonraki aşama: farklı ve sınırlı bölge kaynakları |
