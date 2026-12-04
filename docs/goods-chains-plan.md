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
  `shift` kullanılmaz (2026-12-04'te alan silindi). Sadakat: iki çalıştırma aynı; üç bilerek bozma (ortalama maaş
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

#### Kömürün bölgelere dağılımı (öneri; kullanıcının kararını bekliyor, gönderilmedi)

**Durum.** Maaş kuralı E ("indirimi geri al") çalışma ağacında uygulandı (commit yok);
bu ölçümler E ile yapıldı. `scenarios/food.json` yine yalnız gıda + tahıl. Deney karalama
klasöründe (`s2/exp2`): 50 oyun × 500 ay, firmalı, ısınma payı 2.600; ölçümler 24. aydan
sonra. Verim sırası Marmara, Ege, Akdeniz, İç Anadolu, Karadeniz, Doğu, Güneydoğu; üç
değişkende ülke toplamı aynı (70.000).

**En düşük verim.** Kurallar 84 bps'yi kabul ediyor (kömür ocağı işçi başına 120 ×
verim ≥ 1 birim; 83'te `InvalidRules`). Ama başlangıç daha önce duruyor: yakıt
deposunun başlangıç fiyatı yerel kömürle kurulduğu için verim düşükse pay maliyete
yetmiyor (`InvalidStart`, "temel ihtiyaçtaki pay, tesisin kendi maliyetine yetmiyor").
Diğerleri 10.000'deyken 50 oyunun hepsinin başladığı en düşük verim Marmara ve Ege'de
2.334, diğer beş bölgede 2.250 bps (bir altında 20–50 oyun başlamıyor). **Bir bölgede
hiç kömür olmaması kodsuz mümkün değil:** kaynak her bölgede zorunlu çarpan ve verim
≥1; ayrıca başlangıç fiyatı yerel kömürden kuruluyor. İlk keskin deneme (yoksul dört
bölge 1.500) bu yüzden 50/50 oyunda başlamadı; (c) yoksulları tabanın biraz üstüne aldı.

| | a: eşit | b: düzensiz | c: keskin |
|---|---|---|---|
| Kömür verimi (bps) | 7 × 10.000 | 5.000; **20.000**; 5.000; 10.000; **20.000**; 5.000; 5.000 | 2.400; **28.200**; 2.400; 4.000; **28.200**; 2.400; 2.400 (iki bölge %80,6) |
| Başlangıç hatası | 0 | 0 | 0 |
| Isınma, bölge-ay min / medyan | %127,2 / %145,3 | %117,7 / %145,2 | %129,9 / %144,9 |
| Bölge başına min (Mar, Ege, Akd, İçA, Kar, Doğ, GDo) | hepsi %127,2 | 128,3; 122,6; 128,3; 128,8; 117,7; 128,3; 132,5 | 136,7; 132,8; 137,2; 129,9; 132,8; 136,8; 136,5 |
| Bölge başına medyan | %145,0–145,5 | %145,0–145,7 | %144,7–145,7 |
| 3+ ay üst üste <%95 | 0 | 0 | 0 |
| Bölgeler arası kömür (25–500. ay, oyun başına) | 496 birim, 6 yol (hepsi Karadeniz'e) | 2,36 milyon (üretimin ~%15'i), 14 yol | 2,85 milyon (~%18), 10 yol |
| En büyük yollar | — | Kar→Mar %17,7, Kar→Doğ %17,5, Kar→GDo %11,9, Ege→Mar %11,1, Ege→Akd %10,7 | Kar→İçA %13,6, Kar→Mar %12,7, Ege→İçA %11,3, Kar→Doğ %11,3, Ege→Mar %10,8 |
| Kömür fiyatı farkı (en pahalı − en ucuz) / en ucuz, ay ort. / medyan / en çok | %4,6 / 0 / %27,5 | %92 / %86 / %107 | %255 / %239 / %282 |
| Ort. kömür fiyatı (kuruş) | 196–204 | zengin 154–156, İçA 200, yoksul 279–297 | zengin 142–144, İçA 331, yoksul 468–507 |
| Yakıt fiyatı farkı, ay ort. / medyan / en çok | %7,3 / 0 / %34 | %8,9 / %4,0 / %42 | %17 / %14 / %57 |
| Ort. yakıt fiyatı (kuruş) | 607–648 | 590–628 | 541–628 (yoksulda daha ucuz) |
| En düşük gıda stoğu (bps; yalnız gıda E ile 12.911) | 12.926 | 13.071 | 12.907 |
| Dış parayla kurtarma | 0 | 0 | 0 |
| Bağımsızların <%5'e indiği ay | medyan 455 (370–485); 29 oyunda hiç | 50 oyunun hiçbirinde inmiyor | 50 oyunun hiçbirinde inmiyor |
| Son 120 ay: satın alma / kurdurma (50 oyun) | 5.406 / 74 | 4.396 / 101 | 3.790 / 133 |
| … satın alma bölge başına | 916; 556; 680; 838; 595; 823; 998 | 825; 645; 418; 370; 392; 653; 1.093 | 808; 457; 499; 392; 435; 441; 758 |
| 500. ayda firmaların seviye payı (bölge başına, %) | 78; 79; 86; 89; 83; 89; 85 | 63; **84**; 67; 78; **96**; 75; 75 | 62; **89**; 63; 63; **92**; 69; 69 |
| 500. ayda firmalı yakıt + kömür seviyesi (50 oyun) | 3.670; 3.474; 3.238; 4.430; 3.493; 4.269; 3.497 | 2.042; 3.427; 1.755; 3.681; 4.218; 2.309; 2.013 | 2.026; 3.527; 1.734; 2.100; 3.716; 2.289; 1.992 |
| 240. ayda 5 firmanın da seviyesi var | 41/50 (≥4: 49) | 50/50 | 50/50 |
| En büyük firmanın satış payı, son 60 ay (en çok / ort.) | %68,6 / %49,5 | %63,5 / %50,0 | %55,3 / %42,4 |

Okuma (sayı ayarlanmadı):
- **E ile ısınma her dağılımda yeterli:** üç değişkende de 3 ay üst üste %95 altı yok, en
  düşük %117,7. Gıda bozulmuyor (en düşük stok yalnız gıdalı oyunla %1,3 içinde, kurtarma 0).
- **Eşit kömür ticaret yaratmıyor:** oyun başına 476 ayda 496 birim; kömür fiyatı bölgeler
  arasında çoğu ay aynı. Kömür taşınabilir bir mal olarak anlamsız kalıyor.
- **Düzensiz dağılım gerçek bir ticaret ağı kuruyor:** yoksul bölgeler kömürlerinin bir
  kısmını Karadeniz ve Ege'den alıyor; fiyat farkı taşıma bedelini aşıyor (b'de yoksul
  kömür ~1,9×, c'de ~3,4×).
- **Kömür zengini bölgeler firmaları çekiyor:** 500. ayda Karadeniz ve Ege'de seviyelerin
  %84–96'sı firmalarda, yoksul bölgelerde %62–75; eşitte bölgeler arasında fark küçük.
  Son yıllardaki satın almalar ise yoksul bölgelere kayıyor (zengin bölgelerde satılacak
  bağımsız seviye kalmamış); bağımsızlar ülke genelinde %5'in altına hiç inmiyor.
- **Yoksul bölgede yakıt daha ucuz (c'de belirgin):** ölçüldü; sebep ölçülmedi. Olası
  açıklama: pay, yakıtın başlangıç fiyatını yerel (pahalı) kömürle kalibre ediyor, dış
  girdi bedeli bu yüzden küçük kuruluyor; sonra ucuz kömür ithal edilince fiyat düşüyor.
- **Satış payı sınırı ısınmayla geçmiyor:** en büyük firmanın payı her değişkende bazı
  oyunlarda %50'yi aşıyor (yalnız gıdada %37,0). E'den önceki kodla eşit kömürde de aynı
  (%68,6), yani E'nin değil zincirin sonucu; ısınma gönderilmeden önce ayrı bir karar ister.

**Öneri: (b).** Ticaret ve bölge farkı yaratıyor, firmaları kömür bölgelerine çekiyor ve
ısınmayı, gıdayı, kurtarmayı bozmuyor; yoksul bölgeler başlangıç tabanının (2.334) iki
katında, pay sağlam. (c) daha sert bir ekonomi veriyor ama yoksullar tabana yakın (pay
dar), yakıt fiyatı tuhaflığı büyüyor. "Hiç kömürü olmayan bölge" isteniyorsa kod gerekir
(kaynağın isteğe bağlı olması ve başlangıç fiyatının yerel kaynak olmadan kurulması).

**Doğrulanamayan.** 1.200 aylık oyun ve 1.600 / 4.800 payları dağılımlarla denenmedi;
yakıt fiyatı tuhaflığının sebebi ölçülmedi; satış payı firma seviyesi payıyla tesis
satışlarından hesaplandı (gıda, tahıl, yakıt, kömür; ara mallar dahil).

#### Isınmada yoğunlaşma ve yakıt fiyatı: teşhis (A ve kalibrasyon düzeltmesi 2.7–2.8'de uygulandı)

**Durum.** Teşhis; önerilen iki düzeltme (kural A ve kalibrasyon) sonradan uygulandı, aşağıda
"2.7 ve 2.8". Deney karalama klasöründe (`s3/exp`,
50 oyun × 500 ay, pay 2.600; `s3/crate` = çalışma ağacı (E dahil) + ortam bayraklı
adaylar). Bayraksız kopya `s2/exp2`'nin sayılarını birebir veriyor.

**1. Payın %50'yi aşması gerçek, ağırlık yanılgısı değil.** Tanım rakip planındaki gibi
(son 60 ay, tesis satışı (para) × firmanın ay başı seviyesi / L; `exp2` ay sonu defterini
kullanıyordu, fark ≤0,1 puan). Eşit kömürde en çok / ortalama: bütün tesisler %68,5 /
%49,5; yalnız gıda + tahıl %68,5 / %49,6; yalnız hane satışı (gıda + yakıt) %89,7 / %57,4;
yalnız ara mal %57,9 / %28,1; birim ağırlıklı %52,6 / %41,1; tek tek gıda %90,3, tahıl
%68,4, yakıt %87,1, kömür %66,0. 50 oyunun 50'sinde en büyük firma **firma 0** (verim
9.100); bugün 34/16 (firma 0/1). Pay 1.600: %50,1 / %36,5; 4.800: %59,8 / %44,5; (b)
%63,4 / %50,0; (c) %55,1 / %42,3; hepsinde kazanan çoğunlukla firma 0 (43–50 oyun).

**Mekanizma (ölçüldü), üç parça birlikte:**
1. *Yakıt en kısa geri ödemeli iş.* Satın almada ort. geri ödeme yakıt 38 ay, gıda 67,
   tahıl 73, kömür 74 (pay 1.600'de yakıt 60, 4.800'de 27). Fiyat paydan kurulduğu için
   birim kâr büyük (69 kuruş, dış girdi 287), defter değeri ise küçük (işçi başına 150
   birim). ~200 ay boyunca beş firmanın da en iyi teklifi aynı yakıt tesisi; gıdanın ilk
   satın alması 11. aydan 135. aya (medyan) kayıyor.
2. *Firma tek teklif seçer, kaybeden o ay boş kalır.* Kendi teklifi olan firma-ayların
   yalnız %26'sında iş oluyor (bugün %36); %74'ünde seçilen tesis başka firmaya gidiyor.
   `migration`'da firma 1 ve 4 330 ay hiç iş yapmıyor, kasaları başlangıçtaki 154.071 TL'de
   duruyor (yakıt seviyesi ~2.600 TL, gıda 13–40 bin TL): sınır para değil.
3. *Geri ödeme alıcının verimini ve elindeki seviyeleri ödüllendirir.* Kazanç, tasarrufun
   alıcının bütün seviyelerine düşen payını içerir; yakıtta dış girdi kârın 4,1 katı (gıda
   3,0), fark büyük: `migration` Akdeniz yakıtında firma 0 27–37 ay, diğerleri 37–43 ay.
   Yakıt işlerinin %69'u kesin kısa geri ödemeyle, %16'sı kurayla kararlaşıyor; firma 0
   yakıt işlerinin %61'ini alıyor, yakıttan diğerlerinin ~6 katı kâr payı topluyor (6,2 /
   1,0 milyon TL) ve yakıt bitince gıdada da aynı yoldan önde: gıda seviye payı 180. ayda
   %12,6, 500. ayda %55,9 (en iyi diğer %26,4). Bugünkü oyunda gıda işleri 11. ayda 14
   tesiste birden açıldığı için eşit geri ödemeler kurayla dağılıyor (gıdada %30 kura,
   firma 0 %25).

**Dışlananlar.** Ara mal ağırlığı (yukarıda). Seviye adımı: iş başına yakıt 1,56, gıda
1,61 seviye; bölge başına seviye yakıt 38,8, gıda 39,6, kömür 47,7. Zenginin büyümesi
sebep değil sonuç (kaybedenin parası yetiyor). Verim farkı tek başına değil: verimler
eşitken (veri: hepsi 10.000 ya da hepsi 9.100) ortalama %28–34'e iniyor ama en çok %54–65
kalıyor ve 240. ayda 5 firma yalnız 35–46 oyunda.

**Adaylar** (karalama kopyası; 6 yapılandırma × 50 oyun; en büyük pay en çok / ort.):

| | bugün | a 2.600 | 1.600 | 4.800 | b | c | 240'ta 5 firma | bağımsız <%5 ayı (a; bugün) |
|---|---|---|---|---|---|---|---|---|
| şimdiki kural | %37,0 / 28,4 | %68,5 / 49,5 | %50,1 / 36,5 | %59,8 / 44,5 | %63,4 / 50,0 | %55,1 / 42,3 | 41–50 | 455; 248 |
| A: kaybeden sıradaki teklifine geçer | %26,1 / 22,1 | %27,8 / 24,1 | %25,5 / 22,1 | %31,5 / 27,1 | %27,4 / 23,4 | %29,0 / 24,1 | 50 (hepsi) | 189; 226 |
| B: tesis, içinde en az seviyesi olana satar | %22,8 / 21,0 | %23,5 / 19,5 | %22,8 / 18,9 | %23,6 / 19,9 | %21,7 / 18,6 | %21,8 / 17,7 | 50 (hepsi) | 449; 246 |
| C: geri ödeme yalnız tesis kârından (kendi verimi yok) | %24,8 / 22,3 | %36,6 / 25,8 | %54,6 / 27,6 | %60,1 / 31,4 | %46,0 / 22,1 | %35,6 / 19,5 | 31–50 | 476; 254 |
| A + C | %21,7 / 20,6 | %21,8 / 20,4 | %22,1 / 20,5 | %22,9 / 20,7 | %21,5 / 20,2 | %20,6 / 19,4 | 50 (hepsi) | 190; 228 |

Hepsinde ısınma (en düşük %117,7), gıda stoğu ve kurtarma (0) değişmiyor: sahiplik üretimi
etkilemiyor. **Hepsi gönderilen gıda + tahıl oyununu değiştirir:** iz 50/100 (firmalı 50
izin hepsi farklı, firmasız 50 aynı). A Victoria 3'e en yakın: yatırım havuzu aynı anda
birçok işi finanse eder, kimse başkası aynı yeri istedi diye boş kalmaz; alım yalnız para
ve satılık olanla sınırlı. Bedeli: işler hızlanıyor, bağımsızlar daha erken bitiyor (a'da
455 → 189. ay). B zamanlamayı korur ama payları neredeyse eşitler (~%20); Vic3'te böyle
bir satıcı kuralı yok. C tek başına yetmiyor (pay 1.600/4.800'de en çok %55–60).
**Öneri: A** (kazanan çoğunlukla yine firma 0); kazananın oyundan oyuna değişmesi
isteniyorsa A + C. Karar kullanıcının.

**2. Yoksul bölgede yakıtın ucuz olması kalibrasyonun kusuru.** (c)'de yakıtın başlangıç
fiyatı her yerde paydan (Mar 649 … GDo 608 kuruş), ama dış girdi bedeli yerel kömürün
başlangıç fiyatıyla kuruluyor: yoksul bölgede kömür 464–504 kuruş, dış bedel birim başına
20–28 kuruşa iniyor (Ege 337, Karadeniz 328). Sonra kömürün %24–25'i (ucuz dış alım sınırı
`max_cheap_bps` 2.500) daha ucuz geliyor, birim kömür bedeli 405–429'a düşüyor ve fiyat
başlangıcın ~%12 altına iniyor: yoksul 542–569, zengin 619–629. (b)'de aynı, daha küçük
(591–624 / 629). Keskin 1.500'ün başlamaması da aynı sebepten. Kalibrasyon girdinin
kıtlığını dış bedelin içine gömüyor; ticaret açılınca eğim tersine dönüyor.
**Düzeltme (ölçüldü):** kalibrasyonda kömürü `min(yerel, ülkedeki en ucuz başlangıç
kömürü + taşıma 40)` ile fiyatlamak. (c): yakıt ort. fiyatı yoksulda 849–917, İç Anadolu
751, zenginde 619–629 (değişmedi); (b) yoksulda 680–733; keskin 1.500 artık 50/50 başlıyor;
ısınma en düşük (c) %129,9 aynı; **iz 100/100** (gönderilen oyunda pay yok). Tek bir ülke
dış bedeli (Vic3'teki gibi her yerde aynı üretim yöntemi) daha basit bir eş seçenek,
ölçülmedi. Bu düzeltme yoğunlaşmayı çözmez ((c) %59,0 / %44,1).

**Doğrulanamayan.** A/B/C'nin birim testleri ve 1.200 aylık oyun denenmedi; eşit verimde
kalan yığılmanın ayrıntısı (komşu kuralı, kura) ölçülmedi; düzeltmede "en ucuz + taşıma"
çok adımlı yolları hesaba katmıyor.

#### 2.7 ve 2.8: kalibrasyon düzeltmesi ve kural A (uygulandı; commit yok)

Yamalar `target/backup/step2.7.patch` (2.7 dahil bütün çalışma ağacı) ve
`step2.8.patch` (2.7 + 2.8, birikimli `git diff`). Maaş kuralı E ağaçta duruyor.
`scenarios/food.json` yine yalnız gıda + tahıl; kömür gönderilmedi.

- [x] **2.7 Kalibrasyon girdiyi ülke fiyatıyla ölçer** (gönderilen oyunu değiştirmez; iz
  yeniden kaydedilmeden **100/100**). Kural: temel ihtiyaçta payı olan malın dış girdi
  bedeli kurulurken her girdinin fiyatı
  `min(yerel başlangıç fiyatı, ülkedeki en ucuz başlangıç fiyatı + o malın bir adım taşıma
  ücreti)`'dir; taşınamayan (yerel) girdide ve ticaret kapalıyken yerel fiyat kalır. Tesisin
  gerçek birim maliyeti yine yerel girdiyle hesaplanır. Kod: `setup::open_types` (eski
  `start_local` döngüsü; fiyat turunda payı olan türleri kurmaz, onlar hiçbir türün girdisi
  değildir), `setup::start_prices` (bölgenin türlerinin başlangıç fiyatları),
  `setup::country_prices` (tür başına ülke dayanağı), `setup::calibrated`;
  `start_local` dayanağı (`refs`) alır; `Simulation::new` önce yedi bölgenin fiyatını
  çıkarır, sonra kurar. Gönderilen oyunda pay olmadığından dayanak hiç kullanılmaz.
  Testler: `setup::the_country_price_is_the_cheapest_start_price_plus_freight`,
  `setup::the_calibration_prices_an_input_at_the_cheaper_of_local_and_country`,
  `tests/heating.rs::a_coal_poor_region_starts_and_pays_no_less_for_fuel` (baseline, kömür
  1.500 / 15.000 / 5.000 / 10.000 / 25.000 / 5.000 / 8.500: oyun başlar; 120 ay boyunca
  ortalama yakıt fiyatı en yoksul Marmara'da 1.039, en zengin Karadeniz'de 604 kuruş; testin
  bağımsız mal/kasa hesabı her ay tutar). Bu test düzeltmeden önce başlamıyordu
  (`InvalidStart`, Marmara). Mutasyonlar (hepsi geri alındı, dosya bayt bayt aynı): dayanak
  hep kullanılır (min yok) → `the_calibration_…`; taşıma eklenmez →
  `the_country_price_…`; dayanak yok sayılır → `a_coal_poor_region_…` (+ `the_calibration_…`);
  en ucuz yerine en pahalı → `the_country_price_…`.
- [x] **2.8 Kural A: kaybeden sıradaki teklifine geçer** (gönderilen oyunu değiştirir; iz
  yeniden kaydedildi). Kural (`choose::decide`, `choose::round`): ayın seçimi turlarla
  yapılır. Her turda bu ay işi olmayan her firma, bu ay alınmamış ve kapanmamış tesislerdeki
  kasasına yeten teklifleri arasından en iyisini seçer; her tesiste seçimlerden biri bugünkü
  sırayla kazanır (kısa geri ödeme → komşu → az para → tohumlu kura); kaybedenler o tesis
  olmadan sonraki tura geçer. Eşitliği bozulamayan tesis (kurasız) o ay kimseye verilmez ve
  kapanır (eskisi gibi kimse almaz; kapanması turların bitmesini güvenceler). Hiçbir firma
  seçim yapamayınca turlar biter. Firma ayda en çok bir iş, tesis ayda en çok bir iş görür;
  sonuç firma numarasına ve liste sırasına bakmaz. Eşitlik sayaçları (`Ties`) bütün turların
  toplamıdır.
  Testler: yeni `a_firm_that_loses_moves_on_to_its_next_offer` (iki ve üç turlu zincir),
  `a_tied_facility_closes_for_the_month_and_both_firms_move_on`,
  `rounds_do_not_depend_on_firm_numbers_or_list_order` (proptest: firma numaraları
  karıştırılınca ve listeler ters çevrilince aynı işler; kurayla liste sırası aynı işler;
  `check` her durumda tutar; kurayla işi olmayan firmanın, işi olmayan bir tesiste kasasına
  yeten teklifi kalmaz). Değişen: `one_move_per_firm_and_per_region_paid_from_the_fund`;
  eski beklenti "firma 1 bölge 1'i kaybeder, o ay hiçbir şey yapmaz (kasa 1.000)", yeni
  "firma 1 ikinci turda bölge 3'ü kurdurur (kasa 900, kurdurma 100)". Eski beklenti kuralın
  tanımıyla anlamsızlaştı (kaybedenin boş kalması tam olarak kaldırılan davranış).
  Mutasyonlar (geri alındı, bayt bayt aynı): tek tur → 4 test; alınan tesis kaybedene açık
  kalır → 3 test; işi olan firma yeniden seçer → 4 test; son turun eşitlikleri sayılmaz →
  `ties_between_…`. `tests/common/guarantees.rs`'teki güvencelerin hepsi değişmeden geçiyor.
  **İz: 50/100 aynı;** farklı 50 oyunun hepsi firmalı kural takımı, firmasız 50 oyun aynı.
  Yeniden kaydedildi; `company-trace check` 100/100.

**Test sayısı:** 287 → 293 (+6: `setup` 2, `tests/heating.rs` 1, `choose` 3). `ignore` yok.

**Ölçüm: gönderilen oyun** (gıda + tahıl, firmalı, 50 oyun × 500 ay; ölçümler 24. aydan sonra;
pay tanımı rakip planındaki gibi):

| | bugün (A'dan önce) | kural A |
|---|---|---|
| En büyük firmanın satış payı, son 60 ay (en çok / ort.) | %37,0 / %28,4 | %26,1 / %22,1 |
| Kazanan firma (firma 0…4) | 34 / 16 / 0 / 0 / 0 | 35 / 10 / 5 / 0 / 0 |
| 240. / 500. ayda 5 firmanın da seviyesi var | 50 / 50 | 50 / 50 |
| Satın alma ilk 24 ayda / toplam (ölçüt: en çok yarısı) | 1.123 / 17.042 (%6,6) | 2.020 / 16.998 (%11,9); yarıyı geçen oyun 0 |
| Kurdurma ilk 24 ayda / toplam | 45 / 627 | 90 / 797 |
| Bağımsızların <%5'e indiği ay, medyan (min–max); hiç inmeyen | 248 (230–293); 10 | 226 (217–244); 10 |
| Son 120 ay: satın alma / kurdurma (iş, 50 oyun) | 5 / 36 | 2 / 46 |
| Son 120 ay: satın almaya / kurdurmaya / sahibine (milyon TL) | 0,06 / 0,41 / 527,5 | 0,03 / 0,51 / 559,4 |
| Firma kasası toplamı, 380. → 500. ay (milyon TL) | 531,1 → 635,0 | 579,8 → 635,4 |
| En düşük gıda stoğu (min / medyan, bps) | 12.911 / 13.738 | 12.911 / 13.738 |
| Ort. gıda fiyatı (kuruş) | 1.174,1 | 1.174,1 |
| Dış parayla kurtarma | 0 | 0 |

Rakip planının 5. adım ölçütlerinin hepsi tutuyor (motor hatası 0; pay ≤%50; 50/50 oyunda
240. ayda 5 firma; ilk 24 ayda satın almaların en çok %11,9'u; kurtarma 0). Gıda stoğu ve
fiyatı birebir aynı: sahiplik üretimi değiştirmiyor. İşler öne kayıyor (bağımsızlar ~22 ay
erken bitiyor); son 120 ayda firmaların parası yine işsiz (satın alma neredeyse yok, para
sahibine gidiyor; kasa artışı 104 → 56 milyon TL). Not: önceki tablolarda gıda fiyatı 1.173
diye yazılmıştı; bu deneyin tanımıyla (bölge-ay ortalaması, 25. aydan sonra) ikisi de 1.174,1.

**Ölçüm: kömür + ısınma, pay 2.600, 2.7 + 2.8** (karalama, gönderilmedi; `s4/new/exp`;
"yalnız 2.7" = aynı kod, eski seçim kuralı, `s4/old/exp`). Dağılımlar: a eşit (7 × 10.000);
b 5.000; 20.000; 5.000; 10.000; 20.000; 5.000; 5.000; b' 2.500; 25.000; 2.500; 10.000;
25.000; 2.500; 2.500 (Mar, Ege, Akd, İçA, Kar, Doğ, GDo; toplam 70.000).

| | a (yalnız 2.7) | a (2.7+2.8) | b (yalnız 2.7) | b (2.7+2.8) | b' (yalnız 2.7) | b' (2.7+2.8) |
|---|---|---|---|---|---|---|
| Başlangıç hatası | 0 | 0 | 0 | 0 | 0 | 0 |
| En büyük satış payı en çok / ort.; >%50 oyun | %68,5 / 49,5; 24 | %27,8 / 24,1; 0 | %66,2 / 49,0; 18 | %31,5 / 24,4; 0 | %64,0 / 46,9; 18 | %26,1 / 23,9; 0 |
| Kazanan firma (0…4) | 50/0/0/0/0 | 40/10/0/0/0 | 46/4/0/0/0 | 47/3/0/0/0 | 42/8/0/0/0 | 27/20/3/0/0 |
| 240. / 500. ayda 5 firma | 41 / 50 | 50 / 50 | 50 / 50 | 50 / 50 | 50 / 50 | 50 / 50 |
| Isınma bölge-ay min / medyan | %127,2 / %145,3 | aynı | %117,7 / %145,2 | aynı | %129,8 / %145,0 | aynı |
| 3 ay üst üste <%95 | 0 | 0 | 0 | 0 | 0 | 0 |
| Kömür ticareti (üretimin %'si) | %0,0 | %0,0 | %14,8 | %14,8 | %16,3 | %16,3 |
| Kömür fiyat farkı ort. / medyan / en çok | %4,6 / 0 / %27,5 | aynı | %92 / %86 / %107 | aynı | %230 / %215 / %254 | aynı |
| Yakıt fiyat farkı ort. / medyan / en çok | %7,3 / 0 / %34 | aynı | %20,0 / %13,9 / %35,8 | aynı | %45,7 / %37,5 / %66,8 | aynı |
| Ort. yakıt fiyatı Mar…GDo (kuruş) | 649 630 631 628 619 608 609 | aynı | 734 629 715 634 619 681 689 | aynı | 892 628 866 641 619 827 832 | aynı |
| Ort. kömür fiyatı Mar…GDo | 205 203 203 200 199 196 197 | aynı | 298 157 292 201 155 281 280 | aynı | 482 148 465 201 146 447 445 | aynı |
| En düşük gıda stoğu (bps) | 12.926 | 12.926 | 13.071 | 13.071 | 13.093 | 13.093 |
| Kurtarma | 0 | 0 | 0 | 0 | 0 | 0 |
| Bağımsız <%5 ayı medyan (min–max); hiç inmeyen | 455 (370–485); 29 | 189 (185–190); 20 | —; 50 | —; 50 | —; 50 | —; 50 |
| Satın alma ilk 24 ay / toplam | 1.046 / 28.968 | 3.165 / 33.460 | 974 / 26.314 | 2.985 / 29.014 | 1.138 / 25.963 | 2.994 / 29.133 |
| Son 120 ay: satın alma / kurdurma | 5.406 / 74 | 5 / 94 | 4.135 / 95 | 2 / 101 | 4.140 / 119 | 0 / 131 |
| Son 120 ay: satın almaya / kurdurmaya / sahibine (milyon TL) | 65,4 / 0,48 / 408,6 | 0,10 / 0,61 / 775,8 | 62,8 / 0,53 / 372,7 | 0,01 / 0,56 / 774,0 | 65,4 / 0,81 / 380,7 | 0,00 / 0,89 / 789,6 |
| Firma kasası 380. → 500. ay (milyon TL) | 438 → 699 | 783 → 794 | 374 → 695 | 780 → 787 | 385 → 687 | 796 → 802 |

Okuma (sayı ayarlanmadı):
- **Kural A yoğunlaşmayı her dağılımda çözüyor:** en büyük pay en çok %26–32, hiçbir oyunda
  %50'yi geçmiyor; 240. ayda 50/50 oyunda 5 firma. Kazanan hâlâ çoğunlukla firma 0 (en iyi
  verim), b'de firma 1 de 20 oyun alıyor.
- **2.7 yakıt fiyatı eğimini düzeltti:** kömürü kıt bölgede yakıt artık pahalı (b'de yoksul
  681–734, zengin 619–629; b''de 827–892 / 619–628). Isınma, gıda, kurtarma değişmiyor.
  Sahiplik üretimi değiştirmediği için A ısınma ve fiyat sayılarını bit bit aynı bırakıyor.
- **b ve b''de bağımsızlar 500 ayda %5'in altına hiç inmiyor** (iki kuralda da), ama son 120
  ayda satın alma neredeyse yok: kalan bağımsız seviyeler geri ödeme sınırını geçemeyen
  işler (sebep ölçülmedi).
- **"Firmanın işsiz parası" A ile öne çekiliyor:** bütün satın almalar oyunun ilk yarısında
  bitiyor; son 120 ayda para sahibine gidiyor (gönderilen oyunda da). Bu ayrı bir karar.

**Doğrulanamayan.** 1.200 aylık oyun; pay 1.600 / 4.800 ve (c) dağılımı 2.7 + 2.8 ile;
"en ucuz + taşıma" çok adımlı yolları saymıyor (bir adım taşıma ücreti); b ve b''de satın
alınmayan bağımsız seviyelerin sebebi.

---

### 4.6 Tam mal ağacı (3. aşama denemesi; ağaç testte, gönderilen oyun gıda + tahıl)

**Durum (2026-12-03).** Kullanıcı 1960–70'lerin mallarıyla, her zincirin en temel ham
maddesine indiği bir ağaç istedi. Ağaç **yalnız veriyle** kuruldu (`tests/tree.rs`,
`TREE` dizgisi); iki küçük kod genellemesi gerekti (aşağıda 3.1 ve 3.2).
`scenarios/food.json` yine yalnız gıda + tahıl; `company-trace check` yeniden kayıt
olmadan **100/100**. Commit yok; yamalar `target/backup/step3.N.patch` (birikimli
`git diff`) ve `step3.N-untracked.tgz` (`tests/tree.rs`).

**Ağaç** (20 tür; döngüsüz: madenler ve kuyular çelik ürünü istemez, tür tablosu döngüyü
reddeder). Sıra veridekidir (tür numarası).

| # | Mal | Neyden (bir birim için) | Kim yapar | Kim alır |
|---|---|---|---|---|
| 0 | gıda | tahıl 0,7 + meyve 0,4 | gıda tesisi | haneler: `Supply::Food` (temel ihtiyaç) |
| 1 | tahıl | gübre 0,1 + alet 0,02; bölge kaynağı `grain` | tarla | gıda tesisi |
| 2 | meyve | gübre 0,1 + alet 0,02; kaynak `fruit` | meyve bahçesi | gıda tesisi |
| 3 | ısınma yakıtı | kömür 1 | yakıt deposu | haneler: `Supply::Heating` (temel ihtiyaç, pay 2.600) |
| 4 | kömür | patlayıcı 0,05; kaynak `coal` | kömür ocağı | yakıt deposu, çelik fabrikası |
| 5 | demir cevheri | patlayıcı 0,05; kaynak `iron` | demir ocağı | çelik fabrikası |
| 6 | ham petrol | —; kaynak `oil` | petrol kuyusu | kimya tesisi |
| 7 | kimyasal | ham petrol 1,2 | kimya tesisi | gübre, patlayıcı, plastik fabrikaları |
| 8 | gübre | kimyasal 1 | gübre fabrikası | tarla, meyve bahçesi, pamuk tarlası |
| 9 | patlayıcı | kimyasal 1 | patlayıcı fabrikası | kömür ve demir ocakları |
| 10 | plastik | kimyasal 1 | plastik fabrikası | ev eşyası fabrikası |
| 11 | çelik | demir cevheri 1,5 + kömür 1 | çelik fabrikası | alet atölyesi, ev eşyası ve mobilya fabrikaları |
| 12 | alet | çelik 1 | alet atölyesi | tarla, bahçe, pamuk tarlası |
| 13 | ev eşyası | çelik 0,1 + plastik 0,1 | ev eşyası fabrikası | haneler: sepet (pay 1.800) |
| 14 | pamuk | gübre 0,05 + alet 0,01; kaynak `cotton` | pamuk tarlası | dokuma fabrikası |
| 15 | kumaş | pamuk 1 | dokuma fabrikası | konfeksiyon |
| 16 | giysi | kumaş 1 | konfeksiyon | haneler: sepet (pay 2.500) |
| 17 | tomruk | —; kaynak `timber` | orman işletmesi | hızar |
| 18 | kereste | tomruk 1,2 | hızar | mobilya fabrikası (ileride konut, aşağıda) |
| 19 | mobilya | kereste 0,5 + çelik 0,02 | mobilya fabrikası | haneler: sepet (pay 1.200) |

Katmanlar (ay içindeki sıra, 3.11): gıda, yakıt, ev eşyası, giysi, mobilya 0; tahıl,
meyve, kumaş, plastik, kereste 1; pamuk, tomruk 2; gübre, alet 3; çelik 4; kömür, demir 5;
patlayıcı 6; kimyasal 7; ham petrol 8. Zincir yukarı her adım bir ay gecikmedir: ham petrolün
etkisi gıdaya ~8 ayda ulaşır (petrol → kimyasal → gübre → tarla → tahıl → gıda).

**Kararlar** (belirsiz yerde bugünkü gıdaya ve Victoria 3'e en yakın olan seçildi):

1. **Kaynaklı tür girdi alabilir** (3.1). Kaynak (`resource`) artık girdisiz türe bağlı değil:
   gübre ve alet kullanan tarla, patlayıcı kullanan ocak. Üretim bugünkü formülün kendisi:
   `min(hedef, işçi × verim × kaynak × hasat, kasa / dış bedel, girdilerin yettiği)`; kaynak
   verimi türün bölgedeki `output_per_worker`'ına zaten giriyordu (`kinds.rs`
   `FacilityType::rules`). Hasat bağı (`yield_from`) girdisiz **ya da kaynaklı** türde olur;
   girdili türün koşulları da hasadı alır ve hasat yoksa yeniden başlanamaz
   (`setup::plant_conditions`). Sipariş kuralı girdili her türde zorunlu kaldı. Zincirdeki
   yer ayrıca kod istemedi: katman, malı kullananlardan çıkar (gübre tarladan sonra çalışır);
   başlangıç da genel (`open_types` en derin katmandan kurar, tarlanın fiyatına gübrenin
   başlangıç fiyatı girer).
2. **Sepet malı** (3.2). Malda `"basket": { "share_bps": N }`. Arz beslemez ve girdi
   değildir (ikisi de reddedilir). Victoria 3'te nüfus temel dışı malları kalan parasıyla
   alır; gıdadaki "ihtiyaç × paranın yettiği" kuralına en yakın karşılığı: **talep =
   buradaki kişiler (gıda ihtiyacı) × kişi başı bir birim × `remaining_bps`** (toplumun
   "temel ihtiyaçtan sonra kalan paranın sepetin kalanına yetme oranı",
   `IncomeReport.remaining_bps`; toplum crate'i değişmedi). Para tarafı ısınmanın aynısı,
   yalnız temel ihtiyaç yerine sepetten: başlangıçta bütün tesisin fiyatı `basket_rest`'ten
   düşülür (temel ihtiyaç değişmez), her ay tesis fiyatıyla sepete geri eklenir; yani
   başlangıçta sepet birebir senaryonun, hanenin örtük ödemesi (satış × fiyat) sepetteki
   tutarla aynı sayı; hiçbir şey iki kez ödenmez. Pay `essentials_bps`'in eşi: bir birimin
   başlangıç fiyatı = pay × (sepet − temel ihtiyaç); tesisin dış girdi bedeli her bölgede
   buna göre kurulur (`setup::calibrate`, 2.7'deki ülke dayanağıyla). Doğrulama: pay 1–10.000,
   **bütün sepet mallarının payları toplamı ≤ 10.000** (temel dışı sepeti aşamaz, böylece
   `basket_rest` eksiye düşemez); başlangıçta pay tesisin kendi maliyetine yetmezse
   `InvalidStart`. Hesap kontrolü (`books::is_sale_real`): sepet malının ihtiyacı buradaki
   kişilerdir ve ödenen, temel ihtiyaçtan sonra sepete kalan parayı aşamaz
   (`ödenen × (sepet − temel) ≤ kalan para × fiyat`).
3. **Ortak tip:** `kinds::Households { Nobody, Need(Feed), Basket }` ve `StartShare
   { Essentials, Basket }`; satış, başlangıç talebi, kişi başı bedel ve kalibrasyon bunlardan
   geçer. Gönderilen oyunda ikisi de bugünkü yolu verir (iz 100/100).
4. **Kod dışında kalan, küçük olmayan ihtiyaç bulunmadı.** Bulunan küçük kusurlar aşağıda
   "Göndermek için eksikler".

**Yapılanlar** (TDD; her parçada önce testler, sonra kod; iz yeniden kaydedilmeden 100/100;
`clippy` temiz):

- [x] **3.1 Girdili kaynak türü.** `catalog` kaynağı girdili türde kabul eder; `kinds`
  hasat bağını kaynaklı türde kabul eder; `setup::plant_conditions` hasadı alır. Testler:
  `catalog::a_resource_type_may_take_inputs` (eski `only_a_type_without_inputs_has_a_resource`
  yerine: o ret bu özelliğin kendisiydi), `kinds::a_resource_type_with_inputs_may_follow_a_harvest`,
  `setup::a_plant_with_inputs_takes_its_harvest`,
  `setup::a_farm_with_inputs_starts_with_its_inputs_and_follows_the_harvest`. Var olan
  `plant_conditions` testleri yalnız yeni argümanı (10.000) aldı.
  Mutasyonlar (geri alındı, dosyalar bayt bayt aynı): kaynak reddi geri → `a_resource_type_may_take_inputs`;
  hasat bağı yalnız girdisizde → 3 test; girdili türde hasat hep normal →
  `a_farm_with_inputs_…`; hasatsız yeniden başlama serbest → `a_plant_with_inputs_takes_its_harvest`.
- [x] **3.2 Sepet malı.** `catalog::BasketRules`, `FacilityType.basket_bps`,
  `Households`, `StartShare`, `setup::household_costs`, `month::household_sale`,
  `books::is_sale_real`. Testler: `catalog::a_basket_share_comes_from_the_data`,
  `kinds::basket_goods_are_checked`, `setup::a_basket_good_is_taken_out_of_the_basket_only`,
  `month::chain::tests::a_basket_good_is_bought_with_the_remaining_income`. Mutasyonlar:
  sepet talebi `essentials_bps` ile → `a_basket_good_is_bought_…`; pay toplamı sınırı 2 kat →
  `basket_goods_are_checked`; sepetten düşülmez, hedef temel ihtiyaçtan, ay sepetine eklenmez
  (3 ayrı) → `a_basket_good_is_taken_out_…`; katalog payı okumaz →
  `a_basket_share_comes_from_the_data`; hesap kontrolünde sepet ihtiyacı ısınmadan, kalan para
  0 ya da yarım (3 ayrı) → `tree::the_whole_tree_runs_from_data_alone` (defter hatası).
- [x] **3.3 Ağaç testi** `tests/tree.rs::the_whole_tree_runs_from_data_alone`: ağacın JSON'u
  gönderilen ortak kurallarla birleşir; baseline, yedi bölge, 120 ay; kodun aylık defteri ve
  testin bağımsız mal/kasa/girdi hesabı her ay her tesiste tutar; 20 malın hepsi üretilir ve
  kullanılır (ara mal girdi olarak, tüketim malı hanelere); 24. aydan sonra en düşük gıda
  karşılaması %141,9, ısınma %141,8; üç sepet malı yedi bölgenin hepsinde satılır.

**Test sayısı:** 293 → 301 (+8: `catalog` +1 (bir test yerini aldı), `kinds` +2, `setup` +3,
`month::chain` +1, `tests/tree.rs` +1). `ignore` yok.

**Sayıların seçimi** (oyun değerleri, kaynakla doğrulanmadı; geçsin diye ayarlanmadı):

- *İşgücü:* bugün gıda + tahıl bölge başına ~550 genel iş. Verimler, bütün ağacın başlangıç
  işleri en yoksul bölgede bile senaryonun genel işlerinin (baseline 1.815) altında kalsın
  diye seçildi: baseline başlangıcında bölge başına 1.047 (Ege) … 1.292 (Doğu) iş.
- *Dış girdi:* modellenen girdi, dış girdinin bir kısmının yerini alır (3.9): gıdada 328 →
  250 (tahıl + meyve), tarlada 200 → 100 (gübre + alet). Sonuç: başlangıç gıda fiyatı
  bölgeye göre 1.091–1.199 kuruş (bugün 1.163).
- *Miktarlar:* gıda = tahıl 0,7 + meyve 0,4; çelik = cevher 1,5 + kömür 1; ocaklar
  0,05 patlayıcı; tarlalar 0,1 gübre + 0,02 alet (pamukta yarısı); mobilya kereste 0,5 +
  çelik 0,02 ("az miktar çelik").
- *Paylar:* ısınma 2.600 (önceki deneyler). Sepet payları temel dışı sepetin (baseline
  40 − 24 = 16 TL) payıdır: giysi 2.500 (4 TL ≈ bütün sepetin %10'u), ev eşyası 1.800, mobilya
  1.200; toplam 5.500, temel dışı sepetin %45'i modellenmemiş harcamalara (hizmet, ulaşım …)
  kalır. Her pay, başlangıcın her bölgede kurulduğu en düşük payın üstünde seçildi
  (`s5/model.py` ile kabaca; altında `InvalidStart`). Toplam sınırı (≤10.000) doğrulamada.
- *Kaynaklar* (Mar, Ege, Akd, İçA, Kar, Doğ, GDo; bps): tahıl 9.000 11.000 10.000 13.000
  8.000 9.000 12.000; meyve 9.000 14.000 13.000 8.000 10.000 6.000 9.000; kömür (b′) 2.500
  25.000 2.500 10.000 25.000 2.500 2.500; demir 3.000 … İç Anadolu ve Doğu 20.000; petrol
  Marmara 15.000, Güneydoğu 20.000, diğerleri 3.000; pamuk Ege, Akdeniz, Güneydoğu 15.000,
  diğerleri 4.000; tomruk Karadeniz ve Akdeniz 18.000, diğerleri 4.000.

**JSON** (`tests/tree.rs`'teki `TREE`; ortak kurallar `scenarios/food.json`'dan):

```json
{
  "goods": [
    { "id": "food", "name": "gıda", "trade": "local", "feeds": { "supply": "food" } },
    { "id": "grain", "name": "tahıl", "trade": { "freight": 15 } },
    { "id": "fruit", "name": "meyve", "trade": { "freight": 20 } },
    { "id": "heating_fuel", "name": "ısınma yakıtı", "trade": "local",
      "feeds": { "supply": "heating", "essentials_bps": 2600 } },
    { "id": "coal", "name": "kömür", "trade": { "freight": 40 } },
    { "id": "iron_ore", "name": "demir cevheri", "trade": { "freight": 40 } },
    { "id": "crude_oil", "name": "ham petrol", "trade": { "freight": 30 } },
    { "id": "chemicals", "name": "kimyasal", "trade": { "freight": 25 } },
    { "id": "fertilizer", "name": "gübre", "trade": { "freight": 20 } },
    { "id": "explosives", "name": "patlayıcı", "trade": { "freight": 25 } },
    { "id": "plastics", "name": "plastik", "trade": { "freight": 20 } },
    { "id": "steel", "name": "çelik", "trade": { "freight": 40 } },
    { "id": "tools", "name": "alet", "trade": { "freight": 30 } },
    { "id": "durables", "name": "ev eşyası", "trade": "local", "basket": { "share_bps": 1800 } },
    { "id": "cotton", "name": "pamuk", "trade": { "freight": 15 } },
    { "id": "cloth", "name": "kumaş", "trade": { "freight": 15 } },
    { "id": "clothing", "name": "giysi", "trade": "local", "basket": { "share_bps": 2500 } },
    { "id": "logs", "name": "tomruk", "trade": { "freight": 30 } },
    { "id": "lumber", "name": "kereste", "trade": { "freight": 20 } },
    { "id": "furniture", "name": "mobilya", "trade": "local", "basket": { "share_bps": 1200 } }
  ],
  "facilities": [
    { "id": "food_plant", "name": "gıda tesisi", "output": "food",
      "inputs": [ { "good": "grain", "amount_bps": 7000 }, { "good": "fruit", "amount_bps": 4000 } ],
      "output_per_worker": 28, "outside_cost": 250, "job": "general", "core_crew": 6,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "grain_farm", "name": "tarla", "output": "grain",
      "inputs": [ { "good": "fertilizer", "amount_bps": 1000 }, { "good": "tools", "amount_bps": 200 } ],
      "output_per_worker": 80, "outside_cost": 100, "job": "general", "core_crew": 0,
      "resource": "grain", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "orchard", "name": "meyve bahçesi", "output": "fruit",
      "inputs": [ { "good": "fertilizer", "amount_bps": 1000 }, { "good": "tools", "amount_bps": 200 } ],
      "output_per_worker": 50, "outside_cost": 100, "job": "general", "core_crew": 0,
      "resource": "fruit", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "fuel_plant", "name": "yakıt deposu", "output": "heating_fuel",
      "inputs": [ { "good": "coal", "amount_bps": 10000 } ],
      "output_per_worker": 150, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "coal_mine", "name": "kömür ocağı", "output": "coal",
      "inputs": [ { "good": "explosives", "amount_bps": 500 } ],
      "output_per_worker": 200, "outside_cost": 80, "job": "general", "core_crew": 2,
      "resource": "coal",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "iron_mine", "name": "demir ocağı", "output": "iron_ore",
      "inputs": [ { "good": "explosives", "amount_bps": 500 } ],
      "output_per_worker": 200, "outside_cost": 80, "job": "general", "core_crew": 2,
      "resource": "iron",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "oil_well", "name": "petrol kuyusu", "output": "crude_oil",
      "output_per_worker": 150, "outside_cost": 100, "job": "general", "core_crew": 2,
      "resource": "oil",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "chemical_plant", "name": "kimya tesisi", "output": "chemicals",
      "inputs": [ { "good": "crude_oil", "amount_bps": 12000 } ],
      "output_per_worker": 100, "outside_cost": 100, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "fertilizer_plant", "name": "gübre fabrikası", "output": "fertilizer",
      "inputs": [ { "good": "chemicals", "amount_bps": 10000 } ],
      "output_per_worker": 150, "outside_cost": 50, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "explosives_plant", "name": "patlayıcı fabrikası", "output": "explosives",
      "inputs": [ { "good": "chemicals", "amount_bps": 10000 } ],
      "output_per_worker": 50, "outside_cost": 100, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "plastics_plant", "name": "plastik fabrikası", "output": "plastics",
      "inputs": [ { "good": "chemicals", "amount_bps": 10000 } ],
      "output_per_worker": 80, "outside_cost": 80, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "steel_mill", "name": "çelik fabrikası", "output": "steel",
      "inputs": [ { "good": "iron_ore", "amount_bps": 15000 }, { "good": "coal", "amount_bps": 10000 } ],
      "output_per_worker": 60, "outside_cost": 200, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "tool_works", "name": "alet atölyesi", "output": "tools",
      "inputs": [ { "good": "steel", "amount_bps": 10000 } ],
      "output_per_worker": 30, "outside_cost": 200, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "durables_plant", "name": "ev eşyası fabrikası", "output": "durables",
      "inputs": [ { "good": "steel", "amount_bps": 1000 }, { "good": "plastics", "amount_bps": 1000 } ],
      "output_per_worker": 300, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "cotton_farm", "name": "pamuk tarlası", "output": "cotton",
      "inputs": [ { "good": "fertilizer", "amount_bps": 500 }, { "good": "tools", "amount_bps": 100 } ],
      "output_per_worker": 300, "outside_cost": 30, "job": "general", "core_crew": 0,
      "resource": "cotton", "yield_from": "food",
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "weaving_mill", "name": "dokuma fabrikası", "output": "cloth",
      "inputs": [ { "good": "cotton", "amount_bps": 10000 } ],
      "output_per_worker": 400, "outside_cost": 20, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "clothing_factory", "name": "konfeksiyon", "output": "clothing",
      "inputs": [ { "good": "cloth", "amount_bps": 10000 } ],
      "output_per_worker": 300, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "forestry", "name": "orman işletmesi", "output": "logs",
      "output_per_worker": 300, "outside_cost": 20, "job": "general", "core_crew": 2,
      "resource": "timber",
      "start": { "size_bps": 10000, "own_input_bps": 10000 } },
    { "id": "sawmill", "name": "hızar", "output": "lumber",
      "inputs": [ { "good": "logs", "amount_bps": 12000 } ],
      "output_per_worker": 300, "outside_cost": 20, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } },
    { "id": "furniture_factory", "name": "mobilya fabrikası", "output": "furniture",
      "inputs": [ { "good": "lumber", "amount_bps": 5000 }, { "good": "steel", "amount_bps": 200 } ],
      "output_per_worker": 300, "outside_cost": 0, "job": "general", "core_crew": 2,
      "start": { "size_bps": 10000, "own_input_bps": 10000 },
      "orders": { "spare_bps": 5000, "speed_bps": 2500 } }
  ],
  "regions": {
    "marmara": { "grain": { "yield_bps": 9000 }, "fruit": { "yield_bps": 9000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 15000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 4000 } },
    "ege": { "grain": { "yield_bps": 11000 }, "fruit": { "yield_bps": 14000 },
      "coal": { "yield_bps": 25000 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 15000 }, "timber": { "yield_bps": 4000 } },
    "akdeniz": { "grain": { "yield_bps": 10000 }, "fruit": { "yield_bps": 13000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 15000 }, "timber": { "yield_bps": 18000 } },
    "ic_anadolu": { "grain": { "yield_bps": 13000 }, "fruit": { "yield_bps": 8000 },
      "coal": { "yield_bps": 10000 }, "iron": { "yield_bps": 20000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 4000 } },
    "karadeniz": { "grain": { "yield_bps": 8000 }, "fruit": { "yield_bps": 10000 },
      "coal": { "yield_bps": 25000 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 18000 } },
    "dogu_anadolu": { "grain": { "yield_bps": 9000 }, "fruit": { "yield_bps": 6000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 20000 }, "oil": { "yield_bps": 3000 },
      "cotton": { "yield_bps": 4000 }, "timber": { "yield_bps": 4000 } },
    "guneydogu_anadolu": { "grain": { "yield_bps": 12000 }, "fruit": { "yield_bps": 9000 },
      "coal": { "yield_bps": 2500 }, "iron": { "yield_bps": 3000 }, "oil": { "yield_bps": 20000 },
      "cotton": { "yield_bps": 15000 }, "timber": { "yield_bps": 4000 } }
  }
}
```

**Deney** (karalama klasöründe `s5/`, depoda değil: `s5/crate` = çalışma ağacının kopyası +
yalnız okuyan bir satın alma tanısı; `s5/exp` ağacı `s5/tree.rs`'in `TREE` dizgisinden okur,
dizgi depodakiyle aynı). 50 oyun (10 senaryo + 40 geliştirme dünyası, tohum 47) × 500 ay,
firmalı gönderilen kurallar; ölçümler 24. aydan sonra; "bugün" = gönderilen gıda + tahıl
(çalışma ağacındaki E + 2.7 + 2.8 ile; tanısız kopyayla aynı sayılar, tanı oyunu
değiştirmiyor).

| | bugün | ağaç |
|---|---|---|
| Başlangıç hatası | 0 | 0 |
| En düşük gıda stoğu (min / medyan, bps) | 12.911 / 13.738 | 13.096 / 13.555 |
| Ort. gıda fiyatı (kuruş) | 1.174,1 | 1.111,1 (−%5,4) |
| Isınma, bölge-ay min / medyan; 3 ay üst üste <%95 | — | %129,8 / %144,0; 0 |
| Sepet malları (her biri): stok ÷ talep min / medyan; satış ÷ talep | — | %107,5 / %150,0; her bölge-ayda %100 |
| Dış parayla kurtarma (tesis-ay) | 0 | 93 (91 Doğu Anadolu orman işletmesi; 2 patlayıcı: biri Doğu Anadolu, biri **Ege** (dev-05-away, 381. ay); çoğu away/mixed dünyaları: dev-31-mixed 28, dev-07-away 26, dev-04-away 26) |
| En büyük firmanın satış payı, son 60 ay (en çok / ort.) | %26,1 / %22,1 | %27,8 / %20,8 |
| Kazanan firma (0…4) | 35 / 10 / 5 / 0 / 0 | 46 / 3 / 1 / 0 / 0 |
| 240. / 500. ayda 5 firmanın da seviyesi var | 50 / 50 | 50 / 50 |
| Bağımsızların <%5'e indiği ay | medyan 226 (217–244); 10 oyunda hiç | 50 oyunun hiçbirinde inmiyor |
| Bağımsız seviye, 380. / 500. ay (50 oyun) | 410 / 410 | 105.757 / 71.158 |
| Son 120 ay: satın alma / kurdurma | 2 / 46 | 26.462 / 500 |
| Son 120 ay: satın almaya / kurdurmaya / sahibine (milyon TL) | 0,03 / 0,51 / 559,4 | 217,4 / 1,37 / 455,4 |
| Firma kasası toplamı 380. → 500. ay (milyon TL) | 579,8 → 635,4 | 804,1 → 1.285,7 |

Mal başına (ağaç; ticaret = bölgeler arası taşınan ÷ üretim; fiyat farkı = ay başına (en
pahalı − en ucuz) ÷ en ucuz bölge, ortalama; 500. ayda seviye ve firmalardaki payı):

| Mal | Ticaret | Fiyat farkı | Ort. fiyat | 500. ay seviye (firmada) |
|---|---|---|---|---|
| gıda | %0,0 | %11,7 | 1.111 | 14.440 (%90) |
| tahıl | %11,8 | %24,6 | 355 | 16.262 (%62) |
| meyve | %12,8 | %47,2 | 451 | 15.759 (%31) |
| ısınma yakıtı | %0,0 | %28,0 | 690 | 14.166 (%100) |
| kömür | %13,1 | %122,1 | 274 | 12.651 (%42) |
| demir cevheri | %12,7 | %98,9 | 285 | 10.814 (%18) |
| ham petrol | %8,4 | %148,5 | 296 | 11.404 (%38) |
| kimyasal | %12,0 | %61,3 | 580 | 15.766 (%94) |
| gübre | %16,1 | %42,5 | 741 | 6.744 (%87) |
| patlayıcı | %19,9 | %39,9 | 980 | 5.589 (%41) |
| plastik | %17,5 | %36,8 | 843 | 7.213 (%43) |
| çelik | %17,1 | %42,8 | 1.128 | 13.612 (%97) |
| alet | %17,6 | %26,0 | 1.834 | 6.604 (%41) |
| ev eşyası | %0,0 | %12,6 | 321 | 14.598 (%100) |
| pamuk | %9,7 | %73,0 | 151 | 13.268 (%49) |
| kumaş | %14,4 | %47,3 | 210 | 13.001 (%100) |
| giysi | %0,0 | %20,6 | 434 | 14.598 (%100) |
| tomruk | %12,5 | %180,8 | 95 | 10.878 (%20) |
| kereste | %17,8 | %82,1 | 178 | 9.064 (%94) |
| mobilya | %0,0 | %23,2 | 219 | 14.598 (%100) |

**Kâr payı birikmesi** (son malın ortalama fiyatı ÷ içerdiği ham malların ortalama fiyatı;
ham = yedi kaynak malı, miktarlar zincirden): gıda 1.111 / 484 = 2,29×; ısınma yakıtı 690 / 292
= 2,36×; ev eşyası 321 / 110 = 2,91×; giysi 434 / 176 = 2,46×; mobilya 219 / 72 = 3,04×. Fark
işçilik, dış girdi ve her adımda %8,75 normal kâr payıdır; zincir uzadıkça büyüyor (mobilya:
tomruk → kereste → mobilya, artı çelik zinciri).

**Zincir zincir** (ağaç, 50 oyun):
- *Gıda* (tahıl + meyve ← gübre + alet): gıda bozulmuyor (en düşük stok bugünden yüksek,
  fiyat %5,4 düşük). Tahıl ve meyve %12–13 taşınıyor; meyvede bölge farkı %47.
- *Isınma* (kömür ← patlayıcı): en düşük %129,8, 3 ay üst üste %95 altı yok; yakıtın bölge
  farkı %28 (kömürün %122).
- *Çelik / kimya:* çelik ve kimyasal tesislerinin %94–97'si firmalarda; çelik %17 taşınıyor.
- *Tekstil* (pamuk → kumaş → giysi): giysi her bölge-ayda talebin tamamı kadar satılıyor;
  pamuk %9,7, kumaş %14,4 taşınıyor; pamuk fiyat farkı %73; kumaş ve giysi %100 firmalarda,
  pamuk %49.
- *Mobilya* (tomruk → kereste; kereste + çelik → mobilya): mobilya her bölge-ayda tam
  satılıyor; tomruk fiyat farkı en büyük (%181), kereste %17,8 taşınıyor; ormanların yalnız
  %20'si firmalarda. Kurtarmaların 91'i Doğu Anadolu orman işletmesinde (tomruk 4.000);
  sebebi ölçülmedi (olası: zengin bölgelerin ucuz tomruğu yoksul ormanın fiyatını
  maliyetinin altına itiyor).
- *Ev eşyası* (çelik + plastik): her bölge-ayda tam satılıyor; %100 firmalarda.

**Açık soru: geç oyunda bağımsız seviye ve kasası olan firmalar neden almıyor?**
(Tanı: 380–500. ay, her firma × bağımsız seviyesi olan her tesis × her ay için satın alma
teklifinin neden olmadığı; `purchase::offer`'ın sınırları sırasıyla.)

- **Bugünkü oyunda: geri ödeme sınırı, az farkla.** 10 oyunda Marmara tarlasında 410 bağımsız
  seviye kalıyor; 6.050 firma-tesis-ayın hepsinde teklif `payback_months` 96'yı geçiyor
  (p10 / medyan / p90: 98 / 102 / 112 ay; o tesisin medyan geri ödemesi 108). Kasa yetmemesi
  0, kazanç yokluğu 0, satılık olmayan 0. Fiyat defter değerinin %110'u
  (`price_bps` 11.000), yıllık kâr defter değerinin ~%13'ü; 96 ayın sınırı yıllık
  ~%13,75 ister (1,1 × 12 / 96). `wanted` yalnız kurdurmayı etkiler, satın almayı değil.
- **Ağaçta firmalar geç oyunda alıyor; sınır ayda bir iş.** Son 120 ayda 26.462 satın alma +
  500 kurdurma; firma-ayların 26.962'sinde iş var (en çok 5 × 120 × 50 = 30.000). Geçerli
  teklifi olup iş yapmayan firma-ay yalnız 2.323 (turlarda kaybeden ya da eşitlikte kapanan).
  Kasa hiçbir teklifte yetersiz değil; kasa yine büyüyor (804 → 1.286 milyon TL), çünkü kâr
  payı ve satılık seviye birikimi ayda bir işten hızlı.
- **Kalan bağımsızlar (500. ayda 71.158 seviye) geri ödemeyi geçemeyen işler:** teklif
  satırlarının 1,42 milyonu `payback > 96` (medyan 140 ay, p90 285), 33.139'u "kazanç yok"
  (hepsinde tesisin son 12 ay kârı ≤ 0), 6.065'i satılık değil (yapımda). Tür × bölgeye göre
  sınırı geçemeyenler kaynağı **yoksul** bölgelerin ham tesisleri: demir ocağı 161–179 ay
  (yoksul beş bölge), petrol 168–280, tomruk 159–249, kömür 132–137, pamuk 123–133; ayrıca
  patlayıcı (125–391) ve alet (99–550) bazı bölgelerde. Yıllık kâr ÷ defter değeri (medyan):
  demir %7,6, petrol %7,2, tomruk %7,2, patlayıcı %5,6, kömür %9,6; işleme tesislerinde
  %12–16. Zengin bölgelerin ham tesislerinde sınırı geçemeyen teklif yok (hepsi alınmış).
- **Sonuç:** sebep fiyat ya da `wanted` değil, **geri ödeme sınırı**: yoksul kaynaklı tesis,
  ucuz dış alımla rekabet ettiği için defter değerine göre az kâr ediyor. Bugünkü oyunda
  bu tek tarla, ağaçta onlarca tür × beş yoksul bölge; bu yüzden bağımsızlar %5'in altına
  hiç inmiyor ve firmalar ayda bir iş sınırına dayandığı için kasa yine birikiyor.

**Ertelenen mallar** (yazıldı, yapılmadı):

| Mal | Neyden | Ne gerekir |
|---|---|---|
| mermi, top | çelik + patlayıcı | alıcı olarak devlet (bugün yok); devlet bütçesi ve talep kuralı |
| konut | çelik + çimento + kereste | stok modeli (3.4): konut stoğu, eskime, örtük konut alıcısı, `Feed::Housing` hâlâ reddediliyor; çimento zinciri (kireç taşı + kömür). **Kereste bugün ağaçta, konut aşamasına ayrılmış kerestedir.** |
| elektrik | kömür ya da akaryakıt | yerel, depolanamayan mal (tür başına stok yedeği); "ya da" için yöntemler (3.1.6); akaryakıt (rafineri) zinciri |
| otomobil | çelik + plastik + makine | hanenin bölgeler arası alımı (3.3.6); makine zinciri (çelik + elektrik); az akışlarda birim seçimi (6.1.7) |

**Göndermek için eksikler** (kod gerektirenler küçük, karar gerektirenler kullanıcının):
- Kanonik iz yeniden kaydedilmeli (gönderilen tür listesi değişir).
- Sayılar (paylar, verimler, kaynaklar) kullanıcının kararı; deney tek bir takımla yapıldı.
- Doğu Anadolu ormanının kurtarılması (away/mixed) incelenmeli.
- Bağımsızlar ağaçta hiç bitmiyor ve firma kasası yine büyüyor: "firmanın işsiz parası"
  (6.1.10) yalnız biçim değiştirdi (ayda bir iş sınırı + yoksul bölge geri ödemesi).
- Kaynak her bölgede zorunlu çarpan (3.7); "hiç demiri olmayan bölge" hâlâ yok (yoksul =
  3.000–4.000 bps).
- İş türleri: hepsi genel (çelik, kimya teknik olmalı; 3.6, `staff.rs` tek havuz).
- Sayfa: ham mal grafikleri "girdisiz" türleri topluyor; girdili kaynak türleri (tarla,
  ocaklar, pamuk) orada değil, işleme türleri arasında görünür. İz okuyucusu da girdisiz /
  girdili ayrımını kullanıyor (gönderilen oyunda etkisiz).
- Sepet malının kıtlığı refaha geçmez (toplum arayüzü, 6.2); deneyde kıtlık hiç olmadı.
- Zincir 9 katman: ham petrolün etkisi gıdaya ~8 ayda ulaşır; kamçı etkisi ölçülmedi.

**Doğrulanamayan.** 1.200 aylık oyun; ağaç testi yalnız baseline (deney 50 oyunu kapsar);
orman kurtarmasının sebebi; sepet fiyatının `remaining_bps`'e geri etkisi (gözlenen: sepet
malları talebin hep tamamı kadar satıldı); başka pay / verim takımları; firmasız kural
takımıyla ağaç.

#### Doğu ormanının kurtarılması: teşhis (s6; kod değişmedi)

Karalama `s6/` (çalışma ağacının kopyası + deney anahtarları); 50 oyun × 500 ay, firmalı.
Not: kurtarmaların 91'i Doğu orman işletmesi, patlayıcının biri Doğu, biri **Ege**
(dev-05-away, 381. ay). Yukarıdaki tabloda ilk yazılan "hepsi Doğu Anadolu" ikinci
patlayıcı için yanlıştı; tablo düzeltildi.

**Mekanizma (dev-04-away, Doğu ormanı).** (1) *Küçük pazar:* tomruk talebi 1. ayda 2.913,
150. ayda 1.576 birim. Talep = mobilya (5.227 → 4.679) × 0,5 kereste × 1,2 tomruk × hızarın
yerel payı × ormanın yerel payı; iki ucuz dış alım payı da `max_cheap_bps` sınırına (%25)
dayanıyor (kereste ve tomruk), yani 0,75 × 0,75 = %56. Kalibrasyon başlangıçta bu payları
~%93 saydı. Nüfus sabit (~5.950 kişi). (2) *Fiyatlanmayan kadro artığı:* fiyat 110, birim
maliyet 102 (işçilik 70,8 + dış girdi 20 + çekirdek kadro 10,8), kâr payı ayda ~126 TL.
Gerçek kadro 17 (gereken 15,1: 13,1 üretici + 2 çekirdek); artık ~2 işçi (üretici sayısının
yukarı yuvarlanması + 1 işlik kadro bandı) ayda ~160–170 TL. Sonuç: ayda ortalama −42 TL
(170–240. aylar). Fiyat maliyetten kurulduğu ve stok bol (%150) olduğu için hiç yükselmez.
(3) *Peşin üretim sarmalı:* kasa bir aylık maaşa (1.530 TL) inince dış girdi ödenemez,
üretim 3 ayda sıfıra iner (1.488 → 1.058 → 0), kasa çöker, 12 ayda bir kurtarılır
(~3.200–3.450 TL); kurtarmadan sonra 21–22 işe kadar alım yapıp 8–10 ayda yeniden batar.
Seviyeler 36 → 28; kapasitenin gideri yok, sorun boy değil. Patlayıcının iki vakası aynı
(8–10 işçi, aylık satış ~21–28 maaş).

**Genel kural (ölçüldü):** 240–500. ayda zarar eden 29 tesis-oyunun (21 patlayıcı, 8 Doğu
ormanı) hepsinin aylık satışı 30 maaşın altında; 30 maaş üstündeki 6.714 tesisin hiçbiri
zarar etmiyor. Bugünkü gıda + tahıl tesisleri hep 50 maaşın üstünde: kurtarma 0.

**Elenenler.** Yoksul verim tek başına sebep değil (aynı 4.000'lik Marmara, Ege, İç Anadolu,
Güneydoğu ormanları kârlı; daha yüksek verim işçiyi azaltıp artığın payını büyütür).
Göç/nüfus değil. Ücret primi hep %0. Kurtarılmasa küçük ve yaşar boy yok: kurtarma
kapatılınca orman kadrosuz kalır ve hiç dönmez (son seviye kapanmaz).

**`max_cheap_bps` aslında koruma:** %10 → kurtarma 0 (ama tahıl ticareti de değişir, iz
değişir); %50 → 14.255 kurtarma, yoksul ham tesislerin çoğu batar; %100 → 28.079. Yoksul
bölgenin ham tesisi ancak bu sınır sayesinde yaşıyor (Doğu tomruğu 110, dışarıdan 72).

**Ölçülen düzeltmeler** (ağaç; gıda stoğu en düşük, ısınma en düşük, üç sepet malı satış ÷
talep, en büyük firma payı en çok / ort.):

| | kurtarma | gıda | ısınma | sepet | firma payı | iz (gıda + tahıl) |
|---|---|---|---|---|---|---|
| bugünkü kurallar | 93 | 13.096 | 12.979 | %100 | 27,8 / 20,8 | 100/100 |
| A: dış kurtarma yok | 0 | 13.096 | 12.979 | %100 | 27,8 / 21,1 | 100/100 |
| A + kadrosuz tesis her ay bir adım küçülür | 0 | 13.096 | 12.979 | %100 | 27,8 / 20,9 | 100/100 |
| C: fiyat gerçek kadronun maliyetini taşır | 0 | 12.946 | 13.033 | %100 | 15,5 / 13,1 | 0/100 |

A'da 500. ayda 13 tesis kadrosuz (11 Doğu ormanı, 1 Doğu petrolü, 1 Doğu patlayıcısı);
alıcılar dışarıdan alıyor, mobilya her bölge-ayda tam satılıyor. A + küçülmede bunlar 1
seviyeye iniyor (son seviye kapanmıyor). C zararı kökten kaldırıyor (zarar eden tesis 0)
ama gıda fiyatını bugünkü oyunda %0,6, ağaçta %1,4 artırıyor ve ağaçta firma payını
yarıya indiriyor (sebebi ölçülmedi). Bugünkü oyunda kurtarma 50 oyunun ikisinde de (firmalı,
firmasız) hiç olmadığı için A ve küçülme izi değiştirmiyor (`company-trace check` 100/100).

**Bölgede hiç tesis olmaması** (bu paragraf koddan önce yazıldı; uygulanan biçim
aşağıda, "Kurtarma yok ve kaynağı olmayan bölge") Doğu ormanını kaldırır ama
patlayıcıyı (kaynaksız işleme tesisi) çözmez. Kod ister: `catalog::yields` eksik/0 kaynağı
kabul etmeli; `setup::open_types` türü atlamalı ve yerel alıcının girdi fiyatını ülke
dayanağı + taşımadan almalı ("girdinin üreticisi kurulmadı" hatası); `trade` yerel satıcısı
olmayan pazarı (bütün sipariş dış alım) bilmeli; rapor, sayfa ve iz okuyucusu bölgeden
bölgeye farklı tesis listesini taşımalı. `Local` bunu zaten destekliyor (`position` → None).
Oyun içinde tamamen kaybolma ise sıfır seviyeli tesis ister (3.8).

**Öneri.** A (+ küçülme) şimdi: Victoria 3'e en yakın, izi değiştirmiyor, kurtarmayı
sıfırlıyor. Kaynaksız bölge (verim 0) veri kararıyla birlikte ayrı adım. C ayrıca
düşünülmeli (kök sebep fiyatlanmayan kadro artığı) ama firma payı etkisi anlaşılmadan değil.
Doğrulanmayan: Victoria 3'te zarar eden binanın küçülme kuralı bu oturumda kaynaktan
kontrol edilmedi; 1.200 ay; A'da kadrosuz kalan seviyelerin firma defterlerine etkisi.

#### Kurtarma yok ve kaynağı olmayan bölge (s7; uygulandı, commit yok)

Kullanıcı iki Victoria 3 kuralını onayladı; ikisi de TDD ile yazıldı. Gönderilen oyun
(gıda + tahıl) değişmedi: `company-trace check` yeniden kayıt olmadan **100/100**, iz
biçimi aynı. Yamalar `target/backup/step3.5.patch` (1. parça) ve `step3.6.patch`
(birikimli, 2. parça) ile `step3.6-untracked.tgz`.

**1. parça: dış kurtarma yok; durmuş tesis küçülür ve kapanır.** Kural
`company-rivals-plan.md` "Seviyeli tek tesis" 9. kararda. Kısaca: kadrosu ve işi 0 olan
tesis her ay bir büyüme adımı kadar tam seviye kaybeder (bugünkü kaldırma sırası; eşit
firmalar adımı boşa çıkarırsa en az bir seviye kaldıran en küçük sayı), son seviye de
gider ve tesis kapanır. Kapanan ay bütün kasa ay başı defterine göre ödenir, kalan mal ve
girdiler hurdaya çıkar; kapalı tesisin işi, siparişi, satışı, alımı yoktur, fiyatı donar.
Yeniden açılma yazılmadı (gerekenler 9. kararda).

**2. parça: kaynağı olmayan bölge.**

- *Veri:* bölge tablosunda kaynak yazılmamışsa ya da verimi 0 ise kaynak orada yoktur
  (`catalog::yields`). Bir kaynağın hiçbir bölgede olmaması hatadır.
- *Tür:* kaynağı olmayan bölgede o türün tesisi yoktur (`FacilityType::is_present`).
  Listede kapalı tesis olarak durur: kapasite 0, seviye boyu 1, seviyesiz defter, kasa ve
  stok 0, fiyatı ülke dayanağı. Firmalar onu alamaz ve kuramaz (kapalı tesis büyümek
  istemez, alınacak seviyesi yok).
- *Başlangıç fiyatı:* bölgede olmayan girdi ülke dayanağıyla fiyatlanır (fiyatı olan
  bölgelerin en ucuz başlangıç fiyatı + bir adım taşıma). Dayanak fiyatlardan çıktığı
  için fiyat turları dayanak değişmeyene kadar sürer; en çok tür sayısı + 1 tur, oturmazsa
  hata.
- *Başlangıç hataları:* girdi bölgeye ulaşamıyorsa (yerel mal, ticaret kapalı ya da
  hiçbir yerde fiyatı yok) ya da hanelere satılan malın tesisi bölgede kurulamıyorsa
  açık bir başlangıç hatası verilir.
- *Başlangıç boyu:* türün olmadığı bölgelerin başlangıç talebi, türün bulunduğu
  bölgelere kaynağın verimi oranında (aşağı yuvarlanarak) eklenir
  (`setup::export_demands`). Üretici bölgeler böylece dışarıya satacakları kadarla
  kurulur; ek talep zincirde aşağı iner. Bu olmadan Doğu'nun hızarı ithal tomruğu
  bulamıyor, 24. ayda duruyordu.
- *Ticaret:* yerel satıcısı olmayan alıcı her şeyi dışarıdan, kıtlık alımı olarak alır;
  `max_cheap_bps` onu aç bırakmaz.

**Kanıt (testler).**

- `tests/tree.rs::the_tree_runs_with_absent_resources`, kaynak tablosuyla (orman Doğu ve
  Güneydoğu'da yok; petrol yalnız Marmara ve Güneydoğu'da; demir yalnız İç Anadolu ve
  Doğu'da; kömür yalnız Ege, Karadeniz ve İç Anadolu'da; pamuk yalnız Ege, Akdeniz ve
  Güneydoğu'da), baseline, 7 bölge, 120 ay, firmalı:
  - oyun başlar ve her ay bütün defterler tutar;
  - olmayan tür kapalı kalır;
  - her bölgede hanelere satılan beş malın her biri satılır;
  - sayfa ve iz yazılır.
  - Olmayan girdiyi kullananlar onu tamamen dışarıdan alır, ve daha pahalıya alır (24.
    aydan sonra birim başına ödenen, dışarıdan / yerel, kuruş):

    | Mal | Dışarıdan | Yerel |
    |---|---|---|
    | tomruk | 79 | 71 |
    | petrol | 195 | 148 |
    | demir | 214 | 163 |
    | kömür | 218 | 167 |
    | pamuk | 132 | 108 |

- Aynı dosyada bir rastgele test (`the_game_does_not_depend_on_the_type_order`): türlerin
  sırası karıştırılınca başlangıç ve 12. ay tesis kimliğiyle aynıdır.
- Birim testleri `catalog`, `kinds` ve `setup` içinde.
- Mutasyonların altısı da adı belli bir testle yakalandı.

**Deney** (karalama `s7/`; ağaç `tests/tree.rs`'deki `TREE`; 50 oyun × 500 ay, firmalı;
ölçümler 24. aydan sonra). Sütunlar:

- *eski:* 1. parçadan önceki kod (HEAD + `step3.4.patch`), ağaç. Önceki s5/s6 sayılarını
  birebir verdi.
- *yeni:* aynı ağaç, kurtarmasız.
- *eksik:* kaynağı eksik ağaç.

| | eski | yeni | eksik |
|---|---|---|---|
| Başlangıç hatası | 0 | 0 | 0 |
| Dış kurtarma | 93 | 0 | 0 |
| Baştan kapalı tesis (oyun başına) | 0 | 0 | 20 |
| Duran / kapanan / yeniden açılan tesis | 3 / 0 / 0 | 13 / 11 / 0 | 151 / 151 / 0 |
| Gıda stoğu ÷ ihtiyaç, min / medyan (bps) | 13.096 / 14.393 | 13.096 / 14.392 | 13.179 / 14.472 |
| Isınma, min / medyan; <%95 bölge-ay | 12.979 / 14.400; 0 | 12.979 / 14.400; 0 | 12.891 / 14.475; 0 |
| Ev eşyası, satış ÷ talep min; <%95 bölge-ay | %100; 0 | %100; 0 | %90,1; 5 |
| Giysi, satış ÷ talep min; <%95 bölge-ay | %100; 0 | %100; 0 | %90,1; 5 |
| Mobilya, satış ÷ talep min; <%95 bölge-ay | %100; 0 | %100; 0 | %71,3; 1.371 |
| En büyük firma payı, en çok / ort. | %27,8 / %20,8 | %27,8 / %20,9 | %26,2 / %20,8 |
| Kazanan firma (0…4) | 46 / 3 / 1 / 0 / 0 | 46 / 3 / 1 / 0 / 0 | 45 / 4 / 1 / 0 / 0 |
| 500. ayda 5 firmanın da seviyesi var | 50 / 50 | 50 / 50 | 50 / 50 |
| Bağımsız payı %5'in altına inen oyun | 0 | 0 | 0 |
| 500. ayda bağımsız seviye payı, medyan (min–maks) | %29,3 (25,5–36,7) | %29,2 (25,5–36,7) | %18,2 (13,5–24,9) |
| Son 120 ayda firma alım + kurdurma (toplam; oyun medyanı) | 26.962; 558 | 27.018; 559 | 28.230; 592 |
| Son ayda bir bölgede satılmayan hane malı | 0 | 0 | 0 |

- *yeni*, duran ve kapanan tesisler:
  - Doğu tomruğu: 11 oyunda durdu (168.–499. ay), 9'unda kapandı (195.–478. ay, medyan
    203).
  - Doğu petrolü: bir oyunda 312. ayda durdu, 323. ayda kapandı.
  - Doğu patlayıcısı: bir oyunda 289. ayda durdu, 299. ayda kapandı.
- *eksik*, duran ve kapanan tesisler:
  - Marmara, Akdeniz ve Güneydoğu patlayıcı tesisleri 50 oyunun hepsinde 4. ayda durur,
    13.–22. ayda kapanır. Bu üç bölgede ne kömür ne demir var, yani patlayıcının yerel
    alıcısı yok. Başlangıç talebi 0'dır (patlayıcı kaynak türü olmadığı için ihracat
    talebi almaz). Tesisin kaç işçiyle kurulduğu ölçülmedi.
  - Karadeniz alet atölyesi bir oyunda 257. ayda durdu, 269. ayda kapandı.
  - Hiçbir tesis yeniden açılmadı (kural yok).
- *eksik*, sepet açığı:
  - Mobilyanın açığı yalnız Doğu (575 bölge-ay, 25.–48. ay) ve Güneydoğu'da (791;
    25.–51. ay). İki bölgenin tomruğu ithal; başlangıçtan sonraki ilk dört yılda hızar
    yetmiyor, sonra tam.
  - Karadeniz'de 5 oyunun 80. ayında üç sepet malı birlikte %90'a iniyor. Sebebi
    ölçülmedi.

Son mal fiyatı (24.–500. ay ortalaması, 50 oyunun ortalaması, kuruş), bölge sırası
Marmara / Ege / Akdeniz / İç Anadolu / Karadeniz / Doğu / Güneydoğu:

| Mal | yeni | eksik |
|---|---|---|
| gıda | 1.149 / 1.092 / 1.096 / 1.112 / 1.123 / 1.141 / 1.064 | 1.142 / 1.076 / 1.080 / 1.097 / 1.109 / 1.128 / 1.056 |
| yakıt | 772 / 622 / 757 / 619 / 613 / 723 / 722 | 658 / 632 / 656 / 629 / 621 / 631 / 660 |
| ev eşyası | 333 / 327 / 333 / 306 / 318 / 316 / 312 | 315 / 307 / 302 / 297 / 299 / 300 / 302 |
| giysi | 474 / 409 / 400 / 450 / 454 / 447 / 401 | 442 / 415 / 403 / 415 / 429 / 416 / 403 |
| mobilya | 240 / 230 / 198 / 220 / 195 / 220 / 225 | 238 / 228 / 196 / 222 / 196 / 207 / 210 |

*Eski* bu tabloda *yeni* ile 1 kuruş içinde aynı. Girdisi ithal olan bölgede *girdi*
pahalı (yukarıdaki test), ama son mal hep daha pahalı değil.

- Kömürü olmayan dört bölgede yakıt, *yeni*nin pahalı bölgeleriyle karşılaştırınca
  ucuzladı (Marmara 772 → 658).
- Bölgeler arası makas daraldı (yakıt 613–772 → 621–660).
- Sebep ölçülmedi. Aday: üretim az sayıda bölgede toplanınca kaynak tesisleri büyüyor
  (ihracat talebi).

Taşınan pay (taşınan ÷ satılan, 24+; *yeni* → *eksik*):

| Mal | yeni | eksik |
|---|---|---|
| kömür | %13,1 | %54,1 |
| demir | %12,7 | %67,2 |
| petrol | %8,5 | %55,7 |
| pamuk | %9,7 | %51,8 |
| tomruk | %12,9 | %27,4 |
| patlayıcı | %20,0 | %0,5 |
| çelik | %17,1 | %7,3 |
| alet | %17,6 | %5,6 |
| kumaş | %14,4 | %5,6 |

Gıda, yakıt ve sepet malları yerel mal (%0).

#### Yeniden kuruluş, bekleyen tesis ve s8 deneyi (uygulandı; commit edildi)

Kural metni `company-rivals-plan.md` "Seviyeli tek tesis", 9. kararda; burada kısa özeti,
testleri ve deney tabloları. Gönderilen oyun (gıda + tahıl) değişmedi: `company-trace check`
yeniden kayıt olmadan **100/100**. Önceki sürümde kırmızı kalan üç güvence testi
(`economy::food_and_prices_recover_after_a_temporary_crisis`,
`trade::trade_eases_a_regional_crisis_and_then_fades`,
`trade::trade_does_not_worsen_a_crisis_in_any_region`) aşağıdaki **bekleme** kuralıyla
yeşil; hiçbiri gevşetilmedi. Test sayısı 327, hepsi yeşil.

- **Üretemeyen tesis bekler (`Decision::Idle`).** Hasat 0 ya da bir girdisinin bölgede hiç
  stoku yoksa (`setup::Conditions::can_make`) tesis o ay hiçbir şey yapamaz. İşleri çekirdek
  kadroya iner (en az 1 bekçi; hiç işi yoksa açmaz), **seviyelerini ve kasasını tutar**,
  fiyatı ve beklentileri donar, **kâr payı ödemez**, büyümek istemez. Toparlanırken bir aylık
  girdi bulduğu ay gereken işleri bir anda açar. Victoria 3'te girdisi olmayan bina
  çalışanını çıkarır, binası durur. Eskiden hasatsız tesis bütün kadroyu ödemeye ve kâr payı
  dağıtmaya devam ediyor, parası bitince durup kapanıyordu (Ege gıda tesisi 12 hasatsız ayda
  kasasının tamamını maaş ve kâr payına veriyordu). Hasat düşük ama 0 değilse tesis tam
  kadroyla az üretir; zarar ederse küçülür, parası biterse durur (yapısal sayılır).
- **Yeniden kuruluş** (`found.rs`). Kapalı tesis, türü bölgede olan yerde, her ay şu hesapla
  yeniden kurulabilir:
  - *İlk adım:* bir büyüme adımı (`level_step(0)`) ya da, o adımın iş yerleri beklenen
    dolulukta **çekirdek kadroyla bir yapanı** tutamıyorsa, tutan en küçük seviye sayısı
    (`found::first_levels`). Ağaçtaki çoğu türün tek seviyesi çekirdek kadrodan küçük;
    Victoria 3'te de yeni binanın ilk seviyesi çalışan bir binadır.
  - *Satış:* bölgedeki alıcıların ayın talebi − yerelde aldıkları, ilk adımın
    üretebileceğiyle sınırlı. *Fiyat:* birim maliyet + çekirdek kadronun bu satışa düşen
    maaşı, normal marjla. *Kâr:* satış × fiyat − bütün açılan işlerin maaşı − girdiler − dış
    bedel > 0; fiyat ayrıca kapalı tesisin donmuş fiyatını ve malın dışarıdan en ucuz varış
    fiyatını aşmamalı.
  - *Önce firmalar* (kurdurma teklifi, geri ödeme sınırlarıyla, kasası yeterse; seçilen
    firma beklemeden kurar), *sonra bağımsızlar:* arka arkaya `found_wait_months` (6) ay
    kârlı göründüğü hâlde kimse kurmadıysa bağımsızlar ilk adımın bedelini (yapım + açılış
    kasası) **dışarıdan** getirir. Oyunda kalan tek dış para budur.
  - *Denetim:* `found::check` her kuruluşu karar kodundan bağımsız (u128) yeniden hesaplar.
- **Durmuş tesis satılmaz ve kurdurulmaz.** Kadrosu ve işi 0 olan açık tesis küçülüyor;
  seviye satmaz, kurdurma hedefi değildir.
- **Talebi olmayan tür kapalı başlar.** Başlangıçta bölgede alıcısı ve dışa satımı olmayan
  tür (ağaçta, ne kömürü ne demiri olan bölgenin patlayıcı fabrikası) seviyesiz, kapalı
  başlar; fiyatı bir birimlik tesisin fiyatıdır (yeniden kuruluşun dayanağı). Olmayan
  alıcının girdisi yerel talebe sayılmaz. Eskiden bu tesisler 4. ayda durup 13.–22. ayda
  kapanıyordu.
- **Kapalı tesiste artık yok.** Kapanış ayında kâr payının yuvarlama artığı tesiste kalmaz,
  bağımsız payı gibi dışarıdaki sahiplere gider; kapalı tesisin kasası her zaman 0.

**Testler:**

- `found::tests`: `the_first_step_is_priced_at_cost_plus_and_pays_all_its_jobs`,
  `sales_are_what_local_buyers_do_not_get`, `core_crew_and_rounded_up_workers_are_real_costs`,
  `a_dearer_new_price_is_not_founded`, `only_a_closed_present_facility_that_can_work_is_founded`,
  `a_firm_offer_pays_back_from_the_expected_profit`, `independents_found_after_the_wait`,
  `a_chosen_firm_offer_founds_at_once`, `the_first_step_holds_the_core_crew_and_one_maker`.
- Bekleme: `plan::tests::a_facility_that_cannot_make_anything_keeps_only_its_core`,
  `plan::tests::a_newly_opened_facility_opens_its_jobs_at_once`,
  `tests/economy.rs::a_facility_that_cannot_make_anything_waits_without_paying_out`.
- Kapanış ve yeniden kuruluş: `tests/closing.rs` (`a_stopped_facility_shrinks_and_closes_instead_of_a_rescue`,
  `firm_levels_go_with_a_closing_facility`, `buyers_import_everything_after_their_seller_closes`:
  Ege'de 12–72. ay hasat %10, tarla durur ve kapanır, hasat dönünce bağımsızlar yeniden kurar).
- Diğerleri: `firm::tests::a_closing_plant_keeps_no_remainder`,
  `purchase::tests::a_stopped_plant_offers_no_levels`,
  `growth::tests::only_a_plant_that_wants_to_grow_is_offered`,
  `setup::tests::an_absent_user_adds_no_local_demand_and_an_unwanted_type_starts_closed`.
- Mutasyonlar (`target/backup/s8/mutations-p1p2.txt`): ithal fiyatı yok sayılır, bekleme
  bir ay kısa, çekirdek kadro ödenmez, bekleme kuralı kapalı, kapanışta artık kalır, durmuş
  tesis satılık, durmuş tesis kurdurma hedefi, olmayan alıcı sayılır, talepsiz tür açılır:
  dokuzu adı belli bir testle yakalandı. "Bekleyen tesis kâr payı öder" o listede
  `food_and_prices_recover_after_a_temporary_crisis` ile denenmiş ve kaçmıştı; kâr payını
  doğrudan denetleyen test `a_facility_that_cannot_make_anything_waits_without_paying_out`.

**s8 deneyi** (50 oyun × 500 ay, firmalı; ölçümler 24. aydan sonra; program
`target/backup/s8/exp-src`, sonuçlar `target/backup/s8/new2.txt`, `food.txt`). *s7 yeni /
eksik* yukarıdaki tablonun sütunlarıdır (kuruluş kuralı ve bekleme yokken).

| | s7 yeni | s8 ağaç | s7 eksik | s8 eksik |
|---|---|---|---|---|
| Başlangıç hatası | 0 | 0 | 0 | 0 |
| Baştan kapalı tesis (oyun başına) | 0 | 0 | 20 | 23 |
| Duran / kapanan / yeniden kurulan | 13 / 11 / 0 | 14 / 12 / 0 | 151 / 151 / 0 | 3 / 3 / 0 |
| Dış para (kuruluş) | 0 | 0 | 0 | 0 |
| Gıda stoğu ÷ ihtiyaç, en düşük (bps) | 13.096 | 13.096 | 13.179 | 13.148 |
| Isınma en düşük / medyan; <%95 bölge-ay | 12.979 / 14.400; 0 | 12.979 / 14.400; 0 | 12.891 / 14.475; 0 | 12.180 / 14.509; 0 |
| Ev eşyası satış ÷ talep en düşük; <%95 bölge-ay | %100; 0 | %100; 0 | %90,1; 5 | %89,7; 7 |
| Giysi | %100; 0 | %100; 0 | %90,1; 5 | %89,7; 7 |
| Mobilya | %100; 0 | %100; 0 | %71,3; 1.371 | %69,8; 1.462 |
| En büyük firma payı en çok / ort. | %27,8 / %20,9 | %27,8 / %20,8 | %26,2 / %20,8 | %25,0 / %21,1 |
| Kazanan firma (0…4) | 46 / 3 / 1 / 0 / 0 | 44 / 5 / 1 / 0 / 0 | 45 / 4 / 1 / 0 / 0 | 40 / 10 / 0 / 0 / 0 |
| 500. ayda 5 firmanın da seviyesi var | 50 | 50 | 50 | 50 |
| 500. ayda bağımsız payı, medyan (min–maks) | %29,2 (25,5–36,7) | %29,2 (25,5–36,7) | %18,2 (13,5–24,9) | %18,0 (14,0–24,8) |
| Son 120 ay firma alım + kurdurma (toplam; oyun medyanı) | 27.018; 559 | 27.013; 562 | 28.230; 592 | 28.797; 592 |

- *s8 ağaç*, duran ve kapanan: Doğu tomruğu 11 oyunda durdu (168.–499. ay, medyan 177),
  9'unda kapandı (197.–478., medyan 205); Doğu petrolü (311 → 326), Doğu patlayıcısı
  (289 → 299), Ege patlayıcısı (386 → 398) birer oyunda.
- *s8 eksik*: baştan kapalı 23 = kaynağı olmayan 20 + talebi olmayan 3 patlayıcı (Marmara,
  Akdeniz, Güneydoğu; s7'de bunlar 4. ayda durup kapanıyordu, 151 kapanışın 150'si). Kalan 3
  kapanış Karadeniz alet atölyesi (309.–405. ayda durdu, 320.–416. ayda kapandı).
- Sepet açığı (s8 eksik): Doğu mobilya 641 bölge-ay (25.–50. ay), Güneydoğu mobilya 814
  (25.–51.), Karadeniz'de üç sepet malı birlikte 7 bölge-ay (80.–81. ay).
- Bekleyen (Idle) tesis-ay: ağaçta 0.
- **Hiçbir kapalı tesis yeniden kurulmadı** (ne firmalarca ne bağımsızlarca); sebebi ayrı
  incelendi (aşağıda, s9: ret doğru).
- *Gönderilen oyun* (gıda + tahıl; firmalı ve firmasız): duran/kapanan 0, kuruluş 0, gıda
  stoğu en düşük 12.911; firmalı: en büyük firma payı %26,1 / %22,1, kazanan 35 / 10 / 5,
  bağımsızlar 40 oyunda %5'in altına iniyor (217.–244. ay, medyan 226), son 120 ayda 48 iş.

#### Yeniden kuruluş neden olmuyor, iki düzeltme ve sepet açıkları (s9; uygulandı; commit edildi)

**Neden ağaçta hiçbir tesis yeniden kurulmuyor?** Kuruluş denetimindeki (`found::prospect`)
her reddin sebebi 50 oyunda sayıldı (s8 sayıları birebir tekrarlandı):

| Deney | Kapalı tesis-ay | Ret sebebi |
|---|---|---|
| Ağaç | 2.887 | hepsi "ilk adımın fiyatı donmuş fiyattan da dış fiyattan da yüksek": Doğu tomruğu 2.407, Doğu patlayıcısı 202, Doğu petrolü 175, Ege patlayıcısı 103 |
| Eksik kaynak | 575.434 | 500.000 "bölgede tür yok", 75.000 "açık yok" (talebi olmayan patlayıcı), 434 fiyat (Karadeniz aleti) |

Örnek, Doğu tomruğu: ilk adımın maliyet + kâr fiyatı 253, kapanırken donan fiyat 110, dışarıdan
getirilenin bedeli 72. Tesisi bütün açığa göre (2.089 birim) boyutlasak bile fiyat 108; kârsız
maliyet ~99. Yani yerel üretim taşınan maldan pahalı. **Ret doğru** (Victoria 3: bina kârlıysa
kurulur; ithalat ucuzsa kurulmaz). Bekleme (`found_wait_months`) ya da firma teklifi hiç
devreye girmedi, çünkü hiçbir aday kârlı değildi. Kod değişmedi.

**Gerçekten olması gereken yerde oluyor mu?** Gönderilen kurallarda Ege'de geçici kötü hasat
(61.–96. ay %10): tarla kurur, 108. ayda kapanır, aynı ay bir firma yeniden kurar (1 seviye,
4.275 TL). Ama kurulan tarla 126. ayda **yine kapanıyordu** → kusur T.

**Kusur T (ticaret, düzeltildi).** Kıtlıkta (alıcının siparişi yerel stoktan büyük) ucuz alım
payı bütün siparişten hesaplanıp sonra yerel kısma kırpılıyordu: 9.397 birimlik siparişte pay
315, yerel stok 4; küçük yerel satıcı %2'lik fiyat farkıyla bütün satışını kaybediyordu. Pay
artık yalnız yerel stoğun karşıladığı kısımdan alınır (`trade.rs`, `cheap_units`). Victoria 3:
ucuz mal pahalı pazara akar ama kıtlıktaki yerel satıcının malı da satılır.
- Testler: `a_small_local_seller_loses_only_the_gap_share_in_a_shortage` (birim; önce 100 ≠ 20
  ile kırmızıydı), `a_farm_closed_by_a_temporary_bad_harvest_is_refounded_and_stays_open`
  (`tests/closing.rs`; önce 126. ayda kapanıyordu).
- İz: 100 oyunun **20'si değişti** (10 senaryo × firmalı/firmasız): `crisis`, `dev-16…19-crisis`,
  `price_crisis`, `dev-32…35-price_crisis`. Bu oyunlarda tam olarak kıtlık ile ucuz alımın aynı
  ayda olduğu tesis-aylar var (crisis'te 4, 64. aydan; price_crisis'te 6, 80. aydan); diğer 80
  oyunda hiç yok. Kural gönderilen oyuna da uyduğu için iz yeniden kaydedildi
  (`company-trace record`; kontrol 100/100).

**Kusur F (yapım sırasında girdi, düzeltildi).** Ağaçta yeniden kurulan tarla, yapım sürerken
(iş yeri 0) açılış kasasının tamamını gübre ve alete harcıyordu (bütçe = kasa − gelecek maaş,
maaş da 0). Açıldığı ay maaş ödeyemeyip kapanıyor, 8 ayda bir yeniden kuruluyordu (her seferinde
kuranın 171.000 kuruşu). Artık iş yeri olmayan tesis sipariş vermez (`month.rs`,
`ordering_demand`). İz değişmedi (gönderilen oyunda yapımdaki tesis yok).
- Testler: `a_plant_being_built_orders_nothing` (birim), `a_plant_without_places_buys_no_inputs`
  (`tests/tree.rs`; önce 123. ayda 24 birim alım ile kırmızıydı).

**Mutasyonlar** (9'u da yakalandı, dosyalar bayt bayt geri döndü): T için pay yine bütün
siparişten (birim + `closing` testi), kıtlık iki kez düşülür, pay tavanı kalkar (ticaret
testleri); F için koşul hiç tutmaz (birim + `tree` testi), yalnız yapımı yoksa kes (birim + `tree`),
açılınca talebin yarısı.

**Açık kalan (kusur N, tasarım ister).** Girdisi kısılan tesis bütün kadrosunu tutup kasasını
yakıyor: ağaçta Ege %10 hasat (13.–72.) → Ege gıda tesisi 375 işle 1.300–2.400 üretiyor, kasa
28. ayda biter, 68'de kapanır ve zincirleme kapanışlar başlar. Girdisiz (ticaretsiz) gıda
oyununda tesis 1 işle kalıp birikmiş kasasını kâr payı olarak dağıtıyor. Victoria 3'teki karşılığı
"işçi girdinin izin verdiği kadar"; kadro kuralına dokunduğu için kullanıcı kararı.

**Sepet açıkları (eksik kaynak deneyi).**
- *Doğu/Güneydoğu mobilya (~%70, 25.–55. ay):* Doğu kereste atölyesi istediği tomruğun ~%65'ini
  alıyor; kıtlık alımları yalnız Akdeniz ve Karadeniz ormanlarından (fiyat 43–46 + taşıma), ikisi
  de 12. aydan beri tam kapasite, normal %5 adımlarla büyüyor. Pahalı ormanlar (Marmara, Ege, İç
  Anadolu; 112–114) başlangıçta dış talep payıyla boyutlandı, stok tutup kadro küçültüyor ama
  taşınmış bedelleri (142–174) atölyenin kıtlık sınırının (~125) üstünde. Sebep başlangıç
  ayarı (`setup::export_demands` olmayan bölgenin talebini verime göre bölüyor, ticaret ise yalnız
  en ucuzdan alıyor) + kıtlıkta fiyatın yükselmemesi. Geçici (ihracatçılar büyüyor, talep düşüyor);
  düzeltilmedi. Victoria 3'e en yakın çözüm kıtlıkta fiyatın yükselmesi (gönderilen oyunu da
  değiştirir) ya da maliyete göre ayar: kullanıcı kararı.
- *Karadeniz üç sepet malı (~%90, 80.–81. ay):* yalnız `price_crisis` oyunlarında; fiyat krizi
  (61.–72.) ve toparlanmadan sonra talep 8.724 → 9.030 sıçrıyor, beklenen talep ve kadro geride
  kalıyor, stok 11.716 → 8.100 eriyor, 83. ayda tam. Girdi eksiği yok, bekleme yok, ticaret
  zamanlaması değil: senaryo şokundan sonraki meşru geçiş; üç tesis aynı talebe aynı boyutta
  olduğu için üçü birlikte. Düzeltilmedi.

**s9 deneyi** (T + F; s8 ile yan yana):

| | s8 ağaç | s9 ağaç | s8 eksik | s9 eksik |
|---|---|---|---|---|
| Duran / kapanan / yeniden kurulan | 14 / 12 / 0 | 14 / 10 / 0 | 3 / 3 / 0 | 0 / 0 / 0 |
| Yeniden kurulup yine kapanan; dış para | 0; 0 | 0; 0 | 0; 0 | 0; 0 |
| Gıda stoğu ÷ ihtiyaç, en düşük (bps) | 13.096 | 13.033 | 13.148 | 13.145 |
| Isınma en düşük / medyan; <%95 bölge-ay | 12.979 / 14.400; 0 | 12.890 / 14.400; 0 | 12.180 / 14.509; 0 | 12.503 / 14.509; 0 |
| Ev eşyası en düşük; <%95 bölge-ay | %100; 0 | %100; 0 | %89,7; 7 | %89,7; 8 |
| Giysi | %100; 0 | %100; 0 | %89,7; 7 | %89,7; 8 |
| Mobilya | %100; 0 | %100; 0 | %69,8; 1.462 | %68,3; 1.577 |
| En büyük firma payı en çok / ort. | %27,8 / %20,8 | %27,1 / %21,3 | %25,0 / %21,1 | %26,2 / %21,3 |
| Kazanan firma (0…4) | 44 / 5 / 1 / 0 / 0 | 46 / 2 / 2 / 0 / 0 | 40 / 10 / 0 / 0 / 0 | 45 / 5 / 0 / 0 / 0 |
| 500. ayda 5 firmanın da seviyesi var | 50 | 50 | 50 | 50 |
| 500. ayda bağımsız payı, medyan (min–maks) | %29,2 (25,5–36,7) | %29,0 (25,2–37,0) | %18,0 (14,0–24,8) | %18,0 (13,8–25,3) |
| Son 120 ay firma alım + kurdurma (toplam; medyan) | 27.013; 562 | 27.378; 562 | 28.797; 592 | 28.666; 592 |

- s9 ağaçta duran/kapananların hepsi Doğu tomruğu (166.–500. ayda durdu, 193.–210.'da kapandı);
  s8'deki Doğu petrolü, Doğu ve Ege patlayıcısı kapanışları T ile kalktı (küçük yerel satıcı
  satışını tutuyor). Eksikte Karadeniz aleti de artık kapanmıyor.
- Mobilya açığı biraz büyüdü (1.462 → 1.577 bölge-ay; Doğu 682, Güneydoğu 887, 25.–55. ay):
  aynı başlangıç ayarı geçişi; sebep yukarıda.
- *Gönderilen oyun*: firmasız birebir aynı; firmalıda yalnız kazanan dağılımı 35 / 10 / 5 →
  37 / 8 / 5 (crisis oyunları). Duran/kapanan 0, gıda en düşük 12.911, en büyük firma payı
  %26,1 / %22,1, bağımsızlar 40 oyunda %5'in altında, son 120 ayda 48 iş: s8 ile aynı.

#### Girdinin yettiği kadar çalışma (s10; kusur N; uygulandı; commit edildi)

Kural: `company-rivals-plan.md`, "Onaylanan kararlar" 10. Özet: planlanan iş = talebin
istediği ile girdinin (kaynaklı türde kötü hasatta toprağın verdiği ürünün, hedef × hasat)
izin verdiğinin küçüğü, çekirdek kadrodan aşağı değil; kısıtlıyken kâr payı yeniden başlama
yedeğini aşmaz, maaş primi kıpırdamaz, büyüme/boşluk sayaçları durur; girdi dönünce kısıt
yüzünden kapanan işler beklemeden açılır. Hiç üretemeyen tesis (`Idle`) sıfır ucudur.

**Ölçülen ağır durum** (ağaç, Ege hasadı 13.–72. ay %10, 240 ay):

| | önce (s9 kodu) | sonra |
|---|---|---|
| Ege'de kapanan tesis (kapanış ayı) | 11: gübre 44, pamuk 47, meyve 55, tahıl 64, gıda 67, kumaş 67, petrol 71, alet 86, patlayıcı 96, plastik 102, kimya 103 | 2: petrol 135, alet 194 |
| Ege gıda tesisi | 29. ayda durdu, 67'de kapandı | hiç durmadı; kriz boyunca 95–430 iş (`InputLimited`), 84. aydan sonra talebin tamamı |
| Ege tahıl tarlası (13. ay) | 81 iş, ~690 ürün, ayda −492 bin TL; 19. ayda kasa biter | ürünü toplayacak kadar iş; kapanmadı |

Kalan iki kapanış krizden 25+ ay sonra: Ege petrolü toparlanırken iş açıyor, kasası bir aylık
maaşa yetiyor ama üretimden önce gelecek ayın maaşı ayrıldığı için (`month::work`) dış girdiye
para kalmıyor, hiç üretmeden kasasını eritip duruyor. Kasa sınırına gelecek ayın maaşını ve dış
girdiyi katmak denendi (`plan`), daha kötü: ağır durumda 5 kapanış, sakin İç Anadolu demiri de
kapanıyor; geri alındı. Açık.

**Testler.**
- Yeni birim: `plan::tests::a_plant_employs_only_as_far_as_its_inputs_allow`,
  `a_bad_harvest_adds_no_hands`, `a_limited_month_is_counted_and_forgets_the_pay_cut`,
  `a_limited_plant_reopens_its_jobs_as_inputs_return`,
  `a_limited_plant_neither_grows_nor_counts_as_idle`;
  `pay::tests::input_limited_months_do_not_move_the_pay`;
  `month::tests::a_limited_plant_keeps_a_restart_reserve`.
- Yeni bütünleşik: `tests/tree.rs::a_long_bad_harvest_closes_no_chain` (yukarıdaki durum;
  120 aya kadar Ege'de kapanış yok, gıda tesisi hiç durmuyor, 84. aydan sonra satış ≥ talebin
  %95'i).
- Değişen (eski → yeni beklenti):
  - `plan::tests::a_facility_that_cannot_make_anything_keeps_only_its_core`: eskiden
    `can_make: false`; şimdi `allowed: Some(0)` ve ayrıca hasat 0 durumu.
  - `a_plant_employs…` içindeki yarım hasat: eskiden 1.120 birimlik girdiye 80 iş (verim
    yarıya iner, iki kat el); şimdi 40 (kötü hasatta işçi verimi normal), %20 hasatta 20 (ürün
    sınırlar).
  - `tests/economy.rs::a_bad_harvest_heals`: eskiden "krizin sonunda Ege'nin gıda stoğu sakin
    oyundakinden az"; şimdi "121.–126. aylarda Ege tarlasının üretimi sakin oyundakinden az".
    Tarla az el çalıştırınca gıda tesisinin tahıl stoğu krizi karşılıyor; gıda stoğu hatta
    biraz artıyor (tarladan çıkan işçilerin hanesi az harcıyor).
  - `tests/materials.rs::a_bad_harvest_hits_raw_materials_once`: eskiden gıda üretimi sakin
    oyunla birebir aynı; şimdi en çok %1 farklı (9.723 / 9.729): tarlanın bıraktığı 15 işçi
    aynı ay gıda tesisinin boş işlerine geçiyor.
  - `tests/closing.rs` (dört test) ve `tests/tree.rs::a_plant_without_places_buys_no_inputs`:
    tetik kötü hasattı; kötü hasat artık tarlayı kapatmadığı için tetik değişti. Kapanma
    testleri Ege'de maaşların iki katına çıkmasıyla (ticaret açık; tarla ithal tahılla
    yarışamaz, 19. ayda durur, 59'da kapanır; geçici olanda maaşlar dönünce yeniden kurulur),
    ağaç testi 13.–90. ay hiç hasat olmamasıyla (gübre ve alet alıcısız kalıp kapanır, pamuk
    tarlası kapanıp yeniden kurulur). Kapalı ticaretli kapanma testi açık ticarete geçti
    (kapalı ticarette fiyat yükselir, tarla kapanmaz). Dördüncü testin adı
    `a_farm_closed_by_a_temporary_loss_is_refounded_and_stays_open` oldu.
- Güvenceler: `tests/common/guarantees.rs` ve üç kriz güvencesi yeşil.

**Mutasyonlar** (8'i de adı geçen testle yakalandı, dosyalar bayt bayt geri döndü): girdi
sınırı uygulanmıyor (`a_plant_employs…`); kısıtlı ay dolu sayacını sürdürüyor, eksik sayacını
sürdürüyor (`input_limited_months…`); yeniden başlarken yedek yok (`a_limited_plant_keeps…`);
işler beklemeden açılmıyor (`a_limited_plant_reopens…`; ayrıca kriz güvencesi kırmızı);
kısıtlı tesis büyümek istiyor (`…neither_grows…`); kötü hasatta ürün sınırı yok
(`a_bad_harvest_adds_no_hands`); kısıt maaş indirimini unutmuyor (`…forgets_the_pay_cut`).

**İz.** Kural gönderilen oyuna da uyar (kötü hasat olayları). 100 izin **10'u** değişti:
`crisis`, `dev-16…19-crisis` × firmalı/firmasız (bu senaryolarda Ege'de kötü hasat var);
diğer 90 birebir aynı. İz yeniden kaydedildi.

**s10 deneyi, 1. parça** (50 oyun × 500 ay; s9 ile yan yana):

| | s9 ağaç | s10 ağaç | s9 eksik | s10 eksik | s9 gönd. firmalı | s10 | s9 gönd. firmasız | s10 |
|---|---|---|---|---|---|---|---|---|
| Duran / kapanan / yeniden kurulan / yine kapanan | 14 / 10 / 0 / 0 | 14 / 10 / 0 / 0 | 0 / 0 / 0 / 0 | aynı | 0 / 0 / 0 / 0 | aynı | 0 / 0 / 0 / 0 | aynı |
| Yeniden kuruluşla gelen dış para | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Gıda stoğu ÷ ihtiyaç, en düşük (bps) | 13.033 | 13.033 | 13.145 | 13.183 | 12.911 | 12.960 | 12.911 | 12.960 |
| Isınma en düşük / medyan | 12.890 / 14.400 | 12.422 / 14.400 | 12.503 / 14.509 | 11.914 / 14.509 | — | — | — | — |
| Ev eşyası / giysi en düşük; <%95 bölge-ay | %100; 0 | %100; 0 | %89,7; 8 | %89,7; 6 | — | — | — | — |
| Mobilya en düşük; <%95 bölge-ay | %100; 0 | %100; 0 | %68,3; 1.577 | %71,1; 1.496 | — | — | — | — |
| En büyük firma payı en çok / ort. | %27,1 / %21,3 | %27,5 / %20,7 | %26,2 / %21,3 | %26,6 / %20,7 | %26,1 / %22,1 | aynı | — | — |
| Kazanan (0…4) | 46/2/2/0/0 | 41/9/0/0/0 | 45/5/0/0/0 | 43/6/1/0/0 | 37/8/5/0/0 | 36/9/5/0/0 | — | — |
| 500. ayda 5 firmanın da seviyesi var | 50 | 50 | 50 | 50 | 50 | 50 | — | — |
| 500. ayda bağımsız payı, medyan | %29,0 | %28,9 | %18,0 | %18,1 | %0 | %0 | %100 | %100 |
| Son 120 ay firma alım + kurdurma (toplam) | 27.378 | 27.061 | 28.666 | 28.444 | 48 | 48 | 0 | 0 |

Son mal fiyatları s9 ile aynı ya da ±1 kuruş (ağaç gıda Karadeniz 1.122 → 1.123; eksik
giysi Doğu 417 → 416, mobilya Karadeniz 195 → 196). Gönderilen oyunda gıda fiyatları birebir
aynı (1.210 / 1.185 / 1.176 / 1.181 / 1.166 / 1.153 / 1.148). Ağaçtaki duran/kapananlar yine
yalnız Doğu tomruğu (ithalattan pahalı; yeniden kurulmaması doğru, s9).

#### Olmayan bölgenin talebi (s10, 2. parça; uygulandı; commit edildi)

**Sorun (kıtlık a).** Kaynağı eksik ağaçta Doğu ve Güneydoğu'nun mobilyası 25.–52.
aylarda %95'in altındaydı (1. parçadan sonra 1.496 bölge-ay, en düşük %71,1). Sebep
başlangıç boyutlamasıydı: olmayan bölgenin talebi türün bulunduğu bütün bölgelere verim
oranında bölünüyordu. Doğu'ya tomruğu 43–46 kuruşa getiren Akdeniz ve Karadeniz ormanları
küçük, 113–125 kuruşa getiren Marmara, Ege ve İç Anadolu ormanları büyük kuruluyordu;
ticaret pahalı ormandan almadığı için kereste tesisi ilk aylarda tomruksuz kalıyordu.

**Kural** (`company-rivals-plan.md`, 11. karar). Önce eski boyutlama ve başlangıç fiyatları;
sonra olmayan her bölgenin talebi o bölgeye varışı (fiyat + taşıma) en ucuz üreticiye,
eşitlikte verim oranında yazılır; talep değiştiyse dayanak turları bir kez daha koşulur.
Başlangıçta: Akdeniz tomruk talebi 14.120, Karadeniz 8.472; Marmara/Ege/İç Anadolu 5.648
(yalnız kendi kerestesi: 4.706 × 1,2).

**Testler.** Yeni: `setup::tests::an_absent_region_s_demand_goes_to_the_cheapest_landed_producer`
(en ucuz varış alır; eşitlikte yarı yarıya; yolsuz üretici almaz),
`tree::an_absent_region_s_start_demand_goes_to_the_cheapest_forests` (oyunun kendisi yeni
boyutlamayı kullanır). Eski `export_demands` testleri fiyatsız (`None`) yoldan aynen geçer;
hiçbir testin beklentisi değişmedi.

**İz.** 100/100 birebir aynı: gönderilen oyunda her tür her bölgede, iki boyutlama da sıfır.

**Mutasyonlar** (5/5 yakalandı; dosyalar baytı baytına geri): en pahalıyı seçmek, taşımayı
saymamak, eşitlikte ilk bölgeye vermek, yolsuz üreticiye pay vermek (birim test); oyunun eski
boyutlamayı kullanması (`tree` testi).

**Ölçüm** (eksik ağaç, 50 oyun × 500 ay; 1. parçadan sonra → 2. parça):

| | 1. parça | 2. parça |
|---|---|---|
| Duran / kapanan / yeniden kurulan / yine kapanan | 0 / 0 / 0 / 0 | aynı |
| Gıda stoğu ÷ ihtiyaç, en düşük (bps) | 13.183 | 13.171 |
| Isınma en düşük / medyan | 11.914 / 14.509 | 12.389 / 14.518 |
| Ev eşyası / giysi en düşük; <%95 bölge-ay | %89,7; 6 | %89,8; 5 |
| Mobilya en düşük; <%95 bölge-ay | %71,1; 1.496 | %86,7; 310 |
| Mobilya açığı Doğu / Güneydoğu | 683 (ay 25–52) / 807 (ay 25–52) | 120 (ay 25–31) / 185 (ay 25–35) |
| En büyük firma payı en çok / ort. | %26,6 / %20,7 | %26,1 / %21,2 |
| Kazanan (0…4) | 43/6/1/0/0 | 45/2/3/0/0 |
| 500. ayda bağımsız payı, medyan | %18,1 | %17,4 |
| Son 120 ay firma alım + kurdurma | 28.444 | 27.842 |

Son mal fiyatları ±2 kuruş (mobilya Doğu 207 → 206, Güneydoğu 210 → 209; ev eşyası,
giysi, gıda, yakıt aynı ya da ±1–2). Ağaç ve gönderilen oyun (firmalı/firmasız) 1.
parçanın sayılarıyla birebir aynı (kural yalnız olmayan bölge varken çalışır; iz aynı).

**Kalan açık.** Mobilya Doğu'da her oyunda ~6 ay, Güneydoğu'da 8–10 ay (25.–35. ay) %95'in
altında, en düşük %86,7. Teşhis (tek oyun): Güneydoğu'nun kereste tesisi 40+ ay
`InputLimited`, 5.500 tomruğun ~3.300'ünü alıyor; ucuz ormanlar (Akdeniz, Karadeniz) dolu
(`NoPlaces`), pahalı ormanların boş kapasitesi var ama fiyatları alıcının sınırının
(`highest`) üstünde.

**Denenen ve alınmayan: kıtlıkta bir sonraki satıcı.** Gerçek kıtlıkta (sınırın altındaki
satıcıların satılabilir stoğu kıtlığa yetmezse) alıcının sınırı stoğu olan bir sonraki en
ucuz satıcının varış fiyatına çıktı (`trade::shortage_limit`, TDD ile yazıldı). Sonuç:
eksik ağaçta mobilya **birebir aynı** (310 bölge-ay, %86,7); gönderilen oyunda gıda
sayıları aynı, ama üç güvence testi kırmızı: `a_shortage_is_not_filled_at_a_loss` (62. ay
Marmara → Ege zararına kıtlık alımı), `very_expensive_transport_gives_the_game_without_trade`
ve `a_long_bad_harvest_closes_no_chain`. Hiçbir şeyi düzeltmeyip üç güvenceyi bozduğu için
alınmadı (yama: `target/backup/s10/shortage-next-seller.patch`). Ağaçta değişmemesi, pahalı
ormanların kendi kerestelerine ayırdıkları yedeğin üstünde satılabilir stoğu olmadığını
düşündürüyor: açık büyük olasılıkla ucuz ormanların büyüme hızından (iş yeri) geliyor,
ticaret sınırından değil. Bu doğrulanmadı; sıradaki iş o.

**Kıtlık b (dokunulmadı).** Karadeniz üç sepet malı, yalnız `price_crisis` oyunlarında 80.
ay: 5 bölge-ay (1. parçada 6: 80.–81. ay), en düşük %89,8 (önce %89,7).

### 4.7 Ülke senaryosu: ağacın oynanır hâli (s12; uygulandı; commit edildi)

Gönderilen oyun artık iki senaryodur: `scenarios/food.json` (gıda + tahıl; 100 izli oyunu
dokunulmadı, 100/100 aynı) ve **`scenarios/country.json`** (20 türlük ağaç, bölgeye göre
kaynaklar, beş dış pazar). Kullanıcı uyurken verilen kararlar aşağıda; hepsi veridir,
değiştirilebilir.

**Kaynak tablosu** (verim bps; boş = kaynak yok, tesis kapalı başlar). s7–s11'in "eksik"
ağacından başlandı, coğrafyanın açık olduğu yerde düzeltildi:

| Bölge | tahıl | meyve | kömür | demir | petrol | pamuk | orman |
|---|---|---|---|---|---|---|---|
| Marmara | 11.000 | — | — | — | — | — | 4.000 |
| Ege | 9.000 | 14.000 | — | — | — | 15.000 | 4.000 |
| Akdeniz | 9.000 | 13.000 | — | — | — | 15.000 | 18.000 |
| İç Anadolu | 13.000 | — | — | 20.000 | — | — | — |
| Karadeniz | 8.000 | 10.000 | 25.000 | — | — | — | 18.000 |
| Doğu Anadolu | 8.000 | — | — | 20.000 | 3.000 | — | — |
| Güneydoğu | 12.000 | — | — | — | 20.000 | 15.000 | — |

"Eksik" ağaçtan farklar: kömür yalnız Karadeniz (Ege ve İç Anadolu'dan kalktı); petrol
Marmara'dan kalktı, Doğu'ya az (%30) eklendi; meyve yalnız Akdeniz, Ege, Karadeniz; orman
İç Anadolu'dan kalktı; tahılda Marmara 9.000 → 11.000, Ege 11.000 → 9.000, Akdeniz
10.000 → 9.000, Doğu 9.000 → 8.000. Sayılar ağacın var olan değerlerinden seçildi; ölçüme
göre ayarlanmadı. Mallar, tesisler, ortak kurallar ve firmalar `food.json` ile ağacın
(`tests/common/tree.json`) aynısı; dış ticaret `tests/common/foreign.json` (planın
varsayılan gümrüğü: ham %10, işlenmiş %25, çelik ve alet %30, ihracat 0).

**Sayfa.** `nice -n 19 cargo run --release -j 6 -p moneywar-companies --bin company-report -- country`
→ `target/companies/country.html` (iki bölüm: `together` 500 ay; `baseline` 500 ay, petrol
satan pazarlarda 121. aydan sonra fiyat ×4). `food` ile eski sayfa (`report.html`) aynen
yazılır. **2026-12-04'ten beri oyun ülke senaryosudur:** argümansız çalıştırma ülke
sayfasını yazar (önceden gıdaydı). Gıda senaryosu ve 100 oyunluk izi regresyon tabanı
olarak değişmeden kalır.

**İz.** İkinci kayıtlı takım `worlds/trace-country.json`: 10 hazır senaryo × firmalı/firmasız
× 500 ay (20 oyun) ve hızlı alt küme (10 senaryo, firmalı, 120 ay; `tests/trace.rs`).
Geliştirme dünyaları eklenmedi (oyun sayısı az kalsın; 20 oyun 4,5 s). `company-trace check`
iki takımı da denetler ("İz: 100/100", "Ülke izi: 20/20"); `record` yalnız gıdayı,
`record-country` yalnız ülkeyi yazar; `dump` `country-firms` / `country-firm_less` kabul eder.

**Güvenceler** (`tests/country.rs`, `baseline` ve `together`, 500 ay; sınırlar aynen):

| Güvence | Sonuç |
|---|---|
| Gıda stoğu ≥ ihtiyacın %95'i (24. aydan sonra; `check_stock`'un sınırı) | tutar |
| Fiyat maliyetin %102,5–115'i, ayda ≤ %2 (`check_prices`) | tutar |
| Kadro dönüşü ≤ 20, dalgalar büyümez (`check_calm`) | tutar |
| Kaynak tablosu: kaynağı olmayan bölgede tür kapalı başlar | tutar |
| Durmuş tesis küçülmez (`check_never_stopped`) | **tutmuyor**: Doğu petrol kuyusu 50/50 oyunda 13.–16. ayda durur, 44.–55. ayda kapanır |
| Toplum (`check_society`) | **tutmuyor**: `baseline` Doğu işsizliği 1.120 bps (şirketsiz 746; sınır +300); `together` Doğu nüfusu 5.135 / 5.473 (baş 6.000; değişim 1,25 katını aşıyor) |

İki tutmayan güvence test olarak eklenmedi (gevşetilmedi, yok sayılmadı); not dosyanın
başında. Kural kusuru bulunmadı:
- Doğu kuyusu (%30 verim) Güneydoğu'nun (%200) yurt içi petrolüne ve ithalata yeniliyor;
  ham petrol gümrüğü 0 / %5 / %10 / %25 / %50 iken 50 oyunda 50 / 50 / 50 / 45 / 50
  kapanış: gümrük değil yurt içi rakip belirliyor. Dış petrol dört katına çıksa da yeniden
  kurulmaz (Güneydoğu'dan varış daha ucuz; s12 kuralıyla doğru ret).
- Doğu işsizliği kaynağı eksik ağaçta da (s11 düzeni, ülke senaryosu değil) 1.081: ağacın
  Doğu'ya az iş vermesinden. Sebebi ölçülmedi.

`check_books` iki tesisli gönderilen oyuna özgü (bölgede iki tesis, tek pazar varsayar);
ülke senaryosunda kodun aylık hesap denetimleri (`books`) her ay çalışır.

**Ölçüm** (50 oyun = 10 senaryo + 40 geliştirme dünyası, × 500 ay; oranlar 24. aydan
sonra; program `target/backup/s12/exp`, çıktı `country.txt`):

| | firmalı | firmasız |
|---|---|---|
| Hata | 0 | 0 |
| Baştan kapalı tesis (kaynak yok + talep yok), oyun başına | 31 | 31 |
| Duran / kapanan / yeniden kurulan | 50 / 50 / 0 (hepsi Doğu petrolü) | aynı |
| Silinen tür (500. ayda hiçbir bölgede açık değil) | yok | yok |
| Gıda stoğu ÷ ihtiyaç en düşük / medyan (bps) | **7.980** / 14.481 | 7.980 / 14.481 |
| Karşılanmayan gıda (birim, 50 oyun) | 153.243 (7 oyun: `aging`, `growing`, dört `aging` ve bir `growing` dünyası) | 162.779 |
| Isınma en düşük / medyan; <%95 bölge-ay | 12.421 / 14.497; 0 | 12.482 / 14.497; 0 |
| Ev eşyası, giysi, mobilya: satış ÷ talep en düşük; <%95 bölge-ay | %89,8; 6'şar (Karadeniz, 80.–81. ay, `price_crisis`) | aynı |
| En büyük firma payı en çok / ort. | %25,1 / %20,9 (kazanan 41/8/1/0/0) | — |
| 500. ayda bağımsız seviye payı en az / medyan / en çok | %10,1 / %12,8 / %19,0 | %100 |
| Son 120 ayda firma alım + kurdurma (toplam; oyun medyanı) | 23.234; 488 (sıfır olan oyun yok) | 0 |
| Gümrük = 500. ay hazine (oyun başına) | 338.992 TL | 338.845 TL |
| İthalat (sınırda) / ihracat, TL/yıl | 83.624 / 56.316 | 83.588 / 56.335 |
| Net dışarı akan, TL/yıl (satış hasılatının %'si) | 27.308 (%0,09) | 27.253 (%0,09) |

Pazar ve mal başına (birim/oyun, firmalı; firmasız ±%1): Asya petrol satar 646.487, Rusya
petrol 564.316, Afrika petrol 201.277, Afrika demir 124.051, Amerika tahıl 1.354; Rusya meyve
alır 228.884, Avrupa meyve 216.402, Asya tahıl 124.597, Asya kumaş 66.187, Asya meyve 24.660,
Afrika alet 6.023, Rusya kumaş 3.666, Avrupa kumaş 3.001, Rusya pamuk 2.828; kalanlar
(işlenmiş mal ithalatı, Amerika) 500'ün altında. Tomruk ithalatı ve kereste ihracatı 0.
Taşınan pay: kömür %86,9, demir %64,5, meyve %57,1, petrol %57,5, pamuk %51,8, tomruk %36,7.

**Gıda açığı (yeni; ağaçta ve eksik ağaçta yok).** `growing` 336.–342. ay (dört bölge),
`aging` 214.–219. ay (diğer beş oyun ölçülmedi): gıda stoğu %79,8'e iniyor. Tek oyunda izlendi (`growing`,
Marmara): meyve ithal (Marmara'da meyve yok); 332.–333. ayda istenen 5.129 meyvenin 3.250'si
geliyor, 334. ayda gıda tesisi `InputLimited` olup işlerini 505'ten 339'a indiriyor ve
işçileri çıkarıyor; meyve 335. ayda dönüyor, işler açılıyor (531 → 572) ama kadro ayda ~10–15
kişi artıyor, 343. aya kadar talebin altında üretiyor. Yani tek aylık girdi kesintisi s10'daki
"girdinin yettiği kadar çalışma" kuralıyla dokuz aylık gıda açığına dönüşüyor. Kural
kullanıcının onayladığı kural olduğu ve meyve kesintisinin sebebi ölçülmediği için
dokunulmadı; güvence testleri (`baseline`, `together`) bu senaryolarda tutuyor.
*s13'te sebebi ölçüldü ve kapandı (Akdeniz'in küçük ucuz alımı satışını susturuyordu): §4.8.*

### 4.8 Gıda açığı, büyümeyen tesis ve Doğu petrolü (s13; uygulandı; commit edildi)

Sahibi uyurken, onun adına Victoria 3'e en yakın seçenekle yapıldı. Sınır gevşetilmedi,
geçsin diye sayı ayarlanmadı. Ölçümlerin hepsi 50 oyun × 500 aydır (10 senaryo + 40 dev
dünyası). Ölçüm programı `target/backup/s13/exp`; çıktılar `exp/base.txt` (önce),
`exp/p1.txt` (1. parça), `p2.txt`, `p3.txt`, `wells-p1.txt`, `wells-p2.txt`.

#### 1. parça: gıda %79,8'e iniyordu (commit `e80f8d1`)

**Sebep (ölçüldü, `growing`, Marmara, 331.–333. ay).** Akdeniz'in meyve bahçesi ~19.000–28.000
stokla meyvesi olmayan dört bölgeye (Marmara, İç Anadolu, Doğu, Güneydoğu) ayda ~8.000
meyve satıyordu. Ege'nin varış fiyatı (386) Akdeniz'in fiyatından (387) bir kuruş düşük
olunca Akdeniz'in gıda tesisi Ege'den 22 birimlik **ucuz alım** isteyebildi. Eski kural
"yurt içinden herhangi bir isteği olan bölge alıcıdır, alıcı satmaz" olduğu için Akdeniz o
ay yurt içine hiç satmadı. Ege tek başına yetmedi (5.129 birimin 3.250'si geldi), dört
bölgenin gıda tesisleri girdi kısıtına düştü, işçi çıkardı. Kadro yavaş döndüğü için açık
9 ay sürdü. Kıtlıkta yapılan ihracat yalnız 1–3 birimlik yuvarlama artığıydı (Ege,
331.–333. ay). "Kademeli küçülme" adayına gerek kalmadı: açık onsuz tümüyle kapandı.

**Kurallar.**
- *Net alıcı ya da net satıcı* (`trade::Market::buyers`). Bölge o ay ya alıcıdır ya
  satıcı, hiçbir zaman ikisi birden değil. Kıtlıktaki bölgelerin ondan istediği miktar
  (satılabilir stoğuyla sınırlı) kendi yurt içi isteğinden büyükse satıcıdır ve o ay yurt
  içinden almaz. Victoria 3'te pazarın satış emirleri birikir; bir bölge küçük bir ucuz
  alım için büyük satışını bırakmaz.
- *Yurt içi alıcı önce gelir.* Yurt içi istekleri stoğunu aşan (kesilen) satıcının
  yuvarlama artığı yurt dışına satılmaz.
- *Zararda kâr payı yok* (`finance::payout`). Zarar (ya da sıfır kâr) ayında kâr payı
  ödenmez. Eskiden zarar ayında da yedeğin üstündeki fazlanın bir kısmı ödeniyordu.
  Victoria 3'te zarardaki bina kâr payı dağıtmaz, kasasından yer. Bu kural ilk iki
  kuralla birlikte zorunlu oldu: ilk iki kural tek başına
  `tree.rs::a_long_bad_harvest_closes_no_chain`'i kırmızıya çevirdi. Kural kriz sırasında
  Marmara'yı Ege'ye tahıl satıcısı yaptı; Ege'nin gıda tesisi ayakta kaldı. Ama Ege'nin
  4–5 iş yerlik alet tesisi 13.–72. ayın krizinde, zarar ederken ayda ~10.000 kâr payı
  dağıttı (kasa 573.000 → 137.000). Kriz sonrası girdi alamadı ve 112. ayda kapandı (önce
  194). 50 tabanda 240 ay, Ege hasadı %10 iken Ege kapanışları:

  | | alet | petrol | gübre |
  |---|---|---|---|
  | önce | 24 (13'ü ≤120. ay) | 42 (15) | 9 (7) |
  | ilk iki kural | 42 (37) | 50 (0) | 8 (0) |
  | üç kural | 4 (4) | 28 (0) | 1 (0) |

**Testler.**
- Yeni:
  - `trade::tests::a_net_seller_keeps_selling_into_a_shortage`
  - `trade::abroad::tests::a_rationed_seller_exports_nothing`
  - `finance::tests::a_loss_month_pays_nothing`

  Üçü de eski kodla kırmızıydı.
- Beklentisi değişenler:
  - `trade::tests::a_region_that_cannot_buy_still_sells`: orta bölgenin stoğu 9.000 →
    1.310. Satılabilir 10 < ucuz isteği 25 olsun diye: büyük stokla kıt bölgeye artık
    net satıcıdır, testin anlattığı durum (alamayan bölge yine satar) küçük stokla
    kurulur.
  - `trade::tests::a_region_that_sells_cannot_start_buying`: 2. bölge `seller(385, 9.000)`
    → `seller(385, 1.400)`, net alıcı olsun diye.
  - `month::tests::a_facility_without_jobs_pays_no_dividend`: kârlı ay (kâr 1) ile
    yazıldı; eskisi kâr 0 ile ödeme bekliyordu.
- Bozma: kıtlık isteği satılabilir stokla sınırlanmazsa
  `a_region_that_cannot_buy_still_sells` kırmızı.
- İzler: gıda izinin 100 oyunundan 10'u (hepsi `price_crisis`; kâr payı kuralı) ve ülke
  izinin 20'si yeniden kaydedildi. Ülke izinde kural 1. aydan çalışıyor: meyve kıtlığına
  satış ve bir 2 birimlik tahıl ihracatı.

**Ölçüm (önce → sonra).**

| Ülke (firmalı) | önce | 1. parça |
|---|---|---|
| Gıda stoğu en düşük / medyan (bps, 24.+ ay) | 7.980 / 14.481 | 13.184 / 14.489 |
| Karşılanmayan gıda (birim) | 153.243 (7 oyun) | 0 |
| Isınma en düşük | 12.421 | 12.455 |
| Sepet açığı (ev eşyası, giysi, mobilya) | her biri 6 bölge-ay, en düşük 8.977 | 2 bölge-ay, 9.186 (Karadeniz 80. ay, `price_crisis`) |
| En büyük firma payı en çok / ort. | %25,1 / %20,9 | %24,9 / %20,8 |
| 5 firma seviye tutuyor | 50/50 | 50/50 |
| 500. ay bağımsız payı en az / medyan / en çok (bps) | 1.010 / 1.283 / 1.902 | 833 / 1.202 / 1.901 |
| Doğu petrol: duran / kapanan | 50 / 50 | 50 / 50 |

Firmasız ülkede de gıda en düşük 7.980 → 13.184. Gıda senaryosunda gıda en düşük 12.960
(aynı), en büyük firma payı %26,1 / %22,1. Bağımsız payı <%5 olan oyun sayısı 40;
`base.txt`'de de böyle, yeni değil.

#### 2. parça: yeniden kurulan ya da küçük tesis büyümüyordu (commit `5aba5ca`)

**Sebep** (`foreign-trade-plan.md` §12.3). Kurdurmanın kazancı (`stake::gain`)
bugünkü kârın payıydı. Yeni seviyelerin satacağı ek mal sayılmıyordu. Tek seviyeye seviye
ekleyen firma kârın yarısını alıyordu, geri ödeme ~106 ay > 96.

**Kural** (`stake::build_gain`, `stake::new_levels_profit`). Tesiste karşılanmayan yerel
talep varsa, kurdurma teklifinde yeni seviyeler bugünkü seviyeler kadar kazanır (seviye
başı ortalama kâr). Ama satabilecekleri karşılanmayan talep kadardır:

E = P × min(k × üretim, talep × L) ÷ (L × üretim)

- Karşılanmayan talep = talep − satış (`world::shortfalls`); yurt dışı pazarların
  karşılanmayan isteği düşülür, ucuz alım zaten talep sayılmaz.
- Talep, üretim ya da kâr yoksa E = 0 ve kazanç bugünküyle aynı.
- Satın almalar değişmedi.
- Denetim (`growth::check` → `growth::unmet_profit`, `purchase::rebuilt_gain`) E'yi
  `stake` kullanmadan yeniden hesaplar.
- Tek kural yetti. "Tesis kârını sonraki adımı için tutsun" seçeneği gerekmedi.

**Testler.**
- Yeni:
  - `stake::tests::without_unmet_demand_a_build_gains_as_before`
  - `stake::tests::a_build_with_unmet_demand_counts_the_new_levels_sales`
  - `growth::tests::unmet_demand_makes_a_small_plant_worth_growing`
  - `growth::tests::the_check_counts_unmet_demand_too`
- Beklentisi değişen yok. Test sitelerine `shortfalls` alanı eklendi (boş = sıfır).
- Bozmalar: `min` yerine `max` (stake'te ve denetimde), denetimin talebi görmemesi,
  teklifin talebi görmemesi; dördü de yakalandı. Zarar korumasının (`year <= 0`)
  kaldırılması yakalanmadı. Zararda E negatif olur, kazanç zaten yoktur; davranış aynı
  (eşdeğer bozma).
- İzler: gıda izi 100/100 aynı. Ülke izinin 5 firmalı oyunu (away, growing, migration,
  mixed, together) değişti, çünkü talebi karşılanmayan tesislere kurdurma geldi.
  Firmasızlar aynı.

**Ölçüm.**
- Tek kuyulu Ege düzeni (`solo-ege+f:x40000@120`; §12.3'ün oyunu): yeniden kurulan kuyu
  eskiden 500. aya kadar 17 iş yerinde kalıyordu (`wells-p1.txt`, 1. parçayla da aynı).
  Şimdi 200. ayda 68, 300. ayda 187, 500. ayda 442 iş yerinde; üretim 630 → ~13.300
  (`wells-p2.txt`, baseline).
- Ülke:
  - en büyük firma payı %24,9 / %20,9 (kazanan 34/13/2/0/1);
  - 5 firma 50/50;
  - bağımsız payı hiçbir ay <%5 değil (500. ayda en az %8,3);
  - gıda en düşük 13.184.
- Gıda senaryosu birebir aynı.

#### 3. parça: Doğu petrolü (commit `2228d94`)

İki parçadan sonra da Doğu'nun %30 verimli kuyusu 50/50 oyunda duruyor ve kapanıyordu.
Kaynak tablosundan Doğu'nun petrolü kaldırıldı (veri kararı, sahibi adına; kuyu baştan
kapalı başlar). Ülke izinin 20 oyunu yeniden kaydedildi.

- `check_never_stopped` geçiyor ve test oldu: `tests/country.rs::no_facility_stops`.
  Eski veriyle kırmızıydı (baseline 14. ay Doğu).
- `check_society` hâlâ tutmuyor. `together` Doğu nüfusu 5.226, şirketsiz 5.473 (baş
  6.000); önce 5.135. `baseline` Doğu işsizliği 966 / 746 (önce 1.120) ile geçiyor. Not
  güncellendi.
- Ölçüm:
  - duran / kapanan 50/50 → 0/0;
  - gıda en düşük 13.157, ısınma 11.899;
  - sepet açığı her malda 4 bölge-ay, en düşük 9.210 (Karadeniz 80. ay);
  - en büyük firma payı %27,0 / %20,9 (kazanan 44/6/0/0/0);
  - 5 firma 50/50;
  - 500. ay bağımsız payı 859 / 1.276 / 2.042.

#### Hâlâ yanlış ya da doğrulanmayan

- `together`'da Doğu nüfusu kontrolden %4,5 düşük (güvence tutmuyor). Sebebi ölçülmedi.
- Karadeniz'in 80. ay sepet açığı (`price_crisis`) duruyor.
- Ege'nin küçük tesisleri uzun kötü hasatta hâlâ kapanabiliyor (alet 4, petrol 28; testin
  tabanında kapanmıyor). Çekirdek kadro + çok küçük tesis tuzağı (s10) çözülmedi.
- Kâr payı kuralının gıda dışındaki senaryolarda etkisi yalnız bu ölçümlerle görüldü.
- Karşılanmayan talep kuralının ağaçta (`tree`) kaç tesisi büyüttüğü sayılmadı; tree
  testleri geçiyor.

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
