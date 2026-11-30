# Toplum: 1–3. aşama araştırması

Durum: **4. bölümdeki 1–3. aşamalar uygulandı** (2026-11-30, commit yok). 4. aşama
basit eğitimdir; kuralları `docs/society-plan.md` düzeltme 5'tedir ve bu dosyadaki
eğitim notlarının (3. aşamadaki okul kuralı, daha iyi işe geçiş) önüne geçer. Nüfus, iş/gelir ve ihtiyaç konularında
üç ayrı araştırma yapıldı. Çelişki olursa bu dosyanın 3–5. bölümleri
`docs/society-plan.md` dosyasının önüne geçer. Bütün oyun sayıları **denenecek
denge değerleridir**; hiçbiri kaynaklarda ölçülmüş değildir.

Etiketler: **[K]** Claude ayrıca kontrol etti · **[A]** yalnız agent raporunda ·
**[T]** tasarım kararı.

## 1. Kanıtlar

### Nüfus
- Gelir ile doğum arasında her yerde geçerli tek bir yön yok. Eskiden ilişki
  negatifti; zengin ülkelerde zayıfladı, bazılarında tersine döndü. **[K]**
  yalnız özet: <https://www.nber.org/papers/w29948>
- Diğer şeyler sabitken erkeğin *ek* geliri genelde doğumu artırıyor. **[A]**
  <https://docs.iza.org/dp15224.pdf>, <https://docs.iza.org/dp5959.pdf>
  (ikisi de Claude'a 403 verdi)
- Krizlerde doğumlar azalabiliyor; etki yaşa, eğitime ve cinsiyete göre değişiyor.
  **[A]** <https://www.demographic-research.org/volumes/vol29/4/29-4.pdf>,
  <https://repec.iza.org/dp6707.pdf>
- Kıtlıkta doğumlar düşüyor, sonra kısmen toparlanıyor (Bangladeş 1974–75:
  −%34, sonra +%17). Bu, "ertelenen doğumların %50'si geri gelir" demek değil.
  **[A]** <https://catalog.ihsn.org/citations/68092>
- Konuta erişim doğumu artırabiliyor; bölgedeki konut kapasitesi için doğrudan
  kanıt yok. **[A]** <https://ideas.repec.org/p/cpr/ceprdp/19805.html>
- Türkiye'de aile hekimliği ölümleri azalttı: bebek %25,6, 1–4 yaş %22,9,
  yaşlı %7,7. Etki zamanla güçlendi. **[K]** özet:
  <https://www.nber.org/papers/w21510>
- Eğitim doğumu geciktiriyor; toplam doğum sayısına etkisi net değil. **[A]**
  <https://ideas.repec.org/p/erg/wpaper/470.html>

### İş ve gelir
- Türkiye'de işsizlikten aylık çıkış %9,4 (2006'dan itibaren) ve %9,5
  (2006–2011); çalışırken işsiz kalma %1,3 ve %1,1. Çıkışların hepsi iş bulma
  değil, veri de eski. **[K]** özetler:
  <https://ideas.repec.org/p/tcb/wpaper/1210.html>,
  <https://ideas.repec.org/a/mes/emfitr/v50y2014i3p28-44.html>
- Krizde önce iş kayıpları artıyor, toparlanma gecikiyor. İşe alım hem iş
  arayanlara hem boş işlere bağlı. **[A]**
  <https://www.nber.org/papers/w14617.pdf>,
  <https://personal.lse.ac.uk/petrongo/jel-final.pdf>
- Ortalama gelir yoksulluğu gizler; yoksulluk açığı kaç kişinin sınırın altında
  kaldığını ve açığın büyüklüğünü birlikte ölçer. **[A]**
  <https://www.fao.org/4/x5784e/x5784e0m.htm>

### İhtiyaçlar
- Gıdanın bulunması yetmez, insanların ona erişebilmesi gerekir. **[A]**
  <http://www.fao.org/4/al936e/al936e00.pdf>
- Ağırlıklı ortalamada bir ihtiyaç başka bir eksikliği gizleyebilir. **[A]**
  <https://knowledge-for-policy.ec.europa.eu/sites/default/files/jrc47008_handbook_final.pdf>
- İşsizlik gelir kaybı dışında da refahı azaltıyor; yoksulluğa alışma zayıf.
  İki çalışma da Almanya'dan (ilki yalnız erkeklerle), yalnız özetleri okundu.
  **[A]** <https://econpapers.repec.org/RePEc:bla:econom:v:65:y:1998:i:257:p:1-15>,
  <https://econpapers.repec.org/RePEc:tpr:restat:v:98:y:2016:i:3:p:591-600>

### Oyunlar
Örnekler küçük forum başlıkları, rehberler ve geliştirici yazıları; **genel
oyuncu görüşü sayılmaz**. Özgün tasarım için çıkarılan dersler **[A/T]**:
- Yaşları birbirine yakın büyük gruplar ani ölüm dalgaları yaratabilir.
- Boş iş, uygun aday ve engel birlikte gösterilmezse işsizlik anlaşılmıyor.
- Tek refah sayısı yetmez: hedefi, en büyük nedenleri ve sonuçları da göster.

## 2. Hesapla görülen sorunlar

| Sorun | Sonuç | Durum |
|---|---|---|
| Tek 15–64 grubu, yılda %2 emeklilik | 15 yaşında katılanların, ölümler hariç, **%18'i 10 yılda, %46'sı 30 yılda** emekli | [K] |
| Yaş bilgisinin kaybolması (tek grup → tek tek yaş) | Dengeli −1,0 → **−2,6**; büyüyen +40,5 → **+49,2**; yaşlanan −25,8 → **−31,8** (nüfus, %). Bilerek çarpıtılmış genç/yaşlı başlangıç: **+11,2 / −16,5**, tek grupta ikisi de −1,0 | [K] farklı doğum yaşlarıyla; agent çok yakın buldu. Kesirli prototip, yeni yetişkin başına doğum eşit |
| Kalıcı +%20 doğum | Dengeli senaryo **+%11,5**, ±%10 sınırını aşıyor. −%20 doğum: −%12,7; ayrıca +%25 ölüm: −%18,5 | [K] |
| Yılda bir kez nüfus hesabı | Deneme modelinde işsizlik yıl içinde %5,05–6,69 arasında gidip geliyor; giriş ve emeklilik aylara yayılınca %5,49–5,51. Yalnız emekliliği yaymak yetmiyor | [A] |
| İş arayan sınırı olmadan işe alım | 800 işle işsizlik bir ayda %4,4 → %0 | [A] |
| Bütün yeni yetişkinlerin temel eğitimli olması | 492. ayda 837 boş iş ve %21,6 işsizlik | [A]; kural planda var [K] |
| En büyük kalan yuvarlaması | Toplam %70 azalırken 5 kişilik grup 5'te kalıyor | [A]; kural planda var [K] |
| Yalnız ortalama gelir | Ortalama %136,7; ihtiyaç başına korunan karşılama %94,1; işsizler %30. İşe giriş örneği de kişi kişi tutuyor | [K] |
| Gıda sıfırken refah hedefi | 100 üzerinden **70**; gelir sıfırken 85 | [K] |
| Değişen iş ağırlığı | Çalışan oranı %70 → %67 iken mevsimlik iş ek ağırlığı kalkarsa hedef **9.438 → 9.505** | [K] |
| İşgücünden çıkış | 70 çalışan sabit, işgücü 100 → 80: hedef **9.550 → 9.813** | [K] |
| Krizi affetme süresi | Her üç ayda bir gıda sıfırlansa da 2 normal ay sonra hak yenilendiği için refah hiç düşmüyor | [K] |
| Toparlanma testi | Denge noktasından başlayan ve arzı hemen düzelen krizde, refah hedefi 0'a inse bile fark 12 ay sonra 180; 300 sınırı neredeyse hiçbir hatayı yakalamaz | [K] |
| Nüfus etkisi testi | En yüksek etki bile 1–2 yıllık güncellemede nüfusu yalnız %0,62–1,22 azaltıyor; "en fazla %2 fark" testi etki hiç çalışmasa da geçer | [A] |

## 3. Raporların çeliştiği yerler ve öneri

1. **Refah hangi geliri kullansın?** İş raporu grupları, ihtiyaç raporu bölge
   ortalamasını öneriyor. Öneri: 2. aşamanın beş grubunu kullan (üç iş grubu,
   işsizler ve bakmakla yükümlü oldukları, emekliler). Temel ihtiyaçları ve
   kalan geliri **grup grup hesapla, sonra topla**. `min(gelir, sepet)` bu iki
   parçaya tam bölünüyor; kayıp iki kez sayılmıyor **[K, küçük sayılarla
   eksiksiz denendi]**. Maaş destekten düşük değilse çalışanın işsiz kalması
   korunan karşılamayı artırmıyor **[K, kesirli modelde tek iş grubuyla 200 bin
   rastgele deneme, kanıt değil]**. Gruplar gerçek hane değil; grup içi
   eşitsizlik görünmez.
2. **Para eksikliği doğumları iki kez azaltmasın.** Gıda ve konut erişimi artık
   parayı da içeriyor. Doğumda ayrı gelir etkisi yalnız **temel ihtiyaçlardan
   sonra kalan gelir** için geçerli olsun.
3. **Bakım doğumu etkilemesin**, yalnız ölümleri etkilesin. Çocuk bakımı
   ileride ayrı eklenirse yeniden bakılır.
4. **İlk yıl sorunu:** aylık hesapta sabit yıllık pencere yerine bölge başına
   kayan geçmiş tut. Başlangıç geçmişi etkisiz (nötr) olsun.
5. **"1. aşama sonuçları aynı kalmalı" testi**, yenilenmiş 1. aşamayı esas
   alır. İş tablosu ölümleri ve emeklileri ayrıca hesaplamaz, nüfustan alır.
6. **Yeni yetişkinler** aylara yayılır ve iş aramıyor olarak başlar. Katılım
   hızı (başlangıç önerisi ayda %1) gençleri çok bekletmemesi için ayrıca denenir.

## 4. Ekle / değiştir / çıkar

### 1. aşama — 2. aşamadan önce
| | Ne | Neden |
|---|---|---|
| **Değiştir** | 15–64 → 50 tek yaş. Meslek tablosuyla çarpılmaz, ayrı tutulur; toplamlar eşit olmak zorunda | Emeklilik ve doğum zamanlaması |
| **Değiştir** | Doğum yaşa göre ağırlıklı olsun; %2 emeklilik yerine 65'e gelme | Aynı |
| **Değiştir** | Doğum, ölüm, 15 ve 65'e geçiş aylara yayılsın (iki bekleme grubu) | İşsizlikte yıllık sıçramalar |
| **Ekle** | Açık ve yumuşak başlangıç yaş dağılımı; raporda 100 yetişkin başına doğum ve yaş/oran etkisi | Nüfus değişiminin nedeni görünür |
| **Koru** | Korunum, tam sayı, rastgelelik yok, üç senaryo; tek 65+ grubu | Sağlam; 65+ içindeki yaşlar görünmez |
| **Ekleme** | Cinsiyet, çiftler, tek tek haneler | Bu aşamada gerekmiyor |

Bölge başına 17 → **68** grup (15 çocuk + 50 yetişkin + 65+ + iki bekleme).
Planın son hâli bölgede 86 → yaklaşık **138**, toplam **966**. Üç yaş bandı
yeterli değil. İki bekleme grubu ile tek tek yaşlar **birlikte denenmedi**.

### 2. aşama — iş ve gelir
| | Ne |
|---|---|
| **Ekle** | Normal işten ayrılma; aylık iş bulma sınırı; ay ay değişebilen senaryo girdileri |
| **Ekle** | Beş gelir grubu, korunan karşılama, en fazla yoksulluk uyarısı; destek ödemeleri "dış kaynak" etiketiyle |
| **Değiştir** | Yeni yetişkinlerin eğitimi senaryodan gelsin; `ceil` yerine kalan taşınsın; yuvarlama kesim noktası her seferinde kaysın |
| **Koru** | 28 grupluk iş tablosu (nüfus yaş tablosu ayrı), hemen işten çıkarma, yavaş işe alım, eğitime göre sabit katılım hedefi |
| **Ertele** | Daha iyi işe geçiş → 4. aşama |
| **Ekleme** | Maaşa göre işe alım, birikim, şirket kimlikleri (gizli ikinci ekonomi olmasın) |

Aylık sıra: doğrula ve nüfus değişimini uygula → işgücüne katılım → o ayın iş
bulma sınırı → normal ayrılma → işten çıkarma → işe alım → gelir. O ay işini
kaybeden aynı ay işe alınmaz. Denenecek ilk oranlar: ayrılma %1,2, boş işlerin
doldurulması %25, iş bulma sınırı %20, katılım %1. Bu iki oran yaklaşık **%6
taban işsizlik** doğuruyor; oranlar taranarak seçilmeli **[A]**.

### 3. aşama — ihtiyaç, refah ve nüfus etkisi
| | Ne |
|---|---|
| **Koru** | 7 ihtiyaç; yalnız eksik ihtiyaçta etkili ağırlıklar; en fazla +%25 ek ağırlık; −3/+2 puan yumuşatma |
| **Değiştir** | Gıda, konut ve ısınma erişimi = **fiziksel arz ile paranın yettiği oranın küçüğü** (çarpılmaz). Bu, eksikliği olduğundan az gösterebilir |
| **Değiştir** | Gelir = temel ihtiyaçlardan sonra kalan kısım. Yeni senaryo girdisi: aylık temel ihtiyaç maliyeti (sepeti aşmaz, kıtlığa tepki vermez) |
| **Değiştir** | İş = çalışanlar ÷ (işgücü ile başlangıç katılım hedefinin büyüğü); işgücünden çıkmak iyileşme sayılmaz |
| **Değiştir** | Affetme hakkı 12 normal ay sonra yenilensin; ağırlıklar yılda en fazla temelin %5'i kadar değişsin |
| **Değiştir** | Düşük gelirin ek gıda ağırlığı yalnız fiziksel eksikte geçerli |
| **Ekle** | %20'yi aşan eksik için ek kayıp: gıda en fazla 50, konut ve bakım 15'er, ısınma 5 puan. Ağır bir kuraldır, denenmeden sabitlenmez |
| **Ekle** | Çalışma çağı payı iş önceliğini artırır |
| **Çıkar** | Kullanılmayan beceri, mevsimlik iş ve bağımlı kişi oranı ek ağırlıkları |
| **Koru** | Eğitim = okul yeri; gelir, doğum ya da ölümü etkilemez (4. aşamaya kadar) |

Kalan risk: doğum ve ölümler yaşa bağlı öncelikleri değiştirerek refahı çok az
oynatabilir (denemede ~0,13 puan). Yaş etkisini dondurmak bunu bitirir ama
yaşlandıkça değişen öncelikleri kaldırır; öneri **etkiyi koruyup ölçmek** [T].

**Koşulların nüfusa etkisi (eski düzeltme 1'in yerine, simüle edilmedi):**
- %100 karşılama **etkisizdir**; bolluk kalıcı doğum artışı vermez. Her ayın
  eksikliğinden önce 5 puan düşülür, sonra 12 aylık ortalama alınır. `F` gıda,
  `H` konut, `C` bakım eksikliğidir (0–1).
- `I`: kalan gelirin bölgenin kendi 60 aylık ortalamasına göre düşüşü. Düşük
  ama sabit gelir zamanla etkisiz olur.
- Doğum azalması `min(%20, %40·F + %15·H + en fazla 5 puan %10·I)`. Doğumdan 9
  ay önce biten pencere kullanılır; ilk 21 ay başlangıç geçmişi etkisizdir.
- Gıda ve gelir yüzünden azalan doğumların yarısı (%50 **ölçülmüş değil**)
  ertelenenler sayacına girer. Azalma %5'in altına inince her ay kalanın 1/24'ü
  döner; doğum temel oranın %110'unu ve sayaçtaki miktarı aşamaz. Anne-baba
  yaşının ilerlemesi ve göç hesaba katılmaz.
- Çocuk ve 65+ ölümü en fazla +%25 artar: `%50·F + %25·C`; 15–64'te etkinin
  yarısı uygulanır. Pencere bir önceki ayda biter. Ani ölüm dalgası olmaması
  için bu bilinçli bir oyun yumuşatmasıdır; gerçek kıtlık daha hızlı öldürebilir.

## 5. Testlere eklenecekler
- Her şok, şoksuz eşiyle karşılaştırılır. Yalnız üst sınır değil, **etkinin
  gerçekten oluştuğu** da kontrol edilir. Nüfus etkisi açık/kapalı denenir.
- Kalıcı kıtlıklar, yavaş düzelen arz, şokun başladığı ay ve iş → doğum → işçi
  kısır döngüsü denenir. %2 nüfus sınırı korunur.
- Tam karşılama, etkisi kapalı çalışmayla aynıdır. Sabit yüksek gelir doğumu
  artırmaz. Geri dönen doğum ertelenenden fazla olamaz.
- İş, gelir ya da arz kötüleşince **yalnız ağırlık değişti diye refah artamaz**.
- Küçük gruplar da azalabilir. Boş iş, aday ve engeli kaydedilir. Yaş, iş ve
  nüfus toplamları ile bölge adı değişimi testi kişi kişi tutar.

## 6. Türkiye referansları (oyuna alınmadı)
Agent'lar rakamları TÜİK *Türkiye in Statistics 2025* PDF'inden okudu **[A]**.
Aynı bağlantı Claude'a **403** verdi; **kullanılmadan önce yeniden kontrol
edilmeli**. Bunlar ulusal rakamlardır, 7 bölgenin hedefi ya da özelliği
değildir. İBBS-2 bölgeleri 7 coğrafi bölgeyle eşleşmez; oranların ortalaması
alınmaz.

| Gösterge | 2025 (aksi yazmıyorsa) |
|---|---|
| 0–14 / 15–64 / 65+ | %20,4 / 68,5 / 11,1 |
| Toplam doğurganlık | 1,42 |
| Kaba doğum / ölüm hızı (binde) | 10,4 / 5,7 |
| İşgücüne katılım / işsizlik, 15+ | %53,5 / %8,3 |
| Göreli yoksulluk (%50 / %60 medyan; gelir 2024) | %13,0 / %20,6 |
| Ciddi maddi ve sosyal yoksunluk | %11,9 |

İBBS-2 aralıkları Eurostat API'sinden **[A]**: 15–64 katılım %44,8–65,5;
15–74 işsizlik %5,6–11,6. Gelir yoksulluğu oyundaki sepetle, mutluluk oranları
da oyundaki refahla aynı şey değildir.

## 7. Belirsiz kalanlar
- Oranlar, ağırlıklar, pencereler ve geri dönüş payı **kaynaklarla
  belirlenmiyor**; denenerek seçilmeli.
- Gıda ya da konutun doğuma etkisi için Türkiye'ye özel tahmin bulunamadı.
- Açılamayanlar: Sobotka derlemesi, BM yöntem raporu ve OECD bölge sayfası.
  İncelenen özetlerin çoğu başka ülkelerden ya da eski.
- "Bakım" sağlık mı, yaşlı bakımı mı, ikisi birden mi; 3. aşamadan önce
  tanımlanmalı. Öneri: temel sağlık ve yaşlı bakımı, çocuk bakımı hariç.
- Şirketler bağlanınca destek ödemelerinin kaynağı gerçek bir kayda dönüşmeli.
