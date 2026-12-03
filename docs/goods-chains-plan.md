# Mal zincirleri (plan, 2026-12-03; koddan önce yazıldı)

**Durum (2026-12-03):** 1. aşama (1.0–1.8) bitti; 2. aşamanın **mekanizması** (kömür →
ısınma yakıtı → toplumun ısınma arzı) kodda, yalnız test senaryosu ve deneyde (4.5);
gönderilen oyun hâlâ gıda + tahıl. Dönem 1960–70'ler. Hedef: dönemin mallarının üretim
zincirleri, zincir zincir; mallar ve tesisler **veriyle tanımlanır**, yeni mal ve tesis
yeni kod istemez. Taslağı kullanıcı ana hatlarıyla onayladı (aşağıda 1. bölüm). Bu belge
`feat/companies` dalının commit edilmemiş ağacına (seviyeli sahiplik göçü, 0–7. adım:
`company-rivals-plan.md`, "Seviyeli tek tesis") göre yazıldı.

Yazım kuralı: **Doğrulandı** yazan cümleler koddan okundu ve `dosya:satır` verir (satırlar
bu ağaca göredir; yollar `crates/moneywar-companies/` altındadır, toplum için
`crates/moneywar-society/`). **Öneri** yazanlar benim önerimdir, ölçülmedi. Victoria 3
hakkında yalnız belgelerde kaynağı olanı ya da görevde verileni yazdım; emin olmadığım
yerde "kontrol edilmedi" dedim. Bütün sayılar oyun değeridir, gerçek istatistik değildir.

**Kapsam dışı** (bu belgede): devlet sahipliği, firmadan firmaya satış, yurt dışı ticaret,
karakterler, harita, oyuncunun şirketi. Toplum crate'i (`moneywar-society`) **değişmez**.

---

## 1. Tasarım

### 1.1 İlke

- Motor yalnız **tesis** bilir: seviyeler, sahiplik defteri, kasa, fiyat, işçi, stok.
  Satın alma, kurdurma, kâr payı ve firma verimi tesisin türüne bakmaz.
- Bir tesis türü **tek bir mal** üretir; her malı **tek bir tür** üretir. Bir bölgede her
  türden en çok **bir** tesis vardır (bugünkü "bölge başına tek tesis"in genellemesi;
  Victoria 3'te de eyalet başına her türden bir bina vardır, görevde verildi).
- **Yalnız üretici satar.** Alınan mal yalnız kullanılır, yeniden satılmaz (bugünkü kural:
  `company-research.md` 102. ve 117–118. satırlar; Victoria 3 yamalarından ders).
- Zincir **döngüsüzdür** (DAG). Ay içindeki sıra bundan çıkar (3.11).

### 1.2 Mallar

| Mal | Tür | Ticaret | Ne besler | Not |
|---|---|---|---|---|
| tahıl (bugünkü "ham madde") | ham | bölgeler arası | gıda tesisi | bugün var |
| pamuk | ham | bölgeler arası | dokuma | |
| kömür | ham | bölgeler arası | çelik, çimento, ısınma yakıtı, elektrik | |
| demir cevheri | ham | bölgeler arası | çelik | |
| kireç taşı | ham | bölgeler arası | çimento | |
| tomruk | ham | bölgeler arası | kereste | |
| ham petrol | ham | bölgeler arası | akaryakıt, plastik | |
| çelik | ara | bölgeler arası | makine, konut, beyaz eşya, otomobil | |
| çimento | ara | bölgeler arası | konut | |
| kereste | ara | bölgeler arası | konut | |
| kumaş | ara | bölgeler arası | giyim | |
| akaryakıt | ara | bölgeler arası | elektrik, ısınma yakıtı | |
| plastik | ara | bölgeler arası | beyaz eşya, otomobil | |
| elektrik | ara | **yerel** | makine, beyaz eşya | bölge dışına gitmez |
| makine | ara | bölgeler arası | otomobil | |
| gıda | tüketim | **yerel** (bugün) | toplum: `Supply::Food` | bugün var |
| ısınma yakıtı | tüketim | yerel | toplum: `Supply::Heating` | |
| konut | tüketim (stok) | yerel | toplum: `Supply::Housing` | stok olarak tutulur (3.4) |
| giyim | tüketim | yerel (öneri, 3.3) | hane sepeti | |
| beyaz eşya | tüketim | bölgeler arası | hane sepeti | |
| otomobil | tüketim | bölgeler arası | hane sepeti | |

### 1.3 Tesis türleri

Girdiler birim çıktı başınadır (bps; 10.000 = 1 birim). Miktarlar **öneri**; gerçek sayılar
her aşamanın ölçümünden önce ayrıca yazılır. "İş türü" toplumun `Job` türüdür
(`moneywar-society/src/labor.rs:67-76`).

| Tesis | Çıktı | Girdiler | İş türü (öneri) | Kaynak sınırı | Aşama |
|---|---|---|---|---|---|
| tarla | tahıl | — | genel | toprak | 1 (bugün) |
| gıda tesisi | gıda | tahıl 1 | genel | — | 1 (bugün) |
| kömür ocağı | kömür | — | genel | kömür yatağı | 2 |
| yakıt deposu | ısınma yakıtı | kömür 1 (5'te: ya da akaryakıt) | genel | — | 2 |
| maden ocağı | demir cevheri | — | genel | cevher yatağı | 3 |
| taş ocağı | kireç taşı | — | genel | kireç taşı | 3 |
| orman işletmesi | tomruk | — | genel | orman | 3 |
| çelik fabrikası | çelik | cevher + kömür | teknik | — | 3 |
| çimento fabrikası | çimento | kireç taşı + kömür | genel | — | 3 |
| hızar | kereste | tomruk | genel | — | 3 |
| inşaat | konut | çimento + çelik + kereste | genel | — | 3 |
| pamuk tarlası | pamuk | — | genel | toprak | 4 |
| dokuma | kumaş | pamuk | genel | — | 4 |
| konfeksiyon | giyim | kumaş | genel | — | 4 |
| petrol kuyusu | ham petrol | — | genel | petrol | 5 |
| rafineri | akaryakıt | ham petrol | teknik | — | 5 |
| petrokimya | plastik | ham petrol | teknik | — | 5 |
| santral | elektrik | kömür **ya da** akaryakıt | teknik | — | 5 |
| makine fabrikası | makine | çelik + elektrik | teknik | — | 5 |
| beyaz eşya fabrikası | beyaz eşya | çelik + plastik + elektrik | teknik | — | 6 |
| otomobil fabrikası | otomobil | çelik + makine + plastik | teknik | — | 6 |

"Ya da" olan girdiler tek bir girdi listesiyle anlatılamaz; **yöntem** gerekir (3.1).

### 1.4 Zincirler

```
tahıl ─────────────────────────────► gıda ──► toplum: gıda
kömür ──────────────┬──────────────► ısınma yakıtı ──► toplum: ısınma
                    ├─► çelik ◄── demir cevheri
                    ├─► çimento ◄── kireç taşı
tomruk ─► kereste   │
çimento + çelik + kereste ─────────► konut ──► toplum: konut
pamuk ─► kumaş ────────────────────► giyim ──► sepet
ham petrol ─┬─► akaryakıt ─┬───────► (ısınma yakıtı, 5. aşamada)
            │              └─► elektrik ◄── kömür
            └─► plastik
çelik + elektrik ─► makine
çelik + plastik + elektrik ────────► beyaz eşya ──► sepet
çelik + makine + plastik ──────────► otomobil ──► sepet
```

En uzun zincir: ham petrol → akaryakıt → elektrik → makine → otomobil (4 adım).

### 1.5 Toplumda ne besler

- **Gıda, ısınma yakıtı, konut**: toplumun fiziksel arzlarıdır (`Living.supplies`,
  `moneywar-society/src/needs.rs:75-93`). Bu üç malın fiyatı hanelerin **temel ihtiyaç
  bedeline** (`essentials_cost`) girer.
- **Giyim, beyaz eşya, otomobil**: toplumda karşılığı olan bir ihtiyaç yoktur. Yalnız
  **sepetin** (`basket`) temel ihtiyaç dışındaki kısmına fiyatlarıyla girer (3.5).
- Bakım ve okul (`Supply::Care`, `Supply::Learning`) mal değildir; senaryodan gelmeye
  devam eder.

### 1.6 Veri modeli

Üç tanım: **mallar**, **tesis türleri**, **bölgeler**. Bugünkü `FoodRules`'un geri kalanı
(fiyat, kadro, maaş, büyüme, firma, ticaret kuralları; ~40 sayı) bütün tesislerin ortak
**davranış kurallarıdır** ve yerinde kalır (2.1).

**Öneri: JSON biçimi.** Bugünkü `scenarios/food.json`'a üç bölüm eklenir; ortak kurallar
en üst düzeyde kalır (test fikstürleri daha az değişsin diye).

```json
{
  "goods": [
    { "id": "food",  "name": "gıda",  "kind": "consumer", "trade": "local",
      "feeds": { "supply": "food" } },
    { "id": "grain", "name": "tahıl", "kind": "raw",
      "trade": { "freight": 15 } }
  ],
  "facilities": [
    { "id": "food_plant", "name": "gıda tesisi", "output": "food",
      "methods": [ { "inputs": [ { "good": "grain", "amount_bps": 10000 } ] } ],
      "output_per_worker": 28, "outside_cost": 328, "job": "general",
      "core_crew": 6,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "farm", "name": "tarla", "output": "grain",
      "methods": [ { "inputs": [] } ],
      "output_per_worker": 56, "outside_cost": 200, "job": "general",
      "core_crew": 0, "resource": "grain", "yield_from": "food_supply",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } }
  ],
  "regions": {
    "marmara":           { "grain": { "yield_bps": 10000 } },
    "ege":               { "grain": { "yield_bps": 10000 } },
    "akdeniz":           { "grain": { "yield_bps": 10000 } },
    "ic_anadolu":        { "grain": { "yield_bps": 10000 } },
    "karadeniz":         { "grain": { "yield_bps": 10000 } },
    "dogu_anadolu":      { "grain": { "yield_bps": 10000 } },
    "guneydogu_anadolu": { "grain": { "yield_bps": 10000 } }
  },
  "trade": { "neighbors": [["marmara", "ege"], "…"], "gap_use_bps": 20000,
             "max_cheap_bps": 2500, "reserve_bps": 3000 },
  "normal_margin_bps": 875, "…": "bugünkü ortak kurallar aynen"
}
```

Bu örnekteki her sayı bugünkü `scenarios/food.json`'dan gelir: gıda 28/işçi, dış girdi
328; ham madde 56/işçi, dış girdi 200, sipariş yedeği 5.000 ve hızı 2.500; bütün
bölgelerde toprak 10.000; tesis boyu ve kendi dış girdi bedeli 10.000; taşıma 15; çekirdek
kadro 6 (yalnız gıdada; `rules.rs:254-255` ham maddede sıfırlar). Ham madde tesisinin kendi
dış girdi bedeli bugün kural değil, sabit 10.000'dir (`setup.rs:241-242`).

Alanlar:

- **Mal:** `id`, `name`, `kind` (`raw` / `intermediate` / `consumer`), `trade`
  (`"local"` ya da `{ "freight": birim × adım ücreti }`), `feeds` (yalnız tüketim malında:
  `{ "supply": "food" | "heating" | "housing" }` ya da `{ "basket": { "per_10k": … } }`).
  2. aşamada `feeds`'e isteğe bağlı `essentials_bps` eklendi (4.5, karar 4).
- **Tesis türü:** `output`; `methods` (her yöntem bir girdi listesi; bugün hepsi tek
  yöntemli); `output_per_worker`; `outside_cost` (birim başına dış girdi, kuruş); `job`;
  `core_crew`; `resource` (ham tesisinde bölge verisinin anahtarı); `yield_from` (verimi
  bir toplum arzının olay oranından alır: bugün yalnız tahıl, `setup.rs:344-347`);
  `start` (başlangıç boyu ve kendi dış girdi bedeli); `orders` (girdi siparişi kuralı).
  İsteğe bağlı, sonra: `place_cost_wages` (iş yeri bedeli; bugün herkeste aynı).
- **Bölge:** ham mal başına `yield_bps` (bugünkü `land_bps`) ve `max_levels` (yeni,
  3.7; yoksa sınırsız). Bir bölgede kaynağı olmayan ham tesisi yoktur.
- **Liste sırası anlamlıdır.** Bir türün numarası `facilities` listesindeki yeridir;
  bölgenin tesisleri bu sırayla tutulur ve kuranın karmasına bu numara girer
  (`choose.rs:176-181`). Bugünün oyununu birebir korumak için **gıda tesisi önce, tarla
  sonra** gelir (bugün `Kind::Food = 0`, `Kind::Raw = 1`; `company.rs:104-131`). Yeni türler
  hep sona eklenir.

Doğrulama (öneri): her mal tek türce üretilir; her girdi var olan bir maldır; zincir
döngüsüzdür; `feeds.supply` her arz için en çok bir maldır; yerel mal hiçbir yerde ticaret
kuralı istemez; bölge anahtarları tam yedi bölgedir; ham tesisinin `resource`'u bölge
verisinde vardır; girdi miktarı 1–1.000.000 bps.

---

## 2. 1. aşamanın denetimi: kodda "gıda" ve "ham madde"

Karar sütunu: **aynen** (türden bağımsız, dokunulmaz), **veri** (türün verisinden okunur;
nasıl yazıldı), **yeniden** (gerçek tasarım ister; bölüm 3'e bağlanır).

### 2.1 Kurallar

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `FoodRules.output_per_worker`, `input_cost` | gıdanın verimi ve dış girdisi (`rules.rs:94-97`) | **veri:** tesis türünün `output_per_worker`, `outside_cost` |
| `RawRules` | ham maddenin verimi, dış girdisi, sipariş yedeği ve hızı (`rules.rs:23-35`, 98) | **veri:** tarla türü + alıcının `orders`'ı (sipariş kuralı alıcının davranışıdır: `market.rs:76-87` gıda kuralındaki `rules.raw`'u okur) |
| `land_bps` | bölge başına ham madde **verim çarpanı**, sınır değil (`rules.rs:99-100`, `for_raw` 244-257); her bölgede 1–100.000 olmalı (`rules.rs:266`) | **veri:** `regions.*.grain.yield_bps`; **yeniden:** kaynak tavanı ve kaynaksız bölge (3.7) |
| `PlantRules` (`size_bps`, `input_bps`) | gıda tesisinin başlangıç boyu ve kendi dış girdi bedeli (`rules.rs:81-89`, 101) | **veri:** `start` |
| `core_crew` | gıda tesisinde 6, ham maddede 0'a çekilir (`rules.rs:173-175`, 254-255) | **veri:** tür başına `core_crew` |
| `FoodRules::for_raw`, `Rulebook { food, raw }` | ham madde kuralı = gıda kuralının kopyası, üç alan değişmiş (`rules.rs:243-258`, `setup.rs:48-62`) | **veri:** aynı hile genellenir: bölge × tür başına bir kural kopyası (`Vec`). İçerideki bütün fonksiyonlar `&FoodRules` almaya devam eder |
| Ortak ~40 sayı (kâr payları, fiyat adımı, stok sınırları, öğrenme, kadro, maaş, kasa, kâr payı, büyüme, seviye, yapım, kurtarma) | `rules.rs:106-175` | **aynen.** Tür başına değiştirmek gerekirse sonra (`YAGNI`). `FoodRules` adı yanıltıcı; ad değişimi ayrı ve en son adımdır |
| `TradeRules.freight` | tek mal için tek ücret (`rules.rs:72`) | **veri:** mal başına `freight`; komşular, `gap_use_bps`, `max_cheap_bps`, `reserve_bps` ortak kalır |
| `FirmRules`, `DealRules`, `PurchaseRules` | türden bağımsız | **aynen** |

### 2.2 Tür ve tesis listesi

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `Kind { Food, Raw }`, `Kind::at` | tür **listedeki yerden** çıkar: son tesis ham madde (`company.rs:96-131`) | **veri:** tesis kendi tür numarasını taşır; `Kind::at` kalkar. `number()` kuraya girer (`choose.rs:176-181`): numara = tür listesindeki yer, gıda 0, tarla 1 |
| `Local { plants, raw }`, `facilities()`, `with_facilities` | gıda listesi (hep 1 uzunlukta) + ayrı ham madde tesisi (`company.rs:148-199`) | **veri:** tek `facilities: Vec<Plant>` |
| `month::only` | gıda listesinin tek tesisli olduğunu denetler (`month.rs:364-370`) | **veri:** "her türden en çok bir tesis" denetimi olur |
| `holds_kind` | tür yerden çıkar (`holdings.rs:304-306`) | **veri:** tesisin türü |
| `firm::pays` (`PlantPay.kind`), `FirmReport.raw_levels` | tür yerden; ham madde seviyesi ayrı alan (`firm.rs:86`, 110-150, 404-440, 555-594, 668) | **veri:** tür başına seviye listesi (`levels_by_type`) |
| `firm::check_owned` | ham madde tesisinin ham maddesi sıfır (`firm.rs:223`) | **veri:** "girdisiz türün girdi stoğu yok" |
| `Site.outside_costs: [u64; 2]`, `Site::outside_cost(kind)` | gıda ve ham madde için iki sayı (`choose.rs:37-53`); `world.rs:209-213` iki sayıyı kurar | **veri:** tesis başına liste |
| `purchase::check`, `growth::check` `is_raw` | "son tesis ham madde" (`purchase.rs:311-312`, 348; `growth.rs:157-160`, 188) | **veri:** tür, tesisten bağımsız kurulan tür tablosundan |
| `purchase::offers`, `growth::offers`, `choose::decide`, `stake` | tür yalnız etiket ve kura için (`purchase.rs:162-170`, `growth.rs:104-110`, `choose.rs:240-290`, `stake.rs` tamamı) | **aynen** (etiket değişir) |
| `World::plants/raw/raw_company/holdings/raw_holdings` | gıda ve ham madde ayrı erişimciler (`world.rs:50-78`) | **veri:** `facilities(region)`, `facility(region, type)`; eskiler testler için ince sarmalayıcı olarak kalır, en son silinir |
| `World::books` | `Book` türe göre: ham maddede `material: 0` (`world.rs:384-401`) | **veri:** girdi başına değer listesi |
| İş yeri değeri | bölgede tek: tesis kayıtlarının en büyüğü (`world.rs:244-251`) | **aynen** (bugün iki türde eşit); tür başına `place_cost_wages` gelirse **veri** |
| `self.rules[0].food` | büyüme adımı ve yapım süresi ilk bölgenin gıda kuralından (`world.rs:318`, 338) | **aynen** (ortak kural) |

### 2.3 Tek ham madde (`Materials`)

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `Materials { stock, cost }` | tesisin **tek** girdisi (`company.rs:87-94`, `Plant.materials` 137-138) | **yeniden:** girdi başına `Materials` listesi (3.1) |
| `market::produce` | `made = min(hedef, işçi × verim × hasat, kasa / dış bedel, ham madde)`; çekirdek kadro üretmez (`market.rs:36-59`) | **yeniden:** ham madde terimi `min_i(stok_i × 10.000 / miktar_i)` olur; `missing` sınırlayan girdiye yazılır |
| `market::order` | tek sipariş, `rules.raw.spare_bps/speed_bps` (`market.rs:76-87`) | **veri:** girdi başına, `beklenen talep × miktar` üzerinden; bütçe girdilere bölünür (3.3) |
| `Conditions.input_cost`, `material_price`, `has_materials`, `can_restart` | tek ham madde maliyeti ve stoğu; yeniden başlama yerel üreticinin stoğunu sayar (`setup.rs:95-119`, 380-401) | **yeniden (küçük):** `input_cost = dış + Σ miktar_i × maliyet_i`; `has_materials` = her girdi bir aylık; `can_restart` = her girdi için (kendi + yerel üretici + **satılabilir komşu stok**) ≥ yarım ay (bugün yalnız yerel; kaynaksız bölgede tesis hiç kurtarılamazdı) |
| `month::stall` `Buyer.highest` | kıtlıkta ödenebilecek en yüksek fiyat = gıda fiyatı − dış bedel (`month.rs:437-451`) | **yeniden (küçük):** girdi `i` için `(fiyat − dış − Σ_{j≠i} miktar_j × maliyet_j) × 10.000 / miktar_i` |
| `close_plant`, `restocked`, `describe_materials` | tek ham madde kaydı (`month.rs:242-279`, 453-514) | **veri:** girdi başına |
| `Setup.material_value` | gıda tesisindeki ham maddenin birim değeri = başlangıç ham madde fiyatı (`setup.rs:82-83`, 181) | **veri:** mal başına başlangıç değeri |

### 2.4 Ayın akışı

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `Opening { plants, raw }`, `Midmonth { kitchens, raw_staffing }`, `Closing { plants, raw }` | iki rol kalıba gömülü (`month.rs:36-66`, 337-362) | **veri:** tesis listesi |
| `make_food` | hanelere satış (`Need::Food` ihtiyacı, `essentials_bps`), işçi paylaşımı, gıda üretimi, sipariş (`month.rs:149-180`) | **yeniden:** tüketim malları için genel "haneye satış" + katmanlı ay (3.11) |
| `close` / `close_raw` | ham madde, siparişlerden sonra satar, sonra üretir (`month.rs:185-240`, `raw_sale` 472-490) | **yeniden:** her mal için aynı adım, zincir sırasıyla |
| `world::step` sırası | aç → toplum → gıda → ticaret → ham madde → firma (`world.rs:192-275`) | **yeniden:** katmanlar veriden (3.11); bugünkü iki katman aynı sırayı verir |
| Başlangıç talebi | ilk ayın `Need::Food` ihtiyacından (`world.rs:132-137`) | **veri:** her tüketim malı kendi ihtiyacından; ara mallar alıcılarından (3.12) |
| `start_local`, `found`, `open_plant`, `open_raw` | gıda talebinden gıda, aynı talepten (1:1) ham madde kurulur (`setup.rs:121-301`) | **yeniden:** zincir boyunca, aşağıdan yukarı başlangıç (3.12); 1. aşamada aynı sonucu verir |
| `market::learn`, `next_price`, `restart_price` | türden bağımsız (`market.rs:109-177`) | **aynen** |
| `plan.rs` (hedef, kadro, kurtarma) | türden bağımsız; yalnız `has_materials`, `can_restart` okur (`plan.rs:149`, 166, 198) | **aynen** |
| `finance.rs` | türden bağımsız | **aynen** |

### 2.5 Ticaret (`trade.rs`)

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| Bütün dosya | tek mal; alıcılar gıda tesisleri, satıcılar ham madde tesisleri (`trade.rs:1-7`, `Buyer`/`Stall` 88-107) | **yeniden (orta):** `settle` mal başına çalışır; `Stall` = o malın yerel üreticisi + o malı girdi olarak kullanan tesisler. İç kurallar (ucuz alım, kıtlık alımı, yedek, alıcı bölge o ay satmaz, orantılı kesinti) **aynen** |
| `Route.plant` | alıcı tesisin bölgedeki yeri (`trade.rs:40-41`) | **veri:** `Route.good` + alıcının tür numarası |
| `Order.budget` | tek girdinin parası | **yeniden:** çok girdide bütçe paylaşımı (3.3) |
| `freights` | tek ücret × adım (`trade.rs:128-153`) | **veri:** mal başına ücret; adım matrisi ortak |
| Yerel mal | yok | **yeni:** ticarete girmez; yerel satış `trade.rs:482-489`'daki orantılı kesintiyle |

### 2.6 Hesap kontrolleri (`books.rs`)

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `entries` | gıda tesisleri + ham madde (`books.rs:31-38`) | **veri:** tesis listesi |
| `are_plants_matched` | ham madde tesisinin ham maddesi ve bedeli sabit (`books.rs:94-100`) | **veri** |
| `are_materials_balanced` | bölgede tek satıcı; bütün yerel alım onun satışı (`books.rs:130-147`) | **veri:** mal başına aynı denklem (her mal tek üretici türü olduğu için yapı aynı) |
| `check_trade`, `is_route_right`, `are_imports_right` | satıcı = ham madde şirketi (`books.rs:168-243`) | **veri:** mal başına |
| `is_sale_real` | `Need::Food`; `supplied == available` (`books.rs:248-268`) | **veri:** arz besleyen her mal için kendi `Need`'iyle |
| `is_market_right` | tek gıda tesisi = pazar (`books.rs:272-281`) | **veri:** tüketim malı başına |
| `are_households_paid` | genel işçiler ortalama maaşla, diğer işler senaryo maaşıyla (`books.rs:306-321`) | **aynen** formül (bağlanan girdinin maaşıyla zaten genel); iş türü başına ortalama gelince "genel" yerine "şirket çalıştıran iş türleri" |
| `are_workers_balanced` | taraf sayısı `plants + 2` (`books.rs:384-389`) | **veri:** iş türü başına taraf sayısı |
| kasa, mal, net değer, seviye, iş | türden bağımsız (`books.rs:119-125`, 283-293, 349-380) | **aynen**; net değerde ham madde değişimi girdi başına toplam |

### 2.7 Toplum bağı ve işçiler

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `connect` | yalnız `posts[General]`, `wages[General]`, `basket`, `essentials_cost`, `supplies[Food]` yazılır (`setup.rs:405-422`) | **veri:** arz besleyen mallar ve iş türleri listesi üzerinden |
| `Setup.basket_rest`, `essentials_rest` | senaryo sepeti − başlangıç gıda fiyatı; her ay endekslenir + gıda fiyatı (`setup.rs:76-79`, 158-171, 331-342) | **veri:** temel ihtiyaçta besleyen malların kişi başı bedeli düşülür (3.4, 3.5) |
| Hasat | ham maddenin verimi = senaryo gıda arzı ÷ olaysız gıda arzı (`setup.rs:344-347`) | **veri:** `yield_from` |
| Dış girdi endeksi | senaryonun (bağlanmamış) sepetine göre (`setup.rs:305-316`, `world.rs:209-213` `connect`'ten önce) | **aynen**; şirketlerin kendi sepetine bağlanmaz, döngü olmaz |
| `staff.rs` | tek genel işçi havuzu; taraflar = şirketler + "diğer genel işler" (dosyanın tamamı; `world.rs:27`, 434-457) | **yeniden:** iş türü başına havuz (3.6). 1. aşamada yalnız genel |
| `pay::average_wage`, `close_balance` | taraf listesi üzerinden genel (`pay.rs:43-75`) | **aynen**, havuz başına çağrılır; `Local.pay_balance` havuz başına olur |

### 2.8 Rapor, sayfa ve testler

| Yer | Bugün (doğrulandı) | Karar |
|---|---|---|
| `MonthReport.plants`, `.raw`, `PlantReport`, `MarketReport`, `RegionReport.exported` | gıda ve ham madde ayrı; pazar tek (`report.rs:98-150`) | **veri:** `facilities: [Vec<FacilityReport>; 7]` (girdi başına `MaterialsReport`), tüketim malı başına pazar, mal başına dış satış |
| `html.rs`, `bin/company_report.rs` | gıda ve ham madde grafikleri, sahip tablosu (`html.rs:94-135`, 156-239, 273-383; `company_report.rs:82-90` `LAND`) | **veri:** tür başına grafik; sonraki aşamalarda genişler |
| `tests/common/mod.rs` | fikstürler `FoodRules { core_crew: 0, ..rules() }` (`equal` 24), `firm_less` 34, `closed` 136, `uneven` 144 (`land_bps`); erişimciler `plants/food/materials/raw` 77-99; `check_books` 153 | **veri:** erişimciler tür numarasıyla; fikstürler yardımcı fonksiyonlarla (4.3) |
| `tests/common/guarantees.rs` | `COMPANIES = [gıda, ham madde]` (20. satır) | **veri:** tür listesinden |
| Test sayısı | `#[test]` işareti 212 (`grep`, proptest dahil) | 1. aşamada azalmaz |

---

## 3. Zor sorular

### 3.1 Çok girdili üretim ve eksik girdi

**Bugün (doğrulandı).** Tek girdi, birim başına bir birim. Ham madde yetmezse üretim o
kadar az olur, eksik `missing` olarak kaydedilir (`market.rs:53-58`); kadro kararı
`NoMaterials` der ve zarar sürerken küçülür (`plan.rs:149`, 166). Girdi önceki ay alınmış
olmalıdır (stoktaki ham madde kullanılır, sipariş ay sonunda gelir).

**Kaynaklarımız** (`company-research.md:108-109`): her girdiyi şart koşmak biri bitince
üretimi durdurur (Pichler vd., ● işaretli); orantılı paylaşım tek başına koruma değildir
(Pichler–Farmer, ✔). **Victoria 3:** bina, seçilen üretim yöntemine göre seviye başına
sabit girdi kullanır (görevde verildi). Girdisi kıt olan binanın çıktısının düşürüldüğünü
hatırlıyorum; formülü **kontrol edilmedi**.

**Öneri.**

1. **Sabit oranlı üretim (Leontief):** `yapılabilen = min_i ⌊stok_i × 10.000 / miktar_i⌋`.
   Yerine geçme yok. Kullanılmayan girdi stokta kalır, kaybolmaz. Tek girdide (miktar
   10.000) bu bugünkü `wanted.min(materials)` ile birebir aynıdır.
2. **Eksik kaydı:** `missing` toplam olarak kalır; ek olarak sınırlayan girdi(ler)
   raporlanır (tanı için).
3. **Sipariş girdi başına, dengeli:** her girdinin siparişi kendi stoğuna göre
   (`restock(beklenen × miktar, kalan_i, yedek, hız)`); böylece fazla olan girdi
   kendiliğinden az sipariş edilir, eksik olan çok.
4. **Kadro kararı:** `has_materials` = bütün girdilerde bir aylık stok; biri bile yoksa
   `NoMaterials`. Davranış bugünküyle aynı.
5. **Dış tedarik yok** (2. aşamada). Bir girdi ülkenin hiçbir yerinde yoksa o zincir durur;
   bu bir ölçüm konusudur, bir kural değil. Gerekirse (6. bölüm, karar 3) girdi başına
   `outside_premium_bps` ile "dışarıdan pahalıya alım" eklenir: eksik kısım başlangıç
   fiyatının o katına oyunun dışından alınır, para oyundan çıkar.
6. **Alternatif girdiler (yöntemler).** "Kömür ya da akaryakıt" bir girdi listesiyle
   anlatılamaz. Tesis türünün `methods` listesi olur; bir tesisin bütün seviyeleri aynı
   yöntemi kullanır (Victoria 3'te üretim yöntemi binanın tamamı için seçilir; görevde
   verilen "per production method"a dayanıyorum). Seçim: girdi birim maliyeti öbür
   yöntemde en az %X düşükse ve bu `N` ay sürerse ertesi ay geçilir (inip çıkmasın diye
   bekleme). Elde kalan eski girdi stoğu satılamaz, yöntem geri dönene kadar bekler.
   **2. aşamada ısınma yakıtı yalnız kömürden**; yöntem kodu 5. aşamada gelir.

### 3.2 Zincir boyunca fiyat

**Bugün (doğrulandı).** Her tesis maliyet artı fiyatlar: hedef `birim maliyet × (1 +
normal pay)`, aralık %2,5–15, 3 ayda bir en çok %2, aralık dışında ayda %10 yaklaşma
(`market.rs:134-167`, `food.json`). Gıdanın birim maliyeti son alınan ham maddenin birim
bedelini içerir (`setup.rs:393`, `month.rs:259-261`). Ham madde de kendi maliyetine kâr
payı ekler. Yani bugün de kâr payı **iki kez** binmektedir.

**Victoria 3** (`company-research.md:18`, DD9): fiyat taban fiyat etrafında alış/satış
emirlerine göre değişir; mal stoğu yoktur. Maliyet artı fiyat yoktur; kâr payı üst üste
binmez. Görevde "pazar + yerel fiyat" verildi; yerel fiyatın formülü **kontrol edilmedi**.

**Öneri: maliyet artı kalır.** Sebep: bugünkü bütün kalibrasyon ve güvenceler (fiyat
maliyetin %102,5–115'i, `guarantees.rs:113-125`) buna dayanır; Victoria 3 tipi fiyat
oluşumu ayrı ve büyük bir karardır.

- **Kâr payı üst üste biner:** girdisinin fiyatı tesisin maliyetidir. Dört adımlı zincirde
  ham maddenin payı otomobil fiyatına ~1,0875⁴ ≈ 1,40 katıyla girer (normal pay %8,75).
  Bu bir hata değildir (her adım kâr eder), ama son malın fiyatı uzun zincirde pahalanır;
  sepet payları (3.5) buna göre seçilmelidir.
- **Ara malın fiyatı** üreticisinin bölgedeki fiyatıdır. Dışarıdan alan, satıcının fiyatı
  + taşıma öder (bugünkü kural). Ülke fiyatı yoktur.
- **Alıcı ve sipariş:** alıcı, malı girdi olarak kullanan tesistir. Sipariş, alıcının kendi
  üretiminden **sonra** verilir (`month.rs:394-397`) ve satıcı aynı ay, ay başındaki stoğundan
  satar, sonra üretir (`month.rs:220-232`). Zincir yukarı doğru her adım bir ay gecikmedir.
- **Fiyat değişiminin yayılması:** her adım fiyatını en erken 3 ayda bir değiştirir; ham
  madde şoku 4 adımda ~12 ayda son mala ulaşır. **Risk:** sipariş kuralı (stok farkının
  %25'i) zincir boyunca dalga büyütebilir ("kamçı etkisi"). Kabul ölçütünde dalga kontrolü
  her türe uygulanır (5. bölüm).

### 3.3 Her mal için bölgeler arası ticaret; yerel mallar

**Bugün (doğrulandı).** `trade::settle` (`trade.rs:352-390`): ay başındaki fiyat ve
stoklarla, aynı anda; satıcının satabileceği = stok − (yerel sipariş × (1 + yedek %30));
dışarıdan en az bir birim isteyen bölge o ay satmaz; ucuz alım fiyat farkıyla orantılı ve
en çok siparişin %25'i; kıtlık alımı `highest` sınırına kadar; satıcı stoğu yetmezse istekler
orantılı kesilir; yerel kalan orantılı bölünür (`trade.rs:450-491`).

**Öneri.**

1. **Mal başına aynı algoritma.** `settle(mal, satıcı tezgâhları, alıcılar)`; mallar
   birbirinden bağımsız çözülür. Komşuluk ve adım matrisi ortak, taşıma ücreti mal başına.
2. **Bütçe paylaşımı.** Bugün `Order.budget` = kasa − gelecek ay maaşı (`month.rs:395`).
   Çok girdide bütçe girdilere **sipariş değeriyle orantılı** bölünür (`birim × yerel
   fiyat`; yerel üretici yoksa en ucuz varış fiyatı). Sıraya bağlı değildir (bugünkü ilke:
   `math.rs:48-57`). Tek girdide bütün bütçe ona gider: bugünkü sonuç.
3. **Alıcı bölge o ay satmaz** kuralı mal başınadır: Karadeniz kömür satarken pamuk alabilir.
4. **Yerel mallar** (elektrik, gıda, ısınma yakıtı, konut; öneriye göre giyim): ticarete
   girmez. Alıcılar yalnız yerel üreticiden, stok yetmezse orantılı alır. Yerel üretici
   yoksa o bölgede bu malı kullanan tesis kurulmaz (3.8).
5. **Kıtlık sınırı** (`highest`) çok girdide 2.3'teki formülle.
6. **Hanenin dışarıdan alımı** (beyaz eşya ve otomobil bölgeler arası tüketim malıdır):
   bugün haneler yalnız yerel tesisten alır (`month.rs:372-384`). Otomobil her bölgede
   yapılmayacağına göre **yeni bir alıcı** gerekir: bölgenin haneleri ticarette bir alıcıdır
   (sipariş = hane talebi, bütçe = örtük hane parası, `highest` = sepetteki fiyatın üst
   sınırı). Haneye satış fiyatı yerel ve dış alımın ortalamasıdır. Bu **yeniden tasarımdır**
   ve 6. aşamaya kadar ertelenir; giyim yerel kalırsa 4. aşama buna ihtiyaç duymaz.

### 3.4 Konut ve ısınma: toplum nasıl ölçüyor, nasıl beslenir

**Toplum (doğrulandı, `moneywar-society`).**

- Arzlar her ay girdiyle gelir: `Living.supplies` = [gıda, konut, ısınma, bakım, okul]
  (`needs.rs:75-93`). Birimi **kişidir** (konutta "barınabilen kişi", ısınmada "ısınma
  ihtiyacı birimi"); stok tutulmaz, her ay baştan verilir.
- İhtiyaç (`needs.rs:173-189`): gıda ve konut = buradaki nüfus; ısınma =
  `⌈nüfus × cold_bps / 10.000⌉`. Erişim, arz/ihtiyaç ile `essentials_bps`'in küçüğüdür;
  üçü **aynı** para oranını kullanır.
- Senaryolarda arz ihtiyaca eşit kurulmuş: baseline her bölgede gıda 10.000, konut
  10.000, ısınma 5.000 (`cold_bps` 5.000); away'de Doğu Anadolu 6.000 / 6.000 / 5.400
  (`cold_bps` 9.000). Arz yıllık büyür: growing 113, together 75 bps
  (`yearly_supply_growth_bps`, `scenario.rs:190-197`); olaylar arzı ölçekler
  (`event.rs:112`). Bugünkü senaryolarda yalnız bir arz olayı var: crisis, Karadeniz gıda
  %60 (61–66. ay). Konut ya da ısınma olayı yok.
- **Konut yalnız bir ihtiyaç değildir:** başka bölgede çalışmaya gelenlerin yeri
  (`step.rs:230-234`) ve kalıcı göçün odası (`migration.rs:270-290`, konut 276. satırda) konut arzı − buradaki
  nüfustur. Konutu üretilen mal yapmak göçü doğrudan değiştirir.
- Refah ağırlığı: gıda %30, konut %15, ısınma %5 (`needs.rs:63-70`).

**Bugünkü gıda bağı (doğrulandı).** `connect` gıda arzını tesisin ay başı stoğuyla değiştirir
(`setup.rs:419`); gıda talebi = ihtiyaç × `essentials_bps` (`market.rs:22-24`, `month.rs:164-165`);
temel ihtiyaç bedeli = endeks × (senaryo bedeli − başlangıç gıda fiyatı) + gıda fiyatı
(`setup.rs:158-159`, 341). Başlangıçta bedel senaryoyla birebir aynıdır (testi:
`tests/rules.rs:15`).

**Öneri: ısınma (2. aşama) gıdanın aynısı.**

- Arz = yakıt deposunun ay başı stoğu; talep = `Need::Heating` ihtiyacı × `essentials_bps`.
- Temel ihtiyaç bedeline kişi başı ısınma bedeli girer:
  `fiyat × cold_bps / 10.000`. Başlangıçta `essentials_rest = senaryo bedeli − gıda fiyatı −
  kişi başı ısınma bedeli` olur, yani **başlangıçta bedel yine birebir senaryodur**;
  sonra yalnız fiyat değiştikçe değişir. `essentials_rest` eksiye düşerse başlangıç hatası
  (bugünkü "gıda fiyatı temel ihtiyaçlardan pahalı" hatası gibi, `setup.rs:158-159`).
- Kalibrasyon şartı: yakıt deposunun başlangıç birim maliyeti, ısınmanın temel ihtiyaçtaki
  payını makul tutmalı. Baseline'da gıda dışı temel ihtiyaç ~12,4 TL (24 − ~11,6); bunun
  ne kadarının ısınma olduğu **kullanıcı kararıdır** (6. bölüm).
- Isınma olayı (senaryoda yok) gelirse gıdadaki gibi `yield_from: "heating_supply"` ile
  kömür ocağının verimine bağlanabilir.

**Öneri: konut (3. aşama) stok olarak.**

- **Konut stoğu** şirketler tarafında tutulur (kişi yeri). Başlangıç stoğu = senaryonun
  1. aydaki konut arzı (miras konut; üretilmez). Her ay `stok × d` eskir (öneri: d = 1/600,
  ~50 yıl). İnşaatın teslim ettiği konut stoğa eklenir. `supplies[Housing] = stok`.
- **Alıcı:** örtük "konut alıcısı" (haneler). Aylık sipariş =
  `eskime + max(0, hedef − stok − yapımdaki) × hız`, hedef = buradaki nüfus × (1 + boşluk
  payı). Bütçesi = temel ihtiyaçtaki konut payı × kişi × `essentials_bps` (gıdadaki
  "paranın yettiği talep"in karşılığı). İnşaat fiyatı artarsa daha az konut alınır.
- **Temel ihtiyaçtaki konut bedeli:** başlangıç konut payı × (inşaat fiyatının son 12 ay
  ortalaması ÷ başlangıç fiyatı). Yavaş geçiş, çünkü kira stoktan gelir.
- **Senaryo büyümesi ve olaylar:** konut üretilince senaryonun konut büyümesi
  (growing, together) **kullanılmaz**; nüfus artışına inşaat yetişmelidir. Kabul ölçütü
  bunu ayrıca denetler (5. bölüm).
- Bu, taslaktaki "konut → toplum konut arzı" maddesinin en riskli kısmıdır (6. bölüm).

### 3.5 Sepet

**Bugün (doğrulandı).** `basket = endeks × (senaryo sepeti − başlangıç gıda fiyatı) + gıda
fiyatı` (`setup.rs:171`, 340). Endeks, senaryonun o ayki sepetinin başlangıç sepetine
oranıdır (fiyat olayı). Toplum, sepeti yalnız gelir oranları için kullanır
(`income.rs:150-170`): `essentials_bps` = temel ihtiyaçların karşılanan payı,
`remaining_bps` = sepetin temel ihtiyaç **dışındaki** kısmının karşılanan payı ("Kalan
gelir" ihtiyacı, ağırlık %15). Haneler parayı gerçekten harcamaz; şirketin satış geliri
örtük hane parasıdır (`books.rs:248-268` yalnız üst sınırı denetler). Baseline: sepet 40 TL,
temel ihtiyaç 24 TL, yani gıda dışı ve temel dışı kısım 16 TL.

**Öneri (toplum crate'i değişmeden).**

- Sepet malı `g` için veri: `per_10k` = 10.000 kişinin aylık alımı (birim).
- **Talep** = `buradaki nüfus × per_10k / 10.000 × remaining_bps`. Gıdadaki
  `essentials_bps`'in karşılığıdır; toplum raporunda zaten var
  (`IncomeReport.remaining_bps`).
- **Sepete etkisi:** `basket = endeks × basket_rest' + gıda + ısınma kişi başı + Σ_g
  per_10k_g × fiyat_g / 10.000` (konut 3.4'teki gibi temel ihtiyacın içinde);
  `basket_rest'` başlangıçta senaryo sepetinden bütün üretilen malların kişi başı
  bedeli düşülerek bulunur. **Başlangıçta sepet senaryoyla birebir aynıdır.** Sonra yalnız
  fiyatlar değiştikçe değişir; ucuzlayan giyim "Kalan gelir"i iyileştirir, pahalanan
  kötüleştirir.
- **Pay sınırı:** başlangıçta Σ sepet mallarının kişi başı bedeli, temel dışı kısmın
  (baseline 16 TL) bir payını aşamaz; payları kullanıcı seçer (6. bölüm).
- **Toplumun sınırı:** sepet malının **kıtlığı** refahı etkilemez, yalnız fiyatı etkiler.
  Otomobil hiç yoksa toplum bunu görmez. Öneri: kıtlıkta (stok < talep) haneye yansıyan
  fiyat, sepette kıtlık oranıyla yükseltilir (`fiyat × talep / satılan`, en çok 2 kat);
  böylece kıtlık "Kalan gelir"e geçer. Bu bir oyun kararıdır (6. bölüm).

### 3.6 İş türleri

**Bugün (doğrulandı).** Şirketler yalnız **genel** işçi çalıştırır. İşçi paylaşımı tek
havuzdur: şirketler + "diğer genel işler" (`staff.rs` tamamı); havuzu toplumun genel
işçilerinden ve başka bölgeden gelen genel işçilerden kurar (`world.rs:434-457`);
`connect` yalnız `posts[General]` ve `wages[General]` yazar (`setup.rs:415-416`).
Başlangıçta şirketlerin işleri senaryonun genel işlerinden **ayrılır**; fazlaysa hata
(`setup.rs:154-157`). Baseline: bölge başına genel 1.815, teknik 1.150, uzmanlık 610 iş;
bugün gıda + ham madde ~550 genel iş kullanır (ölçülmedi, `food.json` sayılarından tahmin:
~10.000 / 28 + 6 + ~10.000 / 56, doluluk payı hariç). Zanaat, toplumun kendi kurallı
sektörüdür (ustalar, çıraklar, ayrı maaş; `labor.rs:74-75`, `setup.rs:32-33`).

**Öneri.**

- Tür başına `job`: genel ya da teknik (tablo 1.3). Uzmanlık şimdilik yok; **zanaat hiç
  kullanılmaz** (toplumun kendi sektörü).
- `staff.rs` **iş türü başına ayrı havuz** çalıştırır: taraflar = o iş türündeki
  tesisler + "diğer o tür işler". `Workers`, `employed_in(job)`, `hires[job]` ve
  `away_to(region)[job]` ile kurulur (hepsi toplumda iş türü başına var). Her havuzun
  kendi ortalama maaşı ve maaş hesabı (`pay_balance`) olur; `connect` her havuzun
  `posts[job]`, `wages[job]`'ını yazar.
- Başlangıç denetimi iş türü başına: teknik tesislerin işleri senaryonun teknik işlerini
  aşamaz.
- Sonuç: teknik işler lise mezunu ister (`labor.rs:70`); çelik ve santral eğitimli işgücü
  sınırına takılır. Bu istenen bir etkidir ama işsizlik ve maaş güvencelerini değiştirir
  (ölçülecek).
- 1. aşamada yalnız alan eklenir ve yalnız `general` kabul edilir; havuz kodu 3. aşamanın
  (çelik) ilk adımıdır.

### 3.7 Bölgenin kaynak sınırı

**Bugün (doğrulandı).** `land_bps` bir **verim çarpanıdır**: işçi başına ham madde =
`56 × land / 10.000` (`rules.rs:245`). Sınır değildir; her bölgede en az 1 olmak zorundadır
(`rules.rs:266`). Bütün bölgelerde 10.000 (`food.json`); testlerde farklı toprak denenir
(`tests/common/mod.rs:144`).

**Victoria 3:** maden ve tarım binalarının seviye sayısının eyaletin kaynağıyla sınırlı
olduğunu biliyorum; bu oturumda kaynağı **kontrol edilmedi**.

**Öneri.** Bölge verisinde ham mal başına iki sayı: `yield_bps` (bugünkü çarpan) ve
`max_levels` (yeni; yoksa sınırsız). Sınırdaki tesis büyümek istemez (`wanted_places`
sınırı aşmaz), firma da kurduramaz. `max_levels: 0` ya da hiç kayıt yok → o bölgede o ham
tesis yoktur ve tesis listesi bölgeden bölgeye farklı uzunlukta olur (bugün her bölgede
aynı iki tesis var). Tahıl için 1. aşamada sınır yok: oyun aynı kalır. Bölge sayıları
kullanıcı kararıdır (6. bölüm; öneri için genel bilgiye dayalı ipuçları orada).

### 3.8 Hiç olmayan bir türün ilk tesisi

**Bugün (doğrulandı).** Bütün tesisler oyun başında kurulur (`world.rs:133-140`); bir tesis
en az bir seviyedir (`books.rs:368-376`; `levelled` en az bir seviye). Sıfır seviyeli tesis
geçersizdir. Firmalar yalnız var olan tesiste satın alır ya da kurdurur, kurdurma da ancak
tesis büyümek istediğinde (`company-rivals-plan.md` çözülen soru 4).

**Victoria 3:** binaları devlet inşaat kuyruğu ve yatırım havuzu kurar (DD71,
`company-ai-plan.md:158`); ayrıntısı **kontrol edilmedi**.

**Öneri (aşama 2–6).** Her izinli (bölge, tür) çifti **oyun başında** en az bir seviyeyle
kurulur, boyu başlangıç talebinden (3.12). İzin: ham tesisi kaynağı olan bölgede; yerel
malın tesisi (gıda, yakıt deposu, inşaat, santral, konfeksiyon) her bölgede; diğer işleme
tesisleri veride verilen bölgelerde (`regions.*.allows`). Böylece "kim kurar" sorusu
ertelenir ve sıfır seviyeli tesis gerekmez. **Sonra (ayrı onay):** "kuruluş", kurdurmanın
sıfırdan hâli olur: firma ya da bağımsız yatırım, dış alımın sürekli olduğu yerde geri ödeme
testini geçerse ilk seviyeyi kurar. Bu sıfır seviyeli tesis değişmezlerini (`books`, `firm`,
`Holdings`) yeniden ister.

### 3.9 Dış girdi bedeli

**Bugün (doğrulandı).** Gıdada birim başına 328 kuruş "ham madde dışındaki girdi", ham
maddede 200 kuruş (`food.json`). Senaryo sepetinin endeksiyle değişir (`setup.rs:315`);
para oyundan çıkar. Firma verimi yalnız bu bedeli düşürür (`stake.rs:13-23`). Tek tesiste ölçülen pay: birim
maliyetin ~%30'u (`company-rivals-plan.md`, 1. adımın ölçümü).

**Öneri.**

- `outside_cost` tür başına kalır ve **modellenmeyen her şeyi** temsil eder: ambalaj,
  gübre, tohum, taşıma dışı hizmetler, alet aşınması, yurt dışı girdiler.
- Var olan bir türe gerçek girdi eklenince (ör. 5. aşamada gıda tesisine elektrik) dış
  girdisi o girdinin **başlangıç değeri kadar düşülür**; böylece başlangıç birim maliyeti
  değişmez. Doğrulama: düşülen dış girdi eksiye inemez.
- Firma veriminin etkisi gerçek girdiler arttıkça küçülür (verim yalnız dış girdiye
  uygulanır). Bu bilinçli bir sonuçtur; verimin gerçek girdilere de uygulanması ayrı bir
  karardır.

### 3.10 Başarım

**Bugün (doğrulandı).** Bölgede 2 tesis, toplam 14. Ay adımındaki işler:

- Tesis başına doğrusal: plan, maaş, üretim, kapanış, kontroller.
- İşçi paylaşımı (`staff::fill`): her turda taraf sayısı kadar iş, tur sayısı en çok taraf
  sayısı → bölge başına O(F_b²) (F_b = bölgedeki tesis).
- Firma teklifleri: firma × tesis; her teklifte `is_near` komşu bölgelerin defterlerini
  tarar (`choose.rs:155-164`, `holdings.rs:304-306`) → O(firma × F × komşu × F_b).
- `choose::decide`: tesis × seçim (firma sayısı kadar) → O(F × firma); `choose::check`
  "ayda bir iş" denetimi O(iş²), `purchase::apply` ve `growth::grants` O(F × iş).
- `Local::facility(at)` liste üzerinde `nth` → O(F_b); yalnız iş başına çağrılır.
- Ticaret: bölge × talep × bölge; mal başına bağımsız.

**Hedef:** ~20 tür × 7 bölge ≈ 140 tesis (bugünün 10 katı). O(F²) olanlar bölge içinde
(F_b ≤ 20) ya da iş sayısıyla sınırlı; hiçbiri ülke çapında O(F²) değil. Firma
tekliflerinde 5 × 140 × 12 × 20 ≈ 170 bin adım/ay; sorun değil. **Ölçülmedi:** bir ayın
şirket kısmının toplum adımına göre süresi. Öneri: 1. aşamanın ilk adımında süre de
kaydedilir; her aşamada 500 aylık oyunun süresi 1. aşamanın en çok 5 katı (5. bölüm).
`History` her ayın dünyasını tutar; 140 tesisle bellek ~10 kat (ölçülecek).

### 3.11 Ay içindeki sıra

**Bugün (doğrulandı).** Aç (maaş, kurtarma, kadro planı) → toplum adımı → haneler gıdayı
alır, gıda tesisi ay başındaki ham maddesiyle üretir ve sipariş verir → ticaret → ham madde
tesisi ay başındaki stoğundan satar, sonra üretir → firma hesabı (`world.rs:192-275`). Her
tesis ay başındaki stoğundan satar ve aldığı girdiyi ertesi ay kullanır.

**Öneri: katmanlı ay.** Zincirin DAG'ından katman: tüketim tesisleri 0, girdisini
yalnız 0. katmana satanlar 1, … (bir türün katmanı = alıcılarının en büyük katmanı + 1).
Ay:

1. Aç: bütün tesisler (bugünkü gibi).
2. Toplum adımı.
3. Katman 0: haneye satış, üretim, girdi siparişleri.
4. Her katman `k = 1, 2, …` için: bu katmanın mallarının ticareti (mal başına), sonra bu
   katmanın tesislerinin satışı, üretimi ve kendi girdi siparişleri.
5. Bütün tesislerin ay sonu, firma hesabı.

Bugün iki katman vardır ve bu sıra bugünküyle **birebir aynıdır**. İşçi paylaşımı bütün
tesisler için toplum adımından hemen sonra bir kez yapılır (bugün de öyle:
`month.rs:156-161` ham maddenin kadrosunu da orada belirler). Döngü (ör. ileride makinenin
madenlere girdi olması) doğrulamada reddedilir; gerekirse "geçen ayın siparişi" kuralı ayrı
karardır.

### 3.12 Başlangıç boyları zincir boyunca

**Bugün (doğrulandı).** Gıda tesisi ilk ayın hane talebine göre kurulur; ham madde tesisi
**aynı talebe** göre (1:1) ve yerelde (`setup.rs:139-143`). Başlangıçta ticaret yoktur:
her bölge kendine yeter.

**Öneri.** Katmanlardan geriye: tüketim tesisinin başlangıç üretimi talepten; her girdinin
başlangıç talebi `alıcı üretimi × miktar`. Malın üreticisi bölgede yoksa (kaynaksız bölge)
o talep **ülke talebine** eklenir ve kaynağı olan bölgelere `yield_bps × max_levels`
payıyla dağıtılır. Böylece başlangıçta ticaret açıktır ve ilk aylarda dalga beklenir; kabul
ölçütleri bugünkü gibi 24. aydan sonra bakar. 1. aşamada her bölge kendine yettiği için
sonuç bugünküyle aynıdır.

---

## 4. 1. aşama: göç adımları

Amaç: bugünkü iki tür (gıda tesisi, tarla) veriyle tanımlansın, oyun **birebir aynı**
kalsın. Yeni mal yok. Her adım bütün testler yeşil ve parmak izi aynı biter; `ignore` yok.

### 4.1 Parmak izi

**Doğrulandı:** 6. adımdaki "50 oyun × 500 ay" karma ölçümünün düzeni **depoda yok**:
`worlds/dev.json`'u okuyan Rust kodu bulunmuyor (`grep`), `worlds/make.py` yalnız dünya
listesini üretir. Ölçüm kopyada yapıldı.

**Öneri.** 1. aşamanın ilk adımı bu düzeni depoya almaktır (eski kopyadaki dünya kurma kodu
kullanılmalı; o kodu görmedim). İz, JSON'un ham karması **olamaz**: adımlar `World` ve
`MonthReport`'un biçimini değiştirir (`plants`/`raw` → `facilities`). Bunun yerine **kanonik
iz**: her ay, sabit biçimli metin — toplumun durumu (crate değişmediği için JSON'u sabit),
bölge başına tür sırasıyla her tesisin sayıları (kasa, stok, iş, kadro, kapasite, seviye
yeri, fiyat, beklentiler, prim, sayaçlar, kâr geçmişi, girdi stokları ve bedelleri), sahip
defterleri, firmalar, işler, gönderiler, raporun sayıları. Biçim bir kez yazılır; API
değiştikçe yalnız okuyan kod değişir. İki yapılandırma: gönderilen kurallar (firmalı) ve
`firm_less`; 10 senaryo + 40 geliştirme dünyası × 500 ay = 100 geçmiş. Beklenen karmalar
bir dosyada tutulur. Hızlı alt küme (3 senaryo × 120 ay) normal test olur; tamamı ağır iştir
(`nice -n 19`, en çok 6 iş parçacığı).

### 4.2 Adımlar (sıra A: içten dışa, önerilen)

| # | Adım | Dosyalar | Boy | Davranış |
|---|---|---|---|---|
| 1.0 | **Parmak izi düzeni** (4.1) ve süre kaydı; bugünkü ağacın karmaları yazılır | yeni `src/bin/fingerprint.rs` (ya da `tests/fingerprint.rs`), `worlds/` | M | aynı (tanım gereği) |
| 1.1 | **Tür tablosu:** `Kind` yerine tür numarası; her `Plant` türünü taşır; `Kind::at` silinir. İç tür tablosu bugünkü `FoodRules`'tan kurulur (gıda 0, tarla 1). `Rulebook` tür başına kural listesi (`for_raw` genellenir). `Setup::outside_cost`, `Site.outside_costs`, `purchase`/`growth` `is_raw` tablodan | `company.rs`, `rules.rs`, `setup.rs`, `choose.rs`, `purchase.rs`, `growth.rs`, `holdings.rs`, `firm.rs`, `world.rs`, `html.rs` | M | aynı |
| 1.2 | **Tek tesis listesi:** `Local { facilities }`; `Opening`, `Midmonth`, `Closing` listeleri; `World` erişimcileri (eski adlar ince sarmalayıcı) | `company.rs`, `month.rs`, `firm.rs`, `books.rs`, `world.rs`, `setup.rs` | M | aynı |
| 1.3 | **Girdi listesi:** `Plant.materials` → girdi başına liste; `produce` en küçük oran; sipariş, `Conditions`, `highest`, `can_restart`, kayıt ve kontroller girdi başına; `Book` girdi başına | `company.rs`, `market.rs`, `setup.rs`, `month.rs`, `books.rs`, `purchase.rs`, `world.rs`, `report.rs` | M–L | aynı |
| 1.4 | **Katmanlı ay ve mal başına ticaret:** katmanlar tür tablosundan; `trade::settle` mal parametresi alır; `Route.good`; bütçe paylaşımı (tek girdide bütün bütçe); `books` mal başına | `month.rs`, `world.rs`, `trade.rs`, `books.rs`, `report.rs` | L | aynı |
| 1.5 | **Toplum bağı veriden:** besleyen mal → arz ve ihtiyaç; `essentials_rest`/`basket_rest` besleyen mallardan; `yield_from`; `job` alanı (yalnız `general`); başlangıç talebi katmanlardan | `setup.rs`, `world.rs`, `month.rs`, `books.rs` | M | aynı |
| 1.6 | **Rapor biçimi:** `MonthReport.facilities`, tüketim malı başına pazar, mal başına dış satış; sayfa ve rapor programı; `tests/common` erişimcileri tür numarasıyla | `report.rs`, `html.rs`, `bin/company_report.rs`, `firm.rs`, `tests/common/*`, testler | M | aynı (kanonik izle) |
| 1.7 | **JSON şeması:** `goods`, `facilities`, `regions`; `RawRules`, `PlantRules`, `land_bps`, `core_crew`, `input_cost`, `output_per_worker`, `freight` üst düzeyden kalkar; doğrulama (1.6'daki liste); `food.json` güncellenir; fikstürler | `rules.rs`, `scenarios/food.json`, `tests/*`, `src/*/tests.rs`, `bin/company_report.rs` | M | aynı |
| 1.8 | **Adlar:** `FoodRules` → `Rules` (ya da `CompanyRules`), eski sarmalayıcı erişimciler silinir, testler yeni erişimcilere geçer | geniş ama mekanik | S–M | aynı |

Her adımda **ayrıca:** `cargo test` yeşil, kanonik iz 100 geçmişte aynı, `clippy` temiz.
1.1–1.5'te testlerin hiçbiri değişmez (erişimciler korunur); kontrol fonksiyonlarının iç
yapısı değişir. Mutasyon denetimi (her adımda bir iki): türü yanlış tesise yazmak, girdi
miktarını 10.001 yapmak, katman sırasını çevirmek → iz ya da bir test yakalamalı.

### 4.2.1 İlerleme (commit yok; her adımın yaması `target/backup/step1.N.patch`)

- [x] **1.0 Kanonik iz.** `src/trace.rs` (elle yazılmış sabit satır biçimi `etiket n n …`,
  elle FNV-1a 64), `src/bin/company_trace.rs` (`check` / `record` / `dump`), kayıt
  `worlds/trace.json` (50 oyun × {firmalı, `firm_less`} × 500 ay + hızlı küme), normal test
  `tests/trace.rs`. Tam denetim:
  `nice -n 19 cargo run --release -j 6 -p moneywar-companies --bin company-trace -- check`
  (100 geçmiş ≈ 3,2 s). Geliştirme dünyaları: `children` bölgeye eklenir, yaşlıdan düşülür;
  `shift` kullanılmaz. Sadakat: iki çalıştırma aynı; üç bilerek bozma (ortalama maaş
  yuvarlaması 40/100, seviye alıcısı 50/100 hata, ticaret pay yuvarlaması 10/100) iz değişti.
  **Sapmalar:** dosya adı `fingerprint.rs` değil `company_trace.rs`/`trace.rs`; hızlı küme 3
  değil **10 senaryo** × 120 ay, firmalı (debug ≈ 3 s, ucuz).
- [x] **1.1 Tür tablosu.** `src/kinds.rs`: `Kind(u16)` (gıda 0, tarla 1; kura karması
  aynı `number()`), `FacilityType`, `Types` (koddan, `FoodRules`'tan). `Rulebook { common,
  types }`, `of(kind)`; `for_raw` silindi; `Setup.values` tür başına; `Site.outside_costs`
  liste; `firm::Kinds` konum yerine tür. İz 100/100. **Sapmalar:** `Kind` silinmedi, yeni
  tip `Kind::Food`/`Kind::Raw` sabitleriyle kaldı (entegrasyon testleri değişmesin diye;
  1.6'da kalkabilir); `Kind` JSON'da artık sayı. `firm::check` ham tesisini defter
  konumundan değil türünden bulur.
- [x] **1.2 Tek tesis listesi.** `Local { facilities, pay_balance }`, `Local::new` tür
  sırasını ve türe tek tesisi denetler; `of`/`position`. `Opening.desks`, `Midmonth.stages`
  (`Seller`/`Buyer`), `Closing { facilities, materials, region }`; rol `Types`'tan (girdisi
  olmayan = ham tesisi). `setup::conditions` girdinin üreticisini `input` türünden bulur.
  `books::roles`; `firm::split_reports` rapor biçimine çevirir. Yeni `World::facilities`,
  `facility`, `ledgers`, `ledger`; eski erişimciler ince sarmalayıcı. İz 100/100.
- **Mutasyonlar (1.1–1.2, hepsi geri alındı):** `is_raw` tersine, tür tablosu araması ters,
  ham tesisine gıda türü, tesis listesi ters gezilir, başlangıç sırası ters, ay ortası rolü
  bozuk → hepsi 0/100 (motor hatası); dış girdi bedeli yanlış türle → 0/100 (karma farklı).
  Tek alıcılı bölgede alım listesini ters çevirmek eşdeğer mutant (yakalanamaz, beklenen).
- **Sapma (4.2'deki "testler değişmez"):** entegrasyon testleri değişmedi (yalnız yeni test
  eklendi), ama `src/*/tests.rs` fikstürleri `Local`/`Closing`/`Plant` alanlarını doğrudan
  kurduğu için güncellendi (`books`, `firm`, `growth`, `purchase`, `choose`, `setup`,
  `stake`).
- [x] **1.3 Girdi başına ham madde.** `kinds::Input { good, amount_bps }` (`scale` yukarı
  yuvarlar, `allows` aşağı), `FacilityType.inputs: Vec<Input>`; `Plant.materials`,
  `PlantReport.materials`, `Closing.materials` girdi başına liste (ham tesisinde boş). Yeni
  `src/inputs.rs`: `bins` (girdi başına kullanım, kalan, sipariş; eksik yalnız sınırlayan
  girdide), `highest` (3.3 formülü), `restock` (girdi başına stok ve maliyet; fiyat dayanağı
  `dış + Σ miktar_i × maliyet_i`). `market::allowed` (min), `used`, `budgets` (sipariş
  değeriyle; değer sıfırsa eşit; tek girdide bütün para). `setup::plant_conditions`,
  `Setup.material_value(good)`, `purchase::Book.materials`, `books` (girdi başına
  `is_material_kept`, alım = Σ girdi ödemesi), `html`, `trace` girdi başına. İz 100/100.
  Testler: `inputs::tests` (6, elle kurulmuş iki girdili tesis), `kinds` +1,
  `setup::every_input_counts_in_the_conditions`,
  `books::a_false_record_on_the_second_input_is_caught` (gerçek bir ayın kaydına tuz tesisi
  eklenir; 9 bozma). **İz biçimi:** girdisiz tesis tek `materials 0 0 bps bps` satırı yazar
  (eski biçim), girdili tesis girdi başına bir satır; bugün tek girdi → aynı satırlar.
  **Sapma:** `tests/common/mod.rs` ve `tests/trade.rs` yalnız erişimci olarak
  (`materials` → `materials[0]`) değişti; doğrulama mantığı aynı.
- [x] **1.4 Katmanlı ay, mal başına ticaret.** `Types::from_list` (numara = yer; girdi
  tablodaki başka bir tür, türde tek kez, 1–1.000.000 bps; döngüsüz), `layers` (hanelere
  satan 0; diğerleri kullanıcılarının en büyük katmanı + 1), `work_order`; `Types::new`
  artık doğrulanmış tabloyu döndürür. Yeni `src/month/chain.rs`: `trade` her katman `k ≥ 1`
  için önce o katmanın mallarını mal başına `trade::settle(good, …)` ile çözer, sonra o
  katmanın tesislerine satışlarıyla `cook` yaptırır (`Stage::Waiting` → `Buyer`); `stall`
  (satıcı = malın tek üreticisi, alıcılar = malı kullanan tesisler, `Buyer.plant` = tesisin
  bölgedeki sırası, sipariş ve `highest` o girdininki); `deal_of(deals, good, at)` tam bir
  alım ister. `Office::close` artık bütün tesisleri aynı yoldan kapatır (ham tesisi de
  `cook` ile üretmiş olur; girdisi yok); `Closing.exported` mal başına, bölge raporunda
  toplam. `Route.good` eklendi. İz 100/100.
  **Alıcı bağı:** `Deal.plant` ve `Route.plant` = alıcı tesisin bölgedeki sırası;
  `(mal, tesis sırası)` tekildir (bir tesis bir malı en çok bir kez girdi alır, bölgede
  bir türe tek tesis). Kapanışta her tesisin her girdisi `deal_of` ile bulunur ve eşleşen
  sayı bütün alımların sayısına eşit olmalı ("alıcısız alım" yok).
  **İz biçimi:** gönderi satırına mal numarası yalnız `good != Kind::Raw` ise eklenir; bugünkü
  oyunlarda her gönderi tarla malıdır → satırlar ve karmalar aynı.
  **Zamanlama (bugün, doğrulandı):** satıcı ay başındaki stoğundan, ay başı fiyatıyla satar;
  bu ayın üretimi alıcıya en erken gelecek ay gider; alıcı aldığını gelecek ay kullanır.
  Bu yüzden "bir tür girdilerini üreten türlerden sonra çalışır" değil, **önce** çalışır
  (sipariş verir), üreticisi sonra satar (3.11 ile aynı).
  Fikstür: `src/month/chain/tests.rs`, yedi bölgede fırın (un 1 + tuz 0,5), değirmen (tahıl 2
  + tuz 0,2), tuz, tahıl; katmanlar 0 / 1,1 / 2; tuzun iki alıcısı var. 8 test (+2 `kinds`):
  katman sırası, gelecek ay zamanlaması, mal başına tezgâh, iki girdinin iki pazarı,
  malların bağımsızlığı (bir bölgede kıt tahıl / kıt tuz), orantılı kesinti, alıcı sırası.
- **Mutasyonlar (1.3, hepsi geri alındı, yama bayt bayt aynı):** `allowed` yalnız ilk girdi →
  `production_is_limited_by_the_scarcer_input`; ikinci girdinin maliyeti birincinin
  miktarıyla → `each_input_keeps_its_own_stock_and_cost`; `has_materials` herhangi bir girdi
  → `every_input_counts_in_the_conditions`; kıtlık sınırı öbür girdileri unutur →
  `the_bid_cap_leaves_room_for_the_other_inputs`; defterde kullanım = üretim ve alım yalnız
  ilk girdiden → `a_false_record_on_the_second_input_is_caught`; bütçe hep eşit →
  `budgets_follow_order_value`; eksik her girdide → `production_is_limited…`; tahıl miktarı
  10.001 bps → iz 0/100.
- **Mutasyonlar (1.4):** katmanlar ters → 6 zincir testi; `Buyer.plant` bir kaydırılmış →
  `books`/`firm` testleri (12); her mal ilk girdinin siparişiyle (tek havuz) → 7 zincir
  testi; `deal_of` malı unutur → `a_two_input_plant_buys_each_input_from_its_own_market`;
  satıcı başka malın satışıyla üretir → 4 zincir testi; katman `+1`siz → 12 test (döngü
  hatası).
- [x] **1.5 Toplum bağı veriden.** `FacilityType` yeni alanlar: `feeds: Option<Feed>`
  (malın beslediği arz; `Feed::supply()` → `Supply`, `Feed::need()` → `Need`),
  `yield_from: Option<Feed>` (hasat bağı), `job: JobKind`, `start: Start { size_bps,
  own_input_bps }` (eski `PlantRules`; tarlada `Start::FULL`). `Types::check_links`:
  arz besleyen mal tüketim malıdır, her arzı en çok bir mal besler, hasat bağı yalnız
  girdisiz türde, iş türü yalnız `general`, başlangıç sınırları. `setup::start_demands`
  (3.12: tüketim malı kendi ihtiyacından, diğerleri kullananların talebi × miktar) ve
  `start_local` zincir boyunca (en derin katman önce; tek `open_plant`, `open_raw` silindi);
  `essentials_rest`/`basket_rest` yalnız besleyen malların başlangıç fiyatı düşülerek;
  `conditions` sepete besleyen malların tesis fiyatını ekler, hasadı `yield_from`'dan
  (`harvest`) alır; `connect` yalnız beslenen arzı yazar, genel işleri `job == general`
  tesislerden toplar. `make_food` → `Office::serve_households` (`household_sale`: talep =
  beslenen ihtiyaç × `essentials_bps`, arz beslemeyen tüketim malında sıfır), tüketim
  tesisi başına `MarketReport` (`Midmonth.markets`, `Closing.markets`); `books::is_sale_real`
  ve `is_market_right` tüketim malı başına. `Opening.food`/`price` ve `month::only` silindi.
  İz 100/100.
  **Kararlar:** 1. aşamada yalnız `feeds: food` kabul edilir; ısınma (kişi başı bedel
  `cold_bps` ile, 3.4) ve konut (stok modeli) doğrulamada reddedilir, kod `Feed` üzerinden
  geneldir. Arz beslemeyen tüketim malı **kabul edilir**: hane alıcısı yoktur (ihtiyaç,
  talep, satış sıfır), sepete ve temel ihtiyaca girmez, toplumun o arzı senaryodan gelir.
  Hiçbir mal beslemiyorsa temel ihtiyaç ve sepet bütünüyle senaryonundur. Malzeme değeri
  (`material_values`) artık tesisin açılış fiyatı (bugün tarlada aynı; gıdada hiç
  okunmaz).
  **Köprü (1.6'da kalkar):** `RegionReport.market` = ilk tüketim tesisinin pazarı;
  `is_market_right` bunu da denetler.
  Testler (+6): `kinds::society_links_come_from_the_table` (8 ret), zincir fikstüründe
  `only_a_good_that_feeds_a_supply_has_household_buyers`,
  `only_fed_supplies_are_replaced_in_the_society_input`, `two_goods_cannot_feed_one_supply`;
  `setup::start_demand_flows_down_the_chain`, `only_fed_goods_are_taken_out_of_the_essentials`
  (dört türlü fırın zinciri baseline'da kurulur), `the_harvest_follows_its_linked_supply`.
  `books` testlerindeki pazar bozmaları `Closing.markets`'e yazılır.
- **Mutasyonlar (1.5, hepsi geri alındı, dosya bayt bayt aynı):** gıda arzı → konut ihtiyacı
  → iz 0/100 + 15 test; iş türü denetimi kapalı → `society_links_come_from_the_table`; iki mal
  bir arzı besleyebilir → `two_goods_cannot_feed_one_supply`; `connect` beslemeyen tesisin
  stoğunu da yazar → iz 0/100 + `only_fed_supplies_…`; temel ihtiyaçtan her tüketim malı
  düşülür → `only_fed_goods_…`; başlangıç talebi girdi miktarını unutur →
  `start_demand_flows_down_the_chain`; beslemeyen mala gıda ihtiyacı → `only_a_good_…`.
- [x] **1.6 Rapor biçimi.** `MonthReport.facilities: [Vec<FacilityReport>; 7]` (tür,
  şirket kaydı, girdi başına `MaterialsReport`; tesis sırasıyla); `MonthReport.plants`,
  `.raw` ve `PlantReport` silindi. `RegionReport.markets: Vec<MarketReport>` (hanelere satan
  tesis başına, `MarketReport.good`) ve `RegionReport.exported: Vec<u64>` (mal başına);
  `Closing` bunları ayrıca taşımaz, `books` bölge kaydından okur, `is_market_right` pazarın
  malını da denetler; `RegionReport.market` köprüsü kalktı. `FirmReport.raw_levels` →
  `type_levels: Vec<u32>` (tür numarasıyla; plandaki `levels_by_type` adı yerine), `firm::check`
  tür başına seviyeleri defterden yeniden kurar. `firm::split_reports` → `join_reports`
  (türler firma işlerinden önceki tesislerden). `World::plants/raw/raw_company/holdings/
  raw_holdings` kütüphaneden silindi (plan bunu 1.8'e koymuştu); testler `tests/common`'daki
  `Shipped` özelliğiyle (`food_plant`, `raw_plant`, `food_ledgers`, `raw_ledger`; hepsi
  `World::facility`/`ledger` üzerinden) ve `kind_reports`, `region_market`, `exported`
  yardımcılarıyla okur. Sayfa (`html.rs`) tesis listesinden: hanelere satan tesisler
  pazarı olanlar, ham tesisler girdisizler; sahiplik tablosu ve son ay tablosu tesis
  başına satır, iş sayıları tür başına. İz okuyucusu (`trace.rs`) kayıtlı biçimi korur:
  önce girdili tesisler `food_report`, sonra girdisizler `raw_report`; dış satış toplamı;
  pazar başına bir `market` satırı; firmada girdisiz türlerin seviyeleri toplamı. İz 100/100.
  Test (+1): `world::the_month_report_lists_every_facility_by_kind`.
- **Mutasyonlar (1.6, hepsi geri alındı, dosya bayt bayt aynı):** pazarın malı ham madde →
  iz 0/100 + `books` testleri (`every_book_catches_a_false_record` …); firma seviyeleri hep
  0. türe → `firm_money_adds_food_and_raw_levels` + `the_month_report_lists_…`; iz
  okuyucusu girdili türleri ham sayar → iz 50/100 (firmalı oyunların hepsi); rapordaki tür
  hep gıda → `the_month_report_lists_every_facility_by_kind`; dış satış hep 0. mala →
  `every_shipment_must_be_right_on_its_own` + `the_month_report_lists_…`.
- [x] **1.7 JSON şeması.** `FoodRules` artık `goods`, `facilities`, `regions` (+ `trade`,
  `firms` ve ~40 ortak sayı, en üst düzeyde) okur; `output_per_worker`, `input_cost`, `raw`
  (`RawRules`), `land_bps`, `plant` (`PlantRules`), `core_crew` ve `trade.freight` kalktı.
  Yeni `src/catalog.rs`: şema türleri (`GoodRules { id, name, trade: "local" | { freight },
  feeds: { supply } }`, `FacilityRules { id, name, output, inputs: [{ good, amount_bps }],
  output_per_worker, outside_cost, job, core_crew, resource, yield_from, start: { size_bps,
  own_input_bps }, orders: { spare_bps, speed_bps } }`, `regions.<bölge>.<kaynak>.yield_bps`)
  ve `facility_types` (tür tablosu verisi). `FacilityType` kaynağın bölge verimini
  (`land_bps`), sipariş kuralını (`orders`) ve malın taşınma ücretini (`freight`) taşır.
  Türün bölgedeki kuralları yeni `kinds::TypeRules` (ortak kurallar + verim, dış girdi,
  çekirdek kadro, sipariş; `Deref<Target = FoodRules>`); verimi ya da kadroyu okuyan
  fonksiyonlar bunu alır, `Rulebook::of` bunu verir. Taşıma mal başına
  (`Simulation.freights: Vec<Freights>`; yerel malda yol yok), `books` yolun malının
  ücretine bakar. `food.json` yeni şemada, bugünkü sayılarla; iz 100/100.
  Doğrulama (`catalog`, her ret ayrı test, 25 test): 1–64 tür; mal ve tesis adları tekil;
  bölge adları bilinir ve yedisi de vardır; bölgedeki her kaynağı bir tür kullanır; her
  malı tam bir tür üretir; çıktı ve girdiler bilinen mallar; hanelere satılan mal yerel;
  verim, dış girdi, kadro, taşıma, sipariş ve kaynak verimi sınırları; girdili türde
  sipariş zorunlu, girdisizde yasak; kaynak yalnız girdisiz türde ve her bölgede; döngü,
  miktar ve besleme (`Types::from_list`, gerçek veriden); JSON biçimi katı (bilinmeyen alan,
  yanlış `trade`). Yardımcılar (`FoodRules::with_core_crew`, `with_land`, `with_type`;
  testlerde `common::edit`, `with_freight`, `freight`, `land`, `facility`;
  `TypeRules::shipped/of/with_common`). Çevirici yazılmadı.
  **Plandan farklar:** `methods` yerine tek `inputs` listesi (bugün hepsi tek yöntemli);
  malda `kind` yok (zincirden çıkar); `yield_from` arzın adıyla (`"food"`); `start` iki
  türde de yazılır; `level_bps` ve `place_cost_wages` ortak kalır (görev metni bunları tür
  alanı sayıyordu, plan ortak bırakıyor; plana uyuldu). Testlerde ortak kuralları
  değiştiren fikstürler aynen kaldı.
- **Mutasyonlar (1.7, hepsi geri alındı, dosya bayt bayt aynı):** tahıl taşınmaz
  (`freight: None`) → iz 32/100 + `the_shipped_tables_are_valid` + 3 test; hanelere satılan
  mal taşınabilir → `a_household_good_is_local`; sipariş yedeği sınırı 13 ay →
  `orders_have_limits`; tür kuralları siparişi unutur → iz 0/100 + `each_type_gets_its_own_rule_copy`
  + 2 test; `with_land` verimi yok sayar → `each_type_gets_…` + 2 `books` testi.
- [x] **1.8 Adlar.** `FoodRules` → `CompanyRules` (`Rules` adı `growth` ve `purchase`'ta
  yerel tür takma adı olarak kullanıldığı için); `Kind::Food`/`Kind::Raw` (eski enum adları,
  `non_upper_case_globals` istisnasıyla) → `Kind::FOOD`/`Kind::RAW` ("gönderilen oyunun
  türleri"; üretim kodunda yalnız iz okuyucusu kullanır). İnce sarmalayıcı erişimciler 1.6'da
  silinmişti; ölü kod bulunmadı (`dead_code` istisnası yok). `rules.rs` başlığı. Tarih
  bölümleri ve tarihli planlar (`company-plan.md`) değişmedi. İz 100/100.
- **Mutasyonlar (1.8, hepsi geri alındı):** `with_type` başka türleri değiştirir →
  `bad_rules_are_rejected` + `books_balance_for_random_events_and_rules`; `with_core_crew`
  bir fazla → 2 `materials` testi; `Kind::RAW` 2 → iz 32/100 + 4 test.
- **Modülerlik denemesi** (`tests/modular.rs`, `food.json`'a dokunmadan): altı tür yalnız
  JSON'la — fırın (un 0,8 + tuz 0,05; gıda arzını besler), değirmen (tahıl 1,25), tarla,
  tuzla (bölge kaynağı `salt`), kömür ocağı (`coal`), yakıt tesisi (kömür 1,5; arz
  beslemez). 120 ay, yedi bölge, kodun aylık defter denetimi ve testin bağımsız mal/kasa
  hesabı her ay tutar; un, tahıl ve tuz bölgeler arasında taşınır. Yakıtın hane alıcısı
  yoktur, bu yüzden kömür zinciri boş kalır (üretim 0): ısınmayı beslemek 2. aşamanın işi.

### 4.3 Değişmesi gereken test fikstürleri

- **1.6:** `tests/common/mod.rs:77-99` (`plants`, `food`, `materials`, `raw`), 221-235
  (`facilities`, `facility_reports`), `check_books` ve yardımcıları (153-459);
  `guarantees.rs:20` (`COMPANIES`); `tests/firms.rs:170` (`kind_at`) ve `deal.kind`
  karşılaştırmaları; `html.rs:393-411` testi.
- **1.7:** `FoodRules { … }` yapı güncellemesiyle kurulan **47** fikstür (`grep`; `src` testleri
  dahil). Çoğu ortak kuralı değiştirir ve dokunulmaz. Değişenler: `core_crew`
  (`tests/common/mod.rs:24`, `market.rs:243-248`, 4 yer), `land_bps` (6 yer:
  `tests/common/mod.rs:144`, `tests/materials.rs:106-109`, `tests/trade.rs:337-344`,
  `tests/rules.rs:207` ve 348-354, `company_report.rs:82-90`), `raw: RawRules` (2 yer),
  `output_per_worker` / `input_cost` (5 + 4 yer). Öneri: `tests/common`'a
  `with_core_crew(rules, tür, n)`, `with_land(rules, [..; 7])`, `with_type(rules, tür,
  |t| …)` yardımcıları; fikstürler bunlarla bir satır kalır.
- **`bad_rules_are_rejected`** (`tests/rules.rs:187`) yeni doğrulamaları da dener: döngülü
  zincir, iki üreticili mal, olmayan girdi, eksik bölge, `land` 0.

### 4.4 Sıra B (dıştan içe) ve seçim

**B:** 1.0 → JSON şeması (1.7) önce, bugünkü `FoodRules`'u kuran bir **çevirici**le → sonra
1.1–1.6 → çevirici silinir.

- B'nin artısı: veri biçimi erkenden görünür, kullanıcı onaylar.
- B'nin eksisi: 47 fikstür iki kez değişir (önce yeni şemaya, sonra iç adlara); çevirici
  atılacak koddur; şema, iç yapının ihtiyaçları (girdi başına sipariş kuralı, yöntemler)
  görülmeden donar.

**Öneri: A.** Her adım küçük ve izle doğrulanır; testler 1.6'ya kadar değişmez; şema en son,
iç yapı belliyken yazılır. Şemanın taslağı bu belgede (1.6) olduğu için kullanıcı onu şimdi
de görebilir.

A'nın içinde gerçek bir seçim daha var: **1.3 (girdi listesi) ile 1.4 (katmanlı ay)**.
1.4 önce yapılırsa ticaret mal parametresi alırken tek girdili yapıyla çalışır; 1.3 önce
yapılırsa bütçe paylaşımı ve `highest` ticarete girmeden yazılır. Öneri: 1.3 önce (daha
küçük, çok dosyaya yayılır ama mekanik); 1.4 en büyük ve en riskli adım olduğu için
bağımlılıkları bitmiş olsun.

### 4.5 2. aşama: kömür → ısınma (mekanizma; gönderilmedi)

Amaç: ısınmayı besleyen bir zincir **yalnız veriyle** eklenebilsin; gönderilen oyun
(`scenarios/food.json`) değişmez, kanonik iz yeniden kaydedilmeden 100/100 kalır. Isınmanın
gönderilip gönderilmeyeceği ve sayıları kullanıcı kararıdır. Commit yok; her parçanın yaması
`target/backup/step2.N.patch` (+ `step2.N-untracked.tgz`).

**Kararlar** (belirsiz yerde Victoria 3'e ve bugünkü gıdaya en yakın olan seçildi):

1. **Isınma kabul, konut değil.** `feeds: { supply: "heating" }` kabul edilir;
   `housing` "stok modeli 3. aşamada" diye reddedilir (`kinds::check_links`).
2. **Talep zaten genel.** Hane talebi = beslenen arzın toplum ihtiyacı × `essentials_bps`
   (`month::household_sale`); ısınmada toplumun ihtiyacı ⌈burada olan × `cold_bps` /
   10.000⌉'dir (`needs.rs:177`), kişi başı bir birim değil. Victoria 3: nüfus malı
   ihtiyacına ve parasına göre alır. Kod değişmedi; test bunu her ay doğrular.
3. **Para tarafı gıdanın genellemesi.** Malın kişi başı ihtiyacı
   `Feed::per_person_bps(cold)`: gıda ve konut 10.000, ısınma bölgenin `cold_bps`'i.
   Temel ihtiyaç ve sepetteki kişi başı bedeli = fiyat × kişi başı ihtiyaç / 10.000
   (`setup::per_person`). Başlangıçta bütün tesisin fiyatıyla `essentials_rest` ve
   `basket_rest`'ten düşülür (başlangıçta bedel yine birebir senaryodur), her ay tesisin
   fiyatı ve o ayın `cold_bps`'iyle geri eklenir. Gıdada çarpan 10.000 olduğundan sonuç
   bit bit aynı; gıda ve ısınma **aynı koddan** geçer. Hanelerin örtük ödemesi
   (satış × fiyat) ile temel ihtiyaçtaki tutar aynı sayıdır; hiçbir şey iki kez ödenmez.
4. **Pay veridir: `feeds.essentials_bps`** (malda, isteğe bağlı). Anlamı: **bir birimin**
   başlangıç fiyatı, bölgenin temel ihtiyaç bedelinin payı; bir birim bir kişinin tam
   ihtiyacıdır (ısınmada tam soğukta, `cold_bps` 10.000). Bir bölgede ısınmanın temel
   ihtiyaçtaki payı böylece `essentials_bps × cold_bps / 10.000` olur: soğuk bölge daha
   çok harcar, birim fiyat soğukluğa bağlı değildir (Victoria 3: malın bir fiyatı var,
   tüketilen miktar ihtiyaçtan). Pay verilince tesisin **dış girdi bedeli** o bölgede
   paydan kurulur (`setup::calibrate`): bütün tesisin başlangıç fiyatı (`found`, normal
   kâr payıyla birim maliyet) `pay × temel ihtiyaç`'ı aşmayan en büyük bedel; sonuç bölgenin
   `TypeRules.input_cost`'una yazılır (`start_local` ayarlanmış `Rulebook` döndürür) ve
   ondan sonra her şey (aylık dış bedel endeksi, fiyat, firma verimi) bugünkü gibi işler.
   Dış girdi zaten "modellenmeyen her şey"dir (3.9). Verideki `outside_cost` o türde
   kullanılmaz. Pay yoksa fiyat maliyetten çıkar (bugünkü gıda; gönderilen gıdanın payı yok).
   **Reddedilen seçenek:** temel ihtiyaçtaki ısınma tutarını `pay × bedel × fiyat/başlangıç
   fiyatı` diye ayrı tutmak: aynı şey için iki sayı olur, firmanın geliri hanenin
   harcamasından kopar ve pay oyunda neredeyse etkisiz kalır.
5. **Doğrulama.** Kurallarda (`kinds::check_links`): pay yalnız arz besleyen malda,
   1–10.000 bps; bütün payların toplamı ≤ 10.000 (tam soğukta bile temel ihtiyacı aşmasın).
   Başlangıçta, bölge başına: pay tesisin kendi işçilik + girdi maliyetine yetmiyorsa
   `InvalidStart` ("temel ihtiyaçtaki pay, tesisin kendi maliyetine yetmiyor"); besleyen
   malların kişi başı toplamı temel ihtiyaçtan büyükse bugünkü `InvalidStart`.
6. **Arz beslenmiyorsa senaryonun kalır.** `connect` yalnız beslenen arzı yazar (1.5'ten);
   ısınmayı besleyen tür yoksa senaryonun ısınma arzı birebir aynı kalır (iz bunun kanıtı).
7. **Adlar veriden.** Yeni `Names` (`CompanyRules::names()`: tesis ve mal adı, tür
   numarasıyla); `Kind::name()` silindi. `Section.names` alanı; sayfada sahiplik ve son ay
   tablolarının satırları, iş özetleri ve **hanelere satan her tür için ayrı grafikler**
   ("Ay başı ⟨mal⟩ stoğu / ihtiyaç", "⟨tesis⟩: işler" …) veriden. Ham mal grafikleri
   ("ham madde") bütün girdisiz türlerin toplamıdır ve başlık genel kaldı; sayfanın giriş
   metni gönderilen oyunu anlatır. İz okuyucusunun satır biçimi değişmedi.

**Adımlar**

- [x] **2.1 Isınma ve pay verisi.** `FeedRules.essentials_bps`, `FacilityType.essentials_bps`;
  `check_links` ısınmayı kabul eder, konutu ve pay sınırlarını reddeder. Testler:
  `kinds::heating_is_fed_and_shares_are_checked` (5 ret), `catalog::housing_is_not_fed_yet`,
  `catalog::a_heating_share_comes_from_the_data`; `society_links_come_from_the_table`
  ısınmayı artık kabul eder. İz 100/100.
- [x] **2.2 Para tarafı.** `Feed::per_person_bps`, `setup::per_person`, `setup::calibrate`;
  `start_local` → `(Setup, Local, Rulebook)`; `Setup::conditions` kişi başı ihtiyaçla.
  Testler (`setup`): `each_fed_good_costs_its_need_per_person`,
  `heating_is_taken_out_of_the_essentials_by_cold`,
  `a_share_sets_the_start_price_through_the_outside_cost`,
  `the_monthly_essentials_add_every_fed_good_by_its_need`. İz 100/100.
- [x] **2.3 Adlar.** `catalog::Names`, `html` (tablolar, tür başına grafikler),
  `bin/company_report.rs`. Testler: `html::names_come_from_the_data`, sahiplik testi veri
  adlarıyla (`gıda tesisi`, `tarla`). İz 100/100.
- [x] **2.4 Veriyle senaryo** (`tests/heating.rs`, `food.json`'a dokunmadan; gönderilen
  ortak kurallar + gıda, tarla, yakıt deposu (kömür 1, işçi başına 150, çekirdek 2, pay
  2.500), kömür ocağı (bölge kaynağı `coal`, 120/işçi, dış 100, çekirdek 2)).
  `heating_runs_from_data_alone`: away, 120 ay, yedi bölge; kodun aylık defteri ve testin
  bağımsız mal/kasa hesabı her ay tutar; toplumun ısınma arzı = yakıtın ay başı stoğu;
  ısınma ihtiyacı = ⌈gıda ihtiyacı × `cold_bps`⌉, talep = ihtiyaç × `essentials_bps`; yakıt
  üretilir ve satılır (120 ayda ~3,9 milyon birim), kömür kullanılır ve taşınır; kişi başı
  yakıt soğukluk sırasıyla artar (soğukluk 2.000 → 1.934 bps … 9.000 → 8.584 bps); en düşük
  karşılama yakıtta %141, gıdada %141. `food_is_not_broken_by_heating`: baseline ve away'de
  ortalama gıda fiyatı yalnız gıdalı oyunla aynı (1.170 / 1.170, 1.163 / 1.163), en düşük gıda
  stoğu %145 / %145 ve %141 / %142. İz 100/100.
- [x] **2.5 Deney** (aşağıda; kod depoda değil, oturumun karalama klasöründe ayrı bir Cargo
  projesi: `trace::games()` ile aynı 50 oyun).

**Test sayısı:** 273 → 282 (+9: `kinds` 1, `catalog` 1 (ayrıca `only_food_is_fed_in_stage_one`
→ `housing_is_not_fed_yet` oldu), `setup` 4, `html` 1, `tests/heating.rs` 2). `ignore` yok.

**Mutasyonlar (hepsi geri alındı, dosya bayt bayt aynı):**
- 2.1: konut reddi kapalı → `housing_is_not_fed_yet` + `society_links_come_from_the_table`;
  pay toplamı sınırı 2 kat → `heating_is_fed_and_shares_are_checked`; beslemeyen malda pay
  serbest → aynı test; katalog payı okumaz → `a_heating_share_comes_from_the_data` + 3 test.
- 2.2: ısınma kişi başı bir birim → 3 `setup` testi; aylık bedel ihtiyacı unutur →
  `the_monthly_essentials_add_…`; pay yok sayılır → `a_share_sets_the_start_price_…`; ayar 3
  kuruş aşar → aynı test; başlangıç düşümü soğukluğu unutur → `heating_is_taken_out_…`.
- 2.3: tesis adı yerine mal adı → `names_come_from_the_data` + sahiplik testi; mal adı
  yerine tesis adı → `names_come_from_the_data`; sahiplik satırı hep 0. türün adı → sahiplik
  testi; grafik başlığı sabit "gıda" → `names_come_from_the_data`.
- 2.4: `connect` yalnız gıdayı yazar → iki `heating` testi (defter hatası); hane talebi
  ısınmada gıda ihtiyacıyla → iki test; ısınma talebi paraya bakmaz →
  `heating_runs_from_data_alone`.
- Not: ilk deneme turunda karalama klasöründeki yedek yolu bir klasördü; bozmalar üst üste
  bindi ve elle geri alındı, sonra 2.1'in bozmaları tek tek yeniden yapıldı.

**Deney** (2.5). 50 oyun (10 senaryo + 40 geliştirme dünyası, tohum 47) × 500 ay, firmalı
gönderilen kurallar. "Bugün" = gönderilen gıda + tahıl. Adaylar = aynı kurallar + yakıt
deposu ve kömür ocağı (2.4'teki sayılar), **kömür her bölgede eşit** (`yield_bps` 10.000).
Ölçümler 24. aydan sonra; fark bugünküyle aynı oyunda.

Pay adayları (baseline: temel ihtiyaç 24 TL, gıda ~11,63 TL, `cold_bps` 5.000; pay tam
soğukta olduğu için bölgedeki payı ×`cold`/10.000):
- **1.600 — refah ağırlığı:** toplum ısınmaya gıdanın 500/3.000'ini veriyor; gıdanın
  temel ihtiyaçtaki payı ~%48 → ısınma ~%8 (baseline soğukluğunda) → tam soğukta 1.600.
- **2.600 — planın örneği (6.3.2):** gıda dışı temel ihtiyacın %25'i (12,37 × 0,25 =
  3,09 TL = %12,9, baseline soğukluğunda) → tam soğukta ~2.600.
- **4.800 — birim eşitliği:** bir ısınma birimi bir gıda birimi kadar (11,63 / 24 = %48,5).

| | bugün | pay 1.600 | pay 2.600 | pay 4.800 |
|---|---|---|---|---|
| Başlangıç hatası | 0 | 0 | 0 | 0 |
| En düşük gıda stoğu (min / medyan, bps) | 12.509 / 13.738 | 12.473 / 13.726 | 12.473 / 13.734 | 12.550 / 13.739 |
| Gıda fiyatı, bugüne göre (oyun ort.; min…max) | — | 0 (−8…+24 bps) | 0 (−8…+24) | 0 (−8…+24) |
| Temel ihtiyaç bedeli, bugüne göre (ort.; max) | — | +10 bps; +40 | +10; +40 | +12; +44 |
| Isınma karşılaması, bölge-ay (min / medyan) | — | %89,0 / %145,3 | %89,0 / %145,3 | %89,0 / %145,3 |
| 3 ay üst üste <%95 olan dönem | — | 4 | 5 | 9 |
| Dış parayla kurtarma (tesis-ay) | 0 | 0 | 0 | 0 |
| Bağımsızların <%5'e indiği ay (medyan; min–max) | 248 (230–293) | 456 (387–493) | 454 (370–487) | 428 (360–495) |
| … hiç inmeyen oyun | 10 | 30 | 30 | 26 |
| Son 120 ay: satın alma / kurdurma (iş, 50 oyun) | 2 / 27 | 5.791 / 81 | 5.822 / 74 | 5.294 / 77 |
| Son 120 ay: satın almaya / kurdurmaya (milyon TL) | 0,03 / 0,33 | 78,5 / 0,57 | 66,8 / 0,53 | 50,4 / 0,59 |
| Son 120 ay: sahibine giden (milyon TL) | 523 | 217 | 403 | 679 |
| Firma kasası toplamı, 380. → 500. ay (milyon TL) | 528 → 636 | 220 → 571 | 436 → 704 | 654 → 834 |
| 500. ayda seviye (yakıt deposu) | 30.020 (0) | 61.908 (14.227) | 61.865 (14.228) | 61.862 (14.228) |

Okuma (sayı ayarlanmadı):
- **Gıda bozulmuyor:** en düşük gıda stoğu ve gıda fiyatı bugünküyle %0,3 içinde; temel
  ihtiyaç bedeli ortalamada %0,1 değişiyor (ölçüt ≤%2).
- **Isınma çoğunlukla yeterli**, ama **yalnız aging dünyalarında** (aging + dev-00…03-aging),
  ~414. aydan sonra bölge-ay %89–95'e iniyor. Sebep para ya da kömür değil, **işçi**: aging
  Marmara'da yakıt deposu 30–42 işten 25'ini dolduruyor ("NoWorkers"/"Hiring", işsizlik
  ~%6), kömür stoğu yeterli, eksik yok. Küçük tesisin işçi bulma hızı bugünkü kadro
  kuralından (`move_bps`); 2. aşamanın ölçütü ("sakin senaryolarda ≥%95") aging'de geçmiyor.
- **Pay miktarı değiştirmiyor, parayı değiştiriyor:** yakıt seviyeleri üç adayda aynı
  (talep ihtiyaçtan); pay büyüdükçe birim fiyat ve dış girdi büyüyor, sahibine giden para
  ve firma kasası büyüyor, satın almaya harcanan azalıyor.
- **Firmaların işi uzuyor:** zincir iki tesis türü ve ~31.800 seviye ekliyor; bağımsızların
  %5'in altına inmesi 248. aydan ~430–456. aya kayıyor, 26–30 oyunda 500 ayda hiç inmiyor.
  Son 120 ayda bugün firmalar neredeyse hiç iş yapmıyor (2 satın alma); ısınmayla ~5.300–5.800
  satın alma var. Kurdurma her durumda az (27 → ~75–80). Yani "firmanın işsiz parası"
  sorunu yalnız ertelenir: kasa yine büyüyor (380 → 500. ayda +108 … +351 milyon TL).

**Göndermek için (yalnız veri, kod yok).** `scenarios/food.json`'da `goods` listesinin
sonuna iki mal, `facilities` listesinin **sonuna** iki tür (gıda 0 ve tarla 1 yerinde
kalmalı; kura numarası), her bölgeye `coal` kaynağı. Sayılar deneydekilerdir; pay
kullanıcının seçimidir. Bu, kanonik izi değiştirir (yeniden kayıt gerekir).

```json
{ "id": "heating_fuel", "name": "ısınma yakıtı", "trade": "local",
  "feeds": { "supply": "heating", "essentials_bps": 2600 } },
{ "id": "coal", "name": "kömür", "trade": { "freight": 40 } }
```
```json
{ "id": "fuel_plant", "name": "yakıt deposu", "output": "heating_fuel",
  "inputs": [ { "good": "coal", "amount_bps": 10000 } ],
  "output_per_worker": 150, "outside_cost": 0, "job": "general", "core_crew": 2,
  "start": { "size_bps": 10000, "own_input_bps": 10000 },
  "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
{ "id": "coal_mine", "name": "kömür ocağı", "output": "coal",
  "output_per_worker": 120, "outside_cost": 100, "job": "general", "core_crew": 2,
  "resource": "coal", "start": { "size_bps": 10000, "own_input_bps": 10000 } }
```
```json
"marmara": { "grain": { "yield_bps": 10000 }, "coal": { "yield_bps": 10000 } }
```
(yedi bölgenin her birine `coal`; bölge bölge kömür verimi de kullanıcı kararıdır, 6.3.7.)
`outside_cost` pay verilen türde okunmaz ama şemada zorunludur.

**Sonraki aşama için kod gerektirenler** (çelik, çimento, kereste → konut):
- **Konut stoğu** (3.4): `Feed::Housing` hâlâ reddedilir. Gerekenler: şirket tarafında konut
  stoğu, eskime, örtük konut alıcısı (sipariş = eskime + hedef farkı, bütçe = temel
  ihtiyaçtaki konut payı), `supplies[Housing] = stok`; konut arzı göçün ve gelen işçinin
  odası olduğu için (`step.rs:230-234`, `migration.rs:276`) senaryonun konut büyümesi
  kapanmalı. Bugünkü "arz = ay başı stok, talep = ihtiyaç × para" akış modeli konuta
  uymaz. Kişi başı ihtiyaç (`per_person_bps`) konutta 10.000 olarak hazır.
- **İş türü havuzları** (3.6): çelik teknik iş ister; `check_links` yalnız `general` kabul
  ediyor, `staff.rs` tek havuz.
- **Kaynak tavanı / kaynaksız bölge** (3.7): kaynak hâlâ her bölgede zorunlu çarpan.
- **Küçük tesisin işçi bulması:** aging dünyalarında yakıt deposu işçi bulamıyor (deney);
  daha çok küçük tür eklendikçe büyüyebilir.
- **Firma işsiz parası:** zincir eklemek ertelemekten öteye geçmedi (deney).
- Sayfa: ham mal grafikleri tek toplam; giriş metni gıdayı anlatıyor.

#### Yaşlanan dünyada ısınma: teşhis

**Durum: teşhis; aşağıdaki düzeltmelerin hiçbiri crate'e uygulanmadı.** Deney kodu ve
denenen kopyalar oturumun karalama klasöründe (`s2/exp`, `s2/fixes/*`); pay 2.600, 50 oyun
× 500 ay. Sayılar `aging`, Marmara (yedi bölge aynı) içindir; dev-00…03-aging aynı biçimde.

**Mekanizma (ölçüldü).** Yakıt deposu işçiyi kaybetmiyor, **geri alamıyor**; sebebi maaş
priminin sıfıra inmesi ve sıfır primde tesisin "diğer işler" kadar dolabilmesi.

1. *Bölgenin genel iş piyasası.* Yaşlanan dünyada işgücü azalır ama diğer genel işler
   senaryodan sabit oranla gelir (`setup.rs:502`): diğer işler 1.267 yer, dolu olan 40. ayda
   %96, 200. ayda %87, 300. ayda %72, 400. ayda %60, 500. ayda %54. Ayda ~16 kişi işe giriyor
   ve sınırı **boş iş değil arama hızı** (toplumun `SearchSpeed` sınırı; ~166 uygun işsiz,
   ~580 boş iş). İşsizlik %6 olsa da işsizler ayda ancak bu hızla iş bulur.
2. *Paylaşım.* Kalanlar eski paylarıyla bölünür (`staff.rs:141`), yani her taraf bölgenin
   ayrılma oranı kadar kaybeder: ~17,8 ayrılma / ~1.270 genel işçi ≈ ayda %1,4; 28 kişilik
   depo ayda ~0,39 kişi. Yeni girenler **boş iş × maaş²** ile bölünür (`staff.rs:108,170`):
   diğer işlerin ~500 boş yeri karşısında 2–14 boş yeri olan primsiz depo ayda 0,06–0,4 kişi
   alır. Diğer işlerden geçiş yalnız primle olur ve tesisin büyüklüğüne bakmaz
   (`staff.rs:159`): 760 × prim × %1; primsiz 0, 200 bps'de 0,15, 1.000 bps'de 0,76 kişi/ay.
   Sonuç: primsiz bir tesis, kaybettiğini yalnız diğer işler kadar geri alır; doluluğu
   diğer işlerin doluluğuna (%54–60) doğru kayar. Depoya ~500 bps yetiyor.
3. *Maaş kuralı.* İşlerin ≥%90'ı 12 ay doluysa prim 200 bps iner, sonra her 6 ayda bir
   (`pay.rs:137`); <%85 üç ay sürerse 200 bps artar, sonra üç ayda bir (`pay.rs:142,154`).
   Prim değişikliğinin kadroya etkisi aylarca sürer (ayda %1,4), kural ise 6 ayda bir indirir:
   depo eski kanıtla 0'a kadar iner. Aging'de depo primi 0 ile 1.200 arasında ~80 aylık
   dalgalarla gidip geliyor; 476 ayın 223'ünde 0. Artırmayı engelleyen bir şey yok (hiç
   `NotProfitable`/`PriceTooLow`/`ShortOfCash` yok); yalnız yavaş.
4. *Bozulma (402–415. ay).* 402'de prim 200 → 0 (28/30 = %93, "dolu"). Kadro 28 → 27 (402)
   → 26 (405) → 25 (409); üretim 3.776 → 3.450, talep ~3.750. Plan işleri 30 → 42'ye açıyor
   ama primsiz yeni işler 580 boş işin içinde ayda ~0,3 kişi getiriyor. İlk artış 411'de
   (200), 1.000'e 423'te varıyor. Stok tamponu (~1,5 aylık talep) 5.761'den 3.600'e iniyor:
   karşılama %149 → %94,7 (415. ay), en düşük %89.
5. *Neden aging, neden ~414. ay.* Baseline'da diğer işler hep ~%96 dolu ve işe giriş
   `FillSpeed` sınırlı; depo primi hep 0 ve 35/37 dolu, sorun yok. Aging'de sıfır primin
   denge doluluğu diğer işlerle birlikte düşüyor; önceki dalgalar (ör. 340. ay, %117) eşiği
   geçmedi, ~414'ten sonra geçiyor.

**Dışlananlar.** İşe alım sırası değil (paylaşım sıradan bağımsız; testle güvenceli). Tesis
başına işe alım hızı sınırı değil (sınır bölgenin arama hızı). Maaşın artamaması değil
(artıyor, yavaş). Planın gecikmesi ana sebep değil (işler hızla açılıyor; primsiz boş iş
çekmiyor). Küsurat değil (kesirler birikiyor), ama küçük kadroda bir işçi üretimin %3,6'sı
ve %85–%90 bandı 1,5 işçi.

**Gıda neden etkilenmiyor.** Büyüklükten, iki yoldan: (a) bir işçi gıda üretiminin ~%0,35'i;
(b) gıdanın ayrılması ayda ~4 kişi, geçiş ise büyüklüğe bakmadığından gıdaya ~3.400 bps
gerekir; 200 bps'lik bir adım onun için küçük, sıfıra hiç yaklaşmıyor. Küçük tesisin gereken
primi bir–iki adım, kural onu sıfıra itiyor ve sıfırda geçiş tamamen kesiliyor. **Çelik,
çimento, dokuma gibi her küçük tür** işgücünün azaldığı bir bölgede aynı şeyi yaşar; kaynak
türleri (kömür ocağı gibi) çıktısının tamponu bol olduğu için daha az görünür.

**Aday düzeltmeler (uygulanmadı; karalama kopyalarında ölçüldü).** Hepsi ortak maaş ya da
işe alım kuralını değiştirir, dolayısıyla **gönderilen gıda + tahıl oyununu ve kanonik izi
de değiştirir**: üçü de iz 60/100 (aging, growing, mixed, price_crisis ve dev kopyaları,
iki kural takımında 40 iz farklı). İz yalnız veriyle değişmez bir düzeltme bulunmadı.

| | bugün | A: kadro düşünce artır | B: en çok ödeyene önce (Vic3) | C: kadro hedefi yapamıyorken | D: veri, `pay_fall_months` 12 | E: indirimi geri al | F: yalnız tam doluyken indir |
|---|---|---|---|---|---|---|---|
| Isınma min / medyan (pay 2.600) | %89,0 / %145,3 | %131,3 / %145,3 | %84,2 / %145,3 | %97,9 / %145,3 | %101,7 / %145,3 | %127,2 / %145,3 | %135,2 / %145,3 |
| 3 ay üst üste <%95 (2.600; 1.600; 4.800) | 5; 4; 9 | 0; 0; 0 | 9 | 0; 0; 0 | 0; 0; 0 | 0; 0; 0 | 0; 0; 0 |
| Isınma min, pay 1.600 / 4.800 | %89,0 / %89,0 | %131,3 / %131,3 | — | %96,1 / %100,3 | %101,7 / %101,7 | %127,2 / %127,2 | %135,2 / %135,2 |
| En düşük gıda stoğu, yalnız gıda (bugün 12.509) | 12.509 | 12.911 | 9.627 | 12.911 | 12.889 | 12.911 | 12.911 |
| Ort. gıda fiyatı, yalnız gıda (kuruş) | 1.174 | 1.178 | 1.168 | 1.174 | 1.174 | 1.173 | 1.173 |
| Ort. gıda primi, yalnız gıda (bps, 50 oyun) | 144 | 244 | 19 | 126 | 139 | 121 | 122 |
| Kurtarma (tesis-ay) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Bozulan testler | — | `pay_does_not_swing`, `pay_falls_back_…` | (çalıştırılmadı) | 2 `pay` birim testi, `pay_falls_back_…`, `one_facility_grows_…` | 1 `pay` birim testi, `pay_falls_back_…`, `one_facility_grows_…` | `pay_falls_back_…`, `one_facility_grows_…` | 1 `pay` birim testi (`full_jobs_lower_pay_…`), `pay_falls_back_…`, `one_facility_grows_…` |

- **A. Kadro düşünce maaş artar.** Tesis son maaş değişikliğindeki kadrosunu hatırlar; kadro
  ondan azsa ve boş iş varsa hemen bir adım artırır, azken indirmez. En sağlam ısınma
  sonucu, ama aging'de gıda primi 5.000 tavanına tırmanıyor (iner-çıkar ve geri inme
  testleri bozuluyor): maliyeti yükseltiyor.
- **B. Yeni işçiler önce en çok ödeyene (Victoria 3'e en yakın).** Kötüleştiriyor: herhangi bir
  prim tesisi bir ayda doldurduğu için kural primi 0'a indiriyor, 0'da tesis diğer işlerle
  eşit kalıyor; gıda primi ortalaması 144 → 19 bps, en düşük gıda stoğu %96. Victoria 3'teki
  "işçi daha iyi ödeyen işe geçer" tek başına yetmiyor; maaş kuralı da onunla uyumlu olmalı.
- **C. Kadro hedef üretimi yapamıyorsa beklemeden artar, yapamıyorken inmez.** Isınmayı geçiriyor
  ama payı ince (%96–98); bir işçilik küsurat yüzünden "yapamıyor" sık doğru çıkıyor ve
  geçici kıtlıktan sonra prim geri inmiyor.
- **D. İndirim bir yıl beklenir (yalnız veri).** Her indirimden sonra 6 değil 12 ay; kod
  değişmez, sayı değişir. Isınmayı geçiriyor, gıdayı bozmuyor; ama sayı ayarıdır ve geri
  inmeyi yavaşlattığı için `pay_falls_back_after_a_temporary_shortage` bozuluyor.

- **E. İndirimi geri al (uygulanmadı; `s2/fixes/fix5`).** "İşler dolu" indiriminde tesis o
  anki kadroyu ve önceki primi hatırlar; boş iş varken kadro o sayının altına düşerse o tek
  indirimi hemen geri alır ve kadro o sayıya dönene dek yeniden indirmez. Yorum: bekleme
  geri alındığı ay sıfırdan başlar (kadronun döndüğü aydan değil); zarar indirimi ve yeni bir
  artış hafızayı siler; geri alma kâr/kasa şartına bakmaz.
- **F. Yalnız tam doluyken indir (uygulanmadı; `s2/fixes/fix6`).** İndirim için bekleme
  boyunca kadro = iş (hiç boş iş yok), %90 değil. Bu `pay_high_fill_bps` 10.000 yapmakla
  aynı, yani **yalnız veriyle de yazılabilir**.
- **E ve F'nin ölçümü.** İkisi de ısınmayı geniş payla geçiriyor ve gıdayı bozmuyor (aging'de
  gıda primi en çok 2.800 / 3.200, bugün 3.600; 5.000 tavanına çıkmıyor);
  `pay_does_not_swing` geçiyor. Ama ikisi de **primin geri inmesini büyük ölçüde kapatıyor**;
  `pay_falls_back_…` bu yüzden bozuluyor. Geçici kıtlıktan sonra Ege gıda tesisi 351/359
  kadroda kalıyor: F'de kadro işe hiç eşit olmadığı için prim 1.200'de donuyor; E'de her
  indirimden sonra kadro bir işçilik oynamayla düşüyor ve indirim geri alınıyor (1.000 ↔
  1.200, 12–15 ayda bir). Aging Marmara'da yakıt primi bugün 0–1.200 arası ~80 aylık 5 dalga,
  476 ayın 223'ünde 0. E'de 213–219. ayda 600'e çıkıyor, iki kez inip geri alınıyor, 265'ten
  500'e kadar 400'de kalıyor (işgücü azaldığından kadro eski sayıya hiç dönmüyor). F'de
  219'dan sonra 600'de sabit, hiç inmiyor. İkisinde de 0'da geçen 188 ay ilk sakin yıllar
  (25–212). İz: E 60/100 aynı. F 0/100, çünkü `filled` sayacı izde; sayaçlar izden
  çıkarılınca F de 60/100 (farklı 40 oyun yine aging, growing, mixed, price_crisis). İkisinde
  de `the_quick_trace_matches_the_record` beklenen biçimde bozuluyor. E ile F, A gibi
  "düşmesin" yönünde çalışıyor; büyük tesiste bir işçilik oynamayı "kadro düştü" saymamak
  yeni bir eşik ister (ayarlanmadı).

**Öneri.** Kök, maaş kuralının işçi piyasasının tepki süresinden hızlı indirmesi ve sıfır
primin "diğer işler" kadar dolmak demesi. Kural düzeyinde A en sağlamı ama gıda maaşını
tavana itiyor; A'nın "kadro düştüyse son indirimi geri al" kısmı (indirim geri alınır, yeni
artış eski kurala bağlı kalır) ayrıca ölçülmeli. Victoria 3 yönü (B) ancak maaşın "boş iş
kalmadıysa yavaşça in" kuralıyla birlikte düşünülürse anlamlı. Karar kullanıcının; her
seçenek izi yeniden kaydettirir.

**Doğrulanamayan.** Gerçek çelik/çimento türleriyle deney yapılmadı (mekanizmadan çıkarım).
B + maaş kuralı birleşimi ve B'nin testleri ölçülmedi (A'nın "yalnız geri alma" biçimi
E olarak ölçüldü). E ve F gerçek küçük türlerle ve 1.200 aylık oyunla denenmedi.

---

## 5. Kabul ölçütleri (şimdi yazıldı; geçsin diye sayı ayarlanmaz)

Ölçüm: 10 senaryo + 40 geliştirme dünyası (tohum 47) × 500 ay; firmalı (gönderilen
kurallar) ve firmasız. "Kontrol" = senaryonun arzlarıyla şirketsiz toplum
(`Simulation::control`). "Önceki" = bir önceki aşamanın ağacı, aynı kurallarla.

### 1. aşama

- Kanonik iz 100 geçmişin hepsinde bugünkü ağaçla **birebir aynı**.
- Bütün testler yeşil, `ignore` yok, test sayısı azalmaz (silinen test yalnız yerini alan
  yazıldıysa).
- Yeni doğrulamaların her biri bir testle yakalanır (döngü, iki üretici, olmayan girdi,
  eksik bölge).
- Süre: 500 aylık oyunun süresi bugünküyle en çok %10 farklı.

### 2. aşama ve sonrası: ortak güvenceler (bugünküler, her türe genişletilir)

- Motor hatası 0; hesap kontrolleri (`books`, `check_books`) her ay geçer.
- Toplum (`guarantees.rs:84-111`): ülke nüfusu kontrolden en çok %0,5; bölge nüfusu
  %2 ya da eğilim kuralı (aynı yön, değişim ≤1,25 katı); işsizlik ≤ kontrol + 300 bps;
  refah ≥ kontrol − 300.
- Stok: gıda karşılaması 24. aydan sonra ≥%95 (`check_stock`, `tests/common/mod.rs:110`);
  aynı sınır her **arz besleyen** malda.
- Fiyat: **her türde** 24. aydan sonra fiyat birim maliyetin %102,5–115'i, ayda en çok %2
  (`guarantees.rs:113-125`).
- Sakinlik: **her türde** kadro dönüşü ≤20, son 120 ayın stok dalgası 61–180. aylarınkinden
  en çok 1.000 bps büyük (`guarantees.rs:47-70`).
- Baseline ve together'da dış parayla kurtarma yok; 50 oyunda en çok 5.
- Firma ölçütleri (5. adımdakiler): son 60 ayda en büyük firma payı ≤%50; 240. ayda ≥4
  firmanın seviyesi 40/50 oyunda; işlerin ≤yarısı ilk 24 ayda.
- Gıda fiyatı ve en düşük gıda stoğu önceki aşamadan en çok %1 farklı (zincir gıdaya
  dokunmuyorsa).
- Süre: 500 aylık oyun 1. aşamanın en çok 5 katı (6. aşamada).
- Ölü tür yok: her tür, var olduğu bölge-ayların ≥%90'ında üretir.

### Aşamaya özel (öneri)

| Aşama | Ölçüt |
|---|---|
| 2 (kömür → ısınma) | Isınma karşılaması (`Need::Heating` arz/ihtiyaç) 24. aydan sonra her bölge-ayda ≥%95 sakin senaryolarda; kontrolden kötü değil (bölge ortalaması). Temel ihtiyaç bedeli 25. aydan sonra ortalamada önceki aşamadan en çok %2 farklı. Kömürü olmayan bölgeler alır; hiçbir bölgede ısınma 3 ay üst üste %95'in altında değil (crisis hariç). Kömür ticareti sakin: bölge başına alım yönü dönüşü ≤20 |
| 3 (çelik, çimento, kereste → konut) | Konut arzı ÷ buradaki nüfus 24. aydan sonra kontrolünkinden en çok 100 bps düşük; growing ve together'da nüfus eğilim kuralı geçer; kalıcı göç ve başka bölgede çalışan toplamı kontrolden en çok %10 farklı; konut stoğu 500 ayda tükenmiyor ve sonsuz büyümüyor (stok ÷ nüfus %95–115). Teknik işsizlik ≤ kontrol + 300 bps |
| 4 (pamuk → kumaş → giyim) | Sepet 25. aydan sonra ortalamada önceki aşamadan en çok ±%2; "Kalan gelir" (`remaining_bps`) kontrolden en çok 300 bps kötü; giyim karşılaması (stok ÷ talep) ≥%95 |
| 5 (petrol, plastik, elektrik, makine) | Elektrik eksiği yüzünden sakin senaryolarda hiçbir tesis ayda çıktısının %5'inden fazlasını kaybetmez; yöntem değişimi tesis başına 100 ayda en çok 2; ısınma ölçütleri sürer |
| 6 (beyaz eşya, otomobil) | Hanenin dış alımı hesaplarda tutar (yeni kontrol); otomobil ve beyaz eşya fiyat bandı; "Kalan gelir" ölçütü sürer; süre sınırı |

---

## 6. Riskler, bilinmeyenler ve kullanıcının kararları

### 6.1 Riskler ve bilinmeyenler

1. **Parmak izi düzeni depoda yok** (4.1). Eski kopyadaki dünya kurma kodu bulunmazsa 40
   geliştirme dünyası birebir yeniden kurulamayabilir; o durumda 1. aşamanın "aynı" ölçütü
   yalnız 10 senaryoda geçerli olur.
2. **Birebir yeniden yazım zor:** ticarette yuvarlama sırası (`region_deal` orantılı kesinti,
   `ratio` aşağı yuvarlama) ve kura numarası (tür sırası) küçük bir hatayla izi bozar.
   Katmanlı ay (1.4) en riskli adım.
3. **Konut kalibrasyonu** (3.4): konut arzı göçü ve başka bölgede çalışmayı doğrudan sınırlar
   (`step.rs:230-234`, `migration.rs:276-286`). Konut üretilince growing ve together'daki
   arz büyümesini inşaat karşılamalı; karşılayamazsa göç ve nüfus güvenceleri bozulur.
4. **Başlangıçta işçi bütçesi:** yeni türlerin işleri senaryonun genel ve teknik işlerinden
   ayrılır; küçük bölgelerde yetmeyebilir (`setup.rs:154-157` hatası). Verim sayıları buna
   göre seçilmeli; ölçülmedi.
5. **Çekirdek kadro** tesis başına 6 (gıdada). 20 tür × 7 bölgede hepsine verilirse 840 sabit
   iş olur; küçük tesisin malı pahalanır (`company.rs:255-259`). Tür başına seçilmeli.
6. **Zincirde dalga ve fiyat birikimi** (3.2): kâr payı 4 adımda ~%40 birikir; sipariş kuralı
   dalgayı büyütebilir. Ölçülmedi.
7. **Küçük akışlarda tam sayı:** otomobil gibi az alınan mallarda bölge talebi ayda birkaç
   birim; seviye boyu (%2,5) ve yuvarlama kaba kalır. Birim seçimi (ör. "100 otomobil")
   bunu çözer.
8. **Teknik işgücü:** lise mezunu sayısı sınırlı; çelik ve santral işçi bulamayabilir, teknik
   maaşlar ve işsizlik değişir.
9. **Başarım** (3.10): ölçülmedi.
10. **Firmaların işsiz parası** (`company-rivals-plan.md` 7. adım): daha çok tür daha çok
    sahip olunacak şey demektir; çözüp çözmediği ölçülecek.

### 6.2 Toplumun sabit arayüzünün sınırladıkları

- Yalnız üç mal arzı var (gıda, konut, ısınma). Giyim, beyaz eşya ve otomobilin **kıtlığı**
  refaha geçmez; yalnız fiyatı sepete geçer (3.5).
- Gıda, konut ve ısınma **tek para oranını** (`essentials_bps`) paylaşır; ısınmayı tek başına
  pahalı yapmak ayrı bir eksik yaratmaz, temel ihtiyaç bedelini artırır.
- Konut arzı aynı zamanda göçün ve gelen işçinin odasıdır (3.4).
- Arzlar akıştır (her ay baştan); konut stoğu şirketler tarafında tutulmalı.
- İş türü başına bölgede **tek maaş** vardır; şirketlerin primi havuzun ortalamasına girer
  (bugünkü genel işler gibi).
- Zanaat toplumun kendi sektörüdür; tesis türleri onu kullanamaz.
- Isınma ihtiyacı sabit `cold_bps` ile; mevsim yok.
- Senaryonun arz büyümesi ve arz olayları, üretilen mallarda kullanılmaz (gıdada olduğu gibi);
  olay ancak `yield_from` ile bir ham tesisin verimine bağlanırsa etkili olur.

### 6.3 Kullanıcının kararları (her biri için önerim)

1. **Konut modeli** (3.4): stok + eskime + örtük konut alıcısı, temel ihtiyaçtaki konut
   bedeli inşaat fiyatını yavaş izler. **Öneri:** evet; eskime 1/600 ay, boşluk payı %5.
2. **Temel ihtiyaçta ısınma ve konut payı, sepette giyim / beyaz eşya / otomobil payı.**
   Senaryoda bu ayrım yok. **Öneri:** oyun sayısı olarak seçilsin, başlangıçta toplam
   senaryoyla birebir aynı kalır (3.4, 3.5); örnek: gıda dışı temel ihtiyacın %25'i ısınma,
   %75'i konut; temel dışı sepetin %15'i giyim, %5'i beyaz eşya, %3'ü otomobil (kaynaksız
   öneri).
3. **Ülkede hiç olmayan girdi için dışarıdan pahalıya alım:** **Öneri:** 2. aşamada yok;
   ölçümde zincir çökerse eklenir (3.1).
4. **Yeni türün ilk tesisi:** **Öneri:** izinli her (bölge, tür) başta kurulur; kuruluş
   mekanizması sonra ve ayrı onayla (3.8).
5. **İş türleri:** **Öneri:** 1.3'teki tablo (genel / teknik; uzmanlık ve zanaat yok).
6. **Alternatif girdiler:** **Öneri:** yöntemler 5. aşamada, bekleme kuralıyla; 2. aşamada
   ısınma yalnız kömürden.
7. **Kaynaklar** (`yield_bps`, `max_levels`): bölge bölge sayılar kullanıcıdan. Genel bilgiye
   dayanan, kaynakla doğrulanmamış ipuçları: kömür Karadeniz (Zonguldak), demir cevheri İç
   Anadolu (Divriği, Sivas), ham petrol Güneydoğu Anadolu (Batman), pamuk Akdeniz
   (Çukurova) ve Ege, tomruk Karadeniz.
8. **Kâr payının zincirde birikmesi:** **Öneri:** kabul (maliyet artı kalır, 3.2).
9. **Isınma yakıtı ayrı tesis mi, kömür doğrudan mı?** **Öneri:** ayrı, yerel tesis (gıdayla
   simetrik; akaryakıt yöntemi sonra eklenir). Kömür doğrudan beslerse bir tür eksilir ama
   kömür hem ticaret malı hem arz olur.
10. **Bölgeler arası tüketim malı (hanenin dış alımı):** **Öneri:** 6. aşamaya ertelenir;
    giyim yerel.
11. **Sepet malında kıtlığın fiyata yansıması** (3.5): **Öneri:** evet, en çok 2 kat.

---

## 7. Taslağın kodla çelişen ya da olduğu gibi yapılamayan yerleri

1. **"Ham mallar bölgenin kaynağıyla sınırlı":** bugünkü `land_bps` bir sınır değil, verim
   çarpanıdır ve her bölgede zorunludur (`rules.rs:245`, 266). Sınır yeni bir mekaniktir
   (3.7); kaynaksız bölge de bölgeden bölgeye farklı tesis listesi demektir.
2. **"Tesis türü: girdiler ve miktarları":** "kömür **ya da** akaryakıt" (ısınma yakıtı,
   elektrik) tek bir girdi listesiyle anlatılamaz; veri modelinde **yöntemler** gerekir (3.1).
3. **"Konut → toplum konut arzı":** konut arzı yalnız bir ihtiyaç değil; göç ve başka
   bölgeden çalışanların odasıdır (`step.rs:230-234`, `migration.rs:276`) ve toplum onu akış
   olarak alır. Üretilen konut bir **stok** modeli ister (3.4); taslakta yok.
4. **"Giyim, beyaz eşya, otomobil → hane sepeti":** toplumda bu mallar için ihtiyaç yok;
   kıtlıkları refahı etkilemez, yalnız fiyatları sepete girer. Talep için toplum malı başına
   bir şey vermez; `remaining_bps`'ten türetilmeli (3.5). Beyaz eşya ve otomobil bölgeler
   arası ise hanelerin dışarıdan alımı gerekir; bugün haneler yalnız yerel tesisten alır.
5. **"Satın alma, kurma, kâr payı ve verim türden bağımsız":** neredeyse doğru; iki istisna
   var: tür numarası kuranın karmasına girer (`choose.rs:176-181`) ve `Site` yalnız iki dış
   bedel taşır (`choose.rs:37-53`). Ayrıca firma verimi yalnız dış girdiye uygulandığı için
   gerçek girdisi çok olan türlerde verimin etkisi küçülür (3.9).
6. **"Toplumun hangi iş türünü çalıştırdığı":** şirketler bugün yalnız genel işçi yönetir;
   teknik iş türü `staff.rs`'de ayrı havuz ister (3.6). Zanaat kullanılamaz.
7. **"1. aşama: oyun değişmez (parmak izleri)":** parmak izi düzeni depoda yok ve JSON
   karması biçim değişikliklerinden etkilenir; önce kanonik iz depoya alınmalı (4.1).
8. **"Motor yalnız bir tesis bilir":** ay içindeki sıra zincirin yapısından gelir
   (katmanlar, 3.11); motor türleri bilmez ama zincirin döngüsüz olduğunu bilmek zorundadır.
   İleride döngü (ör. makinenin madenlere girdi olması) bu modelde yapılamaz.
9. **"Elektrik bölgesine yerel":** yapılabilir, ama tesis modeli malı stokta tutar (yedek
   stok %50); elektrik depolanmaz. Tür başına stok yedeği gerekebilir (ölçüm sonrası).
