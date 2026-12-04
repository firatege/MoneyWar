# Dış ticaret: ithalat ve ihracat (plan, 2026-12-03; koddan önce yazıldı)

**Durum (2026-12-04):** 1–4. aşamalar uygulandı (`feat/companies`; af5b21b, 42b6b2c,
06b7675, 58f9a42). Verilen kararlar ve gerekçeleri §10'da, ölçümler §11'de; plan metni
aşağıda yazıldığı gibi duruyor, kodla ayrıldığı yerler §10'da. Gönderilen kurallarda
(`scenarios/food.json`) dış ticaret **yok**; oyun bayt bayt aynı (iz 100/100).

**İlk durum:** yalnız plan; kod yok. Kullanıcının isteği: "yurt dışına satış / ithalat" işine
başlamak. Şimdilik dış dünya beş pazardır: **Avrupa, Amerika, Asya, Afrika, Rusya**. Bu
ticareti normalde **devlet** yapar: gümrük oranlarını koyar, gümrük gelirini alır, o pazarın
ne kadar pahalı olduğunu bizimkiyle karşılaştırarak alır ya da satar. Devletin kendi
dinamikleri sonra gelir. Bugün ayrıca karar verildi: **kaynağı olmayan bölgede o türün tesisi
yoktur** ve **zarar eden tesis kurtarılmaz, kapanır**. Böylece bazı mallar ülkede eksik ya da
pahalı olacak; dış ticaret onların girdiği yoldur.

Yazım kuralı `goods-chains-plan.md` ile aynı: **Doğrulandı** yazan cümleler koddan okundu
ve `dosya:satır` ya da fonksiyon adı verir (yollar `crates/moneywar-companies/` altında).
**Öneri** yazanlar benim önerimdir, ölçülmedi. Bütün sayılar **örnek** oyun değeridir,
gerçek istatistik değildir. Victoria 3 hakkında yalnız görevde verileni yazdım (ticaret yolu
hacminin fiyat farkıyla büyümesi, gümrüğün hazineye gitmesi, döviz kuru olmaması); başka bir
Vic3 ayrıntısı geçerse "kontrol edilmedi" dedim. Tarih ve coğrafya ipuçları genel bilgidir,
kaynakla doğrulanmadı.

**Okuma notu (önemli).** Bu belge yazılırken başka bir ajan aynı crate'i düzenliyordu
(`git status`: 23 dosya değişmiş, `setup.rs` +539 satır). Satır numaraları bu okumanın
anıdır ve kayabilir; bu yüzden çoğu yerde fonksiyon adı verdim. Kurtarmanın kalkması kodda
görünüyor (`rules.rs`'ten `min_crew_bps`/`takeover_months` silinmiş, `tests/closing.rs`
yeni), ama **"kaynaksız bölgede tesis yok" kararı diskteki kodda henüz yok**:
`catalog::yields` hâlâ "tesisin kaynağı her bölgede olmalı" diye reddediyor ve
`month::chain::stall` alıcısı olup üreticisi olmayan bölgede "bölgede girdinin üreticisi
yok" hatası veriyor. Bu plan o işin bittiğini **ön koşul** sayar (0. aşama).

**Kapsam dışı:** devletin kendi kararları (gümrüğü değiştirmek, kota, hazineyi harcamak,
tesis kurtarmak, askeri alım), gerçek ülkeler, tüketim mallarının (gıda, giysi, ısınma
yakıtı …) doğrudan ithali ve ihracı, döviz kuru. Toplum crate'i (`moneywar-society`)
**değişmez**.

---

## 1. Bugün kodda ne var (doğrulandı)

### 1.1 Bölgeler arası ticaret

- **Hangi mallar ticarete girer.** Yalnız bir türün **girdisi** olan mallar (ara ve ham
  mallar). Hanelere satılan mal yereldir (`catalog::facility_types`: "hanelere satılan mal
  yerel olmalı"). Ay içinde ticaret yalnız 1. ve daha derin katmanlarda çözülür
  (`month/chain.rs:49`, `order.iter().skip(1)`); 0. katman (hanelere satan) ticarete
  girmez.
- **Tezgâh** (`chain::stall`, `chain.rs:100-141`): bölgede malın tek üreticisinin ay başı
  fiyatı ve stoğu + malı girdi olarak kullanan tesislerin siparişleri ve kıtlıkta ödeyebileceği
  en yüksek fiyat (`inputs::highest`).
- **Satılabilir stok** (`trade::settle`, `trade.rs:378-383`): `stok − sipariş × (1 +
  reserve_bps)`; gönderilen kuralda yedek %30.
- **Alan bölge o ay satmaz** (`trade.rs:390-399`): dışarıdan en az bir birim isteyebilen
  bölgenin satılabilir stoğu sıfırlanır.
- **Ucuz alım** (`cheap_units`, `trade.rs:260-275`): en iyi varış fiyatı yerel fiyattan
  düşükse siparişin `fark% × gap_use_bps` kadarı, en çok `max_cheap_bps`'i (gönderilen:
  ×2, en çok %25) dışarıdan istenir. Fark küçülünce ticaret de azalır; açılıp kapanmaz.
- **Kıtlık alımı** (`claims`, `trade.rs:219-247`): yerel stok siparişlere orantılı
  bölününce kalan kısım, `highest`'e kadar dışarıdan.
- **Bölüştürme** (`wishes`, `ship`): istek satıcılara `satılabilir stok × (sınır − varış +
  1)` ağırlığıyla bölünür; satıcının stoğunu aşarsa hepsi aynı oranda kesilir. Sıraya bağlı
  değil.
- **Fiyat ve ödeme:** alıcı satıcının fiyatı + taşıma öder (`Route.price`, `freight`);
  taşıma parası oyundan çıkar. Taşıma = mal başına bir adım ücreti × komşu adım sayısı
  (`trade::freights`, `trade.rs:139-164`).
- **Satıcının talebi** (`month::trade_sale`, `month.rs:518-536`): yerel alıcıların
  `sipariş − ucuz alım`ı + **gerçekten gönderilen** dış satış. Yani başka bölgenin karşılanmayan
  isteği satıcının talebine girmez.

### 1.2 Fiyat

- Her tesis maliyet artı fiyatlar (`market::next_price`, `market.rs:179`): fiyat birim
  maliyetin `min_margin` (%2,5) ile `max_margin` (%15) payları arasına zorlanır
  (`market.rs:188`, `low`), 3 ayda bir en çok %2 değişir. **Tesis maliyetinin %102,5'inin
  altına inemez.** Ucuz dış mal karşısında fiyat kırmaz; satışı düşer, stoğu birikir, fiyat
  alt sınıra iner, beklenen talebi düşer, küçülür.
- Bugünkü kararla (kurtarma yok, `tests/closing.rs` başlığı): parası yetmeyen tesis durur,
  durmuş tesis her ay bir büyüme adımı kadar seviye kaybeder, son seviye gidince **kapanır**;
  kapalı tesisin satışı, alımı, siparişi yoktur. Sıfır seviyeli tesisten yeniden kuruluş yok
  (`goods-chains-plan.md` §3.8). **Kapanan tesis geri gelmez.**
- **Dış girdi bedeli** (`Setup::outside_cost`, `setup.rs` ~584): türün bedeli × senaryonun
  o ayki sepeti ÷ başlangıç sepeti. Bu, oyunda zaten var olan "dış dünya fiyatı"dır
  (§3.9: "yurt dışı girdiler" de içinde); para oyundan çıkar.
- **Kalibrasyon** (`setup::country_prices`, `calibrated`): payı verilen malın dış girdi
  bedeli kurulurken her girdi `min(yerel başlangıç fiyatı, ülkedeki en ucuz başlangıç fiyatı +
  bir adım taşıma)` ile fiyatlanır.

### 1.3 Para nereden girer, nereden çıkar

`books::is_cash_balanced` (`books.rs:478`): tesisin geliri `satış + injection + grant`,
gideri `maaş + inputs (dış girdi) + purchases (girdi alımları, taşıma dahil) + yapım +
payout`. Buradan:

| Akış | Nereden | Nereye |
|---|---|---|
| Hane satışı | hanelerin **örtük** parası (toplum harcamayı tutmaz; `is_sale_real` yalnız üst sınırı denetler) | tesis |
| Maaş | tesis | toplumun geliri (toplum bunu stok olarak tutmaz) |
| Dış girdi (`inputs`) | tesis | **oyun dışı** |
| Taşıma | alıcı tesis | **oyun dışı** |
| Kâr payı / sahibine (`payout`, `Firm…to_owner`) | tesis, firma | firma kasası, sonra **oyun dışı** sahip |
| Satın alma bedeli | firma | bağımsız sahipler, **oyun dışı** (`MonthReport.purchases` yorumu) |

**Sonuç (doğrulandı, önemli):** oyunda **korunan bir "ülkenin para stoku" yoktur.** Hanelerin
parası örtüktür, toplumun geliri senaryodan ve maaşlardan her ay baştan kurulur, şirket
kesimi zaten açık bir sistemdir (dış girdi, taşıma ve sahibine giden para her ay çıkar). Bu,
§3'teki "500 ayda para stoku" sorusunun cevabını belirler.

---

## 2. Tasarım

### 2.1 İlke

- **Pazar, fiyatı ve derinliği olan bir ticaret ortağıdır.** Motor yalnız "bu ay, bu malı,
  bu fiyattan, en çok şu kadar satarım / alırım; bana şu kapılardan şu kadar adımda
  ulaşılır" bilgisini (bir **teklif**, `Quote`) kullanır. Beş pazar bu teklifleri veriden
  üretir; ileride gerçek bir ülke aynı teklifleri kendi simülasyonundan üretecek (§6.5).
- **Ticareti devlet yapar** ama devletin şimdilik iradesi yoktur: sabit kurallı bir
  **dış ticaret ofisi**. Ofis ne üretir ne stok tutar; yalnız aracıdır.
- **Yalnız üretici satar, alınan mal yalnız kullanılır** (bugünkü kural) dış ticarette de
  geçerlidir: ithal mal ülkede yeniden satılmaz, ihraç mal yalnız üreticiden alınır. Böylece
  "ithal et, ihraç et" döngüsü kurulamaz.
- **Satıcının fiyatı geçerlidir, fark yalnız hacmi belirler** (bugünkü bölgeler arası kural):
  ithalatta alıcı pazarın fiyatı + taşıma + gümrük öder; ihracatta üretici kendi fiyatını
  alır. Pazarla aradaki fark ticaretin **miktarını** belirler (Vic3: ticaret yolu fiyat
  farkıyla büyür; görevde verildi).
- **Veri yoksa oyun bugünküdür.** `foreign` anahtarı yoksa (ya da `markets` boşsa) hiçbir
  yeni yol çalışmaz, kanonik iz yeniden kaydedilmeden 100/100 kalır.
- **Tamsayı ve deterministik.** Kayan nokta yok; rastgelelik yalnız tohumlu ve veri sırasıyla
  (BTreeMap değil, liste sırası).

### 2.2 Pazarlar

Her pazar (veride `markets` listesinin bir öğesi):

- `id`, `name` (ör. `"europe"`, `"Avrupa"`).
- `steps`: kapı bölgesi → kaç taşıma adımı (deniz ya da kara). Pazardan kapıya taşıma =
  **malın bir adım ücreti × adım** (bugünkü `GoodTrade.freight` kullanılır; ayrı bir "deniz
  ücreti" yok, YAGNI). Kapıdan iç bölgeye bugünkü `Freights` matrisi.
- `sells`: pazarın **sattığı** mallar (ithalat): mal → `{ price_bps, depth_bps }`.
- `buys`: pazarın **aldığı** mallar (ihracat): mal → `{ price_bps, depth_bps }`.
- `moves`: fiyatın zamanla değişimi (aşağıda).

**Fiyat neye göre?** `price_bps`, malın **yurt içi dayanağına** göredir: "Avrupa çeliği
bizim çeliğin %90'ına satar" (`price_bps: 9000`). Kullanıcının istediği "o pazarın bizimkine
göre ne kadar pahalı olduğu" doğrudan budur ve senaryodan senaryoya maaş, fiyat düzeyi
değişse de anlamı değişmez. **Dayanak** (oyun başında bir kez, `foreign::references`):
malın türü her bölgede **normal verimle** (`yield_bps` 10.000) kurulsaydı başlangıç fiyatı ne
olurdu; bölgelerin en ucuzu. Hesap bugünkü `setup::open_type` ile yapılır; gerçek kaynak
dağılımına bakmaz, böylece kaynağı kıt bir ülke ithal malı yanlışlıkla ucuz görmez, **ülkede
hiç olmayan mal için de dayanak vardır**. (Reddedilen seçenek: fiyatı mutlak kuruşla yazmak;
senaryolar arasında fiyat düzeyi farklı olduğundan aynı sayı bir dünyada ucuz, ötekinde pahalı
olur.)

**Aylık fiyat** (`foreign::price`):

```
fiyat(pazar, mal, ay, kapı) = dayanak × price_bps / 10.000
                              × hareket(ay) / 10.000
                              × sepet_kapı(ay) / sepet_kapı(başlangıç)
```

Son çarpan bugünkü dış girdi endeksinin aynısıdır (`Setup::outside_cost`): senaryonun fiyat
olayları dış dünyayı da aynı oranda pahalandırır. Endeks **kapı bölgesinin** sepetinden
(bir pazar için kapılar arasında küçük fark olabilir; kabul).

**Hareket** (`moves`; hepsi tamsayı, bps):

- `fixed` (varsayılan): 10.000.
- `trend_yearly_bps`: her 12 ayda bileşik (ör. 200 = yılda %2). Aralarda doğrusal değil,
  basamaklı (12 ayda bir adım): yuvarlama izlenebilir kalsın.
- `cycle`: `{ amplitude_bps, period_months }`, **üçgen dalga** (sinüs değil; tamsayı).
  Evre = `fnv1a(tie_seed, pazar id, mal id) mod period` (`trace::fnv1a` zaten var); aynı tohum
  aynı oyun.
- `shocks`: `[{ "from": ay, "to": ay, "bps": 30000 }]`, o aylarda çarpan (ör. 1973 petrol
  şoku, oyunun başlangıç yılı veride belli olunca).
- Sonuç her ay `[100, 100.000]` bps'e kırpılır.

**Derinlik** (`depth_bps`): pazarın bir ayda bu maldan bize en çok sattığı / bizden aldığı
miktar, malın **ülkedeki başlangıç kullanımına** göre (`setup::start_demands`'in yedi bölge
toplamı; hiç üretilmeyen mal için de tanımlıdır, çünkü talep kullanan türlerden gelir).
Örnek: `depth_bps: 3000` = başlangıç ülke kullanımının %30'u kadar. Derinlik oyun boyunca
sabit (öneri; büyümesi ayrı bir `moves` alanı olabilir, şimdi değil). Bir pazar bir malı hem
satıp hem alamaz (doğrulama).

### 2.3 Kapılar (limanlar ve kara sınırları)

Kapı, dış malın ülkeye girdiği ve çıktığı bölgedir. Hangi bölgede kapı olduğu **haritaya
dokunur; kullanıcının kararıdır** (§7, soru 1). Veride tek yerde durur:
`foreign.gateways: ["marmara", …]`; pazarların `steps` anahtarları bu listede olmalıdır.
Kapı olmayan bölge dış malı yalnız kapıdan iç taşımayla alır ve yalnız kapıya taşıyarak satar.

**Öneri (varsayılan):**

| Bölge | Kapı | Neden (genel bilgi, doğrulanmadı) |
|---|---|---|
| Marmara | liman + kara | İstanbul limanı; Trakya'dan Avrupa'ya kara ve demiryolu |
| Ege | liman | İzmir: pamuk, kuru meyve ihracatının limanı |
| Akdeniz | liman | Mersin, İskenderun: Orta Doğu, Afrika, Amerika yolları |
| Karadeniz | liman | Samsun, Trabzon; Sovyet limanlarına deniz |
| Doğu Anadolu | kara | İran'a kara yolu; Kars üzerinden Sovyet demiryolu |
| Güneydoğu Anadolu | kara | Irak ve Suriye'ye kara ve demiryolu |
| İç Anadolu | **yok** | denize ve sınıra kıyısı yok |

İç Anadolu'nun kapısız olması onu iç taşımaya bağlar: ithal mal orada bir adım pahalıdır.
Bu istenen bir bölge farkıdır.

**Örnek adım tablosu** (yalnız örnek; malın bir adım ücreti ile çarpılır):

| Pazar | Marmara | Ege | Akdeniz | Karadeniz | Doğu | Güneydoğu |
|---|---|---|---|---|---|---|
| Avrupa | 2 | 3 | 4 | 4 | — | — |
| Amerika | 6 | 6 | 6 | — | — | — |
| Asya (Orta Doğu dahil) | 4 | — | 3 | — | 2 | 2 |
| Afrika | 4 | 4 | 3 | — | — | — |
| Rusya | 3 | — | — | 2 | 2 | — |

### 2.4 Kim ticaret yapar: devletin dış ticaret ofisi (sabit kurallar)

Ofis her ay, her mal için, bölgeler arası ticaretle **aynı anda ve aynı ay başı
fiyatlarıyla** karar verir (`trade::settle` içinde). Ofis devletindir; kâr etmez, stok tutmaz,
yalnız gümrüğü toplar.

**Varış fiyatı (ithalat):** bölge `r`'ye, pazar `p`'den, kapı `g` üzerinden

```
varış = fiyat(p, mal, ay, g) + adım(p, g) × taşıma(mal)      ← sınırdaki değer (CIF)
        + gümrük_ithal(mal) × sınırdaki değer / 10.000
        + Freights[mal][g][r]                                  ← iç taşıma
```

ve pazarın bütün kapılarının en ucuzu. Kapısı olmayan ya da iç yolu olmayan bölge o pazardan
alamaz.

**İthalat kuralları:**

1. **Kıtlık ithalatı ("ülke kısa").** Alıcının bugünkü kıtlık isteği (`claims`'teki
   `shortage`, `highest`'e kadar) yurt içi satıcılarla **ve** dış pazarlarla birlikte
   karşılanır: dış pazar, satılabilir stoğu derinliği olan bir satıcı daha sayılır. Ülkede hiç
   üretilmeyen malda bütün sipariş kıtlıktır ve yalnız dışarıdan gelir.
2. **Ucuz ithalat ("yerel fiyattan bir pay kadar ucuz").** Varış fiyatı
   `yerel fiyat × (1 − import_margin_bps)`'ten düşükse pazar ucuz alımda satıcı olur. Karar
   ve ağırlık için **marjlı varış** (`varış × 10.000 / (10.000 − margin)`) kullanılır,
   ödeme gerçek varış fiyatıyladır. Ucuz alımın toplam payı bugünkü `cheap_units`
   kuralıyladır ve **yurt içi ile dış alım aynı `max_cheap_bps` sınırını paylaşır** (§4.1).
3. **Bölüştürme:** bugünkü `wishes`/`ship`: istek satıcılara (bölgeler + pazarlar)
   `satılabilir × (sınır − varış + 1)` ağırlığıyla; pazarın "satılabilir"i o ayki
   derinliğidir ve bütün alıcı bölgelere ortaktır; aşılırsa orantılı kesilir.
4. **"Alan bölge satmaz" kuralı** yalnız **yurt içi** isteklere bakar: yalnız yurt dışından
   alan bölge yurt içine satmaya devam eder. Neden: kural bölgeler arası gidip gelmeyi önler;
   ithal mal zaten yeniden satılamaz. Pazar yokken bu tanım bugünküyle aynıdır.

**İhracat kuralları** (bölgeler arası gönderilerden **sonra**, yani yurt içi önceliklidir):

1. Bölgenin kalan satılabilir stoğu = bugünkü `offers` − yurt içi gönderiler. Bu, "yedeğin
   üstündeki fazla"dır (`reserve_bps`).
2. Bölge `r`'nin pazar `p`'deki **net fiyatı** = `fiyat(p) − adım(p, g) × taşıma −
   Freights[g][r]` (en iyi kapı). İhraç, `yerel fiyat + ihracat vergisi` net fiyatın
   `(1 − export_margin_bps)` katından küçükse olur.
3. **Pazarın bu ayki ihracat talebi** = `derinlik × min(fark% × gap_use_bps,
   max_export_bps)`; fark, en avantajlı bölgenin farkıdır (ucuz alım kuralının aynası; fark
   küçülünce hacim de küçülür, açılıp kapanmaz).
4. Talep, avantajlı bölgelere `kalan satılabilir × (net − (yerel + vergi) + 1)`
   ağırlığıyla bölünür; stoğu aşan pay orantılı kesilir.
5. **Satıcının talebine** bölgesine düşen **istek** (kesilmeden önceki pay) eklenir,
   satışına gönderilen. Bugün dış bölge satışı yalnız gönderilen kadar talep sayılıyor
   (`trade_sale`); ihracatta isteği saymak tesisin pazarı **öğrenmesini** ve büyümesini
   sağlar (§4.6). Reddedilen seçenek: yalnız gönderileni saymak; ihracat ancak tesisin
   tesadüfi fazlası kadar olur, tesis hiç büyümez.

**Gümrük** (veri: `tariffs`, mal başına, yön başına; varsayılan + istisnalar):

- İthalat vergisi = `import_bps × sınırdaki değer` (pazar fiyatı + dış taşıma). Alıcı öder.
- İhracat vergisi = `export_bps × üreticinin fiyatı`. Dış alıcı öder (bizim defterde yalnız
  hazineye giren).
- Gümrük **hazineye** gider. Hazine şimdilik yalnız birikir (`World.treasury`).

**Devlet dinamikleri gelince devralınacaklar** (bu planda **sabit**):

| Bugün sabit veri | Sonra devletin kararı |
|---|---|
| `tariffs` | gümrük oranını mal mal ayarlamak (koruma, gelir, ithal ikamesi) |
| `max_cheap_bps`, `max_export_bps`, derinlik | kota, ithalat yasağı, ihracat teşviki |
| `import_margin_bps`, `export_margin_bps` | ofisin ne kadar istekli alıp sattığı |
| hazine yalnız birikir | hazineyi harcamak: tesis kurtarmak (bugün kapanıyor), tesis kurmak (§3.8 "kuruluş"), askeri mal almak (mermi, top; `goods-chains-plan.md` ertelenen mallar) |
| kapılar sabit | liman yatırımı, sınır kapısı açıp kapamak |
| döviz sınırı yok | ithalatı ihracat gelirine bağlamak (§3.3) |
| pazar başına aynı gümrük | ülke başına anlaşma (gerçek ülkeler, §6.5) |

### 2.5 Ay içindeki sıra

Değişmez: dış ticaret, bölgeler arası ticaretin **içinde**, mal başına çözülür
(`month::chain::trade` → `trade::settle(good, …)`). Ay başı fiyat ve stoklarla, aynı anda:

1. Tezgâhlar (bugünkü `chain::stall`) + o malın bu ayki **teklifleri** (`Quote`'lar).
2. Satılabilir stoklar; alıcı bölgeler (yalnız yurt içi istekle).
3. İstekler (ucuz, kıtlık) yurt içi + dış satıcılara; gönderiler (`Route` ve yeni
   `ForeignRoute`).
4. İhracat: kalan satılabilir stoktan.
5. Bölge alımları (`region_deal`): yerel alım bugünkü gibi; kayıtlar.

İthal mal da yurt içi gönderi gibi **gelecek ay** kullanılır (aynı ay girdi stoğuna girer,
üretim ay başı stoğuyla yapılır; `chain.rs` başındaki zamanlama).

---

## 3. Para ve hesaplar

### 3.1 Akışlar

| Akış | Kim öder | Kime | Defter |
|---|---|---|---|
| İthal malın bedeli (pazar fiyatı × birim) | alıcı tesis | **oyun dışı** (pazar) | alıcının `purchases`'ı |
| Dış taşıma (pazar → kapı) | alıcı tesis | oyun dışı | `purchases` |
| İç taşıma (kapı → bölge) | alıcı tesis | oyun dışı | `purchases` (bugünkü `freight`) |
| İthalat vergisi | alıcı tesis | **hazine** | `purchases`; hazine |
| İhraç malın bedeli (üreticinin fiyatı × birim) | dış alıcı (oyun dışı) | üretici tesis | üreticinin `sales`'i |
| İhracat vergisi | dış alıcı | hazine | yalnız hazine |
| Taşıma (ihracat) | dış alıcı | oyun dışı | defterde yok |

Yani ihracat şirket kesimine para **sokar** (hane satışı gibi, dışarıdan), ithalat
**çıkarır** (dış girdi bedeli gibi). İkisi de bugünkü açık akışların aynı türdendir;
`is_cash_balanced`'in biçimi değişmez (ithalat `purchases`'a, ihracat `sales`'e girer).

### 3.2 Hesap kontrolleri (`books.rs`)

- `is_facility_supplied` (`books.rs:237`): girdiye ödenen = yerel × satıcı fiyatı +
  yurt içi dış alım + taşıma **+ yurt dışı alım + dış taşıma + ithalat vergisi**.
- `is_good_balanced` (`books.rs:258`): üreticinin talebi = siparişler − ucuz alım (yurt içi
  **ve** yurt dışı) + yurt içi dış satış + **ihracat isteği**; satışı = yerel alımlar + yurt
  içi dış satış + **ihracat**.
- `is_material_kept`: `imported` yurt içi ve dışı toplamı olarak kalırsa denklem aynı; yeni
  alanlar `abroad ≤ imported`, `abroad_cheap ≤ cheap`.
- **Yeni `check_foreign`** (ülke düzeyi, `check_trade`'in yanında, `world.rs` `step`'te):
  her `ForeignRoute`'un fiyatı o ayın teklifine, taşıması adıma ve `Freights`'e, vergisi
  orana eşit; ucuz ithalatta marjlı varış yerel fiyattan küçük; kıtlık ithalatında
  `≤ highest`; bir pazarın bir maldaki toplam gönderisi derinliği aşmaz; ihracat satılabilir
  kalanı aşmaz ve marj koşulunu sağlar; **hazine(ay sonu) = hazine(ay başı) + Σ ithalat
  vergisi + Σ ihracat vergisi**; pazarın "satılabilir"i alıcı bölge kuralına girmez.
- Her kontrol bugünkü gibi bir bozma testiyle yakalanmalıdır (§6, aşama 1).

### 3.3 Ülkenin parası 500 ayda ne olur?

**Doğrulandı (§1.3):** korunan bir ülke para stoku yok. Hanelerin parası örtük, toplumun
geliri her ay senaryodan ve maaşlardan kurulur. Bu yüzden ithalat fazlası **hiçbir şeyi
tüketmez**: bir ülke 500 ay boyunca her yıl dış açık verebilir ve hiçbir sayı bunu
hissetmez. İhracat fazlası da yalnız tesislerin kasasını (ve sonra sahibine gideni)
büyütür.

**Seçenekler:**

| | Ne | Artısı | Eksisi |
|---|---|---|---|
| a. Dengeleyici yok | yalnız rapor: aylık ve birikimli dış ticaret dengesi, hazine | en basit; Vic3'e en yakın (döviz kuru yok; görevde verildi); bugünkü açık sistemle uyumlu | sınırsız dış açık, sonuçsuz |
| b. Döviz kuru | denge açık verdikçe yabancı fiyatlar pahalanır | iktisatta doğru yön | yeni durum, yeni geri besleme, ölçülmeden kalibre edilemez; Vic3'te yok |
| c. Döviz tavanı | ithalat ≤ ihracat geliri + birikmiş döviz | 1970'lerin Türkiye'sine çok uygun (döviz darboğazı); basit kural | şimdiden konursa kıtlık ithalatını keser, zincirleri durdurabilir; bu bir **devlet** kararı |
| d. Para tavanı | hazine ya da açık bir sınırı geçemez | basit | keyfi; neyi temsil ettiği belirsiz |

**Öneri: a.** 1–4. aşamalarda dengeleyici yok; dış ticaret dengesi ve hazine her ay
raporlanır ve ölçülür. **c** (döviz tavanı) devlet dinamiklerinin ilk adayıdır; sayısı
ölçümden sonra konur.
**Adı konan risk:** oyuncu ya da firmalar için "dış dünya sınırsız bir kaynak" olur:
derinlik dışında hiçbir şey ithalatı sınırlamaz. Derinlik verisi bu yüzden önemlidir (§7,
soru 2). İkinci risk: hazine, firmaların işsiz parası gibi, amaçsız büyür (§8).

### 3.4 Raporlar

- `MonthReport.foreign: Option<ForeignReport>`: `imports: Vec<ForeignRoute>`,
  `exports: Vec<ForeignRoute>`, `tariffs` (ithalat, ihracat), `treasury` (ay sonu),
  `quotes` (pazar × mal: fiyat, derinlik; ay başı), `balance` (ihracat değeri − ithalat
  değeri, sınırdaki değerle).
- `RegionReport.exported_abroad: Vec<u64>` (mal başına; boşsa yok).
- `MaterialsReport`: `abroad` (birim), `abroad_cheap`, `abroad_cost`, `abroad_freight`,
  `tariff`. Mevcut `imported`, `import_cost`, `freight` alanlarının **anlamı değişmez**
  (yalnız yurt içi); toplam `bought` hepsini içerir.
- `Route` değişmez (yurt içi); dış gönderi ayrı tür `ForeignRoute { partner, good, gateway,
  region, plant (ithalatta), direction, kind, units, price, sea_freight, inland_freight,
  tariff }`. Böylece kanonik izin `route` satırları ve `check_trade` aynen kalır.
- `html.rs`: "Dış ticaret" bölümü: mal başına ithalat/ihracat, aylık denge, hazine.
- `trace.rs`: `foreign` varsa yeni satırlar (`quote`, `froute`, `treasury`); yoksa hiçbir
  satır eklenmez.

---

## 4. Var olan kurallarla etkileşim

### 4.1 `max_cheap_bps`: ithalat sınıra sayılır mı? Yerel üretici nasıl korunur?

**Doğrulandı:** `max_cheap_bps` bugün aslında bir korumadır. `goods-chains-plan.md`
"Doğu ormanının kurtarılması": %10'da kurtarma 0, %50'de 14.255, %100'de 28.079; yoksul
bölgenin ham tesisi ancak bu sınır sayesinde yaşıyor. Bugünkü kararla (kurtarma yok, kapanış
kalıcı) sınırı aşan ucuz ithalat **yerli üreticiyi kalıcı olarak kapatır**, çünkü maliyet artı
fiyat kıramaz (§1.2) ve kapanan tesis geri gelmez.

**Öneri:**

- **İthalat aynı sınırı paylaşır.** Bir alıcının "dışarısı ucuz" diye aldığı payın toplamı
  (yurt içi + yurt dışı) en çok `max_cheap_bps`'tir. Bu sınırın anlamı "korumacılık" değil,
  **alışkanlık ve sözleşme ataletidir**: alıcı bir ayda bütün tedarikçisini değiştirmez.
- **Koruma gümrükle yapılır.** Gümrük, ucuz ithalatın **olup olmayacağını ve payını** (fark
  küçüldükçe pay küçülür) belirler. Devlet dinamiklerinde ayarlanacak olan budur.
- **Kıtlık ithalatı sınıra girmez** (bugünkü kıtlık alımı gibi): mal yoksa dışarıdan gelir.
- Reddedilen: ithalata ayrı ve büyük bir sınır (ör. %100). Vic3'e daha yakın görünür ama bu
  modelde fiyat düşemediği için yerli tesis bir ayda pazarını kaybeder ve kapanır; geri
  dönüş yok.

### 4.2 Maliyet artı fiyat ve ucuz ithalat

Bugün ucuz mal karşısında tesisin yapabileceği tek şey satışını kaybetmektir (§1.2). Payı
`max_cheap_bps` (%25) ile sınırlı olduğu için tesis, alıcılarının siparişinin en az %75'ini
satmaya devam eder (stoğu varsa), fiyatı alt kâr payına (%2,5) iner, beklenen talebi düşer,
küçülür. **Sonuç:** ucuz ithalat yerli tesisi öldürmez, küçültür. Bu kabul edilebilir bir
model; ölçülecek sayı "ithalat yüzünden kapanan tesis".
**Not:** `goods-chains-plan.md` §4.6'daki "C: fiyat gerçek kadronun maliyetini taşır"
düzeltmesi küçük tesisin zararını kökten kaldırıyordu; ucuz ithalatla küçülen tesisler bu
yüzden zarara girerse C yeniden gündeme gelir. Bu planın kararı değildir.

### 4.3 Başlangıçta kalibrasyon

- **Başlangıçta ticaret yok:** her bölge kendine yeter (`goods-chains-plan.md` §3.12). Bunu
  koruyoruz; ilk ay ticaret açılır.
- **Ülkede hiç üretilmeyen mal** (kaynağı hiçbir bölgede yok): kullanan türün başlangıç
  fiyatı girdisine bir fiyat ister. **Öneri:** o girdi, en yakın kapıdan başlangıç
  **varış fiyatıyla** (ay 1'in teklifi, gümrük dahil) fiyatlanır (`setup::open_types`'ta
  `maker` yoksa `foreign::start_landed`). Dış pazar da bu malı satmıyorsa: başlangıç hatası
  (`InvalidStart`, "girdinin ne üreticisi ne satıcısı var").
- **Payı verilen malların kalibrasyonu** (`calibrated`): bugünkü `min(yerel, ülke
  dayanağı)`'na yalnız **ülkede üretilmeyen** girdiler için varış fiyatı eklenir. Üretilen
  girdilerde dış fiyat kalibrasyona **girmez**: girerse pazar yokken ve varken başlangıç
  dış girdi bedelleri değişir, ayrıca 2.7'deki "yoksul bölgede ucuz yakıt" kusuru tersinden
  geri gelir.
- **Başlangıç talebi** ve boylar değişmez (`start_demands` kullananlardan).

### 4.4 Kaynaksız bölge ve hiç olmayan mal

- **Bölgede üretici yok, ülkede var:** 0. aşamanın işi (bugünkü kararın kodu): alıcının
  bütün siparişi kıtlıktır, komşudan gelir. Dış pazar o zaman yalnız bir satıcı daha olur.
- **Ülkede hiç yok:** bütün alıcılar kıtlıktadır; yurt içi satıcı yoktur; yalnız pazarlar
  satar. Derinlik yetmezse orantılı kesilir, zincir o oranda daralır. Bu, "eksik malın
  girdiği yol" isteğinin kendisidir.
- **Pahalı (kıt) mal:** ucuz ithalat kuralı ve gümrükle; sınır payı (%25) kadar.

### 4.5 Firmaların geri ödemesi

Firmalar satın alma ve kurdurmada tesisin son 12 ay kârına ve geri ödeme sınırına (96 ay)
bakar (`goods-chains-plan.md` §4.6). İthalatla yarışan tesisin kârı düşer; firma onu
kendiliğinden almaz. **Kod değişmez.** Ölçülecek: ithalatla yarışan türlerde bağımsız seviye
payı ve son 120 ayın satın almaları.

### 4.6 İhracat talebiyle büyüme (`wanted`, seviyeler)

İhracat isteği satıcının talebine girer (§2.4, ihracat 5. madde). Tesis beklenen talebini
öğrenir (`market::learn`), üretim hedefi ve kadrosu büyür; dolu çalışırsa büyümek ister
(`wanted`), büyüme adımı önce firmalara sunulur (kurdurma). Yani **ihracat, firmaların
işsiz parasına bir yatırım yolu açar** (`goods-chains-plan.md` §6.1.10). Ölçülecek:
ihraç eden türlerin seviyeleri, son 120 ayın kurdurmaları ve firma kasası artışı.
**Risk:** ihracat yalnız yedek üstü fazladan yapılır; başlangıçtaki fazla küçükse
(satılabilir ≈ stok − 1,3 × sipariş) büyüme yavaş başlar. Ölçülmeden sayı ayarlanmaz.

### 4.7 Toplum ve tüketim malları

İthalat ve ihracat yalnız **ticarete giren** (girdi) mallardadır. Gıda, ısınma yakıtı ve
sepet malları bugün yerel ve yalnız yerel tesisten alınır; onları doğrudan ithal etmek
"hanenin dış alımı" tasarımını ister (`goods-chains-plan.md` §3.3.6, 6. aşamaya ertelenmiş).
Dolaylı etki vardır: tahıl ithali gıdayı, kömür ithali ısınmayı, kumaş ithali giysiyi
besler. Toplum crate'i değişmez.

---

## 5. Veri şeması

### 5.1 JSON (örnek sayılar)

`scenarios/food.json`'a **isteğe bağlı** tek bir anahtar: `foreign`. Yoksa oyun bugünküdür.

```json
"foreign": {
  "gateways": ["marmara", "ege", "akdeniz", "karadeniz", "dogu_anadolu", "guneydogu_anadolu"],
  "office": {
    "import_margin_bps": 500,
    "export_margin_bps": 500,
    "gap_use_bps": 20000,
    "max_export_bps": 5000
  },
  "tariffs": {
    "default": { "import_bps": 1500, "export_bps": 0 },
    "goods": {
      "steel": { "import_bps": 3000, "export_bps": 0 },
      "cotton": { "import_bps": 1000, "export_bps": 300 }
    }
  },
  "markets": [
    {
      "id": "europe", "name": "Avrupa",
      "steps": { "marmara": 2, "ege": 3, "akdeniz": 4, "karadeniz": 4 },
      "sells": {
        "steel":     { "price_bps": 9000,  "depth_bps": 2000 },
        "tools":     { "price_bps": 8500,  "depth_bps": 2000 },
        "chemicals": { "price_bps": 9000,  "depth_bps": 1500 }
      },
      "buys": {
        "cotton": { "price_bps": 12000, "depth_bps": 3000 },
        "fruit":  { "price_bps": 12500, "depth_bps": 2000 }
      },
      "moves": { "trend_yearly_bps": 0,
                 "cycle": { "amplitude_bps": 800, "period_months": 84 } }
    },
    {
      "id": "russia", "name": "Rusya",
      "steps": { "marmara": 3, "karadeniz": 2, "dogu_anadolu": 2 },
      "sells": { "crude_oil": { "price_bps": 10500, "depth_bps": 2500 },
                 "logs":      { "price_bps": 9500,  "depth_bps": 1500 } },
      "buys":  { "fruit": { "price_bps": 11000, "depth_bps": 1500 },
                 "cloth": { "price_bps": 11000, "depth_bps": 1000 } },
      "moves": { "shocks": [ { "from": 157, "to": 500, "bps": 20000 } ] }
    }
  ]
}
```

Rust tarafı (öneri): `CompanyRules.foreign: Option<ForeignRules>` (`#[serde(default)]`,
`deny_unknown_fields` sürer); şema türleri `catalog.rs`'in yanında yeni `src/foreign/rules.rs`
(`ForeignRules`, `OfficeRules`, `TariffRules`, `MarketRules`, `QuoteRules`, `MoveRules`,
`Shock`). Mal adları (`"steel"`) `goods[].id`'dir; içeride tür numarasına (`Kind`) çevrilir.
Haritalar (`steps`, `sells`, `buys`, `tariffs.goods`) yüklendikten sonra **liste sırasına**
(bölge sırası, tür numarası) çevrilir; hesaplarda BTreeMap gezilmez.

### 5.2 Doğrulama (her ret ayrı test)

- `foreign` varsa `trade` da olmalı (iç taşıma yolları için).
- `gateways`: bilinen bölge adları, tekil, en az bir.
- Pazar: 1–16 pazar; `id` tekil; her pazarın `steps`'i boş değil, anahtarları `gateways`'te,
  adım 1–20.
- `sells`/`buys` anahtarları bilinen mallar ve **ticarete giren** (girdi; yerel değil)
  mallardır; bir pazar bir malı hem satıp hem alamaz; en az bir mal.
- `price_bps` 1–100.000; `depth_bps` 0–100.000 (0 = o ay kapalı).
- `moves`: `trend_yearly_bps` −5.000…5.000; döngüde `amplitude_bps` < 10.000,
  `period_months` 12–600; şokta `from ≤ to`, `bps` 1–100.000; şoklar örtüşmez.
- `tariffs`: oranlar 0–100.000 bps; `goods` anahtarları bilinen ve ticarete giren mallar.
- `office`: marjlar 0–5.000; `gap_use_bps` ≤ 1.000.000 (bugünkü sınırla aynı);
  `max_export_bps` 0–10.000.
- Başlangıçta (`Simulation::new`): ülkede üretilmeyen ve hiçbir pazarın satmadığı girdi →
  `InvalidStart`.

### 5.3 Veri yokken oyun aynı

- `foreign` yok ⇒ `Simulation.foreign = None`; `trade::settle`'e boş teklif listesi gider;
  `Market`'in yurt içi dizileri değişmez; yeni hiçbir alan sayılara girmez; iz okuyucusu yeni
  satır yazmaz.
- `"foreign": { "markets": [] , … }` de aynı sonucu vermelidir (test:
  `empty_markets_play_the_same_game`, kanonik izin hızlı kümesiyle karma karşılaştırması).
- **Kabul:** `company-trace check` yeniden kayıt olmadan 100/100.

### 5.4 Kodda nereye

| Yer | Ne |
|---|---|
| yeni `src/foreign.rs` (+ `foreign/rules.rs`, `foreign/tests.rs`) | şema dönüşümü; `references` (dayanaklar, başlangıçta); `price` (aylık fiyat, hareket, endeks); `quotes(month, …) -> Vec<Quote>` (mal başına teklifler, kapı başına varış bileşenleri); `start_landed`; ihracat bölüştürmesi; `Treasury` |
| `src/rules.rs` | `CompanyRules.foreign`; `validate` → `foreign::validate` |
| `src/trade.rs` | `settle(good, stalls, freights, rules, quotes: &[Quote])`; `Market`'e dış kaynaklar (yurt içi `[_; N]` dizileri **aynen**, dışlar ayrı `Vec`); `sellers`/`wishes`/`ship` dış kaynakları sona ekler; `cheap_units` en iyi varışı ikisinden alır; alıcı bayrağı yalnız yurt içi; yeni `export` adımı; `Deal`'e `abroad`, `abroad_cheap`, `abroad_freight`, `tariff`; `RegionDeal`'e `exported_abroad`, `export_wanted`; `ForeignRoute` |
| `src/month/chain.rs` | `trade` mal başına teklifleri geçirir; `Traded.foreign_routes`; `stall`'ın "üreticisi yok" dalı dış satıcı varsa hata vermez (0. aşamayla birlikte) |
| `src/month.rs` | `trade_sale`: talebe `export_wanted`, satışa ihracat; girdi kaydı (`MaterialsReport` yeni alanlar); girdinin birim maliyetine dış bedel + vergi (`inputs::restock`) |
| `src/setup.rs` | `open_types`: üreticisi kurulmamış girdi → `foreign::start_landed`; `calibrated`: yalnız ülkede üretilmeyen girdi için varış |
| `src/world.rs` | `Simulation.foreign: Option<Foreign>` (`new`'de, `start_prices`'tan sonra dayanaklar); `step`: ayın teklifleri (kapı bölgesinin sepet endeksiyle), `close`'a geçirme, `books::check_foreign`, hazine; `World.treasury` |
| `src/books.rs` | §3.2 |
| `src/report.rs`, `src/html.rs`, `src/trace.rs`, `src/bin/company_report.rs` | §3.4 |
| `tests/foreign.rs` (yeni), `tests/common` | senaryo yardımcıları (`with_market`), bağımsız para hesabı (ithalat ödemesi = pazar + taşıma + vergi; hazine = Σ vergi) |

---

## 6. Aşamalar

Ölçüm düzeni bugünkü: 10 senaryo + 40 geliştirme dünyası (tohum 47) × 500 ay, firmalı
gönderilen kurallar (gerekirse firmasız da); ölçümler 24. aydan sonra; "önce" = aynı ağaç,
dış ticaretsiz. Ağır ölçüm `nice -n 19`, en çok 6 iş parçacığı. Geçsin diye sayı ayarlanmaz;
sayılar kullanıcıya karar için raporlanır.

### 6.0 Ön koşul: kaynaksız bölge (bugünkü kararın kodu; başka iş)

Kaynak bölgede isteğe bağlı; o bölgede tür yok; üreticisi olmayan bölgenin tezgâhı (bütün
sipariş kıtlık); başlangıçta girdi ülke dayanağı + taşımayla; rapor ve iz bölgeden bölgeye
farklı tesis listesi. (`goods-chains-plan.md` §4.6 son paragraf.) Dış ticaret bunun üstüne
kurulur; bitmeden 2. aşama başlamaz (1. aşama başlayabilir).

### 6.1 1. aşama: mekanizma, iz değişmez — UYGULANDI (af5b21b)

**İş:** şema + doğrulama; `foreign.rs` (dayanak, fiyat, hareket, teklif); `settle`'de dış
kaynaklar ve ihracat; kayıtlar, `check_foreign`, hazine; rapor ve iz (yalnız `foreign`
varken). Gönderilen `food.json`'a **dokunulmaz**.

**Kabul:**
- Kanonik iz yeniden kaydedilmeden **100/100**; boş `markets` ile hızlı küme aynı.
- Bütün testler yeşil, `ignore` yok, test sayısı azalmaz.
- `tests/foreign.rs`: baseline, 120 ay, gıda + tahıl + bir test malı (ör. tuz zinciri,
  `month/chain/tests.rs`'teki gibi); bir pazar tuz satar, bir pazar tahıl alır. Her ay kodun
  defteri ve testin **bağımsız** hesabı tutar: alıcının ödediği = pazar fiyatı × birim + dış
  ve iç taşıma + vergi; hazine = Σ vergi; derinlik aşılmaz; ihracat yalnız yedek üstünden.
- Birim testleri: hareket (sabit, eğilim, üçgen döngü, şok; tamsayı, tohumla aynı, kırpma);
  dayanak (ülkede hiç olmayan mal dahil); varış ve en iyi kapı; ucuz ithalat marjı; sınırın
  paylaşılması (yurt içi + dış ≤ `max_cheap_bps`); kıtlık ithalatı `highest`'e kadar; yalnız
  yurt dışından alan bölgenin yurt içine satması; ihracatta yurt içi önceliği; derinliğin
  orantılı kesilmesi; sıraya bağımsızlık (pazar listesi ters çevrilince aynı gönderiler,
  proptest).
- Doğrulama: §5.2'nin her reddi ayrı test.
- **Bozmalar** (her biri bir testle ya da defterle yakalanmalı, sonra bayt bayt geri
  alınmalı): vergi hazineye yazılmaz; vergi CIF yerine pazar fiyatına; ithalat sınırı
  paylaşmaz; ihracat yurt içinden önce; derinlik kapı başına (ortak değil); endeks yanlış
  bölgeden; ihracat isteği talebe girmez; dış alım "alan bölge satmaz"a sayılır (iz değişmeli
  değil, test yakalamalı).
- Süre: pazarsız 500 aylık oyun bugünküyle en çok %2 farklı; beş pazarla en çok %20 fazla.

### 6.2 2. aşama: ülkede olmayan malların ithali — UYGULANDI (42b6b2c)

**Veri (karalama, gönderilmez):** `tests/tree.rs` ağacı; kullanıcının kaynak kararına göre
bazı mallar hiçbir bölgede yok ya da tek bölgede (ör. ham petrol yalnız Güneydoğu'da, demir
yalnız İç ve Doğu Anadolu'da). Pazarlar yalnız **satar**: Asya ve Rusya ham petrol, Avrupa ve
Amerika alet ve çelik. Gümrük düz %15 (örnek).

**Ölçüm (önce / sonra):** ölü tür (her tür var olduğu bölge-ayların ≥%90'ında üretir);
eksik malda ithalat ÷ kullanım (ay ort., en düşük); zincirin son malları (gıda, ısınma, sepet)
karşılaması; kapanan tesis (tür × bölge, 500. ayda); ithalat yüzünden ucuz alım payı;
gıda fiyatı ve en düşük gıda stoğu; hazine; dış ticaret dengesi (birikimli); firma ölçütleri.

**Kabul:**
- Motor hatası 0, defter her ay tutar.
- Ülkede hiç olmayan malı kullanan bütün türler yaşar (ölü tür yok), derinlik yetiyorsa
  kıtlık ithalatı siparişin ≥%95'ini karşılar.
- Bugünkü ortak güvenceler (`goods-chains-plan.md` §5): gıda ve ısınma karşılaması 24.
  aydan sonra ≥%95; fiyat bandı; sakinlik; toplum güvenceleri kontrolden.
- Kapanan tesis sayısı "önce"den fazlaysa her biri tür × bölge olarak raporlanır (kabul
  değil, karar konusu).
- Gönderilen oyunun izi değişmez (veri gönderilmedi).

### 6.3 3. aşama: ihracat — UYGULANDI (mekanizma af5b21b, testler 06b7675)

**Veri:** 2. aşama + pazarlar **alır**: Avrupa pamuk, meyve, kumaş; Rusya meyve, kumaş;
Asya tahıl, kereste (örnek).

**Ölçüm:** ihraç eden türlerin 500. ay seviyeleri (önce / sonra); ihracat ÷ üretim; ihraç
edilen malın yurt içi fiyatı ve onu kullananların (dokuma, gıda) fiyatı; en düşük gıda stoğu;
son 120 ayda kurdurma ve satın alma; firma kasası 380 → 500. ay; en büyük firmanın satış payı;
bölge-mal başına ihracat yön dönüşü (açılıp kapanma).

**Kabul:**
- Yurt içi alıcıların karşılaması bozulmaz: ihraç edilen malı kullanan tesislerin kıtlık
  payı "önce"den en çok 100 bps kötü; gıda fiyatı ve en düşük gıda stoğu en çok %1 farklı.
- İhracat bir pazarın derinliğini hiç aşmaz (defter).
- Sakinlik: bölge × mal başına ihracat "var/yok" dönüşü 500 ayda ≤20.
- Firma ölçütleri sürer (en büyük pay ≤%50; 240. ayda ≥4 firma 40/50 oyunda).
- Raporlanır (kabul değil): ihracatın seviye büyümesine ve firma kasasına etkisi.

### 6.4 4. aşama: gümrük ve hazine raporu — UYGULANDI (58f9a42)

**İş:** sayfada dış ticaret bölümü (mal başına ithalat/ihracat, denge, hazine); gümrük
taraması.

**Ölçüm:** ithalat gümrüğü 0 / 1.000 / 2.500 / 5.000 bps (bütün mallar; ihracat 0) ×
50 oyun: ucuz ithalat payı, kapanan yerli tesis, hazine 500. ayda, ithalatla yarışan türlerin
fiyatı ve onları kullananların fiyatı.

**Kabul:**
- Gümrük arttıkça ucuz ithalat payı **azalır** (monoton, oyun ortalamasında); bütün
  oranlar 0 iken hazine 500 ay boyunca sıfırdır.
- Hazine her ay = Σ vergi (defter).
- Sayfa testleri (`html.rs`): adlar veriden, dış ticaret yoksa bölüm yok.

### 6.5 Sonra

- **Devlet dinamikleri:** §2.4'teki tablo; ilk aday döviz tavanı (§3.3 c) ve hazineden
  kapanmak üzere olan stratejik tesisi kurtarmak / yeniden kurmak (§3.8 "kuruluş").
- **Tüketim mallarının dış ticareti:** hanenin dış alımı (gıda krizi ithalatı, otomobil),
  tüketim malı ihracatı (giysi).
- **Gerçek ülkeler beş pazarın yerine.** Bunun için bugünden **genel kalması gerekenler:**
  1. `settle` yalnız `Quote { partner, good, side, price, depth, gateways: [(region,
     steps)] }` görür; pazar mı ülke mi bilmez.
  2. `partner` bir numaradır; pazarlar 0–4. Ülke gelince aynı numara alanı.
  3. Teklifi üreten tek fonksiyon (`foreign::quotes`); bugün veriden, sonra ülkenin
     simülasyonundan (ülkenin satılabilir stoğu = derinlik, ülkenin fiyatı = fiyat).
  4. Her `ForeignRoute` iki tarafın tutarlarını ayrı taşır (fiyat, taşıma, iki tarafın
     vergisi); ülke gelince karşı tarafın defterine aynı kayıt yazılır.
  5. Gümrük ortak başına geçersiz kılınabilir olmalı (`tariffs` bugün mal başına; ortak
     başına katman sonra eklenir, şema `goods` altında kalır).
  6. Fiyat dayanağı ortak tarafından verilir; `price_bps` yalnız veri pazarının yoludur.

---

## 7. Kullanıcıya açık sorular (her birine önerim)

1. **Hangi bölgelerde kapı var?** **Öneri:** §2.3 tablosu: liman Marmara, Ege, Akdeniz,
   Karadeniz; kara sınırı Marmara (Trakya), Doğu, Güneydoğu; İç Anadolu kapısız. Doğu ve
   Güneydoğu yalnız Asya (Orta Doğu) ve Rusya'ya açılır.
2. **Hangi pazar neyi satar, neyi alır?** Bugünkü ağaçtaki ticarete giren mallarla (makine,
   otomobil, akaryakıt henüz yok). **Öneri (1960–70'ler havası, genel bilgi):**

   | Pazar | Satar (ithalatımız) | Alır (ihracatımız) |
   |---|---|---|
   | Avrupa | çelik, alet, kimyasal, plastik, gübre | pamuk, meyve, kumaş |
   | Amerika | alet, çelik, gübre, tahıl (yardım buğdayı havası) | pamuk, meyve |
   | Asya (Orta Doğu dahil) | ham petrol | tahıl, meyve, kumaş, kereste |
   | Afrika | ham petrol, demir cevheri | kumaş, alet |
   | Rusya | ham petrol, tomruk, çelik | meyve, kumaş, pamuk |

   Fiyat payları: işlenmiş mallarda Avrupa/Amerika bizden ucuz (%85–90), ham petrolde
   Asya en ucuz; tarım mallarını pazarlar bizden pahalıya alır (%110–125). Derinlik:
   ülke kullanımının %10–30'u. Hepsi örnek; ölçümden sonra kullanıcı seçer.
3. **Gümrük varsayılanı.** **Öneri:** ithal ham mal %10, işlenmiş mal (çelik, alet,
   kimyasal, plastik, kumaş) %25–30, ihracat 0 (dönemin ithal ikameci korumacılığı havası).
   4. aşamanın taraması sayıyı gösterir.
4. **Dış fiyatlar hareket etsin mi?** **Öneri:** 2. aşamada sabit (etki ayrışsın); 3.
   aşamadan sonra yavaş döngü (±%8, 7 yıl) ve isteğe bağlı 1973 petrol şoku (ham petrol ×2–3).
   Bunun için oyunun başlangıç yılının veride belli olması gerekir (bugün yok; ay 1 = 1960
   Ocak ise 1973 Ekim ≈ 166. ay).
5. **İthalat ucuz alım sınırını paylaşsın mı?** **Öneri:** evet (§4.1); koruma gümrükle.
6. **Hazine ne olsun?** **Öneri:** yalnız birikir ve raporlanır; harcanması devlet
   dinamikleriyle.
7. **Döviz / denge kuralı?** **Öneri:** şimdilik yok (§3.3 a); döviz tavanı devletin ilk
   kararı olarak sonra.
8. **Ofis kâr etsin mi?** (ihraç malı yurt içi fiyatla alıp dış fiyatla satmak, ör. TMO
   tarzı devlet tekeli.) **Öneri:** hayır; fark yalnız hacmi belirler, devletin geliri yalnız
   gümrük. Devlet tekeli sonra ayrı bir karar.
9. **İhracat isteği talebe girsin mi?** **Öneri:** evet (§2.4); yoksa ihracat tesisi hiç
   büyütmez.

---

## 8. Riskler ve bozulabilecek güvenceler

1. **Kalıcı sanayi kaybı.** Kapanış kalıcı (§1.2) ve kuruluş yok: gümrük düşük, derinlik
   büyükse ucuz ithalat bir türü bütün bölgelerde kapatabilir; sonra pazarın fiyatı yükselir
   ya da derinliği düşerse ülke o malı üretemez. **Önlem:** sınırın paylaşılması, gümrük,
   ölçümde "kapanan tesis" sayısı; sonra kuruluş mekanizması.
2. **İhracat iç pazarı aç bırakır.** Yalnız yedek üstü fazladan ihraç edilse de ihraç eden
   tesis büyüyene kadar iç kıtlık payı artabilir (kumaş ihracı → giysi). Kabul ölçütü bunu
   denetler.
3. **Kanonik iz.** `settle`'deki yuvarlama ve ağırlık sırası küçük bir değişiklikle izi bozar.
   Dış kaynakları yurt içi dizilerine **eklemeden** ayrı listede tutmak ve boş listede yeni
   kodun hiç sayı üretmemesi şarttır (`goods-chains-plan.md` 1.4'teki tecrübe).
4. **Sınırsız dış dünya.** Dengeleyici yok (§3.3): derinlik dışında ithalatı hiçbir şey
   sınırlamaz; açık birikir, sonuçsuz. Rapor görünür kılar; çözüm devlet kararı.
5. **Hazine işsiz para.** Firmaların işsiz parası gibi amaçsız büyür; devlet dinamiklerine
   kadar yalnız bir sayıdır.
6. **Fiyat kalibrasyonu.** Dayanak normal verimle hesaplanır; kaynağı zengin bölgeler
   dayanağın altında üretir ve ihracatta avantajlı, yoksul bölgeler ithalata yenik olur. Bu
   istenen yön, ama `price_bps` küçük farklarla büyük sonuç verebilir (gap_use ×2).
7. **Firma yoğunlaşması.** İhracat en kısa geri ödemeli işi yaratabilir (yakıt deposu
   tecrübesi, `goods-chains-plan.md` 2.8 öncesi); kural A bunu bugün çözüyor, ölçümde
   en büyük pay izlenir.
8. **Defter karmaşıklığı.** `MaterialsReport`'a beş alan, iki yeni kontrol. Var olan alanların
   anlamı değişmezse eski kontroller aynen kalır; değişirse 300'e yakın testin fikstürleri
   dokunulur. Öneri bu yüzden "yeni alan, eski anlam".
9. **Tamsayı taşması.** fiyat × hareket × endeks × vergi zinciri; her çarpım `math::ratio`
   ile bölünerek, `u128` ara değerle.
10. **Başlangıç hatası.** Ülkede olmayan ve hiçbir pazarın satmadığı girdi oyunu başlatmaz;
    kaynak kararı ve pazar verisi birlikte değişmelidir.
11. **Vic3 benzerliği sınırlı.** Vic3'te fiyat arz-talepten oluşur; burada maliyet artıdır
    (`goods-chains-plan.md` §3.2). Bu yüzden "ticaret yolu fiyat farkını kapatır" etkisi
    burada yalnız yerli tesisin küçülmesiyle ve fiyatın alt kâr payına inmesiyle görülür;
    fiyatlar dış fiyata yakınsamaz.

---

## 9. Kodda güvenilir okuyamadıklarım

- **`setup.rs`** okuma sırasında değişiyordu (iki okuma arasında `calibrated` 288'den 285'e
  kaydı); satır numaraları yaklaşık. `open_types`, `calibrated`, `country_prices`,
  `start_prices`, `Setup::outside_cost`, `connect` fonksiyonlarının içeriği okundu.
- **Kaynaksız bölge kodu** diskte yok (§ okuma notu); 0. aşamanın tezgâh ve başlangıç
  davranışı onun tasarımına göre yazılacak, burada varsayıldı.
- **Kapanış ve kurtarmanın kalkması** `tests/closing.rs` başlığından, `rules.rs` ve
  `month.rs` farklarından okundu; kapanışın kodu (`month.rs`/`finance.rs`) ayrıntılı
  okunmadı.
- **Oyunun başlangıç yılı** veride ya da senaryoda bulunmadı; şok ayları örnek.
- **`firm.rs` sahibine ödeme** yalnız `to_owner` alanından okundu; dış ticaret onu
  değiştirmez.

---

## 10. Uygulandı (2026-12-04): ne yapıldı, hangi karar neden

Aşama 1–4 `feat/companies` dalında. Kullanıcı uyurken, sormadan verilen kararlar burada;
her biri Victoria 3'e en yakın seçenek olarak alındı ve gerekçesi yazılı. Ölçümler §11'de.

### 10.1 Kod haritası

- `src/foreign/rules.rs`: şema (`ForeignRules`, `OfficeRules`, `TariffRules`, `Tariff`,
  `MarketRules`, `QuoteRules`, `MoveRules`, `Cycle`, `Shock`); bilinmeyen alan reddedilir.
- `src/foreign.rs`: §5.2 doğrulaması, `sold_abroad`, `Foreign` (dayanak, kullanım,
  teklifler, hareket, başlangıç varışı).
- `src/trade/abroad.rs`: ofisin kuralları (dış satıcılar ve en iyi kapı, ithalatın derinliğe
  kesilmesi, ihracat istekleri ve gönderileri, tesis başına yurt dışı alım).
- `src/trade.rs`: `settle` dış satıcıları yurt içi satıcılardan sonra görür; `Settled`
  (bölge kayıtları, yurt içi ve dış gönderiler).
- `src/books/abroad.rs`: `check_foreign` (§3.2).
- `src/world.rs`: `foreign_setup` (normal verimli ağaç), ülkede olmayan malın dayanağı,
  ayın teklifleri, hazine (`World::treasury`), `MonthReport.foreign`.
- `src/report.rs` / `src/html.rs`: `ForeignReport`, sayfadaki "Dış ticaret" bölümü.
- `src/trace.rs`: `quote`, `froute`, `treasury` satırları yalnız dış ticaret varken.
- Test verisi: `tests/common/foreign.json` (beş pazar), `tests/common/tree.json` (ağaç,
  `tests/tree.rs`'ten taşındı, içerik aynı).

### 10.2 Kararlar

1. **Dayanak = normal verimli ağacın en ucuz başlangıç fiyatı.** Kuralların kopyasında her
   kaynak her bölgede 10.000 bps, dış ticaret yok; `settle_refs` ile başlangıç fiyatları,
   bölgeler arasında en ucuzu (taşımasız). Neden: dünya fiyatı ülkenin kendi kıtlığından
   bağımsız olmalı (Vic3'e benzetme: dış pazarın fiyatı bizim kıtlığımızdan doğmaz; ayrıntısı kontrol edilmedi); kaynağı kıt
   ülke yurt dışını yanlışlıkla ucuz görmez; ülkede hiç olmayan malın da dayanağı olur.
2. **Ülkede hiç olmayan malın başlangıç fiyatı** = pazarların en ucuz başlangıç varışı
   (kapıda fiyat + dış taşıma + gümrük, endeks 1) + bir adım iç taşıma; yalnız yurt içi
   dayanağı olmayan mala yazılır. Yurt içi ülke dayanağının (en ucuz bölge + bir adım) aynısı.
   Bunun için `catalog::yields` kaynağı hiçbir bölgede olmayan türü, malı bir pazar
   **satıyorsa** kabul eder; yalnız alıyorsa reddeder.
3. **Derinliğin tabanı** (ülkenin başlangıç kullanımı) normal verimli ağaçtan: bölgelerin
   başlangıç talebinin toplamı. Neden: gerçek ülkenin başlangıç fiyatları artık dış varışa
   bağlı; derinlik de onlara bağlı olsaydı döngü olurdu. Kurallardan çıkar.
4. **Fiyat endeksi** kapı bölgesinin sepetidir (bu ay ÷ başlangıç): pazar fiyatı ülkenin
   enflasyonuyla yürür, dış fiyat kendi başına sabit kalıp ülkeyi ezmez.
5. **Kura tohumu** = `firms.tie_seed` (yoksa 0). **Kapı eşitliği** (aynı varış ya da aynı net)
   tohum, ay, pazar kimliğinin karması, mal, bölge ve yön üstünden FNV kurasıyla; liste
   sırası ya da pazar numarası kullanılmaz. Döngünün evresi de pazar kimliğinden.
6. **İthalat marjı yalnız ucuz alımda.** Ucuz alım marjlı varışla (varış ÷ (1 − marj))
   kıyaslanır ve ağırlıklanır; kıtlık alımı gerçek varışla, `highest`'e kadar. Ödenen her
   zaman gerçek varış. Neden: ticaret yolu hacmi fiyat farkıyla büyür (görevde verilen Vic3 ilkesi); marj, yerli
   üreticiyi küçük farklarda korur, kıtlıkta ülkeyi aç bırakmaz.
7. **Yurt içi ve yurt dışı ucuz alım aynı tavanı paylaşır** (`max_cheap_bps`): yerli
   üreticinin koruması dış ticaretle gevşemez.
8. **"Alan bölge satmaz"** yalnız yurt içi açık pazardan hesaplanır (değişmedi). Yalnız
   yurt dışından alan bölge yurt içine satmaya devam eder; alıcı olmayan bölge yalnız yurt
   dışından alır.
9. **Bu ay bir malı yurt dışından alan bölge onu yurt dışına satmaz** (aynı malda giriş-çıkış
   döngüsü olmasın).
10. **İhracat isteği:** pazar başına istek = derinlik × min(en büyük fark × çarpan, tavan);
    fark = (marjlı net − kendi) ÷ kendi, marjlı net = (fiyat − dış taşıma − iç taşıma) ×
    (1 − ihracat marjı), kendi = üreticinin fiyatı + ihracat vergisi. Bölgeler arası bölünme
    kalan satılabilir × (marjlı net − kendi + 1) ağırlığıyla; bölgenin bütün pazarlara
    gönderisi kalan satılabilir stokta kesilir. İstek (kesilmeden önce) üreticinin talebi
    sayılır (dış talep üretimi büyütsün diye; Vic3 ayrıntısı kontrol edilmedi).
11. **İhracat yurt içinden sonra:** kalan satılabilir stok = stok − kendi sipariş × (1 +
    yedek) − yurt içi gönderiler. Yurt içi alıcı önce gelir; dışarı yalnız artan gider.
12. **Üretici kendi fiyatını alır; ihracat vergisi yalnız hazineye; ofis kâr etmez.** Pazar
    fiyatı ile üretici fiyatı arasındaki fark (taşıma ve marj sonrası) kimsenin kasasına
    girmez; ülkeye dışarıdan para girişi yalnız satılan malın bedelidir.
13. **Hazine yalnız birikir** (harcama yok; devlet dinamikleri sonraya).
14. **Pazar listesi boş olabilir** (0–16); oyun dış ticaretsiz oyunla aynıdır.
15. **Fiyat hareketi:** eğilim 12 ayda bir basamakla bileşik; döngü üçgen dalga (tohumlu evre);
    şoklar çarpan; sonuç [100, 100.000] bps'e kırpılır. Hepsi tamsayı.
16. **Test verisi** (`tests/common/foreign.json`, gönderilmez): kapılar Marmara, Ege,
    Akdeniz, Karadeniz, Doğu, Güneydoğu (İç Anadolu kapısız); adımlar §2.3 tablosundan
    (Avrupa M2/E3/A4/K4, Amerika M6/E6/A6, Asya M4/A3/D2/G2, Afrika M4/E4/A3, Rusya
    M3/K2/D2); mallar §7.2 tablosundan; satış payları %85–95, alış payları %110–120;
    derinlik satarken %15–20, alırken %10–15; gümrük ham mal %10, işlenmiş %25 (çelik ve
    alet %30), ihracat 0; marjlar %5, fark çarpanı ×2, ihracat tavanı %50; fiyatlar sabit
    (hareket yok). Hiçbiri ölçüme göre ayarlanmadı.

### 10.3 Plandan ayrılan yerler

- §6.1 `tests/foreign.rs` "gıda + tahıl + tuz" küçük dünyası yerine tam ağaç + beş pazar
  kullanıldı (aynı bağımsız hesap; daha çok yol). Sıraya bağımsızlık proptest değil, ters
  çevrilmiş pazar listesiyle aynı dünya testi.
- Ülkenin başlangıç kullanımı (derinliğin tabanı) gerçek ağaçtan değil normal verimli
  ağaçtan (karar 3).
- 3. aşamanın kodu 1. aşamayla birlikte geldi (aynı `settle`); 3. aşamanın commit'i
  testlerdir.

### 10.4 Testler ve bozma denemeleri

Birim: `foreign::tests` (doğrulama retleri, hareket, teklif, başlangıç varışı, tohum),
`trade::abroad::tests` (marj, ortak tavan, kıtlık, derinlik, yurt içine satış, ihracat
önceliği ve marjı, giriş-çıkış yasağı, sıradan bağımsızlık, kapı kurası),
`catalog::tests` (her yerde olmayan kaynak). Bütünleşik (`tests/foreign.rs`): bağımsız hesap,
boş pazar = aynı oyun (iz), ters sıra = aynı oyun, ülkede olmayan ham petrol, ihracat
yalnız artandan, kapı fiyatı kendi sepetiyle, sayfa. Test sayısı 341 → 376.

Bozmalar (her biri sonra bayt bayt geri alındı), hepsi yakalandı: derinlik yok sayılır;
ucuz ithalatta marj yok; ihracatta yedek yok; hazineye ithalat gümrüğü girmez; ithal eden
bölge ihraç eder; ülkede olmayan malın dayanağı yazılmaz; dış pazar istisnası yok; gümrük
sınır değeri yerine pazar fiyatına; pazar isteği talebe girmez; ucuz alım tavanı gevşer;
endeks hep Marmara'dan (ilk denemede **yakalanmadı**, kapı fiyatı testi eklendi); sayfada ad
kaçırılmaz; dış ticaretsiz oyunda bölüm çıkar. Derinlik, yedek ve giriş-çıkış bozmalarını
yalnız birim testleri yakaladı: beş pazarlı ağacın 60 ayında bu sınırlara hiç dayanılmıyor.

## 11. Ölçümler (2026-12-04)

50 oyun (`trace::games()`: 10 senaryo + 40 geliştirme dünyası) × 500 ay, firmalı gönderilen
kurallar + ağaç; "+f" = beş pazar (`tests/common/foreign.json`), "eksik" = s7–s10'daki
kaynağı eksik ağaç (ham petrol yalnız Marmara ve Güneydoğu'da, orman Doğu ve Güneydoğu'da
yok, …). Oran 24. aydan sonra. Program: `target/backup/s11/exp`.

### 11.1 Dört düzen

| | ağaç | ağaç+f | eksik | eksik+f |
|---|---|---|---|---|
| hata | 0 | 0 | 0 | 0 |
| kapanan tesis (50 oyunda) | 10 (Doğu orman) | **50**: Ege petrol 20, İç Anadolu petrol 20, Doğu orman 10 | 0 | 0 |
| gıda stoğu en düşük / medyan (bps) | 13.033 / 14.392 | 13.113 / 14.380 | 13.171 / 14.510 | 13.158 / 14.517 |
| ısınma en düşük | 12.422 | 13.108 | 12.389 | 12.476 |
| mobilya <%95 bölge-ay | 0 | 0 | 310 | 142 |
| Doğu+Güneydoğu mobilya 25–35. ay en düşük | %100 | %100 | %86,7 | %87,8 |
| sepet açığı Doğu / Güneydoğu mobilya (bölge-ay) | 0 / 0 | 0 / 0 | 120 / 185 | 15 / 120 |
| en büyük firma payı en çok / ort. | 27,5 / 20,7 | 25,7 / 20,6 | 26,1 / 21,2 | 24,8 / 20,8 |
| gümrük = 500. ay hazine (oyun başına) | 0 | 360.235 TL | 0 | 317.077 TL |
| ithalat (sınır) / ihracat, TL/yıl | 0 / 0 | 70.557 / 32.472 | 0 / 0 | 78.428 / 51.811 |
| net dışarı akan, TL/yıl (satış hasılatının %'si) | 0 | 38.084 (%0,11) | 0 | 26.616 (%0,08) |
| süre (50 oyun, tek düzen) | 8,8 s | 8,9 s | 8,3 s | 8,5 s |

Hane malı fiyatları (24–500. ay, bölge ortalaması) dört düzende de %1'in altında farklı;
taşınan paylar da öyle (eksik+f'de petrolün yurt içi taşınan payı %56 → %45: dışarıdan geliyor).

### 11.2 Pazar ve mal başına hacim (birim/oyun, 500 ay)

ağaç+f: Asya petrol satar 528.201, Rusya petrol satar 416.431, Afrika petrol satar 213.755;
Avrupa meyve alır 122.461, Rusya meyve alır 104.913, Asya tahıl alır 91.108, Asya kumaş
alır 31.057; Rusya çelik satar 19.258, Avrupa çelik 11.997, kimyasal 10.056; Afrika alet
alır 9.040; kalanlar 5.000'in altında (Amerika her malda < 500).

eksik+f: Asya petrol 622.133, Rusya petrol 507.959, Afrika petrol 200.722, Afrika demir
115.290; Avrupa meyve alır 194.555, Rusya meyve 189.425, Asya tahıl 137.826, Asya kumaş
70.997; Rusya tomruk satar 6.595 (hepsi Doğu'ya); işlenmiş mal ithalatı neredeyse sıfır
(< 50).

### 11.3 Gümrük taraması (ihracat 0, bütün ithalat aynı oran)

| ithalat gümrüğü | 0 | 1.000 | 2.500 | 5.000 |
|---|---|---|---|---|
| ağaç+f: ucuz ithalat payı (bütün girdi alımında) | %0,42 | %0,17 | %0,23 | %0,03 |
| ağaç+f: ithalat (sınır) TL/yıl | 366.200 | 217.675 | 56.098 | 3.348 |
| ağaç+f: kapanan yerli tesis | 333 (5 bölgede petrol 50'şer, 3 bölgede demir 25–30) | 250 (5 bölgede petrol) | 20 (İç Anadolu petrol) | 0 |
| ağaç+f: hazine 500. ay | 0 | 888.784 | 582.981 | 69.681 |
| ağaç+f: net dışarı akan TL/yıl | 319.395 (%0,99) | 174.933 (%0,54) | 23.141 | −29.556 |
| eksik+f: ucuz ithalat payı | %0,12 | %0,00 | %0,00 | %0,00 |
| eksik+f: Güneydoğu mobilya açığı (bölge-ay) | 85 | 120 | 184 | 185 |
| eksik+f: hazine 500. ay | 0 | 327.455 | 256.250 | 8.162 |

(Kapanan sayısı Doğu orman kapanışları hariç.) Gümrük 0 iken hazine 500 ay boyunca 0
(kabul ✓). **§6.4 kabulü "gümrük arttıkça ucuz ithalat payı monoton azalır" tutmadı:**
1.000'de %0,17, 2.500'de %0,23. Sebep ölçüldü: 1.000 bps'te bütün petrol kuyuları kapanıyor,
petrol ithalatı ucuz alımdan kıtlık alımına dönüyor (pay düşüyor ama ithalat büyük). İthalat
hacmi ve kapanan tesis gümrükle monoton azalıyor.

### 11.4 Riskler (ölçülen)

1. **İthalat yerli türü siliyor.** Varsayılan gümrükle (ham %10, işlenmiş %25–30) 50 oyunun
   20'sinde Ege ve İç Anadolu petrol kuyuları 15. ayda duruyor, 50–55. ayda kapanıyor;
   kapanış kalıcı. İşlenmiş mal gümrüğü de %10 olunca (1.000 taraması) beş bölgenin petrolü
   50 oyunun hepsinde kapanıyor (ithal kimyasal yerli ham petrol talebini düşürüyor);
   gümrük 0'da üç bölgede demir de gidiyor. Gümrük %25'te yalnız İç Anadolu (20 oyun), %50'de
   hiçbiri. Kapanan kuyuların yerini ithalat dolduruyor: gıda, ısınma ve sepet bozulmuyor.
   Ama dış fiyat yükselirse (şok, ileride) ülke petrolü üretemez: kuruluş/yeniden kuruluş
   mekanizması dış ticarette ithalat yüzünden kapananı geri getirmiyor (açılmadı, ölçülmedi).
2. **Para akışı sınırlı ama tek yönlü.** Net dışarı akış satış hasılatının yılda %0,1'i
   (varsayılan gümrük), gümrüksüzde %1'i; 500 ayda birikimli. Hazine yılda ~8.600 TL
   (hasılatın %0,03'ü) doğrusal büyüyor; harcanmıyor. Dengeleyici yok.
3. **İhracat iç kıtlık yaratmadı.** Gıda/ısınma en düşük stoğu ve sepet karşılaması
   dış ticaretle kötüleşmedi; ihraç eden bölgede o malı kullanan tesis hiç kıtlık çekmedi
   (test). Meyve ve tahıl ihracatı büyük (ayda 200–400 birim pazar başına).
4. **Mobilya açığı kapanmadı.** Tomruk yalnız Rusya'dan ve yalnız Doğu kapısından (2 adım)
   geliyor: Doğu'nun açığı 120 → 15 bölge-ay; Güneydoğu'nun 185 → 120 (Güneydoğu'ya tomruk
   satan pazarın kapısı yok; Doğu'dan iç taşıma pahalı). En düşük %86,7 → %87,8.
5. **İhracat pahalı ormanlara iş vermedi.** Kereste ihracatı sıfır (Asya alır, ama kapıları
   Akdeniz/Doğu/Güneydoğu; pahalı ormanlar Marmara, Ege, İç Anadolu'da, net fiyat marjı
   geçmiyor); orman üretimi değişmedi. Tomruğu alan pazar yok.

### 11.5 Doğrulanmayanlar

- Şok ve döngü yalnız birim testinde; hareketli fiyatla 500 aylık ölçüm yapılmadı.
- Firmasız kurallarla ölçülmedi; gönderilen tek tesisli `food.json`'a dış pazar eklenip
  ölçülmedi.
- Kapanan yerli tesisin sonradan geri gelip gelmediği (yeniden kuruluş) ayrıca izlenmedi;
  kapanış sayısı 500. ay durumudur, yeniden açılan 0.
- §6.3'ün "ihracat yön dönüşü ≤ 20" ve "firma kasası 380 → 500" ölçütleri ölçülmedi.

## 12. İthalata yenilen tesis ve ülke senaryosu (2026-12-04, s12)

Kullanıcı uyurken yapıldı; kararlar Victoria 3'e en yakın seçenekle verildi. Program ve
çıktılar `target/backup/s12/` (`exp/`, `mut/`).

### 12.1 Ölçüm: ithalatın kapattığı kuyu geri geliyor muydu?

§11.4'ün 1. riski. Hareketli dış fiyatla (petrol satan üç pazarda — Asya, Afrika, Rusya —
120. aydan sonuna şok; şok pazarın bütün mallarına uygulanır) 50 oyun × 500 ay, firmalı:

| Düzen | Kapanan kuyu | Yeniden kurulan (eski kod) | Ülke kısa kaldı mı? |
|---|---|---|---|
| ağaç+f, şoksuz | Ege 20, İç Anadolu 20 (50.–55. ay) | 0 | hayır |
| ağaç+f, ×2 ve ×3 şok | aynı | 0 | hayır: Marmara ve Güneydoğu kuyuları büyüyor, ithalat ~0, kimya eksiği ayda ~5 birim |
| petrol yalnız Ege'de (%30), ×4 şok | Ege 40/50 oyunda (53.–55. ay) | **0** | **evet**: şoktan sonra ithalat 0, yerli 1.600–3.700/ay, kimya tesislerinin siparişi 30.000'den 22.000'e düşüyor |

Ağaçta kapanan kuyuların geri gelmemesi doğru: yurt içinde ucuz kuyu var (Marmara 158,
Güneydoğu 146 kuruş; kapanan Ege kuyusunun yeni fiyatı ~380). Ama tek kuyulu düzende kural
kurması gereken yerde kurmuyordu.

**Sebep** (tek oyunda `found::prospect` izlendi): ilk adımın fiyatı 380, kâr pozitif
(ayda 20.700), açık talep 4.818 birim; ret sebebi **yeni fiyat > kapalı tesisin donmuş fiyatı
(373)**. Donmuş fiyat kapanırken kalır ve bir daha değişmez; dış fiyat ne kadar yükselirse
yükselsin sınır oydu. Ayrıca karşılaştırmadaki "dışarıdan en ucuz varış" yalnız yurt içi
bölgeleri sayıyordu; yurt dışı varış (gümrüklü) hiç yoktu.

### 12.2 Düzeltme (commit `1bb0eff`)

- Kuruluşun fiyat sınırı: malın bölgeye **en ucuz varış fiyatı** = başka bölgelerin açık
  üreticisinin fiyatı + taşıma ile yurt dışı varışın (pazar fiyatı + dış taşıma + gümrük +
  iç taşıma; marjsız; bu ayın tekliflerinden, `trade::abroad::landed`) küçüğü. Alıcılar
  bugün bunu öder; yeni fiyat bunu aşarsa ucuz alımı sürdürürler. Mal **hiçbir yerden
  gelmiyorsa** sınır yine donmuş fiyattır (talep o fiyatla ölçüldü; değişmedi).
- Kapalı tesisin girdisi de yurt dışından gelebilir sayılır (yalnız yurt dışından gelen
  girdiyle kurulamıyordu).
- Bağımsız denetim (`found::check` → `rebuilt`) aynı sınırla yeniden yazıldı.
- Kurtarma ya da destek yok; sayı ayarlanmadı.

Sonuç (aynı 50 oyun): petrol yalnız Ege'de, ×4 şok → 40/40 kapanan kuyu 125. ayda yeniden
kuruluyor (bekleme 6 ay; firmalar teklif etmiyor, bağımsızlar kuruyor), 500. aya kadar açık;
ucuz ithalat varken (53.–120. ay) hiçbiri kurulmuyor. Bu uç dünyanın geri kalanı sağlıklı
değil (düzeltmeden sonra ölçüldü, petrolden bağımsız sayılmadı): 50 oyunda 1.631 kapanış,
285 yeniden kuruluş (230'u yine kapanıyor), 500. ayda demir 20, patlayıcı 20, çelik 15
oyunda hiçbir bölgede açık değil. Sebebi incelenmedi; ülke senaryosunda bu olmuyor. Ağaç+f'de Ege ve İç Anadolu kuyuları
yine kurulmuyor (doğru ret). Gıda izi 100/100 aynı (gönderilen oyunda kapanan tesis yok).

Testler: `tests/foreign.rs::a_well_closed_by_imports_is_refounded_when_imports_get_dear`
(önce kırmızı: hiç kurulmuyordu), `found::tests::a_dear_import_lets_a_price_above_the_frozen_one_found`
(önce kırmızı), `found::tests::a_closed_plant_sees_foreign_arrivals_for_its_good_and_inputs`,
`trade::abroad::tests::the_landed_price_is_the_cheapest_selling_market_with_tariff_and_freight`.
Bozmalar (yedisi de yakalandı, dosyalar bayt bayt geri döndü; `mut/taskA.txt`): eski kural,
yurt dışı varış yok, girdide yurt dışı yok, gelmeyen malda sınır yok, denetim eski kuralla,
varışın en pahalısı, marjlı varış.

### 12.3 Açık kalan: yeniden kurulan tesis büyümüyor, ülke kısa kalıyor

Tek kuyulu düzende yeniden kurulan Ege kuyusu 500. aya kadar **bir seviyede** (17 iş yeri,
ayda ~630–675 birim) kalıyor; Ege'nin talebi ~5.400–6.300, ülkeninki ~24.000. Kuyu kârlı
(ayda ~19.400), büyümek istiyor (`wanted` = 17 iş yeri), ama:
- kendi kasasıyla büyüyemiyor: adım bedeli 17 × iş yeri değeri (~970.000) kasadan yedek
  düşünce kalanı aşıyor; kâr payı kasayı biriktirmiyor (500. ayda ~600.000);
- firma kurdurmuyor: firmanın kazancı (`stake::gain`) bugünkü kârın payıdır, yeni
  kapasitenin satacağı ek mal sayılmıyor; bağımsızların tek seviyesine bir seviye ekleyen
  firma kârın yarısını alır (~9.700/ay) → geri ödeme ~100 + 6 ay > 96.
Victoria 3'te kârlı ve talebi karşılanmayan bina yatırım havuzundan hızla büyür. Büyüme
kazancının hesabı firma kuralıdır (D1, onaylı); kullanıcı kararı. Değiştirilmedi.

### 12.4 Ülke senaryosunda dış ticaret

`goods-chains-plan.md` §4.7: kaynak tablosu, güvenceler ve 50 oyunluk ölçüm (pazar ve mal
başına hacim, hazine, net akış). Kısaca: gümrük = hazine oyun başına ~339.000 TL; ithalat
83.600, ihracat 56.300 TL/yıl; net dışarı akış satış hasılatının %0,09'u; ithalatın
neredeyse hepsi ham petrol (Asya, Rusya, Afrika) ve Afrika demiri, ihracat meyve (Rusya,
Avrupa), tahıl ve kumaş (Asya). Doğu'nun petrol kuyusu 50/50 oyunda kapanıyor; sebebi
Güneydoğu'nun yurt içi petrolü (ham petrol gümrüğü 0 → %50 taramasında 50/50/50/45/50
kapanış): gümrük bu kuyunun kaderini belirlemiyor. Gümrük devletin kaldıracı, sonra
tasarlanacak; "geçen" bir oran aranmadı.

### 12.5 Doğrulanmayanlar

- Şoklu ölçümde şok pazarın bütün mallarına uygulandı (mal başına şok şemada yok).
- Firmasız kurallarla Görev A'nın şok ölçümü yapılmadı (ülke senaryosu ölçümü firmasız da yapıldı).
- Yeniden kurulan kuyunun "açık kalması" tek kuyulu düzende ölçüldü; ağaçta ve ülkede
  yeniden kuruluş hiç tetiklenmedi.
- Gıda açığının (ülke, `growing`/`aging`) meyve kesintisinin sebebi ölçülmedi.
