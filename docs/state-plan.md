# Devlet: bütçe, gümrük, okul, kamu tesisi, anlaşma (plan, 2026-12-04; koddan önce yazıldı)

**Durum:** yalnız plan; kod yok. Sahibinin isteği: "devlet okul açacak; gümrük koyacak;
bir mal kıtsa ithalatı, boldsa ihracatı destekleyecek; sınırlı sayıda kamu fabrikası
açabilecek; bir devlet hazinesi olacak ama çok harcayamayacak; devletin kazandığı bir havuza
girecek; biz (şirketler, oyuncular) devletle anlaşma yapıp ona baskı kurabileceğiz; ileride
başka ülkelerde fabrika açıp orada satıp kârı eve getireceğiz." Daha önce devlete
bağlananlar: askeri malların (mermi, top) alıcısı olmak ve batan bir tesisi kurtarıp
kurtarmama kararı.

Yazım kuralı öbür planlarla aynı:
- **Doğrulandı** yazan cümleler koddan ya da ölçüm belgesinden okundu (yollar
  `crates/moneywar-companies/` altında, başka crate ise adıyla).
- **Öneri** yazan her sayı benim önerimdir, ölçülmedi; ölçümden sonra sahibi seçer.
- Victoria 3 (Vic3) için yazdıklarım genel bilgidir, **kontrol edilmedi**; yalnız yön
  göstermek için. Oyun özgündür; Vic3'ün tablosu ya da formülü kopyalanmaz.
- Para kuruştur, tamsayıdır; oranlar baz puandır (bps, 10.000 = %100). Kayan nokta yok.

---

## 1. Bugün ne var, ne eksik

### 1.1 Var olanlar (doğrulandı)

| Parça | Nerede | Ne yapar |
|---|---|---|
| Dış ticaret ofisi | `src/trade/abroad.rs`, `src/foreign.rs` | Sabit kurallarla ithal ve ihraç eder; kâr etmez, stok tutmaz |
| Gümrük oranları | `scenarios/country.json` → `foreign.tariffs` | Mal başına, yön başına **sabit**: ham mal ithalatı %10; kimyasal, gübre, patlayıcı, plastik, kumaş, kereste %25; çelik, alet %30; ihracat 0 |
| Hazine | `World::treasury` (`src/world.rs`) | Gümrük girer, **hiç çıkmaz**. Denetim: `books/abroad.rs` (hazine sonu = başı + ithalat vergisi + ihracat vergisi) |
| Sahiplik defteri | `Holdings` (`src/holdings.rs`) | Tesis başına: bağımsız seviye + firma başına seviye; toplam = tesisin seviyesi |
| Kurdurma bedeli | `Company.grant`, `month.rs` | Firma yeni seviyenin parasını öder; para tesisin kasasına girer (`books.rs` gelir satırı `grant`) |
| Yeniden kuruluş | `src/found.rs` | Kapalı tesisi önce firmalar, 6 ay sonra bağımsızlar kurar (bağımsızlar parayı **dışarıdan** getirir) |
| Kurtarma | yok | Karar 6 ve 9 (`company-rivals-plan.md`): dış parayla kurtarma yok, durmuş tesis küçülür ve kapanır |
| Okul (toplum) | `moneywar-society`: `education.rs`, `needs.rs`, `step.rs` | Bölge başına tek sayı `education_level_bps`; hedefi `yatırım × okul karşılaması`; ayda en çok 42 bps hareket |

### 1.2 Ölçülen büyüklükler (ülke senaryosu, 50 oyun × 500 ay; `goods-chains-plan.md` §4.7)

- 500. ayda hazine oyun başına **~339.000 TL**: yılda ~8.100 TL, ayda **~680 TL**.
- Net dışarı akış satış hasılatının yılda %0,09'u (27.308 TL/yıl). Buradan hasılat yılda
  ~30 milyon TL çıkar (hesap, ölçülmedi). Yani gümrük hasılatın ~%0,03'ü.
- Karşılaştırma: bir firmanın başlangıç kasası 154.071 TL (`firms.start_fund`); bir gıda
  seviyesinin tahmini fiyatı ~15.400 TL (`company-rivals-plan.md`, tahmin).

**Sonuç:** gümrük tek başına devletin bütün oyun boyunca iki firma kasası kadar parası
olmasını sağlar. "Çok harcayamasın" şartı bugünkü gelirle zaten fazlasıyla tutar. Okul ya
da kamu tesisi anlamlı olacaksa küçük bir ikinci gelir gerekir (§2.1).

### 1.3 Eksikler

Devletin kendi kararları hiç yok:
- gümrük değişmiyor;
- harcama, vergi, kamu sahipliği, kurtarma yok;
- askeri mal ve anlaşma yok, yurt dışında tesis yok;
- okul yeri ve eğitim yatırımı yalnız toplum senaryosundan ve olaylardan geliyor
  (`Event.education_bps`).

---

## 2. Bütçe

### 2.1 Gelir

**Vic3'te (genel bilgi, kontrol edilmedi):** birçok vergi (kişi başı, gelir, kâr payı,
tüketim), gümrük ve devlet binalarının kârı; harcama tarafında borç ve altın rezervi.

**Öneri: üç gelir, en az olanı.**

| Gelir | Kim öder | Bugün bu para nereye gidiyor | Ekonomiye etkisi |
|---|---|---|---|
| Gümrük (var) | ithal eden tesis | hazine | var (bugünkü gibi) |
| **Dışarı giden kâr payı vergisi** (yeni, öneri %10) | bağımsız sahiplerin payı + firmaların sahibine verdiği para (`to_owner`) | **oyunun dışına** | **sıfır**: yalnız dışarı çıkan paradan kesilir |
| Kamu tesisinin kâr payı (4. aşama) | kamu seviyelerinin payı | (yoktu) | kâr payı bölünmesiyle aynı kural |

**Neden kâr payı vergisi (öneri):** bugün bağımsızların ve firma sahiplerinin payı oyundan
çıkıyor (doğrulandı: `foreign-trade-plan.md` §1.3, `holdings::split`). Vergiyi yalnız bu
çıkan paydan almak tesislerin kasasını, firmaların kasasını, fiyatları ve kararları
**hiç değiştirmez**. Değişen tek sayı hazinedir. Bu, "veri yokken oyun aynı" güvencesinden
daha güçlü bir test verir: vergi açıkken de bütün iz, hazine sütunu dışında bayt bayt aynı.

**Reddedilenler:**
- *Maaş vergisi ve satış vergisi:* fiyat maliyet artıdır (`market::next_price`); vergi
  maliyete girer, fiyata geçer, gıda ve sepet pahalanır. Toplumun güvenceleri bozulabilir.
- *Firma kasasından vergi:* firma yatırımını yavaşlatır; kurdurma ve satın alma ölçümleri
  (bağımsız payı, en büyük firma payı) yeniden açılır.
- *Borç:* "çok harcayamaz" ile çelişir. İlk sürümde yok.

### 2.2 Havuz

Havuz bugünkü `World::treasury`'dir. Yeni olan, defterin satırlara ayrılmasıdır:
- gelir satırları: gümrük, kâr payı vergisi, kamu kâr payı, özelleştirme bedeli,
  anlaşma ücreti;
- gider satırları: okul, ihracat primi, kuruluş ve kurdurma, kurtarma, askeri alım,
  sözleşme.

Rapor, her satırı aylık ve birikimli gösterir.

### 2.3 Harcama kuralı ("çok harcayamaz")

**Öneri, iki kural:**

1. **Cari harcama tavanı.** Her yılın başında (her 12. ayda) yıllık bütçe hesaplanır:
   `B = min(geçen 12 ayın geliri × spend_bps, hazine − taban)`. Öneriler: `spend_bps`
   %50; taban = geçen yılın gelirinin 1 katı. Ayda en çok `B / 12` harcanır. Harcanmayan
   havuzda kalır; sonraki yıla taşınmaz (tavan yine gelirden hesaplanır).
2. **Sermaye harcaması** (kamu tesisi kurmak, kurtarmak) yıllık bütçeden değil havuzdan
   yapılır. Şartları:
   - havuz ≥ bedel + taban;
   - en çok 60 ayda bir (öneri);
   - aynı anda en çok bir yapım.

**Borç yok:** hazine hiçbir zaman eksiye düşmez. Bu bir denetimdir, kural değil.

**İlk yıl:** geçmiş gelir yoksa bütçe 0'dır. Devlet ilk 12 ay hiç harcamaz.

### 2.4 Paranın yolu (her kuruş nereden gelir, nereye gider)

Bugün (doğrulandı): gümrük, şirket kesiminden **çıkıp** hazinede durur; yani dolaşımdan
çekilir. Harcama onu geri getirir. Şirket kesimi zaten açık bir sistemdir: dış girdi,
taşıma ve sahiplere giden para her ay çıkar.

| Akış | Kimden | Kime | Defter satırı |
|---|---|---|---|
| Gümrük | tesis (`purchases`) | hazine | var |
| Kâr payı vergisi | dışarı giden pay | hazine | yeni; tesis ve firma defteri **değişmez**, yalnız "dışarı giden" küçülür |
| Kamu kâr payı | tesis (`payout`) | hazine | `split`'te yeni pay |
| Özelleştirme | firma kasası | hazine | satın alma bedeli, bağımsıza gider gibi |
| Anlaşma ücreti | firma kasası | hazine | yeni |
| Okul | hazine | haneler (öğretmen maaşı) | toplumun geliri; maaş gibi şirket defterinden çıkar |
| İhracat primi | hazine | üretici tesis | yeni gelir satırı (`sales` yanında) |
| Kuruluş, kurdurma | hazine | tesis (yapım + açılış kasası) | bugünkü `grant` ve `founding` yolu, ödeyen "devlet" |
| Kurtarma | hazine | tesis kasası | yeni gelir satırı; karşılığında seviye (§3.3) |
| Askeri alım | hazine | üretici tesis | satış (`sales`) |
| İthalat sübvansiyonu | (yok, öneri) | — | ithalat desteği yalnız gümrük indirimiyle; hazineden dışarı para çıkmasın |

**Denetim (yeni, `check_state`):**
- `hazine(ay sonu) = hazine(ay başı) + Σ gelir satırı − Σ gider satırı`;
- her satırın karşı tarafta eşit bir kaydı var;
- cari harcama ≤ `B / 12`;
- hazine ≥ 0.

---

## 3. Yetkiler

Her yetki için aynı başlıklar kullanılıyor: Vic3'teki karşılığı, en basit kural, veri, maliyet,
bozabileceği şey ve nasıl ölçüleceği. Anahtar adları öneridir; hepsi `state` anahtarı
altındadır ve **anahtar yoksa yetki yoktur**.

### 3.1 Okullar

**Bugün toplumda nasıl çalışıyor (doğrulandı):**
- Okul yeri bir **arzdır**: `Living.supplies[Supply::Learning]`, senaryodan gelir.
- Öğrenci: 7 yaş ve üstü çocuklar ile o ay 15'ine girenler (`needs.rs:181`).
- Eksik yer, okul arz açığıdır (`access[Learning].supply_gap`).
- Seviye bu hedefe ayda en çok 42 bps yürür (`education::next_level`):
  `hedef = education_investment_bps × (10.000 − açık) / 10.000`.
- Seviye yalnız **yeni yetişkinlerin** eğitim payını değiştirir (`entrant_mix`).
  Eğitim katılımı değiştirir; lise ve üstü teknik ve uzmanlık işlerine girer.
- Yatırım bugün yalnız olaylarla (`Event.education_bps`) değişir. Okul refahta %10
  ağırlıktadır.
- Şirket crate'i arzları zaten her ay üzerine yazabiliyor (gıda ve ısınma beslemesi,
  `setup.rs` ~992).
- **Önemli:** ülke senaryosundaki 20 tesisin hepsi `general` iş kullanır. Eğitim
  şirketlere bugün yalnız işgücünün büyüklüğüyle dokunur (eğitimli de genel işe girebilir,
  `labor.rs` `WORKER_CELLS`).

**Vic3:** okul kurumu ve okuma yazma oranı; parası bütçeden.

**Kural (öneri):**
- Her yıl, bütçenin okul payı (öneri %40) bölgelere **okul açığına göre** bölünür.
- Para, okul yeri satın alır: `ek yer = pay ÷ yer bedeli`. Ek yer toplumun
  `Supply::Learning` arzına eklenir, en çok açığı kapatacak kadar (fazlası havuzda kalır).
- Okul açığı olmayan bölgeye para gitmez.
- `education_investment_bps`'i yükseltmek (kalite) ikinci kaldıraçtır; ilk sürümde yok.

**Veri:**
`state.schools = { share_bps: 4000, place_cost_wage_bps: 500 }`. Bir yerin aylık bedeli,
bölgenin genel maaşının %5'idir (öneri: 20 öğrenciye bir öğretmen).

**Maliyet:** para hanelere öğretmen maaşı olarak gider. Toplum bu parayı stok olarak
tutmaz; şirket defterinden maaş gibi çıkar.

**Bozabileceği şey:**
- Senaryolarda okul açığı yoksa hiçbir şey olmaz. **0. aşamada ölçülmeli.**
- Eğitim katılımı artırır, işsizlik değişir. Toplum güvencesi (işsizlik ≤ kontrol + 300 bps)
  tutmayabilir.
- Eğitimliler teknik işlere kayar, genel iş için aday azalır, şirket kadroları dolmaz.

**Ölçüm:**
- bölge başına okul açığı (önce ve sonra) ve eğitim seviyesi;
- genel işlerin doluluğu, işsizlik ve refah (kontrole göre);
- okula giden TL/yıl.

### 3.2 Gümrük politikası

**Vic3:** ticaret politikası (korumacılık ya da serbest ticaret) ve mal başına ithalatı ya
da ihracatı teşvik ya da engelleme. Ayrıntısı kontrol edilmedi.

**Dün gecenin bulgusu (doğrulandı, `foreign-trade-plan.md` §11.3, §12.4):**
- Ağaç + beş pazarda **gümrük, kuyuların yaşayıp yaşamayacağını belirliyor.** İthalat
  gümrüğü 0 / %10 / %25 / %50 iken 333 / 250 / 20 / 0 yerli tesis kapanıyor. Kapanış
  kalıcı; dış fiyat çok yükselince yeniden kuruluş geri getiriyor (`1bb0eff`).
- Ülke senaryosunda Doğu kuyusunu ise gümrük değil, **yurt içi rakip** (Güneydoğu
  petrolü) kapatıyordu. Gümrük %0–50 arasında hiç fark etmedi.
- **Ders:** gümrük ancak yerli üreticiyi **ithalat** yeniyorsa koruyabilir. Kural sebebe
  bakmazsa gümrüğü boşuna yükseltir ve alıcıları pahalandırır.

**Kural (öneri; her mal için 6 ayda bir gözden geçirilir):**

Sinyaller (hepsi bugünkü raporlarda var ya da onlardan hesaplanır):
- *Kıtlık:* ülkenin karşılanmayan talebi ÷ talep (`world::shortfalls`), son 6 ay
  ortalaması ≥ %5.
- *İthalata yenilen yerli:* malın açık bir yerli üreticisi duruyor ya da seviye kaybediyor
  **ve** son 6 ayda alıcıların aldığının ≥ %20'si yurt dışından **ve** varış fiyatı
  (`trade::abroad::landed`) o üreticinin fiyatından düşük.
- *Fazla:* üreticilerin stoğu yüksek eşikte (`high_stock_bps`), fiyat alt kâr payında,
  ihracat isteği marj yüzünden çıkmıyor.

Karar (sıra önemli; ilk tutan uygulanır):
1. İthalata yenilen yerli var → ithalat gümrüğü bir adım **yukarı** (koruma).
2. Kıtlık var → ithalat gümrüğü bir adım **aşağı** (ithalat desteği; para harcamaz,
   gelirden vazgeçer).
3. Fazla var → ihracat desteği (aşağıda).
4. Hiçbiri yok → başlangıç değerine bir adım yaklaşır (kalıcı sürüklenme olmasın).

**Sınırlar (öneri):**
- adım 500 bps;
- ithalat gümrüğü %0 ile %50 arasında (mal başına daraltılabilir);
- aynı yöne art arda en çok 4 adım; yön değiştirdikten sonra 12 ay bekleme (ileri geri
  sallanmasın).

Kuyular 15. ayda durup 50–55. ayda kapanıyordu. 6 aylık incelemeyle kapanıştan önce
2–3 adım (%10'dan %25'e) atılabilir.

**İhracat desteği (öneri):** ihracat vergisi zaten 0, indirilecek bir şey yok. Destek,
hazineden üreticiye birim başı **prim** olur. Kurallar:
- ihracatın sınır değerinin en çok %5'i;
- yalnız cari bütçeden ödenir;
- **ülkenin herhangi bir bölgesinde o mal kıtsa hiç ödenmez**.

Vic3'teki ihracat teşvikinin karşılığıdır. Hazineden para çıkar, ama ülkenin içindeki
üreticiye gider.

**Veri:**
- `state.tariff_policy = { review_months: 6, step_bps: 500, min_bps: 0, max_bps: 5000,
  scarce_bps: 500, import_share_bps: 2000, wait_months: 12, goods: { <mal>: { min_bps,
  max_bps } } }`;
- `state.export_support = { max_bps: 500 }`.

Başlangıç oranı bugünkü `foreign.tariffs` olarak kalır. Değişen oran dünyada tutulur, veri
değişmez.

**Maliyet:** gümrük indirimi gelir kaybıdır, prim gerçek harcamadır.

**Bozabileceği şey:**
- Koruma alıcı tesisleri pahalandırır. Ham petrol → kimya → gübre → tahıl → gıda zinciri
  gıda fiyatına kadar yürür.
- Kural kıtlık ile koruma arasında salınabilir.
- Gümrük tavana kilitlenebilir.

**Ölçüm:**
- kapanan ve yeniden kurulan tesis sayısı;
- mal başına gümrüğün yolu (kaç adım, kaç yön değişimi);
- gıda ve ısınma en düşük stoğu, sepet;
- hazine geliri;
- ithalat ve ihracat TL/yıl;
- "ithalata yenilen yerli" sinyalinin kaç kez yandığı ve kaç tesisi kurtardığı.

Karşılaştırma: aynı 50 oyun, sabit gümrük (bugünkü) ile otomatik gümrük.

### 3.3 Kamu tesisleri, özelleştirme ve kurtarma

**Vic3:** devlet binaları; kârı hazineye gider. Devletin inşaat kuyruğu; özelleştirme ve
devletleştirme; zarar eden binaya sübvansiyon.

**Sahiplik (öneri):** `Holdings`'e firmalardan ayrı bir **kamu seviyesi** sayacı eklenir.
Böylece `toplam = bağımsız + kamu + Σ firma`.
- Devlet bir firma numarası olmaz. Firma numarası firmanın kasasına, `keep_bps`'ine ve
  seçimine (`entry`) bağlıdır; devlet bunların hiçbirini kullanmaz.
- *Kâr payı bölünmesi* (`split`): kamu seviyeleri payını firmalar gibi tabandan alır ve
  hazineye gönderir.
- *Seviye kaldırma sırası* (karar 4): önce bağımsız; sonra kamu, "en çok seviyesi olan
  sahip" kuralına bir sahip olarak girer.
- *Kapanış:* kasa kâr payı olarak dağıtılırken kamu payı hazineye gider.

**Nereye kurar (öneri; firmaların ve bağımsızların reddettiği yer):**

Devlet ancak özel kesim kurmadığında girer. Bugün (doğrulandı, `found.rs`) kârlı görünen
kuruluşu önce firmalar, 6 ay sonra bağımsızlar kurar. Devletin işi bu yüzden **kârlı
görünmeyen ama gereken** yerdir:
- **(a) Kuruluş:** kapalı bir tesisin malı ülkede 12 ay üst üste kıt (karşılanmayan talep
  ≥ %5). Ayrıca dış alım da derinliğe takılı ya da mal hiçbir pazardan gelmiyor.
  `found::prospect` kârı başa baş ya da en çok küçük zarar (öneri: yapım bedelinin yılda
  %2'si kadar).
- **(b) Kurdurma (büyüme açığı):** açık bir tesis büyümek istiyor (`wanted`), karşılanmayan
  yerel talebi var, 12 aydır hiçbir firma kurdurmuyor (geri ödeme > 96 ay). Devlet bir
  büyüme adımının parasını öder; yeni seviyeler kamunundur. s13'ün 2. parçası bu açığın
  çoğunu kapattı (`stake::build_gain`), ama tamamını değil.

Ek kurallar:
- Aday çoksa en büyük karşılanmayan talep kazanır; eşitlikte FNV kurası (liste sırası değil).
- **Sınır (öneri):** aynı anda en çok 3 kamu tesisi; yeni bir kamu yatırımı en çok 60 ayda
  bir; bedel §2.3'teki sermaye kuralıyla.

**Özelleştirme (öneri):**
- Kamu tesisi 24 ay üst üste kâr ederse kamu seviyeleri firmalara satılık olur.
- Fiyat bugünkü seviye satın alma formülüdür (`değer × k × 1,1 / L`, yukarı yuvarlanır).
- Firmalar onları bağımsız seviye gibi görür (`purchase`); para hazineye girer.
- Devlet yılda en çok bir adım kadar seviye satar.

Bu döngü hazineye para geri getirir ve "devlet kurar, özel kesim büyütür" yolunu açar.

**Kurtarma kararı (öneri; ayrı aşama, sahibinin kararı):**

Bugün kurtarma yok (karar 6 ve 9). Devlet kurtarması seyrek ve dar olmalı. Bir tesis
kurtarılabilir, eğer:
- kasası bir aylık maaşa yetmiyor (durmak üzere);
- malın ülkedeki **tek** açık üreticisi ya da ülke üretiminin ≥ %40'ı;
- sebep geçici: kötü hasat, girdi kısıtı (`InputLimited`, `Idle`) ya da son 12 ayda kâr
  eden tesis;
- malın yurt dışından varışı tesisin fiyatından **ucuz değil**. Ucuzsa piyasa "kapan"
  diyordur (dün gecenin kuyu dersi).

Kurtarılan tesise en çok 3 aylık maaş verilir. Karşılığında devlet o parayla, bugünkü
satın alma fiyatından **kamu seviyesi** alır: bağımsız seviyelerden, bağımsız yoksa en büyük
sahipten. Kurtarma bağış değil hisse alımıdır. Yılda en çok bir kurtarma yapılır ve 3 kamu
tesisi sınırına sayılır.

**Veri:**
- `state.public_plants = { max: 3, gap_months: 60, scarce_months: 12, max_loss_bps: 200,
  sell_after_months: 24 }`;
- `state.rescue = { max_wage_months: 3, min_share_bps: 4000, per_year: 1 }`.

**Bozabileceği şey:**
- Devlet özel kesimi dışlayabilir: firma payı düşer, bağımsız payı düşer.
- Zombi tesis: zarar eden kamu tesisi kapanmaz, çünkü bekleyen kamu parası yok sayılır.
  Önlem: kamu tesisine de aynı kapanış kuralı uygulanır; devlet zararı **kapatmaz**.
- Hazine bir kuruluşta boşalır.

**Ölçüm:**
- kamu seviye payı (ülke ve tür başına);
- kamu tesislerinin kârı ve kapanışı;
- özelleştirme sayısı ve bedeli;
- karşılanmayan talep (önce ve sonra);
- en büyük firma payı ve bağımsız payı (bugünkü ölçütler);
- kurtarılan tesisin 24 ay sonra açık olup olmadığı.

### 3.4 Askeri mallar (sonraki aşama)

**Vic3:** ordu mühimmat ve top tüketir; parası bütçeden.

**Kural (öneri):**
- İki yeni mal: mermi (çelik + patlayıcı) ve top (çelik + alet).
  `goods-chains-plan.md`'nin ertelenen mallar tablosunda zaten yazılı.
- Devlet tek bir bölgede (öneri İç Anadolu) bir **alıcıdır**. Aylık isteği, cari bütçenin
  askeri payının (öneri %20) bugünkü fiyattan aldığı kadardır.
- Bütçe azalırsa istek de azalır. Karşılanmayan askeri istek, kıtlık sayılıp fiyatı
  sıçratmaz.

**Veri:** `state.military = { share_bps: 2000, region: "ic_anadolu", goods: ["ammunition",
"artillery"] }` ve iki yeni tesis türü.

**Bozabileceği şey:**
- Talep hazineye bağlı olunca, gümrük geliri dalgalanırsa askeri tesisler dalgalanır.
- Çelik ve patlayıcı talebi artar, kömür ve demir madenleri onu izler.

**Ölçüm:**
- askeri tesislerin kapasite dönüşü (`check_calm`);
- çelik fiyatı ve kıtlığı;
- harcama ≤ pay.

### 3.5 Anlaşma ve baskı

**Vic3:** çıkar grupları; etkileri servet ve nüfustan gelir; lobiler.

**Ne istenebilir (öneri; dört tür):**

| İstek | Kim ister | Bedeli | Süresi |
|---|---|---|---|
| Bir malda gümrüğü bir adım yukarı ya da aşağı | malın üreticisinde ya da alıcısında seviyesi olan firma | anlaşma ücreti, hazineye | 60 ay, sonra otomatik kural devam eder |
| Kamu sözleşmesi (devlet bir kurdurmanın parasının bir kısmını öder) | büyümek isteyen tesiste seviyesi olan firma | ücret + firma kendi payını öder | tek sefer |
| Özelleştirme (kamu seviyesini sırası gelmeden satın almak) | herhangi bir firma | satın alma fiyatı + ücret | tek sefer |
| İhracat primi (bir malda) | üretici firma | ücret | 60 ay |

**Nasıl karar verir (öneri, çok basit):**
- Her isteğin bir **destekçisi** ve bir **karşıtı** vardır.
  - Gümrük yukarı isteğinde destekçi o malın üreticileri, karşıt alıcıları.
  - Prim ve sözleşmede karşıt "hazine"dir: istek yalnız bütçede yer varsa geçer.
- **Etki** = tarafın o maldaki tesislerinde çalışan kişi sayısı. İşçiler seviye
  sahipliğiyle bölünür. Firma ölçeği istihdamla ölçülür, para ile değil.
- İstek geçer, eğer: destekçinin etkisi ≥ karşıtın etkisi × 1,2 (öneri) **ve** istek §3.2
  sınırlarının içinde **ve** malda kıtlık yok (kıtlıkta gümrük yükseltilmez).
- Ücret (öneri) 12 aylık genel maaş × istenen adım. Para hazineye girer, yani ülkede kalır.

**Otomatik firmalar (şimdi):** firma yalnız bir istek türü kullanır: üreticisi olduğu ve
§3.2'nin "ithalata yenilen yerli" sinyali yanan malda gümrük yukarı. Yılda en çok bir istek.
Kalan istek türleri oyuncu gelince açılır, ama kural ve veri şimdiden aynıdır.

**Veri:** `state.deals = { fee_wage_months: 12, win_bps: 12000, last_months: 60,
per_year: 1 }`.

**Bozabileceği şey:**
- Büyük firma kendi malını kalıcı korur (tekel). Önlem: 60 ay sonra biter, kıtlıkta geçmez.
- Firma kasası ücrete gider, yatırım yavaşlar.

**Ölçüm:**
- geçen ve reddedilen istek sayısı;
- anlaşmalı gümrüklerin otomatik kurala göre farkı;
- en büyük firma payı;
- anlaşmalı malın alıcılarının fiyatı.

### 3.6 Yurt dışında fabrika ve kârı eve getirmek (yalnız taslak)

**Vic3:** yabancı yatırım; kâr sahibinin ülkesine akar.

**Taslak:**
- Firma bir dış pazarda bir tesis kurar. O tesis pazarın derinliğinin bir kısmını
  kendisi karşılar ya da malı bize ithal eder.
- Kârı her ay firmanın kasasına döner. Bu, ülkeye dışarıdan para girişidir. Dönüşten küçük
  bir vergi hazineye gider.
- Yabancı tesis toplumun işgücünü kullanmaz. Maliyeti pazarın fiyatına göre veridir.

**Bugünkü veri modelinin engellememesi gerekenler (öneri):**
1. Yerli tesisler `[_; Region::COUNT]` dizilerindedir (doğrulandı, `firm::Owners`).
   Yabancı tesis bu dizilere **girmemeli**. Pazar numarasına (`Quote.partner`) bağlı ayrı
   bir liste olmalı.
2. `Holdings` genel kalmalı: yabancı tesisin defteri de aynı türdür.
3. Teklif (`Quote`) tek yerde üretilir (`foreign::quotes`). Yabancı tesisin satışı
   pazarın derinliğinden orada düşülür.
4. Firma raporunda gelir satırları genişletilebilir olmalı ("yurt dışı kâr").
5. Kâr dönüşü ayrı bir para akışıdır. Hiçbir zaman `sales` içine karışmamalı, böylece
   `is_cash_balanced` anlamı değişmez.

---

## 4. Aşamalar (yapım sırası)

Her aşama:
- küçüktür;
- tek başına test edilir;
- **verisi yoksa oyun bayt bayt aynıdır** (gıda izi 100/100, ülke izi 20/20; dış
  ticaretteki gibi).

Ölçümler 50 oyun × 500 ay (10 senaryo + 40 geliştirme dünyası), firmalı ve firmasız.

| # | Aşama | Ne değişir | Güvence ve ölçüm |
|---|---|---|---|
| 0 | **Ölçüm ve defter** | Yalnız rapor: hazinenin gelir satırları; dışarı giden kâr payının aylık tutarı; bölge başına okul açığı; mal başına §3.2 sinyalleri (kaç kez yanardı). Davranış yok. | İzler aynı. Çıktı: kâr payı vergisinin %10'da yılda ne getireceği; okul açığı olan bölge sayısı; sinyallerin hangi mallarda yandığı. |
| 1 | **Kâr payı vergisi** | `state.taxes.dividend_bps`. Hazineye ikinci gelir. | Hazine sütunu **dışında** iz bayt bayt aynı (tesis, firma, toplum sayıları değişmez). `check_state` her ay. Hazine ≥ 0. |
| 2 | **Otomatik gümrük** | §3.2 kuralı; harcama yok (ihracat primi hariç). | Gıda en düşük stok ≥ %95 ve fiyat bandı (bugünkü güvenceler). Kapanan tesis ≤ sabit gümrüklü durum. Yön değişimi mal başına 500 ayda ≤ 10 (öneri). Gümrük sınırların içinde. Sabit ve otomatik karşılaştırma tablosu. |
| 3 | **Bütçe kuralı + okul** — **hazinenin ilk harcadığı aşama** | §2.3 tavanı; §3.1 okul yeri. | Cari harcama ≤ B/12; hazine ≥ taban. Toplum güvenceleri (işsizlik, refah, nüfus) kontrolle. Okul açığı azalır. Eğitim seviyesinin yolu. |
| 4 | **İhracat primi** | §3.2'nin 3. kararı. | Kıtlıkta prim 0 (test). İhraç eden bölgede o malın alıcısı kıtlık çekmez (bugünkü test genişletilir). Prim ≤ %5. |
| 5 | **Kamu tesisi + özelleştirme** | `Holdings` kamu sayacı; §3.3 (a) ve (b); satış. | Veri yokken bütün defterler aynı. `split` toplamı tutar, kamu payı hazineye. Aynı anda ≤ 3 kamu tesisi. Bağımsız payı ve en büyük firma payı bugünkü sınırlarda. Karşılanmayan talep düşer. |
| 6 | **Kurtarma** | §3.3 kurtarma, hisse karşılığı. | Yılda ≤ 1. Ucuz ithalatla yenilen tesis kurtarılmaz (test: kuyu düzeni). Kurtarılanın 24 ay sonra açık kalma oranı. |
| 7 | **Anlaşma ve baskı** | §3.5; otomatik firmalar yalnız gümrük yukarı ister. | Kıtlıkta geçmez (test). Anlaşma 60 ayda biter. Ücret hazineye (defter). En büyük firma payı. |
| 8 | **Askeri mallar** | İki mal, iki tür, devlet alıcısı. | Askeri harcama ≤ pay. `check_calm` yeni türlerde. Çelik kıtlığı ≤ bugünkü. |
| 9 | **Yurt dışında fabrika** | §3.6; ayrı plan gerekir. | — |

**Sıra neden böyle:**
- 1. aşama ekonomiyi değiştirmeden parayı getirir.
- 2. aşama para harcamadan devlete ilk kararını verir (dün geceki kuyu dersinin doğrudan
  devamı).
- 3. aşama ilk harcamadır. Okul en güvenli harcamadır: şirket fiyatlarına dokunmaz.
- 5–6. aşamalar sahiplik defterine dokunur, en risklisidir.
- 7. aşama oyuncu gelmeden önce son adımdır.

---

## 5. Sahibine sorular (her birine önerim)

1. **Devlete ikinci bir gelir verelim mi: oyundan dışarı giden kâr paylarından küçük bir
   vergi?** Öneri: evet, %10. Yalnız zaten oyundan çıkan paradan kesilir; ekonomi hiç
   değişmez. Gümrük tek başına oyun boyunca iki firma kasası kadar para getiriyor.
2. **Devlet bir yılda ne kadar harcayabilsin?** Öneri: geçen yılın gelirinin yarısı;
   borç yok; havuzda hep en az bir yıllık gelir kalsın.
3. **Gümrük kendi kendine ne kadar hızlı ve ne kadar oynasın?** Öneri: 6 ayda bir,
   bir seferde en çok 5 puan, %0 ile %50 arasında. Yalnız yerli üreticiyi gerçekten
   ithalat yeniyorsa yükselsin.
4. **Kamu tesisi kaç tane olsun, satılsın mı?** Öneri: aynı anda en çok 3, 5 yılda bir
   yenisi; 2 yıl kâr eden kamu tesisinin seviyeleri firmalara satılsın.
5. **Devlet batan tesisi kurtarsın mı?** Öneri: evet ama dar: yalnız malın ülkedeki tek ya
   da büyük üreticisi geçici krizdeyse ve ithal mal ondan ucuz değilse; yılda en çok bir;
   karşılığında devlet o tesiste pay alsın.
6. **Firmalar devlete para verip gümrük isteyebilsin mi?** Öneri: evet; ücret hazineye
   girsin; istihdamı büyük taraf kazansın; kıtlıkta geçmesin; 5 yıl sonra kendiliğinden
   bitsin. Şimdilik otomatik firmalar yalnız "malımı ithalattan koru" istesin.

---

## 6. Uygulanan: aşama 0–2 (2026-12-05)

Sahibin altı soruya cevabı "hepsi önerdiğin gibi". Commit'ler: aşama 0 `cf37034`,
aşama 1 `f2712fd`, aşama 2 `b803ee5`, ülke senaryosunda gümrüğü kapatan `fb27a4a`.

### 6.1 Ne yazıldı

- **Aşama 0 (ölçüm).** `MonthReport.state` (`StateReport`): hazine başı/sonu, ithalat
  gümrüğü, ihracat vergisi, kâr payı vergisi, harcama (hep 0), dışarı giden kâr payı iki
  akış olarak (bağımsızların payı = tesislerin ödediği − firmaların aldığı; firmaların
  sahibine verdiği), bölge başına okul açığı (toplumun `Learning` ihtiyacından, salt
  okunur), inceleme ayında mal başına gümrük incelemesi (`TariffReview`). Defter
  `books::check_state` her ay. Dünya ithalat gümrüğünü kendi tutar
  (`World::import_tariff`); teklif ve sınır denetimi onu kullanır.
- **Aşama 1 (vergi).** `state.taxes.dividend_bps`. İki akışın her birinden ayrı ayrı aşağı
  yuvarlanarak alınır. Olay `state.tax`. `country.json`'da %10 açık.
- **Aşama 2 (otomatik gümrük).** `state.tariff_policy` (§3.2 değerleri + mal başına
  isteğe bağlı `goods` sınırları). Yalnız ithalat gümrüğü, yalnız bir dış pazarın sattığı
  mallarda. Sıra: ithalata yenilen yerli → +1 adım; yoksa kıtlık → −1 adım; yoksa
  başlangıca doğru 1 adım. Yön değiştiren adım son adımdan 12 ay geçmeden atılmaz; aynı
  yöne en çok 4 adım art arda. Olay `state.tariff`; rapor sayfasında "Otomatik gümrük"
  tablosu. Bu ilk sürüm `country.json`'da kapalıydı (§6.4); erken sinyal ve tutma
  ile düzeltilip açıldı (§6.6).
- Kayıt veritabanı: olay türü metin sütunu, şema değişmedi (`SCHEMA_VERSION` 1).

### 6.2 Sahip adına verilen kararlar

1. **"Yenilen yerli" bölgeseldir.** Planın "alıcıların aldığının ≥%20'si yurt dışından"
   ölçütü, ülke geneli değil **üreticinin kendi bölgesindeki tesislerin alımı** olarak
   okundu. Bölge r'nin üreticisi dönem içinde (a) durdu ya da seviye kaybetti ve yurt dışı
   varışı onun fiyatından ucuzdu, (b) bölgenin aldığının ≥%20'si yurt dışından, (c) yurt
   dışından gelen başka bölgelerden gelenden çok. İlk taslaktaki "yurt içi rakibin
   fiyatı" testi her iki kuyuyu da (Doğu ve ağaçtaki Ege) engelliyordu; gerçek akışlar
   ikisini ayırıyor: Doğu'nun alıcıları 309 birim yurt dışından, 1.368 birim
   Güneydoğu'dan alıyor (rakip yeniyor); ağaçta Ege 1.374 yurt dışından, 0 yurt içinden
   (ithalat yeniyor).
2. **Kıtlık ülke genelidir:** dönemde karşılanmayan talep ÷ talep ≥ %5 (tesis girdisi ve
   haneler birlikte).
3. **Dönüş:** sinyal yokken gümrük veri değerine adım adım döner (Vic3'te politika kendi
   kendine kalmaz; burada "kuralsız durum" verideki değer sayıldı).
4. Vergi iki akıştan ayrı ayrı yuvarlanır; yuvarlanan kuruşlar dışarı gider.

### 6.3 Ölçümler (50 oyun × 500 ay, ülke senaryosu)

| | önce | aşama 1 (vergi) | aşama 2 (vergi + gümrük açık) |
|---|---|---|---|
| hazine 500. ay, TL/oyun (ort / min / maks) | 338.352 / 319.438 / 360.054 | 7.676.188 / 6.816.674 / 9.958.976 | 7.672.389 / 6.816.674 / 9.958.976 |
| gelir TL/yıl: ithalat gümrüğü / ihracat vergisi / kâr payı vergisi | 8.120 / 0 / 0 | 8.120 / 0 / 176.108 | 8.121 / 0 / 176.016 |
| dışarı giden kâr payı TL/yıl (vergiden önce): bağımsızlar / firma sahipleri | 1.304.900 / 456.182 | aynı | 1.305.506 / 454.657 |
| firmasız: hazine 500. ay / vergi TL/yıl | 338.245 / 0 | 10.362.807 / 240.589 | 10.363.395 / 240.603 |
| kapanan / yeniden kurulan | 0 / 0 | 0 / 0 | 0 / 0 |
| gıda stoğu min (bps) / ısınma min | 13.157 / 11.899 | aynı | 13.157 / 11.899 |
| sepet malları satış/talep min; <%95 bölge-ay | 9.210; 4 | aynı | 9.210; 4 |
| en büyük firma payı maks / ort | 27,0 / 20,9 | aynı | 27,0 / 20,7 |
| sonda 5 firma seviye tutuyor | 50/50 | 50/50 | 50/50 |
| bağımsız payı min / medyan (bps) | 859 / 1.276 | aynı | 859 / 1.260 |
| ithalat / ihracat / net dışarı TL/yıl | 83.490 / 57.037 / 26.453 | aynı | 83.495 / 57.038 / 26.457 |

- Vergi ekonomiyi değiştirmedi: 20 ülke oyununun 500 aylık izinde `treasury` dışında fark
  0 satır.
- Ülke senaryosunda gümrük yalnız kereste-hamda oynadı: 50 oyunda 15 kez kıtlıktan
  %10→%5, 15 kez geri (oyun başına en çok 1 yön değişimi). Başka hiçbir malda sinyal
  yanmadı; yenilen yerli 0.
- Mal ve pazar başına akış (aşama 2, oyun başına birim): Asya'dan petrol 645.611, Rusya'dan
  petrol 565.031, Afrika'dan petrol 193.565 ve demir 129.587; Avrupa'ya meyve 223.640,
  Rusya'ya meyve 233.362, Asya'ya tahıl 132.594 ve kumaş 66.719; diğerleri 5.000'in altında.
- Doğu kuyusu (%30 verim, `country:dogu`): 50/50 oyunda kapanıyor, gümrük açıkken de;
  petrol için yenilen yerli sinyali hiç yanmadı (doğru: rakip Güneydoğu).
- **Okul açığı: her bölgede, her ayda 0.** 10 senaryoda yer/öğrenci: 1. ay 1.386/1.249,
  500. ay 1.386/1.091 (baseline); büyüyen senaryoda 2.621/2.177; together Marmara
  3.054/1.930. Okul yeri her yerde öğrenciden fazla.

**Ağaç + beş pazar (otomatik gümrük, 50 oyun × 500 ay):**

| başlangıç ithalat gümrüğü | sabit: kapanan (petrol / demir / kereste-ham) | otomatik: kapanan | petrol gümrüğü (otomatik): en düşük–en yüksek, son medyan, değişim/oyun, en çok yön değişimi |
|---|---|---|---|
| veri (petrol %10) | 50 (40 / 0 / 10) | 50 (40 / 0 / 10) | %10–%45, %10, 10,6, 5 |
| %0 | 341 (250 / 86 / 5) | 341 (250 / 86 / 5) | %0–%20, %0, 8,0, 1 |
| %10 | 255 (250 / 0 / 5) | **256** (250 / 0 / 6) | %10–%30, %10, 8,0, 1 |
| %25 | 30 (20 / 0 / 10) | 30 (20 / 0 / 10) | %25–%50, %25, 9,2, 7 |
| %50 | 10 (0 / 0 / 10) | 10 (0 / 0 / 10) | hiç değişmedi |

Diğer mallar (%0 başlangıç): demir %0–%20 (koruma 117, kıtlık 111, dönüş 6), kimya
%0–%10, çelik %0–%10, alet %0–%20. Gıda ve ısınma en düşük stok her durumda ≥ %100
(%0'da ısınma min 13.044 → 11.782 düştü).

### 6.4 Yanlış olan ve açık kalan

- **Otomatik gümrük hiçbir kuyuyu kurtarmıyor.** Sinyal üretici durduktan ya da seviye
  kaybettikten sonra yanıyor; 6 aylık dönem + adım %5 + art arda en çok 4 adım, kapanmadan
  önce yetecek korumaya ulaşmıyor. Kuyu kapanınca üretici kalmıyor, sinyal sönüyor ve
  gümrük başlangıca dönüyor: yükselip geri inen **salınım** (veri değerinde oyun başına en
  çok 5, %25'te 7 yön değişimi; plan sınırı 10). Her malda sınıra kilitlenme yok.
- **Güvence tutmadı:** %10 başlangıçlı ağaçta otomatik 256, sabit 255 kapanış (bir
  kereste-ham fazlası; kereste-hamın gümrüğü bu dünyada hiç değişmedi, etki dolaylı). Bu
  yüzden `country.json`'da kapalı (`fb27a4a`). Açmak için `state.tariff_policy` eklenir.
- Ülke senaryosunda açıkken 20 iz oyununun 6'sı değişiyordu (away, migration, together;
  firmalı ve firmasız; ilk fark 12. ay, kereste-ham kıtlık indirimi).
- Ölçülmedi: oyun içinde kıtlık indiriminin kıtlığı gerçekten azaltıp azaltmadığı (ülkede
  kereste-ham kıtlığı 15 inceleme, indirim sonrası tekrar kıtlık sayısı ayrı ölçülmedi).

### 6.5 Aşama 3 (bütçe + okul) neyle çalışacak

- Ülke, firmalı: yılda ~184.000 TL gelir (gümrük ~8.100, vergi ~176.000); §2.3 tavanı
  (geçen yılın gelirinin yarısı) yılda ~92.000 TL. 500. ayda hazinede ~7,7 milyon TL
  birikiyor. Firmasız: ~249.000 TL/yıl.
- **Okul açığı her yerde 0:** §3.1 kuralıyla okul yeri satın alacak bir şey yok. Aşama 3
  okulla başlarsa ya senaryolarda okul yeri azaltılmalı ya da harcama ikinci kaldıraca
  (`education_investment_bps`, kalite) gitmeli; bu bir sahip kararıdır.

### 6.6 Otomatik gümrük düzeltmesi: erken sinyal ve tutma (İş A)

Sahibin onayladığı yön (Vic3'te koruma sektör ölmeden konur): sinyal yerli üretici
küçülmeden gelir; koruma, üretici kapansa da bir süre tutulur. Onaylı sayılar değişmedi
(6 ayda bir, adım ≤500 bps, sınır 0–5000 bps; yön değişiminden önce 12 ay, aynı yöne en
çok 4 adım).

**Ne yazıldı** (`src/state/tariff.rs`, `src/state/rules.rs`):
- *Erken sinyal:* bir bölgenin "ithalata yenilen yerlisi", dönemin bir ayında yurt dışı
  varışı ay başında açık üreticinin fiyatından ucuzsa ve bölgenin alıcılarının aldığının
  en az `import_share_bps`'i yurt dışından geliyorsa yanar. Üreticinin durması ya da
  seviye kaybetmesi artık beklenmez. "Yurt dışından gelen, başka bölgelerden gelenden
  çok" koşulu aynı kaldı: yurt içi rakibe yenilen üretici (Doğu–Güneydoğu) korunmaz.
- *Tutma:* yeni anahtar `hold_months`. Yenilme sinyalinin yandığı son inceleme ayı
  tutulur (gümrük o ay yükselemese de: bekleme, sınır, art arda sınırı). Sinyal yokken,
  gümrük başlangıcın üstündeyse ve son sinyalden beri `hold_months` geçmediyse gümrük
  tutulur (yeni sonuç `Holding`, olay yok). Kıtlık kuralı tutmayı aşar (yön değişimi
  beklemesiyle). Başlangıcın altındaki gümrük (kıtlık indirimi) her zamanki gibi geri
  çıkar.
- `country.json`'da açık: `state.tariff_policy` = §3.2 değerleri, `import_share_bps`
  1000, `hold_months` 60. Kuru sayımın (`DRY_RUN`) değerleri de bunlar.

**Sahip adına verilen kararlar:**
1. **"Pay almaya başladı" eşiği %10** (`import_share_bps` 1000). Planın "yenilme"
   eşiği %20'ydi; erken uyarı onun yarısı. Ayrım gücü bu eşikten değil "yurt dışından
   gelen > yurt içinden gelen" koşulundan geliyor; eşik yalnız birkaç birimlik ithalatın
   sinyal yakmasını engeller.
2. **Tutma süresi 60 ay** (`hold_months`). Planda devletin süreli taahhütleri 60 aydır
   (§3.3 kamu yatırımı aralığı, §3.5 anlaşma süresi); ölçülen kuyu düzeninde durmadan
   kapanışa ~35–40 ay, ardından 6 ay bekleme + 6 ay yapımla yeniden kuruluş sığar.
   Sayı testi geçirmek için ayarlanmadı: tek değer seçildi, ölçüldü.
3. Tutma yalnız başlangıcın üstündeki gümrükte; sinyalin ayı, kural kapalıyken
   kaydedilmez.

**Ölçüm: ağaç + beş pazar, 50 oyun × 500 ay** (kapanış: toplam (petrol / demir /
kereste-ham)):

| başlangıç ithalat gümrüğü | sabit | eski otomatik (§6.3) | yeni otomatik |
|---|---|---|---|
| veri (petrol %10) | 50 (40 / 0 / 10) | 50 (40 / 0 / 10) | 49 (40 / 0 / 9) |
| %0 | 341 (250 / 86 / 5) | 341 (250 / 86 / 5) | 265 (250 / 8 / 7) |
| **%10** | **255 (250 / 0 / 5)** | 256 (250 / 0 / 6) | **211 (200 / 0 / 11)** |
| %25 | 30 (20 / 0 / 10) | 30 (20 / 0 / 10) | 30 (20 / 0 / 10) |
| %50 | 10 (0 / 0 / 10) | 10 (0 / 0 / 10) | 10 (0 / 0 / 10) |

Yeni otomatik, %10 başlangıç, mal başına gümrük yolu (en düşük–en yüksek, son medyan,
değişim/oyun, yön değişimi oyun başına en çok / ortalama):

| mal | yol | son medyan | değişim/oyun | yön değişimi en çok / ort |
|---|---|---|---|---|
| petrol | %10–%30 | %10 | 8,0 | 1 / 1,00 |
| kimya | %10–%30 | %10 | 7,9 | 3 / 1,12 |
| gübre | %10–%30 | %10 | 6,5 | 3 / 1,12 |
| plastik | %10–%30 | %10 | 4,3 | 1 / 1,00 |
| çelik | %10–%30 | %10 | 12,2 | 10 / 5,16 |
| alet | %10–%30 | %10 | 11,6 | 10 / 4,86 |

Diğer başlangıçlarda petrol: veri %10–%35 (son medyan %20, 15,1 değişim, yön değişimi
en çok 10 / ort 5,26); %0 %0–%20 (8,0; 1 / 1,00); %25 %25–%45 (8,4; 6 / 1,40); %50
değişmedi. %0'da demir %0–%5 (eski %0–%20), çelik ve alet %0–%25 (yön değişimi en çok
9 ve 10, ort ~7,8). Gıda ve ısınma en düşük stok her durumda ≥ %100 (%10: sabit gıda
13.021 / ısınma 12.761, otomatik 13.163 / 12.626).

**Ölçüm: ülke senaryosu, 50 oyun × 500 ay** (otomatik kapalı → açık):

| | kapalı | açık |
|---|---|---|
| kapanan / yeniden kurulan | 0 / 0 | 0 / 0 |
| gıda stoğu min / ısınma min (bps) | 13.157 / 11.899 | 13.157 / 11.899 |
| sepet malları satış/talep min; <%95 bölge-ay | 9.210; 4 | 9.210; 4 |
| en büyük firma payı maks / ort | 27,0 / 20,9 | 27,0 / 20,7 |
| bağımsız payı min / medyan (bps) | 859 / 1.276 | 859 / 1.260 |
| hazine 500. ay, TL/oyun | 7.676.188 | 7.672.389 |
| gümrüğü oynayan mal | — | yalnız kereste-ham: 15 oyunda kıtlıktan %10→%5 ve geri (yön değişimi en çok 1) |

Ülkede yenilen yerli sinyali (erken hâliyle de) hiç yanmadı: ithal mallarda ya yerli
üretici yok ya da bölgenin alıcıları yurt içinden daha çok alıyor. Sonuç eski otomatik
gümrükle aynı.

**Karar:** güvence tutuyor (ağaçta %10 başlangıçta 211 ≤ 255; ülkede bütün güvence
testleri geçiyor, sepet min değişmedi) → `country.json`'da açıldı. Ülke izi yeniden
kaydedildi: 20 oyunun 6'sı (away, migration, together; firmalı ve firmasız) değişti,
ilk fark 12. ay, kereste-hamın kıtlık indirimi (sabit gümrükle değişmeyen tek mal).

**Açık kalanlar:**
- Toplam kapanış düştü ama **kereste-ham kapanışı arttı** (%10'da 5 → 11, %0'da 5 →
  7); kereste-hamın gümrüğü ağaçta hiç değişmiyor, etki dolaylı (zincirdeki koruma).
  Mal bazında güvence ("her malda ≤ sabit") tutmuyor; yalnız toplam tutuyor.
- Kuyular hâlâ çoğunlukla kapanıyor (%10'da petrol 250 → 200): koruma %30'a çıkıyor,
  art arda 4 adım sınırı ve 6 aylık dönem daha yukarı izin vermiyor.
- Çelik ve alette salınım sürüyor: yön değişimi en çok 10 (planın önerdiği sınırda),
  ortalama ~5. Tutmanın bitişinde bir adım iner, varış yeniden ucuzlar, sinyal yine
  yanar; 60 ay + 12 ay bekleme ≈ 72 aylık dönem.

### 6.7 Aşama 3: bütçe kuralı ve eğitim kalitesi (İş B)

`crates/moneywar-society` değişmedi. Toplumun `EconomyInput.education_investment_bps`'i
companies'in her ay kurduğu girdide bölge başına zaten yazılabilir (`setup::connect`
sonrası); hanelerin geliri toplumda `genel işçi × economy.wages[GENERAL]`'dır ve o
maaşı companies verir. İkisi de toplum koduna dokunmadan kullanıldı.

**Ne yazıldı** (`src/state/budget.rs`, `src/state.rs`, `src/world.rs`, `src/month.rs`,
`src/books/state.rs`):
- *Bütçe* (`state.budget`: `spend_bps`, `reserve_bps`): her yılın başında (13., 25., …
  ay) yıllık bütçe = `min(geçen yılın geliri × spend_bps, hazine − geçen yılın geliri ×
  reserve_bps)`; ayda en çok bütçenin 12'de biri. Hiçbir ay hazine kasanın altına
  harcanmaz; borç yok; ilk yıl harcama yok.
- *Eğitim* (`state.education`: `step_bps`, `max_bps`, `cost_wage_bps`; bütçe ister):
  kalite bölge başına her ay baştan dağıtılır. Her `step_bps` adımı, adımın bedeline
  parası yeten bölgeler arasında eğitimi (toplumun eğitim seviyesi + bu ay verilen
  kalite) en geride olana gider; eşitlikte `(tohum, ay, bölge)` kurası (`choose::mix`,
  ayrı tuz), kimlik ya da liste sırası değil. Kalite toplumun yatırımına eklenir (en çok
  20.000). Bedel: öğrenci × bölgenin genel maaşı × `cost_wage_bps` × kalite.
- *Para hanelere:* bedel o bölgenin hanelerine aynı ay genel maaş olarak gider. Ortalama
  maaşa "devlet payı" eklenir (`RegionReport.wage_bonus` = ödenmemiş devlet parası ÷
  geçen ayın genel işçisi, aşağı yuvarlanmış); maaş hesabı (`pay_balance`) yalnız
  işverenlerin payıyla kapanır. Yuvarlama kuruşları ve işçi sayısı farkı devletin
  hesabında taşınır (`SchoolReport.carried/paid/owed`), sonraki ay ödenir.
- *Hesap:* `check_state` her ay: okulların toplamı = harcama; bölgenin kaydındaki
  `state_pay` = okulun bedeli; ödenen = devlet payı × maaş alan genel işçi;
  `owed = carried + spent − paid`; harcama ≤ tavan; harcama varsa açılış ≥ harcama +
  kasa. Hazine `opening + gelir − harcama`; eksi olursa hata.
- *Rapor ve olay:* `StateReport` tavan (`allowance`), kasa (`reserve`) ve bölge başına
  `schools` (öğrenci, kalite, bedel, ödenen, taşınan); `RegionReport.state_pay` ve
  `wage_bonus` (sıfırsa yazılmaz). Yeni olay `state.spend` (bölge, sebep `education`,
  tutar, öğrenci, tavan, kalite); olay türleri listesi makrodan geldiği için kayıt
  (`moneywar-companies-log`) onu taşır.
- Anahtar yoksa ya da `max_bps` 0'sa oyun satır satır aynıdır (test:
  `a_budget_with_nothing_to_buy_changes_nothing`). `food.json` değişmedi; iz 100/100.

**Sahip adına verilen kararlar:**
1. **Hanelere yol: maaşa devlet payı.** Toplum değişmeden bir bölgenin hanelerine para
   ancak genel maaştan girer. İlk deneme parayı maaş hesabından düşüp sonraki ayların
   ortalama maaşıyla ödüyordu; ölçümde hesap −650.000 TL'ye kadar indi (ortalama maaş
   en yüksek tesis maaşıyla sınırlı, açık kapanamıyor). Devlet payı aynı ay ödüyor; ölçümde
   ödenen / harcanan 1,0000, taşınan en çok 174 TL.
2. **Bedel: öğrenci başına %100 kalite için genel maaşın %5'i** (`cost_wage_bps` 500):
   §3.1'deki "20 öğrenciye bir öğretmen" (öğretmen = bir genel maaş).
3. **Adım %10, en çok %100** (`step_bps` 1000, `max_bps` 10000): toplumun normal
   yatırımı en çok iki katına çıkar.
4. **Kalite her ay baştan dağıtılır**, aylık tavan = yıllık bütçe ÷ 12 (yıl başında
   kurulur). Öğrenci = 7–14 yaş + bu yıl 15'ine girenler (toplumun sayımı).
5. **Bütçe değerleri §2.3'ten:** `spend_bps` 5000 (gelirin yarısı), `reserve_bps`
   10000 (bir yıllık gelir kasada).

**Ölçüm: ülke senaryosu, 50 oyun × 500 ay** (harcama kapalı → açık; bölgeler Marmara /
Ege / Akdeniz / İç Anadolu / Karadeniz / Doğu / Güneydoğu):

| | kapalı | açık |
|---|---|---|
| harcama / tavan, TL/yıl/oyun | 0 / 0 | 84.286 / 86.702 |
| hazine 100. / 250. / 500. ay, ort TL | 1.849.353 / 4.263.582 / 7.672.389 | 1.134.135 / 2.341.394 / 4.069.266 |
| hazine 500. ay en düşük | 6.816.674 | 3.626.911 |
| gelir TL/yıl (gümrük + vergi) | 184.137 | 181.949 |
| kapanan / yeniden kurulan | 0 / 0 | 0 / 0 |
| gıda min / ısınma min (bps) | 13.157 / 11.899 | 13.040 / 12.180 |
| sepet satış/talep min; <%95 bölge-ay | 9.210; 4 | 9.345; 4 |
| en büyük firma payı maks / ort | 27,0 / 20,7 | 25,9 / 20,7 |
| bağımsız payı min / medyan (bps) | 859 / 1.260 | 838 / 1.193 |
| maaş hesabı en düşük (kuruş, bölgelerin en kötüsü) | −10.932 | −16.234 |

Bölge başına:

| | kapalı | açık |
|---|---|---|
| kalite ort (13+ ay, bps) | 0 | 1.878 / 1.907 / 1.906 / 1.881 / 1.918 / 1.980 / 1.924 |
| harcama TL/yıl | 0 | 15.801 / 12.584 / 11.856 / 12.774 / 10.733 / 9.784 / 10.753 |
| eğitim seviyesi 500. ay (bps) | 10.000 her yerde | 11.630 / 11.631 / 11.634 / 11.647 / 11.628 / 11.636 / 11.638 |
| lise+ yetişkin payı 500. ay (bps) | 5.013 / 5.027 / 5.025 / 5.025 / 5.041 / 5.057 / 5.036 | 5.535 / 5.546 / 5.555 / 5.551 / 5.564 / 5.588 / 5.560 |
| nüfus 500. ay ort | 12.767 / 10.560 / 10.137 / 10.951 / 9.322 / 8.412 / 9.543 | 12.792 / 10.553 / 10.136 / 10.951 / 9.315 / 8.407 / 9.536 |
| nüfus 500. ay en düşük (Doğu) | 5.219 | 5.159 |
| işsizlik son 60 ay (bps) | 802 / 960 / 820 / 731 / 926 / 1.082 / 850 | 877 / 1.082 / 930 / 828 / 1.039 / 1.188 / 937 |
| ortalama genel maaş 24+ (kuruş) | 10.089 / 9.703 / 9.556 / 9.635 / 9.360 / 9.130 / 9.082 | 10.164 / 9.789 / 9.635 / 9.702 / 9.440 / 9.205 / 9.149 |

**Karar:** güvenceler tutuyor (hazine hiç eksiye inmedi, harcama ≤ tavan, kapanış 0,
gıda/ısınma ≥ %100, sepet min kötüleşmedi, `tests/country.rs` ve bütün testler geçiyor)
→ `country.json`'da `budget` + `education` açık. Ülke izi yeniden kaydedildi: 20 oyunun
20'si değişti (ilk harcama 13. ay; `baseline` firmalı dökümde ilk toplum farkı 25. ay).

**Açık kalanlar:**
- **İşsizlik her bölgede +75…+120 bps arttı** (`check_society`'nin +300 sınırının içinde,
  ama yön kötü). Sebebi aşağıda ölçüldü: katılım karması.
- Doğu nüfusu en kötü oyunda 5.219 → 5.159; ortalama değişmedi.
- Kalite neredeyse eşit dağılıyor (Doğu biraz önde): bütün bölgelerin eğitim seviyesi
  aynı başladığı için "en geride olan" kuralı fark yaratmıyor; bütçe maksimumun ~%19'unu
  alıyor.
- Bağımsız sahiplerin payı medyanda 1.260 → 1.193 düştü.
- Firmasız ülke ölçülmedi.

#### İşsizlik artışının teşhisi (yalnız ölçüm, kural değişmedi)

Ülke, 50 oyun × 500 ay, aynı tohumlar; sayılar son 60 ayın ortalaması, oyun başına, yedi
bölgenin toplamı (kişi). Ayırt edici iki deney geçici bir yamayla yapıldı (commit'lenmedi,
`target/backup/s16/experiment.patch`): **yalnız kalite** (devlet payı maaşa eklenmez, para
hanelere gitmez) ve **yalnız ödeme** (devlet payı ödenir, eğitim yatırımına kalite
eklenmez).

| | kapalı | açık − kapalı | yalnız kalite − kapalı | yalnız ödeme − kapalı |
|---|---|---|---|---|
| yetişkin | 43.998 | −0,2 | +0,8 | 0,0 |
| işgücü | 27.526 | **+343,9** | +344,1 | 0,0 |
| çalışan (dışarıda çalışan ve çırak dahil) | 25.145 | +27,5 | +27,6 | +0,2 |
| işsiz | 2.381 | **+316,4** | +316,5 | −0,2 |
| temel / lise / yüksek eğitimli yetişkin | 22.034 / 13.190 / 8.775 | −2.249 / +1.334 / +916 | aynı | ~0 |
| işsiz: temel / lise / yüksek | 1.305 / 623 / 454 | +63 / +165 / +88 | aynı | ~0 |
| genel iş (tesislerin işleri + diğer) | 13.261 | −40,6 (tamamı tesislerin işi) | −40,4 | +0,2 |
| teknik / uzmanlık iş (senaryodan sabit) | 8.784 / 4.657 | 0 / 0 | 0 / 0 | 0 / 0 |
| boş teknik iş | 580 | −110,9 (lise+ dolduruyor) | −110,9 | 0 |
| yerel çalışan: genel / teknik | 12.275 / 8.189 | −80 / +126 | −80 / +126 | 0 / 0 |
| genel işte lise+ (aşırı nitelikli) | 1.658 | +1.205 | — | — |
| işten çıkarma (genel, ay) | 0 | 0 | 0 | 0 |
| ortalama genel maaş, bölgelerin ortalaması (kuruş) | 9.561 | +107 | +60 | +49 |
| işsizlik bps, bölgeler | 803 / 960 / 820 / 731 / 926 / 1.082 / 850 | +74 / +122 / +111 / +98 / +113 / +107 / +87 | +74 / +122 / +112 / +98 / +114 / +105 / +87 | −0…−1, Doğu +4 |

**Sebep (emin; sayı tam tutuyor): eğitim karması katılımı büyütüyor, işler büyümüyor.**
- Senaryonun katılım oranları eğitime göre %55 / %65 / %78. Kalite, yeni yetişkinlerin
  eğitimini yükseltiyor; 2.249 yetişkin temelden lise+'ya kayıyor. Eğitim başına katılım
  oranı değişmiyor (temel 0,5498 → 0,5498; lise 0,6497 → 0,6498; yüksek 0,7796 → 0,7796).
- Karma etkisi (Σ yetişkin farkı × kapalı oran) = −1.236,8 + 866,4 + 713,9 = **+343,5**;
  ölçülen işgücü artışı +343,9. Yani işgücü artışının tamamı karmadan geliyor.
- İşler artmıyor. Teknik ve uzmanlık işleri senaryodan sabit; lise+ yalnız boş teknik
  işlerin 111'ini dolduruyor. Kalanı genel işe giriyor ya da iş arıyor. Çalışan yalnız
  +27,5 artıyor, işsiz +316,4 kişi (oyun başına, yedi bölge) artıyor. **Çalışan düşmedi;
  artışın %92'si yeni iş arayan.**
- Adaylara göre: (a) nitelik uyumu ve (c) karma aynı olayın iki yüzü: karma işgücünü
  büyütüyor, teknik işler sabit olduğu için fazlası işsiz kalıyor. (b) maaş: yalnız ödeme
  deneyinde işsizlik değişmiyor (−0,2 kişi); tesislerin maaşı senaryonun maaşından kurulur
  (`setup::conditions`), devlet payı tesis maliyetine girmez. (d) talep: tesislerin genel
  işleri yalnız kalite deneyinde −40 (%0,6) düşüyor, ödeme deneyinde düşmüyor; işsizlik
  artışının ~%13'ü kadar, ikincil. İşten çıkarma hiç yok.

**Doğu nüfusu, firmasız kontrol** (`Simulation::control`, `check_society`'nin düzeni;
500. ay; kontrol harcamadan bağımsız):

| | kapalı | açık | yalnız kalite | yalnız ödeme |
|---|---|---|---|---|
| `together` Doğu: şirketli / kontrol 5.473 | 5.226 (−%4,51) | 5.174 (**−%5,46**) | 5.161 (−%5,70) | 5.236 (−%4,33) |
| 50 oyun ortalaması Doğu (kontrol 8.443) | 8.412 (−%0,37) | 8.407 (−%0,43) | 8.405 (−%0,45) | 8.414 (−%0,34) |
| en kötü oyun, kontrole göre | −%4,78 | −%5,72 | −%5,95 | −%4,60 |

Fark **büyüdü** (−%4,5 → −%5,5); kalite kolundan geliyor, devlet payı biraz iyileştiriyor.

**Hata bulunmadı:** yalnız ödeme deneyinde ekonomi kapalıyla neredeyse aynı (fark devlet
payının maaşa eklenmesi); yamada `check_state` her ay tuttu.

### 6.8 Aşama 4: ihracat primi (kapalı)

**Ne yazıldı** (`src/state/premium.rs`, `src/state/rules.rs`, `src/trade/abroad.rs`,
`src/world.rs`, `src/books/state.rs`, `src/books/abroad.rs`, `src/events.rs`):
- *Kural* `state.export_support = { "max_bps": 500 }`: dış ticaret ve bütçe kuralı ister,
  oran en çok %100. Anahtar yoksa ya da `max_bps` 0'sa oyun satır satır aynıdır (test:
  `an_export_premium_without_a_rate_changes_nothing`).
- *Hangi mal:* bir dış pazarın aldığı; geçen ay ülkenin hiçbir yerinde karşılanmayan
  talebi olmayan (tesis girdisi ve haneler); ithalat gümrüğü başlangıcının altında olmayan
  (kıtlık indirimi sürerken prim yok: aynı malda hem ithalat indirimi hem ihracat primi
  olmaz).
- *Hangi bölge:* bugünkü ihracat kuralıyla aynı artan stoktan (sipariş + %30 yedek + yurt
  içi gönderilerden sonra kalan), ama o pazara primsiz satışı kârsız olan bölge; prim
  fiyattan düşülünce kârlı olmalı. Primsiz kârlı bölgeler önce ve primsiz istekleriyle
  aynen gider; primli istek pazarın kalan derinliğini aşmaz.
- *Para:* birim başına prim = üreticinin fiyatı × `max_bps` (en çok %5). Dış alıcı fiyat
  − prim öder, üretici kendi fiyatını alır (satış kaydı değişmez), primi hazine öder.
  Bütçe: ayın tavanından önce eğitim harcanır, kalan mallara geçen ayın prim isteğiyle
  orantılı (aşağı yuvarlanmış) bölünür; malın primli istekleri bütçeye sığacak kadar
  orantılı kesilir. Kullanılmayan hazinede kalır. İlk yıl tavan 0 → prim yok.
- *Hesap:* `check_state` harcama = eğitim + prim; her malın primi primli gönderilerin
  toplamı, bütçesinin içinde; kaydı olmayan primli gönderi hata. `check_foreign` primli
  ihracatta primin fiyatın `max_bps`'i olduğunu ve satışın yalnız primle kârlı olduğunu
  denetler. `ForeignReport::value` ihracatı dış alıcının ödediğiyle sayar.
- *Rapor ve olay:* `StateReport.premiums` (mal, geçen ayın isteği, bütçe, birim, ödenen;
  boşsa yazılmaz); `ForeignRoute.premium` (0'sa yazılmaz); olay `state.premium` (mal,
  sebep `export`, ödenen, birim, bütçe, istek). Kayıt crate'i türü makrodan taşır.
- *Testler:* `trade::abroad` (kârsız satışı açar, bütçeyle kesilir, kârlıya prim yok,
  derinlik), `state::tests` (kural, bütçe bölüşümü ve uygunluk, defter),
  `tests/state.rs` (oran 0 aynı; 240 ay ülke: prim ≤ %5, kıt ve indirimli mala prim yok,
  harcama ≤ tavan, ihraç eden bölgede kıtlık yok, olay toplamı = ödenen),
  `tests/foreign.rs` (`exports_leave_no_shortage_at_home` primli ağaçla da).

**Sahip adına verilen kararlar:**
1. **Prim fiyattan indirim, üreticiye ek değil:** üretici aynı fiyatı alır, dış alıcı
   ucuza alır (Vic3'teki ihracat teşviki). Satış kayıtları ve fiyat oluşumu değişmez.
2. **Oran sabit %5** (`max_bps` 500, §4'teki sınır); bölgeye ya da mala göre
   ayarlanmaz.
3. **"Yerli talep karşılanmış" = geçen ay ülkede hiç karşılanmayan talep yok** (en sıkı
   okuma; bölge değil ülke).
4. **Eğitim önce, prim kalanla;** paylar geçen ayın isteğine göre. İlk primli ay isteği
   ölçer, para ertesi ay gelir.
5. **Primli ve primsiz bölgeler ayrık:** primsiz kârlı bölge prim almaz; primli istek
   primsizlerden kalan derinliği kullanır.

**Ölçüm: ülke, 50 oyun × 500 ay** (eğitim açık; prim kapalı → açık; bilgi için eğitimsiz
yalnız prim):

| | prim kapalı | prim açık | yalnız prim (eğitim yok) |
|---|---|---|---|
| prim ödenen / prime ayrılan, TL/yıl/oyun | 0 / 0 | 446 / 2.353 | 495 / 85.059 |
| eğitim harcaması / tavan, TL/yıl | 84.286 / 86.702 | 84.253 / 86.663 | 0 / 87.597 |
| primli mal: birim/yıl, prim TL/yıl | — | tahıl 2.207, 335 (50 oyunda); alet 51, 42 (50); kumaş 954, 69 (30) | tahıl 2.333, 356; alet 61, 49; kumaş 1.216, 89 |
| ihracat birim/yıl: tahıl / alet / kumaş | 3.266 / 68 / 1.795 | 5.497 / 130 / 2.739 | 5.588 / 135 / 2.982 |
| ihracat (dış alıcıdan) / ithalat (sınır), TL/yıl | 57.047 / 83.520 | 66.244 / 83.574 | 67.291 / 83.480 |
| net dışarı akış, TL/yıl | 26.473 | **17.330** | 16.189 |
| hazine 500. ay ort / en düşük | 4.069.266 / 3.626.911 | 4.048.528 / 3.602.747 | 7.641.560 / 6.732.636 |
| kapanan / yeniden kurulan | 0 / 0 | 0 / 0 | 0 / 0 |
| gıda min / ısınma min (bps) | 13.040 / 12.180 | 13.012 / 12.155 | 13.250 / 11.985 |
| sepet satış/talep min; <%95 bölge-ay | 9.345; 4 | **9.256**; 3 | 9.165; 4 |
| iç fiyat tahıl / alet / kumaş (24+, kuruş) | 351,9 / 1.715,1 / 183,5 | 351,9 / 1.715,1 / 183,5 | 351,7 / 1.714,7 / 183,5 |
| en büyük firma payı maks / ort | 25,9 / 20,7 | 25,3 / 20,4 | 25,6 / 20,7 |
| işsizlik, bölgelerin ort (son 60 ay, bps) | 983,1 | 982,4 | 880,1 |

- Prim para değil talep sınırlı: eğitimsiz 85.000 TL ayrılırken bile yılda 495 TL
  ödeniyor. %5 indirim yalnız sınırda kârsız kalan birkaç bölgeyi açıyor (tahıl, alet,
  kumaş). Meyve ve pamuk hiç prim almadı (ülkede kıt).
- Prime giden her 1 TL dış akışı ~20 TL iyileştiriyor (net akış −9.143 TL/yıl, prim
  446 TL/yıl): satılan birimin bedelinin %95'i içeri giriyor.
- Eğitim kesilmedi (sıra kuralı); küçük farklar gelirin değişmesinden.
- Sepet açığı yine Karadeniz, 80. ay (ev eşyası/giysi/mobilya, primli mallar değil); en
  kötü ay 9.345 → 9.256, sayısı 4 → 3. Gıda ve ısınma minimumları 25–28 bps düştü.

**Karar: kapalı.** Güvence testleri tutuyor, ama karar kuralı "sepet/gıda/ısınma
minimumu kötüleşmesin" diyor ve üçünün de minimumu biraz düştü (sepet −89 bps). Fark
primli mallarda değil ve büyük olasılıkla gidişatın değişmesinden, ama bu ölçümle
ayırt edilemedi; ayar yapılmadı. Kod yerinde, `country.json`'da anahtar yok; ülke izi
değişmedi.

**Açık kalanlar:**
- Sepet minimumundaki düşüşün prime bağlı olup olmadığı (oyun oyun eşleştirilmiş ölçüm).
- Prim etkisi küçük (yılda ~450 TL); kıt malların (meyve, pamuk) çok olduğu bir ülkede
  daha da küçük. Oranı büyütmek sahibin kararı.

#### Eşli ölçüm ve karar (2026-12-05)

Aynı 50 oyun (10 senaryo + 40 geliştirme dünyası, aynı tohum), ülke, 500 ay; eğitim
açık; prim kapalı → açık (`max_bps` 500). Minimum: oyun içinde 24. aydan sonraki en kötü
bölge-ay (gıda ve ısınma: mevcut ÷ ihtiyaç; sepet: ev eşyası, giysi, mobilya satış ÷
talep). Fark = açık − kapalı, bps.

| | gıda min | ısınma min | sepet min |
|---|---|---|---|
| iyileşen / kötüleşen / aynı oyun | 27 / 22 / 1 | 18 / **28** / 4 | 1 / **4** / 45 |
| fark ort / ortanca | +19,1 / +2,5 | −8,9 / −1,0 | −0,8 / 0 |
| en büyük düşüş | −74 (dev-05-away) | −1.136 (dev-22-growing) | −89 (dev-35-price_crisis) |
| en büyük artış | +138 (dev-06-away) | +1.317 (dev-23-growing) | +152 (price_crisis) |
| oyunun ortalama değerinin farkı, ort | +1,06 | −0,80 | −0,001 |
| 50 oyunun en kötüsü kapalı / açık | 13.040 / 13.012 | 12.180 / 12.155 | 9.345 / 9.256 |

- Sepet <%95 bölge-ay (üç mal toplamı): 12 → 9. Hepsi bir senaryo olayının (Karadeniz,
  80. ay) aynı ayı; price_crisis 3 → 0, dev-32/34/35 3 → 3.
- Sepet 45 oyunda iki kolda da hiç %100'ün altına inmiyor; fark yalnız price_crisis
  ailesinde (80. ay Karadeniz).
- **Yollar her oyunda 25. ayda ayrılıyor:** ilk primli ihracatın ayı (bütün oyunlarda
  ilk prim alet, Ege'den ~17 birim, 25. ay; ilk yılın tavanı 0, 13. ayın bütçesi istek
  ölçer). O ay yalnız tesis, bölge ve dış ticaret kaydı farklı; 26. aydan sonra firmalar,
  yollar, 28–32. aydan sonra toplum. Yani ayrılma primle başlıyor, sonrası gidişat.
- **Primli malların iç açığı:** tahıl, alet, kumaş için karşılanmayan iç talep (haneler +
  tesis girdisi, 24+) 50 oyunun hepsinde iki kolda da **0**.
- En kötü düşüşlerin izi (olay günlüğü ve en kötü ayın tesis kaydı):
  - dev-22-growing, ısınma −1.136: en kötü ay 343, Güneydoğu yakıt; ihtiyaç 6.453, mevcut
    kapalı 9.289 / açık 8.040 (yine %125). Yakıtın tek girdisi kömür, istenenin tamamı
    alınmış (o = b, yurt dışı/öbür bölgeden). Düşüş yakıt üreticisinin ay başı stoğunda;
    primli mal zincirde yok.
  - dev-21-growing, ısınma −847: ay 282, İç Anadolu yakıt; 8.834 → 7.788, kömür tam
    alınmış. Aynı düzen.
  - dev-35-price_crisis, sepet −89: ay 80, Karadeniz ev eşyası; üretici iki kolda 9.000
    üretiyor, girdisi (çelik, plastik) tam alınmış, satış 8.547 → 8.473 (ay başı stok
    farkı, talep olayla sıçradığı ay). Alet ev eşyasının girdisi değil.
  - dev-05-away, gıda −74: ay 269, Güneydoğu gıda; tahıl tam ve yerel alınmış (o = b),
    meyve kıtlık alımıyla iki kolda aynı oranda.
  Düşüşler primli malın iç arzından gelmiyor; ilgisiz zincirlerde (kömür → yakıt, meyve,
  ev eşyası stoğu) gidişatın kaymasından geliyor.

**Karar kuralı (planlayanın, ölçümden önce):**

| koşul | sonuç |
|---|---|
| eşli fark ortalaması üç ölçüde de ≥ −10 bps | tuttu (+19,1 / −8,9 / −0,8) |
| kötüleşen ≤ 1,5 × iyileşen | ölçü başına **tutmadı**: ısınma 28 > 27 (1,5 × 18), sepet 4 > 1,5 (1,5 × 1); gıda tuttu (22 ≤ 40,5). Üç ölçü toplanırsa 54 ≤ 69 tutardı; kural ölçü başına okundu |
| en kötü oyunlarda düşüş primli malın iç eksikliğinden değil | tuttu |
| <%95 sepet bölge-ay artmıyor | tuttu (12 → 9) |

**Sonuç: kapalı kalıyor.** `country.json` değişmedi, ülke izi yeniden kaydedilmedi.
Kötüleşen oyun sayısı farkının (ısınmada 28/18, sepette 4/1) prim yüzünden mi gidişat
yüzünden mi olduğu bu ölçümle de ayrılmıyor: oyun başına farklar iki yöne dağılıyor
(ısınma −1.136…+1.317), düşüşlerin hiçbiri primli mala bağlanmıyor. Ham çıktı:
`target/backup/s17/pair1.txt`, `pair1-detail.txt`.

### 6.9 Aşama 5: kamu tesisleri (açık)

#### Ne yazıldı

- **Sahiplik:** yeni tesis türü yok. `Holdings`'e kamu sayacı eklendi (`public`; sıfırken
  yazılmaz): `toplam = bağımsız + kamu + Σ firma`. Kâr payında kamu payı firmalar gibi
  tabandan alınır (`⌊pay × kamu / L⌋`) ve hazineye gider; kalan bağımsızlara (bağımsız
  yoksa tesiste kalır). Kaldırmada önce bağımsızlar, sonra devlet "en çok seviyesi olan
  sahip" kuralına bir sahip olarak girer. Kamu seviyeleri verimde bağımsız gibidir. Devlet
  zararı kapatmaz; kapanış ve boşta kalma kuralları aynı.
- **Yatırım** (`src/state/public.rs`, `public/pick.rs`): devlet bir tesisin bir büyüme
  adımının (`level_step(L) × seviye boyu`) parasını öder (`PublicGrant`); gelecek ay
  yapım başlar (`Project.public`), biten seviyeler kamunundur; kullanılmayan para hazineye
  döner. Bedel firmalarınkiyle aynı (iş yeri × ayın iş yeri değeri, ustalara).
- **Satış:** `sell_after_profit_months` ay üst üste kâr eden kamu tesisi satılık olur
  (en çok `sell_every_months` ayda bir, tek tesis: en uzun kâr eden, eşitlikte kura).
  Firmalar onu bugünkü satın alma yoluyla görür (`purchase`, `from_state`): bağımsız
  seviye yerine kamu seviyesi, aynı fiyat formülü, para hazineye.
- **Veri:** `state.public_plants { max, every_months, scarce_months,
  sell_after_profit_months, sell_every_months }`; `country.json`: 3, 60, 12, 24, 12.
  Bütçe kuralı ister (kasada kalacak para için).
- **Defter:** `check_state` kamu kâr payını (tesis kayıtlarından), özelleştirme bedelini
  (satın almalardan, yalnız satılık tesisten), dönen parayı ve yatırımı yeniden kurar;
  hazine = başı + gümrük + vergi + kamu kâr payı + özelleştirme + dönen − harcama −
  yatırım; yatırımdan sonra hazine ≥ kasada kalacak para; dışarı giden bağımsız payı kamu
  payı düşülerek. Kamu payı ayrıca `Holdings` kullanılmadan yeniden hesaplanır; seviye
  defteri denetimi (`firm::expected`) devleti kaldırma sırasına koyar; tesis kasası
  denetimi kamu parasını sayar.
- **Kayıt:** `CompanyReport.public_grant / public_returned / opened_public /
  public_payout`, `Purchase.from_state`, `MonthReport.state.public` (gelir, bedel, dönen,
  yatırım, bekleme sayısı, satılık tesis, kamu tesisleri). Olaylar: `state.build`,
  `state.sell`, `state.plant_income`. İz yalnız kamu varken yeni satır yazar; harita ve
  rapor "Devlet" sahibini gösterir.
- **Veri yokken:** gıda izi 100/100, ülke izi (anahtar eklenmeden önce) 20/20 aynı;
  `tests/public.rs`: anahtar yokken ve `max: 0` iken oyun, devletin kamu kaydı dışında
  aynı.

#### Sahip adına verilen kararlar

1. **Aday mal (brief'e göre, §3.3 (b)'nin yerine):** ülkede `scarce_months` ay üst üste
   karşılanmayan yerel talebi (bölgelerin `shortfalls` toplamı) ya da dışarıdan alımı
   olan mal. Önce §3.3 (b) yazıldı (tesis `wanted`, yerel açık, 12 ay): 50 oyunda
   **hiç** yatırım olmadı (`target/backup/s17/pub1.txt`): açığı olan tesis ya kendi
   kasasıyla büyüyor ya firma kurduruyor, `wanted` 12 ay boşta kalmıyor.
2. **Yer:** o malın açık, çalışan, girdisi kısılmamış (girdiye ulaşan), yapımı ve ödenmiş
   yapım parası olmayan tesisi. **Kapalı tesis kurulmaz** (§3.3 (a) yazılmadı): ülkede
   kapalı yuvaların hepsi kaynaksız, kaynaklı tek kapalı yuva (patlayıcı) açıksız
   (`gaps0.txt`); yol ölçülemeyecek bir kod olurdu.
3. **Bekleme kuralı:** aynı adımlık kurdurmayı bir firma eşikten geçiriyorsa
   (`growth::passes`: `stake::build_gain` ve iki geri ödeme sınırı; kasaya ve tesisin
   büyümek isteyip istemediğine bakmadan) devlet orada bekler; sayısı her ay kaydedilir
   (`waits`).
4. **Sıra:** en çok işsizi (kişi) olan bölge, sonra malın ülkedeki açığı (karşılanmayan +
   ithal), sonra kura (tohum, ay, bölge, sıra).
5. **Para:** §2.3'ün sermaye kuralı (belge, brief'in "bütçe içinde" ifadesinden önce
   geldi): yatırım yıllık bütçeden değil havuzdan; ayın gelirinden ve cari harcamadan
   (eğitim, prim) **sonra** kalan hazine ≥ bedel + kasada kalacak para. Böylece sıra
   eğitim → (prim) → kamu tesisi olur; biriktirme gerekmez. Aynı anda tek kamu yapımı;
   ilk 12 ay yatırım yok (§2.3 "ilk yıl").
6. **Firmasız oyun:** kural geçerli; devlet beklemez, satamaz (ülke izinin firmasız kolu).

#### Ölçüm (50 oyun × 500 ay, ülke; kapalı → açık, prim kapalı)

- Yatırım: oyun başına 8,2 (39 oyunda 9; en az 3), ilki 13., sonra ~60 ayda bir. Yerler:
  Ege kereste-ham 249, Marmara kereste-ham 155, Karadeniz meyve 5, Karadeniz kereste-ham
  3. Her biri 2–4 iş yeri. Kereste-hamın ülke açığı ~12.400 birim/ay (çoğu ithal); bekleme
  oyun başına ~5.770 yuva-ay (firma eşiği geçen yerlerin çoğu, tesisler büyümek
  istemediği için boş kalıyor).
- Para: oyun başına harcanan 1,07 M, kamu kâr payı 2,26 M (≈2,1 kat); satış 0. Kâr serisi
  24'e 122 kez ulaştı, tesis ortalama 451 ay satılık; hiçbir firma almadı: tek seviyenin
  fiyatı ~183 bin, kazancı ~460/ay (geri ödeme ~400 ay > 96). Kamu seviyesi kapanmadı;
  oyun sonunda ortalama 9,9 kamu seviyesi (en çok 18), seviyelerin %0,25'i.
- Hazine (ort.): 100. ay 113,41 → 113,20 M; 250. ay 234,14 → 233,90 M; 500. ay 406,93 →
  406,75 M. Eğitim harcaması ortalama +%0,2; 12 oyunda azaldı (yatırım ayında hazine
  daha düşük, tavan bağlıyor).
- İşsizlik (son 60 ay, bps / kişi): bütün bölgelerde fark ≤ 1,8 bps ve ≤ 1 kişi; işgücü
  27.870, çalışan 25.172 iki kolda aynı.
- Kapanan tesis 0 → 0. **Kaldırılan iş yeri oyun başına 99,4 → 113,7 (+%14):** kamu
  seviyesi kaldırma sırasında bağımsızlardan sonra geldiği için talebin taşımadığı yeni
  kamu seviyesinin yerine bağımsız seviye kalkıyor.
- Karşılanmayan (24+, oyun başı) 17.191 → 17.227 (+%0,2; §4'teki "karşılanmayan talep
  düşer" beklentisi **tutmadı**). İç fiyatlar son 60 ayda mal başına ±%0,03 içinde.
- Sahiplik (son ay): en büyük firma payı en çok / ort. 1.935 / 1.822 → 1.934 / 1.822;
  bağımsız payı 1.235 → 1.214; seviye tutan firma 5 → 5. Firmaların kurdurma + kuruluşu
  10.351 → 10.361 (+%0,1).

| | gıda min | ısınma min | sepet min |
|---|---|---|---|
| iyileşen / kötüleşen / aynı oyun | 10 / 13 / 27 | 15 / 11 / 24 | 0 / 0 / 50 |
| fark ort / ortanca | −5,6 / 0 | +14,4 / 0 | 0 / 0 |
| en büyük düşüş / artış | −239 (dev-02-aging) / +121 | −76 / +483 (growing) | 0 / 0 |
| 50 oyunun en kötüsü kapalı / açık | 13.040 / 12.916 | 12.180 / 12.104 | 9.345 / 9.345 |

Yollar her oyunda 14. ayda (ilk yatırımın parasının tesise geçtiği ay) ayrılıyor. <%95
sepet bölge-ay 12 → 12.

**Karar kuralı (planlayanın, ölçümden önce):**

| koşul | sonuç |
|---|---|
| bütün mevcut güvence testleri geçiyor | tuttu (476 test; gıda izi 100/100) |
| eşli fark ortalaması üç ölçüde ≥ −10 bps | tuttu (−5,6 / +14,4 / 0) |
| toplam kapanış artmıyor | tuttu (kapanan tesis 0 → 0; kaldırılan iş yeri ayrıca +%14) |
| firmaların kendi kurdurması en çok %10 düşüyor | tuttu (+%0,1) |

**Sonuç: açık.** `country.json`'a eklendi, ülke izi yeniden kaydedildi (20/20). Etki çok
küçük: devlet ithal edilen ham kerestede tek tesise ~60 ayda bir adım ekliyor; işsizliğe
ölçülebilir etkisi yok, bağımsız seviyelerin bir kısmının yerini alıyor ve satışı hiç
olmuyor. Ham çıktı: `target/backup/s17/pub5.txt` (ilk deneme `pub1.txt`).

### 6.10 Teşhis: işsizlik, karşılanmayan talep, bekleme, özelleştirme, ölçü tanımları (2026-12-05)

Yalnız ölçüm; kural, senaryo, iz değişmedi. Ülke, 50 oyun × 500 ay (10 senaryo + 40
geliştirme dünyası), eğitim açık, prim kapalı; kamu tesisi kapalı (`country:nopub`) ve
açık (`country`, bugünkü hâli) eşli. Ölçüm için geçici kayıt yaması
`target/backup/s18/diag.patch` (crate'e `diag` modülü; büyüme/satın alma teklifleri ve
kamu taramasının yuvaları satır olarak), düzenek `target/backup/s18/exp/src/diag.rs`
(yalnız yama uygulanmışken derlenir), ham çıktı `target/backup/s18/diag1.txt` (eşli),
`diag2.txt` (girdi açığının dökümü). Sayılar oyun başına; para kuruş (÷100 = TL).

#### Soru 1: işsiz varken neden iş açılmıyor

**Cevap: işsizlerin ~%60'ı boş işlerin dolma hızından (toplumun iş piyasası kuralı), ~%40'ı
işgücünün iş sayısını aşmasından; tesislerin işi talebe bağlı, talep büyümüyor; "17.191
karşılanmayan talep" gerçek bir açık değil, ithal girdi siparişlerinin yuvarlama
artığı.**

Son 60 ay ortalaması, yedi bölge toplamı (kişi):

| | genel | teknik | uzmanlık | zanaat | toplam |
|---|---|---|---|---|---|
| iş (`posts`) | 13.220 | 8.784 | 4.657 | 145 | 26.806 |
| boş iş (`vacancies`) | 969 | 469 | 186 | 18 | **1.642** |
| uygun arayan (`qualified_seekers`) | 2.564 | 1.298 | 555 | 9 | |

| | temel | lise | yüksek | usta | toplam |
|---|---|---|---|---|---|
| işsiz | 1.359 | 788 | 542 | 9 | **2.698** |

- **Her bölgede, her eğitim türünde aynı anda boş iş ve işsiz var.** İşe alım sınırı
  (`LaborReport.limits`) bölge-ayların genel işte %85'inde, teknikte %90'ında, uzmanlıkta
  ~%100'ünde "işe alım yavaş" (`FillSpeed`), kalanında "işsizlerin iş bulması zaman
  alıyor" (`SearchSpeed`); "uygun eğitimli işsiz yok" hiç yok (zanaatte "boş iş kalmadı"). Nitelik uyuşmazlığı değil.
- **Ayrıştırma (emin, sayı tutuyor):** işsiz = (işgücü − iş) + boş iş = (27.870 − 26.806)
  + 1.642 = 1.064 + 1.642 = 2.706 ≈ 2.698. Boş iş payı senaryonun iş piyasası
  kurallarından: `separation_bps` 120 (ayda ~300 kişi işten ayrılıyor), `fill_bps` 2500
  (boş işin en çok %25'i bir ayda dolar) → kararlı hâlde ~300 / 0,25 ≈ 1.200 + yeni
  işler. Bu kural `crates/moneywar-society` senaryolarında (on senaryoda da aynı).
- **Zaman içinde (ay 24 → 500):** işgücü 26.471 → 27.970 (+1.499), genel iş 12.720 →
  13.256 (+536; tesis işi 6.427 → 6.473, +46; kalan diğer genel işler), işsiz 2.192 →
  2.771 (+579). Teknik/uzmanlık işleri senaryonun `economy.posts`'undan gelir, yalnız
  olaylar (`posts_bps`) değiştirir; companies yalnız `posts[GENERAL]`'ı yazar
  (`setup::connect`: diğer genel işler + tesislerin genel işleri). Ülkedeki 20 türün
  hepsi `"job": "general"`; seviye büyüyünce teknik iş artmaz.
- **Tesis işini sınırlayan talep, iş yeri değil.** İş = (hedef üretim ÷ işçi başı verim +
  çekirdek kadro) ÷ beklenen doluluk (`plan::plan`); hedef üretim beklenen talep + stok
  düzeltmesi. Son 60 ay: iş 6.468, gereken 6.423, kadro 6.169, **iş yeri 8.146** (%79
  dolu). "Boş iş yeri yok" (`NoPlaces`) kararı tesis-ayların %0,4'ü; tesis-ayların %96'sı
  `Steady`. İşten çıkarma (genel) 0. Tesis büyümek ister ancak gereken iş 6 ay üst üste
  kapasitenin ≥%90'ıysa (`finance::wanted_places`); 2,57 M açık tesis-aydan 12.152'si.

**Karşılanmayan talep:** oyun başına hane 206 birim, girdi 17.022 birim (24+). Girdi
siparişi 197,76 M birim, alım 197,74 M: açık siparişin **%0,009**'u. Üretimi gerçekten
durduran eksik girdi (`missing`) oyun başına **4 birim**. Açığın %94'ü "yerel ham madde
yetmiyor" sebepli, kaynağı olmayan bölgedeki tesis başına ayda 1–2 birim: petrol 5.380,
demir 3.334, pamuk 2.973, meyve 2.772, tomruk 1.545 (oyun başı, 476 ayda). Ayda ort. 34
birim (medyan), en kötü %5 ay toplamın %10'u; kriz değil, sürekli küçük artık. Beş büyük
"açık"ın beşi de (Marmara/İç Anadolu/Ege/Akdeniz/Doğu petrol) kaynağı olmayan bölgede
kapalı tesis yuvası: büyüyecek üretici yok, alım başka bölgeden/yurt dışından tam
yapılıyor, birkaç birim kalıyor. Gerçek açığı olan üretici yok: sahip olduğu talebin
karşılanmayanı en çok olan açık tesislerde bile oran %0,1 (Doğu kimya), %0,03 (Doğu
çelik); ikisinde de firma teklifleri eşiği geçiyor ve kurduruyor (Doğu çelik 6,1, kimya
2,1 kurdurma/oyun). Tahmin: hane açığının (206) çoğu senaryo olayları (Karadeniz 80. ay).
Bu yüzden §6.9'daki "karşılanmayan talep düşer" beklentisinin düşecek bir şeyi yoktu.

**Bekleme sayımı:** oyun başına 5.769 yuva-ay, 21 farklı yuva. Yalnız **18'inde (%0,3)** tesis
o ay büyümek istiyordu; o 18'in hepsinde kasası yeten bir firma teklifi vardı (firma o ay
başka iş seçti). Bekledikten sonraki 12 ayda o yuvada firma kurdurması 249 (yuva-ayların
%4,3'ü), 24 ayda 423; bekleme görülen 21 yuvadan 6'sında sonra hiç kurdurma oldu. En çok
bekleme: Güneydoğu pamuk 489, Doğu demir 488, Karadeniz kömür 483, Güneydoğu petrol 483,
Ege pamuk 480 (tümünde "istiyorken" ~0). Sebep: aday mal "ülkede 12 ay ithalat ya da açık"
(`pick::gaps`); ithal edilen her malın bütün tesisleri aday; `growth::passes` tesisi
"büyümek istiyor" sayarak sınar. Gerçekte bu tesislerin talebi karşılanıyor, büyümek
istemiyorlar; firma da devlet de kursa iş yeri boş kalırdı. **Bekleme devleti işe yarar bir
yerden alıkoymuyor; sayı "firma eşiği geçerdi"yi sayıyor, "firma kuracak"ı değil.**
(Kod notu: `state/public.rs` modül yorumu "tesis büyümek istiyor (`wanted`), yerel talebi
karşılanmıyor" diyor; kod `wanted` ve tesisin kendi açığını aramıyor (§6.9 karar 2 ile
uyumlu). Yorum eski; kural hatası değil.)

**Kamu tesisi neden yalnız tomruk ve işsizliğe neden etkisiz:**
- İthal edilen mallardan firma eşiğini geçmeyen tek tesisler verimi düşük (4000)
  Ege ve Marmara tomruk ormanları; aday sırası en çok işsizli bölge (Ege 451, Marmara 432
  kişi). Yani devlet, kuruluşu gereği, firmaların kârsız bulduğu yere kuruyor.
- 412 yatırım (oyun başına 8,2), ort. 2,18 iş yeri. Tesisin işi: açılıştan önceki ay 35,1,
  açılış ayı 35,1, 12 ay sonra 34,7; kadro +12 ayda 33,3. **Açılan iş 0:** iş talebe bağlı,
  tesiste zaten boş iş yeri vardı.
- Kaldırılan iş yeri 99,4 → 113,7; farkın tamamı tomrukta (33,1 → 47,7). Yatırım başına
  60 ayda o tesiste 3,7 yer kalkıyor (yeni kamu yeri boş kalıyor, kaldırmada önce
  bağımsız seviye gidiyor).
- **Net (eşli, son 60 ay):** tesis işi 6.468,5 → 6.468,0; kadro 6.168,3 → 6.168,8;
  işsiz 2.697,6 → 2.697,9. Sıfır.

**Ölçümün gösterdiği kaldıraç (uygulanmadı):** işsizliğin büyük kısmı tek bir toplum
kuralına bağlı: `labor_rules.fill_bps` (2500). Boş iş ~1.640; bunun dolma hızı yükselirse
işsiz aynı oranda düşer. Kalan ~1.060 kişilik yapısal kısım için iş sayısını talep belirliyor;
iş yeri/seviye eklemek (devlet ya da firma) iş açmıyor.

#### Soru 2: özelleştirme neden hiç olmuyor

**Cevap: kamu satışına özgü bir hesap hatası yok; o tomruk ormanlarının seviyesi hiçbir
sahibe 96 ayda dönmüyor; aynı tesislerdeki bağımsız seviyeler de hiç satılmıyor.**

| (24+ teklifler, kuruş) | kamu seviyesi (satılık tesis) | Ege/Marmara tomruk bağımsız seviye | Akdeniz tomruk (kabul edilen) |
|---|---|---|---|
| teklif sayısı (oyun başı) | 2.193 | 2.355 | 21,6 alım |
| eşiği geçen | **0** | **0** | hepsi |
| fiyat (k ≈ 1,2 seviye) | 246.542 | 195.062 | 263.988 |
| aylık kazanç | 1.278 | 950 | 3.968 |
| geri ödeme fiyat/kazanç, medyan (en az) | **192 (109)** | **202 (111)** | 67,4 (ort.) |
| tesis değeri / ort. kâr (ay) | 5,83 M / 30.064 | 4,65 M / 21.913 | 6,25 M / — |

- Fiyat iki yolda da aynı formül (`purchase::price`): ⌈değer × k × 11.000 / (L × 10.000)⌉;
  değer = kasa + stok + girdi stoku + (yapımdakiler dahil) iş yeri × iş yeri değeri
  (`purchase::worth`). İnşaat maliyeti değil, defter değeri. Satılık tesiste (çoğunlukla
  Marmara) değer 5,83 M: iş yeri 62,7 × 60.397 = 3,79 M (%65), kasa+stok 2,04 M (%35);
  seviye başına ~190 bin, %10 primle ~209 bin. Yapım bedeli seviye başına ~114–118 bin
  (2 yer × ~57–59 bin). Satış fiyatı yapım bedelinin ~1,8 katı (kasa ve stok fiyata giriyor).
- Kazanç `stake::gain`: firmanın kâr payının değişimi, tesisin son 12 ay ort. kârı × k / L
  (+ verim tasarrufu). Geri ödeme ≈ 1,1 × değer ÷ aylık kâr ≈ 1,1 × 194 ≈ 213 ay ≫ 96.
  Satın alma eşiği ile kurdurma eşiği aynı ekonomik test; devlet tam da kurdurma eşiğinin
  geçmediği yere kurduğu için satış eşiği de geçmiyor (seçim kuralının doğal sonucu).
- Satılık listesi: 50 oyunda 22.558 yuva-ay; 22.201'i Marmara tomruk (13. ayın yatırımı),
  357'si Ege. Satış olmadığı için `last_sale` hiç kurulmuyor, "en uzun kâr eden" hep aynı
  tesis; öbür kamu tesisleri neredeyse hiç listelenmiyor (kuralın yazıldığı gibi; Ege de
  eşiği geçmediği için sonucu değiştirmiyor).
- **Para birimleri:** kamu kâr payı oyun başına 2.260.824 **kuruş** = 22.608 TL; kamu
  seviye-ay başına 895 kuruş (tesisin kârı seviye-ay başına 963; kâr payı ≈ kâr, payout
  26,56 M ≥ kâr 26,22 M). Yatırım 1,07 M kuruş = 10.687 TL. Kamu payı / yatırım ≈ 2,1
  (500 ayın toplamı); seviye başına ~114 bin yapım ÷ 895 kuruş/ay ≈ 127 ay, firmanın 96
  aylık ölçüsüyle kârsız. Önceki "kazanç ayda ~460, geri ödeme
  ~400 ay" bu ölçümde **çıkmadı** (kazanç ort. 1.278, medyan geri ödeme 192); çelişki yok:
  devletin seviye başı 895 kuruşu ile firmanın 1,2 seviyelik ~1.278 kuruşu aynı kârın
  payları.

#### Soru 3: raporlar arası sayılar

| çift | iki tanım (kod) | hüküm |
|---|---|---|
| en büyük firma payı 25,9 / 20,7 ↔ 1.935 / 1.822 | eski (`s17/exp/src/main.rs` `measure`): son 60 ayda tesis satışının firmanın seviye payıyla ağırlıklandırılmış toplamı ÷ bütün satış, %; yeni (`pubs.rs`): 500. ay firmanın seviye sayısı ÷ bütün seviyeler, bps | farklı ölçüler. Aynı koşuda ikisi: kamu kapalı 2.588/2.070 ciro ve 1.935/1.822 seviye; açık 2.588/2.069 ve 1.934/1.822. İkisi de doğru, karşılaştırılamaz |
| sepet <%95 bölge-ay 4 (3) ↔ 12 (9) | eski: her mal ayrı satırda (ev eşyası 4, giysi 4, mobilya 4); eşli: üç mal toplamı | aynı olay (Karadeniz 80. ay, 4 oyun); 12 = 3 × 4, 9 = 3 × 3 |
| hazine 4,07 M TL ↔ 406,93 M | eski TL (÷100); yeni ham kuruş (`state.closing`) | aynı: 406.926.643 kuruş = 4.069.266 TL |
| bağımsız payı 1.193 ↔ 1.235 / 1.214 | eski: 500. ay seviye payının **medyanı**; yeni: aynı payın **ortalaması** (kamu kapalı / açık) | aynı koşuda medyan 1.193, ort. 1.235 (kapalı); açık: medyan 1.201, ort. 1.214 |
| (ek) "10.350 inşaat" | `pubs.rs` 50 oyunun **toplamı** | oyun başına 207 kurdurma+kuruluş |
| (ek) kamu kâr payı 2,26 M, yatırım 1,07 M | ham kuruş | 22.608 TL, 10.687 TL |

**Standart ölçüm (bundan sonra her ölçüm bu tabloyu doldurur):** 50 oyun (`trace::games`),
500 ay; para **TL** (kuruş ÷ 100, iki ondalık en çok), oran **bps**; akış pencereleri
**25–500. ay** ("24+"), stok/oran pencereleri **son 60 ay** (441–500) ortalaması, durum
ölçüleri **500. ay**; 50 oyun için ortalama, ayrıca belirtilirse medyan, en kötü oyun.

| ölçü | tanım |
|---|---|
| hazine | 500. ay `World::treasury`, TL, ort. / en düşük |
| en büyük firma **seviye** payı | 500. ay max_firma(seviye) ÷ toplam seviye, bps; en çok / ort. |
| en büyük firma **ciro** payı | son 60 ay Σ satış × firma seviyesi / L ÷ Σ satış, bps; en çok / ort. |
| bağımsız seviye payı | 500. ay bağımsız ÷ toplam, bps; ort. ve medyan ikisi birden |
| sepet <%95 | 24+, üç mal **toplamı**, bölge-ay, 50 oyun toplamı (ve oyun sayısı) |
| gıda / ısınma / sepet min | 24+, en kötü bölge-ay, bps |
| işsizlik | son 60 ay, kişi ve bps; **boş iş** (vacancies) ve **işgücü − iş** ayrı satır |
| tesis işi / kadro / iş yeri | son 60 ay, kişi |
| karşılanmayan | hane (talep − satış) ve **üretimi durduran girdi eksiği** (`missing`) ayrı; sipariş − alım artığı ayrıca ve "artık" etiketiyle |
| kurdurma + kuruluş, kaldırılan iş yeri | oyun **başına**, bütün oyun |
| kapanan tesis | oyun başına |

**Hata bulunmadı.** Satış kuralı yazıldığı gibi çalışıyor; tek uyuşmazlık
`state/public.rs` modül yorumu (yukarıda).

### 6.11 Kamu tesisi kapalı, ihracat primi açık; devlet alımı (2026-12-05)

Ülke, 50 oyun × 500 ay (`trace::games`), eşli; standart ölçüm §6.10 tanımlarıyla. Düzenek
`target/backup/s21/exp/src/main.rs` (s20'nin düzeneği; ayar `;` ile ayrılmış noktalı
yollar), çözümleme `analyze.py`, `pair2.py`, ham çıktı `out/*.jsonl` (hepsi
`target/backup/s21/`).

#### İş A: iki anahtar

Planlayanın kararı (§6.9 ölçümü: net iş 0, özelleştirme 0, kaldırılan iş yeri +%14):
`country.json`'dan `state.public_plants` çıktı (kod ve testler kalır); `state.export_support
{ max_bps: 500 }` (§6.8'deki değer) eklendi. Ülke izi yeniden kaydedildi.

| ölçü | önce (a0) | sonra (a1) |
|---|---|---|
| hazine 500. ay TL ort / en düşük | 4.067.527 / 3.627.955 | 4.048.528 / 3.602.747 |
| en büyük firma seviye payı bps en çok / ort | 1.935 / 1.822 | 1.954 / 1.824 |
| en büyük firma ciro payı bps en çok / ort | 2.590 / 2.074 | 2.533 / 2.045 |
| bağımsız seviye payı bps ort / medyan | 1.214 / 1.197 | 1.245 / 1.227 |
| sepet <%95 bölge-ay (oyun) | 12 (4) | 9 (3) |
| gıda / ısınma / sepet min bps | 12.916 / 12.104 / 9.345 | 13.012 / 12.155 / 9.256 |
| işsiz son 60 ay kişi / bps | 2.698 / 959 | 2.695 / 958 |
| boş iş / işgücü − iş | 1.642 / 1.064 | 1.647 / 1.057 |
| tesis işi / kadro / iş yeri | 6.468 / 6.169 / 8.146 | 6.475 / 6.173 / 8.148 |
| karşılanmayan hane / missing / artık | 206 / 4 / 17.022 | 219 / 3 / 17.071 |
| kurdurma + kuruluş oyun başı | 207,2 | 208,6 |
| kaldırılan iş yeri / kapanan tesis oyun başı | 113,7 / 0 | 100,5 / 0 |
| satış TL/yıl 1–60 / 261–500 | 31.488.130 / 31.556.075 | 31.502.969 / 31.572.053 |
| gelir TL/yıl (gümrük / vergi / kamu) | 8.121 / 173.674 / 543 | 8.130 / 173.735 / 0 |
| eğitim harcaması TL/yıl | 84.461 | 84.253 |
| net dış akış TL/yıl | −26.475 | −17.330 |
| firma nakdi 500. ay TL (5 firma) | 26.646.907 | 26.682.056 |

Eşli (a1 − a0, ort / artan-azalan-aynı): gıda min +24,7 (33/16/1), ısınma min −23,3 (17/28/5;
en kötü oyun −1.158, en iyi +1.317), sepet min −0,8 (1/4/45), sepet <%95 −0,1 (0/1/49),
işsiz −2,6 kişi (19/31), satış 261–500 +15.979 TL/yıl (41/9), kaldırılan iş yeri −13,2 (2/48),
hazine −19.000 TL (11/39). Güvence testlerinin hepsi geçti. Ham: `pairA.txt`, `tableA.txt`.

Kırılan tek test güvence değil, rapor testiydi:
`html::government::tests::the_country_game_shows_the_budget_and_every_region` (3 ay oynayıp
devlet bölümünü bekliyor). Bölüm, harcama kaydından anlaşılıyordu; ilk yıl tavan sıfır, kamu
kaydı da artık yok, bölüm ilk 12 ayda yazılmıyordu. Test değişmedi; düzeltme koddadır:
`StateReport.has_budget` (bütçe kuralı varsa `true`, yoksa yazılmaz) ve bölüm onunla da
açılır.

#### İş B: devlet alımı (kod; ülkede kapalı)

Sahibin isteği: "Devlet belirli malları alsın sadece ya da ihale gibi... denenir". Vic3'te
devlet binaları (ordu, idare) pazardan mal tüketir, bedel bütçeden; burada da devletin aldığı
mal oyundan çıkar (tüketilir), parası üreticiye, taşıması taşımacıya gider. İki biçim, ikisi
de kodda, bir senaryo en çok birini seçer (ikisi birden doğrulama hatası). Kod
`src/state/buying.rs`; kural `state.purchases` ya da `state.tenders`; anahtar yoksa oyun
satır satır aynı (izler 100/100 ve 20/20, `tests/buying.rs`).

- **Biçim 1, pazardan alım (`purchases`):** her ay, mal başına teslim yerine en ucuz varış
  fiyatlı (fiyat + taşıma) açık yerli tesis; eşitlikte `(tohum, ay, bölge, mal)` kurası (sıra
  ya da numara değil). İstek = malın bütçesi / varış fiyatı. `domestic_only` (varsayılan
  `true`) kapalıysa yerli satıcı yoksa ya da dış varış daha ucuzsa yurt dışından alınır;
  devlet kendine gümrük ödemez, parası dış pazara gider.
- **Biçim 2, ihale (`tenders`):** bütçe yılının ilk ayında (13, 25, ...) mal başına. Açık yerli
  tesisler o ayki varış fiyatıyla, beklenen aylık talebinin `bid_bps`'i kadar aylık dilime
  teklif vermiş sayılır; en ucuzdan (eşitlikte kura) malın aylık parasının yettiği kadar
  paylaştırılır. Kazanan 12 ay dilimi sözleşme fiyatından teslim eder; teslim edemediği yanar,
  ödenmez, ceza yok. Bir ayın sözleşmeleri o ayın parasına sığmazsa hepsi aynı oranda kesilir
  (`unfunded`).
- **Para:** eğitimden sonra kalan aylık tavan (`Schools::rest`), mallara veri payıyla.
  Sıra eğitim → alım → ihracat primi; prim alıma ayrılandan kalanı kullanır; hepsi aynı
  tavanın içinde, kasaya (yedek) dokunmaz, borç yok. Kullanılmayan hazinede kalır.
- **Kıtlık kuralı (sahip adına karar):** devlet halkın önüne geçmez, yalnız artanı alır.
  Tesis önce hanelere ve tesis alıcılarına satar; devlet kalan stoktan, diğer alıcıların
  talebinin yedek payı (`trade.spare_stock_bps`, ülkede %50) rafta kalacak kadar alır.
  Gerekçe: tayın ya da üniforma alımı sepeti hiçbir ay düşürmemeli; "önce halk" kuralı bunu
  yapı gereği sağlar, ölçmeye bırakmaz.
- **Talep:** devletin isteği üreticinin talebine ve ihtiyacına eklenir (`Sold.needed`,
  `demand`); üretici kadro ve üretimini buna göre planlar (dış isteğin yolu).
- **Teslim yeri (sahip adına karar):** `"unemployed"`: en çok işsizi olan bölge, yıl başında
  seçilir (eşitlikte kura), yıl boyunca kalır; ya da `{ "region": ... }` sabit bölge. Gerekçe:
  devletin talebi en çok işsizin olduğu yere yakın üreticiye kayar (taşıma ucuz).
- **Mal listesi (sahip adına karar):** gıda (tayın) %30, giysi (üniforma) %20, çelik %20,
  alet %15, patlayıcı %15. Gerekçe: Vic3'ün ordu/idare tüketimi (erzak, giysi, silah-mühimmat,
  araç); oyunda silah yok, çelik ve patlayıcı onun girdileri; alet idare ve bayındırlık. Gıda ve
  giysi hane malı olduğu için kıtlık kuralı burada iş görür.
- **Kayıtlar:** `StateReport.buying` (biçim, teslim yeri, ayın parası, mal bütçeleri, satırlar,
  ihale ayında sözleşmeler); `RegionReport.state_sales` (satan bölgenin satırı). Defterler:
  satış = diğer alıcılara fiyat × birim + devlete satır fiyatı × birim; mal ve pazar
  denklemlerinde devletin isteği talebe, aldığı satışa eklenir; `check_state` alım satırını
  sınar (bedel = teslim × (fiyat + taşıma), mal bütçesi ve ayın parası içinde, teslim ≤
  istek). Olaylar `state.buy`, `state.tender`; `kayit.js` "devlet alımı", "devlet ihalesi";
  rapor sayfasında devlet bölümüne alım tablosu.

#### İş C: ölçüm (ülke, 50 × 500, eşli)

Kontrol K0 = İş A sonrası ülke (`c0`; `a1` ile oyun oyun aynı). Mal listesi ve teslim yeri
(en çok işsizli bölge) her koşuda aynı; ihalede `bid_bps` 5.000 (sahip adına: tesis beklenen
talebinin en çok yarısını devlete ayırır). Bütçe büyütme koşuları yalnız deney: yama
`target/backup/s21/exp_patch.py` (commit edilmedi), koşucu `runC.sh`, çözümleme `anC.py`,
tablo `tableC.txt`. Her büyütme koşusunun kendi alımsız kontrolü var (`k_*`): vergi ya da
eğitim değişikliğinin etkisi alımın etkisinden ayrılsın diye.

| koşu | gelir TL/yıl | eğitim TL/yıl | alım parası / harcanan TL/yıl | işsizlik bps son 60 | 261–500 |
|---|---|---|---|---|---|
| c0 (K0) | 181.864 | 84.254 | 0 / 0 | 957,9 | 923,3 |
| p1 | 181.811 | 84.144 | 2.414 / 1.102 | 958,3 | 923,6 |
| t1 | 181.982 | 84.209 | 2.418 / 696 | 957,1 | 922,5 |
| k_edu (eğitim yok) | 183.892 | 0 | 0 / 0 | 858,2 | 842,2 |
| p_edu / t_edu | 184.569 / 184.170 | 0 | 87.912 / 68.103 ; 87.654 / 69.338 | 851,3 / 851,0 | 836,0 / 835,7 |
| k_draw (tavan + yedeği aşanın %10'u) | 181.299 | 157.216 | 0 / 0 | 1.050,9 | 994,7 |
| p_draw / t_draw | 181.228 / 181.250 | 156.523 / 156.590 | 2.422 / 1.139 ; 2.423 / 717 | 1.049,4 / 1.048,8 | 993,9 / 993,2 |
| k_tax5 (kâr payı vergisi %50) | 868.385 (4,8×) | 384.249 | 0 / 0 | 1.235,2 | 1.130,8 |
| p_tax5 / t_tax5 | 869.533 / 868.001 | ~384.000 | 29.957 / 19.297 ; 29.633 / 13.979 | 1.230,1 / 1.228,7 | 1.129,0 / 1.127,0 |
| k_taxmax (kâr payı %100 + kurumlar %20) | 1.841.548 (10,1×) | 447.011 | 0 / 0 | 1.299,5 | 1.161,6 |
| p_taxmax / t_taxmax | 1.875.700 / 1.880.377 | ~447.000 | 452.167 / 276.113 ; 454.589 / 289.738 | 1.294,6 / 1.285,5 | 1.141,6 / 1.135,0 |

20× gelir vergiyle kurulamadı: kâr payı vergisi yalnız oyundan çıkan paradan alınır (yılda
~1,74 M TL taban), %100'de bile ~10×; kurumlar vergisi (deney yaması: çalışan tesisin pozitif
kârının %20'si, kâr payından önce) +0,53 M TL/yıl ekledi. Ulaşılan en büyük çarpan 10,1×.

Eşli fark (alım − kendi kontrolü; ort, artan/azalan):

| ölçü | p1−c0 | t1−c0 | p_edu−k_edu | t_edu−k_edu | p_tax5−k_tax5 | t_tax5−k_tax5 | p_taxmax−k_taxmax | t_taxmax−k_taxmax |
|---|---|---|---|---|---|---|---|---|
| işsiz son 60 kişi | +1,0 (30/20) | −2,5 (21/29) | −19,8 (7/43) | −20,4 (6/44) | −16,0 | −20,5 | −16,4 (11/39) | −43,3 (4/46) |
| işsizlik bps 261–500 | +0,2 | −0,8 | −6,3 | −6,6 | −1,8 | −3,8 | −20,0 (3/47) | −26,6 (4/46) |
| gıda min bps | +1,1 | −10,8 | +43,6 | +58,6 | +11,3 | −14,7 | −407,3 (10/40) | −354,1 (9/41) |
| ısınma min bps | −20,5 | +28,4 | +56,2 | +43,1 | +16,3 | −79,7 | −202,7 | −174,2 |
| sepet min bps | +0,4 | +5,9 | +18,3 | +4,9 | −5,2 | −19,5 | −9,1 | +0,6 |
| sepet <%95 bölge-ay (oyun ort.) | +0,06 | 0,0 | −0,06 | 0,0 | 0,0 | +0,06 | 0,0 | 0,0 |
| satış TL/yıl 261–500 | −14.612 | −2.288 | +110.329 | +120.853 | +4.732 | +15.412 | +414.821 | +483.976 |
| tesis kadrosu 261–500 | −2,7 | +1,0 | +21,7 | +24,1 | +2,4 | +5,3 | +64,1 | +91,6 |
| alınan malların kadrosu | +0,2 | +1,4 | +16,1 | +17,0 | +3,2 | +3,9 | +42,2 | +62,8 |
| girdi üreticilerinin kadrosu | −2,6 | −0,3 | +5,0 | +6,2 | −0,8 | +1,0 | +24,3 | +29,8 |
| kurdurma (oyun başı) | +1,2 | +3,4 | +23,0 | +26,2 | +13,1 | +12,2 | +116,4 | +128,4 |
| kaldırılan iş yeri | −1,8 | −0,8 | +2,3 | +3,9 | +5,4 | +4,7 | +103,5 | +63,8 |
| hazine 500. ay TL | −24.973 | −17.571 | −2,79 M | −2,87 M | −0,72 M | −0,56 M | −10,06 M | −10,45 M |

Mal başına (onaylı bütçe, oyun başı bütün oyun, istenen / teslim / TL): p1 gıda
2.546/1.475/15.972, giysi 4.621/2.941/12.203, çelik 1.957/568/5.202, alet 701/222/3.613,
patlayıcı 1.461/998/8.908. t1'de ayrıca kesilen dilim (paraya sığmayan) 4.365 birim; t1
teslim oranı p1'e yakın, harcaması %37 düşük. Kıtlık kuralı yüzünden teslim istenenin
%30–80'i (çelik ve alet en düşük: üretici talebi dar). Kapanış: p_taxmax'ta oyun başı 3,2,
diğerlerinde 0. Fiyatlar onaylı bütçede değişmedi (tür ort. ±1 kuruş); taxmax'ta alet +10
(pazar), −4,5 (ihale).

Hazine yolu (TL, 100/200/300/400/500. ay): c0 1,13 M / 1,96 / 2,69 / 3,41 / 4,05; p1 1,13 /
1,95 / 2,67 / 3,38 / 4,02; t1 aynı düzeyde; p_edu 1,45 / 2,47 / 3,29 / 4,09 / 4,85;
p_taxmax 14,2 / 25,0 / 34,0 / 41,9 / 48,0. Kural kasayı korur: hiçbir koşuda hazine düşmedi.

**Karar kuralı (önceden sabit), onaylı bütçe (P1/T1):**

- Güvence testleri: alım kapalıyken hepsi geçiyor; açık ülke izi denenmedi (aşağıdaki iki
  koşul zaten tutmadı).
- Sepet/gıda/ısınma eşli ortalaması −10 bps'ten kötü değil: P1 ısınma −20,5 ✗; T1 gıda
  −10,8 ✗.
- "Sepet <%95" toplamı artmıyor: P1 +3 (bir oyun) ✗; T1 0 ✓.

İkisi de tutmadı; iki biçim de kodda, ülkede kapalı, `country.json` değişmedi. Not: onaylı
bütçede alım parası yılda ~2.400 TL (eğitim tavanın %97'sini alıyor); farklar oyun-oyun
gürültüsü düzeyinde (işsizlik ±1 bps), kural gürültüde kaldı.

**Devlet ne kadar büyük olmalı (alımın kendi kontrolüne göre, 261–500 işsizlik):** yılda
~1 bin TL alım ±1 bps (gürültü); ~15–20 bin TL −2…−4 bps; ~70 bin TL −6…−7 bps; ~280–290 bin TL
−20…−27 bps. Kabaca doğrusal: 10 bin TL/yıl alım başına ~−1 bps; işsizliği 1 puan (100 bps)
indirmek için yılda ~1,0–1,4 M TL alım gerekir: bugünkü toplam gelirin (184 bin) 6–8 katı.
Bu bir tahmin (dışdeğerleme, ölçülmedi). Aynı ölçekte gıda tabanı −350…−400 bps düşüyor:
yedek payı kuralı ortalamayı korusa da en kötü bölge-ayı korumuyor.

İhale büyük bütçede pazardan alımdan iyi: taxmax'ta işsizlik −14,0 vs −4,9 (son 60),
kadro +91,6 vs +64,1, kaldırılan iş yeri +63,8 vs +103,5 (sözleşme üretime yıl boyu sabit
talep veriyor; pazardan alımın her ay satıcı değiştirmesi tesis açıp kapattırıyor; tahmin).

**Kapsam dışı bulgu (düzeltilmedi):** eğitim harcaması işsizliği artırıyor. Eğitimi kapatmak
(k_edu) işsizliği 50/50 oyunda düşürdü: −99,7 bps (−317 kişi); tavanı büyütüp eğitime fazla
para gidince (k_draw, yıllık eğitim 84 → 157 bin TL) +92,9 bps; vergi %50 (eğitim 384 bin)
+277 bps. Alımın etkisinin onlarca katı. Sebep ölçülmedi (eğitim kalitesi işgücünü genel
işten çıkarıp nitelikli işe yönlendiriyor olabilir; tahmin). Ayrıca tavan büyütme (ii)
alıma ulaşmadı: eğitim açgözlü paylaşımla tavanın tamamını alıyor, alım yine ~2.400 TL.

Açık sorular (sahibe): (1) eğitimin işsizliği artırması bilinçli mi, toplum modelinde mi
bakılmalı? (2) Alım eğitimle aynı tavanda kalırsa hiç para görmüyor; alıma ayrı pay
(`budget` içinde oran) mı istenir? (3) Gıda tabanını korumak için hane malı alımı kapalı mı
olsun (yalnız çelik/alet/patlayıcı)?

### 6.12 Eğitimin arzı ve talebi; nitelikli işler (2026-12-05, ülkede kapalı)

İstek: "gerekli olan işler artınca üniversite açılsın, lise açılsın". Eğitim, nitelikli
iş isteyen boş işlere göre büyüsün.

#### Fizibilite (toplum crate'i değişmeden, okundu)

| soru | cevap |
|---|---|
| (i) eğitim kalitesi düzey başına ayarlanabilir mi | Hayır, bölge başına tek sayı (`education_investment_bps`). Ama düzey başına etki **mümkün**: `entrant_education_bps` (yeni yetişkinlerin temel/lise/yüksek payı) her ay yazılabilir; seviye onun üstüne uygulanır (`education::entrant_mix`). |
| (ii) okul yeri düzey başına | Hayır: tek toplam (`supplies[Learning]`). Düzey başına yer yok; payı değiştirmek yeri gerektirmez. |
| (iii) nitelikli işleri şirketler her ay yazabilir mi | Evet: `economy.posts[1..3]` ve `wages` her ay girdidir (`connect` zaten `posts[0]`'ı yazıyor). |
| (iv) iş → eğitim şartı, boş nitelikli iş, eğitime göre işsiz | Evet: teknik iş lise+, uzmanlık yükseköğretim, zanaat usta ister; `LaborReport.vacancies[iş]`, `qualified_seekers`, `limits`; `Labor.unemployed[eğitim]`. |

Sonuç: **bütünüyle yapılabilir**, toplumda değişiklik gerekmedi. Zanaat (usta) kullanılmadı:
çıraklık ve `training_places` ayrı bir mekanizma, devletin onu büyütecek kolu yok.

#### Ne yazıldı

- **İş karışımı** (`facilities[].skills { technical_bps, professional_bps }`, `skills.rs`):
  tesisin toplam işi bugünkü gibi talepten; karışım onu böler. Teknik ve uzmanlık payı
  toplumun `posts[1]`, `posts[2]`'sine **senaryonun sabit işlerinin üstüne**, kalanı genel
  işlere yazılır. Toplum işçiyi işverene göre saymadığı için bölgenin o işte çalışanları
  işlerin payına göre tesislere bölünür (aşağı yuvarlanır). Genel işçiler yalnız genel
  işlere paylaştırılır (`staff::assign`'e giden iş sayısı genel paydır). Payların toplamı
  en çok %50; yalnız genel işli türde. Karışımı yazılmayan tür bugünkü gibidir.
- **Dolmayan nitelikli iş üretmez (orantılı kesinti).** Tesisin çalışanı = genel işçi + dolu
  nitelikli iş; boş nitelikli işi genel işçi tutamaz. Beklenen doluluk (`learn`) bütün
  çalışanlardan öğrenildiği için tesis açığı daha çok iş açarak kısmen kapatır (ölçüldü:
  toplam çalışan aynı kaldı). Prim kararı yalnız genel işlerin doluluğuna bakar.
- **Maaş** (§6.13'te değişti: artık tesis toplumun nitelikli maaşını öder)**:** tesis nitelikli işçiye de kendi (genel + prim) maaşını öder; toplumun ödediği
  teknik/uzmanlık maaşının kalanı, senaryonun diğer nitelikli işleri gibi dışarıdandır.
  Defter: `wages = (genel + nitelikli) × maaş`; tesisin genel işi + diğer genel iş = toplumun
  genel işi; nitelikli dolu ≤ iş; dolu = bölgenin çalışanlarının payı (`skills::check`).
- **Eğitim talebi** (`state.education_demand { need_months, step_bps, max_bps,
  cost_wage_bps }`, `state/schooling.rs`): her ay bölge × düzey (lise ↔ teknik işler,
  yükseköğretim ↔ uzmanlık işleri) açık = geçen ayın o düzeyi isteyen boş işleri − ay
  başında o düzeyde işsizler. Açığın 12 aylık ortalaması `need_months` ay üst üste artıysa
  okul açılır: o bölgede yeni yetişkinlerin o düzeydeki payı `step_bps` artar (temel
  eğitimden), düzey başına en çok `max_bps`; sayaç sıfırlanır. Açık ≤ 0 iken yeni okul
  açılmaz; açılan kapanmaz. Bedel her ay: öğrenci × genel maaş × `cost_wage_bps` × pay
  (yükseköğretim iki kat); para bölgenin hanelerine maaş olarak gider (kalitenin yolu).
  Sıra değişmedi: eğitim (yalnız açık olan yerde) → devlet alımı → prim; artan alıma.
  Tavan eski okulların bedeline yetmezse o ay paylar aynı oranda küçülür. Aynı ay birden çok
  aday: açığı büyük olan önce, eşitlikte tohumlu kura (`lot`, ayrı tuz).
- Kural varken **kalite kuralı harcamaz** (`education` yok sayılır); kural yokken kalite
  kuralı satır satır aynı (ülke ve gıda izleri 100/100, 20/20 aynı).
- Kayıt: `MonthReport.state.education` (bölge × düzey: boş iş, işsiz, açık, ardışık ay,
  okul payı, uygulanan, açılan), `SchoolReport.lise_bps/higher_bps`, tesis kaydında
  `skilled_posts`, `skilled`; olay `state.school` (`reason` lise/higher, `units` adım,
  `before`/`after` pay, `extra` açık, `amount` bölgenin aylık bedeli), `kayit.js` etiketi
  "okul açıldı"; rapor sayfasında kural varken kalite tablosu yerine bölge × düzey tablosu;
  harita verisinde `education: [(açık, pay), (açık, pay)]` ve bölge panelinde iki satır.

#### Sahip adına verilen kararlar

**İş karışımı (teknik / uzmanlık, bps; yazılmayan tür %100 genel):**

| tür | teknik | uzmanlık | gerekçe |
|---|---|---|---|
| tarla, meyve bahçesi, pamuk, orman, kereste | 0 | 0 | el emeği; istek "kereste %100 genel" |
| gıda fabrikası | 1.000 | 0 | hat bakımı, kalite kontrol |
| kömür ve demir madeni | 1.000 | 0 | makine ve patlatma teknisyeni |
| petrol kuyusu | 2.000 | 500 | sondaj teknisyeni, mühendis |
| kimya | 3.000 | 1.500 | en nitelikli tür: proses operatörü, kimyager |
| gübre | 2.500 | 500 | kimya türevi, daha basit |
| patlayıcı, plastik | 2.500 | 1.000 | kimya türevi, güvenlik ve formül |
| çelik | 2.500 | 500 | istek (70/25/5) |
| alet | 3.000 | 500 | tezgâh, ölçü; ustalık yerine teknik |
| yakıt (kömürden) | 1.500 | 500 | işleme tesisi |
| ev eşyası | 2.000 | 500 | montaj + tasarım |
| kumaş | 1.000 | 0 | dokuma makinesi bakımı |
| giysi | 500 | 0 | çoğu dikiş |
| mobilya | 1.000 | 0 | çoğu genel; zanaat modellenmedi |

**Diğer kararlar:**

1. Nitelikli işler senaryonun sabit işlerinin **üstüne** (genel işler aynı ölçüde azalır,
   toplam iş aynı). Diğer yol ("yerine": tesis senaryonun teknik işlerinden alır, genel iş
   değişmez) geçici yamayla ölçüldü (`skR`, `skedR`): işsizlik aynı (801 / 801 bps), hane
   geliri −0,38 M TL/yıl, `skedR`'de ısınma tabanı 12.935 (üstüne 13.745). Üstüne seçildi.
2. Dolmayan nitelikli iş → orantılı kesinti (genel işçiyle doldurma yok).
3. Tesis nitelikli işçiye kendi maaşını öder; fark dışarıdan. Üstüne yolunda bu yeni bir dış
   para kaynağı: hane geliri +0,41 M TL/yıl (`sk` − kontrol, 50/50 oyunda artı; gelirin
   %0,9'u). Tesis teknik maaşını öderse tesislerin maliyeti artar; ölçülmedi.
4. Açık düzey başına kendi düzeyindeki işsizle: teknik açık − lise işsiz, uzmanlık açık −
   yüksek işsiz (yüksek eğitimli teknik işe de girebilir ama lise açığından düşülmez; istek
   böyle tarif ediyor).
5. `need_months` 12, adım %5 (yeni yetişkinlerin), tavan %20/düzey/bölge, bedel maaşın
   %15'i × pay (yüksek ×2). Erken sinyal (nitelikli iş artış hızı) **eklenmedi**: ölçümde
   açığın kendisi başta geçici (aşağıda); erken sinyal geçici açığa daha da çok yatırırdı.

#### Ölçüm (ülke, 50 × 500, eşli; kontrol c1 = İş 1 sonu, `country.json`; düzenek `target/backup/s24`, `analyze_ed.py`, `analyze.py`)

c1 kontrol; `sk` yalnız karışım (kalite kuralı açık); `ed` yalnız eğitim talebi (karışımsız,
kalite kapalı); `sked` ikisi (aday); `skedR` ikisi, "yerine" yolu. Sayılar oyun başına,
yedi bölgenin toplamı, son 60 ay.

| ölçü | c1 | sk | ed | sked | skedR |
|---|---|---|---|---|---|
| tesis teknik işi / dolu | — | 706 / 606 | — | 711 / 607 | 710 / 608 |
| tesis uzmanlık işi / dolu | — | 96 / 52 | — | 97 / 53 | 96 / 53 |
| bütün teknik işler ; boş ; lise işsiz | 8.784 ; 454 ; 721 | 9.490 ; 533 ; 693 | 8.784 ; 536 ; 590 | 9.495 ; 600 ; 604 | 8.784 ; 534 ; 584 |
| bütün uzmanlık işleri ; boş ; yüksek işsiz | 4.657 ; 186 ; 523 | 4.753 ; 190 ; 513 | 4.657 ; 192 ; 444 | 4.754 ; 197 ; 441 | 4.657 ; 192 ; 442 |
| lise okulu açılışı (adım/oyun) ; 500. ay payı (7 bölge toplamı) | 0 | 0 | 2,74 ; 1.370 | 5,26 ; 2.630 | 2,76 ; 1.380 |
| yükseköğretim okulu açılışı | 0 | 0 | 0 | 0 | 0 |
| **eğitimli işsiz** (lise + yüksek) | 1.244 | 1.206 | 1.034 | **1.044** | 1.026 |
| boş nitelikli iş, işçi-ay (24+) ; kaybolan üretim (üretimin bps'i) | 0 | 65.374 ; 233 | 0 | 66.248 ; 236 | 65.822 ; 235 |
| tesis çalışanı (genel + dolu nitelikli) | 6.558 | 6.566 | 6.564 | 6.566 | 6.557 |
| eğitim harcaması TL/yıl ; devlet alımı | 94.330 ; 0 | 95.411 ; 0 | 4.670 ; 0 | 36.452 ; 0 | 5.321 ; 0 |
| hazine 500. ay | 4,47 M | 4,51 M | 8,25 M | 6,99 M | 8,27 M |
| işgücü | 27.889 | 27.898 | 27.536 | 27.594 | 27.537 |
| **işsiz kişi ; bps** | 2.325 ; 829 | 2.246 ; 801 | 2.070 ; 749 | **2.039 ; 736** | 2.019 ; 731 |
| boş iş (hepsi) ; işgücü − iş | 1.754 ; 580 | 1.789 ; 466 | 1.903 ; 175 | 1.928 ; 120 | 1.961 ; 66 |
| hane geliri M TL/yıl | 47,28 | 47,69 | 47,08 | 47,53 | 47,10 |
| tesis satışı M TL/yıl (261–500) | 34,39 | 34,47 | 34,44 | 34,50 | 34,41 |
| sepet <%95 bölge-ay ; gıda / ısınma min | 0 ; 13.692 / 13.423 | 0 ; 13.462 / 13.792 | 0 ; 13.526 / 13.484 | 0 ; 13.492 / 13.745 | 0 ; 13.524 / 12.935 |
| Doğu nüfusu 500. ay | 8.437 | 8.448 | 8.446 | 8.459 | 8.457 |
| kapanan tesis /oyun | 0 | 0 | 0 | 0 | 0 |

Eşli (− c1, 50 oyun): `sked` işsizlik −92,2 bps (49 oyunda düştü, en kötü +0,2), eğitimli
işsiz −200 (50/50), hane geliri +0,25 M TL/yıl (45 oyunda arttı), satış +0,11 M, hazine
+2,51 M. **Bunun çoğu kalite kuralının kapanmasından:** `ed` (karışımsız) −79,5 bps, eğitimli
işsiz −211; karışım tek başına (`sk`) −27,9 bps. Kalite kuralının işsizliği artırdığı §6.7'de
ölçülmüştü (karma etkisi); eğitim talebi yalnız açık olan yerde ve yalnız lise payını
büyütüyor.

**Okulların ne zaman açıldığı:** `sked`'de 150 bölge-oyunda lise okulu açıldı (bölge sırasıyla
15/35/30/5/30/5/30), hepsinde ilk açılış **25. ay**: bütçe tavanı ilk yıl sıfır, ikinci yılın
tavanı 25. ayda geliyor. Açık başta tesislerin nitelikli işleri senaryonun üstüne binince
doğuyor (ilk ay teknik boş iş ~100, lise işsiz ~77) ve toplum işe aldıkça kendiliğinden
kapanıyor; 12 aylık ortalama geride kaldığı için okul, ay açığı ~1'e inmişken açılıyor
(`edstory`, oyun 0, Ege). İlk açılıştan açığın ≤ 0 olduğu aya **ortanca 7 ay** (n=135; 15
bölge-oyunda kapanmadı); bu, mezun gecikmesi değil, büyük kısmı işe alımın yetişmesi
(yeni yetişkin payı ancak yıllar içinde işgücüne yansır; ölçülmedi). Yükseköğretimde açık
hiç artı olmadı: yüksek işsiz (~440–520) uzmanlık boşlarının (~190) iki katı. `ed`'de
(karışımsız) okullar ancak ~267. ayda, geç dönemde teknik boşlar büyüyünce açılıyor.

**Nitelik eksiğinden üretim kaybı:** boş nitelikli işler üretimin %2,4'ü kadar; tesisler
genel iş açarak telafi ediyor, satış düşmedi (+0,3%).

#### Karar

| koşul | `sked` |
|---|---|
| bütün güvence testleri (anahtar `country.json`'da geçici) | **tutmadı**: `a_well_beaten_by_a_domestic_rival_is_not_protected` ("Doğu kuyusu kapanmadı"); yalnız karışımla da tutmuyor (ölçüldü), eğitim kuralıyla ilgisi yok; sebep ölçülmedi. (Kendi yeni testlerim ve iki sayfa testi eski `country.json`'a bağlıydı; düzeltildi.) |
| kapanış ≤ 0,5 | tuttu: 0 |
| sepet <%95 ≤ kontrol (0) | tuttu: 0 |
| işsizlik bps ≤ kontrol (829) | tuttu: 736 |

**Anahtar ülkede kapalı** (`country.json` değişmedi; iz yeniden kaydedilmedi). Kod ve
testler yerinde; açmak için karışım tablosu `facilities[].skills`'e ve `education_demand`
`state`'e yazılır. Sahibe: (1) karışımın petrol kuyusunu (ya da kimya zincirini) etkileyen
kısmı güvenceyi bozuyor; değerleri değiştirmek "geçsin diye ayar" olacağı için yapılmadı.
(2) Yalnız eğitim kuralı (karışımsız, `ed`) bütün güvence testlerinden geçti (yalnız ülke
izi farklı, beklenen) ve sayı koşullarını tutuyor (kapanış 0, sepet 0, işsizlik 749 bps);
ama kazancın çoğu kalite kuralını kapatmaktan, okul ancak ~267. aydan sonra açılıyor.
Karar kuralı karışımlı anahtar için yazıldığından tek başına açılmadı; sahibin kararı. (3) Tesisin nitelikli işçiye teknik maaşı ödemesi (dış para kaynağı yerine)
ayrı bir karar.

### 6.13 Doğu kuyusu testi, nitelikli işçiye tam maaş; karışım ve eğitim talebi ülkede açık (2026-12-05)

Düzenek `target/backup/s25` (`exp/src/main.rs`: `well`, `forest`, `run`; `analyze25.py`;
çıktılar `out/`). Sayılar ölçüm; "çıkarım" yazanlar ölçülmedi.

#### Neden `a_well_beaten_by_a_domestic_rival_is_not_protected` karışımla tutmuyordu

Testin kurulumu (ülke, `baseline`, Doğu petrol verimi 3.000, gümrük kuralı, 120 ay), ay ay
Doğu ve Güneydoğu kuyusu ile Doğu kimya tesisi (`well`). Eski kod (tesis nitelikli işçiye
kendi maaşını öder):

| | karışımsız (c1) | karışımlı, eski maaş |
|---|---|---|
| Güneydoğu kuyusu birim maliyet / fiyat | 133 / 144 | 133 / 144 |
| Doğu kuyusu birim maliyet / fiyat (1–24. ay) | 325 / 345 | 325 / 345 |
| Doğu satışı, 25–36. ay ort. | 975 | 1.594 |
| Doğu kârı, 25–36. ay toplam (kuruş) | −1.482.554 | +171.340 |
| zarar ayı (120 ayda) | 22 | 12 |
| Doğu kuyusu kapanışı | 72. ay | kapanmadı (120. ayda 56 yer; 500 ayda da 42 yer) |

**Mekanizma.** Kuyu iki koşuda da yeniliyor (birim maliyet 325'e karşı 133 + 30 taşıma) ama
maliyet-artı fiyatla (345–357) zararda değil: ticaret kuralı ucuz alımı siparişin en çok
`max_cheap_bps` %25'iyle sınırlıyor, Doğu'nun alıcıları petrolün ~%75'ini yerelden alıyor
(testin yorumundaki "çoğunu Güneydoğu'dan alıyor" kuyu durmadan önce iki koşuda da doğru
değil). Karışımsız oyunda kuyu bir **talep şokuyla** kapanıyor: 24. ayda Doğu kimya tesisinin
stoku siparişleri aşınca (kıtlık bitti) alıcılarının kimyasalı %25 tavanla Akdeniz ve
Karadeniz'den almaya başlıyor; kimya talebi 1.860 → 1.387, Doğu'nun petrol siparişi 2.296 →
1.727; fazla kadrolu, stoklu kuyu 12 ay zarar ediyor, kasası 761 bin → 2 bin kuruş, kasa
sınırı (`CashLimit`) kadroyu sıfırlıyor, durmuş tesis ayda bir adım küçülüp 72. ayda kapanıyor.
Karışımlı oyunda (eski maaş) kimya pazarındaki bu geçiş 120 ayda olmuyor (alıcılar Güneydoğu'dan
ayda ~13–28 birim ucuz alıyor; Akdeniz/Karadeniz satıcı olmuyor), kuyunun talebi düşmüyor,
kâr ayda ~+20 bin. Kapanış kuralı aynı yoldan çalışıyor, atlanmıyor.

**Hüküm: (b), hata değil.** Testin öncülü ("yenilen kuyu kapanır") karışımsız oyunda da kuralın
yapısal sonucu değil, bir talep şokunun sonucuydu; karışım iz yolunu değiştirince şok olmadı.
Eski maaşla öncülün yeniden tutması için kurulumun kuyuyu gerçekten zarara sokması gerekirdi:
ölçülen iki yol (test değiştirilmedi, düzenekte): pazar fiyatı (`market_price`, `mp=2500`)
açıkken kuyu karışımlı da karışımsız da 48. ayda kapanıyor, gümrük hiç yükselmiyor; ya da Doğu
verimi 1.500 (karışımlı 76. ayda kapanıyor; 2.000 ve 2.500'de kapanmıyor, yani eski maaşla
kırılgan).

**Tam maaşla (aşağıda) öncül yeniden tutuyor:** kuyunun işi karışımla pahalı (iş başı
10.625 kuruş), birim maliyet 347; başlangıçtaki zarar ayları (her koşuda var) kasayı 14. ayda
bitiriyor, kuyu 50. ayda kapanıyor; gümrük hiç yükselmiyor, `is_beaten` hiç doğru değil.
Verim 1.500/2.000/2.500/3.000/3.500 ile: karışımsız 61/63/73/72/65, karışımlı tam maaş
50/49/55/50/45. ayda kapanıyor (hepsinde gümrük sabit). Test değiştirilmedi.

#### Nitelikli işçiye tam maaş (yazıldı)

- Tesis genel işçisine kendi (genel + prim) maaşını, nitelikli işçisine **toplumun o ayki
  teknik/uzmanlık maaşını** öder (`Conditions.skilled_wages`, ülkede 130 / 180 TL). Hanelerin
  aldığı nitelikli maaşın tesislere düşeni artık tesislerin kasasından; dışarıdan para gelmez.
- Kadro, kasa sınırı, yedek, gelecek ayın maaşı ve birim maliyet "işin maaşı"yla
  (`labor_wage`): payların ağırlığıyla genel maaş ve nitelikli maaşlar (her biri en az tesisin
  maaşı), yukarı yuvarlanır; böylece işlerin gerçek maaşı hiçbir zaman `iş × işin maaşı`'nı
  aşmaz (kasa sınırı tutar). Karışımsız türde `labor_wage = wage`: anahtarsız oyun bit bit
  aynı (iz 100/100, ülke izi kayıttan önce 20/20).
- Kayıt: tesis kaydında `skilled_wages` (karışımsız türde yok); defter denetimi
  `maaş = genel × maaş + Σ nitelikli × nitelikli maaş`.
- **Sahip adına verilen kararlar:** (1) nitelikli işçi primsiz, tam toplum maaşı alır (hane
  ne alıyorsa tesis onu öder; prim yalnız genel işlerin doluluğuna bağlı kalır). (2) Birim
  maliyet ve kasa sınırında nitelikli maaş tesisin maaşından düşükse tesisin maaşı sayılır
  (güvenli üst sınır). (3) Kapalı tesisin yeniden kuruluş hesabı (`found::Seen`) ve prim
  artırma kararındaki maliyet hâlâ genel maaşla; karışımlı türde kârı biraz iyimser görür
  (ölçülmedi, sonraki iş).

Ölçüm (ülke, 50 × 500, standart tablo; c1 = `b5322f0` `country.json`; `skO`/`skedO` eski
maaş, `skF`/`skedF` tam maaş; `sked` = karışım + eğitim talebi 12/500/2000/1500; eski
sütunlar aynı düzenekle eski kodla yeniden üretildi, `skedO` s24 `sked` ile bayt bayt aynı):

| ölçü | c1 | skO | skF | skedO | skedF |
|---|---|---|---|---|---|
| işsiz kişi (son 60) | 2.325 | 2.246 | 2.320 | 2.039 | 2.060 |
| işsizlik bps | 829 | 801 | 825 | 736 | 744 |
| boş iş (bütün türler) | 1.754 | 1.789 | 1.761 | 1.928 | 1.916 |
| işgücü − iş | 580 | 466 | 567 | 120 | 153 |
| eğitimli işsiz (lise + yüksek) | 1.244 | 1.206 | 1.254 | 1.044 | 1.048 |
| tesis çalışanı (genel + dolu nitelikli) | 6.558 | 6.566 | 6.529 | 6.566 | 6.535 |
| hane geliri M TL/yıl | 47,28 | 47,69 | 47,69 | 47,53 | 47,51 |
| tesis satışı M TL/yıl (261–500) | 34,39 | 34,47 | 35,25 | 34,50 | 35,30 |
| sepet <%95 bölge-ay (toplam) | 0 | 0 | 0 | 0 | 0 |
| gıda / ısınma min bps | 13.692 / 13.423 | 13.462 / 13.792 | 13.504 / 13.847 | 13.492 / 13.745 | 13.601 / 13.859 |
| kapanan tesis /oyun | 0 | 0 | 0 | 0 | 0 |
| zarar ayı (tesis-ay, 24+) /oyun | 623 | 402 | 165 | 402 | 157 |
| 12+ ay üst üste zarar eden yuva /oyun | 2,66 | 2,44 | 2,30 | 2,48 | 2,28 |
| eğitim harcaması TL/yıl | 94.330 | 95.411 | 105.011 | 36.452 | 36.893 |
| hazine 500. ay M TL ort. / en düşük | 4,47 / 4,03 | 4,51 / 4,04 | 4,90 / 4,31 | 6,99 / 5,24 | 7,86 / 5,61 |
| lise okulu açılışı (adım/oyun) | 0 | 0 | 0 | 5,26 | 5,66 |

Eşli işsizlik (− c1): `skF` −4,0 bps (17 oyunda arttı, en kötü +6,2), `skedF` −84,8 bps (0
oyunda arttı). **Okuma:** hane geliri aynı kalıyor (hanenin nitelikli maaşı zaten tam idi);
fark fiyata geçiyor: tesis satışı +0,8 M TL/yıl (maliyet-artı fiyat yüksek maaşı taşıyor),
yani dışarıdan gelen para artık hanenin kendi alımından. Zarar ayları azaldı (402 → 165;
sebebi ölçülmedi). Genel işsizlik eski maaşa göre
+8–24 bps, kontrolün altında. Açıkça kötüleşme yok: tam maaş tutuldu.

#### Ülkede açıldı

Koşullar (`skedF`, karışım + eğitim talebi, tam maaş): bütün güvence testleri dokunulmadan
geçti (ülke izi dışında hepsi; Doğu kuyusu dahil); kapanış 0 ≤ 0,5; sepet <%95 0 ≤ 0;
gıda min 13.601 ≥ 9.500; işsizlik 744 ≤ 829 bps. `country.json`'a §6.12'deki karışım tablosu
(`facilities[].skills`) ve `state.education_demand { need_months 12, step_bps 500, max_bps
2000, cost_wage_bps 1500 }` yazıldı (kalite kuralı `education` anahtarı yerinde; talep kuralı
varken harcamaz). Ülke izi yeniden kaydedildi; iz 100/100, ülke izi 20/20.


### 6.14 Teşhis: pazar fiyatında Marmara ve Ege ormanları neden kapanıyor (yalnız ölçüm)

Kod ve senaryo değişmedi. Düzenek `target/backup/s25` `forest` komutu: 50 oyun × 500 ay,
pazar fiyatı `mp=2500` (yaklaşma 2.500, bant 2.500–17.500), `b5322f0` `country.json`
(karışımsız; karışımlı ülkeyle sonuç aynı: Marmara 50, Ege 48 oyunda kapanıyor). Orman açık ve
üretirken ayların ortalaması; parçalar kayıttan (`wage`, `inputs/produced`, `demand`) ve
türün kuralından (`output_per_worker` 300, `core_crew` 2), birim kuruş.

| bölge | tomruk verimi | ay (50 oyun) | ücret (prim bps) | emek/birim | dış girdi | çekirdek | toplam (kayıttaki) | fiyat | en ucuz komşu varışı (fiyat + 30) | kapandığı oyun (ilk kapanış ortanca ay) |
|---|---|---|---|---|---|---|---|---|---|---|
| Marmara | 4.000 | 1.858 | 9.662 (52) | 81,2 | 19,6 | 3,8 | 104,6 (105,4) | 105,9 | 77,2 | 48 (54) |
| Ege | 4.000 | 3.191 | 9.762 (27) | 82,0 | 20,0 | 3,8 | 105,7 (106,2) | 106,0 | 83,2 | 49 (94) |
| Akdeniz | 18.000 | 25.000 | 9.656 (165) | 18,3 | 19,0 | 0,7 | 38,0 (39,4) | 44,8 | — | 0 |
| Karadeniz | 18.000 | 25.000 | 9.394 (99) | 17,8 | 19,1 | 1,0 | 37,9 (39,3) | 44,1 | — | 0 |

İç Anadolu, Doğu, Güneydoğu'da tomruk kaynağı yok (orman kurulmaz). Maliyet-artı fiyatta
(pazar fiyatı kapalı) aynı parçalar: Marmara 109,2 / fiyat 118,8, Ege 106,3 / 115,6, kapanış
yok (ucuz alım siparişin en çok %25'i: §6.13).

**Fark nereden:** 104,6 − 38,0 ≈ 67 kuruşun ~63'ü emek: işçi başı çıktı 300 × verim, Marmara
ve Ege'de 120, Akdeniz ve Karadeniz'de 540 (4,5 kat). Ücret bölgeler arasında aynı (senaryoda
her bölgede genel 95 TL; prim farkı ±%2), dış girdi aynı (20, firma verimiyle ±1), tomruğun
girdisi yok, seviye/büyüklük yalnız çekirdek kadroyla ~3 kuruş fark yapıyor. Taşıma 30.
Zengin ormanın fiyatı + taşıma (~74–83) yoksul ormanın emek + dış girdisinin (~101) altında:
pazar fiyatı varış fiyatına yaklaşınca yoksul orman her satışta zarar ediyor.

**Kasıtlı mı?** Yön kasıtlı: `goods-chains-plan.md` (ülke senaryosu kaynakları) "tomruk
Karadeniz ve Akdeniz 18.000, diğerleri 4.000" diyor (Karadeniz ve Akdeniz ormanları). Büyüklük
bir kalibrasyon değil, bütün kaynaklarda kullanılan "yoksul bölge" varsayılanı (pamuk 4.000,
petrol 3.000, kömür 2.500, demir 3.000); taşıma (30) ile karşılaştırılarak seçildiğine dair
bir not yok. Çıkarım (hesap, ölçülmedi): pazar fiyatında yoksul orman, zengin komşunun varışı
~74'te dengeye gelmek için emek/birim ≤ ~50 ister, yani verim ≳ 6.300 bps; ya da taşıma ≳ 65.
Yani coğrafya kasıtlı, ama "kapanırlar" sonucu verim farkının taşımaya göre büyüklüğünden
geliyor; bu sayının seçimi bir veri kazası sayılabilir. Sahibin kararı: yoksul ormanların
pazar fiyatında kapanması istenen bir coğrafya sonucu mu (o zaman mobilya zinciri tomruğu
Akdeniz ve Karadeniz'den taşır), yoksa verim/taşıma yeniden mi seçilecek.
