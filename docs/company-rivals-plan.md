# Rakip şirketler (plan, 2026-11-30)

**Durum: yalnız plan. Kod ve ölçüm yok.** Kurallar ve sınırlar ölçümden önce
yazıldı; sınırlar gevşetilmez. Yatırım ve karakterin temeli `company-ai-plan.md`,
şimdiki kurallar `company-plan.md`, kaynaklar `company-research.md` içindedir. Burada
yalnız eksik parçalar ve değişen kararlar vardır. Bütün sayılar oyun değeridir.

## Amaç ve kapsam

Bir bölgede birden çok gıda şirketi müşteri için yarışır. Şirketler kazandıkları
parayla başka bölgelere girer, büyür ya da çekilir. Oyuncunun şirketi sonradan aynı
sistemi kullanacak.

**Yok:** oyuncu, harita, kredi, hisse, reklam, kalite, kartel, çalışan bir şirketi
satın alma, ham maddede yerel rekabet. Ham madde üreticisi bölgede tek ve bağımsız
kalır; yatırımcıların onu kurması ya da alması sonraki ayrı bir adımdır. Toplum kodu
ve canlı oyun değişmez.

## Yapı

- **Tesis:** bir bölgedeki gıda işletmesi. Bugünkü `Company`'nin kasası, işçisi,
  stoku, ham maddesi, fiyatı ve günlük kuralları tesiste kalır.
- **Firma:** tesislerin sahibi. Ayrı bir **yatırım kasası** ve karakteri vardır. Bir
  firmanın aynı bölgede en çok bir gıda tesisi olur; yoksa tesisi bölerek daha çok
  yeni müşteri alabilirdi.
- **Başlangıç:** 7 firma, bölge başına 2 eşit tesis (firma başına 2 tesis). İki tesis
  birlikte bugünkü tek şirket kadardır: iş, stok, para ve talep artmaz. Firma–bölge
  eşleşmesi kurallarda verilir, testlerde değiştirilir.
- **Bağımsız sahip:** batan tesisi hiçbir firma almazsa bugünkü gibi dış parayla
  devralır. Yatırım yapmaz; amacı bölgenin gıdasız kalmamasıdır.

## Üç adım

Her adım kendi sınırlarını geçmeden sonrakine geçilmez.

### C: aynı pazarda iki tesis (yatırım ve firma kasası yok)

1. **Müşteri payı:** her tesisin **pay puanı** vardır; bölgede toplam 10¹²'dir.
   Yalnız oran kullanılır, puan kişi değildir; nüfus değişince yeniden bölünmez.
2. **Seçim:** her ay puanın **%2'si** yeniden seçer (yılda yaklaşık %21,5; aynı
   tesisi yeniden seçebilir). Ağırlık `(en düşük fiyat / tesisin fiyatı)^8`'dir;
   fiyatlar ay başındakilerdir. Bölmeler aşağı yuvarlanır. Toplam puan her ay tesis
   sayısından az eksilebilir; oranlar için önemsizdir. Bugünkü pay ağırlığa
   girmez; yoksa müşterisi olmayan yeni tesis hiç büyüyemezdi.
3. **Satış ve bölge dükkânı:** tesisler malı dükkâna, dükkân hanelere satar. Dükkân
   kâr etmez, fiyat belirlemez; yalnız küsuratı taşır.
   - `gereken = talep − dükkânda kalan` (en az 0). Her tesis
     `min(stok, yukarı yuvarlanmış gereken × pay)` verir.
   - Eksik kalırsa, kalan stoklarla orantılı ve **yukarı** yuvarlanarak bir kez daha
     istenir. `satış = min(talep, dükkânda kalan + verilenler)`.
   - Artan mal dükkânda ertesi aya kalır. Miktarı **her zaman tesis sayısından azdır**.
   - Stoğu kendi payına yetmeyen tesisin puanının **%10'u** da ertesi ay yeniden
     seçer. Stoğu olmayan tesis ağırlık almaz; hiçbirinde yoksa kimse geçmez.
4. **Öğrenilen talep:** ilk adımda kendi payından istenen + ikinci adımda
   gerçekten verilen mal. Karşılanmayan dış istek öğrenilmez.
5. **Fiyat:** bugünkü maliyet, stok ve kâr payı kuralı değişmez. Tesis rakibin
   fiyatına bakmaz, **payı büyüdü diye kâr payını artırmaz**.
6. **Hane fiyatı:** sepete, ay başı müşteri paylarına göre ortalama fiyat girer. Mal
   bitip satış kayarsa ya da dükkânda mal kalırsa tesislere ödenen para farklı olur.
   Fark, maaş hesabındaki gibi bölgesel bir **fiyat hesabına** yazılır ve sonraki
   ortalamalarda kapatılır.
   Ortalama hiçbir ay tesis fiyatlarının dışına çıkamaz; kapanmayan fark taşınır.
7. **İşçi:** taraflar sabit üç taneden `tesisler + ham madde + diğer`e çıkar. Bugünkü
   kalma, geçiş ve yeni işçi kuralları aynıdır; prim tesis başınadır.
8. **Ham madde:** alıcı bölge değil **tesistir**; siparişi, parası, stoğu, maliyeti
   ve kıtlık fiyat sınırı ayrıdır. Satıcı bölgenin tek üreticisidir. Yerel stok ve dış
   satış, isteğe göre orantılı bölünür. Bölge aynı ay hem alıp hem satamaz.
9. **İşçi küsuratı:** şimdiki `split` artan kişiyi listedeki yere göre verir ve
   kesim noktasını aya göre kaydırır; rakiplerde bu, liste sırası avantajı
   yaratır. Yeni kuralda şirket payları aşağı yuvarlanır. Artan, taraf sayısından az
   kişi kalana kadar boş işlere yeniden bölünür; son kalanlar "diğer işlere" girer,
   işveren bu kişilere de maaş öder. Bu yüzden diğer işlerdeki kişi sayısı, iş
   sayısını **taraf sayısından az** kadar aşabilir; bölgenin toplam işi aşılmaz.
   Eski "aşamaz" kontrolü yalnız bu kadar değişir.
10. **Yerel ham madde** isteğe göre orantılı ve aşağı yuvarlanarak bölünür. Bölünemeyen
    ham madde satılmaz, üreticide kalır. Toplum ham maddeyi doğrudan tüketmediği için
    burada dükkân gerekmez.

**Kâğıt örnek (talep → tesislerin verdiği; satış; dükkânda kalan):**

| Durum | Sonuç |
|---|---|
| 101 gerekli, dükkân 0, iki eşit tesisin stoğu 150'şer | 51 + 51; 101; 1 |
| Ertesi ay yine 101, dükkânda 1 | 50 + 50; 101; 0 |
| 101 gerekli, dükkân 0, stok 30 ve 100 | 30 + 71; 101; 0 |
| 101 gerekli, dükkân 0, stok 30'ar | 30 + 30; 60; 0 |

Kural ayrıca **oyunun dışında**, 20.000 rastgele durumla hesaplandı (1–7 tesis): mal
korundu, satış `min(talep, toplam mal)` oldu, sıra sonucu değiştirmedi, dükkân hep
tesis sayısından az mal tuttu. Pay kuralının yalnız hesapla beklenen davranışı (stok,
maliyet ve kapasite tepkisi **yok**, oyun ölçümü değildir):

- Fiyatı %3,5 düşük tesis 60 ayda %55,0, %5 düşük tesis %57,1 pay alır; payın en
  büyük aylık değişimi 0,14 ve 0,20 puandır.
- 6 ay stoksuz kalan tesisin payı %23,2'ye iner, 60 ay sonra %42,0'ye döner.
- Payı sıfır olan üçüncü tesis 24 ayda %12,8 pay alır.

46'nın rakamları bu hesaptan **önce** yazılmıştı ve değiştirilmedi.

### D: firma kasası, giriş, büyüme ve çıkış (herkes aynı karakterde)

1. **Para:** bugün dışarı giden kâr payının %50'si firmanın yatırım kasasında kalır,
   %50'si sahibine gider. Firma kasası, o ay onaylanan projeler dışında tesise para
   aktarmaz; zarar eden tesis sürekli kurtarılmaz. Kredi yoktur. Kasa, tesislerin 24
   aylık maaşını aşarsa fazlanın 1/12'si sahibine gider; para sınırsız birikmez.
2. **Büyümeyi yalnız yatırım sistemi yapar.** Bugünkü %5'lik otomatik büyüme firma
   tesislerinde kapanır; yoksa aynı ihtiyaca iki kez yatırım yapılır. Bağımsız sahip
   ve ham madde üreticisi eski kuralla sürer. Boş iş yerlerini kapatmak günlük işte
   **kalır** (AI planından sapma: yatırım parası harcamaz).
3. **Ne zaman:** AI planındaki koşul 3 ay sürerse; proje bitince 6 ay beklenir.
   Firma aynı anda en çok bir proje yürütür.
4. **Seçenekler:** bekle; tesisi %5 büyüt; olmadığı bir bölgede tesis kur (bölgedeki
   ortalama tesisin **%25'i**); batan tesisi devral; tesisten çekil.
5. **Giriş bedeli:** iş yerleri + işe başlama yedeği + ilk ham madde ve girdi. İşçi
   ayrıca bulunur; yapım 6 aydır. Para başta ayrılır. Yeni tesis müşterisiz
   başlar ve "maliyet + normal kâr" fiyatıyla açılır; bedava müşteri almaz.
6. **Tahmin:** 48 ay boyunca müşteri kuralının aynısı, süren bütün yapımlar dahil,
   aylık tam sayıyla yürütülür. Talep son 12 ayın eğilimiyle değil **bugünkü
   hâliyle** sabittir. Kazanç = firmanın yatırımdan sonraki toplamı − yatırımsız
   toplamı. Kötü durumda talep %10 az, maliyet %10 çok olur. Geri ödeme normalde 48,
   kötüde 72 ayı aşarsa proje elenir. 72 ay için tahmin 72 aya kadar sürer.
7. **İşçi:** boşta işçi ve kuralın izin verdiği iş değişimi yetmezse proje elenir.
   Yapımda olan tesislerin işçi ihtiyacı da sayılır.
8. **Aynı anda isteyenler:** herkes aynı ay başı verisiyle en iyi tek projesini
   seçer. Bölgedeki istekler **%100, 75, 50 ve 25**'lik ortak ölçekle sırayla, en
   büyüğünden denenir. Bütün isteyenler birbirinin projesini hesaba katıp geri ödeme
   sınırını geçiyorsa o ölçek onaylanır. Hiçbiri geçmezse en kötü geri ödemeli
   isteklerin hepsi (eşitler birlikte) o ay vazgeçer ve ölçekler bir kez daha
   denenir. O da olmazsa kimse yatırım yapmaz. Küçülen giriş, bölge ortalamasının
   %10'undan küçükse elenir. Fazla istemek pay kazandırmaz. Alan, var olanların kârını
   korumak için **daraltılmaz**.
9. **Kilitlenme:** aynı istek 12 ay boyunca yalnız 8. kural yüzünden reddedilirse
   rapora yazılır; 46. sınırda sayılır. Gizli sıra ya da rastgelelik eklenmez.
10. **Çıkış:** tesis 24 ay zarar ettiyse, beklenen sürdürme değeri kapatma
    değerinden düşükse ve bölgede kalan tesisler talebin %100'ünü karşılayabiliyorsa
    çekilir. Önce ham madde almayı bırakır, elindekini işler ve stoğunu satar, sonra
    kapanır; mal ve para silinmez. Kalan para firma kasasına gider. Kapanan
    tesisin pay puanının tamamı o ay kalan tesisler arasında yeniden seçer. Bölgenin **son
    tesisi kapanamaz**. Aynı firma o bölgeye 24 ay geri giremez. İki tesis aynı ay
    çıkmak isterse birlikte denenir; talep karşılanamıyorsa hiçbiri çıkmaz.
11. **Batan tesis:** bugünkü çalışabilme şartları sürer. Geri ödemesi uygun olan ve
    parası yeten firmalar gizli teklif verir. Teklif, beklenen ek kazancı ve yeni
    tesis kurma maliyetini aşamaz; gereken başlangıç parası ayrıca ödenir. En yüksek
    teklif alır ve **kendi** teklifini öder; para eski sahibin kasasına gider. Eski
    sahip kendi batan tesisine teklif veremez. Eşit en yüksek tekliflerde ya da
    teklif yoksa **aynı ay** bağımsız sahip devralır; gıda eşitlik yüzünden beklemez.

### E: dört karakter

AI planındaki Temkinli, Büyümeci, Uzman ve Fırsatçı kullanılır; gizli bonus yoktur.
"Yol" ayarı bu aşamada yeni tesis ya da **batan tesis** tercihidir. Yalnız gıda olduğu
için "odak", az bölgede büyüme ya da çok bölgeye yayılmadır.

| Karakter | Geri ödeme (normal / kötü) | Kasada kalan yedek | Önce denediği |
|---|---:|---:|---|
| Temkinli | 24 / 48 ay | 12 ay maaş | Var olan tesisi büyütür |
| Uzman | 48 / 72 ay | 6 ay maaş | Bildiği ve komşu bölgeler |
| Büyümeci | 72 / 96 ay | 3 ay maaş | Yeni bölge |
| Fırsatçı | 48 / 72 ay | 9 ay maaş | Batan tesis |

Tercih, ancak iki seçeneğin net kazanç/maliyet oranı arasındaki fark en çok %10 ise
kullanılır; kötü bir proje seçtiremez. Tahmin süresi karakterin en uzun süresidir.
7 firmaya 4 karakter eşit dağılmaz. Bu yüzden her dünya, karakterler dört kez
kaydırılarak oynanır; her firma yerinde her karakter bir kez denenir. Galibiyetler
**karakterin oynadığı firma sayısına bölünerek** karşılaştırılır.

**Her kararın nedeni** raporda tek cümledir: "Ege'ye girmedik; yapımdaki iki tesis
bitince geri ödeme 48 ayı aşıyor."

## Her ay tam tutması gereken hesaplar

- **Pay puanı:** yeni toplam ≤ eski toplam; fark her ay tesis sayısından az. Hiçbir
  tesis puanını liste sırasından almaz.
- **Gıda:** her tesiste önceki + üretim = verilen + yeni. Dükkânda önceki +
  verilenler = hanenin aldığı + yeni. Hanenin aldığı = min(talep, önceki dükkân +
  bütün stok); toplumun gördüğü gıda da `önceki dükkân + bütün stok`tur.
- **Hane parası:** hanelerin ödediği (satış × ortalama fiyat) − tesislere ödenen =
  fiyat hesabındaki değişim. Dükkân malın parasını aldığı ay öder; kalan malın
  parası sonraki ayın hesabına girer.
- **Firma:** önceki + kâr payı + çekilme + satılan batık tesis = yatırım + sahibine
  ödeme + yeni. Firma ile tesis arasındaki her aktarım iki tarafta da yazılır. Dış
  yapımcıya, tedarikçiye ve sahibe giden para ayrı görünür.
- **İşçi ve maaş:** bütün tarafların işçi toplamı toplumunkiyle aynıdır; maaş hesabı
  yeniden kurulur.
- **Proje:** parası, iş yeri ve biteceği ay; proje bir kez tamamlanır ve
  kaybolmaz. Ham madde ticareti tesis–üretici gönderilerinden yeniden kurulur.

## Sınırlar (ölçümden önce)

Eski sınırlar geçerlidir; bölge stoğu ve karşılanmayan gıda bütün tesislerin
toplamıdır. Nüfusun %2 sınırı (4) bugün tutmuyor ve **"tutmadı" diye yazılmaya devam
eder.** Aşağıdaki 44'teki ek şart, eski sınırın yerine geçmez. AI planının 1–8.
sınırları da geçerlidir: 1–5, 7 ve 8 D'de, hepsi E'de denetlenir. Onlardaki 40
geliştirme ve 40 test dünyası D kodundan önce dondurulur; **C ayarlanırken test
dünyalarına bakılmaz.** Kapatma testi ayrı kopyada yapılır.

**C:**

44. **Bölünme tek başına ekonomiyi bozmaz.** 10 senaryo, 500 ay. Karşılaştırma iki
    kez yapılır: (a) yeni işçi bölmesi ile `90932f4`, ikisi de tek tesisle; (b) iki
    eşit tesis ile (a)'daki yeni bölme. Her birinde: 24. aydan sonra en düşük stok/ihtiyaç en çok 5 puan
    düşer; ortalama gıda fiyatı farkı ≤%1; her bölgede nüfus farkı ≤%0,5; yeni el
    değiştirme 0. `together`'da Güneydoğu'nun şirketsiz oyuna göre farkı bugünkü
    −%2,2'den (7.656 / 7.830) daha kötü olamaz.
45. **Adil paylaşım:** eşit iki tesis 1.200 ay birebir eşit kalır. Firma kimliği,
    tesis ve bölge listesinin sırası değişince eşleşen sonuçlar birebir aynıdır.
    Puan, mal, dükkân, para ve işçi hesabı 1.200 ayda hatasızdır. Tesis kendi payını
    vermeden başkasının eksiğini karşılayamaz.
46. **Rekabet çalışır ama ani değildir:** tesislerden birinin girdisi kalıcı %5
    ucuzsa 60. ayda payı %50'den büyük, %80'den küçüktür; hiçbir ay 3 puandan fazla
    değişmez. Bir tesis 6 ay üretmezse diğeri stok ve kapasitesi yettiği kadar satar;
    üretim dönünce 60 ay içinde pay %40–60'a döner. Üçüncü, %25 büyüklükteki yeni
    tesis 24 ayda müşteri kazanır ama kapasitesinden fazlasını satamaz.
47. **Kriz:** 43. sınırdaki 42 oyun iki tesisle de 43'ü geçer. Ayrıca toplam açık, tek
    şirketli **ticaretli** oyundan en çok %5 fazladır. Ticaretsiz oyun
    kötüleştiği için sınır geçmiş sayılmaz: her oyun, tek ve iki tesisli ticaretsiz
    sonuçların iyisiyle karşılaştırılır.
48. **Hassasiyet:** aylık seçim %1 / %4, fiyat kuvveti 4 / 16 ve stok bitince geçiş
    %5 / %20 iken 44'ün stok, 45'in hesap ve 46'nın yön koşulları tutar. 100 ve 200
    yılın sonuçları sınır olmasa da yazılır.

**D:**

49. **Giriş:** kalıcı kârlı ve işçisi olan, tek tesisli bir pazara 60 ay içinde bir
    firma girer. Kârsız ya da işçisiz pazara giriş 0. Üç eşit istekte sırayla
    dağıtılan pay 0, sonuç eşittir. 8. kuralın neden olduğu, 36 ayı aşan kilitlenme 0.
50. **Çıkış:** kalıcı %50 talep düşüşünde fazla tesis 120 ay içinde çekilir ya da
    küçülür; çekilmeden 12 ay sonra bölgenin stok/ihtiyacı ≥%95. Son tesisin çıkışı,
    aynı firmanın 24 ay içinde geri dönüşü ve çıkışta kaybolan mal ya da para 0.
51. **Batan tesis:** tek uygun teklif varsa devralınır. Eşit en yüksek teklif, parası
    yetmeyen teklif ve eski sahibin teklifi doğru sonuçlanır. Tesisi çalışabilir olan
    hiçbir bölge yalnız teklif beklediği için bir ay sahipsiz kalmaz.
52. **Yoğunlaşma:** sakin 10 senaryoda 500 ayda hiçbir firma gıda satışlarının
    %50'sini geçmez; en az 5 firma tesis sahibidir. Pay tavanı konmaz. Sınır tutmazsa
    sonuç **nedenine** bakılarak düzeltilir, gizli ceza eklenmez.
53. **Halk:** AI planının 3. sınırına ek olarak sakin senaryolarda ortalama gıda
    fiyatı C'den en çok %1 yüksek, en düşük stok/ihtiyaç en çok 5 puan düşüktür. 43.
    sınır D'de de geçer.

**E:** AI planının 6. sınırı, yukarıdaki dört kaydırmayla. Ek olarak:

54. Karakterler yatırımsız kapalı bir dünyada **hiçbir fark yaratmaz**. Para, yer ve
    seçenekler aynıyken Büyümeci, Temkinli'den önce ya da onunla aynı ay yatırım
    yapar; hiçbir karakter kendi yedeğinin altına inmez.

### Kapatma testleri

| Kapatılan parça | Beklenen |
|---|---|
| Müşterinin yavaş seçimi (herkes her ay seçer) | 46'daki ani değişim sınırı bozulur |
| Fiyatın seçime etkisi | 46'daki %5 ucuz tesis koşulu bozulur |
| Dükkân (yerine aşağı yuvarlama) | Gıda hesabı hata verir |
| Yeni işçi bölmesi (yerine eski `split`) | 45'teki sıra koşulu bozulur |
| Biten malda diğer tesise gitme | 46'daki 6 aylık durma koşulu bozulur |
| Fiyat hesabı | Hane parası hesabı hata verir |
| Yapımdaki tesisler ya da ortak ölçek | AI planının 4. sınırı bozulur |
| Müşteri tahmini (talebin hemen alındığını sanır) | Geri ödeme hataları artar; artmıyorsa tahmin basitleştirilir |
| Son tesis ya da çıkış kapasitesi koruması | 50 bozulur |
| Eşit teklifte bağımsız sahip | 51 bozulur |
| Karakter ayarları | AI planının 6. sınırı bozulur |

Beklenen test düşmezse önce testin zayıf olup olmadığına bakılır. İşe yaramayan
parça oyuna girmez; kaldırılır.

## Riskler ve açık noktalar

- **En büyük risk iş miktarıdır.** Tek şirketlik yapı maaşın, ham maddenin, ticaretin,
  hesap kontrollerinin ve raporun içinde. Bu yüzden C'de yeni yatırım kararı yoktur.
  Önce eski işçi bölmesiyle, **bölge başına tek tesisli** yeni yapı `90932f4`'ün
  sonuçlarını birebir vermelidir. Yeni işçi bölmesi sonra, ayrı adımda açılıp 44(a)
  ile ölçülür. İkisi geçmeden ikinci tesis açılmaz.
- **Küsurat kuralı:** gıda kâğıtta ve hesapla, **kodda değil** sınandı. İşçi kuralı
  yalnız yazıldı; hesapla da sınanmadı. Önce birim ve rastgele test gerekir.
- **Güneydoğu'nun nüfus kaybı:** rakipler ve çıkışlar bunu büyütebilir. 44 bunu C'de
  ölçer; D'de AI planının 3. sınırı geçerlidir. Asıl sorun hâlâ açıktır.
- **Küçük tesisler:** şimdiki "en az 1" işçi ve adım kuralları küçük tesislere büyük
  şirketten farklı davranabilir; 44 ve 46 bunu özellikle sınar.
- **Tam bilgi:** firmalar bütün yapımları görür. Gizlilik ve tahmin hatası yoktur;
  bu yüzden gerçek şirketlerden daha iyi uyum sağlayabilirler.
- **Yerel ham madde tekeli:** üretici fiyatı formülle belirler ama rakibi yoktur.
- **Fiyat:** markup bugün rakibe göre değişmez. İkinci şirketin fiyatı **kendiliğinden
  düşürmesi beklenmez**; rekabet önce müşteri payı, stok ve çıkışla işler. Rakibe
  göre fiyat ayrı bir deney olur. Yalnız kârı korumak için eklenmez.
- 2–3 firmanın etkisi perakende ve hizmet sektörlerinden gelir; oyun ölçüsü değildir.
- `aging`'in 200 yıllık sorunu bu adımda çözülmez.

## Sıra

1. **Ağır işlem izni gelince:** önce commit'teki küçük test değişikliği denenir.
2. C: tek tesisli yapıyla birebir aynı sonuç, sonra yeni işçi bölmesi ve 44(a),
   sonra iki tesis ve 44–48. Her parça önce kırmızı test ile yazılır.
3. 80 dünya dondurulur; A0 ve A1 kontrolleri, sonra D ve 49–53.
4. E ve 54. Sonunda rapora bölge payları, firmalar, yatırımlar ve nedenleri eklenir.
5. Oyuncunun şirketi ayrı onay ister.

Ağır işler bugünkü kuralla yürür: `nice -n 19`, en çok 6 iş parçacığı, aynı anda tek iş.
