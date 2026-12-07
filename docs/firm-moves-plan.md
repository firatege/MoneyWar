# Firma başının hamleleri (plan, 2026-12-07)

**Durum: aşama 0 ölçüldü; aşama 1a (hamle iskeleti, saf yeniden düzenleme) yapıldı
(§3.5).** Aşama 0 tasarımın bir parçasını çürüttü (bugünkü ülkede bahse girilecek açık
yok, aşağıda §7); tahmin kısmı 1c'den önce yeniden ölçülecek.
Önceki işlerin hepsi `company-rivals-plan.md` içinde. Burada yalnız "firmanın başındaki
adam" fikri, hamleleri, mimarisi ve ölçüm var. Bütün sayılar oyun değeri; para kuruş
olarak hesaplanır, tablolarda TL.

Sahibin sözü: "burdaki firmalar tabii ki kârı hedefleyecek, onda sıkıntı yok; olay o
şirketin başındaki adamın yapacağı hareketler, Vic3'teki gibi." Futbol menajeri
benzetmesine: "Evet bunu istiyorum; plan ve güzel bir araştırma yap, taslak çıkar ve
başla." Aynı gün: "oyunda batma normal olmalı", "şirketler hiç zarar etmiyor,
birbirlerinin önlerini de kesmeliler", "her şey çok eşit", "başta fakir bir ülkeden
başlasın", "her turda aynı olmasın". Sonra: oyuncunun şirketi, sonra çok oyunculu
(deterministik, aynı adımlı). 2026-12-07 akşamı iki fikir daha (kabul edildi):
"inşaatı başka bir sektöre atsak mı" (§9) ve "lojistik var; fabrikalar lojistik yese
harika olur; oyuna demir yolu liman ekleriz, onlar da kaynak tüketir" (§10).

## Sonuç önce

1. **Bahis bugün acıtmıyor.** Bir seviye normal kâr marjında ortalama **15 ayda**
   kendini ödüyor (türe göre 5–30 ay). Bir seviyelik devlet kredisinin taksidi, o
   seviyenin firmaya kalan kâr payının **üçte biri**. Boş seviye hiçbir şeye mal
   olmuyor ve kâr payı alıyor (oyun sonunda seviyelerin %17–19'u boş, kâr payının
   %15–17'si onlara gidiyor). Yanlış bahis bu fiyatla kimseyi batıramaz. Karar 4
   tetiklendi: yapım bedeli ilkeden iki katına (§4.5).
2. **Bugünkü ülkede bahse girilecek açık yok.** Ülke çapında her malda talebin
   %20–30'u kadar boş kapasite var. Karşılanmayan siparişlerin neredeyse hepsi başka
   bölgeden geliyor. Taslaktaki ulusal tahmin aylarca sıfırın altında kalıyor. Tek
   istisna Güneydoğu petrolü (kıtlık ithalatı); önerilerin %80–90'ı oraya gidiyor.
   Yoksul başlangıçta ve şoklarda tahmin canlanıyor: atılgan oyun başına 440–530
   öneri veriyor. Yani **bahis oyunu talebin oynadığı yerde var**: büyüme, şok ve kıt
   başlangıç. Tahmin bölgesel ve "ulaşabilen boş kapasite" ile yeniden yazıldı
   (§4.2); kodlamadan önce ölçülmeli.
3. **Taslaktaki nakit kuralı iki iflası durdurmuyordu.** O ana kadar zarar geçmişi ve
   gider payı sıfır olduğu için eşik sıfırdı. Durduran iki yol var: (a) ödenmeyen zarar
   payının borç olarak beklemesi (iki firma da bir iki ay sonra gelen kâr payıyla
   öderdi); (b) eşiği, alınan ve kurulan seviyelerin **gelecekteki** gider payıyla
   hesaplamak (tahmin: iki olayda da ikinci ve sonraki işleri durdururdu). İkisi de
   plana girdi (§4.4).
4. **Mimari için engel yok.** Bugünkü kodda hamle (`choose::Move`), seçenek üretimi
   (`*::offers`), seçim (`choose::decide`) ve bağımsız denetim (`*::check`) zaten ayrı.
   İskelet saf bir yeniden düzenleme olarak yapılabilir (§3). Yapılmadı, çünkü görev
   kuralı "aşama 0 tasarımı çürütmüyorsa" diyor ve tahmin kısmı çürüdü.

## 1. Fikir: futbol menajeri

Futbol menajeri oyununda maçı oyuncular oynar. Menajer pas vermez; kadroyu kurar,
transfer yapar, borçlanır, taktik seçer. Kötü transfer yaparsan kulüp borç batağına
girer.

Bizde de öyle:

- **Tesisler kendi kendine oynar.** İşçi alır, fiyat koyar, üretir, satar, kâr payı
  dağıtır. Bunlar bugün olduğu gibi kalır (Victoria 3'te de binalar kendi ücretini ve
  kadrosunu yönetir).
- **Firmanın başındaki adam karar verir.** Nereye kaç seviye kurulacak, kimden seviye
  alınacak, ne kadar borçlanılacak, ne zaman satıp çıkılacak, hiçbir şey yapmamak.
- **Aynı düğmeler.** Rakip firmalar için düğmelere bilgisayar basar (karakter =
  bilgisayarın oyun tarzı). Sonra oyuncunun kendi şirketinde aynı düğmelere oyuncu
  basar. Çok oyunculuda düğmeye basmalar ağdan gelir. Hepsi aynı kapıdan geçer, aynı
  denetimden geçer, aynı sırayla uygulanır. Bilgisayarın gizli bir arka kapısı yoktur.

Bugün eksik olan: firmanın gerçek bir kararı yok. Büyümeye **tesis** karar veriyor (bir
seferde tek yapım, yalnız kanıtlanmış karşılanmayan siparişe göre,
`finance::wanted_places`). Firma yalnız "tesisin istediği yapıma para vereyim mi",
"bağımsızdan seviye alayım mı" ve "hiç olmayan açık artırmaya teklif vereyim mi" diye
karar veriyor. Boş seviye bedava ve kâr payı alıyor (`stake.rs`, `holdings.rs`: kâr
seviye sayısına bölünür; `company.rs` birim maliyetinde sermaye yok). Çok kuran,
ortaklarının kârını alıyor; hiçbir şey kaybetmiyor.

## 2. Hamle listesi

"Görür" sütunu kararı vermeden önce başın görebildiği bilgidir (§3.2). "Nasıl kaybedersin"
sütunu hamlenin cezasıdır; cezası olmayan hamle oyun değildir. Durum: **var** (bugün
çalışıyor), **kapalı** (yazılı, anahtar kapalı), **yok**.

| # | hamle | görür | nasıl kaybedersin | bugün | aşama |
|---|---|---|---|---|---|
| 1 | **Tahmine göre seviye kurdur (girişim)**: var olan bir tesise k seviye, yapım 12 ay, parası baştan, iptal yok | tesisin fiyatı, bazı, karşılanmayan siparişi, bastırılmış talep, kıtlık ithalatı, boş kapasite, herkesin süren yapımları (karaktere göre gecikmeli), 12 aylık talep eğilimi, son 12 ayın seviye başına kârı | talep gelmez ya da rakipler de kurar; yeni seviyeler boş kalır, kâr payı almaz ama zarar payını öder (yaş sırası, §4.3); borçla kurduysan taksit gelirden büyük kalır | yok (bugün yalnız tesisin istediği adıma para verilir: **var**) | 1 |
| 2 | **Bağımsızdan / devletten seviye satın al** | satılık partiler, fiyatı (defter ×1,10), tesisin son 12 ay kârı | pahalı alır, tesis zarar eder; parası bağlı kalır | var (`purchase`) | 1'de yalnız iskelete taşınır |
| 3 | **Borç al** (devlet kredisi) / **erken öde** | kredi sınırı, faiz, taksit, kendi kasası | gelir düşer, taksit ödenmez, 3 ay gecikme ya da borç > varlık: iflas | kapalı (`firms.credit`; borç otomatik, iş kasayı aşınca); erken ödeme yok | 2 (sınır beklenen gelire bağlanır, borç ayrı hamle olur) |
| 4 | **İflas açık artırmasında teklif ver** | parti, taban (defter değeri), kendi kazancı | pahalı alır; ama iflas olmadığı için hamle hiç oynanmadı | var, hiç olmuyor (`failure/auction.rs`) | 1'de iskelete taşınır |
| 5 | **Kapalı tesisi yeniden kur** | kapalı tesisin gördüğü fiyat ve varış | yeniden kurulan tesis yine yenilir | var (`found`) | 1'de iskelete taşınır |
| 6 | **Hiçbir şey yapma / nakit tut** | hepsi | fırsat kaçar; rakip pazarı alır | var (örtük) | 1'de açık hamle |
| 7 | **Kendi seviyelerini sat (çıkış)** | alıcı adayları, defter değeri | ucuza satar; çıktığı pazar sonra kârlanır | yok (satış mekanizması yazılı, kapalı: `sale_months 0`) | 3 |
| 8 | **Zayıf rakibin seviyelerini düşmanca al** | rakibin seviyesi, kasası, borcu (açık), primi | yüksek prim öder; rakip kurtulur | yok | 4 (sonra) |
| 9 | **Fiyat duruşu** (bölge/mal başına: marjı düşür ya da koru; boş kapasiteyi değişken maliyetin üstünde çalıştır) | fiyat, rakiplerin varış fiyatı, kendi değişken maliyeti | fiyat savaşı herkesi zarara sokar, sen de batarsın | yok (fiyat tesisin kuralı) | 3 (seçmeli) |
| 10 | **Üretim yöntemi yükseltme** (Vic3 üretim yöntemi) | yöntemin girdi/emek değişimi, bedel | yatırım dönmez; girdi fiyatı değişir | yok | sonra (ayrı plan) |
| 11 | **Bölgeden/maldan tamamen çık** (bütün seviyeleri sat, karakter tercihi değişir) | 7 ile aynı | 7 ile aynı | yok | 3 |

**Şimdi kapsamda (aşama 1–2):** 1, 2, 3, 4, 5, 6. **Sonra:** 7, 9, 11 (aşama 3), 8
(aşama 4), 10 (ayrı plan). Oyuncu şirketi ve çok oyunculu bu listenin üstüne kurulur;
yeni hamle gerektirmez.

## 3. Mimari: tek hamle tipi, tek kapı

### 3.1 Parçalar

```
Gözlem (Observation)  →  Politika (Policy)  →  Hamleler (Move)  →  Denetim (validate)
   başın gördüğü           karakter ya da          ne yapılacak         kural tutuyor mu
                           oyuncunun emri
                                                           ↓
                                Çözücü (resolve): aynı tesisi isteyenler, tohumlu kura
                                                           ↓
                                Uygula (apply) + bağımsız denetim (*::check)
```

- **`Move`** (yeni modül `moves.rs`; bugünkü `choose::Move` buraya taşınır):
  `Buy(Purchase)`, `Build(Build)` (bugünkü adım; aşama 1'de `Venture`), `Refound(Build)`,
  `Bid(Lot teklifi)`, `Hold`. Aşama 2: `Borrow`, `Repay`. Her hamle yalnız sayı taşır
  (firma, bölge, tesis sırası, tür, seviye, para). Kimlik numarası ya da liste sırası
  hiçbir eşitliği bozmaz; eşitliği yalnız `choose::draw` (tohum, ay, firma, bölge, tür)
  bozar.
- **`Observation`** (ay sonu, kâr payları dağıtıldıktan sonra): bugün `Site`
  (bölgenin yerel durumu, dış girdi bedeli, iş yeri değeri, karşılanmayan talep),
  `Selling` (devletin satılık seviyeleri), `Prospects` (kapalı tesisler), `Books`
  (defter değeri) ve firma kasaları. Hepsi zaten `world.rs::deal`'a geliyor. Yeni olan
  yalnız "ne açık, ne gizli" sınırı: süren yapımlar herkese açık (karar 1), kasalar
  gizli (rakibin kasasını yalnız borcu ve iflası görünür).
- **Seçenek üretimi**: bugünkü `purchase::offers`, `growth::offers`, `found::offers`,
  `failure::auction::offers`. Bunlar Gözlem'den "yapılabilir hamleler"i ve her birinin
  kazancını/geri ödemesini çıkarır. OpenTTD'nin "test modu"na denk: durumu
  değiştirmeden "bu hamle tutar mı, ne tutar" der.
- **`Policy`**: `fn choose(&self, firm, &Observation, &[Move]) -> Vec<Move>`.
  Yerleşik politika = bugünkü `choose::round` içindeki firma seçimi: `rank(offer,
  taste)` (tercih, sonra amaç) ve `spendable` (yedek). Karakter = politikanın sayıları
  (Capitalism Lab'ın "genişleme saldırganlığı", "fiyat saldırganlığı" düğmeleri gibi);
  ayrı kod yolu yok. Oyuncu ve ağ kaynağı = **emir listesi** (`Orders`): o ayın
  hamleleri, aynı denetimden geçer.
- **Çözücü**: bugünkü `choose::best` (en kısa geri ödeme, komşuluk, en az para,
  tohumlu kura) ve açık artırmada `winners` (ikinci fiyat). Kaynağa bakmaz; oyuncuya
  öncelik yoktur.
- **Uygula + denetim**: bugünkü `choose::pay`, `purchase::apply`, `growth::grants`,
  ve bağımsız denetimler `choose::check`, `purchase::check`, `growth::check`,
  `found::check`, `credit::check::check`. Denetimler kararı karar kodunu kullanmadan
  yeniden kurar; bu, oyuncu emrinin doğrulanması için hazır bir kapıdır. Fark: bugün
  denetim kırılınca ay hata verir; oyuncu emri için denetim hamleyi **reddeder**
  (`Result<Move, Reason>`), ay sürer.

### 3.2 Bilgi eşitliği (oyuncu ile bilgisayar)

Bilgisayar bugün kararı adımın içinde, o ayın sonuçlarıyla verir. Oyuncu ise ancak
ay bitince raporu görür; emri sonraki aya gider. Bu bilgisayara bir ay avantaj verir.
Çözüm (karar 9): oyuncunun emri **koşullu, kalıcı emirdir** ("şu tesiste en çok k
seviye, geri ödeme ≤ X ay ise", "kasam Y'nin altına inmesin"). Emir adımın içinde,
bilgisayarın gördüğü aynı Gözlem ile, aynı denetimden geçerek değerlendirilir. OpenTTD
de bilgisayar şirketlerinin her işini oyuncuyla aynı komut yolundan geçirir; çok
oyunculuda komut sunucuda sıraya girer ve herkeste aynı karede uygulanır.

### 3.3 Aynı adımlı (lockstep) çok oyunculu için

- Ağdan yalnız emirler gider, durum gitmez (Factorio, Age of Empires). Ay `t` için
  emirler ay başlamadan toplanır; eksik gelen oyuncu bekletilir.
- Bütün kura tek tohumdan (`firms.tie_seed`), yalnız tamsayı. Zaten böyle.
- Her ay dünyanın karması (hash) karşılaştırılır; ayrışan istemci durur. `company-trace`
  bugün bunun tek oyunculu karşılığı.
- Emirler kanonik sırayla uygulanır (firma numarası değil: çözücü kurayla), böylece
  emrin geliş sırası sonucu değiştirmez.

### 3.4 Bugünkü koddan en az yeniden yazımla eşleme

| bugün | iskelette |
|---|---|
| `choose::Move { Buy, Build }`, `Bid` trait | `moves::Move`, `moves::Bid` (taşıma) |
| `world.rs::deal` (555–646) | `world/deal.rs`: `observe` (books, kinds, offers), `decide` (politika + çözücü), `apply` (pay, apply, grants, check). `world.rs` satır kaybeder (sınır dosyası) |
| `choose::round` içindeki firma seçimi | `CharacterPolicy::choose` |
| `choose::round` içindeki tesis yarışı, `choose::best` | `resolve` |
| `character::Tastes/Taste`, `rank` | `CharacterPolicy` sayıları |
| `failure/auction.rs::bid/picks` | politika; `winners`, `rest` çözücü (aşama 1'in ikinci adımı) |
| `credit::month::lines/lend` | bugün otomatik finansman; aşama 2'de `Borrow` hamlesi |
| `growth::offers` (tesisin `wanted`'ı) | bağımsızlar için taban büyüme olarak kalır; firmalara `Venture` eklenir |

### 3.5 Yapılan: aşama 1a iskeleti (2026-12-07)

Saf yeniden düzenleme; davranış değişmedi (`company-trace check` kaydetmeden geçti).

- **`moves.rs`**: `Move { Buy(Purchase), Build(Build), Refound(Build), Bid { firm, lot },
  Borrow { firm, amount }, Hold { firm } }`. `choose::Move` ve `Bid` özelliği buraya
  taşındı (`choose` yeniden dışa verir). Yeni hamle yeni kol olarak eklenir.
- **`moves/observe.rs`**: `Observation` (ay, kasalar, defterler, türler, komşuluklar,
  kura tohumu, ayın teklifleri hamle olarak) ve `Terms` (firmanın sınırları ve yedeği,
  tesisin süren yapımı). Görünürlük sınırı (kasalar gizli) henüz uygulanmıyor.
- **`moves/policy.rs`**: `Policy::choose(firm, kasa, açık teklifler, gözlem)`.
  `CharacterPolicy` = bugünkü seçim (yedek, `rank`, `best_by`); `Orders` = emir listesi
  (firmanın hâlâ açık olan ilk emri); `Script` = ay ay kaydedilmiş hamleler.
- **Çözücü** `choose::select(politika, gözlem)`: bugünkü turlar (kural A, `best`:
  geri ödeme, komşuluk, para, tohumlu kura). Kaynağa bakmaz; emirler de aynı turdan geçer.
- **Kapı** `moves/gate.rs`: `validate(hamle, (gözlem, kurallar), bu ay kabul edilenler)
  -> Result<Preview, Reason>` (uygulamadan; sebepler: firma/tesis yok, ayda tek iş,
  tesis meşgul, geri ödeme sınırı, kasa yetmez, satılık değil, teklifle sayılar farklı,
  otomatik), `admit` (sırayla), `apply` (`choose::pay`). Yerleşik politikanın her işi
  `admit`'ten geçer; red bir hesap hatasıdır.
- **`world/deal.rs`**: `deal` `world.rs`'ten taşındı (gözlem → politika ya da `Script`
  → çözücü → kapı → bugünkü denetimler). `world.rs` 1307 → 1217 satır.
- **Kayıt**: `MonthReport::moves` (`#[serde(skip)]`: JSON, iz, site ve günlük okuyucuları
  değişmez), firma sırasıyla: kapı işi ya da `Hold`, açık artırmada kazanılan partiler
  (`Bid`), borç (`Borrow`).
- **Yalnız kaydedilen** (eski yolunda kalan): açık artırma (`failure/auction.rs`, firma
  ölü firmanın partisine otomatik teklif verir) ve kredi (`credit::month::lines/lend`,
  sınır kasaya eklenir, harcanınca borç yazılır). İkisi de kapıya girerse çözücüleri
  (`winners`, ikinci fiyat; orantılı sınır) değişir; aşama 2'de `Borrow` gerçek hamle olur.
- **Testler** (`moves/tests.rs`, `moves/replay_tests.rs`): kapı her sebebi verir ve
  önizleme `apply`'ın kestiğine eşit; çakışan emirler bugünkü kuralla ayrılır, sıra
  önemsiz; yerleşik politika HEAD'deki seçimin kopyasıyla aynı seçimleri verir
  (özellik testi) ve seçimleri emir olarak verilince aynısı çıkar; ülke senaryosunda
  (baseline, together) 120 ayın kayıttaki hamleleri `Script` ile oynatılınca aynı dünya
  ve aynı kayıt.
- **Yapılmadı**: oyuncu girdisi, ağ, `Deserialize` (Purchase/Build/Lot yalnız
  `Serialize`), aylık karma, görünürlük sınırı.

**Bit bit aynı kalması gerekenler (iskelet adımı):** anahtar yokken ve anahtar boş
(`"moves": {}`) iken: bütün `MonthReport` alanları ve sıraları, olaylar, `company-trace
check` 100/100 ve 20/20 **yeniden kaydetmeden**, bütün testler dokunulmadan. Yeni
alanlar boşken yazılmaz.

## 4. Bahsin ekonomisi

Bahis = önceden kapasite kurmak. Ekonomi yazınında kapasite, sonra fiyatla yarışılan
oyunda asıl stratejik koldur (Kreps–Scheinkman); geri dönülmez olduğu için inandırıcı
bir tehdittir (Spence, Dixit). Geri dönülmezlik ve bedel yoksa bahis yoktur.

### 4.1 Girişim (venture)

- Firma `f`, ay `t` sonunda, açık (`capacity > 0`) bir tesise `k ≥ 1` seviye
  kurdurur. Bedel `k × lp × iş_yeri_değeri(r, t)`, o ay kasadan çıkar (aşama 2'de
  krediyle). Yapım `venture_build_months = 12` ay; biten seviyeler `f`'nindir. İptal
  yok.
- Aynı ay birden çok girişim olabilir, farklı bölgelerde de. Sınır: bir firma bir
  tesiste ayda en çok bir girişim; toplam bedel nakit kuralını (§4.4) geçmeli.
- Aynı tesisi aynı ay iki firma isterse ikisi de yapılır (bahis budur), ama ikinci
  firma birincinin girişimini ancak gelecek ay görür.
- Tesisin kendi büyümesi (`finance::wanted_places`) bağımsızlar için kalır: sepetin
  tabanı. Firma girişimi olan tesiste aynı ay tesis büyümesi olmaz.

### 4.2 Tahmin (aşama 0'dan sonra düzeltilmiş)

Her tesis `(r, k)` için, ay sonu Gözlem'inden, birim/ay:

```
A(r,k) = U + S + M + T − I_ulaşan − Q_görünen
U  = karşılanmayan sipariş: talep − satış − karşılanmayan yurt dışı isteği,
     eksi başka bölgeden kıtlıkla gelen (yani gerçekten hiç karşılanmayan)
S  = bastırılmış ek hane talebi: fiyat > baz iken ek_talep × (fiyat − baz) ÷ baz
M  = kıtlık ithalatı (yurt dışından, `RouteKind::Shortage`)
T  = eğilim: (talep_t − talep_{t−12}) × eğilim_bps ÷ 10.000
I_ulaşan = boş kapasite birimi, yalnız varış maliyeti (birim maliyet + taşıma)
     bu bölgenin fiyatını aşmayan bölgelerinkiler
Q_görünen = süren yapımların birimi (gerçek yapımlar herkese; girişimler karaktere göre)
seviye = ⌈A × pay_bps ÷ 10.000 ÷ (lp × üretim/iş)⌉
```

Kapılar: fiyat ≥ baz; seviye başına son 12 ay kârıyla geri ödeme + 12 ≤ karakterin
sınırı; nakit kuralı. Aşama 0 ulusal sürümü ölçtü (`I` = bütün boş kapasite) ve
bugünkü ülkede neredeyse hep eksi buldu (§7.3); `I_ulaşan` bunun düzeltmesi, aşama
1c'den önce aynı düzenekle ölçülecek.

| karakter | eğilim_bps | rakip yapımlarını görür | pay_bps | geri ödeme sınırı |
|---|---|---|---|---|
| atılgan | 10.000 | hayır (yalnız kendi) | 10.000 | 144 |
| temkinli | 0 | hepsini, gecikmesiz | 4.000 | 64 |
| uzman, Marmaralı, genelci | 5.000 | 3 ay gecikmeyle | 7.000 | 96 |
| herkes, sepet zincirinde (karar 2) | 0 | hepsini, gecikmesiz | 4.000 | min(kendi, 64) |

Sepet zinciri: gıda, tahıl, bahçe, yakıt, kömür, dokuma, konfeksiyon (s37 tanımı).
Uzman yalnız tarım-gıdada, Marmaralı yalnız Marmara'da kurar.

### 4.3 Yaş sırası (vintage)

Her tesisin defteri seviyeleri biten aylarına göre (kohort) tutar.

- **Çalışan seviye** `W = min(L, ⌈iş ÷ lp⌉)`. İşler en eski kohorttan başlayarak
  doldurulur. Kısmen çalışan kohortta her sahibin payı `⌊kalan × n_sahip ÷ n_kohort⌋`;
  artan seviyeler tohumlu kurayla.
- **Kâr payı** çalışan seviyelere bölünür (`Holdings::split`'in W'li sürümü). Boş
  seviye kâr payı almaz.
- **Zarar payı** bütün seviyelere bölünür (bugünkü gibi `L`).
- **Kaldırma** (`closing_places`): önce en yeni boş seviyeler.
- Sonuç: kuran, bahsini taşır. Ortaklar yeni boş seviyelerin bedelini ödemez.
  Victoria 3'te sahiplik seviye seviyedir ama kâr eşit bölünür; bu bizim farkımız
  (karar 5).

### 4.4 Nakit kuralı ve gecikme

Her iş (girişim, satın alma, açık artırma) sonrası:

```
harcanabilir ≥ R = gelecek ayın taksitleri + 3 × max(Z12, ⌊C × 875 ÷ 10.000⌋)
Z12 = son 12 ayın en büyük aylık zarar payı
C   = tutulan ve kurulmakta olan bütün seviyelerin aylık gider payı;
      kurulmakta olan seviye için tesisin bugünkü seviye başına gideri × k
```

875 = normal marj: satış bir marj kadar düşerse tesis zarara geçer; üç ay o zararı
taşıyacak nakit. **Gecikme:** ödenemeyen zarar payı firmanın tesise borcu olur, sonraki
kâr paylarından önce ödenir; `missed_months = 3` ay üst üste kalırsa ya da borç >
varlık olursa iflas (kredinin batma kuralıyla aynı). Bugün ödenemeyen ilk kuruş
batırıyor.

### 4.5 Yapım bedeli (karar 4)

Aşama 0: seviyenin geri ödemesi ortalama 15 ay (< 24), bir seviyelik kredinin taksidi
seviyenin kasada kalan kâr payının 0,33'ü. İlke: **normal marjda, tamamen krediyle
kurulan bir seviye, ortak karakterin karşılama kuralını (1,5×) tam karşılasın.** Yani
taksit ÷ kalan kâr payı = 1 ÷ 1,5 = 0,67. Taksit bedelle orantılı, bugün 0,33; bedel
**2 katı**: `place_cost_wages` 6 → 12, geri ödeme ~30 ay. Böylece atılgan (1×) borçla
kurabildiğinin sınırında oynar, marj üçte bir düşünce taksit geliri aşar. Bu sayı
iflas sayısına göre ayarlanmadı. Türe göre fark büyük (taksit ÷ pay 0,1–0,7); türe
göre sermaye yoğunluğu ayrı bir sonraki karar.

### 4.6 Kredi beklenen gelire (aşama 2)

Girişim için sınır, finanse edilen seviyelerin beklenen kasada kalan geliri:
`gelir_yeni = ⌊π12 × k × keep_bps ÷ 10.000 × kesinti_bps ÷ 10.000⌋`, `π12` tesisin son
12 ay seviye başına kârı. Koşul: `(gelir_geçmiş + gelir_yeni) × 10.000 ≥ karşılama_bps ×
(bütün taksitler)`. Kesinti: atılgan 10.000, orta 7.500, temkinli 5.000. Böylece yeni
firma ilk yıl da borçlanabilir (bugün sınır geçmiş gelire bağlı, ilk 12 ay sıfır).

## 5. Sahip adına verilen kararlar

Sahip "evet ... başla" dedi; öneriler kabul edildi. Hepsi **sahip adına verilen karar**:

1. Süren yapımlar herkese açık. Atılgan rakiplerininkine bakmaz, temkinli hepsini
   hemen görür, ötekiler 3 ay gecikmeyle.
2. Sepet zinciri başta korunur: orada herkes temkinli eşiklerle tahmin eder.
3. Sağlıklı iflas: 500 aylık oyunda 0,3–3. Bir karakterin oyunların yarısından
   fazlasında batması fazla.
4. Yapım bedeli yalnız aşama 0 geri ödemeyi 24 aydan kısa gösterirse, ilkeden
   artırılır. Gösterdi (15 ay); ilke §4.5, bedel ×2.
5. Boş seviyeyi kuran taşır (yaş sırası), Vic3 gibi eşit paylaşma değil.

Yeni:

6. Tahmin ulusal değil bölgesel; boş kapasite yalnız ulaşabiliyorsa sayılır (aşama 0
   ulusal sürümü çürüttü).
7. Nakit kuralı geleceğin gider payıyla; ödenemeyen zarar payı önce borç olur, hemen
   batırmaz (aşama 0: geçmişe bakan kural iki iflası durdurmuyordu).
8. Oyuncu kalıcı, koşullu emir verir; emir bilgisayarla aynı Gözlem'le adımın içinde
   değerlendirilir (bilgi eşitliği).
9. Çözücüde oyuncuya öncelik yok; aynı tohumlu kura.
10. İskelet ayrı, saf yeniden düzenleme adımıdır; davranış değiştiren hiçbir şey onunla
    aynı commit'e girmez.

## 6. Aşamalar

| aşama | iş | başarı | durdur |
|---|---|---|---|
| 0 | ölçüm (bu iş) | tablolar §7 | — |
| 1a | iskelet: `Move`, `Observation`, `Policy`, `Orders`, çözücü; bugünkü davranış onunla | anahtar yokken ve boşken bit bit aynı; iz denetimi 100/100, 20/20 kaydetmeden; testler dokunulmadan | bir commit'te temiz incelenemiyorsa böl |
| 1b | yapım bedeli ×2 (§4.5), tek başına ölçülür | sepet <%95 bölge-ay 0 (24+), gıda en düşük ≥ 9.500 bps, işsizlik kontrolden 2 SH'den fazla kötü değil, 72+ girdi eksiği 0; geri ödeme ≥ 24 ay | güvenceler kırılırsa açılmaz, sahibe |
| 1c | `I_ulaşan` ölçümü, sonra girişim + yaş sırası + nakit kuralı + gecikme (kendi parasıyla) | iflas 0,3–3 /oyun; hiçbir karakter oyunların %50'sinden fazlasında batmıyor ve birinci olmuyor (bugün atılgan %100 birinci); boş seviye payı kontrolün +5 puanını aşmıyor; güvenceler 1b gibi | iki ilkeli denemede iflas 0 ya da tek kazanan sürerse durup sahibe |
| 2 | kredi beklenen gelire, `Borrow`/`Repay` hamleleri | 1c'ninkiler + temerrüt olan oyun > 0; hazine hiç eksiye inmez | — |
| 3 | çıkış (seviye satışı), fiyat duruşu / boş kapasite değişken maliyette (fiyat savaşı) | rakip yenilip çekilen oyun > 0 | sepet güvencesi kırılırsa kapalı |
| 4 | düşmanca alım, oyuncu şirketi, çok oyunculu | ayrı planlar | — |

**Sıra (2026-12-07 akşamı güncellendi):** iskelet (1a, yapıldı) → girişim + yaş sırası
+ nakit kuralı + gecikme (1c, bu iş; yapım bedeli 1b yalnız ölçülür) → **inşaat
sektörü** (§9) → yoksul başlangıç → **lojistik** (§10). Kredi (2) ve sonrası bunların
arkasından; sahip sırayı değiştirebilir.

**Güvence testleri.** Anahtar kapalıyken bütün testler aynen kalır. Anahtar
`country.json`'da açılınca, şunlar bugün de karakter/kredi açılınca kırılıyor ve
**fikstür kopyasına** taşınmalı (değiştirilmeden, eski kurallarla koşar):
`the_quick_country_trace_matches_the_record`, `a_tie_at_the_auction_is_broken_by_the_seeded_draw`,
`the_plain_character_changes_nothing`, `without_characters_everyone_uses_the_common_rule`,
kayıt ve hazine eşitliği testleri. Sepet, gıda, girdi eksiği ve "yalnız yenilen tesis
durur" güvenceleri açık anahtarla da geçmeli.

**Yeni güvenceler:** (a) anahtar yok = anahtar boş = bugünkü oyun (iz karşılaştırması);
(b) aynı hamle listesi, politika kaynağından ve emir kaynağından gelince aynı dünyayı
verir; (c) geçersiz emir (kasa yetmez, yanlış tesis, teklif yok, nakit kuralı) reddedilir,
ay sürer; (d) iki simülasyon aynı emirlerle aynı ay karmasını verir; (e) yaş sırası:
kâr payı yalnız çalışan seviyelere, zarar bütün seviyelere, kaldırma en yeniden; her ay
para tam tutar.

## 7. Aşama 0 ölçümü (2026-12-07)

Davranış değişmedi; `country.json` değişmedi. Düzenek `target/backup/s38/`
(`exp/` = s37'nin kural kurucusu + yeni ölçüler; `analyze38.py`); tam tablo
`out/table-s38.md`. A = `country.json`, 50 oyun × 500 ay ve 20 tohum × (baseline,
together). D = s36'nın D'si (beş karakter + `luck.start`/`luck.foreign` + kredi). Ek
görünüm: D + yoksul başlangıç P1, P3 (s37). Ölçüler 24. aydan sonra.

### 7.1 Seviyenin geri ödemesi ve bir seviyelik kredi

Geri ödeme = seviye bedeli (`lp × iş_yeri_değeri`) ÷ çalışan seviye başına aylık kâr
(`kâr × lp ÷ iş`), toplamların oranı. Taksit: 875/96 kredisinin ilk taksiti; pay: seviye
başına kâr payı × 0,75 (kasada kalan).

| tür | geri ödeme ay A | fiyat baz ±%5 iken | zarar ayı payı | taksit ÷ kalan pay |
|---|---|---|---|---|
| gıda | 23,7 | 23,7 | %0 | 0,5 |
| tahıl | 28,7 | 29,0 | %0 | 0,7 |
| bahçe | 26,4 | 27,2 | %0 | 0,6 |
| yakıt | 6,6 | 6,6 | %0 | 0,1 |
| kömür | 7,1 | 7,2 | %0 | 0,2 |
| demir | 10,0 | 10,0 | %0 | 0,2 |
| petrol | 14,1 | 14,1 | %0 | 0,3 |
| kimya | 18,4 | 19,7 | %0 | 0,4 |
| gübre | 9,3 | 11,0 | %1 | 0,2 |
| patlayıcı | 16,6 | 17,9 | %0 | 0,4 |
| plastik | 13,5 | 14,5 | %0 | 0,3 |
| çelik | 12,7 | 13,3 | %0 | 0,3 |
| alet | 14,8 | 19,1 | %1 | 0,3 |
| ev eşyası | 7,2 | 7,2 | %0 | 0,2 |
| pamuk | 11,8 | 11,8 | %0 | 0,3 |
| dokuma | 10,4 | 10,4 | %0 | 0,2 |
| konfeksiyon | 5,3 | 5,3 | %0 | 0,1 |
| orman | 24,2 | 29,3 | %3 | 0,5 |
| kereste | 24,6 | 30,4 | %1 | 0,6 |
| mobilya | 10,1 | 10,3 | %0 | 0,2 |
| **hepsi** | **14,9** | **15,3** | | **0,33** |

Tohumlarda (40 oyun) aynı: 14,8 / 15,3 / 0,33. D: 13,9 / 14,5 / 0,32. Yoksul
başlangıç: P1 9,6 / 14,7 / 0,22; P3 7,0 / 12,4 / 0,16. Fiyat zamanın %75–100'ünde bazın
±%5'inde; tesis-ayların %0–3'ü zararda (D'de alet %10).

### 7.2 Boş seviyeler (iş yeri − iş, tam seviye)

| yıl | A: iş yeri / iş / kadro | A: boş seviye payı | A: boş seviyelere giden kâr payı | A: firmaların kâr payında | D: boş seviye / kâr payı |
|---|---|---|---|---|---|
| 1 | 7.968 / 6.862 / 5.862 | %12,2 | %11,3 | – | %12,3 / %6,3 |
| 3 | 8.044 / 6.888 / 5.754 | %13,1 | %12,1 | %11,9 | %12,4 / %10,8 |
| 10 | 8.163 / 6.871 / 5.775 | %15,1 | %14,3 | %13,7 | %16,3 / %15,4 |
| 20 | 8.308 / 6.900 / 5.800 | %16,2 | %14,9 | %13,8 | %17,7 / %16,7 |
| 41 | 8.503 / 6.974 / 5.875 | %17,4 | %15,5 | %15,0 | %18,7 / %17,1 |

İş yeri 40 yılda +%7, iş +%2: kurulan yerin çoğu boş kalıyor ve kâr payı alıyor. P3'te
41. yılda boş seviye %21,2, kâr payının %21,1'i.

### 7.3 Tahmin ne önerirdi (sanal; oyuna dokunmadı)

Tahmin §4.2'nin **ulusal** sürümü: mal başına `U` (bölgelerin toplamı, başka bölgeden
kıtlıkla gelen düşülür), `S`, `M`, `T`, `I` = bütün boş kapasite, `Q` = gerçek yapımlar
+ karakterin gördüğü sanal girişimler (12 ay sonra düşer). Yer: izinli, açık, fiyatı ≥
baz, geri ödemesi sınırı geçen tesislerden karşılanmayan siparişi en büyük olan.

| ölçü (oyun başına) | A | A tohum | D | D + P1 | D + P3 |
|---|---|---|---|---|---|
| öneri: atılgan / temkinli / uzman / Marmaralı / genelci | 45 / 17 / 0,1 / 0,1 / 27 | 51 / 25 / 0 / 0 / 34 | 80 / 20 / 0 / 0,6 / 49 | 526 / 66 / 19 / 45 / 203 | 440 / 86 / 30 / 50 / 214 |
| atılganın önerisi: seviye; bedel M TL | 2,4; 0,12 | 2,0; 0,11 | 2,0; 0,22 | 11,1; 3,38 | 7,0; 2,01 |
| en sık yer (atılgan) | Güneydoğu petrol %81 | %85 | %82 | petrol %35, demir %20, çelik %18 | petrol %40, demir %15 |
| ≥ 2 karakterin aynı mal-aya koştuğu pay | %47 | %52 | %44 | %32 | %42 |
| önerilen birim ÷ ölçülen açık | 1,01 | 1,92 | 1,09 | 0,30 | 0,40 |
| ÷ (açık + 12 ayda gerçekleşen talep artışı) | 0,83 | 1,80 | 0,92 | 0,26 | 0,31 |
| öneriler gerçekleşeni aştı (mal-ay payı) | %54 | %75 | %53 | %11 | %19 |
| oyunun kendi firma kurdurmaları (seviye) | 412 | 304 | 439 | 1.119 | 1.577 |

**Neden bu kadar az (tek oyun, A, 24+ ay ortalaması, birim/ay):** her malda ülkenin boş
kapasitesi talebin %20–30'u (gıda 15.077 / 58.967, tahıl 14.263 / 41.314, ev eşyası
18.737 / 72.237). Karşılanmayan sipariş görünen her malda başka bölgeden kıtlıkla
karşılanıyor (bahçe 13.452 / 13.447, kömür 35.058 / 35.058, pamuk 34.363 / 34.357). Bastırılmış
talep ~0 (fiyat bazda). Açık yalnız petrolde artı (kıtlık ithalatı 3.650; ayların
%34'ü) ve ormanda (%3). Bölgeler arası birim maliyet farkı küçük: satılan malın ortalama
maliyeti en ucuz bölgenin %0–22 üstünde (kereste %22, kimya %15, dokuma %10, tahıl %9,
öbürleri ≤ %8); yani "ucuz bölgede kurup pazarı alma" fırsatı da dar.

**Sonuç:** bugünkü durgun ülkede doğru tahmin "kurma" der; firmalar arasında kapasite
yarışı yok, çünkü talep artmıyor (satış 40 yılda %4) ve her yerde boş yer var. Yoksul
başlangıçta tahmin canlı ve gerçekleşen açığın altında kalıyor (0,26–0,40), yani
karakterler aşırı kurmuyor; aşma ancak şanslı/büyüyen oyunlarda görünüyor. Bahis oyunu
talebin oynadığı yerde (büyüme, şok, kıt başlangıç) doğar. Uzman ve Marmaralı bugünkü
ülkede neredeyse hiç önermiyor: tercihleri açık olmayan yerde.

### 7.4 Nakit kuralı iki P3 iflasını durdurur muydu

Atılgan (yuva 0), D + P3, tohum 18 baseline ve tohum 1 together; `target/backup/s38/out/cash-*.txt`.

| ay | tohum 18: iş (TL) | kapanış kasası | zarar payı | tohum 1: iş | kapanış | zarar payı |
|---|---|---|---|---|---|---|
| 12 | kurdurma 140.220 | 13.851 | 0 | kurdurma 149.688 | 4.383 | 0 |
| 13 | kurdurma 11.400 | 2.451 | 0 | kurdurma 1.620 | 2.763 | 0 |
| 14 | satın alma 2.088 | 363 | 0 | kurdurma 1.020 | 1.743 | 0 |
| 15 | – | 237 | 126 | satın alma 1.107 | 637 | 0 |
| 16 | – | 85 | 152 | kurdurma 594 | 42 | 0,5 |
| 17 | – | 0 | 85 + 79 ödenmedi: **iflas** | – | 27 | 15 |
| 18 | | | | – | 0 | 27 + 1,7 ödenmedi: **iflas** |
| 19 | (yapım bitti) gider payı 36.077/ay | | | gider payı 38.694/ay | | |

- **Geçmişe bakan eşik (taslak, `3 × Z12`)**: işlerin hepsinde 0 (zarar geçmişi yok).
  Hiçbir işi durdurmazdı.
- **Bugünkü gider payıyla (`3 × gider × 875/10.000`)**: işlerin hepsinde 0 (henüz
  seviyesi yok). Durdurmazdı.
- **Gecikme kuralı**: ödenmeyen 79 TL ve 1,7 TL borç olarak beklerdi; yapım 19. ayda
  bitiyor ve s37'ye göre ölü firmaya ayda 4–27 bin TL kâr payı geliyordu. İkisi de
  yaşardı.
- **Geleceğin gider payıyla (§4.4)**, `C` 19. ayın gider payıyla tahmin edilirse
  (**tahmin, ölçüm değil**): tohum 18'de `R` ≈ 9.470 TL; 12. ay işi geçer (13.851),
  13. ve 14. ay işleri durur, firma 13.851 TL ile kalır, zarar payları toplam 363 TL.
  Tohum 1'de `R` ≈ 10.157 TL; 12. ay işi ~%4 küçülmek zorunda kalır, sonrakiler durur.

### 7.5 Karar 4'ün hükmü

Geri ödeme 15 ay < 24 ay; taksit kalan payın üçte biri; tesis-ayların %0–3'ü zararda;
boş seviye bedava. **Bugünkü bedelle yanlış bahis acıtmaz.** İlkeli bedel §4.5: ×2
(`place_cost_wages` 12). Kendi başına iflas yaratmaz (ölçülecek, aşama 1b); bahsin
acıtması için yaş sırası ve krediyle birlikte gerekir.

### Doğrulanmamış / sınırlar

- Sanal girişimler oyuna girmediği için gerçek oyunda açığı kapatan tesis büyümesiyle
  yarışmıyor; öneri sayıları ilk dereceden bir tahmin.
- "Ölçülen açık" ulusal; bölgesel `I_ulaşan` ölçülmedi.
- Bir seviyelik kredi oranı ilk taksitle; faiz kalan borçla düştüğü için sonraki
  taksitler küçük.
- §7.4'teki `R`, yapım bittikten sonraki gider payından tahmin; kural yazılınca kendi
  hesabı (tesisin seviye başına gideri × k) farklı çıkabilir.
- Yer seçiminde eşitlik en küçük bölge numarasıyla (yalnız ölçüm; kuralda tohumlu kura).

## 8. Araştırma notları

Kaynaklar 2026-12-07'de okundu; okunamayanlar işaretli.

**Aynı düğmeler (mimari).**
- OpenTTD: oyuncu, yapay zekâ, oyun betiği ve yönetim portunun işleri ağda dağıtılan
  komutlardır; sunucu komutu bir ağ karesine koyar, herkes aynı karede aynı sırayla
  çalıştırır; ayrışma, rastgele sayı durumunun karmasıyla yakalanır
  (https://andythenorth.github.io/OpenTTD/docs/desync.html). Yapay zekânın kredi
  ayarı bile komuttur (`ScriptCompany::SetLoanAmount` → `IncreaseLoan/DecreaseLoan`,
  https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/script/api/script_company.cpp).
  "Test modu" komutu çalıştırmadan tutup tutmadığını ve bedelini söyler
  (https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/script/api/script_testmode.hpp).
  İflas merdiveni: aylarca borç batağı → uyarı → şirket rakiplere satışa çıkar →
  silinir; yapay zekâ/oyuncu ayrımı yok (https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/economy.cpp).
  → Bizde: tek hamle tipi, denetimin "dene" sürümü, aynı iflas yolu.
- Age of Empires: komut N. turda verilir, N+2'de çalışır; rastgele sayılar tohumlu ve
  eş (https://www.gamedeveloper.com/programming/1500-archers-on-a-28-8-network-programming-in-age-of-empires-and-beyond).
  Factorio: yalnız kullanıcı girdisi gönderilir; ayrışmada rapor ve "her kare kaydet"
  hata ayıklama kipi (https://wiki.factorio.com/Desynchronization). → §3.3.
- Victoria 3: hükümet inşaatını oyuncu seçer; özel inşaatı haneler yatırım
  havuzundan seçer, iptal edilemez, sırayla kurulur; havuz kuyruktaki binaların fiyata
  etkisini hesaba katar (https://paradoxinteractive.com/games/victoria-3/news/dev-diary-71-autonomous-investment-in-1-2).
  Binalar ücret ve kadroyu kendi yönetir (1.2 değişiklik listesi,
  https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-78-update-1-2-changelog).
  1.7'den beri sahiplik seviye seviye (DD110), 1.8'den beri şirketler bina sahibi
  (DD127). Boş binanın küçülmesi ve aşırı kurmanın fiyatı düşürmesi yalnız hafızadan
  (**doğrulanmadı**). → Tesisler kendi oynar, baş yalnız sermaye kararı verir;
  girişim iptal edilemez.

**Hangi kararlar oyunu kurar.**
- Offworld Trading Company: borç sınırsız ama faizi borç/varlık oranına bağlı not
  basamaklarıyla tırmanır (AAA %2–6, D %30); kalıcı ceza yerine geri dönülebilir ama
  tırmanan ceza (https://designer-notes.com/otc-designer-notes-5-debt). Hisse alımıyla
  devralma; hedef uyarılır, saldıran uyarılmaz; yenilen şirket yalnız para kazanan basit
  bir yan şirket olur (https://www.designer-notes.com/?p=1149). → Kredi aşama 2'de
  borç/varlığa bağlanabilir; düşmanca alım aşama 4'te bu yapıyla.
- Capitalism Lab: rakipler "genişleme saldırganlığı", "fiyat saldırganlığı", uzmanlık,
  başlangıç sermayesi ve odak türleriyle ayarlanır
  (https://www.capitalismlab.com/cap_lab_files/scripts/sample_script_competitors.txt).
  → Karakter = tek politikanın sayıları.
- Railroad Tycoon II: tahvil, hisse geri alımı, birleşme, iflas; hisse oyunu hat
  kurmaktan önemli olabiliyor (https://filfre.net/2025/01/railroad-tycoon-ii).
  Kredili hisse alımı zincirleme iflasa yol açıyor (aynı kaynak, oyuncu anlatımı).
- İktisat: kapasite önceden bağlanınca fiyat yarışı Cournot sonucuna iner; kapasite
  asıl koldur (Kreps–Scheinkman 1983,
  https://www.gsb.stanford.edu/faculty-research/publications/quantity-pre-commitment-bertrand-competition-yield-cournot-outcomes);
  boş kapasite girişi caydırmak için kurulabilir, inandırıcılığı geri dönülmezlikten
  (Spence 1977, https://econpapers.repec.org/RePEc:rje:bellje:v:8:y:1977:i:autumn:p:534-544;
  Dixit 1980, https://ideas.repec.org/a/ecj/econjl/v90y1980i357p95-106.html).
  → Girişim iptal edilemez, bedeli gerçek; boş kapasitenin sahibine maliyeti olmalı.

**Tasarımı değiştirenler:** (1) oyuncu emri bilgisayarla aynı denetimden geçer ve
"dene" sürümü vardır (OpenTTD); (2) bilgi eşitliği için koşullu emir (§3.2); (3)
başarısızlık kademeli ve görünür: gecikme → iflas (OpenTTD merdiveni, OTC notları);
(4) karakter sayılarla (Capitalism Lab); (5) bahis yalnız geri dönülmez ve bedelli
kapasiteyle anlamlı (Spence/Dixit) → yapım bedeli ve yaş sırası; (6) "hiçbir şey
yapma" açık bir hamle ve bazen kazanmalı (OTC'de borçsuz oyuncu).

Okunamayan: docs.openttd.org, Victoria 3 vikisi ve forum günlük sayfaları (forum
alıntıları arama özetlerinden). Capitalism Lab'da düşmanca alım ve OTC yapay zekâsının
oyuncuyla aynı hamleleri kullandığı **doğrulanmadı**.

## 9. İnşaat sektörü (tasarım, 2026-12-07; sıradaki iş)

Sahibin sözü: "inşaatı başka bir sektöre atsak mı". Kabul edildi. Bu işte yalnız fiş
yeri bırakıldı (§3.6: her yapım bölgenin "inşaat siparişi" adımından geçer, bugün
sınırsız kapasiteyle hepsini hemen verir); sektörün kendisi sonraki işte yazılır.

### 9.1 Ne

- **Tesis.** Her bölgede bir inşaat tesisi (`construction`), öbür türlerle aynı model:
  bölgede her türden tek tesis, seviyeli, seviyeler tek tek sahipli (bağımsız, firma,
  devlet), yaş sırası ve zarar paylaşımı aynı.
- **Ürünü: aylık inşaat kapasitesi** (iş yeri/ay). Mal değil, taşınmaz (`trade:
  "local"` gibi; başka bölgeye gönderilemez). Stok tutmaz: o ay kullanılmayan kapasite
  yanar.
- **Girdileri** (`country.json`'da var olan mallar): kereste (`lumber`), çelik (`steel`;
  "demir/çelik" — oyunda işlenmiş demir yalnız çelik, demir cevheri doğrudan kullanılmaz)
  ve alet (`tools`). İşçi çalıştırır (genel iş, ücret bölgenin ücreti + prim, öbür
  tesisler gibi).
- **Bütün yapımlar ondan geçer:** firma girişimi, tesisin kendi büyümesi, yeniden
  kuruluş, devlet yapımı. Her biri kendi bölgesinin kapasitesini kullanır.

### 9.2 Para nereye gider (para tutar)

Bugün yapım bedeli `iş yeri × iş_yeri_değeri`, `iş_yeri_değeri = genel ücret ×
place_cost_wages` (6). Para ödeyenden tesise, tesisten "yapım" (`construction`) olarak
çıkar ve **kimseye gitmez** (ekonomiden çıkar; `books.rs::is_cash_balanced` yalnız
çıkışı sayar). İnşaat sektörüyle bu çıkış kapanır:

```
yapım bedeli (iş yeri başına) = inşaatın fiyatı (pazar fiyatı kuralı, öbür mallar gibi)
inşaatın birim maliyeti = malzeme + ücret
  malzeme = a_kereste × fiyat_kereste + a_çelik × fiyat_çelik + a_alet × fiyat_alet
  ücret   = iş yeri başına emek × ücret
kâr = fiyat − birim maliyet (normal marj 875)
```

Oranlar başlangıçta bugünkü bedeli verecek biçimde kurulur (başlangıç fiyatlarıyla):
iş yeri değerinin ~%45'i ücret, ~%45'i malzeme (kereste %25, çelik %15, alet %5),
~%10'u marj; birimler (`amount_bps`) bu paylardan ve başlangıç fiyatlarından türetilir
(ilke: bugünkü oyunun yapım bedeli değişmesin, yalnız nereye gittiği değişsin).
Ödeyenin parası inşaat tesisinin satışıdır; tesis ücreti hanelere, malzemeyi
üreticilere öder, kârı sahiplerine dağıtır. Böylece para tam tutar ve denetim
(`is_cash_balanced`) "yapım" çıkışı yerine inşaat tesisinin satışını görür.
`place_cost_wages` (§4.5 sorusu) bu sektörde "iş yeri başına emek + malzeme" olur;
6 ya da 12 sorusu malzeme ve emek miktarı sorusuna dönüşür.

### 9.3 Sıra (kapasite yetmezse)

- Ay `t`'nin siparişleri bölge bölge toplanır. Her siparişin bir **teklif fiyatı**
  vardır (iş yeri başına): tesisin kendi büyümesi, yeniden kuruluş ve devlet liste
  fiyatını öder; firma girişimi liste fiyatının üstünde teklif verebilir (karakterin
  sayısı: atılgan yüksek, temkinli liste).
- Sıra: **önce teklif fiyatı (yüksek önce), sonra tohumlu kura**
  (`choose::draw(tie_seed, ay, (firma, bölge, tür))`; devlet ve tesis kendi numarasıyla).
  Numara ya da geliş sırası bakılmaz (aynı adımlı çok oyunculu için şart).
- Kapasite sırayla dağıtılır, tam seviye olarak; yetmeyen sipariş kısmen başlar,
  kalanı kuyrukta bekler. Kuyruk her ay aynı kurala göre yeniden sıralanır (bekleyen
  siparişe öncelik yok; isteyen teklifini artırabilir — ayrı hamle). Firmaların
  birbirinin önünü kesmesi buradan gelir: kalabalık bölgede yüksek teklif veren önce
  kurar, öbürünün yapımı gecikir.
- Yapım süresi kapasitenin verildiği aydan sayılır; kuyrukta beklenen ay ayrıca.
- Para: girişimde baştan ödenir (karar değişmez) ama inşaat tesisine **verilen
  kapasite kadar** geçer; kuyrukta bekleyen kısmı emanette durur (firmanın varlığı
  sayılır, kasası değil).

### 9.4 Ödeyen batarsa

- Emanetteki (henüz kapasite verilmemiş) para firmanın tasfiye kasasına döner, sipariş
  silinir (`owner_bankrupt` kaydı).
- Kapasitesi verilmiş, süren kısım biter; biten seviyeler açık artırmada firmanın
  partisi gibi satılır (bugünkü iflas yolu; alan çıkmazsa bağımsız).
- Bu işte (fiş yeri) emanet yok: sipariş hemen verildiği için batan firmanın süren
  girişimi §3.6'daki kurala göre kesilir.

### 9.5 Patlama ve çöküş

İnşaat siparişi kereste, çelik ve alet talebidir. Yapım patlamasında bu üç malın
talebi ve fiyatı yükselir (ormancılık, kereste, demir cevheri, kömür, çelik, alet
zincirine yayılır); yapım kesilince inşaat tesisinin seviyeleri boş kalır (yaş
sırasıyla zararını kuranı taşır) ve malzeme talebi düşer: çöküş zincire yayılır.

### 9.6 Yapılacak (sonraki iş) ve sınırlar

- Tür: `construction` (seviyeli, `trade: local`, mal yerine kapasite); fiş yeri
  `construction::order`'ın içine kapasite, malzeme ve sıra girer; çağıranlar değişmez.
- Ölçüm: sepet/gıda güvenceleri, kereste-çelik-alet fiyatının oynaması, kuyrukta
  bekleyen ay, kim önce kurdu.
- Bilinmeyen: başlangıçta inşaat tesisinin boyu (bugünkü yapım hızından: ülke
  ortalaması ayda ~20–30 iş yeri, yoksul başlangıçta çok daha fazla) ve kapasite
  yanarken boş seviyenin sahibine yükü.

## 10. Lojistik sektörü (tasarım, sonraki aşama)

Sahibin sözü: "lojistik var; fabrikalar lojistik yese harika olur; oyuna demir yolu
liman ekleriz, onlar da kaynak tüketir".

### 10.1 Bugünkü taşıma

- Her taşınan malın birim başına adım ücreti var (`country.json` `goods[].trade.freight`:
  tahıl 15, meyve 20, kömür 40, demir cevheri 40, ham petrol 30, kimyasal 25, gübre 20,
  patlayıcı 25, plastik 20, çelik 40, alet 30, pamuk 15, kumaş 15, tomruk 30, kereste
  20 kuruş; gıda, ısınma yakıtı, ev eşyası, giysi, mobilya yerel).
- Yurt içi: `trade::freights` komşuluk grafında (`trade.neighbors`) en kısa yolun adım
  sayısı × ücret. Alıcı öder (`trade.rs::total`: "taşımacıya ödenen"); para kimseye
  gitmez (ekonomiden çıkar).
- Yurt dışı: deniz ücreti = pazarın kapıya adımı (`foreign.markets[].steps`) × ücret,
  iç ücret = kapıdan bölgeye yol (`trade/abroad.rs`: `sea_freight`, `inland_freight`).
  Kapılar: Marmara, Ege, Akdeniz, Karadeniz, Doğu Anadolu, Güneydoğu Anadolu.

### 10.2 Ne

- **Demir yolu**: her bölgede bir tesis, ürünü kara taşıma kapasitesi (birim-adım/ay);
  girdileri kömür, çelik, alet; işçi çalıştırır.
- **Liman**: kıyı bölgelerinde (Marmara, Ege, Akdeniz, Karadeniz) bir tesis, ürünü
  ithalat/ihracat kapasitesi (birim/ay); girdileri kömür (yakıt; oyunda ayrı gemi yakıtı
  malı yok, ısınma yakıtı hanelere yerel) ve kereste. Doğu ve Güneydoğu kara kapısı olarak
  kalır (demir yolu taşır).
- **Tesisler taşıma "yer":** bir gönderi, yolundaki her bölgenin demir yolundan adım
  başına birim kapasite kullanır; yurt dışı gönderi kapı bölgesinin limanından.
- **Eşleme:** bugünkü adım ücreti demir yolunun **taban fiyatı** olur (birim-adım
  başına, mal başına bugünkü sayı); alıcının ödediği taşıma ücreti demir yolunun
  satışıdır, ücret ve girdi olarak ekonomiye döner (bugünkü çıkış kapanır, §9.2 gibi).
  Deniz ücreti limanın fiyatı, iç ücret demir yolunun.

### 10.3 Kapasite aşılınca (önerim, sahibe)

**Mal durmaz, taşıma pahalanır.** Kapasite aşılınca ücret pazar fiyatı kuralıyla
(doluluk yükseldikçe adım adım) artar; gönderi yine gider. Sebep: sepet bölgeler arası
gönderiye bağlı (meyve yalnız Akdeniz, Ege, Karadeniz'de yetişiyor; kömür yalnız
Karadeniz'de; demir İç ve Doğu Anadolu'da). Kapasite sert sınır olursa bir demir yolu
darboğazı gıda ve ısınmayı keser ve sepet güvencesi kırılır. Pahalı taşıma ise
uzaktaki alıcıyı yerel ya da yakın satıcıya iter (bugünkü "en ucuz varış" kuralı
zaten bunu yapar), demir yolu kârlanır ve kurulur. Sert sınır yalnız bilinçli bir
şok olarak (grev, kaza) ayrıca düşünülebilir.

### 10.4 Sıra

İnşaat sektöründen ve yoksul başlangıçtan sonra (§6). Fiş yeri: `trade::freights`
ve `abroad` ücretleri tek bir "taşıma fiyatı" adımından okunur hale getirilir.
