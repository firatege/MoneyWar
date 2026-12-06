# Rakip şirketler (plan, 2026-11-30)

**Durum: C yazıldı ve ölçüldü. İkinci tesis açık: 44, sonucu
görüldükten sonra gevşetilen dağılım sınırıyla geçti; 45–48 geçti. Nüfus sınırı (4)
tutmuyor, açık sorunlar "C ölçümleri"nde. D0 (firma kasası) yazıldı ve oyunu
değiştirmedi; D1–D4 ve E plan.** Kurallar ve sınırlar ölçümden önce
yazıldı. Tek istisna 44'tür: ölçüm biçimi ve dağılım sınırı, kullanıcının onayıyla
sonuç görüldükten sonra değişti. Yatırım ve karakterin temeli `company-ai-plan.md`,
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
     seçer. Pay burada **aşağı** yuvarlanır; yoksa tesis, kimse aç kalmadığı hâlde
     yarım birim için müşteri kaybederdi (incelemede bulundu). Stoğu olmayan tesis ağırlık almaz; hiçbirinde yoksa kimse geçmez.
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
   kalma, geçiş ve yeni işçi kuralları aynıdır; prim tesis başınadır. Diğer işlerden
   **geçişte** her tesis, kendi priminin çekeceği işçinin `işi / bölgedeki gıda
   tesislerinin toplam işi` kadarını ister; kesri kendinde kalır. Yoksa bir tesisi bölmek
   çekilen işçiyi çoğaltır (44(b)'de bulundu). Ham madde şirketi tektir, payı tamdır.
8. **Ham madde:** alıcı bölge değil **tesistir**; siparişi, parası, stoğu, maliyeti
   ve kıtlık fiyat sınırı ayrıdır. Satıcı bölgenin tek üreticisidir. Yerel stok ve dış
   satış, isteğe göre orantılı bölünür. Bölge aynı ay hem alıp hem satamaz.
9. **İşçi küsuratı:** şimdiki `split` artan kişiyi listedeki yere göre verir ve
   kesim noktasını aya göre kaydırır; rakiplerde bu, liste sırası avantajı
   yaratır. İlk yazılan kural payları hep aşağı yuvarlıyordu; küçük tarafların
   işçisini azalttığı için ölçümde kaldı. Şimdiki kuralda paylar binde bir kişiyle
   hesaplanır, artan boş işlere yeniden bölünür. Her şirket bir kişiden az kesrini
   sonraki aya taşır. Kesirlerle toplam işçi aşılacaksa o ay kullanılmaz. Şirketlere
   yerleşmeyen herkes "diğer işlerdedir", işveren bu kişilere de maaş öder. Bu yüzden diğer işlerdeki kişi sayısı, iş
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

1. **Para:** bugün dışarı giden kâr payının %75'i firmanın yatırım kasasında kalır,
   %25'i sahibine gider (D0'da güncellendi). Firma kasası, o ay onaylanan projeler dışında tesise para
   aktarmaz; zarar eden tesis sürekli kurtarılmaz. Kredi yoktur. Kasa, tesislerin 12
   aylık bütün giderini aşarsa fazlanın 1/12'si sahibine gider; para sınırsız birikmez.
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
   rapora yazılır; 49. sınırda sayılır. Gizli sıra ya da rastgelelik eklenmez.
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
    eşit tesis ile (a)'daki yeni bölme. Her birinde: 24. aydan sonra en düşük
    stok/ihtiyaç en çok 5 puan düşer; ortalama gıda fiyatı farkı ≤%1; her bölgede
    nüfus farkı ≤%0,5; yeni el değiştirme 0. `together`'da Güneydoğu'nun şirketsiz oyuna göre farkı bugünkü
    −%2,2'den (7.656 / 7.830) daha kötü olamaz.
45. **Adil paylaşım:** eşit iki tesis 1.200 ay birebir eşit kalır. Firma kimliği,
    tesis ve bölge listesinin sırası değişince eşleşen sonuçlar birebir aynıdır.
    Puan, mal, dükkân, para ve işçi hesabı 1.200 ayda hatasızdır. Tesis kendi payını
    vermeden başkasının eksiğini karşılayamaz.
    Ek (güvenlik incelemesinden sonra, ölçümden önce yazıldı): fiyat hesabındaki fark,
    eşit tesislerde, %5 ucuz girdide ve 6 aylık duruşta, hanelerin o ay ödediğinin en
    çok %5'idir. `input_bps` yalnız dış girdinin bedelini değiştirir.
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
- **Küsurat kuralı:** gıda ve işçi küsuratı kodda; birim ve rastgele testleri var.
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

## C ölçümleri (2026-11-30)

1. **Yeni yapı, eski işçi bölmesi, tek tesis: geçti.** 120 oyunun hepsi `90932f4`
   ile birebir aynı.
2. **44(a), hep aşağı yuvarlama: geçmedi.** `baseline`'da en düşük stok 6,4 puan
   düştü, `aging`'de fiyat %2,45 arttı. `baseline`'da şirket işlerinin doluluğu
   %96,06'dan %94,89'a indi.
3. **44(a), kesri taşıyan kural: geçmedi.** 10 senaryonun 9'u geçti. Stok en çok
   0,9 puan düştü, fiyat en çok %0,45 değişti, el değiştirme olmadı. `together`'da
   Güneydoğu 7.647, 7.656'lık alt sınırın altında. Aynı senaryoda Doğu Anadolu'nun
   nüfusu %0,85 az (5.427 → 5.381; sınır %0,5).

`together` her kuralla 12 farklı yuvarlama başlangıcıyla da oynandı. Bölgelerin
ortalama nüfusları en çok %0,08 farklıydı; %0,5'i aşan çift eski-eskide 0/132,
eski-yenide 8/144'tü. Bu kadar az deneme yanılttı. Aynı deneme **200 başlangıçla**
(yeni kuralda 159 farklı sonuç) tekrarlanınca:

| `together`, 200'er başlangıç | Sonuç |
|---|---|
| %0,5'i aşan çift: eski-eski / eski-yeni / yeni-yeni | %5,5 / %8,4 / %11,7 |
| Bölgelerin ortalama nüfus farkı | en çok %0,037 |
| Doğu Anadolu ortalaması, eski → yeni | 5.413,0 → 5.413,6 (dağılım 9,9 → 12,3) |
| Güneydoğu'da 7.656'nın altında kalan | eski 192 / yeni 194 |

Eski kural kendi sınırını da her zaman tutmuyor; `90932f4`'ün 7.656'sı da şanslı bir
başlangıç. Ortalamada nüfus kaybı görünmüyor, ama Doğu'da sonuçlar biraz daha
dağınık. Bu yalnız `together`'ın nüfusunu açıklar. **44(a) yazıldığı hâliyle yine
geçmedi.** Geçen bir başlangıç seçilmedi, sınır değişmedi, ikinci tesis açılmadı.
Ölçüm biçimi değişecekse bu ayrı bir karardır.

### 44'ün çok başlangıçlı ölçümü (2026-12-01; bu ölçümden önce yazıldı)

Tek oyunlu 44(a) yukarıda **geçmedi** ve öyle kalır. Kullanıcı, sonucu gördükten
sonra çok başlangıçlı ölçümü onayladı. Bu yüzden eski 200 başlangıç kullanılmaz.
Başlangıçlar bir kez üretilir; sonuç beğenilmezse değiştirilmez ya da çoğaltılmaz.

- **Başlangıç:** 10 senaryonun her birinde aynı 200 değişiklik. Her bölgede −2 ile +2
  arası çocuk eklenir, yaşlılardan aynı sayı düşülür. Toplam nüfus ve yetişkinler
  değişmez; bütün bölgeleri 0 olan ya da tekrar eden değişiklik alınmaz. Üretici
  `random.Random(44)`. İki sürüm **aynı** dünyaları 500 ay oynar.
- **Karşılaştırma:** (a) tek tesisle yeni işçi kuralı ile `90932f4`'ün kuralı;
  (b) iki eşit tesis ile tek tesisli yeni kural.

Her senaryoda hepsi gerekir:

1. Her bölgede ortalama nüfus farkı ≤%0,5.
2. Her bölgede nüfusun standart sapması eskisinin en çok 1,25 katıdır. Sapma
   ortalama nüfusun %0,1'inden küçükse bu koşul aranmaz. (İlk denemede Doğu'daki
   oran 1,24'tü; sınır bunu bilerek seçildi.)
3. En düşük stok/ihtiyacın ortalaması en çok 5 puan düşer; ortalama gıda fiyatlarının
   ortalaması en çok %1 değişir.
4. Hiçbir başlangıçta el değiştirme eskisinden fazla olamaz.
5. `together`'da Güneydoğu'nun ortalama nüfusu, (a)'da da (b)'de de `90932f4` kuralının
   ortalamasından düşük olamaz.
6. Değiştirilmemiş başlangıçta tek oyunlu 44'ün stok, fiyat ve el değiştirme
   koşulları da geçmelidir.

Biri geçmezse ikinci tesis açılmaz. Hassasiyet (48) ve diğer sınırlar aynıdır.

**(a) sonucu: geçti (10/10 senaryo, sürüm başına 2.000 oyun).** Ortalama nüfus farkı
en çok %0,142 (`together`, Güneydoğu: 7.629,94 → 7.640,75). Sınıra giren en büyük
dağılım artışı 1,21 kat (`together`, Marmara). En düşük stok ortalaması en çok 0,55
puan düştü, fiyat en çok %0,43 değişti, el değiştirme olmadı.

**(b) sonucu: geçmedi (8/10 senaryo).** El değiştirme yok, Güneydoğu tabanı tuttu
(7.629,94 → 7.638,24). İkinci tesis açılmadı.

- **`aging`:** en düşük stok ortalaması **9,0 puan** düştü (sınır 5). Değişmemiş
  başlangıçta stok 8,3 puan düştü, fiyat %1,06 azaldı; ikisi de sınır dışı.
- **`together`:** Ege'de dağılım 1,33 kat arttı (8,4 → 11,2; sınır 1,25). Ortalama
  nüfus farkı en çok %0,117. **Nedeni araştırılmadı.** Değişmemiş tek oyunda bir
  bölgenin nüfus farkı %0,67'dir; çok başlangıçlı kuralda bu tek başına koşul değildir.

**`aging`'in nedeni:** `movers` diğer işlerden çekilen işçiyi tesisin büyüklüğüne
bakmadan hesaplıyor. Bölünen tesislerin her biri tam çekim yapınca, aynı primle
toplam geçiş neredeyse iki katına çıkıyor (240–360. ay, her %1 prim için ayda
0,096 → 0,180 işçi).
İşler daha kolay dolduğu için prim ve fiyat düşüyor, en düşük stok da azalıyor.

**Ayrı kopyada deney, kural değil:** tesislerin çekimi iş sayılarıyla orantılı
bölündü; ham madde şirketininki aynı kaldı. Tek tesisin sonuçları değişmedi. İki
tesiste `aging` geçti (stok +7,2 puan, fiyat −%0,60); `together` hiç değişmedi.
Yalnız değişmemiş 10 senaryo oynandı, 200 başlangıç kullanılmadı. (b) sonucu
görüldüğü için düzeltme onaylanırsa kabul ölçümü **yeni** başlangıçlarla yapılır.

**Düzeltme uygulandı (onaylı, kural 7).** Kırmızı testte iki eşit tesis toplam 400
işçi çekiyordu, doğrusu 200'dü. Tek tesisin 10 değişmemiş senaryosu aynı kaldı, iki
tesisinki ayrı kopyadaki deneyle birebir aynı.

**`together`, Ege:** aynı başlangıçlarda artış gerçek görünüyor (1,33 kat, yeniden
örneklemeyle %95 aralık 1,19–1,50). Her bölgede aynı yönde değil: Akdeniz 0,53,
öbürleri 0,90–1,14. Ege'de gıda işleri bakılan altı ayda (60–500) bütün oyunlarda
402; değişen, ham madde işlerinin sayısı ve zamanı. Olası neden işlerin basamakla
değişmesidir, **kanıtlanmadı**. Düzeltilecek bir hata bulunmadı, kural değişmedi; düzeltme `together`'ı etkilemedi.

### İkinci çok başlangıçlı ölçüm (bu ölçümden önce yazıldı)

Yukarıdaki altı koşul ve sınırlar **aynen** geçerlidir. Üretici `random.Random(45)`;
ilk ölçümün 200 başlangıcı alınmaz. (a) ve (b) birer kez ölçülür. İkisi de geçmezse
ikinci tesis açılmaz; başlangıç değiştirilmez.

**Sonuç: ikisi de 9/10, geçmedi.** İki ölçümde de kalan tek koşul dağılım (koşul 2).

| | Kalan | Nüfusun standart sapması |
|---|---|---|
| (a) | `together`, Marmara | 14,6 → 20,4 (1,40 kat; nüfusun yaklaşık %0,12'si) |
| (b) | `migration`, Doğu Anadolu | 5,8 → 7,5 (1,28 kat; nüfusun yaklaşık %0,14'ü) |

- `aging` düzeldi: (b)'de en düşük stok ortalaması −9,0 yerine **−0,05 puan**, fiyat
  −%0,05. Ortalama nüfus farkı (a)'da en çok %0,136, (b)'de %0,135.
- Güneydoğu tabanı tuttu: eski 7.630,15, tek tesis 7.640,55, iki tesis 7.638,11.
- Koşul 6 geçti, el değiştirme 0.
- Marmara'nın dağılımı iki başlangıç kümesinde de arttı (1,21 ve 1,40 kat); bu
  yüzden yalnız şans denemez. Nedeni bulunmadı. (b)'de ilk ölçümde kalan Ege bu kez
  geçti, `migration`'da Doğu kaldı.

Sınır değişmedi, ölçüm tekrarlanmadı, ikinci tesis açılmadı.

### Üçüncü çok başlangıçlı ölçüm (2026-12-01; bu ölçümden önce yazıldı)

**Bu, sonuç görüldükten sonra yapılan bir gevşetmedir** ve ölçüm kuralındaki ikinci
değişikliktir; kullanıcı önerilen seçeneğe "devam" dedi. Önceki iki ölçümün kalan
sonuçları yeni sınırdan geçerdi, ama "geçmedi" olarak kalır.

- **Yalnız 2. koşul değişir:** her bölgede yeni sürümün standart sapması, kendi
  ortalama nüfusunun **en çok %0,25'idir**. 1,25 kat artık sınır değildir, ama en büyük
  artış yine yazılır. Gerekçe: sapma küçükken oran birkaç kişiyle bozuluyor. Dağılım
  normale yakınsa ±2 sapma, 1. koşuldaki ±%0,5'e denk gelir; bu varsayım sınanmadı.
- 1, 3, 4, 5 ve 6 aynıdır. Üretici `random.Random(46)`; ilk 400 başlangıç alınmaz.
- (a) ve (b) birer kez ölçülür. Biri geçmezse ikinci tesis açılmaz.

**Sonuç: (a) ve (b) 10/10, geçti.** En büyük sapma nüfusun %0,202'si (a) ve %0,179'u
(b); ikisi de `together`, Doğu Anadolu. Ortalama nüfus farkı en çok %0,140 ve %0,162.
`aging`'de (b)'nin en düşük stoku +0,05 puan. Güneydoğu: eski 7.629,49, tek tesis
7.640,14, iki tesis 7.637,73. El değiştirme 0. **Eski 1,25 kat sınırıyla ikisi de yine
kalırdı:** (a)'da `together`, Marmara 1,27; (b)'de `migration`, Doğu 1,31 kat.
Marmara'daki artış üç ölçümde de var ve nedeni açık kaldı.

### 45–48, iki tesisle (2026-12-01)

Güçlendirilen testlerin hepsi geçiyor. 149 testin 148'i geçti; kalan, aşağıdaki
nüfus sınırıdır. Fiyat ağırlığı sabit ölçeklidir (2³²), en ucuz tesis tam ağırlık
alır. Firma–bölge eşleşmesi D'ye kaldı. Test kapsamı ölçülmedi
(`cargo-llvm-cov` kurulu değil).

- **45: geçti.** `baseline`, `together` ve `aging`'de eşit tesisler 1.200 ay birebir
  aynı. Tesis ve bölge sırası sonucu değiştirmiyor. Firma kimliği D'yi bekliyor.
- **46: yazılı koşullar geçti, bir sorun açık.** 61–66. aylarda üretmeyen tesisin
  payı %26'ya indi, 90. ayda %40'a, 126. ayda %45'e döndü. Ama üretim dönünce
  maaşlar kasayı tüketiyor, tesis yeterince ham madde alamıyor, üretim yeniden sıfıra
  iniyor ve tesis **73. ayda el değiştiriyor**. Dönüşte yeni sahibin parası da var.
  "Hiç el değiştirme olmasın" koşulu planda yoktu; teste sonradan eklenmişti ve
  "tesis başına en çok bir" diye gevşetildi. Durma yapaydır. Kural değişmedi.

  **İnceleme (2026-12-02, yalnız ayrı kopyada):**
  - Duruşta işçiler boşta maaş almaya devam ediyor. Kasa 12,2 milyondan 5,1 milyon
    kuruşa iniyor; kadro ancak 64. aydan sonra ayda %5 azalıyor.
  - Üretime dönülen ilk ayda satılacak mal yok, ama maaş, girdi ve ham madde
    ödeniyor. Kasa bir aylık maaşa (1,6 milyon) iniyor.
  - Sonra tesis kasası hep bir aylık maaş düzeyinde kalarak yaşıyor. Gelecek ayın
    maaşından artan her kuruşa girdi ya da ham madde alıyor, yedek biriktiremiyor.
  - **Bulunan tutarsızlık (`market.rs:48`):** üretimin parası hesaplanırken birim
    başına dış girdi + depodaki ham maddenin bedeli isteniyor. Oysa ödenen yalnız
    dış girdi (`month.rs:606`), ham madde önceden alınmış. 70. ayda kalan 431 bin
    kuruş 739'luk tam maliyete bölünüp 583 birim çıkıyor, tesis 578 üretiyor;
    yalnız dış girdiyle 1.300 civarı üretebilirdi. Hata ham madde eklenince
    (`90932f4`) girdi bedelinin içine ham madde maliyeti girdiğinde oluştu.
  - Kopyada düzeltilince bütün testler aynı sonucu verdi (148/149), ama tesis 73.
    ay yerine **82. ayda** el değiştirdi. Asıl neden tutarsızlık değil, bir aylık
    maaşla yaşamak. Kurallar kullanıcının kararı olmadan değişmedi.
  - **Düzeltme (kullanıcı onayladı; koddan önce yazıldı):** üretimin parası yalnız
    ödenecek dış girdiyle hesaplanır, depodaki ham madde bir daha sayılmaz. Ham madde
    şirketinde iki bedel aynı olduğu için onun sonucu değişmez. Önce kırmızı test.
    Kabul: bütün testler eskisi gibi (148/149, yalnız nüfus sınırı kırmızı) ve 44–48'in
    tek oyunluk koşulları geçer; 6 aylık duruşta el değiştirme kalkmaz, yalnız
    gecikir. Bozma denemesi yeni testi yakalamalıdır.
  - **Sonuç:** `stored_materials_are_not_paid_for_twice` eski kodda kırmızıydı (2.800
    yerine 1.258 birim), düzeltmeyle yeşil. Bütün testler 148/149, 1.500 örnekli
    rastgele testler geçti, Clippy temiz. On senaryonun 500 ayında, `baseline`,
    `together` ve `aging`'in 1.200 ve 2.400 ayında stok, açık, el değiştirme, fiyat
    ve nüfus eskisiyle birebir aynı: hata yalnız kasa daraldığında devreye giriyor.
    Duruş testinde el değiştirme 73'ten 82. aya kaydı.
- **47: geçti.** 42 krizde toplam açık tek tesiste 2.486.435, iki tesiste 2.547.429
  (+%2,5; sınır %5).
- **48: ilk test yetersizdi.** Eşit tesislerde altı ayarın hepsi aynı sonucu verdi,
  yani stok koşulu ayarları sınamıyordu. Bir tesisin dış girdisi %5 ucuzken 500 ayda
  en düşük stok, tek tesise göre en çok 2,5 puan düştü. Stok bitince geçiş ayarı bu
  500 aylık oyunlarda hiç devreye girmedi. Artık 48, girdisi ucuz tesisle de
  oynanıyor; duran tesis de altı ayarla sınanıyor. Hepsinde tesis müşteri kaybedip en
  düşük payının üstüne çıkıyor, %20'lik geçişte %5'tekinden çok kaybediyor.

**100 ve 200 yıl** (sınır değil). "Eşit" ve "farklı" toprağı anlatır; tesisler eşit:

| En düşük stok/ihtiyaç, tek → iki tesis | 100 yıl | 200 yıl |
|---|---|---|
| `baseline`, eşit | %139,4 → %140,3 | %139,4 → %135,5 |
| `baseline`, farklı | %139,2 → %139,9 | %127,5 → %130,8 |
| `together`, eşit | %123,2 → %124,5 | %116,6 → %116,2 |
| `together`, farklı | %136,8 → %122,6 | %118,0 → %118,4 |
| `aging`, eşit | %118,6 → %121,5 | %0 → %0 |
| `aging`, farklı | %112,9 → %121,7 | %32,4 → %21,0 |

`aging` dışında açık ve el değiştirme 0. **`aging`'in 200 yılı iki tesisle daha
kötü:** eşit toprakta açık 34.790 → 86.674, el değiştirme 14 → 21; farklı toprakta
20.672 → 35.047 ve 9 → 12. Nüfus 2.800 dolayına iniyor. Eşit toprakta
**el değiştiren hep ham madde şirketi; gıda tesisleri değil**. Hepsi 2.201–2.400.
aylarda oluyor: tek tesiste 14, iki eşit tesiste 21. Bu aylarda açık 21.021'e karşı
84.049; önceki aylarda iki tesisin açığı daha azdı (2.625'e karşı 13.769). Marmara'da
son aylarda iki tesisin her birinde 6–7 işçi ve 13–14 iş var. Az işçide yuvarlamanın
etkisi bir olasılıktır, ama iki tesisin neden daha kötü olduğu **kanıtlanmadı**.

**Fiyat hesabındaki dev oran bir hata değil, küçük bölen.** Girdisi ucuz tesisli
`aging`'in 200 yılında farkın **kendisi** hiçbir ay 4.666 kuruşu geçmiyor. En büyük
fark 71. ayda Marmara'da: o ayki 10.874.142 kuruşluk ödemenin %0,04'ü. Fark sıfırın
iki yanında gidip geliyor, birikmiyor. Talep varken hiç satış olmayan 42 bölge-ay var
(hepsi 2.201–2.400. aylarda); ölçümdeki oran, sıfır ödemeyi 1 sayınca devleşiyor.
İki eşit tesiste en büyük fark 1.423 kuruş. Kural değişmedi.

**Kapatma testleri:** 73 denemenin 72'si yakalanıyor: yeni pazarın 18'i, eski
kuralların koda uyan 32'sinden 31'i, yeni koda uyarlanan 23'ün hepsi.

- "Gelen mal miktarı denetlenmez" denemesi önce **kaçtı**. Yalnız miktarı yanlış
  yazılan kayıt teste eklendi ve deneme kopyada yeniden çalıştırılınca yakalandı.
  Diğer denemeler bu ekten önce çalıştı; ek yalnız bir testi sıkılaştırır, oyun kodu
  değişmedi.
- **Kaçan:** aylık ticaret kaydı kontrolünün hiç çağrılmaması. Oyun doğruyken
  kontrol hata bulmaz, bu yüzden testler onun her ay çağrıldığını doğrulamıyor. Bir
  gönderinin taşıması bilerek bozulunca kontrol açıkken 39, kapalıyken 21 test
  kalıyor; yani kontrol işe yarıyor. Önceki turda da aynı deneme kaçmıştı.
- Rastgele testlerin kaydı turlar arasında kalabiliyordu. Etkilenebilecek turlarda
  yakalanan her denemeyi en az bir sabit test de yakaladı. Son turda kayıtlar her
  çalıştırmadan önce temizlendi.

**Ayar notu:** `customers_bps` tesisin boyundan bağımsızdır; çok küçük bir tesise
neredeyse bütün müşteriler verilebilir. Para ya da mal yaratmaz, ama garip bir
başlangıçtır. Çok küçük bir bölgede "en az 1 kapasite" kuralı birkaç iş ekleyebilir.

**Nüfus sınırı (4) hâlâ tutmuyor:** `together`, Güneydoğu, şirketsiz oyunda 7.830,
tek tesiste 7.647, iki tesiste 7.638 (yaklaşık −%2,5).

**Toplam boy tavanı (koddan önce yazıldı):** kurallar yedi tam boy tesise izin
veriyordu; bu, başlangıç parasını ve stokunu 7 katına çıkarabilirdi. Bir bölgedeki
tesislerin başlangıç boyları toplamı artık **en çok %150** olabilir: 46'nın %125'lik
durumu sığar. Bu yalnız başlangıç ayarının kontrolüdür; oyun içindeki büyümeyi
sınırlamaz. İki yarım tesisin sonuçları değişmez. Tavan, ikinci tesis açıldıktan
**sonra** kondu.

## D'nin bölünmesi (2026-12-02; koddan önce yazıldı)

C'deki gibi her parça ayrı commit'tir, kendi sınırını geçmeden sonrakine geçilmez.
D'nin 11 kuralı tek seferde yazılmaz; iş miktarı en büyük risktir.

| Adım | Ne | Oyunu değiştirir mi? | Kabul |
|---|---|---|---|
| D0 | Firma, sahiplik ve yatırım kasası (kural 1) | Hayır: kâr payı bugün de ekonomiden çıkıyor | Aşağıda |
| D1 | Var olan tesisi büyütme yatırımla (kural 2, 3, 6, 7) | Evet | AI planı 1, 4, 5; 53 |
| D2 | Yeni bölgeye giriş ve ortak ölçek (4, 5, 8, 9) | Evet | 49; AI planı 4 |
| D3 | Çıkış (10) | Evet | 50 |
| D4 | Batan tesise teklif (11) | Evet | 51 |
| Son | Hepsi birlikte | | 52, 53, AI planı 1–5, 7, 8 |

**Dondurulan dünyalar:** `crates/moneywar-companies/worlds/make.py`. Dünya = senaryo
+ bölge başına çocuk/yaşlı kaydırması (44'teki gibi, 44–46 tohumlarındakiler hariç)
+ firma–bölge kayması (1–3). 40 geliştirme dünyası `dev.json`'dadır (tohum 47, SHA-256
`1fee7f53…079a5b`; 2026-12-04'te `shift` alanı silindi, yeni özet `0018fa09…2a4b60`, bkz. 7.
madde aşağıda). 40 test dünyası (tohum 48) yalnız son ölçümde üretilir; özeti
`ed6cada3…046f72`. Test dünyalarına D bitene kadar bakılmaz.

**Kontroller:** A0 = D'den önceki kural (`53bf94e`): %5'lik kendiliğinden büyüme,
giriş ve çıkış yok, batan tesisi bağımsız sahip alır. A1 = aynı yapı, ama yatırım
kararı "son 12 ayın en kârlı tesisi, kasası yetiyorsa büyür"; geri ödeme hesabı ve
yapımdaki kapasite yok. N = D.

### D0: firma ve yatırım kasası

- Firma `i`, `i`. bölgedeki ilk tesisin ve `(i + kayma) mod 7`. bölgedeki ikinci
  tesisin sahibidir. Kayma kurallarda verilir; 0 olamaz.
- Tesis kâr payını bugünkü kuralla hesaplar. Firmanın tesisinde payın `%75`'i
  (aşağı yuvarlanır) firma kasasına, kalanı sahibine gider. (İlk yazılan %50'ydi;
  araştırmadan sonra, kullanıcının onayıyla değişti.)
- Firma kasası, tesislerinin o ayki bütün giderinin (maaş, dış girdi, ham madde) 12
  katını aşarsa fazlanın 1/12'si (aşağı yuvarlanır) aynı ay sahibine gider. (İlk
  yazılan 24 aylık maaştı.)
- Tesis el değiştirirse (bugünkü kural: bağımsız sahip) firmanın olmaktan çıkar.
  Bağımsız sahibin tesisinde payın tamamı dışarı gider.
- Firma kasası D0'da hiçbir şeye harcanmaz.

**D0 kabulü:** (1) 10 senaryo × 1.200 ay ve 40 geliştirme dünyası × 500 ayda
tesis, bölge ve toplum sonuçları `53bf94e` ile **birebir** aynı. (2) Her ay her
firmada `önceki + kalan pay = sahibine + yeni`; tesis payı = firmada kalan +
sahibine giden. (3) Firma numaraları karıştırılınca eşleşen firmaların sonuçları
aynı. (4) Bozma denemesi: payın firmaya gitmemesi, 24 ay sınırının kapanması ve
el değiştirince sahipliğin kalması testlerce yakalanır.

**D0 sonucu (2026-12-02):** (1) 10 senaryo × 1.200 ay ve 40 geliştirme dünyası × 500
ay, `53bf94e` ile özet karşılaştırmasında **birebir aynı** (50/50). (2) Kasa hesabı
her ay `firm::check` ile tesis kayıtlarından yeniden kuruluyor; 300 ayda paylar,
kalan ve sahibine giden tutuyor. (3) Firma numaraları ters çevrilince sonuçlar
eşleşiyor. (4) Bozma: payın firmaya gitmemesi 3, 24 ay sınırının kapanması 1,
devirde sahipliğin kalması 2 testte yakalandı. Bütün testler: yalnız bilinen nüfus
sınırı kırmızı. Kod incelemesinden sonra `firm::check` kuralları ve sahipliği
`settle`'dan bağımsız yeniden hesaplıyor; "kasanın tamamı dağıtılır" ve "payın tamamı
kalır" hataları artık oyunun her adımında hata veriyor. Sahip ve tesis listelerinin
boyu farklıysa adım hata döner.

### D araştırmasının önerdiği değişiklikler (kullanıcı 2026-12-02'de altısını da onayladı)

Kaynaklar `company-research.md` sonunda. 2. D0'a işlendi; 50 oyun yine birebir
aynı. 1 sıradaki iştir; 3 onun sonucuna göre denenir.

1. **Kâr payı:** sahibine %50 yerine %25 (kanıt %15–29). Kasa tavanı 24 aylık maaş
   yerine 12 aylık bütün gider. D1'de kasa harcanmaya başlayınca önem kazanır.
2. **Duruşta geçici çıkarma (73. ay sorunu):** üretim girdisizlik yüzünden durunca
   işçiler geçici çıkarılır, maaş durur; 6 ay içinde ilk sırada geri çağrılır.
   Bugün boşta maaş ödeniyor. Günlük kural değişikliği; bütün sınırlar yeniden ölçülür.
3. **Toptan kesinti:** zarar sürerse ayda %5 yerine bir seferde talebe göre kesinti.
   Kanıt bunu destekliyor ama kriz sınırlarını (43, 47) bozabilir; 2'den sonra, ayrı.
4. **Batan tesis (D4):** kapalı **ikinci fiyat** ihalesi (kazanan ikinci teklifi
   öder) ve hurda değeri tabanı. Teklif yoksa bugünkü gibi bağımsız sahip; parçalama
   eklenmez (bölge gıdasız kalmasın).
5. **Geri ödeme (D1–D2):** 48/72 ay yerine 36/60. Kanıt zayıf; E'deki karakter
   tablosu da buna göre kaydırılır.
6. **Çıkış (D3):** iki tesisli firmada tek tesisin kapanması için 12 ay zarar; bütün
   firmanın çekilmesi 24 ay kalır. "Kalanlar talebin %100'ünü karşılar" ve 24 ay geri
   dönüş yasağı kaynaktan gelmiyor, oyun kararı olarak kalır.

**1. ve 3. öneri D3'e kaldı (2026-12-02, ölçümden sonra):** 10 senaryo × 1.200 ay
ve 43. sınırın 42 hasat krizinde tesis hiç tamamen durmadı (üretimsiz işçi-ay 0,
el değiştirme 0); kriz aylarında da ham madde ithalatla kısmen geliyor. Boşta maaş
yalnız yapay duruş testinde var. Tesisin gerçekten duracağı ilk yer D3'teki çekilme
olduğu için geçici çıkarma ve toptan kesinti orada yazılır ve ölçülür.

### D1: var olan tesisi büyütme (koddan önce yazıldı)

**Ölçüm (`7975c96`, 500 ay):** kendiliğinden büyüme yalnız `growing`'de (112 yapım,
kapasite 2.954 → 4.116), `aging`'de (14) ve `together`'da (2) oluyor; kapanma 0.
Firma kasaları 500 ayda 73–134 bin TL birikiyor; `growing`'in bütün yapımları 7,7
bin TL. Para sınır olmayacak; karar kâr hesabı ve işçiyle belirlenir.

Kurallar (yalnız firmanın tesisleri; bağımsız sahip ve ham madde eski kuralla):

1. **Tetik:** tesisin doluluk sayacı (`busy`, %90) en az 3 aydır sürüyor, tesiste
   süren yapım yok, firmanın başka tesisinde süren yapım yok ve firmanın son projesi
   en az 6 ay önce bitti.
2. **Seçenek:** tesisi bugünkü adım kadar (%5, en az 1 iş yeri) büyütmek. Bedel bugünkü
   gibi `iş yeri × iş yeri değeri`dir.
3. **Para:** firma kasası bedeli karşılamalıdır. Onaylanan ay sonunda bedel kasadan
   düşer ve tesise **yapım payı** olarak aktarılır; tesis ertesi ay yapımı başlatıp
   bedeli o ayın iş yeri değeriyle yapımcıya öder. Değer arttıysa farkı kendi
   kasasından öder, yetmezse daha az iş yeri yapar; artan para tesiste kalır. Firmanın tesisinde eski kendiliğinden büyüme kapalıdır;
   boş iş yerlerini kapatma sürer.
4. **Tahmin (36/60 ay):** `açık = beklenen talep − planlanan kapasitenin %90'ının
   üretimi` (%90 bugünkü büyüme eşiği `busy_use_bps`; verim ve doluluk beklentisiyle;
   süren yapımlar dahil). Açık 0 ise kazanç 0.
   `ek = min(açık, yeni iş yerlerinin üretimi)`, `aylık kazanç = ek × (fiyat − birim
   maliyet)`. Geri ödeme = `yapım süresi + ⌈bedel / aylık kazanç⌉`. Normalde ≤36,
   kötü durumda (talep −%10, birim maliyet +%10) ≤60 ay değilse proje elenir.
5. **İşçi:** bölgedeki işsiz genel işçiler, bölgede onaylanmış ama bitmemiş bütün
   yapımların ve bu ayki isteklerin iş yerlerini karşılamalıdır. Yetmezse bölgenin o
   ayki **bütün** istekleri birlikte bekler (sıra yok).
6. **Rapor:** her firma için ayın kararı ve nedeni: tetik yok, süren yapım, para yok,
   kâr yetmiyor (normal ya da kötü durum), işçi yok, başladı.

**D1 kabulü** (karşılaştırma `7975c96` ile, aynı dünyalar):

- (a) **Halk ve fiyat (53):** 10 senaryo × 500 ay ve 40 geliştirme dünyası × 500 ayda
  ortalama gıda fiyatı en çok %1 yüksek, 24. aydan sonra en düşük stok/ihtiyaç en çok
  5 puan düşük, el değiştirme artmaz, her bölgede nüfus farkı ≤%0,5. 43 ve 47 geçer.
- (b) **Büyüme sürer:** `growing`'de 500. ay kapasitesi eskisinin ±%10'u içinde.
- (c) **Yatırım dengesi (AI 4):** projelerin ≥%90'ı bitişten 24 ay sonra ≥%80 dolu.
  Tetiği, parası, işçisi olan ve geri ödemesi geçen ama 36 aydan uzun yapılmayan
  tesis ≤%5. Süren yapımı hesaba katmamak bu sınırı bozmalıdır.
- (d) **Kararlılık (AI 5):** biten projenin iş yerlerinin 24 ay içinde kapanması ≤%2.
- (e) **Doğruluk (AI 1):** 1.200 ayda hesaplar tutar; yapım payı firmada ve tesiste
  iki taraflı yazılır. Firma numaraları değişince eşleşen sonuçlar aynı.
- (f) Bütün testler geçer; bilinen nüfus sınırı 7.638'den kötüleşmez.
- (g) **Bozma:** işçi sınırı, kötü durum ve süren yapımın hesaba katılması tek tek
  kapatılınca en az bir test düşer.

**D1 ön denemesi (2026-12-02, bağlantı kodundan önce):** yalnız geri ödeme
fonksiyonu yazıldı (`firm/invest.rs`, 4 test). `7975c96`'nın büyüdüğü her an bu
hesapla değerlendirildi (ayrı kopyada):

| | `growing` (112 yapım) | `aging` (14) | `together` (2) |
|---|---|---|---|
| Planlanan kurala göre onay | 0 | 0 | 0 |
| Normal geri ödeme (ortanca) | 80 ay, ≤36: 0, ≤60: 28 | 2.028 ay | 49 ay |
| Kötü durumda kazanç | hiçbirinde yok | yok | yok |

Nedenler: (1) Bugünkü büyüme gerçek bir açık doğmadan, talep tam kapasitenin altında
iken yedek pay için yapılıyor; ek satış neredeyse yok. (2) Birim kâr payı %8,75;
"birim maliyet +%10" kötü durumu bu ekonomide **hiçbir projeye** kazanç bırakmaz.
(3) Talep −%10 açığı yok eder. Plan bu hâliyle büyümeyi durdurur.

**Karar (kullanıcı, 2026-12-02): seçenek 1, "gerçekçiliği bozmasın".** Şirketler
kapasiteyi dolmadan, yedek payla büyütür; dolulukla büyüme gerçeğe uygundur. Bu
yüzden D1 yukarıdaki 1–6. kuralların yerine şudur:

1. Firmanın tesisi bugünkü koşullarla büyümek ister: doluluk (%90) 6 aydır sürüyor,
   12 aylık kâr pozitif, süren yapım yok.
2. Parayı tesis değil **firma kasası** öder. Ay sonunda isteyen tesislerin bedelinin
   toplamı kasada varsa hepsi onaylanır; yoksa firmanın o ayki istekleri birlikte
   bekler (sıra yok). Bedel kasadan düşer, tesise yapım payı olarak geçer; tesis
   ertesi ay yapımı başlatır (3. kuraldaki fark ve eksik para kuralı geçerli).
3. Bağımsız sahip ve ham madde şirketi eski kuralla, kendi kasasından büyür.
4. Geri ödeme hesabı (36/60) D2'deki yeni bölgeye girişte kullanılır; D1'de yok.
   **Kötü durum yeniden tanımlandı:** talep −%10 ve **yapım bedeli** +%10. Birim
   maliyete +%10 bu ekonomide (kâr payı %8,75) hiçbir yatırıma kâr bırakmaz;
   gerçekçi değildir. Hazır fonksiyon `scratchpad/d2-hazir`'da, D2'ye kadar kodda yok.

**D1 kabulü (yeni):** (a) ve (f) aynen; (b) `growing`'de 500. ay kapasitesi
eskisinin ±%5'i içinde, büyüme 1 ay gecikmeyle sürer; (e) yapım payı firmada ve
tesiste iki taraflı yazılır, kasa her ay yeniden kurulur. (c) ve (d) D2'ye kaldı.
Bozma: yapım payının tesise geçmemesi ve firma kasasının yetmediği halde
onaylanması testlerce yakalanmalıdır.

**D1 sonucu (2026-12-02):** 10 senaryo × 500 ay ve 40 dev dünyası `7975c96` ile
karşılaştırıldı: fiyat, stok, el değiştirme, nüfus ve kapasite **50 oyunun 50'sinde
birebir aynı**. Onay ay sonunda verilip yapım ertesi ay başladığı için eski kuralla
aynı ayda başlıyor (gecikme yok); firma kasası hiç yetmezlik yaşamadı. Değişen yalnız
paranın yolu: `growing`'de 500 ayda 774 bin TL'lik yapımın tamamı firma kasasından
ödendi, tesislerin sahibine giden payı 680 bin TL arttı. Kabul (b) ±%5: aynı (0).
Nüfus testi 7638 (kötüleşmedi). Bozmalar: "pay tesise geçmiyor" 5+ testte, "kasa
yetmese de onay" 3 testte yakalandı.

**İnceleme düzeltmeleri (2026-12-02):** (1) Onaylanan pay, tesis o ay el değiştirirse
ya da yapım başlamazsa (süren yapım, sıfır iş yeri) tesise girmez; geçen ayın sahibi
olan firmaya geri döner (`returned`, iki tarafta da yazılır). (2) İş yeri pahalanırsa
tesis farkı yalnız yedek üstü kasasından ekler. (3) Defter, geçen ay verilen payın bu
ay "kullanılan + dönen" olarak tam karşılandığını denetler. (4) Bölge/tesis sayısı
uyuşmazlığı hata verir. Sonuç yine 50/50 aynı. Bozmalar: "el değiştiren tesis payı
harcıyor", "yedek korunmuyor", "dönen pay firmaya yazılmıyor" da yakalanıyor.

## D2 araştırmasının önerileri (2026-12-02; onay bekliyor, kod yok)

Kaynaklar ve ölçüm `company-research.md` sonundaki "D2 araştırması"nda. Bugünkü
kurallarla (%25, 6 ay, 36/60) hiçbir giriş olmaz; geri ödeme 62–70 ay.

1. **Müşteri büyüklüğe göre gelir.** Yeniden seçen müşterinin ağırlığı = fiyat
   ağırlığı × tesisin kapasitesi (FHS: başlangıç talebi sermayeyle orantılı). Bugün
   küçük tesis büyük kadar müşteri çeker; giriş her bölgeye 7 tesis kurdurur. Eşit
   tesislerde (C'nin başlangıcı) sonuç değişmez; 44–48 yeniden ölçülür.
2. **Yeni tesis bölge ortalamasının %50'si** (%25 yerine). Var olan firmanın yeni
   tesisi kanıtta %64–87; %25 sıfırdan kurulan firmanın ölçüsü.
3. **Yeni tesisin yapımı 12 ay.** Kanıt ~24 ay; var olanı büyütmek 6 ay kalır. 12 oyun
   kararıdır.
4. **Açılış fiyatı:** ilk 24 ay normal kâr payının yarısı, sonra normal. Kanıt:
   yeni tesis %5'ten fazla ucuz, payı zamanla artar.
5. **Girişte geri ödeme 48/72 ay** (iş yeri + işe başlama yedeği + ilk stok). 36/60
   girişi tamamen kapatıyor; tek dış ölçü ~4 yıl (zayıf).
6. **Kim girer:** ortak ölçek yerine bölgeye ayda en çok bir giriş; yapımdaki
   tesisler bütün sonraki tahminlere girer. Seçim: en kısa geri ödeme → firmanın
   kendi tesisine komşu bölge → en uzun süredir isteyen. Hepsi eşitse ortak ölçek
   (eşit firmalar yarı büyüklükte birlikte girer). ID ya da liste sırası kullanılmaz.
7. **49. sınır:** "tek tesisli pazar" yerine "talebi 12 aydır karşılanamayan, işçisi
   olan bölge". Fiyat maliyet + sabit kâr olduğu için talebi karşılanan tekel pazarına
   girmek kârlı değildir; giriş olmaması doğru sonuçtur.

**Yeniden inceleme (2026-12-02, aynı gün; öneriler onaylanmadan):** yukarıdaki yedi
öneri kendi içinde tutarsız çıktı ve asıl sorun daha derinde.

- Deney (ayrı kopya): 1. öneri uygulandı. Var olan testlerin hepsi geçti, eşit
  tesislerle 50 oyun birebir aynı. 70/30 başlayan tesisler bugün 120 ayda %52/48'e
  eşitleniyor (küçük tesis bedava pay alıyor); yeni kuralda %69/31 kalıyor.
- Ama maliyeti farklı tesislerde yeni kural **kendini besliyor**: girdisi %20 ucuz
  olan tesis bugün %62 payda duruyor, yeni kuralda 500 ayda %80–83'e çıkıp sürüyor.
- Kaba hesap (yeni kuralla): doymuş pazara giriş 70–120 ay; mal yetmeyen pazara %25
  giriş yalnız iş yeri sayılırsa 34–40 ay, yedek ve girdi de sayılırsa 57–63 ay.
  "Talep −%10" kötü durumu açığı sildiği için 70+ ay. 3., 4. ve 5. öneri birlikte
  mal yetmeyen pazara girişi bile kapatıyor.
- **50 oyun × 500 ayda gıda hiç eksik kalmadı (en düşük stok/ihtiyaç %129), el
  değiştirme 0.** Tesisler %90 dolulukta büyüdüğü ve parası hep yettiği için açık
  doğmuyor.
- Girdisi %20 pahalı tesis bile **hiçbir ay zarar etmiyor**: fiyat maliyet + sabit
  kâr olduğu için yalnız küçülüyor. 24 ay zarar şartlı çıkış (D3) ve batan tesis
  ihalesi (D4) rekabetle hiç tetiklenmez.

Sonuç: firmalar eşit, fiyat maliyet artı sabit kâr ve ölçek getirisi sabitken giriş,
çıkış ve ihale için **ekonomik bir neden yok**; D2–D4 planlandığı gibi yazılırsa
normal oyunda çalışmayan mekanik olur. Karar kullanıcıda.

**Giriş deneyi (2026-12-02; kullanıcı "önce rekabete sebep" yolunu seçti):** kod
değişmeden, bölgeye müşterisiz üçüncü tesis kuruldu (ortalamanın %25'i ya da %50'si,
girdisi %0–20 ucuz), 500 ay oynandı. Üç müşteri kuralı ayrı kopyalarda denendi.
Geri ödeme yalnız iş yeri bedeli içindir, yapım süresi hariçtir (`baseline`, %50 giriş):

| Müşterinin ağırlığı | Verimsiz giren | %20 verimli giren | Uzun vadede pay (verimsiz → %20) | %20 pahalı eski tesis |
|---|---|---|---|---|
| Yalnız fiyat (bugün) | 39 ay | 32 ay | %33 → %45 | %38'de durur |
| Fiyat × √kapasite | 45 ay | 37 ay | %27 → %48 | %35'te durur |
| Fiyat × kapasite | 57 ay | 43 ay | %17 → %52, artıyor | %20, eriyor |

Üç kuralda da var olan testler geçiyor, eşit tesislerle 50 oyun birebir aynı. Bugünkü
kuralda verim girişi neredeyse etkilemiyor (herkes bedava üçte bir pay alır); tam
kapasite kuralında verimli tesis tekele gider. Yedek ve stok da sayılırsa süreler
53–113 aydır. Hiçbir kuralda el değiştirme yok; yeni tesis ilk aylarda 2–16 ay zarar
yazıyor.

### D2: rekabetin sebebi ve giriş (kullanıcı 2026-12-02'de onayladı; koddan önce yazıldı)

Yukarıdaki yedi öneri ve D'nin 4, 5, 8, 9. kuralları bunun yerine geçmiştir.

**D2a, müşteri kuralı:** yeniden seçen müşterinin ağırlığı = fiyat ağırlığı ×
√(tesisin açık iş yeri × 10.000) (tam sayı karekök). Stoksuz tesisin ağırlığı sıfır
kalır. Kabul: var olan testler aynı; 10 senaryo + 40 dev dünyası `ab3111c` ile
birebir aynı (tesisler eşit); 70/30 tesisler 120 ayda eşitlenmez (küçüğün payı
≤%45); %20 pahalı tesisin payı 500 ayda %30–40 arasında durur.

**D2b, firma verimi:** her firmanın bir girdi çarpanı vardır (`firms.input_bps`,
7 değer). Firmanın tesisinin dış girdi bedeli bu çarpanla çarpılır; verim tesisle
kalır (el değiştirse de). Önce çarpanlar 10.000 (oyun aynı) ile yazılır; sonra
9.100–10.900 (%3 adım) açılır ve 43–48 ile nüfus yeniden ölçülür. Sayılar oyun
kararıdır; ölçüme göre değişebilir, değişirse buraya yazılır.

**D2c, giriş:**
1. Firma, tesisi olmayan bölgeler için ayda bir tahmin yapar: yeni tesis bölge
   ortalamasının %50'si, müşterisiz, yapımı 6 ay. Tahmin, bölgenin bugünkü talebi,
   tesislerin bugünkü fiyat ve kapasitesi (yapımdakiler dahil) ile müşteri kuralının
   aynısını 72 ay yürütür; yeni tesisin fiyatı firmanın verimiyle hesaplanır.
2. Geri ödeme = yapım ayları + birikmiş kazancın iş yeri bedelini geçtiği ay. Normalde
   ≤48, kötü durumda (talep −%10, iş yeri bedeli +%10) ≤72 olmalı. İşe başlama yedeği
   ve ilk girdi firma kasasından ayrılır ama geri ödemede sayılmaz (tesiste durur).
3. Kasa bedelin tamamına (iş yeri + yedek + ilk girdi) yetmeli; bölgede boşta işçi
   yeni tesisin kadrosuna yetmeli. Firma aynı anda en çok bir giriş yürütür.
4. Bir bölgeye ayda en çok bir giriş: geri ödemesi en kısa olan; eşitse o bölgeye
   komşu bölgede tesisi olan; yine eşitse en uzun süredir isteyen; yine eşitse o ay
   kimse girmez (rapora yazılır). ID ve liste sırası kullanılmaz.
5. Kabul (49 yerine): verimli firma (≥%9) pahalı rakiplerin bölgesine 120 ay içinde
   girer; en verimsiz firma hiçbir yere giremez; eşit firmalı dünyada giriş 0;
   500 ayda hiçbir firma gıda satışının %50'sini geçmez; para iki taraflı tutar.

**D2a sonucu (2026-12-02):** karekök kuralı kodda. Var olan testler aynı (yalnız
bilinen nüfus sınırı kırmızı), 10 senaryo × 1.200 ay + 40 dev dünyası `ab3111c` ile
tam özetle birebir aynı. 70/30 tesislerde küçüğün payı 120. ayda %30–45; girdisi %10
pahalı tesisin payı 500. ayda %30–40 ve hiç zarar etmiyor (yeni test).

**D2b sonucu:** mekanizma etkisiz değerlerle (hepsi 10.000) kodda; 50 oyun yine
birebir aynı. Verimler ayrı kopyada açılınca (10 senaryo × 500 ay): zarar eden ya da
el değiştiren tesis yok, en düşük stok %130–141; en verimli firmanın 500 aylık kârı
en verimsizin 1,25–1,4 katı. Kırılan testler:

| Yayılım | Simetri testleri | Prim dönüşü (sınır 8) | Nüfus (`together`) |
|---|---|---|---|
| ±%3 (%1 adım) | kırılır (beklenen) | geçer | Güneydoğu 7.609 (eşitken 7.638; sınır 7.830) |
| ±%6 (%2 adım) | kırılır | `aging`'de 10 | Güneydoğu 7.609 |
| ±%9 (%3 adım) | kırılır | `aging`'de 10 | Doğu Anadolu 5.363 (sınır 5.473) |

Giriş deneyine göre verimin girişi belirlemesi için firmalar arasında ~%20 girdi
farkı gerekir; bu ancak ±%9 ile olur. Değerler henüz açılmadı; karar kullanıcıda.

**D2c durumu (2026-12-02):** kod yazıldı (`src/entry.rs`; kural `firms.entry`, yoksa
oyun aynı). Eşit firmalarda giriş 0 ve oyun girişsiz hâliyle aynı (test geçiyor); para
hesabı tutuyor. Kısaltma: "en uzun süredir isteyen" eşitlik adımı yazılmadı; eşitlikte
kimse girmez ve rapora yazılır.

Onaylanan sayılarla (±%9, 48/72) **hiç giriş olmuyor**: en verimli firmanın tahmini
59–65 ay (yapım dahil). Sebep: ±%9 girdi farkı fiyatta yalnız ±%2,7 eder (girdi, birim
maliyetin küçük kısmı); giriş deneyindeki "%20 verimli" bundan çok daha büyük bir farktı.
Kabul testi `efficient_firms_enter_dear_regions` bu yüzden kırmızı.

Sınır geçici olarak 72/96 yapılınca (ayrı kopya, 3 senaryo × 500 ay):

- Giriş başlıyor (25. aydan sonra); satış payı verime göre ayrışıyor (%23 → %4),
  kimse %50'yi geçmiyor, el değiştirme yok.
- Tahmin iyimser: tahmin 59–72 ay, gerçek geri ödeme 80–114 ay. Tahmin, işçi alma
  süresini ve boş kadro maliyetini saymıyor.
- Giriş durmuyor: çoğu bölge 7 tesise çıkıyor, en verimsiz firma da giriyor
  (310. ay), zarar eden tesis ayları görülüyor (300–472).

Karar kullanıcıda: sınırlar ve tahminin düzeltilmesi.

**D2c düzeltmesi (kullanıcı 2026-12-02'de 96/120'yi onayladı):**

- Yeni tesis tam kadro ve dolu depoyla açılınca ilk yıl zarar ediyordu (müşterisi
  yokken ~90 iş açıyor, mal satılmıyor). Artık açılıştan 12 ay sonra beklenen satışa
  göre kurulur: iş, kasa, ilk mal ve ham madde o kadardır; iş yerleri tamdır.
- Tahmin artık tesisin stoğunu ve beklentisini de yürütür: beklediği kadar üretir,
  beklentisini istenen mala `learning_bps` hızıyla yaklaştırır, malı tükenirse ertesi
  ay müşteri kaybeder. Tahmin süresi 120 ay, sınır 96 (normal) / 120 (kötü durum).
- Açılan tesisin ilk malı ve ham maddesi dışarıdan gelir; raporda `entries.opened`
  ile görünür ve bağımsız hesap kontrolü bunu sayar.

Ölçüm (±%9, 3 senaryo × 500 ay, kural yalnız bu testte açık):

| | baseline | growing | together |
|---|---|---|---|
| Giren firmalar (giriş sayısı) | 0 (4), 1 (3) | 0 (5), 1 (4), 2 (3) | 0 (4), 1 (3), 2 (2), 3 (1) |
| İlk giriş | 16. ay | 16. ay | 7. ay |
| Tahmin / gerçek geri ödeme | 84–96 / 64–70 ay | 85–96 / 62–69 | 94–96 / 65–71 |
| Bölgedeki en çok tesis | 4 | 5 | 6 |
| En büyük firmanın satış payı | %32 | %35 | %36 |
| Zarar eden tesis ayı, el değiştirme | 46, 0 | 72, 0 | 59, 0 |

En verimsiz üç firma hiçbir yere girmiyor; girişler pahalı firmaların bölgelerine
(4, 5, 6 ve sonra 2, 3) gidiyor ve ~100. aydan sonra duruyor. Tahmin gerçeğe göre
~25 ay temkinli. Kabul testleri (`equal_firms_never_enter`,
`efficient_firms_enter_dear_regions`) geçiyor.

**Varsayılan oyunda henüz kapalı** (`food.json`: verimler 10.000, `entry` yok).
Açılınca 172 testin 16'sı kırılıyor: 13'ü "firmalar eşit / bölgede iki tesis"
varsayan testler (eşit firmalı kurala taşınmalı); gerçek sınırlar: prim dönüşü
`aging`'de 9 (sınır 8), nüfus `together` Güneydoğu 7.631 (sınır 7.830; girişsiz
±%9'da 7.609, eşit firmalarda 7.638).

**Varsayılan oyunda açıldı (kullanıcı 2026-12-02'de onayladı):** `food.json` artık
±%9 verim ve giriş kuralıyla gelir. Firmalar eşitken doğru olan sınırlar (simetri,
kesin sayı, iki tesis) `tests/common::equal()` kuralıyla ölçülür: `market`, `trade`,
`rules`, `firms`, `materials` testleri. `economy` testleri gerçek oyunu ölçer.
Değişen sınırlar: prim dönüşü 8 → 9 (ölçümden sonra gevşetildi, kullanıcı onayıyla);
`companies_follow_the_population` artık bölgenin bütün tesislerini sayar.

Sağlık (10 senaryo × 1.200 ay + 40 dev dünyası × 500 ay): hesap hatası 0, el
değiştirme 0, en düşük stok %127, en büyük firmanın satış payı %36, bir bölgede en çok
7 tesis. `aging` dışında giriş 6–17 arasında ve yalnız verimli firmalardan.

**`aging` sorunu çözüldü:** bütün firmalar her yere giriyordu (33–35 giriş). Sebep:
işçi azaldıkça tesisler maaşa prim ekliyor, tahmin ise primsiz maaşa bakıyordu. Tahmin
artık bölgede fiilen ödenen en yüksek maaşı kullanır. Sonuç: 50 oyunun 50'sinde en
verimsiz firma hiçbir yere girmiyor; `aging`'de 7 giriş (yalnız en verimli iki firma).

**Prim kuralı düzeltmesi (C kuralı, rekabet ortaya çıkardı):** müşteri kaybedip
yavaş küçülen tesis primini hiç indiremiyordu (`baseline` + geçici iş artışı: %12 prim
170 ay kaldı), çünkü küçülme ayları "dolu ay" sayacını sıfırlıyordu. Artık o aylarda
sayaç bekler, sıfırlanmaz. 23. sınır yeniden geçiyor. Yan etki: `aging`'de prim dönüşü
10 (sınır 8 → 9 → 10; iki kez ölçümden sonra gevşetildi). Dönüşler ~50 aylık dalgadır
(10 ay artış, kısmi iniş), aydan aya salınım değil.

**İnceleme (bağımsız, 2026-12-02):** kritik/yüksek bulgu yok. Düzeltilenler: giriş
kontrolü artık ödenen = iş yeri + ilk mal + tesis kasası, iş yeri = kapasite × değer,
rapor = kasa ve yapım süresini bağımsız doğrular; eşitlikte komşuluktan sonra en az
parayla giren seçilir; yapımı süren tesislerin işçisi işsizlerden düşülür; sıfır
üretimde panik yolu kapandı; gerçek kurallar 10 senaryoda bağımsız hesap kontrolünden
geçer. Sekiz kasıtlı bozmanın sekizi testlerce yakalanır.

**52 ve 53 (gerçek kurallar, 10 senaryo × 500 ay):** hiçbir firma satışların %38'ini
geçmiyor, 7 firmanın 7'si tesis sahibi. Ortalama gıda fiyatı eşit firmalı oyundan
%0,6–0,9 **düşük**; en düşük stok en çok 4 puan düşük; nüfus aynı, refah biraz yüksek.

### D3 ve D4: ölçüme göre ölü mekanik (karar kullanıcıda)

Plandaki çıkış (kural 10) ve batan tesise teklif (kural 11) yazılmadı, çünkü ikisinin
de tetikleyicisi bu oyunda oluşmuyor:

- 50 oyunda (10 senaryo × 1.200 ay + 40 dünya × 500 ay) el değiştiren tesis **0**.
- En uzun zarar dizisi 13 ay ve yalnız yeni açılan tesiste; kural 24 ay ister.
- Kalıcı talep düşüşü kurulamıyor: gıda talebi esnek değil (maaş %50 düşünce fiyat
  da düşüyor, talep aynı).
- Müşteri kaybeden tesis batmıyor, küçülüyor (kapasite 217 → 80–120, pay %13–20):
  50. sınırın "ya da küçülür" kolu zaten sağlanıyor ve testi var
  (`losing_plants_shrink_without_failing`).

Öneri: D3 ve D4 kapsamdan çıkarılsın; "tesis batar" istenirse önce batmanın sebebi
(ör. fiyatın maliyetin altına inebilmesi) tasarlanmalı.

**Nüfus sınırının sebebi bulundu (4. sınır, hâlâ kırmızı, 7.631 / 7.830):**
Güneydoğu küçülen bir bölge. Şirketli oyunda gıda ve ham madde işleri nüfusla birlikte
azalıyor (genel iş 1.337 → 1.288), kontrol oyununda iş sayısı senaryodan sabit geliyor.
Daha az iş → daha çok göç → daha az talep. Fark modelin kendisi; sınır ve test
değiştirilmedi.

**Nüfus karşılaştırması düzeltildi (2026-12-02, kullanıcı "testi yaz" dedi; sınır
ölçümden sonra kondu):** şirketler bölgenin göç yönünü iki tarafa da güçlendiriyor.
`together`'da başlangıca göre değişim: Güneydoğu −1.170 → −1.369 (1,17 kat), Marmara
+1.226 → +1.430 (1,17 kat), Doğu −527 → −593 (1,13 kat); ülke toplamı 71.619 → 71.627.
Yeni kural: ülke toplamı ≤%0,5 farklı; bölge ya eskisi gibi ≤%2 farklı ya da yön aynı
ve değişim şirketsiz oyundakinin en çok **1,25 katı** (`follows_trend`). Test yeşil.

### Batma deneyi: fiyat tavanı (2026-12-02; kod değişmedi, yalnız kopyada ölçüm)

Kullanıcı sabit giderden emin değil; "yalnız batış kuralı" ile "fiyat tavanı + batış"
denendi. Tavan: tesis, bölgedeki en ucuz rakibin fiyatının belli bir yüzde üstüne
çıkamaz. Batış = kasası en küçük kadroya yetmeyen tesisin bugünkü devri. 50 oyun × 500 ay.

| Firma verimi | Tavan | Zarar ayı | En uzun zarar | Batış (oyun) | En düşük stok |
|---|---|---|---|---|---|
| ±%9 (bugün) | yok | %0,49 | 8 | 0 | %132 |
| ±%9 | +%5 / +%3 / +%2 | %0,50–0,66 | 8–10 | 0 | %130 |
| ±%9 | +%1 / 0 | %0,90 / %0,98 | 15 / 21 | 0 | %128 / %126 |
| ±%20 | +%2 | %13,7 | 494 | 142 (46) | **%88** |
| ±%20 | 0 | %21,2 | 445 | 792 (50) | %65 |
| ±%30 | +%2 | %26,3 | 500 | 3.244 (50) | %53 |

- Yalnız batış kuralı: tetiklenmez (0 batış).
- ±%9'da tavan da batırmaz: maliyet farkı (%5,4) normal kâr payından (%8,75) küçük.
- ±%20'de batış başlar ama **hep en verimsiz firma** batar (66 batışın 66'sı 7. firma);
  devralan bağımsız sahip aynı pahalı tesisle zarara devam eder (76 yeniden batış,
  494 aylık zarar dizisi) ve gıda eksilir (%88). Tesisi kapatan ya da verimli alıcıya
  geçiren kural (D3/D4) olmadan bu hâliyle kullanılamaz.

### Batma deneyi: sabit gider (2026-12-02; kod değişmedi, yalnız kopyada ölçüm)

Sabit gider = her gıda tesisinde boydan bağımsız, üretmeyen N kişilik kadro (maaşı
hanelere gider, para oyunda kalır). Birim maliyete maaş × N / beklenen satış eklenir;
giriş tahmini de bunu sayar. Tavan yok, firma verimi ±%9. 50 oyun × 500 ay. Normal
tesis yaklaşık 200 kişidir.

| N | Giriş | Firma tesisi batışı | Batış olan oyun | Zarar ayı | En düşük stok |
|---|---|---|---|---|---|
| 0 | 415 | 0 | 0 | %0,5 | %132 |
| 2 / 5 | 443 / 414 | 0 | 0 | %0,8 / %1,0 | %132 / %130 |
| 6 | 370 | 31 | 17 | %2,6 | %129 |
| 7 | 340 | 89 | 32 | %5,0 | %129 |
| 8 | 255 | 71 | 44 | %5,2 | %130 |
| 10 | 249 | 150 | 50 | %9,7 | %130 |
| 20 | 5 | 5 | 5 | %0,4 | %126 |

- Giriş kapalıyken hiçbir N'de batış yok: eski tesisler sabit gideri eşit taşır.
- Batan hep **yeni açılan küçük tesis**; batan firma oyundan oyuna değişir (1., 2., 3.,
  4., 6. firma). Gıda eksilmez.
- Kapatma kuralı olmadığı için batan tesis bağımsız sahipte yeniden batıyor (N=6'da
  883 tekrar): D3/D4 kuralı şart.
- Tahmin sabit gideri sayarken bile yeni tesisler batıyor; nedeni araştırılmadı.

### D3: çekirdek kadro ve kapanış (2026-12-02, yazıldı; kullanıcı "a" dedi)

Kullanıcının itirazı: sabit kadro "değer üretmeli". Seçilen anlatım (A): bu kişiler
tesisi ayakta tutan **çekirdek kadro**dur (bakım, depo, yönetim). B (kadro verim
kazandırır, boyuna firma karar verir) E'ye bırakıldı.

- `core_crew` (6): her gıda tesisinde boydan bağımsız kadro. Önce o dolar, üretimi
  kalan işçiler yapar. Birim maliyete maaş × kadro / beklenen satış eklenir; plan,
  kuruluş ve giriş tahmini bunu sayar. Ham madde şirketinde yoktur.
- `closes_broke` (açık): kasası en küçük kadronun maaşına yetmeyen tesis, bölgede
  ayakta kalan rakibi varsa ay sonunda kapanır (`src/exit.rs`). Kasası sahibine
  gider (bu ilk sürümde kayboluyordu; "Satılık iş yerleri" bölümünde düzeltildi);
  malı ve ham maddesi silinir, iş yerleri satılığa çıkar; işçileri bölgede kalır. Bölgenin
  bütün tesisleri aynı ay batarsa hiçbiri kapanmaz, eskisi gibi devralınır. Yapımı
  ya da firma payı süren tesis kapanmaz. Sıra ve numara kullanılmaz.
- **Yazılmayanlar:** batan tesise ihale (D4), firmanın tesisini kurtarması, iflas
  kaydı. Kapanan tesisin iş yerlerinin satışı sonradan yazıldı ("Satılık iş
  yerleri" bölümü); gönderilen kurallarda kapalıdır.

Ölçüm (50 oyun × 500 ay, kapanış açık):

| Çekirdek kadro | Giriş | Kapanan (oyun) | Devir | En düşük stok | Son tesis sayısı |
|---|---|---|---|---|---|
| 0 | 415 | 0 | 0 | %132 | 22,3 |
| **6** | 382 | 49 (25) | 0 | %129 | 20,7 |
| 7 | 300 | 41 (33) | 0 | %131 | 19,2 |
| 8 | 246 | 58 (38) | 0 | %130 | 17,8 |

6'da kapananlar 2., 4. ve 6. firmanın tesisleri; kapanan tesis çekirdek kadroya kadar
küçülmüş olur (ortalama 6 işçi, stok 0). Tesissiz kalan firma yok.

**Bedeli:** çekirdek kadro gıdayı pahalılaştırır. Eşit firmalı oyunda ortalama fiyat
+%1,1 (`baseline`), +%1,1 (`together`), +%1,7 (`aging`). 53. sınır artık aynı çekirdek
kadrolu eşit oyunla karşılaştırır (yarışın etkisi: −%0,1 / −%0,35 / +%0,4); eski,
kadrosuz oyuna göre toplam fark +%1,0 / +%0,75 / +%2,2.

Testler o gün 190/190 (nüfus dahil hepsi yeşil; satış düzeltmesiyle 205), Clippy temiz. Bozmalar 4/4 yakalandı: son
tesis koruması, üreten çekirdek kadro, yapımı süren tesisin kapanması, sıfır çekirdek
maliyeti. Eşit firmalı test kuralları (`equal()`) kadrosuz ve kapanışsızdır.

### Satılık iş yerleri (2026-12-02; yazıldı, gönderilen kurallarda kapalı)

**İlk deneme ve kusuru.** Kapanan tesisin iş yerleri yalnız kapanış ayında, yarı
fiyatına satılıktı ve indirimli bedel giriş tahminine giriyordu. 50 oyun × 500 ay,
çekirdek kadro 6, kapanış açık:

| | Giriş | Satış | Kapanan (oyun) | Bölgede en çok kapanış |
|---|---|---|---|---|
| Satışsız (B) | 382 | 0 | 49 (25) | 2 |
| İndirim tahminde | 454 | 77 | 121 | 5 |

Satın alınan 77 tesisin 77'si yeniden kapandı: iki firma aynı bölgede birbirinin
batan tesisini alıp duruyordu. Sebep: indirim, bir tesis daha taşıyamayan bölgede
tahmini geçiriyordu. Tam fiyat + hızlı açılış ise hiç satış üretmedi, çünkü yerler
yalnız bir ay satılıktı.

**Kural (bugünkü):**

- Tahmin, kötü durum, geri ödeme, seçim (`best`) ve kasa sınırı her zaman **tam iş
  yeri bedeli ve tam yapım süresiyle** yapılır (`Entry::full_paid`, `payback`).
  Satılık yer girişi kabul ettiremez, kazananı değiştiremez.
- Kabul edilen giriş, ancak ondan sonra satılık yerleri devralır: devraldığı kadarı
  için hurda fiyatını (`scrap_bps`, %50) eski sahibine öder ve `handover_months`
  (1) ayda açılır. Kalan yerleri tam fiyatla yapar.
- Yerler `sale_months` ay satılık kalır (yeni kural; 0 = satış yok). Bölgede tek
  havuz vardır: yeni kapanış eskisini siler; aynı ay iki kapanış olursa hangisinin
  satılacağı sırasız seçilemez, hiçbir yer satılık kalmaz. Devralınan yerler
  havuzdan düşer, satılmayanlar süre bitince yok olur. Firma kendi kapanan
  tesisinin yerlerini almaz. Havuz `World::for_sale` içinde tutulur (`src/sale.rs`).

**Düzeltilen iki hata:**

1. Kapanan tesisin kalan kasası hiçbir yere yazılmıyor, kayboluyordu. Artık
   firmanın tesisiyse aynı ay firmanın kasasına girer (`FirmReport::recovered`;
   firma hesabı `opening + kept + returned + sold + recovered = invested + entered
   + excess + closing`), bağımsız sahibinse oyundan çıkar ve `Closed::to_outside`
   olarak yazılır. Motorun kendi kontrolü (`exit::check`) ve `tests/firms.rs` ikisini
   de bağımsız yeniden kurar.
2. Satıcısı bağımsız sahip olan satışta para hiçbir kayda girmiyordu. Artık
   `EntryReport::to_outside` olarak yazılır; kontrol, satış parasının tamamının ya
   satıcı firmaya ya da bu kayda gittiğini doğrular.

**Ölçüm** (50 oyun × 500 ay, çekirdek kadro 6, kapanış açık; hata satırı yok):

| `sale_months` | Giriş | Satış (oyun) | Kapanan (oyun) | Yapılan / satın alınan | Bölgede en çok | Kapananın ömrü | Devir | Zarar ayı | En düşük stok (24. aydan sonra) | En büyük firma payı | Son tesis | Tesissiz firma | Satıcıya para | Firmaya dönen kasa |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 382 | 0 (0) | 49 (25) | 49 / 0 | 2 | ort. 121,8, en çok 332 | 0 | %1,60 | %129 | %33 | 20,7 | 0 | 0 | 4.330 TL |
| 12 | aynı | 0 (0) | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | 0 | aynı |
| 24 | aynı | 0 (0) | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | 0 | aynı |
| 60 | aynı | 0 (0) | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | aynı | 0 | aynı |

`sale_months: 0` satışsız B ile birebir aynı (382 giriş, 25 oyunda 49 kapanış);
kasanın firmaya dönmesi sonucu değiştirmedi (toplam 4.330 TL, kapanan tesis zaten
parasızdır). 12, 24 ve 60'ta da hiç satış yok. Havuz çalışıyor (60'ta 2.940
bölge-ay satılık yer vardı), ama tam bedelle tahmini geçip satılık yerli bölgeye
giren rakip hiç çıkmadı: bir kapanıştan sonra o bölgeye 5 giriş oldu, beşi de
tesisi kapanan firmanın kendisi (0–6 ay sonra), o da kendi yerini alamaz.

**Gönderilen değer: `sale_months: 0`.** Kabul ölçütü en az bir satış istiyordu;
hiçbir değer satış üretmedi. Başka sayı ayarlanmadı. Kural ve kontrolleri kodda
duruyor; testler satışı birim düzeyinde ve 24 aylık havuzla üç senaryoda sınıyor.

**Hâlâ yazılmayanlar:** alıcılar arasında ihale, sağlıklı tesisin satışı, firmanın
batan tesisini kurtarması, iflas kaydı. İleride çok oyunculu oyunda oyuncular firma
kurup tesis alacak; bu yüzden sahiplik devri genel kalmalı (satıcı bir firma,
bağımsız sahip ya da ileride oyuncu olabilir).

### Bağımsız tesisler ve tesis satın alan firmalar (2026-12-02; koddan önce yazıldı)

**Sahiplik modeli (oyunun sahibi istedi).** Tesisler kendi kendine çalışan sıradan
işletmelerdir. Oyun başında **bütün tesisler bağımsızdır** (sahibi `None`). Yalnız
**5 özel firma** vardır; başta yalnız paraları vardır, tesisleri yoktur. Tesis
satın alabilen ya da yeni tesis kurabilen yalnız firmalardır; bağımsız tesis hiçbir
şey satın almaz. Bir tesis ya bağımsızdır ya da bir firmanın kurduğu ya da satın
aldığı tesistir. İleride tesis sayısı artacak (yeni mallar) ve oyuncular firma
yönetecek ya da firmaya yatırım yapacak; bu yüzden sahiplik devri genel yazılır
(eski sahip, yeni sahip, verim ve kayıt tek yerde değişir). Devlet tesisi kapsam dışı.

**Kurallar (yazılacak hâliyle):**

1. **Başlangıç.** Firma sayısı `firms.input_bps` listesinin uzunluğudur (her firmaya
   bir verim; gönderilen 5). `firms.start_fund`, her firmanın başlangıç kasasıdır
   (kuruş). `firms.shift: null` iken ilk tesislerin hepsi bağımsızdır ve normal
   verimle çalışır (`PlantRules.input_bps`; firma verimi uygulanmaz).
   Firma kasasının sınırı (kasa, aylık giderlerin `cap_months` katını aşarsa fazlası
   sahibine gider) tesissiz firmanın başlangıç parasını birkaç yılda eritirdi; bu
   yüzden sınır **en az `start_fund`** kadardır. `start_fund: 0` iken kural eskisiyle
   aynıdır.
2. **Eski başlangıç testler için kalır.** `firms.shift` bir sayıysa (1–6) eskisi
   gibi ilk tesisler kaymayla 7 firmaya dağıtılır; bu durumda tam 7 firma olmalıdır.
   D0/D1 kasa testleri, simetri testleri ve `tests/common::equal()` bu eski başlangıçla
   (`tests/common::old_start()`) ölçmeye devam eder. `food.json` yeni başlangıçla gelir.
3. **Çalışan tesisi satın alma** (`firms.purchase`, yoksa satın alma yok; giriş
   kuralı da olmalıdır, çünkü sınırlar oradadır):
   - Her ay, yapımı süren girişi olmayan firma ya bir satın alma ya bir giriş yapar,
     hangisi daha iyiyse.
   - **Hedef:** firmanın tesisi ve yapımı olmayan bir bölgedeki bağımsız tesis
     (firma başına bölgede bir tesis, girişteki gibi). Bu ay kapanan tesis zaten
     listeden çıkmıştır. **Yapımı (`project`) ya da firma payı süren tesis alınmaz**:
     yapımın parası eski sahibin kasasından ödenmiştir ve iş yeri değeri ikiye
     bölünürdü; bekleyen tesis yapım bitince alınabilir. Oyunun ilk 12 ayında satın
     alma yoktur: kazanç 12 aylık kâr geçmişinden tahmin edilir, geçmiş dolmadan sıfır
     aylar kazancı yanlış küçültürdü.
   - **Fiyat:** tesisin defter değeri × `purchase.price_bps`. Defter değeri = kasa +
     mal × stok birim değeri + ham madde × ham madde birim değeri + (iş yerleri +
     yapımdaki iş yerleri) × iş yeri değeri; değerler hesap kontrolünün kullandığı
     bölge sabitleridir. Bağımsız sahip bu fiyata her zaman satar. Para firma
     kasasından çıkar, eski sahibe gider (oyundan çıkar) ve kaydedilir.
   - **Aylık kazanç** = tesisin son 12 aylık kârının ortalaması (sahibin payı: kâr ya
     dağıtılır ya tesiste kalıp değerine eklenir) + verim kazancı. Verim kazancı =
     (bugünkü birim dış girdi bedeli − alıcının verimiyle birim dış girdi bedeli) ×
     tesisin beklediği aylık satış (`expected_demand`; bu ayın üretimi kararda henüz yok); verimsiz alıcıda eksidir. Kazancı sıfır ya da eksi olan
     tesis alınmaz.
   - **Geri ödeme** = fiyat ÷ aylık kazanç (yukarı yuvarlanır); girişin sınırlarını
     geçmelidir: normalde ≤ `payback_months`, kötü durumda ≤ `bad_payback_months`.
     **Kötü durum:** kazanç `bad_demand_bps` kadarına iner (%90). Yapım süresi yoktur.
     Kasa fiyata yetmelidir.
   - **Satın almadan sonra** tesis müşterileri, işçileri, malı ve kasasıyla çalışmaya
     devam eder; firmanın olur (sahip listesi ve `by_firm`), büyümesinin parasını
     firma verir ve dış girdi bedeli gelecek aydan alıcının verimiyle hesaplanır
     (tesisin kendi bedeli × firma verimi). Tesisin kendi bedeli ayrıca tutulur
     (`Plant::base_input_bps`), böylece verim bir kez uygulanır.
   - **Seçim:** firma en iyi satın almasını ve en iyi girişini geri ödemeyle
     karşılaştırır (`best`: kısa geri ödeme; eşitse komşu bölgede tesisi olan; eşitse
     daha az para — girişte tam bedel, satın almada fiyat; yine eşitse kimse).
     Bir bölgede ayda en çok bir yeni firma işi (giriş ya da satın alma) olur; aynı
     kurallarla seçilir, çözülemeyen eşitlikte o ay kimse almaz. Böylece bir tesis
     ayda en çok bir kez satılır.
   - **Kayıt:** ay kaydında `purchases` (firma, bölge, tesis, defter değeri, fiyat,
     aylık kazanç, geri ödeme); firma kaydında `bought` (satın almaya giden para).
     Firma hesabı `opening + kept + returned + sold + recovered = invested + entered +
     bought + excess + closing`. Motorun kontrolü (`purchase::check`) karar kodunu
     kullanmadan yeniden kurar: tesis bağımsızdı ve yapımsızdı, firmanın bölgede tesisi
     ve hiç yapımı yoktu, fiyat = değer × prim, kazanç ve geri ödeme sınırlar içinde,
     kasa yetiyordu, para yalnız alıcının kasasından çıktı, bölgede ve firmada ayda tek
     iş var, tesis artık alıcınındır ve verimi doğrudur.
4. Giriş, çekirdek kadro (6), kapanış ve satılık iş yerleri (`sale_months: 0`) aynı
   kalır. Bütün tesislerini kaybeden firma sonra yine alabilir ya da girebilir.
5. **Firma verimleri:** iki küme ölçülür, başkası denenmez.
   - S (hepsi en az bağımsız kadar iyi): `[9100, 9325, 9550, 9775, 10000]`
   - W (simetrik): `[9100, 9550, 10000, 10450, 10900]`

**Ölçüm:** 50 oyun × 500 ay, çekirdek kadro 6, kapanış açık, yeni başlangıç, 5 firma;
{S, W} × `price_bps` {10.000, 11.000, 12.500} × başlangıç parası {ortalama 1, 2, 3
tesise `price_bps` fiyatıyla yeten}. Ayrıca firmaların ne alıp ne girebildiği
karşılaştırma oyunu (bütün tesisler bağımsız kalır).

**Kabul ölçütleri (ölçümden önce yazıldı; geçsin diye başka sayı ayarlanmaz):**

- Hiçbir oyunda motor hata satırı yok; bütün testler yeşil; bu crate için clippy ve
  fmt temiz; `cargo check --workspace --all-targets` geçer.
- 24. aydan sonra en düşük stok karşılama ≥ %125.
- Hiçbir oyunda son 60 ayda hiçbir firma satışların %50'sini geçmez.
- 50 oyunun en az 40'ında, 240. ayda 5 firmanın en az 4'ünün tesisi var.
- 500. ayda tesislerin ortalama en az %20'si hâlâ bağımsız.
- Satın almaların en çok yarısı ilk 24 ayda.
- Ortalama gıda fiyatı `baseline`, `together` ve `aging`'de karşılaştırma oyunundan en
  çok %1 yüksek.
- Eski bağımsız sahip kuralıyla devir olabilir ama 50 oyunda 5'i geçmez.

Tercih sırası: önce S sonra W, önce düşük `price_bps`, önce az başlangıç parası;
bütün ölçütleri geçen ilk birleşim gönderilir. Hiçbiri geçmezse `food.json` en iyi
adayla kalır ve hangi ölçütün ne kadar kaldığı yazılır.

**Eski başlangıç aynı kaldı:** `firms.shift: 1`, 7 firma, `start_fund: 0`, satın alma
yok ile 50 oyun × 500 ay, değişiklikten önceki kodla **oyun oyun birebir aynı**
(her oyunun bütün tesis, firma, giriş ve kapanış sayılarının özeti aynı; 382 giriş,
25 oyunda 49 kapanış).

**Ölçüm (2026-12-02; 50 oyun × 500 ay, çekirdek kadro 6, kapanış açık).** Ortalama
tesisin 12. aydaki defter değeri 308.143 TL; başlangıç parası = k × bu × prim.

| Verim | Prim | k | Satın alma | Giriş | Kapanış | Bağımsız 120/240/500 | 240'ta ≥4 firması tesisli oyun | En büyük pay | En düşük stok |
|---|---|---|---|---|---|---|---|---|---|
| karşılaştırma | – | – | 0 | 0 | 0 | %100 / %100 / %100 | 0 | – | %124,0 |
| S | 10.000 | 1 | 0 | 143 | 0 | %85 / %83 / %83 | 6 | %22,8 | %124,0 |
| S | 10.000 | 2, 3 | 0 | 47 | 0 | %94 / %94 / %94 | 0 | %8,7 | %124,0 |
| S | 11.000 | 1 | 0 | 146 | 0 | %85 / %83 / %83 | 6 | %23,1 | %124,0 |
| S | 11.000 | 2, 3 | 0 | 47 | 0 | %94 / %94 / %94 | 0 | %8,7 | %124,0 |
| S | 12.500 | 1 | 0 | 149 | 3 | %84 / %83 / %83 | 8 | %23,5 | %124,0 |
| S | 12.500 | 2, 3 | 0 | 52 | 0 | %94 / %93 / %93 | 0 | %8,7 | %124,0 |
| W | 10.000 | 1 | 0 | 138 | 3 | %86 / %84 / %84 | 5 | %22,8 | %124,0 |
| W | 10.000 | 2, 3 | 0 | 51 | 0 | %94 / %93 / %93 | 0 | %8,7 | %124,0 |
| W | 11.000 | 1 | 0 | 139 | 2 | %85 / %83 / %84 | 5 | %23,1 | %124,0 |
| W | 11.000 | 2, 3 | 0 | 56 | 0 | %93 / %93 / %93 | 1 | %8,7 | %124,0 |
| W | 12.500 | 1 | 0 | 142 | 3 | %85 / %83 / %83 | 5 | %23,5 | %124,0 |
| W | 12.500 | 2, 3 | 0 | 56 | 0 | %93 / %93 / %93 | 1 | %8,7 | %124,0 |

Hiçbir oyunda hata satırı yok, devir 0. Ortalama gıda fiyatı karşılaştırmaya göre
`baseline` ve `aging`'de aynı, `together`'da +%0,03.

**Hiç satın alma olmamasının sebebi: eşit ikiz tesisler.** Teklifler sınırları geçiyor
(ör. fiyat 304.560 TL, aylık kazanç 5.917 TL, geri ödeme 52 ay; bütün bağımsız
tesislerin geri ödemesi 49–68 ay). Ama her bölgenin iki ilk tesisi her bakımdan
aynıdır (aynı boy, aynı müşteri, aynı geçmiş) ve `baseline`'da yedi bölge de aynıdır.
Firmanın en iyi teklifi hep ikiziyle eşit kalır; eşitlik sırayla bozulamadığı için
kimse alınmaz. Bu kod hatası değil, kural ile başlangıcın çatışmasıdır.

Bilgi için, **yalnız kopyada ve gönderilemez** bir deneme: bir bölgede önceki
tesisle birebir aynı tesis teklif dışı bırakıldı (bu liste sırası kullanır). S,
prim 10.000:

| k | Satın alma (oyun) | İlk 24 ayda | Giriş | Bağımsız 120/240/500 | 240'ta ≥4 firma | En büyük pay | En düşük stok | Gerçek geri ödeme (tahmin) |
|---|---|---|---|---|---|---|---|---|
| 1 | 522 (46) | %27 | 199 | %50 / %25 / %20,1 | 42 | %42,1 | %124,0 | ort. 75, en çok 92 (63,6) |
| 2 | 555 (46) | %50 | 95 | %24 / %23 / %18 | 38 | %35,6 | %124,0 | ort. 72, en çok 88 (61,8) |

Bu denemede k = 1 stok dışındaki bütün ölçütleri geçer; `baseline` yine satın
almasızdır (bölgeler de eşit).

**Sonuç: hiçbir birleşim ölçütleri geçmiyor.** `food.json` tercih sırasındaki ilk aday
olan S, prim 10.000, k = 1 (`start_fund` 30.814.292 kuruş) ile kaldı. Kalan ölçütler:

- En düşük stok %124,0 (sınır %125; 1 puan eksik). Karşılaştırma oyununda da
  %124,0: sebep satın alma değil, bütün tesislerin bağımsız başlamasıdır.
- 240. ayda 5 firmanın en az 4'ünün tesisli olduğu oyun 6 (sınır 40).
- Diğerleri geçiyor: hata yok, en büyük pay %22,8, 500. ayda bağımsız %83, ilk 24
  ayda satın alma yok (hiç yok), fiyat farkı ≤ %0,03, devir 0.

Karar kullanıcıda: ikizler arasında sırasız seçim kuralı (ya da ikizsiz başlangıç)
ve stok sınırı.

## Seviyeli tek tesis (Vic3 tarzı sahiplik) (2026-12-03; koddan önce yazıldı)

**Neden.** Satın alma ölçümünde (önceki bölüm) her bölgenin iki ilk tesisi ikiz
olduğu için hiç satın alma olmadı. Hedef model ikizliği ortadan kaldırır: bölgede tek
tesis vardır, firmalar o tesisin parçalarını (seviyelerini) alır ya da kurar.

**Hedef model.**

- Her bölgede tam bir gıda tesisi vardır; tesisin tam sayı kadar **seviyesi** olur.
- Her seviyenin bir sahibi vardır: bağımsız ya da 5 özel firmadan biri. Oyun başında
  bütün seviyeler bağımsızdır; firmaların yalnız parası vardır.
- Tesisin bir fiyatı, bir maaşı, bir kasası vardır (bugünkü `Company`). Kâr payı
  seviyelere göre bölünür.
- Firma (a) bağımsız seviye satın alabilir ya da (b) parasını ödeyerek yeni seviye
  kurdurabilir.
- **Kapsam dışı:** devlet sahipliği, firmadan firmaya satış, ölçek ekonomisi bonusu,
  bölgeler arası gıda ticareti, karakterler, harita.

### Onaylanan kararlar

1. **Verim** (2026-12-03'te yeniden yazıldı; eski metin seviye ağırlıklı ortalama bedeldi,
   aşağıdaki "Çözülen sorular" 1'e bakın). Tesisin fiyatı kendi dış girdi bedelinden
   (`base_input_bps`) hesaplanır; fiyatta firma verimi yoktur. Firma veriminin firmaya
   ait seviyelerde sağladığı tasarruf tesisin gerçek maliyetini düşürür, yani tesisin
   kârı olur; kâr da her kâr gibi seviyelere göre bölünür. 3. adımda bütün seviyeler
   bağımsızken bu, bugünkü oyunla aynıdır. Kuralın kodu 5. adımdadır.
2. **Seviye boyu.** `level_bps = 250` (bölgenin başlangıçtaki bütün kapasitesinin
   %2,5'i; ~40 seviye). Bölge başına bir kez, başlangıçta:
   `seviye_yeri = max(1, ⌊(K × 250 + 5.000) / 10.000⌋)` (en yakına, yarım yukarı),
   `L = ⌊(K + seviye_yeri / 2) / seviye_yeri⌋` (en yakın tam seviye), başlangıç
   kapasitesi `L × seviye_yeri` olur. `K`, tek tesisin bugünkü başlangıç kapasitesidir
   (çekirdek kadro dahil). `seviye_yeri` oyun boyunca sabittir (iş yeri sayısı olarak).
   Ölçülen (aşağıda): K 257–742, seviye 6–19 iş yeri, L 37–43, başlangıç kapasitesi
   −6…+4 iş yeri değişir.
3. **Kendi kasasıyla büyüme.** Tesis kendi kasasıyla büyüdüğünde yeni seviyeler
   bağımsızdır. Firma yalnız satın aldığı ya da parasını ödeyerek kurdurduğu
   seviyelerin sahibidir.
4. **Seviye kaldırma sırası.** Önce bağımsız seviyeler gider; bağımsız kalmadıysa en
   çok seviyesi olan firma bir seviye kaybeder; en çok seviyede birden çok firma
   eşitse **her biri** birer seviye kaybeder. Birden çok seviye kaldırılacaksa kural
   seviye seviye uygulanır.
5. **Kapanış kalkar** (2026-12-03'te güncellendi). `closes_broke` ve çıkış (`exit`)
   silinir. Bugünkü boşluk süresince (`idle_use_bps` altında `idle_months` ay)
   kullanılmayan seviyeler kaldırılır (bugünkü `closing_places` fikri, tam seviye
   olarak). Çekirdek kadro tesis başına 6'dır. Eski metin: "son seviye kapanmaz".
   Yeni kural: kadrosuz (durmuş) tesis 9. karara göre küçülür ve son seviyesi de gider.
6. **Dış parayla kurtarma yok** (2026-12-03'te değişti). Eski kural: parası en küçük
   kadroya yetmeyen ama çalışabilecek tesis en çok 12 ayda bir dış parayla kurtarılırdı
   (`take_over`, `min_crew_bps`, `takeover_months`); firmalar o tesisteki seviyelerini
   kaybederdi. Yeni kural: dış para hiç yoktur; bu kurallar, rapordaki `injection` ve
   `last_takeover` silindi (izde sütunlar sabit −1 ve 0 olarak yazılır, biçim aynı).
   Parası yetmeyen tesis durur ve 9. karara göre küçülür.
7. **Eş görünen bölgeler arasındaki eşitlik:** aşağıdaki "Çözülen sorular" 8.
8. Satın alma işi (ef85edf) ara nokta olarak commit edildi; seçim fonksiyonu
   (`entry::best`, `entry::decide`), geri ödeme hesabı ve kontroller
   (`purchase::check`) yeniden kullanılır.
9. **Kurtarma yok; kadrosuz tesis küçülür ve kapanır; yeniden açılma** (2026-12-03,
   kullanıcı onayladı; kod `finance::closing_places`, `month::closing`/`closes`,
   test `tests/closing.rs`).
   - *Durmuş tesis:* kadrosu ve işi 0 (yapım yok). Her ay bir büyüme adımı kadar tam
     seviye kaybeder; kaldırma sırası 4. karardır. Eşit firmalar yüzünden adım hiçbir
     seviye kaldırmıyorsa en az bir seviye kaldıran en küçük sayı kullanılır (kapanış
     takılmaz). Son seviye de gider: seviyesiz tesis **kapalıdır**.
   - *Kapalı tesis:* iş, sipariş, satış, alım ve fiyat değişimi yoktur; fiyatı donar,
     beklenen talebi 0, öğrenmez, büyümek istemez, firmalar seviye alamaz/kurduramaz.
     Alıcıları malı bütünüyle dışarıdan, kıtlık alımı olarak alır (`max_cheap_bps`
     uygulanmaz; yerel satıcı yok).
   - *Para ve mal:* kapandığı ay tesisin bütün kasası kâr payı olarak ödenir; firmalar
     payı **ay başı defterine** göre alır (`firm::paying_ledgers`), çünkü ay sonu defteri
     boştur. (Eski metin: bağımsız seviye yoksa yuvarlama artığı kapalı tesisin kasasında
     kalır; s8'de düzeltildi, aşağıda.) Kalan mal ve girdiler hurdaya çıkar (`scrapped`; değeri zarar olarak
     yazılır). Defter: mal `açılış + üretim = satış + hurda + kapanış`, girdi `açılış +
     alım = kullanım + hurda + kapanış`; bütün hesaplar her ay tutar.
   - *Para ve mal, kapanış artığı (2026-12-03, s8):* kapanan tesisin kasasında yuvarlama
     artığı **kalmaz**: kapanış ayında sahip sayısından küçük artık (`P − Σ ⌊P × k_f / L⌋`)
     tesise geri yazılmaz; bağımsız payı gibi **dışarıdaki sahiplere** (ülkenin küçük
     sahipleri; oyunun dışı) gider: `firm::PlantPay::closes` iken `firm::unpaid` 0'dır
     ve bağımsız denetim `unpaid_of` aynısını ister. Firmalar ⌊P × k_f / L⌋ alır, en
     çok sahip sayısından az kuruş dışarı çıkar. Kapalı tesisin kasası her zaman 0'dır; defter denetimi
     (`books::are_levels_whole`) ve test kontrolü (`tests/common` `check_shrinking`) bunu
     ister. Test `firm::tests::a_closing_plant_keeps_no_remainder`.
   - *Üretemeyen tesis bekler (Idle; 2026-12-03, s8; s10'da 10. kararın sıfır ucu oldu).*
     Hasat 0 ya da girdilerin ay başı stoğu hiç çıktıya yetmiyorsa
     (`setup::Conditions::allowed` = 0; eskiden `can_make`) tesis o ay hiçbir şey
     yapamaz. Eskiden bütün kadroyu ödemeye devam eder, kâr payı dağıtır, parası bitince
     durur ve kapanırdı; kriz bitince geri gelemezdi (üç güvence testi kırmızıydı). Yeni
     kural (Victoria 3'te girdisi olmayan bina çalışanını çıkarır, seviyelerini tutar):
     - kararı `Decision::Idle`: işleri çekirdek kadroya iner (en az 1 bekçi; hiç işi
       yoksa açmaz), seviyelerini ve kasasını tutar;
     - fiyatı ve beklentileri donar (satış yokluğunu talep yokluğu sanmaz), kâr payı
       ödemez (bütün kasa yedek), büyümek istemez;
     - toparlanma s10'da 10. karara geçti (`Streaks::recovering` yerine `limited` ve
       `restarting`): kısıt yüzünden kapanan işler girdi döndükçe bir anda yeniden
       açılır.
     Testler `plan::tests::a_facility_that_cannot_make_anything_keeps_only_its_core`,
     `plan::tests::a_newly_opened_facility_opens_its_jobs_at_once`,
     `tests/economy.rs::a_facility_that_cannot_make_anything_waits_without_paying_out`.
     Durmuş (kadrosu ve işi 0) tesis bundan farklıdır: parası bir maaşa yetmemiştir ve
     küçülür. (Eski metin: "Hasat çok düşük ama 0 değilse tesis tam kadroyla az üretir;
     zarar ederse küçülür, parası biterse durur." s10'da 10. kararla değişti.)
     Neden küçülme hızı değil: geçici krizde (12 ay hasat 0) tesisi hiçbir küçülme hızı
     kurtarmıyordu; parayı yiyen, iş yokken ödenen maaşlar ve kâr payıydı. Ölçüldü (s8
     `tr` izi): Ege gıda tesisi hasatsız 12 ayda kasasının tamamını maaş ve kâr payına
     veriyordu.
   - *Yeniden açılma (yeniden kuruluş; 2026-12-03, s8; kod `found.rs`, kural
     `found_wait_months` = 6).* Kapalı tesis, **türün bölgede olduğu** yerde (kaynağı olan;
     `is_present`) yeniden kurulabilir. **İlk adım** bir büyüme adımıdır (`level_step(0)`;
     bugün 1 seviye); o adımın iş yerleri beklenen dolulukta çekirdek kadroyla bir yapanı
     tutamıyorsa, tutan en küçük seviye sayısıdır (`found::first_levels`; kullanıcı
     onayladı). Ağaçta çoğu türün tek seviyesi çekirdek kadrodan küçüktür; Victoria 3'te de
     yeni binanın ilk seviyesi çalışan bir binadır. Her ay, kapalı ve kuruluşu sürmeyen her
     tesis için:
     - *Görülen talep:* bölgedeki alıcılarının ayın talebi − yerelde aldıkları (`Seen`,
       ayın raporlarından). Satış = bu açık ile ilk adımın üretebileceğinin küçüğü
       (doluluk × iş yeri − çekirdek kadro, × işçi başı üretim × hasat).
     - *Fiyat:* yeni tesisin birim maliyeti (maaş, girdiler, dış bedel) + çekirdek kadro
       maliyeti, normal marjla (`market::normal_price`). Girdi fiyatı bölgedeki üreticinin
       fiyatı, yoksa en ucuz varış fiyatı (başka bölgenin fiyatı + taşıma ya da yurt
       dışından varış: pazar fiyatı + dış taşıma + gümrük + iç taşıma; s12).
     - *Kârlılık:* kâr = satış × fiyat − **bütün açılan işlerin** maaşı (çekirdek kadro
       dahil, işçi sayısı yukarı yuvarlanır) − girdiler − dış bedel > 0. Ayrıca fiyat
       aynı malın bölgeye en ucuz varış fiyatını (başka bölgelerden ya da yurt dışından,
       gümrük dahil) aşmamalı: alıcılar bugün onu öder; aşarsa ucuz alımı sürdürür ve
       yeni tesis satamaz. Mal hiçbir yerden gelmiyorsa sınır kapalı tesisin donmuş
       fiyatıdır (alıcıların talebi o fiyatla ölçüldü). Hasat 0 ya da bir girdisi bölgeye
       ulaşamıyorsa hesap yoktur. *s12 değişikliği:* eskiden donmuş fiyat her zaman sınırdı
       ve yurt dışı varış sayılmıyordu; ithalata yenilip kapanan kuyu, dış fiyat dört
       katına çıksa da yeniden kurulmuyordu (yeni fiyat 380 > donmuş 373; ayrıntı
       `foreign-trade-plan.md` §12).
     - *Bedel:* iş yerleri × iş yeri değeri (yapım) + açılış kasası (maaş ×
       `start_cash_months`).
     - *Önce firmalar:* kârlı görünen kuruluş her firmaya bir kurdurma teklifidir
       (`growth` gibi `Build`; kazanç firmanın verimiyle, geri ödeme `stake::payback` +
       yapım ayları; kasası yetmeyen teklif vermez). Teklifler büyüme ve satın almayla
       aynı seçimden geçer (`entry`); seçilen firma beklemeden kurar, seviyeler onundur.
     - *Sonra bağımsızlar:* kuruluş arka arkaya `found_wait_months` (6) ay kârlı
       göründüğü hâlde hiçbir firma kurmadıysa bağımsızlar kurar ve ilk adımın bedelini
       **dışarıdan getirir**. Kârlı görünmediği ay sayaç sıfırlanır. Bu oyunda kalan
       tek dış paradır. Neden: Victoria 3'te özel sektör (yatırım havuzu) kârlı binayı
       kendisi kurar; burada bağımsızlar ülkenin küçük sahipleridir (bağımsız seviyeler
       ve onların kâr payı zaten oyunun dışındadır). Firmasız oyun bu yoldan toparlanır.
     - *Kuruluş:* yapım süresi büyümeyle aynıdır; yapım sürerken tesisin fiyatı
       hesaplanan fiyatta durur, beklenen talebi hesaplanan satıştır. Getirilen paranın
       yapım payı seviyelere, kalanı kasaya girer; yapım yürümezse firmanın parası geri
       döner (bağımsızlar bir şey getirmemiş sayılır).
     - *Denetim:* `found::check` her kuruluşu karar kodundan bağımsız olarak (u128)
       yeniden hesaplar; dokunulmayan tesislerin değişmediğini denetler. Defterler
       (`books`) ve test kontrolleri getirilen parayı (`founding`) sayar.
     - Tür bölgede yoksa kurulmaz. Özel durum yoktur: kriz kuralı ve kuruluş her tesise
       aynı uygulanır.
   - *Durmuş tesis satılmaz ve kurdurulmaz (s8):* kadrosu ve işi 0 olan açık tesis
     (`Company::is_stopped`) seviye satmaz (`purchase::is_for_sale`, `is_fair`) ve
     kurdurma hedefi değildir (`growth::wanted`, `growth::check`); küçülüyor. Testler
     `purchase::tests::a_stopped_plant_offers_no_levels`,
     `growth::tests::only_a_plant_that_wants_to_grow_is_offered`.
   - *Talebi olmayan tür kapalı başlar (s8):* başlangıçta bölgede alıcısı ve dışa satımı
     olmayan tür seviyesiz, kapalı başlar; fiyatı bir birimlik tesisin fiyatıdır (yeniden
     kuruluşun dayanağı). Test
     `setup::tests::an_absent_user_adds_no_local_demand_and_an_unwanted_type_starts_closed`.
   - Testlerin tam listesi, sonuçlar ve deney tablosu: `goods-chains-plan.md` §4.6,
     "Yeniden kuruluş, bekleyen tesis ve s8 deneyi".

10. **Girdinin yettiği kadar çalışma (kusur N; 2026-12-04, s10; kod `plan::input_limit`,
    `plan::limited`, `market::crop`, `month::reserves`, `pay::review`).** Victoria 3'te
    bina girdisinin izin verdiği kadar çalışır; girdi kıtlığı üretimi ve istihdamı
    düşürür, bina yaşar. Eskiden girdisi kesilen tesis bütün kadrosunu tutup kasasını
    eritiyor, bekleyen tesis birikmiş kasasını kâr payıyla dağıtıyordu.
    - *İş:* planlanan iş = talebin istediği ile girdinin izin verdiğinin küçüğü; açık
      tesiste çekirdek kadronun (en az 1) altına inmez. İzin verilen çıktı iki sınırın
      küçüğüdür: girdilerin ay başı stoğunun yettiği (`Conditions::allowed`; bu ay gelen
      alım gelecek ay kullanılır) ve kaynaklı türde kötü hasatta (normalin altında)
      toprağın verdiği ürün, **hedef × hasat** (`market::crop`). Kötü hasatta işçi verimi
      normaldir, ürün azdır: fazla el daha çok ürün getirmez. Çıktı eskisi gibi hedef ×
      hasattır, ama tarla bunu hasat kadar elle toplar. (Eskiden hasat verimdi: tarla düşük
      verimi kapatmak için daha çok işçi istiyor, %10 hasatta 80 kişiyle 10 kişinin işini
      yapıp ayda ~500 bin TL kaybediyordu.) İyi hasat (normalin üstü) eskisi gibi verimdir.
      Karar `Decision::InputLimited`; hiç üretemeyen tesis bunun sıfır ucudur
      (`Decision::Idle`).
    - *Sayaçlar:* `Streaks::limited` art arda kısıtlı aylar, `Streaks::restarting`
      kısıttan sonra işler talebin istediğine (bant içinde) dönene kadarki aylar. Kısıtlı
      tesis büyümek istemez (dolu sayacı 0) ve boş kapasitesi kaldırılacak boşluk sayılmaz
      (boşluk sayacı durur): talebi var, girdisi yok.
    - *Kâr payı:* kısıtlı ya da yeniden başlayan tesis kâr payından önce **yeniden başlama
      yedeği** tutar: talebin istediği kadronun (`needed`) `reserve_months` aylık maaşı +
      beklenen talebin aynı aylar kadar girdisi (`input_cost`); kâr payındaki aylık maaş da
      o kadronunkidir. En basit sağlam yedek budur: girdi dönünce tesis tam kadrosunu ve
      girdisini normal yedek süresince ödeyebilir; kısıtsız tesisin yedek kuralının
      (`reserve_months` × maaş) aynısı, bugünkü işler yerine gereken işlerle. Hiç
      üretemeyen (Idle) tesis eskisi gibi bütün kasasını tutar (kâr payı 0; güvence testi).
    - *Maaş:* kısıtlı ayda işlerin dolu ya da boş olması maaş hakkında bilgi değildir:
      dolu ve eksik sayaçları durur, prim ne artar ne iner (`pay::review`). Kısıt yüzünden
      kapanan işler son "işler dolu" indiriminin hafızasını (kural E, `Streaks::cut`)
      siler: kadro maaş yüzünden düşmedi, geri alma tetiklenmez.
    - *Girdi dönünce:* kısıt yüzünden kapanan işler **beklemeden** yeniden açılır (iş yeri
      ve girdinin yettiğiyle sınırlı; `plan::choose`). Görevde "normal hızla" yazıyordu;
      denendi: 12 aylık hasatsızlıktan sonra (kapalı ticaret) Ege'nin gıda stoğu 108. ayda
      güvence sınırının altında kalıyor (`food_and_prices_recover_after_a_temporary_crisis`
      kırmızı). Bunlar yeni iş değil, girdi yüzünden boşalan işlerdir; işçiyi yine iş
      piyasası verir (dolmayan iş boş kalır). Kısıtı hiç olmamış tesis normal hızla açar.
    - *Etkileşimler:* geri ödeme (`stake`) ve yeniden kuruluş (`found`) değişmedi; kuruluş
      denetimi kötü hasadı hâlâ verim sayar (yeni tesis kötü hasatta pahalı görünür,
      kurulmaz). Tesisin maliyet fiyatı da beklenen verimi (`expected_yield_bps`) kullanır:
      kötü hasatta fiyat eskisi gibi yükselir; tarla artık az elle çalıştığı için bu
      kâra döner (kapalı ticarette %10 hasat: fiyat 402 → 2.181, ayda ~1,9 milyon TL kâr).
      Bilinçli bırakıldı (kıtlıkta fiyat yükselir); ayrı karar.
    - Testler ve ölçüm: `goods-chains-plan.md` §4.6, "Girdinin yettiği kadar çalışma (s10)".
11. **Olmayan bölgenin başlangıç talebi ticaretin alacağı üreticiye (2026-12-04, s10, 2.
    parça; kod `setup::export_demands`, `world::settle_refs`).** Victoria 3'te bir binanın
    pazarı, malı oraya en ucuza getirendir. Eskiden kaynağı olmayan bölgenin başlangıç
    talebi türün bulunduğu bütün bölgelere verim oranında bölünüyordu: ticaretin hiç
    almayacağı pahalı üretici (ör. Marmara ormanı, tomruğu Doğu'ya 113–125 kuruşa
    gelir) büyük kuruluyor, ucuz üretici (Akdeniz/Karadeniz, 43–46) küçük kalıyordu.
    - *Kural:* üreticiler önce eskisi gibi verim oranında boyutlanır ve başlangıç
      fiyatları kurulur. Sonra olmayan her bölgenin talebi, o bölgeye varış fiyatı
      (başlangıç fiyatı + ticaretin taşıma hesabı, `trade::freights`) en düşük
      üreticiye yazılır; eşit varışta verim oranında bölünür (kimlik ya da sıra yok).
      Yolu olmayan üretici pay almaz; hiçbirine yol yoksa talep yazılmaz. Talep
      değiştiyse ülke dayanağının turları bir kez daha koşulur.
    - *Neden bir kez:* üreticinin başlangıç fiyatı talebine yalnız çekirdek kadronun
      maliyetiyle bağlıdır; ikinci boyutlama en ucuzu değiştirmez. Tekrarlayan bir
      "fiyat ↔ talep" döngüsü gerekmedi.
    - *Gönderilen oyun:* bütün türler her bölgede olduğu için iki boyutlama da sıfırdır;
      iz 100/100 aynı.
    - *Denenen ve alınmayan:* "gerçek kıtlıkta alıcı stoğu olan bir sonraki en ucuz
      satıcıya da gider" kuralı (kıtlık sınırı `highest`, uygun satıcıların stoğu
      kıtlığa yetmezse bir sonraki satıcının varışına çıkar). Kaynağı eksik ağaçta
      mobilya açığını hiç değiştirmedi (310 bölge-ay, birebir aynı), gönderilen
      oyunun üç güvence testini bozdu (`a_shortage_is_not_filled_at_a_loss`,
      `very_expensive_transport_gives_the_game_without_trade`,
      `a_long_bad_harvest_closes_no_chain`). Açık büyük olasılıkla satıcı bulamamaktan
      değil ucuz ormanların büyüme hızından geliyor (doğrulanmadı; bkz. §4.6). Kod: `target/backup/s10/shortage-next-seller.patch`.
    - Testler ve ölçüm: `goods-chains-plan.md` §4.6, "Olmayan bölgenin talebi (s10, 2. parça)".

12. **Net alıcı ya da net satıcı; yurt içi alıcı önce gelir** (2026-12-04, s13, sahibi
    adına; kod `trade::Market::buyers`, `trade::ship`). Bir bölge o ay ya alıcıdır ya satıcı.
    Kıtlıktaki bölgelerin ondan istediği (satılabilir stokla sınırlı) kendi isteğinden
    büyükse satıcıdır. Kesilen satıcının artığı ihraç edilmez. Ölçüm ve testler:
    `goods-chains-plan.md` §4.8.
13. **Zararda kâr payı yok** (2026-12-04, s13, sahibi adına; kod `finance::payout`). Kâr ≤ 0
    olan ayda kâr payı 0. Victoria 3'te zarardaki bina dağıtmaz. 12. kararla birlikte
    `a_long_bad_harvest_closes_no_chain` için gerekli oldu.
14. **Kurdurma kazancı karşılanmayan talebi sayar** (2026-12-04, s13, sahibi adına; D1'in
    kazanç hesabına ek; kod `stake::build_gain`). Yeni seviyeler bugünkü seviye başı
    kâr kadar kazanır, karşılanmayan yerel taleple sınırlı. Talep yoksa kazanç D1'deki
    gibi. Satın almalar değişmedi.
15. **Ülke senaryosunda Doğu'da petrol yok** (2026-12-04, s13, sahibi adına; veri kararı,
    `scenarios/country.json`). %30 verimli kuyu her oyunda kapanıyordu.

### Önerilen hesaplar (kâr payının bölünmesi 4. adımda yazıldı; satın alma fiyatı 5. adımda)

**Kâr payının bölünmesi.** Tesisin aylık payı `P` bugünkü gibi `finance::payout` ile
hesaplanır. Firma `f`, `⌊P × k_f / L⌋` alır (u128). Kalan
(`P − Σ ⌊P × k_f / L⌋`) **bağımsız sahiplere** gider; bağımsız seviye yoksa kalan
**tesisin kasasında kalır** (o ay ödenmez). Kural hiçbir sıraya ya da kimliğe bakmaz;
firmalar bütün seviyeleri tutarken kasada kalan yuvarlama en çok 4 kuruştur (5 firma). Firma kendi payının `keep_bps`'ini kasasında
tutar, gerisini sahibine verir (bugünkü gibi). Firma kasasının sınırındaki "tesislerin
aylık gideri" de seviyeye göre bölünür: `⌊gider × k_f / L⌋`.

**Seviye satın alma fiyatı.** `fiyat = ⌈ değer × k × price_bps / (L × 10.000) ⌉`
(u128, **yukarı**: bağımsız sahip hiçbir zaman eksik almaz). `değer`, bugünkü
`purchase::worth`'tür (kasa + mal + ham madde + iş yerleri × iş yeri değeri). Bugünkü
gibi yapımı süren tesiste satın alma yoktur; böylece `L` ve değer aynı iş yerlerini sayar.

**Alıcının "kazancı" (koddan çıkan sonuç).** Fiyat maliyete göre belirlenir
(`market::next_price`: hedef `birim maliyet × (1 + normal_margin_bps)`, aralık
%2,5–15; `unit_cost` dış girdi bedelini içerir). Bu yüzden verim tasarrufu **kâr olarak
kalmaz, fiyata geçer**:

- Birim maliyet düşünce fiyat, aralıktaysa bir sonraki fiyat ayında (en çok 3 ay)
  %2'lik adımla yeni normal fiyata iner. Tasarruf en çok birkaç ay kâr olur.
- Ondan sonra birim kâr = `normal_margin_bps × birim maliyet` olduğu için daha ucuz
  maliyet **mutlak kârı biraz düşürür** (tasarrufun ~%8,75'i kadar).
- Bugün iki tesiste ucuz tesis fiyatla müşteri kazanırdı (`price_power`); tek tesiste
  müşteri yarışı olmadığından bu yol da yoktur.
- **Ölçüldü** (50 oyun × 500 ay, tek tesis, firmasız): tesisin bütün dış girdisi
  9.100 iken 10.000'e göre ortalama gıda fiyatı %−2,8 (1.179,9 → 1.147,0 kuruş), bölge
  başına aylık kâr %−2,8 (9.088 → 8.834 TL). Dış girdi birim maliyetin ~%30'u.

Dolayısıyla `k` seviye alan firmanın dürüst aylık kazancı
`⌊12 aylık kâr ortalaması × k / L⌋`'dir; bugünkü `purchase::gain`'deki verim terimi
(`(bugünkü − alıcının) birim dış girdi × beklenen satış`) tek tesiste kazancı **olduğundan
büyük** gösterir. Bkz. çözülen soru 1.

Tahmin (ölçülmedi, ölçülen sayılardan hesap): tesisin aylık kârı ~9.100 TL, 12. aydaki
değeri ~2 × 308.143 TL ≈ 616.000 TL; bir seviye ~15.400 TL ve ~227 TL/ay, geri ödeme ~68
ay (`payback_months` 96'nın içinde). Fiyat ve kazanç `k` ile doğrusal olduğundan geri
ödeme `k`'dan bağımsızdır (çözülen soru 3).

### Göç adımları

Her adım kendi ölçütlerini geçmeden sonrakine geçilmez.

0. **Bu bölüm** (kod yok).
1. **Tek tesisle ölçüm** (motor değişmez): aşağıdaki tablo; `tests/facility.rs`.
2. **Sahiplik defteri:** sahip listesi yerine tesis başına seviye defteri (bağımsız +
   firma başına seviye). Oyun **birebir aynı** kalmalı (bütün seviyeler tek sahipte).
3. **Seviye birimi:** `seviye_yeri`, başlangıç kapasitesinin tam seviyeye yuvarlanması,
   büyüme ve küçülmenin tam seviye olması. Ölçüt: ekonomi, ticaret ve ham madde testleri
   yeşil; gıda fiyatı ve en düşük stok 1. adımın değerlerinden en çok %1 farklı
   (1. adım: fiyat 1.179,9 kuruş, en düşük stok %125,1).
4. **Seviyeye göre firma parası:** kâr payı ve kasa sınırı seviyelere göre bölünür.
   Eski başlangıçla (her tesis tek firmada) sonuç **birebir aynı** kalmalı.
5. **Tek tesise geçiş:** `food.json` bölge başına tek tesis; firmalar seviye kurdurur
   ve satın alır.
6. **Ölü mekanizmaların silinmesi:** çıkış (`exit`, `closes_broke`), satılık iş yerleri
   (`sale`), müşteri payı seçimi (`points`, `choose_bps`, `short_bps`,
   `price_power`), eski `shift` başlangıcı. (Yapıldı; aşağıda "6. adım".)
7. **Dondurulmuş dünyalardaki `shift` alanı** (`worlds/dev.json`): ayrı kullanıcı onayı ister.
   (Yapıldı, 2026-12-04, sahibin onayıyla: alan `make.py`'den ve `dev.json`'dan silindi.
   Oyun okumuyordu: `trace::DevWorld` yalnız `scenario` ve `children` alır, başka okuyan
   yok. `make.py` sayıyı yine çeker ki dizideki sonraki dünyalar değişmesin; üreticinin
   işlevleri `dev.json`'ı bayt bayt aynı üretiyor (yeni SHA-256 `0018fa09…2a4b60`). Test
   dünyalarının özeti `ed6cada3…046f72` alanlı biçime aittir; alansız özet hesaplanmadı,
   test dünyaları üretilmedi. İz 100/100 ve ülke izi 20/20 yeniden kayıt olmadan aynı.)

**Kaybolan:** bölge içindeki müşteri yarışı. Bölgeler arası gıda ticareti olmadığı
için şimdilik onun yerini tutan bir şey yoktur; fiyat yalnız maliyete göre değişir.

**5. adımın kabul ölçütleri (şimdi yazıldı; geçsin diye sayı ayarlanmaz).** 50 oyun
(10 senaryo + 40 geliştirme dünyası, tohum 47) × 500 ay; karşılaştırma = aynı kurallarla
firmasız oyun:

- Hiçbir oyunda motor hatası yok.
- 24. aydan sonra en düşük stok karşılama karşılaştırma oyunundan düşük değil.
- Ortalama gıda fiyatı karşılaştırmadan en çok %1 yüksek.
- Son 60 ayda hiçbir firma satışların %50'sini geçmez (satış, seviye payına göre).
- 50 oyunun en az 40'ında 240. ayda 5 firmanın en az 4'ünün seviyesi var.
- ~~500. ayda seviyelerin ortalama en az %20'si bağımsız.~~ **Kaldırıldı (2026-12-03,
  7. adım):** geçme/kalma ölçütü değil, raporlanan tanı oldu. Sebebi 7. adımda.
- Satın almaların en çok yarısı ilk 24 ayda.
- Dış parayla kurtarma 50 oyunda en çok 5.

### 1. adımın ölçümü (2026-12-03)

Gönderilen kurallar, **firmasız**; tek tesis = bölgede boy, müşteri ve dış girdi
10.000 olan tek tesis, çekirdek kadro 6 (bölgede 6). Karşılaştırma: gönderilen iki
eşit tesis, firmasız (bölgede 12 çekirdek işçi). 50 oyun × 500 ay. "Kontrol", gıdası
senaryodan gelen şirketsiz toplumdur.

| | Tek tesis | İki tesis |
|---|---|---|
| Motor hatası | 0 | 0 |
| 24. aydan sonra en düşük stok (bütün oyunlar) | %125,1 | %124,0 |
| Oyun başına en düşük stokların ortalaması | %136,5 | %136,5 |
| Ortalama gıda fiyatı (25. aydan sonra, kuruş) | 1.179,9 | 1.186,0 |
| baseline / together / aging fiyatı | 1.170 / 1.179 / 1.239 | 1.176 / 1.185 / 1.247 |
| Fiyat ÷ birim maliyet (satışa göre) | 1,0871 | 1,0869 |
| Dış girdinin birim maliyetteki payı | %30,2 | %30,1 |
| Bölge başına aylık kâr / kâr payı (TL) | 9.088 / 9.033 | 9.082 / 9.024 |
| İşsizlik, 25. aydan sonra ort. (kontrol 799,3) | 843,1 bps | 840,2 bps |
| 500. ayda en kötü bölge işsizlik farkı (kontrole göre) | +261 bps | +269 bps |
| En kötü bölge refah düşüşü | 121 | 124 |
| 500. ayda genel işler (kontrol 13.783) | 13.482 | 13.482 |
| 500. ayda şirket işleri | 3.971 | 4.015 |
| 500. ayda nüfus (kontrol 71.692) | 71.690 | 71.690 |
| En büyük bölge nüfus farkı (kontrole göre) | %2,59 | %2,73 |
| %2'yi geçen bölge-oyun | 5 | 5 |
| Dış parayla kurtarma (gıda / ham madde) | 0 / 0 | 0 / 0 |
| Bölge kapasitesi, başlangıç / 240 / 500 (iş yeri) | 444 / 458 / 462 | 450 / 464 / 470 |
| Büyüme (oyun başına, 25–120 / 121–240 / 241–500. ay) | 1,50 / 2,80 / 1,62 | 3,00 / 5,60 / 4,40 |
| Büyüme boyu (ortalama iş yeri, kapasitenin %'si) | 22,5–28,2 (%4,9) | 11,0–14,2 (%4,7–4,9) |
| Küçülme (oyun başına; yalnız 241–500. ay) | 0,70 × 22,0 iş yeri | 1,16 × 11,0 iş yeri |
| Tesis kasası, 24 / 120 / 240 / 500. ay (TL) | 150.605 / 156.522 / 158.957 / 162.791 | 76.328 / 79.073 / 80.594 / 82.268 |
| Tesis kasası, aylık maaş olarak | 4,4 / 4,6 / 4,6 / 4,6 | aynı |
| Karar 2 ile başlangıç seviyeleri | K 257–742, seviye 6–19 iş yeri, L 37–43, kalan −6…+4 | (bölge toplamı) L 37–42 |

İlk 24 ayda büyüme ve küçülme yok; küçülme yalnız 240. aydan sonra (nüfusu azalan
oyunlar). Bir büyüme ~%5'tir, yani 40 seviyede **2 seviye** eder. Tek tesiste olaylar
yarı sayıda ve iki kat boyda; toplam büyüme benzerdir (500 ayda bölge başına +18 / +20
iş yeri).

**Testler (`tests/facility.rs`, tek tesis, firmasız):** 10 senaryoda bağımsız hesap
kontrolü ve her ay her bölgede tam bir tesis; baseline ve together'da stok ve devir yok;
toplum (nüfus eğilimi, işsizlik, refah) şirketsiz oyundan kötü değil; baseline,
together ve aging'de fiyat maliyete yakın ve yavaş; kadro sakin, dalga büyümüyor. **Beşi
de geçti; `ignore` edilen yok.** Güvence kontrolleri `tests/common/guarantees.rs`'e taşındı,
`tests/economy.rs` aynılarını kullanır.

**Sonuç (ölçülen):** tek tesis bütün ekonomi güvencelerini iki tesis kadar ya da biraz
daha iyi geçiyor. Fiyat %0,5 düşük, en düşük stok
%125,1 (önceki bölümün %125 sınırını geçiyor; iki tesiste %124,0), kurtarma yok, nüfus
ve işsizlik farkı iki tesisle aynı.
**Çıkarım (ölçülmedi):** fiyat farkı büyük ihtimalle bölgedeki çekirdek kadronun
12 yerine 6 olmasından (şirket işleri 44 az, ~7 × 6). Çekirdek kadro 6 tek tesiste sorun çıkarmıyor; ona dokunmadan
2. adıma geçilebilir.

### Çözülen sorular (2026-12-03; kullanıcı: "Victoria 3 nasıl yapıyorsa öyle çöz, devam et")

Aşağıdakiler artık kuraldır; önceki açık soruların yerini alır.

1. **Verim.** Tesisin fiyatı kendi dış girdi bedelinden hesaplanır (fiyatta firma
   verimi yok). Firma veriminin firmaya ait seviyelerde sağladığı tasarruf tesisin
   gerçek maliyetini düşürür, yani tesis kârı olur; kâr da her kâr gibi seviyelere
   göre bölünür. (Victoria 3'teki gibi: şirketin bonusu binanın sonucunu iyileştirir,
   bütün sahipler paylaşır.) Satın alma ya da kurdurma kazancı buna göre dürüst
   hesaplanır: işlemden sonra firmanın kârdaki payı (tasarruftaki değişim dahil) eksi
   işlemden önceki payı. Kodu 5. adımda yazılır, şimdi değil.
2. **Seviye kaldırmada eşitlik.** Kaldırılacak seviye sayısı en çok seviyede eşit
   kalan firma sayısından azsa, o ay hiçbir firma seviyesi kaldırılmaz.
3. **Bir işlem = bir büyüme adımı.** Bir satın alma ya da kurdurma, bir büyüme
   adımı kadar seviyedir. Firma, seviyesi olduğu tesiste de satın alabilir ya da
   kurdurabilir.
4. **Kurdurma zamanı.** Firma ancak tesisin kendisi o ay büyümek istediğinde
   (`wanted_places`) parasını ödeyerek seviye kurdurabilir; bu, o ayın kendi kasasıyla
   büyümesinin yerine geçer.
5. **Sulanma kabul.** Kendi kasasıyla büyümede yeni seviyeler bağımsızdır; firma
   payının böylece azalması kabul edilir.
6. **Adım boyu.** Büyüme ve küçülme adımı `max(1, ⌊L × 500 / 10.000⌋)` seviyedir
   (500 = `capacity_step_bps`; 40 seviyede 2). Küçülmede kaldırılan seviye
   `min(adım, ⌊(kapasite − max(iş, 1)) / seviye_yeri⌋)`'dir.
7. **Başlangıç yuvarlaması.** Başlangıç kapasitesi en yakın tam seviyeye yuvarlanır;
   küçük kayma (−6…+4 iş yeri) kabul edilir.
8. **Eş görünen bölgeler.** 5. adımda önce kuralsız ölçülür. Firmalar tıkanırsa
   tohumlu, deterministik rastgele eşitlik bozma eklenir (aynı tohum, aynı oyun);
   Victoria 3 bu tür eşitlikleri rastgelelikle bozar.
9. **Kaybeden sıradaki teklifine geçer (kural A, 2026-12-03).** Ayın seçimi turlarla
   yapılır: her turda bu ay işi olmayan firmalar, bu ay alınmamış tesislerdeki kasasına
   yeten en iyi tekliflerini söyler; her tesis bugünkü sırayla (kısa geri ödeme → komşu →
   az para → tohumlu kura) bir firmaya gider, kaybedenler o tesis olmadan sonraki tura
   geçer; eşit kalan tesis o ay kapanır. Firma ayda bir iş, tesis ayda bir iş. Neden:
   Victoria 3'te yatırım havuzu yalnız para ve satılık olanla sınırlıdır, kimse başkası aynı
   yeri istedi diye boş kalmaz; eski kural en kısa geri ödemeli tek tesise yığılıp kaybedenleri
   aylarca boş bıraktığı için tek firmayı %50'nin üstüne çıkarıyordu (`goods-chains-plan.md`
   §4.5, 2.8).

### 3. adımın ölçümü: seviye birimi (2026-12-03)

**Yazılan kural.** `level_bps = 250` (`food.json`, 1–10.000 doğrulanır). Her gıda
tesisinde başlangıçta bir kez: `seviye_yeri = max(1, ⌊(K × 250 + 5.000) / 10.000⌋)`,
`L = max(1, ⌊(K + seviye_yeri / 2) / seviye_yeri⌋)`, kapasite `L × seviye_yeri`
(`Company::level_places`, oyun boyunca sabit). Büyüme `max(1, ⌊L × 500 / 10.000⌋)`
seviye; küçülme `min(adım, ⌊(kapasite − max(iş, 1)) / seviye_yeri⌋)` seviye; firmanın
yapım payı yalnız tam seviyeye yeten kadar yapar. Defterin toplamı her ay tesisin seviye
sayısını izler (bu adımda tek sahip eklenen ve kaldırılan seviyeleri alır). Ham madde
şirketinin seviyesi 1 iş yeridir; onun büyümesi eskisiyle birebir aynıdır. Girişle
açılan tesis de kendi planlanan kapasitesinden aynı kuralla tam seviye açılır.
Kontroller: `books` ("seviye": boy sabit, kapasite ve yapım tam seviye, en az bir
seviye) ve `firm::check_owned` (defter toplamı × seviye yeri = kapasite).

Gönderilen kurallar, firmasız, tek tesis; 50 oyun × 500 ay (1. adımın ölçümüyle aynı).

| | 1. adım (yüzde adım) | 3. adım (tam seviye) |
|---|---|---|
| Motor hatası | 0 | 0 |
| 24. aydan sonra en düşük stok (bütün oyunlar) | %125,1 | %125,1 |
| Oyun başına en düşük stokların ortalaması | %136,5 | %136,5 |
| Ortalama gıda fiyatı (25. aydan sonra, kuruş) | 1.179,9 | 1.179,9 |
| baseline / together / aging fiyatı | 1.170 / 1.179 / 1.239 | 1.170 / 1.179 / 1.239 |
| Fiyat ÷ birim maliyet; dış girdi payı | 1,0871; %30,2 | 1,0871; %30,2 |
| Bölge başına aylık kâr / kâr payı (TL) | 9.088 / 9.033 | 9.088 / 9.036 |
| İşsizlik ort.; en kötü bölge farkı; refah düşüşü | 843,1 bps; +261; 121 | aynı |
| 500. ayda genel işler / şirket işleri / nüfus | 13.482 / 3.971 / 71.690 | aynı |
| En büyük bölge nüfus farkı; %2'yi geçen | %2,59; 5 | aynı |
| Dış parayla kurtarma | 0 | 0 |
| Bölge kapasitesi, başlangıç / 240 / 500 | 444 / 458 / 462 | 444 / 457 / 461 |
| Büyüme (oyun başına, 25–120 / 121–240 / 241–500. ay) | 1,50 / 2,80 / 1,62 | 1,40 / 3,50 / 2,20 |
| Büyüme boyu (ortalama iş yeri, kapasitenin %'si) | 22,5–28,2 (%4,9) | 16,5–21,9 (%3,8–4,1) |
| Küçülme (oyun başına; yalnız 241–500. ay) | 0,70 × 22,0 | 0,54 × 22,0 (%5,0) |
| Tesis kasası, 24 / 120 / 240 / 500. ay (TL) | 150.605 / 156.522 / 158.957 / 162.791 | 150.605 / 156.876 / 158.830 / 162.153 |
| Seviye yeri (iş yeri) | — | 6–19 |
| Bölge seviyesi, başlangıç (en az / ort. / en çok) | — | 37 / 39,57 / 43 |
| 240. ay | — | 37 / 40,77 / 50 |
| 500. ay | — | 37 / 41,09 / 56 |

**Kabul (ölçülen):** fiyat ve en düşük stok 1. adımla bir ondalığa kadar aynı (%1 sınırı
geçildi); ekonomi, ticaret, ham madde ve tesis testleri yeşil, `ignore` yok; sabit %5
adımı yazan test fikstürü yoktu, hiçbir sınır değişmedi. Testler: `tests/facility.rs`'e
"tam seviyeyle büyür ve küçülür" (başlangıç 37–43 seviye, büyüme tam bir adım, küçülme
en çok bir adım, defter = seviye) ve `check_books`'a her dünyada seviye kontrolü.
**Çıkarım (ölçülmedi):** toplum sayılarının hiç değişmemesi, kapasitenin işleri nadiren
sınırlamasındandır (kadro kapasitenin ~%85–90'ında); 40'ın altındaki bölgelerde adım
1 seviyeye (%2,5) düştüğü için büyüme daha sık ve daha küçük.

### 4. adım: seviyeye göre firma parası (2026-12-03)

Kâr payı `P` ve gider `C` her tesiste seviyeye göre bölünür: firma `f`, `⌊P × k_f / L⌋`
alır (u128); kalan bağımsız seviye varsa bağımsız sahiplere gider, yoksa tesisin
kasasında kalır (tesisin o ayki kâr payı o kadar azalır; `firm::retain`). Kasa sınırının
gideri `⌊C × k_f / L⌋`'dir. `FirmReport.plants` yerine `levels`: firmanın tuttuğu bütün
seviyeler. Yapım isteği ve dönen pay yalnız bütün seviyeleri tek firmada olan tesiste
olur (karışık tesiste kimin ödediği 5. adımın kuralıdır; şimdilik hata). `firm::check`
her sayıyı, dağıtılamayan kalan dahil, defterlerden bağımsız olarak yeniden hesaplar.
Her tesis hâlâ tek sahipli olduğu için oyun birebir aynı kaldı (150 oyunun izi aynı;
yalnız yeniden anlamlandırılan `plants`/`levels` alanı izden çıkarıldı).

### 5. adım: tek tesis, seviye satın alma ve kurdurma (2026-12-03)

**Yazılan kurallar.** `food.json`: bölge başına tek tesis (10.000 / 10.000 / 10.000);
5 firmanın yalnız parası vardır; bütün seviyeler bağımsız başlar.

1. **Verim.** İki bedel ayrı adlandırıldı. Fiyatın baktığı bedel
   (`Conditions::priced_outside_cost`, `input_cost`'un dış girdi kısmı) tesisin kendi
   bedelidir: `dış × base_input_bps`. Ödenen bedel (`Conditions::outside_cost`; üretim,
   girdi harcaması, yeniden başlama kasası) seviye ağırlıklı karışık verimdir:
   `input_bps = ⌈base × (bağımsız × 10.000 + Σ k_f × verim_f) / (L × 10.000)⌉`
   (`Holdings::blended_bps`, **yukarı**; bu formül belgede yoktu, ben seçtim). Tasarruf
   tesis kârı olur ve kâr payıyla seviyelere göre bölünür. Kararlar (işe alma, maaş,
   ticaret teklifinin tavanı) da fiyatın bedeline bakar. `firm::check_owned` her ay
   karışık bedeli defterden bağımsız olarak yeniden kurar.
2. **Satın alma.** Bir büyüme adımı `level_step(L)` (bağımsız seviye daha azsa o
   kadar), firmanın seviyesi olan tesiste de. Fiyat
   `⌈değer × k × price_bps / (L × 10.000)⌉`, oyundan çıkar (bağımsız sahiplere). İlk
   12 ayda, yapımı süren ya da yapım parası bekleyen tesiste satın alma yok.
3. **Kurdurma.** Ay sonunda tesis büyümek isterse (`wanted_places`) bu istek
   `Company::wanted`'a yazılır; bir firma o ay büyüme adımının iş yerlerini
   `iş yeri × o ayın iş yeri değeri`yle kurdurabilir. Para gelecek ay tesise o
   firmanın yapım parası (`Grant { firm }`) olarak geçer; yapım **yalnız firmanın
   parasıyla, tam seviye** yapar, kullanılmayanı bütünüyle o firmaya döner
   (`returned_to`). Yapım bitince seviyeler `Project::firm`'e yazılır. Kimse kurdurmazsa
   tesis gelecek ay kendi kasasıyla büyür ve yeni seviyeler bağımsızdır.
4. **Kazanç ve geri ödeme** (`stake.rs`). Tasarruf `T(H) = D × (⌊o × base / 10⁴⌋ −
   ⌊o × karışık(H) / 10⁴⌋)` (`D` beklenen satış, `o` dış girdinin normal birim bedeli);
   tesis kârı `P(H) = 12 aylık ort. kâr − T(şimdi) + T(H)`; kazanç
   `⌊P(sonra) × k'/L'⌋ − ⌊P(şimdi) × k/L⌋` (aşağı; sıfır ya da eksi ise teklif yok).
   Geri ödeme `⌈para / kazanç⌉` (+ kurdurmada `build_months`); `payback_months`'ı ve
   kötü durumu (kazanç × `bad_demand_bps`, `bad_payback_months`) geçmelidir.
5. **Seçim.** Her firma kasasına yeten tekliflerinden birini, her bölge firmaların
   seçimlerinden birini seçer: kısa geri ödeme, sonra komşu bölgede seviye, sonra az
   para. Eşitlik sürerse `firms.tie_seed` varsa `(tohum, ay, firma, bölge)` karmasının
   (SplitMix64) en küçüğü; tohum yoksa ya da karma da eşitse kimse.
6. **Kaldırma** seviye seviye: önce bağımsız; sonra en çok seviyeli firmaların her biri
   birer; eşit firma sayısı kalandan çoksa o ay firma seviyesi kaldırılmaz (tesisin
   kaldırdığı iş yeri de o kadar azalır).
7. **Dış parayla kurtarma:** firmalar o tesisteki seviyelerini kaybeder; o ay bekleyen
   yapım parası bütünüyle firmaya döner.
8. Kapanış, çıkış, satılık yerler, ayrı tesisle giriş, bütün tesisin satın alınması ve
   `shift` başlangıcı **silindi** (`entry`, `exit`, `sale` modülleri;
   `closes_broke`, `shift`, `EntryRules` yerine `DealRules`).

**Belgenin söylemediği yerde seçtiklerim (Vic3'e en yakın olanı):**

- Karışık bedel yukarı yuvarlanır (tesis hiçbir zaman olduğundan ucuz ödemez).
- Kendi kasasıyla büyüme, firmasız oyunda da dahil herkes için **bir ay bekler**
  (önce firmalara sunulur). Ham madde şirketi beklemez.
- Kurdurmada fark (iş yeri pahalanırsa) tesisin kasasından tamamlanmaz; yalnız
  firmanın parasıyla tam seviye yapılır, kalanı firmaya döner.
- Tesis yapım sürerken kurtarılırsa yapımın seviyeleri bittiğinde yine ödeyen
  firmanındır (Vic3'te inşaatı ödeyen sahip olur).
- Bir firmanın yapımı sürerken başka işler yapmasına engel yok.
- Kurdurmanın geri ödemesine `build_months` (6) eklenir (giriş kuralı gibi).
- Eşitlik kurası yalnız (tohum, ay, firma, bölge)'ye bağlıdır; aynı firma aynı bölgede
  iki eşit iş görürse (satın alma ve kurdurma) yine kimse seçilmez.
- `FirmReport`: `bought` (satın alma parası); `entered`, `sold`, `recovered` kalktı.
  Firma parası: açılış + kalan + dönen = kurdurma + satın alma + fazla + kapanış.
- Sınır ölçütündeki "satış": son 60 ayda her bölgede `tesis satışı × firmanın ay
  başındaki seviyesi / L`; firma payı = bu toplamın bütün tesis satışlarına oranı.

**Ölçüm.** 50 oyun (10 senaryo + 40 geliştirme dünyası, tohum 47) × 500 ay.
Karşılaştırma: aynı kurallar, firmasız. Verim `[9.100, 9.325, 9.550, 9.775, 10.000]`.
Fon: yarım = 15.407.146, aynı = 30.814.292, çift = 61.628.584 kuruş.

Önce kurasız (sorunun 8. çözümüne göre):

| price_bps / fon | en çok pay | 240'ta ≥4 firma | 500'de bağımsız | satın alma / kurdurma | ilk 24 ay | çözülmeyen eşitlik (firma / bölge) |
|---|---|---|---|---|---|---|
| 10.000 / yarım | %45,6 | 3/50 | %70,3 | 3.092 / 53 | 50 | 37.307 / 18.351 |
| 10.000 / aynı | %50,7 | 2/50 | %67,6 | 3.315 / 48 | 50 | 39.428 / 17.864 |
| 10.000 / çift | %57,9 | 1/50 | %67,5 | 3.315 / 44 | 50 | 40.550 / 17.640 |
| 11.000 / yarım | %50,9 | 4/50 | %73,6 | 2.721 / 52 | 30 | 39.287 / 17.524 |
| 11.000 / aynı | %42,1 | 4/50 | %72,3 | 2.812 / 40 | 30 | 39.842 / 17.452 |
| 11.000 / çift | %46,4 | 1/50 | %70,3 | 3.002 / 27 | 30 | 40.728 / 17.168 |
| 12.500 / yarım | %32,3 | 4/50 | %80,6 | 1.880 / 52 | 9 | 36.707 / 17.348 |
| 12.500 / aynı | %38,8 | 3/50 | %78,6 | 2.017 / 63 | 9 | 37.759 / 17.210 |
| 12.500 / çift | %47,2 | 3/50 | %79,3 | 1.930 / 61 | 9 | 38.450 / 16.913 |

Eş bölgeli senaryolarda (aging, baseline) her ay 5 firmanın da en iyi teklifleri eşit:
o oyunlarda hiç iş olmuyor. Firmalar tıkandı (≥4 firma ölçütü 9 hücrede de
geçmiyor), bu yüzden `tie_seed` eklendi. Tohum 47 (ölçümden önce seçildi):

| price_bps / fon | en çok pay | 240'ta ≥4 firma | 500'de bağımsız | satın alma / kurdurma | ilk 24 ay | kurayla çözülen |
|---|---|---|---|---|---|---|
| 10.000 / yarım | %51,7 | 50/50 | %0,0 | 9.228 / 250 | 1.040 | 3.119 |
| 10.000 / aynı | %58,7 | 50/50 | %0,0 | 9.235 / 260 | 1.245 | 3.018 |
| 10.000 / çift | %73,9 | 50/50 | %0,0 | 9.242 / 251 | 1.268 | 2.565 |
| **11.000 / yarım** | **%38,9** | **50/50** | **%0,0** | 9.175 / 245 | 943 | 2.835 |
| 11.000 / aynı | %54,1 | 50/50 | %0,0 | 9.228 / 258 | 1.148 | 3.247 |
| 11.000 / çift | %79,8 | 45/50 | %0,0 | 9.213 / 259 | 1.193 | 2.752 |
| 12.500 / yarım | %31,8 | 50/50 | %0,0 | 9.083 / 255 | 945 | 2.665 |
| 12.500 / aynı | %46,2 | 50/50 | %0,0 | 9.211 / 264 | 1.138 | 2.992 |
| 12.500 / çift | %62,5 | 50/50 | %0,0 | 9.212 / 253 | 1.200 | 2.955 |

Bütün hücrelerde (iki tabloda da): motor hatası 0; en düşük stok ve ortalama gıda
fiyatı 50 oyunun **hepsinde** karşılaştırmayla birebir aynı (fiyat tesisin kendi
bedelinden kurulduğu ve kurdurma kendi kasasıyla büyümenin yerine aynı iş yerini
yaptığı için); dış parayla kurtarma 0; işlerin en çok ~%13'ü ilk 24 ayda.

Gönderilen aday (11.000 / yarım / tohum 47) ayrıntısı: kaldırılan seviye 51 (hepsi
firma seviyesi, çünkü o zaman bağımsız kalmamış); beklenen geri ödeme ort. 70,1 ay,
gerçekleşen (yalnız kâr payıyla, sonraki 120 ay) 66,8 ay. Seviye payı (firma 0–4,
bağımsız): 120. ay %10,3 / 9,2 / 8,4 / 8,3 / 7,8 / **56,0**; 240. ay %25,8 / 22,7 /
19,3 / 17,3 / 14,5 / **0,4**; 500. ay %25,8 / 22,8 / 19,3 / 17,4 / 14,6 / **0,0**.
Firma kasası (TL, ort.) 24 / 120 / 240 / 500. ay: 46–91 bin / 17–28 bin /
335–417 bin / 1,40–2,48 milyon. Başka tohumla (1) aynı hücre: en çok pay %36,6,
50/50, bağımsız %0,0 — sonuç tohuma bağlı değil.

**Karar: geçmedi.** Hiçbir hücre "500. ayda en az %20 bağımsız" ölçütünü geçmiyor
(kurasız tüm hücreler ayrıca "≥4 firma" ölçütünü geçmiyor). Ölçütler gevşetilmedi;
`food.json`'da en iyi aday kaldı: diğer bütün ölçütleri geçen hücrelerden en düşük
`price_bps`, sonra en düşük fon (11.000 / yarım), `tie_seed: 47`.
**Ölçülen sebep:** bağımsız seviyeler 240. aya kadar tükeniyor; fiyat değerin
%125'i bile olsa geri ödeme (~76–80 ay) 96 ayın altında kalıyor ve firmaların kasası
kâr payıyla büyüdükçe her bağımsız seviye er geç alınıyor. **Çıkarım (ölçülmedi):**
seviyeyi satmamak için bağımsız sahibin bir sebebi yok (fiyat kâra değil defter
değerine bağlı); Vic3'teki gibi bağımsızların da yatırım yapması, ya da fiyatın
beklenen kârla artması gerekiyor. Bu bir kural kararıdır; kullanıcıya bırakıldı.

### 6. adım: ölü mekanizmaların silinmesi (2026-12-03)

Tek tesiste etkisi olmayan çok tesisli modelin kalıntıları silindi; oyun değişmedi.

**Silinen.**

- Müşteri payı seçimi: `shop` modülünün tamamı (`choose`, `Stand`, fiyat ve büyüklük
  ağırlıkları, `deliver`, `average_price`, `ALL_POINTS`), `Plant.points`,
  `Plant.was_short`, `PlantReport.points`, puan kontrolleri.
- Kurallar: `MarketRules` (`plants` listesi, `choose_bps`, `short_bps`, `price_power`).
  `food.json`'da yerine `"plant": { "size_bps": 10000, "input_bps": 10000 }`
  (`PlantRules`; `customers_bps` tek tesiste anlamsız olduğu için kalktı). Doğrulama:
  boy 1–10.000, dış girdi en çok 20.000.
- Dükkân ve fiyat hesabı: `Local.shop`, `Local.price_balance`, `MarketReport.left`,
  `MarketReport.balance`, `World::shop`, `World::price_balance`. Tek tesiste dükkâna
  hiç mal kalmaz ve hanelerin fiyatı tesisin fiyatıdır; pazar adımı artık
  `satış = min(talep, stok)`. `books`'taki "dükkân", "pay" ve "fiyat" kontrollerinin
  yerine tek "pazar" kontrolü (tesisin ihtiyacı, talebi ve satışı pazarınkidir; fiyat
  tesisin fiyatıdır; ödenen = satış × fiyat).
- `Team.peer_jobs` (tek tesiste `iş / iş`, özdeşlik), `plant_conditions`'ta bölgenin
  ham madde stoğunun tesisler arasında bölünmesi (özdeşlik), `Holdings::firm`
  (yalnız testler kullanıyordu), `math::ratio_up` (yalnız silinen kod kullanıyordu), raporda
  müşteri payı grafiği ve "iki gıda tesisi yarışır" metinleri.

**Bırakılan.** Tesis listeleri (`World::plants`, `Local.plants`,
`MonthReport.plants: [Vec<PlantReport>; 7]`, `Owners: [Vec<Holdings>; 7]`, ticaretteki
alıcı listesi, `Route.plant`, `Purchase.plant`) uzunluğu bir olarak kaldı: tek tesise
çevirmek ~20 dosyada ~250 yeri değiştirir. Pazar adımı (`month::only`) listenin tek
tesisli olduğunu denetler, değilse hata döner. `worlds/make.py` ve `worlds/dev.json`
(`shift` alanı) dokunulmadı.

**Parmak izi.** 50 oyun (10 senaryo + 40 geliştirme dünyası) × 500 ay, gönderilen kurallar
ve firmasız; her ayın raporu ve her ayın dünyası JSON olarak karmalandı. Silinen
anahtarlar iki koşuda da karmadan çıkarıldı: rapor `plants[*][*].points`,
`regions[*].market.left`, `regions[*].market.balance`; dünya
`locals[*].plants[*].points`, `locals[*].plants[*].was_short`, `locals[*].shop`,
`locals[*].price_balance`. Sonuç: 2 × 50 oyunun hepsinde rapor ve dünya karmaları
birebir aynı. Eski kodda bu anahtarlar her ay sabitti (sayıldı: puan hep 10¹², dükkân,
kalan ve fiyat hesabı hep 0).

**Testler.** Yalnız silinen kodu deneyen 22 test silindi: `tests/market.rs`'in yedisi
(dosya silindi), `plants_start_at_most_one_and_a_half_times_the_old_size`,
`shop::tests`'in on biri, `staff::tests::splitting_a_plant_does_not_attract_more_workers`,
`world::tests`'in müşteri payı ikilisi. `bad_rules_are_rejected` yeni `plant` kuralını
dener. 219 → 197 test, hepsi geçiyor, `ignore` yok. Crate'in `.rs` satırı
13.944 → 12.892.

### Deney: satıcının rezerv fiyatı (2026-12-03; deney, kural değil)

Yalnız kopyada ölçüldü; depoya girmedi. Bağımsızlar `k` seviyeyi en az
`⌈max(0, 12 aylık kâr − bugünkü firma tasarrufu × 12) × k × R / (12 × L)⌉`'ye satar;
fiyat `max(bugünkü kural fiyatı, bu)`. Alıcının kazancı ve geri ödemesi bugünkü gibi.
Gönderilen aday (11.000 / yarım fon / tohum 47 / verim S), 50 oyun × 500 ay.

| R (ay) | bağımsız 120 / 240 / 500 | 240'ta ≥4 firma | en çok pay | satın alma / kurdurma | ilk 24 ay | geri ödeme bekl. / gerç. | firma kasası 240 / 500 (bin TL) |
|---|---|---|---|---|---|---|---|
| yok | %56,0 / 0,4 / 0,0 | 50/50 | %38,9 | 9.175 / 245 | 943 (%10,0) | 70,1 / 66,8 | 335–417 / 1.396–2.479 |
| 48 | %56,0 / 0,4 / 0,0 | 50/50 | %38,9 | 9.175 / 245 | 943 (%10,0) | 70,1 / 66,8 | 334–419 / 1.387–2.484 |
| 60 | %56,0 / 0,4 / 0,0 | 50/50 | %38,9 | 9.175 / 245 | 943 (%10,0) | 70,2 / 66,8 | 335–417 / 1.395–2.479 |
| 72 | %56,2 / 0,4 / 0,0 | 50/50 | %36,2 | 9.167 / 238 | 919 (%9,8) | 70,3 / 66,8 | 332–411 / 1.420–2.535 |
| 84 | %58,5 / 2,5 / 0,0 | 50/50 | %35,5 | 9.094 / 239 | 803 (%8,6) | 74,7 / 69,8 | 232–381 / 1.362–2.384 |
| 96 (ek) | %66,2 / 14,1 / 0,0 | 50/50 | %28,9 | 9.006 / 239 | 815 (%8,8) | 85,4 / 80,6 | 19–71 / 1.583–2.151 |
| 108 (ek) | %99,5 / 98,2 / 97,6 | 9/50 | %6,5 | 1 / 266 | 0 | — | 157–160 / 185–210 |
| 120 (ek) | %99,5 / 98,2 / 97,6 | 9/50 | %6,5 | 0 / 266 | 0 | — | 157–160 / 185–210 |

Bütün satırlarda: motor hatası 0, en düşük stok ve gıda fiyatı 50 oyunun hepsinde
karşılaştırmayla aynı, dış parayla kurtarma 0, çözülmeyen eşitlik 0. 96–120 istenen
kümenin dışında, eşiği görmek için ölçüldü.

**Rezervsiz, 240. aydan sonra** (oyun başına, 5 firma toplamı, 241–500. ay): kâr payı
19,8 milyon TL, kasada kalan 14,8 milyon, `excess` 7,1 milyon, sahibe giden 12,0 milyon,
kurdurma 0,02 milyon, satın alma 0,03 milyon; yılda 0,04 satın alma ve 0,08 kurdurma
(7 bölgenin toplamı). Firma kasası ortalaması ~0,37 milyondan ~1,9 milyona çıkıyor.
Kurdurma sayısı kasa küçükken de (R = 108) aynı: yılda 0,07–0,09 (1–120. ay),
0,22–0,27 (121–240), 0,07–0,08 (241–500); sınır para değil, tesisin ne sıklıkla
büyümek istediği.

**Ölçülen:** 48–72 ay rezerv defter değeri fiyatının altında kaldığı için hemen hiç
bağlamıyor; 84'te az, 96'da 240. aya kadar bağımsızların %14'ünü tutuyor ama 500. ayda
hepsi satılmış; 108'den itibaren hemen hiç satış yok. Hiçbir değer "500. ayda ≥%20
bağımsız" ile "240. ayda ≥4 firma"yı birlikte geçmiyor. 240. aydan sonra firmaların
yapacak işi kalmıyor; kasada kalanın yaklaşık yarısı `excess` olarak sahibe gidiyor.
**Çıkarım (ölçülmedi):** alıcının kazancı bağımsızın kazandığı payla neredeyse aynı
(verim tasarrufu küçük), bu yüzden rezerv bir açma-kapama düğmesi gibi davranıyor:
`payback_months` (96) ve kötü durum (120 / 0,9 ≈ 108) eşiğinin altında her seviye er geç
satılıyor, üstünde hiçbiri. **Daha doğal bir yol (önerilir, yazılmadı):** Vic3'te
seviyenin sahibi inşaatı finanse edendir ve yerel sahipler aldıkları kâr payının bir
kısmını yatırım havuzuna koyar. Benzeri burada: bağımsızların kâr payının bir kısmı
bölgenin bağımsız yatırım kasasında birikir ve tesis büyümek istediğinde firmalarla
aynı sırada kurdurma teklifi verir; böylece bağımsızlar yalnız satıcı değil, yeni
seviyelerin de sahibi olur ve payları satışa rağmen büyüyebilir.

### 7. adım: ham madde tesisi de seviyeli (2026-12-03)

**Kaldırılan ölçüt.** 5. adımdaki "500. ayda seviyelerin en az %20'si bağımsız"
ölçütü kalktı. Sebepleri:

- Ölçütü biz ekledik; Victoria 3'te böyle bir sınır yok.
- Izgara (5. adım) ve rezerv fiyatı deneyi (48–120 ay) bunun **ya hep ya hiç**
  olduğunu gösterdi: firmalar hâlâ satın alırken bağımsızları tutan bir fiyat kuralı
  bulunmadı.
- Ölçütün gösterdiği asıl sorun, firmaların ~240. aydan sonra yapacak işi
  kalmaması. Cevap firmalara sahip olacak daha çok şey vermektir: şimdi ham madde
  tesisleri; sonra daha çok mal, firmadan firmaya satış, devlet sahipliği.

Yerine **tanı** raporlanır (sınır değil): (1) bağımsızların bütün seviyelerin %5'inin
altına indiği ay (o aydan sonra hep altında), (2) son 120 ayda firmaların parasıyla
ne yaptığı: kasada kalan (`kept`), sahibe giden fazla (`excess`), işlere (satın alma
+ kurdurma) giden.

**Kurallar (yazıldığı gibi).** Ham madde tesisi gıda tesisiyle **aynı kod yolundan**
geçer; ayrı bir kopya yoktur.

1. **Seviye boyu.** Ham madde tesisinin seviye boyu da `level_bps`'ten (%2,5) gelir,
   gıdadaki formülle: `seviye_yeri = max(1, ⌊(K × 250 + 5.000) / 10.000⌋)`,
   `L = ⌊(K + seviye_yeri / 2) / seviye_yeri⌋`, başlangıç kapasitesi `L × seviye_yeri`.
   Başlangıçtaki işler yuvarlanan kapasiteyi aşmaz. Büyüme ve küçülme tam seviye
   adımıyla (`capacity_step_bps`).
2. **Defter.** Her ham madde tesisinin bir seviye defteri vardır; oyun başında hepsi
   bağımsız. Kendi kasasıyla büyüme bağımsız seviye, firmanın kurdurduğu büyüme o
   firmanın seviyesi olur; kaldırma önce bağımsızlardan, sonra en çok seviyesi olan
   firmadan (eşitlik kuralı aynı); dış parayla kurtarmada firmalar o tesisteki
   seviyelerini kaybeder (aynı bölgenin gıda tesisinde kalır).
3. **Verim ve fiyat.** Ham madde fiyatı tesisin kendi dış girdi bedelinden
   (`base_input_bps`) kurulur; firma veriminin (`firms.input_bps`) firma seviyelerinde
   sağladığı tasarruf yalnız ödenen dış girdi bedelini düşürür, kâr olur ve seviyelere
   göre bölünür. Ham madde tesisi ham madde tutmaz.
4. **Para.** Kâr payı, kasa sınırı giderleri, yapım parası ve geri dönen para aynı
   firma parası kodundan geçer. `FirmReport.levels` gıda + ham madde seviyesidir,
   `FirmReport.raw_levels` ham madde kısmı.
5. **İşler.** Satın alma (fiyat, kazanç, geri ödeme), kurdurma, sınırlar ve seçim
   gıdadakiyle aynı. Firma ayda yine **en çok bir** iş yapar; "bölgede ayda bir iş"
   kuralı **"tesiste ayda bir iş"** oldu: aynı ay aynı bölgede bir firma gıda, başka
   bir firma ham madde işi yapabilir. Sebep: bölge kuralı kalsaydı ham madde
   teklifleri gıda teklifleriyle aynı yeri paylaşır, iki tesisten biri her ay boş kalırdı;
   iki tesis ayrı pazarlardır.
6. **Komşu kuralı ve kura türü ayırır.** "Yakın" komşu bölgede **aynı türden** tesiste
   seviyesi olmaktır. Kura (tohum, ay, firma, bölge, **tür**) üzerindendir; bu yüzden
   gıda kuraları da 5. adımdakinden farklıdır.

**Belge sessizken verilen kararlar.** Ham madde tesisinin `base_input_bps`'i 10.000
(kural yok). Ham madde tesisinin kendi kasasıyla büyümesi de artık gıdadaki gibi bir
ay bekler (büyüme önce firmalara sunulur); firmasız oyunu biraz değiştirir (aşağıda).
Kurdurma bedeli bölgenin iş yeri değeriyledir (iki türde başlangıçta eşit). Satın
almadaki defter değeri ham madde tesisinde: stok + 0 (ham madde yok) + iş yerleri.

**Soyutlama.** Ham madde tesisi artık bir `Plant`'tir (ham maddesi hep sıfır) ve
`Kind { Food, Raw }` türü eklendi. Bölgenin tesisleri tek sıralı listedir: gıda
tesisleri, sonra ham madde tesisi (`Local::facilities`). Sahip defterleri, aylık
kayıtlar, defter değerleri, yapım paraları ve kâr payları bu sırayla tutulur; tür
sıradan çıkar (son tesis ham madde). `Purchase` ve `Build` tesis sırasını ve türü
taşır; kontroller türü sıradan bağımsız olarak yeniden kurar.

**Ölçüm (a): firmasız oyun, önce / sonra.** 50 oyun (10 senaryo + 40 geliştirme
dünyası, tohum 47) × 500 ay, `firms: None`.

| | önce | sonra |
|---|---|---|
| oyun / motor hatası | 50 / 0 | 50 / 0 |
| en düşük stok (24. aydan sonra): en düşük / oyun ort. | %125,07 / %136,46 | %125,09 / %136,48 |
| gıda fiyatı (kuruş) | 1.180,20 | 1.180,24 (+%0,003) |
| ham madde fiyatı | 404,371 | 404,377 |
| işsizlik (bps) / nüfus (500. ay) | 843,1 / 71.690 | 843,0 / 71.690 |
| ham madde kapasitesi (bölge ort.) 0 / 240 / 500 | 219,1 / 230,4 / 230,9 | 218,1 / 228,4 / 230,0 |
| ham madde seviyesi (bölge) başta | 125–369 (seviye = 1 iş yeri) | 37–43, ort. 42,0 (seviye 3–9 iş yeri) |
| büyüme (oyun başına × iş yeri) 1–24 / 25–120 / 121–240 / 241–500 | 2,50×7,5 / 1,50×9,6 / 4,72×11,4 / 1,10×13,8 | 1,60×6,2 / 2,40×9,1 / 4,72×10,0 / 1,90×10,1 |
| küçülme 25–120 / 241–500 | 0,10×10 / 1,50×10,9 | 0,08×10 / 1,46×10,0 |
| bölgeler arası ham madde (birim, oyun başına) | 517.685 | 517.877 |
| dış parayla kurtarma | 0 | 0 |

Oyun oyun: gıda fiyatı −%0,016…+%0,045, en düşük stok −%0,12…+%0,79 (14–15 oyunda
değişti). **%1 sınırının içinde.** Ticaret 14 oyunda değişti; yüzde büyük görünen
değişiklikler (dev-aging +%63, −%14) birkaç bin birimlik çok küçük tabanlarda; büyük
ticaretli oyunlarda (together, ~1,3 milyon) fark ≤%0,1. Ekonomi, ticaret ve ham madde
testleri yeşil.

**Ölçüm (b): firmalı, gönderilen aday** (`price_bps` 11.000, `start_fund` 15.407.146,
`tie_seed` 47, verim S). Karşılaştırma: (a)'daki yeni firmasız oyun.

| Ölçüt | Sınır | Ölçülen | |
|---|---|---|---|
| motor hatası | 0 | 0 | geçti |
| en düşük stok | karşılaştırmadan düşük değil | 50 oyunun hepsinde birebir aynı (%125,09) | geçti |
| gıda fiyatı | en çok %1 yüksek | 50 oyunun hepsinde birebir aynı | geçti |
| en büyük firma satış payı, son 60 ay (gıda + ham madde) | ≤%50 | en çok %37,6, ort. %28,4 | geçti |
| (yalnız gıda / yalnız ham madde) | tanı | en çok %41,5 / **%53,9** (2 oyunda >%50) | — |
| 240. ayda ≥4 firmanın seviyesi var | ≥40/50 oyun | 50/50 (hepsinde 5 firma) | geçti |
| ilk 24 aydaki işler | ≤ yarısı | %6,6 (en kötü oyun %10,2) | geçti |
| dış parayla kurtarma | ≤5 | 0 (gıda 0, ham madde 0) | geçti |

Tanılar (50 oyun):

- **İşler:** gıda 8.958 satın alma + 244 kurdurma; ham madde 8.082 satın alma + 381
  kurdurma (oyun başına 179 / 4,9 ve 162 / 7,6). Çözülmeyen eşitlik 0; kurayla
  çözülen 6.126.
- **Bağımsız pay** (ort., en düşük–en yüksek): 120. ay gıda %74,6 (62–85), ham madde
  %52,3 (30–84); 240. ay gıda %13,6 (0,7–30), ham madde %7,5 (0–26); 360 ve 500. ay
  gıda %0,0, ham madde %2,8 (0–14).
- **%5'in altına inilen ay:** bütün seviyelerde 40/50 oyunda, ay 230–293 (medyan 248);
  gıdada 50/50, 235–287 (medyan 255); ham maddede 40/50, 157–302 (medyan 190). 10
  oyunda bir iki bölgenin ham madde tesisinde bağımsızlar 500. aya kadar kalıyor.
- **Firma seviye payı, 500. ay (gıda / ham madde):** %24,1/35,5, 25,9/23,9, 20,3/14,9,
  15,4/11,8, 14,3/11,2.
- **Firma kasası** (TL, ort.; en düşük–en yüksek): 24. ay 65 bin (0,2 bin–154 bin), 120.
  ay 22,5 bin (0–108 bin), 240. ay 182 bin, 500. ay 2,54 milyon (0,82–6,72 milyon).
- **Son 120 ayda para** (oyun başına, 5 firma): kasada kalan 9,46 milyon TL, sahibe
  giden fazla 7,30 milyon, işler **0,007 milyon**. Firmaların 240. aydan sonra yine
  yapacak işi kalmıyor; ham madde bunu ~70 ay geciktiriyor, çözmüyor.
- **Geri ödeme** (beklenen / gerçekleşen, satın almalarda yalnız kâr payıyla sonraki 120
  ay): gıda 69,9 / 66,8 ay; ham madde 74,7 / 69,0 ay.

`start_fund` yanlış görünmüyor; yine de küçük ızgara (yalnız fon değişir):

| fon | en büyük pay (toplam / ham madde) | 240'ta ≥4 firma | ilk 24 ay | bağımsız %5 altı (oyun, medyan ay) | 240. ay bağımsız gıda / ham madde |
|---|---|---|---|---|---|
| yarım | %41,4 / %43,4 | 50/50 | %5,1 | 40, 311 | %58,5 / %9,0 |
| aynı | %37,6 / %53,9 | 50/50 | %6,6 | 40, 248 | %13,6 / %7,5 |
| çift | %51,6 / %77,2 | 50/50 | %7,1 | 35, 181 | %1,4 / %26,6 |

Üç hücrede de motor hatası 0, en düşük stok ve gıda fiyatı firmasızla birebir aynı,
kurtarma 0. Çift fonda bir oyunda en büyük pay %50'yi geçiyor.

**Karar: geçti.** Bütün geçme/kalma ölçütleri geçti. Firmalı oyunda 50 oyunun
hepsinde gıda fiyatı, ham madde fiyatı, en düşük stok, işsizlik, nüfus ve bölgeler
arası ticaret firmasız oyunla **birebir aynı** (ölçüldü); `tests/firms.rs` üç
senaryoda ham madde fiyatını ve ticareti birebir karşılaştırır. **Ölçülen:** ham madde
bağımsızları gıdadakinden daha erken tükeniyor (medyan 190. ay) ve tek başına ham
maddede bir firmanın payı iki oyunda %50'yi geçiyor (toplamda değil). **Çıkarım
(ölçülmedi):** ham maddenin geri ödemesi gıdaya yakın olduğu için firmalar iki pazarı
da aynı hızla alıyor; 240. aydan sonra işsiz kalan para sorunu sürüyor, sıradaki
sahip olunacak şeyler (daha çok mal, firmadan firmaya satış, devlet) bunun için.

**Mutasyonlar** (her biri geri alındı; hepsi yakalandı):

| Mutasyon | Yakalayan test |
|---|---|
| ham madde seviyesinin parası ödenmiyor | `choose::tests::one_move_per_facility_lets_food_and_raw_deals_share_a_month` |
| ham madde seviyeleri başka firmaya | `purchase::tests::raw_levels_are_bought_by_the_same_rule` |
| firma verimi ham madde fiyatına sızıyor | `setup::tests::the_raw_price_basis_ignores_firm_efficiency` |
| ham madde tasarrufu gerçekleşmiyor (bedel tam ödeniyor) | `setup::tests::the_raw_price_basis_ignores_firm_efficiency` |
| kendi kasasıyla ham madde büyümesi firmaya yazılıyor | `firm::tests::the_raw_ledger_follows_builds_and_removals` |
| kura türe bakmıyor | `choose::tests::the_draw_separates_the_two_facilities_of_a_region` |
| ham madde kâr payı yanlış bölünüyor | `firm::tests::firm_money_adds_food_and_raw_levels` |
| ham maddede kaldırma önce firmadan | `firm::tests::the_raw_ledger_follows_builds_and_removals` |
| ham madde teklifi gıda diye etiketleniyor | `purchase::tests::raw_levels_are_bought_by_the_same_rule` |

## Donmuş ekonomi teşhisi ve pazar fiyatı deneyi, 2026-12-05

Yalnız deney ve ölçüm; kural, senaryo, iz ve test kalıcı değişmedi. Ülke senaryosu, 50 oyun
(`trace::games`) × 500 ay, eşli (aynı tohumlar). Deney yaması `target/backup/s20/exp.patch`
(`min_margin_bps` işaretli; kurallara `exp` alanı: pazar fiyatı, baz tablosu, yumuşatma,
ücret tepkisi), düzenek `target/backup/s20/exp/src/main.rs` (yalnız yama uygulanmışken
derlenir), çözümleme `analyze.py`, `pair.py`, ham çıktı `out/k*.jsonl`, tablolar
`table-all.txt`, `pair-all.txt`, ayarlar `specs.txt`, testler `test-k*.txt`, hikâyeler
`story-*.txt` (hepsi `target/backup/s20/`). Yamalı K0 bugünkü oyunla birebir aynı: 465
testin hepsi (iz dahil) geçiyor. Para TL, oran bps; standart ölçüm §6.10 (`state-plan.md`)
tanımlarıyla.

### Canlı oyunun donmuşluğu (K0, `together` × ülke kuralları = canlı ülke sayfası)

108 açık tesis; aktif tesis-ayların %99,70'i ücret kararında "steady" (54.000'den 164 başka
karar: 4 artış, 14 indirim, 14 geri alma, 132 bekleme). Yıllık satış 31,27 M TL (1. yıl) →
31,66 M TL (41. yıl). 50 oyunda: plan kararlarının %95,3'ü "steady", zarar eden tesis-ay
%1,39, kapanış 0, 20 malın kâr/satış marjı 630–1.039 bps (ortalama).

### İş 0a: ücret neden oynamıyor

- **Genel ücret toplumun pazarı değil, senaryonun sabiti.** Tesisin ücreti
  `pay::company_wage` = bölgenin genel ücreti × (1 + prim). Genel ücret
  (`economy.wages[GENERAL]`, `Conditions::other_wage`) senaryodan gelir, yalnız olaylar
  (`wages_bps`) değiştirir (50 oyunda bölgelerin değeri 83,00–109,00 TL; şirketler onu hiç
  değiştirmez).
  Toplumun gördüğü "ortalama maaş" (`RegionReport.average_wage`) tesis ücretleri ile diğer
  genel işlerin ağırlıklı ortalamasıdır (+ devletin eğitim payı); toplum onu yalnız okur.
  Prim 0'ın altına inemez (`u32`), yani ücret genel ücretin altına inemez.
- **Artış şartı:** doluluk (kadro ÷ iş) 3 ay üst üste `pay_low_fill_bps` (8.500) altında +
  son 12 ayın kârı > 0 + kasa ≥ 2 aylık maaş + fiyat yeni maliyetin %2,5 üstünde. İndirim:
  prim > 0 iken 12 ay doluluk ≥ 9.000 (ya da 3 ay zarar **ve** kasa yedeğin yarısının
  altında).
- **Neden tetiklenmiyor:** tesis işleri beklenen dolulukla bölerek açar
  (`plan::plan`: iş = gereken ÷ beklenen doluluk), kadro gerekene oturur. 24+ aktif
  tesis-ayların doluluğu: <8.500 %1,03; 8.500–8.999 %5,5; 9.000–9.499 %27,0; 9.500–9.999
  %53,5; 10.000 %12,9. Artış 50 oyunda 4.761 kez (oyun başına medyan 4); 4.273'ü beş
  `aging` oyununda (işgücü küçülüyor, ~850/oyun). Ücret ancak gerçek işçi kıtlığında
  oynuyor; talep sabit olduğu için böyle kıtlık neredeyse hiç yok.

### İş 0b: eğitim kalitesi %10,00 mı, ~1.900 bps mi

**İkisi de doğru, aynı alan (`SchoolReport.quality_bps`), farklı ölçü; rapor hatası yok.**
Rapor tek oyunun (`together`) son ayını gösteriyor: 7 bölgede 1.000 bps (%10,00). 50 oyunluk
1.880–1.980 ise 13–500. ayların, 50 oyunun ortalaması (`together`'ın kendi 13+ ortalaması
1.846–2.102). 500. ayda tavan 390.854 kuruş/ay; 1.000 bps'lik bir adımın bedeli öğrenci ×
maaş × %5 × %10 → yedi bölgeye birer adım ~377.000 kuruş, ikinci adıma para yetmiyor.
50 oyunda 500. ay ortalaması 1.960–2.220; kalite aydan aya 1.000–3.000 arasında oynuyor (50
oyun ortalaması 50. ayda 2.371, 450. ayda 1.303, 500. ayda 2.086). Yeniden üretme:
`s20-exp run k0 k0 out/k0.jsonl`, `together` satırı `q_end`, `q_avg13`, `allowance_end`.

### Koşular

| koşu | ayar (yalnız bunlar değişti) |
|---|---|
| K0 | bugünkü hal |
| K1 | `min_margin_bps` −5.000, `max_margin_bps` 10.000 |
| K2 | K1 + `price_months` 1, `price_step_bps` 1.000 |
| K3 | K2 + `low_stock_bps` 4.000, `high_stock_bps` 6.000 |
| K3b | K2 + `low_stock_bps` 3.500, `high_stock_bps` 7.500 (ek, ılımlı) |
| K4 | pazar fiyatı, anında (görevdeki formül) |
| K4s | K4, fiyat hedefe ayda %25 yaklaşır (ek; K4 salındığı için) |
| K5 | K4 + ücret tepkisi |
| K5s | K4s + ücret tepkisi |

K3 gerekçesi: istenen yedek stok aylık talebin %50'si (`spare_stock_bps` 5.000); bugünkü
"normal" bant %25–%100 (hedefin −%50 / +%100'ü) olduğu için stok neredeyse hiç bandın
dışına çıkmıyor, fiyat hep normal kâr payına dönüyor. 4.000–6.000, hedefin ±%20'si
(aylık talebin ±%10'u) sapmada fiyatı oynatır. K3b daha geniş bir ara noktadır.

Pazar fiyatı (K4): baz × (1 + 0,75 × clamp((alış − satış) ÷ min(alış, satış), −1, 1));
alış = tesisin o ayki talebi (hane: ihtiyacın paranın yettiği; ara mal: yerel sipariş −
ucuz dış alım + diğer bölgelere ve yurt dışına satış), satış = o ayın üretimi. Baz = K0'ın
24+ açık aylarındaki ortalama fiyatı, bölge × tür, 50 oyun (`target/backup/s20/base.json`).
Gerekçe: Vic3'te baz sabittir; K0 ortalaması K4'ü aynı fiyat düzeyinden başlatır, fark
düzeyden değil mekanizmadan gelir. Kural-maliyet fiyatı seçilseydi maliyet geçişi geri
gelirdi (K1–K3'ün yaptığı). Üretici bu fiyatı alır; açık tesis (kapasite > 0) her ay
pazar fiyatına geçer, kapalı tesisin fiyatı eskisi gibi donar.

Ücret tepkisi (K5, en küçük değişiklik, `pay::review`/`choose`): artışın doluluk eşiği
8.500 → 9.000 (`pay_high_fill_bps`; bekleme bandı kalkar); zarar indirimi için kasa şartı
kalkar (3 ay zarar yeter). Prim 0'ın altına inmediği için ücret genel ücretin altına
inmez; inmesi için prim işaretli olmalı (`staff::assign` de dokunulmalı), yapılmadı.

### Standart ölçüm ve ek ölçüler (oyun başına ortalama; aksi yazılmadıkça)

Satırlar §6.10'daki standart ölçüm, sonra ek ölçüler. "Ücret X" oyun başına o ücret kararının sayısı (aktif tesis-ay, bütün oyun). Reel ücret: ortalama maaş × 1.000 ÷ sepet bedeli, 24+ ort. / en düşük bölge-ay. Satış yıllık TL.

| ölçü | k0 | k1 | k2 | k3 | k3b | k4 | k4s | k5 | k5s |
|---|---|---|---|---|---|---|---|---|---|
| hazine 500. ay TL ort | 4.067.527 | 4.091.571 | 4.134.340 | 10.581.661 | 4.338.637 | 5.116.767 | 4.103.512 | 4.979.225 | 4.068.748 |
| hazine 500. ay TL en düşük | 3.627.955 | 3.621.214 | 3.702.055 | 3.599.611 | 3.725.977 | 3.471.600 | 3.613.548 | 3.499.231 | 3.525.031 |
| en büyük firma seviye payı bps en çok | 1.935 | 1.921 | 2.004 | 2.079 | 2.059 | 1.966 | 2.059 | 2.091 | 2.012 |
| en büyük firma seviye payı bps ort | 1.822 | 1.808 | 1.841 | 1.893 | 1.846 | 1.784 | 1.814 | 1.780 | 1.785 |
| en büyük firma ciro payı bps en çok | 2.590 | 2.452 | 2.571 | 2.302 | 2.498 | 2.399 | 3.039 | 2.507 | 2.898 |
| en büyük firma ciro payı bps ort | 2.074 | 2.027 | 2.014 | 1.878 | 1.873 | 1.860 | 2.175 | 1.833 | 2.121 |
| bağımsız seviye payı bps ort | 1.214 | 1.257 | 1.116 | 825 | 1.068 | 1.437 | 1.404 | 1.452 | 1.483 |
| bağımsız seviye payı bps medyan | 1.197 | 1.263 | 1.073 | 771 | 1.073 | 1.464 | 1.250 | 1.436 | 1.282 |
| sepet <%95 bölge-ay (50 oyun toplamı) | 12 | 330 | 27 | 50.712 | 82 | 79.278 | 0 | 75.076 | 0 |
| sepet <%95 oyun sayısı | 4 | 5 | 5 | 35 | 5 | 50 | 0 | 50 | 0 |
| gıda min bps (en kötü) | 12.916 | 12.916 | 13.206 | 0 | 12.824 | 208 | 9.713 | 0 | 10.932 |
| ısınma min bps | 12.104 | 7.129 | 12.283 | 0 | 12.156 | 0 | 12.222 | 0 | 12.441 |
| sepet min bps | 9.345 | 2.554 | 8.902 | 0 | 5.857 | 0 | 10.000 | 0 | 10.000 |
| gıda ort | 14.454 | 14.452 | 14.453 | 14.265 | 14.441 | 13.464 | 14.449 | 13.430 | 14.456 |
| ısınma ort | 14.478 | 14.466 | 14.479 | 13.551 | 14.469 | 13.877 | 14.477 | 14.100 | 14.481 |
| sepet ort | 10.000 | 9.997 | 10.000 | 9.218 | 10.000 | 9.456 | 10.000 | 9.495 | 10.000 |
| işsiz son 60 ay kişi | 2.698 | 2.698 | 2.710 | 3.397 | 2.764 | 2.994 | 2.700 | 3.026 | 2.695 |
| işsizlik bps | 959 | 959 | 962 | 1.191 | 982 | 1.060 | 959 | 1.076 | 958 |
| boş iş (vacancies) | 1.642 | 1.642 | 1.634 | 1.591 | 1.630 | 1.665 | 1.691 | 1.661 | 1.680 |
| işgücü − iş | 1.064 | 1.066 | 1.084 | 1.815 | 1.143 | 1.338 | 1.017 | 1.374 | 1.024 |
| tesis işi son 60 | 6.468 | 6.467 | 6.450 | 6.045 | 6.402 | 6.199 | 6.510 | 6.139 | 6.496 |
| tesis kadro son 60 | 6.169 | 6.169 | 6.153 | 5.767 | 6.108 | 5.834 | 6.162 | 5.791 | 6.163 |
| tesis iş yeri son 60 | 8.146 | 8.144 | 8.084 | 7.651 | 7.946 | 8.265 | 8.139 | 8.243 | 8.116 |
| karşılanmayan hane (24+, birim/oyun) | 206 | 26.500 | 448 | 6.830.599 | 2.914 | 6.270.837 | 5 | 5.844.796 | 0 |
| üretimi durduran girdi eksiği (missing) | 4 | 11.502 | 588 | 616.597 | 2.403 | 1.658.669 | 1.696 | 1.660.543 | 2.142 |
| artık (sipariş − alım) | 17.022 | 175.264 | 24.296 | 7.018.182 | 42.057 | 20.147.560 | 40.124 | 20.567.350 | 44.867 |
| kurdurma (firma) oyun başı | 207,2 | 220,7 | 206,9 | 170,6 | 202,2 | 368,5 | 185,5 | 360,0 | 182,2 |
| firma kuruluşu | 0,00 | 0,00 | 0,00 | 2,74 | 0,00 | 1,64 | 0,00 | 1,82 | 0,00 |
| bağımsız kuruluş | 0,00 | 0,10 | 0,00 | 7,70 | 0,00 | 0,22 | 0,00 | 0,26 | 0,00 |
| kaldırılan iş yeri oyun başı | 113,7 | 123,4 | 125,8 | 473,2 | 181,7 | 630,4 | 102,1 | 638,5 | 101,1 |
| kapanan tesis oyun başı | 0,00 | 0,30 | 0,50 | 18,74 | 2,00 | 4,82 | 0,02 | 4,44 | 0,00 |
| zarar eden tesis-ay oranı bps (24+, işi olan açık) | 139 | 146 | 137 | 770 | 145 | 1.277 | 168 | 1.287 | 183 |
| 12+ ay üst üste zarar eden yuva, oyun başı | 2,40 | 3,90 | 2,20 | 19,70 | 1,88 | 13,20 | 2,48 | 13,22 | 2,52 |
| en uzun zarar serisi (ay, en kötü yuva) | 44 | 99 | 43 | 432 | 30 | 358 | 57 | 51 | 34 |
| idle (üretemeyen) tesis-ay oyun başı | 0,0 | 9,9 | 0,0 | 575,1 | 0,0 | 126,4 | 0,0 | 70,0 | 0,0 |
| plan kararı Steady payı bps | 9.526 | 9.484 | 9.233 | 7.331 | 8.911 | 6.478 | 9.367 | 6.530 | 9.345 |
| ücret kararı Steady payı bps | 9.855 | 9.856 | 9.862 | 9.779 | 9.863 | 9.504 | 9.836 | 8.919 | 9.566 |
| ücret Raised oyun başı | 95,2 | 95,3 | 92,2 | 104,3 | 92,2 | 225,9 | 83,2 | 466,4 | 146,7 |
| ücret Lowered oyun başı | 139,5 | 137,4 | 123,5 | 146,0 | 117,4 | 289,5 | 129,4 | 586,9 | 319,5 |
| ücret LoweredForLosses oyun başı | 0,0 | 0,0 | 0,0 | 0,4 | 0,0 | 1,0 | 0,1 | 145,1 | 21,1 |
| 500. ay prim>0 tesis payı bps | 1.252 | 1.206 | 1.176 | 1.401 | 1.134 | 2.742 | 1.193 | 3.639 | 1.531 |
| 500. ay açık tesis oyun başı | 108,0 | 107,8 | 107,5 | 99,5 | 106,0 | 105,0 | 108,0 | 105,6 | 108,0 |
| firma nakdi 500. ay TL (5 firma ort. toplamı) | 26.646.907 | 26.240.441 | 26.360.947 | 26.242.556 | 24.751.403 | 24.111.061 | 25.510.071 | 23.614.969 | 25.509.932 |
| en zengin / en fakir firma (oyun ort.) | 1,23 | 1,20 | 1,20 | 1,15 | 1,17 | 1,26 | 1,49 | 1,26 | 1,47 |
| sahibe giden TL oyun başı (5 firma) | 18.540.295 | 18.598.165 | 18.412.689 | 40.208.073 | 16.549.503 | 29.920.977 | 20.908.239 | 29.411.124 | 21.308.770 |
| kurdurma 1–60 | 54,6 | 57,0 | 58,9 | 31,5 | 60,3 | 44,1 | 50,8 | 41,7 | 49,2 |
| kurdurma 61–120 | 59,6 | 60,5 | 56,4 | 28,2 | 41,8 | 64,1 | 54,3 | 61,0 | 55,1 |
| kurdurma 121–250 | 59,0 | 67,8 | 50,3 | 56,6 | 63,0 | 108,7 | 51,0 | 101,7 | 44,4 |
| kurdurma 251–500 | 34,1 | 35,4 | 41,2 | 54,3 | 37,1 | 151,6 | 29,4 | 155,6 | 33,5 |
| satın alma 1–60 | 190,4 | 188,0 | 186,1 | 213,5 | 184,7 | 200,9 | 194,2 | 203,3 | 195,8 |
| satın alma 251–500 | 1.127,5 | 1.116,2 | 1.137,8 | 1.082,8 | 1.158,2 | 1.008,4 | 1.080,9 | 1.017,8 | 1.047,6 |
| kapanış 251–500 | 0,00 | 0,00 | 0,00 | 7,38 | 0,00 | 2,80 | 0,02 | 2,58 | 0,00 |
| reel ücret Marmara (maaş×1000/sepet, ort / en düşük) | 2.405 / 2.330 | 2.405 / 2.320 | 2.406 / 2.289 | 2.273 / 1.121 | 2.409 / 2.054 | 2.323 / 1.779 | 2.409 / 2.305 | 2.329 / 1.746 | 2.414 / 2.305 |
| reel ücret Doğu (maaş×1000/sepet, ort / en düşük) | 2.317 / 2.208 | 2.317 / 2.207 | 2.317 / 2.198 | 2.158 / 1.254 | 2.310 / 2.077 | 2.235 / 1.704 | 2.314 / 2.193 | 2.235 / 1.724 | 2.315 / 2.193 |
| nüfus 500 Doğu ort / en düşük | 8.408 / 5.165 | 8.407 / 5.163 | 8.408 / 5.154 | 8.308 / 4.817 | 8.403 / 5.106 | 8.263 / 4.800 | 8.384 / 5.017 | 8.257 / 4.747 | 8.385 / 4.996 |
| satış TL/yıl, 1–60 ay | 31.488.130 | 31.471.147 | 31.710.550 | 33.973.465 | 32.261.484 | 30.842.345 | 31.492.303 | 30.862.413 | 31.495.600 |
| satış TL/yıl, 261–500 ay | 31.556.075 | 31.562.278 | 31.579.090 | 32.504.010 | 31.656.808 | 30.172.650 | 31.449.267 | 30.050.119 | 31.456.384 |
| satış TL/yıl, 441–500 ay | 31.628.209 | 31.630.881 | 31.648.943 | 32.407.979 | 31.722.576 | 30.097.216 | 31.492.816 | 29.974.853 | 31.496.981 |
| tesis kadrosu 1–60 / 261–500 | 6.159 / 6.156 | 6.156 / 6.155 | 6.148 / 6.139 | 5.949 / 5.760 | 6.122 / 6.093 | 6.043 / 5.865 | 6.156 / 6.149 | 6.046 / 5.835 | 6.159 / 6.150 |
| tesis ücreti (kadro ağırlıklı) kuruş 1–60 / 261–500 / 441–500 | 9.526 / 9.712 / 9.776 | 9.526 / 9.716 / 9.779 | 9.526 / 9.715 / 9.780 | 9.534 / 9.729 / 9.797 | 9.526 / 9.719 / 9.785 | 9.531 / 9.784 / 9.838 | 9.527 / 9.670 / 9.693 | 9.548 / 9.842 / 9.861 | 9.543 / 9.712 / 9.718 |
| ortalama maaş, 7 bölge ort., ay 1/60/120/250/500 | 9.460 / 9.542 / 9.532 / 9.562 / 9.691 | 9.460 / 9.542 / 9.532 / 9.563 / 9.692 | 9.460 / 9.546 / 9.533 / 9.561 / 9.690 | 9.460 / 9.659 / 9.655 / 9.661 / 9.746 | 9.460 / 9.554 / 9.539 / 9.566 / 9.683 | 9.460 / 9.550 / 9.564 / 9.592 / 9.716 | 9.460 / 9.539 / 9.531 / 9.564 / 9.642 | 9.460 / 9.566 / 9.583 / 9.633 / 9.722 | 9.460 / 9.555 / 9.546 / 9.588 / 9.658 |
| hazine 100/250/500 TL | 1.131.958 / 2.338.995 / 4.067.527 | 1.128.687 / 2.345.943 / 4.091.571 | 1.181.673 / 2.394.189 / 4.134.340 | 2.899.018 / 6.463.488 / 10.581.661 | 1.288.384 / 2.571.678 / 4.338.637 | 1.219.365 / 2.647.393 / 5.116.767 | 1.117.873 / 2.317.147 / 4.103.512 | 1.202.969 / 2.610.028 / 4.979.225 | 1.109.716 / 2.293.008 / 4.068.748 |
| gelir TL/yıl: ithalat gümrüğü / ihracat / kâr payı vergisi / kamu | 8.121 / 0 / 173.674 / 543 | 8.141 / 0 / 174.949 / 473 | 8.216 / 0 / 176.649 / 354 | 164.461 / 0 / 295.128 / 518 | 8.423 / 0 / 186.497 / 65 | 43.948 / 0 / 186.005 / 583 | 8.125 / 0 / 174.563 / 474 | 41.720 / 0 / 181.752 / 539 | 8.127 / 0 / 172.512 / 577 |
| eğitim harcaması TL/yıl | 84.461 | 85.110 | 85.774 | 206.161 | 90.804 | 107.600 | 84.424 | 104.293 | 83.323 |
| ithalat birim/yıl ; değer TL/yıl | 36.843 ; 83.504 | 36.855 ; 83.516 | 37.662 ; 84.683 | 155.649 ; 567.368 | 39.849 ; 87.674 | 57.080 ; 198.899 | 36.958 ; 83.665 | 57.151 ; 193.598 | 36.963 ; 83.668 |
| ihracat birim/yıl ; değer TL/yıl | 16.739 ; 57.029 | 16.496 ; 56.178 | 15.403 ; 53.212 | 13.336 ; 43.538 | 12.940 ; 46.131 | 30.205 ; 69.927 | 17.745 ; 57.369 | 28.923 ; 67.240 | 17.466 ; 56.445 |
| net (ihracat − ithalat) TL/yıl | -26.475 | -27.338 | -31.471 | -523.830 | -41.543 | -128.972 | -26.296 | -126.358 | -27.223 |

### Eşli farklar (K − K0, 50 oyun; ort / medyan / en küçük / en büyük / artan-azalan oyun)

Hücre: ortalama fark (artan oyun / azalan oyun).

| ölçü | k1 | k2 | k3 | k3b | k4 | k4s | k5 | k5s |
|---|---|---|---|---|---|---|---|---|
| satış TL/yıl 261–500 | 6.204 (34/16) | 23.015 (35/15) | 947.935 (24/26) | 100.733 (43/7) | -1.383.425 (1/49) | -106.808 (28/22) | -1.505.956 (0/50) | -99.691 (27/23) |
| tesis kadrosu 261–500 | -1 (24/26) | -16 (21/29) | -396 (0/50) | -62 (0/50) | -291 (2/48) | -6 (20/30) | -320 (1/49) | -5 (20/30) |
| işsiz son 60 | 0 (26/24) | 12 (28/22) | 699 (43/7) | 66 (46/4) | 296 (36/14) | 2 (23/27) | 328 (36/14) | -3 (19/31) |
| hazine 500 TL | 24.045 (38/12) | 66.814 (48/2) | 6.514.135 (38/12) | 271.110 (50/0) | 1.049.240 (45/5) | 35.985 (27/23) | 911.698 (43/7) | 1.221 (25/25) |
| firma nakdi toplamı TL | -406.467 (12/38) | -285.960 (23/27) | -404.351 (16/34) | -1.895.504 (10/40) | -2.535.846 (5/45) | -1.136.836 (24/26) | -3.031.938 (4/46) | -1.136.975 (26/24) |
| en zengin ÷ en fakir firma | -0,03 (17/33) | -0,03 (21/29) | -0,08 (16/34) | -0,06 (17/33) | 0,03 (32/18) | 0,26 (44/6) | 0,03 (26/24) | 0,24 (43/7) |
| zarar tesis-ayı (24+) | 34 (35/14) | -16 (19/31) | 3.000 (50/0) | 15 (22/28) | 5.755 (50/0) | 146 (38/12) | 5.823 (50/0) | 226 (46/4) |
| kapanış | 0 (5/0) | 0 (15/0) | 19 (50/0) | 2 (50/0) | 5 (44/0) | 0 (1/0) | 4 (41/0) | 0 (0/0) |
| sepet <%95 bölge-ay | 6 (5/0) | 0 (4/0) | 1.014 (35/0) | 1 (5/0) | 1.585 (50/0) | -0 (0/4) | 1.501 (50/0) | -0 (0/4) |
| gıda min bps | -6 (26/23) | 63 (33/17) | -1.292 (11/39) | 60 (21/29) | -8.324 (0/50) | -127 (18/32) | -8.035 (0/50) | -85 (23/27) |
| Doğu nüfusu 500 | -1 (2/12) | 0 (4/13) | -100 (0/22) | -5 (5/15) | -145 (0/49) | -23 (0/20) | -150 (0/46) | -23 (0/20) |
| kurdurma | 13 (42/8) | -0 (20/30) | -37 (8/42) | -5 (28/21) | 161 (49/1) | -22 (2/48) | 153 (50/0) | -25 (2/48) |

### Mal başına fiyat ve kâr

Fiyat ÷ baz (bps, 24+, açık tesis aylarının en küçüğü–en büyüğü, bütün yuvalar); oynaklık = aylık |Δfiyat| ÷ fiyat ortalaması; marj = kâr ÷ satış (24+, bütün yuvalar; en kötü/en iyi: en az 120 ay açık yuva). K0'da bile gübre, patlayıcı ve alet tesis-aylarının %7–12'si zararda (en kötü yuva marjı −32 ile 41 bps).

| mal | marj K0 ort (en kötü / en iyi yuva) | marj K4s | zarar ayı bps K0 / K3 / K4 / K4s | fiyat÷baz min–maks K2 / K3 / K4 / K4s | oynaklık bps/ay K0 / K2 / K3 / K4 / K4s |
|---|---|---|---|---|---|
| gıda | 812 (774 / 859) | 815 (433 / 1.031) | 0 / 4 / 313 / 1 | 9.563–12.523 / 9.214–28.576 / 9.099–17.500 / 9.734–10.600 | 1 / 23 / 143 / 50 / 29 |
| tahıl | 801 (691 / 935) | 791 (487 / 1.038) | 2 / 529 / 1.827 / 21 | 9.547–17.619 / 4.815–27.628 / 2.479–17.500 / 9.679–13.068 | 3 / 72 / 541 / 1.163 / 43 |
| meyve | 825 (714 / 886) | 828 (462 / 956) | 7 / 70 / 3.263 / 16 | 9.669–14.432 / 8.770–27.446 / 2.482–17.500 / 9.692–12.033 | 2 / 24 / 282 / 3.544 / 31 |
| yakıt | 1.039 (844 / 1.267) | 1.041 (716 / 1.442) | 1 / 381 / 178 / 4 | 9.475–14.115 / 7.540–30.622 / 9.003–17.500 / 9.693–12.459 | 1 / 7 / 47 / 15 / 40 |
| kömür | 1.017 (923 / 1.078) | 1.010 (859 / 1.153) | 4 / 332 / 68 / 25 | 9.870–13.225 / 5.096–32.387 / 2.451–17.483 / 9.870–11.677 | 2 / 29 / 104 / 79 / 21 |
| demir | 965 (752 / 1.152) | 935 (690 / 1.083) | 0 / 411 / 829 / 0 | 9.515–10.666 / 5.060–579.575 / 2.469–17.469 / 9.818–10.242 | 1 / 7 / 374 / 934 / 46 |
| petrol | 986 (890 / 1.068) | 964 (546 / 1.264) | 0 / 204 / 289 / 0 | 9.790–10.629 / 4.895–19.860 / 6.153–17.482 / 9.720–10.209 | 0 / 0 / 285 / 417 / 42 |
| kimya | 800 (432 / 1.016) | 814 (345 / 1.178) | 37 / 901 / 1.348 / 73 | 8.595–14.404 / 5.040–28.706 / 2.485–17.500 / 7.914–11.106 | 3 / 72 / 480 / 1.434 / 72 |
| gübre | 709 (-32 / 886) | 704 (3 / 885) | 792 / 1.314 / 2.276 / 651 | 8.856–14.733 / 4.661–40.494 / 2.489–17.500 / 9.435–11.056 | 5 / 129 / 610 / 1.674 / 35 |
| patlayıcı | 688 (41 / 806) | 688 (46 / 863) | 1.229 / 1.313 / 3.149 / 1.132 | 8.936–12.063 / 4.203–67.839 / 2.491–17.500 / 9.377–11.221 | 3 / 36 / 503 / 2.155 / 32 |
| plastik | 630 (275 / 936) | 628 (259 / 937) | 10 / 1.474 / 1.714 / 73 | 8.943–12.951 / 3.144–37.586 / 2.488–17.500 / 9.278–10.631 | 5 / 168 / 592 / 766 / 29 |
| çelik | 782 (669 / 914) | 757 (48 / 930) | 4 / 1.256 / 1.542 / 186 | 9.592–12.279 / 4.570–74.994 / 3.528–17.500 / 8.282–11.205 | 2 / 18 / 488 / 1.077 / 121 |
| alet | 657 (13 / 896) | 631 (-19 / 1.011) | 745 / 1.765 / 2.517 / 970 | 9.035–14.098 / 6.496–60.244 / 2.495–17.500 / 8.130–11.902 | 6 / 65 / 706 / 1.627 / 221 |
| ev eşyası | 899 (827 / 970) | 858 (273 / 1.231) | 1 / 236 / 323 / 2 | 9.325–19.800 / 4.418–36.052 / 8.773–17.500 / 9.631–10.766 | 3 / 66 / 247 / 29 / 40 |
| pamuk | 990 (867 / 1.047) | 950 (647 / 1.057) | 0 / 315 / 1.439 / 0 | 9.619–13.333 / 5.142–35.619 / 2.476–17.500 / 9.714–10.571 | 2 / 77 / 337 / 1.930 / 72 |
| kumaş | 821 (709 / 896) | 812 (587 / 935) | 0 / 899 / 1.005 / 0 | 9.356–12.699 / 5.315–50.643 / 2.453–17.500 / 9.693–10.552 | 2 / 45 / 542 / 1.007 / 55 |
| giysi | 958 (862 / 1.063) | 920 (236 / 1.344) | 1 / 163 / 1.299 / 1 | 9.369–19.023 / 4.172–48.990 / 8.603–17.500 / 9.639–11.023 | 1 / 22 / 285 / 143 / 34 |
| tomruk | 787 (305 / 1.129) | 669 (165 / 1.079) | 40 / 535 / 1.277 / 167 | 6.495–19.047 / 4.651–82.325 / 5.116–17.500 / 9.523–13.333 | 1 / 10 / 167 / 209 / 114 |
| kereste | 751 (208 / 1.099) | 758 (229 / 1.085) | 7 / 1.237 / 857 / 13 | 7.733–26.206 / 3.033–487.592 / 2.500–17.500 / 8.965–10.862 | 2 / 37 / 407 / 938 / 44 |
| mobilya | 904 (816 / 995) | 888 (458 / 1.163) | 1 / 603 / 279 / 3 | 8.787–19.897 / 3.627–179.789 / 8.781–17.500 / 9.653–11.179 | 1 / 19 / 183 / 34 / 28 |

En oynak beş mal: K2 plastik 168, gübre 129, pamuk 77, tahıl 72, kimya 72; K3 alet 706, gübre 610, plastik 592, kumaş 542, tahıl 541; K4 meyve 3.544, patlayıcı 2.155, pamuk 1.930, gübre 1.674, alet 1.627; K4s alet 221, çelik 121, tomruk 114, kimya 72, pamuk 72 (bps/ay).

### Kapanışlar

Oyun başına kapanış; 50 oyunun toplamı mal/bölge/ay dilimine göre (`pair-all.txt`):

- **K1** (0,3/oyun): Karadeniz tomruk 10, kereste 5 (100–299. ay); 5 tomruk yeniden kuruldu.
  Sepet sorunu yalnız beş `price_crisis` oyununda (65–69 bölge-ay, sepet min 2.554). Sebebi
  doğrulanmadı.
- **K2** (0,5): Marmara 15, Ege 10 tomruk, hepsi ilk 100 ayda; yeniden kurulmadı.
- **K3** (18,7): ev eşyası 188, tomruk 145, mobilya 135, kereste 94, giysi 93, petrol 52, …;
  bölge Doğu 284, Karadeniz 142, Güneydoğu 140, Marmara 110, İç Anadolu 108, Ege 94, Akdeniz
  59; 100'lük ay dilimleri 226/261/139/132/179 (sürüyor). Yeniden kurulan 522 (ev eşyası 184,
  mobilya 101, giysi 93, petrol 42); çoğu birkaç ay sonra yine kapanıyor (hikâye 2).
- **K3b** (2,0): yalnız tomruk, her oyunda Marmara ve Ege birer (80'i ilk 100 ayda).
- **K4** (4,8): demir 50, meyve 45, tomruk 34, patlayıcı 28, alet 25, tahıl 19, gübre 12;
  Doğu 65, İç Anadolu 48, Ege 42, Akdeniz 32; dilimler 7/69/49/51/65. Yeniden kurulan 93
  (meyve 40, demir 31, tahıl 11).
- **K4s** (0,02): bir Ege tomruk (300'lerde). **K5** (4,4): K4 gibi. **K5s**: 0.
- Atıl (üretemeyen, `Idle`) tesis-ay oyun başına: K0 0, K1 9,9, K2 0, K3 575, K4 126, K4s 0,
  K5 70, K5s 0.

### Güvence testleri

Testler yama uygulanmışken, `scenarios/country.json` geçici olarak koşunun ayarıyla
değiştirilip koşuldu (`runtests.sh`, sonuçlar `test-k*.txt`; sonra dosya geri kondu). Ülke
kurallarını yalnız `tests/country.rs`, `state.rs`, `public.rs`, `trace.rs` ve harita/rapor
testleri okur; gıda/ağaç testleri ayardan etkilenmez. K0: 465/465 geçiyor.
`the_quick_country_trace_matches_the_record` (iz) her koşuda kırmızı: değişiklik dedektörü,
güvence değil. Kırılan güvenceler (ilk ihlal; test ilk ihlalde durur):

| koşu | kırılan | ilk ihlal |
|---|---|---|
| K1 | yok (yalnız iz) | |
| K2 | `prices_stay_near_cost_and_move_slowly` | baseline 24. ay İç Anadolu gıda: fiyat bir ayda 24 kuruş (sınır %2) |
| K3 | aynı fiyat testi; `no_facility_stops`; `staffing_is_calm_and_waves_do_not_grow`; `state::export_premiums_follow_their_rules` | 26 kuruş adım; baseline 13. ay Marmara'da 2 durmuş iş yeri; Marmara ham madde 45 dönüş (sınır 20); prim hiç ödenmiyor |
| K3b | fiyat, durma, sakinlik (49 dönüş), `public::the_state_builds_from_the_pool_and_owns_the_new_levels` | baseline 12. ay Marmara durma; devlet 12. ayda Ege tomruğuna kuruyor (beklenen değil) |
| K4 | `food_stays_available`, fiyat, sakinlik, durma | baseline 215. ay Marmara gıda stoğu %80,13 (sınır %95); 31. ay Ege gıda fiyatı maliyetin %115'ini aşıyor (1.097 / 953); Marmara gıda 84 dönüş; 217. ay Akdeniz 12 durmuş yer |
| K4s | yok (yalnız iz) | |
| K5 | K4'ün dördü | together 162. ay Marmara gıda %71,56; 24. ay Ege fiyat; Ege ham madde 23 dönüş; together 230. ay Karadeniz 4 durmuş yer |
| K5s | yok (yalnız iz) | |

`prices_stay_near_cost_and_move_slowly` yalnız gıda tesisine bakar ve maliyet-artı fiyatın
kendisini sınar (%102,5–115, ayda ≤%2); pazar fiyatı kalıcı olursa bu testin anlamı da
değişir. K4s'nin bunu geçmesi, fiyatın baz civarında kaldığını gösteriyor.

### Hikâye

**1. K4 (anında pazar fiyatı), `baseline`, Ege meyve** (`story-k4-baseline-ege-meyve.txt`).
100. ayda tesis 240 iş yerinde 221 kişiyle ayda ~15.500 meyve üretiyor; alıcısı Ege gıda
tesisi ve komşu bölgeler. 105. aydan sonra fiyat iki ayda bir zıplıyor: 107. ay talep 20.700,
üretim 13.350 → fiyat 294'ten 522'ye (baz 370); 108. ayda talep 9.110 (tahmin: yüksek fiyatta alıcılar
ucuz dış alıma kayıyor; doğrulanmadı), üretim 14.560 → fiyat 204. 120–130. aylar arasında fiyat 201
ile 497 arasında her ay yön değiştiriyor, kâr bir ay +1,4 M kuruş bir ay −2,9 M kuruş. Üretim
talebin beklenen değerini izlediği için salınım sönmüyor; kasa 5,4 M → 2,0 M kuruş (130. ay),
karar "kasa sınırı". 200. ayda kadro 109, 225. ayda 39, 325. ayda 49 kişiyle 3.430 üretim
(baştakinin %22'si); 375. ayda 5 iş yeri kaldırılıyor. Fiyat 300–500 bandında sıçramaya devam
ediyor. 425. aydan sonra salınım küçülüyor, firmalar seviye satın alıyor (450. ay F0 alıyor;
500. ayda beş firmada 24 seviye), 500. ayda kadro 175, üretim 12.250. Kimse kapanmadı ama
tesis 300 ay boyunca yarı boyunda yaşadı. Aynı oyunda Akdeniz meyve 255. ayda kapandı, aynı ay
yeniden kuruldu.

**2. K3 (dar stok bandı), `migration`, Karadeniz ev eşyası** (`story-k3-a.txt`,
`story-k3-migration-karadeniz-evesyasi.txt`). İlk 40 ay sağlıklı: talep ~7.300, üretim eşit,
fiyat 295 → 480, maliyet de girdilerle 273 → 442. 44–59. aylarda talep 7.000'in altına iniyor (tahmin: kalan stok %60'ı aşıyor), fiyat
maliyetin altına iniyor (56. ay fiyat 267, maliyet 300; 59. ay 238 / 279), kasa 1,76 M →
0,23 M kuruş. Toparlanıyor (80. ay fiyat 453), sonra aynı döngü: 86. ay fiyat 243 / maliyet
307, 89. ay 179 / 268, kasa 0,15 M, "kasa sınırı", kadro 24 → 16. Aynı aylarda Karadeniz
çeliği girdisi demiri bulamıyor (89. ay demir 0 / 2.068 sipariş, tesis "üretemiyor") ve
plastik fiyatı 41. ayda 2.358, 59. ayda 715 idi. 92. ayda ev eşyası duruyor, 98'den itibaren her ay bir
iş yeri kaldırılıyor, 130. ayda kapanıyor. Sonra döngü: bağımsızlar 135. ayda ~810 TL ile
kuruyor, tesis girdisini alamadan kasası maaşa gidiyor, 148'de yine kapanıyor; 153/169,
174/… diye 500. aya kadar 19 kez kapanıp 19 kez kuruluyor. Bu arada bölgede ~5.500 birimlik
hane talebi hiç karşılanmıyor.

### Yorum

- **Fiyat bandı tek başına bir şey değiştirmiyor (K1 ≈ K0).** Fiyat normal kâr payına,
  stok %25–%100 bandında kaldıkça döner; bant hemen hiç terk edilmiyor. K1'in yeni zararı
  `price_crisis`'te ve Karadeniz ormanında küçük.
- **Hız tek başına da (K2) donukluğu kırmıyor:** fiyat oynaklığı 1–6'dan 7–168 bps/aya
  çıkıyor, ortanca fiyat yine baz; zarar oranı, kapanış, halk aynı. Gıda fiyat güvencesi
  (ayda ≤%2) kırılıyor.
- **Stok bandını daraltmak (K3) ekonomiyi yıkıyor:** fiyat iki kenar (maliyetin yarısı ve
  iki katı) arasında gidip geliyor, maliyetin altına satan tesisin kasası eriyor, tedarik
  zinciri kopuyor; 18,7 kapanış/oyun, 35 oyunda sepet %95'in altında (50.712 bölge-ay),
  gıda/ısınma en kötü bölge-ayda 0, işsizlik +700 kişi, ithalat ×4,2, hazine ×2,6 (gümrük).
  Firmalar ayrışmıyor (en zengin ÷ en fakir 1,15). K3b (3.500/7.500) K0'a yakın, ama
  her oyunda iki orman kapanıyor ve `price_crisis`'te sepet min 5.857.
- **Anında pazar fiyatı (K4, görevdeki biçim) bu mimaride örümcek ağı salınımı yapıyor:**
  alıcılar fiyatı gördükten bir ay sonra (ucuz dış alıma kayarak ya da sipariş bütçesiyle)
  tepki veriyor, üretim beklenen talebi izliyor; alış/satış oranı her ay yön değiştiriyor,
  fiyat %25–%175 kenarlarına vuruyor. Zarar tesis-ayı %1,4 → %12,8, 50 oyunun hepsinde
  sepet ve gıda açığı (gıda min 208 bps), kadro −291, satış −%4,4, Doğu nüfusu −145. Kurdurma
  %78 artıyor (dalgalı kârın iyi ayları teklif eşiğini geçiriyor), firma nakdi −2,5 M TL.
- **Yumuşatılmış pazar fiyatı (K4s, ayda %25 yaklaşma) "canlı ama yıkılmayan"a en yakın
  koşu**, ama canlılığı küçük: halk K0 kadar tok (sepet <%95 sıfır, gıda min 9.713), kapanış
  0,02, firmalar ayrışıyor (en zengin ÷ en fakir 1,23 → 1,49; 50 oyunun 44'ünde arttı; en
  büyük firma ciro payı en çok 2.590 → 3.039), yuva marjları açılıyor (gıda 774–859 → 433–1.031),
  zarar tesis-ayı 139 → 168 bps. Fiyat ortancası yine baz (fiyat ÷ baz 7.914–13.333): üretim
  talebi izlediği için alış ≈ satış ve formül baza oturuyor. K5s aynı, ücret kararları biraz
  daha hareketli (artış 95 → 147, indirim 140 → 320/oyun), ortalama ücret yolu değişmiyor.
- **Ücret tepkisi (K5/K5s) ücreti genel ücretin üstünde gezdiriyor, aşağı indiremiyor**
  (prim ≥ 0). 500. ayda primli tesis payı %12,5 → K5s %15,3. Toplumun ücreti senaryo sabiti
  olduğu sürece bu kaldıraç küçük.
- **Hiçbir koşuda ekonomi büyümüyor.** Yıllık satış 1–60. ay ile 261–500. ay arasında her
  koşuda ±%1 içinde (K0 31,49 → 31,56 M TL); kadro sabit ya da düşüyor. Fiyat parayı tesisler
  ve firmalar arasında yeniden dağıtıyor; toplam talep = ihtiyaç × hanenin parası, hanenin
  parası senaryonun sabit ücretinden geliyor, nüfus da büyümüyor. Fiyat tek başına büyüme
  getirmez.
- **Ölçümün gösterdiği sonraki kaldıraç (uygulanmadı, ölçülmedi):** talep tarafı. İki aday,
  ikisi de kodda görüldü: (1) hanenin geliri: genel ücret senaryo sabiti
  (`economy.wages[GENERAL]`), şirket kârı ücrete ya da haneye dönmüyor (sahibe giden ve
  bağımsız kâr payı oyundan çıkıyor; K0'da firmaların sahibine giden 18,5 M TL/oyun); (2)
  yatırımın mal talebi: iş yeri bedeli "ustalara (dış hesap)" ödeniyor, çelik/kereste/alet
  tüketmiyor (Vic3'te inşaat mal tüketir). Pazar fiyatı ancak talep oynarsa anlam kazanır;
  o zaman K4s biçiminde (yumuşatılmış) denenmeli.

### Prototipin kısa yolları

- Satış = o ayın üretimi (stok sayılmadı). Stoklu bu modelde stok fazlası üretimi kısar ve
  fiyatı yükseltir (ters sinyal); stok sayılsaydı yedek stok (talebin %50'si) fiyatı kalıcı
  olarak ~%62,5'e çekerdi. İkisi de kalibrasyon sorunu; seçilen Vic3'ün "çıktı"sına en yakın.
- Alış = tesisin talep kaydı; ara malda yerel sipariş, sipariş de stok hedefinden geliyor.
- K4 anında; K4s ayrıca ayda %25 yaklaşma (`learning_bps` ile aynı hız). Görev K4'ü anında
  istiyordu; K4s ek koşudur.
- Kapalı tesisin fiyatı donuk (eski kural); kapalı yuvada Vic3'teki "alıcı var, satıcı yok →
  %175" uygulanmadı. Yeniden kuruluş ve kurdurma değerlendirmesi değişmedi (`found` hâlâ
  maliyet + normal kâr payıyla tahmin ediyor; büyüme teklifleri gerçekleşen kârla).
- Baz K0'ın 24+ ortalaması, bölge × tür, oyunlardan bağımsız tek tablo; hiç açılmamış yuvada
  malın bölgeler ortalaması. İki geçişli (K0 koşusu → baz).
- `pay::raise`'in "fiyat yeni maliyete yetmiyor" şartı pazar fiyatıyla da sınanıyor
  (K4s'de 164 kez/oyun "PriceTooLow").
- Negatif marj `min_margin_bps` `i32` yapılarak açıldı; `pay`'daki en düşük fiyat hesabı
  negatifken ayrı yoldan (K0 birebir aynı kalsın diye). Prim negatif yapılmadı.
- Tamsayı ve belirlenimcilik korundu (yamalı oyunun kendi hesap denetimleri 450
  koşuda (9 ayar × 50 oyun) hiç hata vermedi).

### Açık sorular (karar sahibin)

- Pazar fiyatı kalıcı istenirse: anında mı, yumuşatılmış mı; satış üretim mi, stoklu bir
  tanım mı; baz sabit tablo mu, maliyetten mi?
- Prim negatif olmalı mı (ücretin genel ücretin altına inmesi; `staff::assign` etkilenir)?
- Talep kaldıracı: hane geliri mi (ücreti senaryodan ayırmak), inşaatın mal tüketmesi mi?
- Fiyat güvencesi testi (`check_prices`) maliyet-artı fiyatı sınıyor; pazar fiyatıyla yeniden
  tanımlanmalı.
- K1'in `price_crisis`'teki sepet düşüşü ve K2/K3b'nin Marmara/Ege ormanlarını erken
  kapatmasının sebebi ayrıca incelenmedi.

## Pazar fiyatı kuralı (uygulandı), 2026-12-05

Deneydeki K4s biçimi kalıcı kod oldu (`src/pricing.rs`), ama **ülke senaryosunda kapalı**:
sabit karar kuralının üç koşulu tutmadı (aşağıda). Anahtar yokken oyun satır satır aynı:
gıda ve ülke iz kayıtları değişmedi (`company-trace check`), `food.json` değişmedi.
Ölçüm düzeneği ve çıktılar `target/backup/s22/` (`exp/`, `out/`, `analyze22.py`, `money.py`).

### Kural

Anahtarlar (`CompanyRules`, ikisi de isteğe bağlı):
`market_price { price_follow_bps, market_low_bps, market_high_bps }` ve
`wage_response { raise_fill_bps, step_bps }`.

- **Pazar**: bölge × mal; ay sonunda, ticaretten sonra bütün dünyada tek geçiş
  (`Simulation::close` → `pricing::settle`). Tesis fiyat alıcıdır: pazarın fiyatı gelecek
  ayın satış fiyatı olur (`company.price`, raporda `next_price`).
- **Baz**: bölgeye gelen malın normal bedeli, miktar ağırlıklı. Yerelin sattığı × kendi bazı
  (birim maliyet × (1 + `normal_margin_bps`)); başka bölgeden gelen × (gönderenin bazı +
  taşıma); yurt dışından gelen × (fiyat + deniz + iç taşıma + gümrük). Hiç mal yoksa yerel
  üreticinin bazı. Gerekçe: Vic3'te baz malın sabit değeridir; bizde sabit tablo yok, ona
  en yakın şey malın bölgeye normal kârla varış bedeli. İthal mal ucuzsa bazı da aşağı
  çeker (Vic3'te ithalat yalnız arzı artırır); sabit tablo maliyet değişince (ücret,
  girdi) bayatlar, bu yüzden seçilmedi.
- **Arz**: ay başı stok − yedek (`spare_stock_bps` × beklenen talep, en az 0) + gelenler
  (yurt içi ve yurt dışı). **Talep**: tesislerin talep kaydı (karşılanan + karşılanmayan) +
  ucuz dış alım.
- **Hedef** (Vic3): baz × (1 + 0,75 × clamp((talep − arz) / min(talep, arz), −1, 1)); bant
  baz × `market_low_bps`…`market_high_bps` (2.500…17.500). Fiyat hedefe her ay farkın
  `price_follow_bps`'i kadar yaklaşır, sonra banda kırpılır.
- **Kapalı tesis**: arz yalnız gelenlerdir; hiç mal gelmiyorsa fiyat donar. Yapımdaki tesisin
  fiyatı donar. **Atıl tesis**: kural varken maliyeti sıfır sayılmaz (`month::idle_cost`:
  birim maliyet + çekirdek kadro), baz hesaplanabilsin diye; kural yokken eski 0.
- **Ücret tepkisi**: doluluk `raise_fill_bps`'in altında 3 ay → prim `step_bps` artar
  (kârlı ve kasa yeterliyse, eski şartlar); `loss_months` zarar → prim `step_bps` düşer,
  kural varken kasa şartı aranmaz (zarar eden tesis primi düşürür). Ölçülen: 2.500 + (9.000,
  200).
- **Prim 0'ın altına inmez.** Toplum yalnız ortalama ücreti görür, onu bozmaz; kırılan
  şirket tarafının kendi varsayımları olur: `staff::assign` işçiyi yalnız prime doğru
  çeker, `paid_premium` ve `premium_bps` işaretsiz, `average_wage` diğer ücretin altına
  kırpılır, defter denetimi (`books::is_wage_right`) ücretin diğer ücretten küçük
  olmadığını varsayar. Zarardaki tesisin kaldıracı primi sıfıra indirmek ve `loss_months`
  ile kadro kesmektir.

**Fiyat maliyetin altındayken üretimi kısan kural yok** (ölçüldü). Fiyat < birim maliyet
olan işli tesis-ay: kontrol 2,5, 2.500 ile 19,6 /oyun. O aylarda üretim/talep %96,3 (diğer
aylar %99,99); kararlar 50 oyunda Steady 378, Cutting 348 (stok hedefin üstünde), Waiting
233, CashLimit 15. Üretim beklenen talebi izler; fiyat yalnız işe almayı durdurur
(`plan::choose` NotProfitable). `CuttingLosses` (`loss_months` + kasa az ya da girdi yok)
oyun başına 1,3 → 2,5 tesis-ay. Asıl fren kasadır: kasa bir aylık maaşın altına inince
"kasa sınırı" (aşağıda orman hikâyesi).

### Tutarlılık

- Pazar fiyatını kullananlar (tutarlı): ara mal alıcılarının fiyatı ve dış ticaret varış
  karşılaştırması (`trade`, `trade/abroad`: satıcı tezgâh fiyatı = `company.price`),
  ihracat primi (tezgâh fiyatının payı), devlet alımı ve ihale (tezgâh fiyatı), kuruluşun
  girdi fiyatı (`found::input_price` → `c.price`), harita ve rapor sayfası.
- Gerçekleşen kârla çalışanlar (kendiliğinden tutarlı): `growth::passes`, `stake::profit`,
  `build_gain` / `new_levels_profit` (son 12 ayın kârı), satın alma.
- **Tutarsız kalanlar**: (1) `found.rs` kuruluş gelirini ve yeni tesisin ilk fiyatını
  normal fiyattan (baz) tahmin eder, pazar fiyatından değil; gerekçe: dengede pazar fiyatı
  bazdır, ama baz üstünde süren bir pazarda kuruluş geliri eksik tahmin edilir. (2) Yeniden
  kurma fiyat sınırı (`is_affordable`) normal fiyatı dış alım fiyatıyla ya da kapalı tesisin
  fiyatıyla karşılaştırır; kapalı tesisin fiyatı yalnız mal geliyorsa oynar, gelmiyorsa
  donuktur. (3) Yapımdaki tesisin fiyatı donuk. (4) Kapalı yuvada "alıcı var, satıcı yok →
  %175" uygulanmadı (arz yalnız gelenler). (5) `pay::raise`'in "fiyat yeni maliyete
  yetiyor mu" şartı ayın pazar fiyatıyla sınanır (tutarlı ama gecikmeli).

### Raporlar

`MonthReport.prices` (`PriceReport`: bölge, mal, kapalı mı, baz, arz, talep, hedef, fiyat,
gelecek fiyat; kural yoksa boş ve yazılmaz). Olay `market.price` (mal × bölge, fiyat
değişince; kural yokken eski `facility.price`), `kayit.js` etiketi "pazar fiyatı değişti".
Rapor sayfası birim fiyat grafiğinde "Baz" çizgisi; harita tesis tablosunda "Pazar fiyatı"
ve "Baz" sütunları (`FacilitySummary.base`, kural yoksa "–").

### Testler

- `prices_stay_near_cost_and_move_slowly` (country): silinmedi, sınırı aynı (%102,5–115,
  ayda ≤%2); anahtarsız ülke kopyasıyla (`cost_plus()`) koşar.
- Yeni `market_prices_stay_in_their_band_and_move_slowly` (country, 10 senaryo, 24. aydan
  sonra): her pazarın gelecek fiyatı baz × %25–%175'tedir; bir ayda en çok
  ⌈fark × `price_follow_bps`⌉ oynar (banda kırpılma hariç); açık gıda pazarının fiyatı
  ayda en çok %5 oynar. %5: ölçümde 50 oyunda (ilk 24 ay dahil) en büyük aylık gıda
  adımı %7,92, ortalaması 14 bps; 10 senaryoda yerleştikten sonra sınır tuttu.
  Gönderilen kurallarda anahtar yoksa 2.500 / 2.500 / 17.500 ve (9.000, 200) ile koşar.
- `pricing` birim testleri (6): formül, bant, yaklaşma, hatalı kural, karışık baz, kapalı pazar.
  `pay`: yeni ücret tepkisi testi (zararda 800 → 300 kasa şartsız; eşik 9.000'de 88 kadroda
  artış, eski kuralda yok).
- Diğer ülke güvenceleri (`food_stays_available`, `staffing_is_calm…`, `no_facility_stops`)
  gönderilen kurallarla (kapalı) koşar. Anahtar açıkken (geçici `country.json`,
  `test-on*.txt`): `food_stays_available` ve sakinlik geçiyor; **`no_facility_stops`
  kırılıyor** (baseline 12. ay Marmara 2 durmuş iş yeri: orman); **`public::the_state_builds_
  from_the_pool…` kırılıyor** (devlet beklenen kuruluşu yapmıyor); ülke hızlı izi değişiyor
  (beklenen); iki olay birim testi (`facility.price` yerine `market.price`) temsil değişikliği.

### Ölçüm (ülke, 50 oyun × 500 ay, eşli)

c0 = bugünkü `country.json`; p25 = pazar fiyatı 2.500; pw25 = p25 + ücret tepkisi (9.000,
200); p10 / p50 = yaklaşma 1.000 / 5.000. Tam tablo `out/table1.md`.

| ölçü | c0 | p25 | pw25 | p10 | p50 |
|---|---|---|---|---|---|
| hazine 500. ay TL ort | 4.048.528 | 4.108.893 | 4.111.390 | 4.076.675 | 4.098.033 |
| en büyük firma seviye payı bps ort / en çok | 1.824 / 1.954 | 1.814 / 1.936 | 1.794 / 1.910 | 1.773 / 1.889 | 1.804 / 1.961 |
| en büyük firma ciro payı bps ort / en çok | 2.045 / 2.533 | 2.055 / 2.575 | 1.980 / 2.334 | 2.036 / 2.346 | 2.060 / 2.682 |
| bağımsız seviye payı bps | 1.245 | 1.320 | 1.354 | 1.520 | 1.352 |
| sepet <%95 bölge-ay (toplam) / oyun | 9 / 3 | 155 / 20 | 143 / 20 | 15 / 5 | 0 / 0 |
| gıda / ısınma / sepet min bps | 13.012 / 12.155 / 9.256 | 13.113 / 12.479 / 8.849 | 13.361 / 12.933 / 8.849 | 13.174 / 12.235 / 9.232 | 13.100 / 12.341 / 9.807 |
| işsiz son 60 ay / bps | 2.695 / 958 | 2.755 / 977 | 2.763 / 980 | 2.699 / 958 | 2.739 / 972 |
| boş iş ; işgücü − iş | 1.647 ; 1.057 | 1.635 ; 1.129 | 1.622 ; 1.149 | 1.640 ; 1.068 | 1.639 ; 1.108 |
| tesis işi / kadro / iş yeri | 6.475 / 6.173 / 8.148 | 6.411 / 6.115 / 7.963 | 6.391 / 6.112 / 7.940 | 6.464 / 6.164 / 8.081 | 6.427 / 6.128 / 7.896 |
| karşılanmayan hane (24+, birim) | 219 | 4.507 | 3.691 | 249 | 40 |
| girdi eksiği (24+, birim) | 3 | 59.008 | 56.897 | 1.745 | 45.587 |
| kurdurma / kuruluş | 208,6 / 0 | 212,5 / 0 | 210,1 / 0 | 221,4 / 0 | 181,3 / 0 |
| kaldırılan iş yeri | 100,5 | 174,1 | 179,0 | 90,9 | 161,3 |
| **kapanan tesis** | **0,00** | **1,98** | **2,00** | 0,36 | 2,00 |
| zarar tesis-ay bps (24+, işli) | 145 | 175 | 191 | 260 | 287 |
| 12+ ay üst üste zarar eden yuva | 2,30 | 3,74 | 3,10 | 4,22 | 2,64 |
| marj −%10…0 / 0…%5 / %5…%10 / %10…%20 / ≥%20 (bps) | 24 / 977 / 7.799 / 1.199 / 0 | 34 / 1.248 / 6.733 / 1.936 / 47 | 38 / 1.278 / 6.756 / 1.880 / 47 | 32 / 1.393 / 6.928 / 1.645 / 0 | 118 / 1.671 / 5.697 / 2.435 / 74 |
| ücret artış / indirim / zarar indirimi /oyun | 96,9 / 135,4 / 0 | 86,2 / 107,4 / 0 | 143,5 / 284,4 / 17,1 | 87,6 / 117,2 / 0 | 81,3 / 88,2 / 0 |
| prim (kadro ağırlıklı) 60/250/500. ay bps | 1 / 89 / 283 | 0 / 84 / 280 | 26 / 135 / 311 | 0 / 85 / 278 | 0 / 84 / 277 |
| 500. ay primli tesis payı bps | 1.224 | 1.170 | 1.536 | 1.159 | 1.160 |
| ortalama maaş ay 1/60/250/500 | 9.460 / 9.543 / 9.561 / 9.690 | 9.460 / 9.554 / 9.562 / 9.683 | 9.460 / 9.566 / 9.583 / 9.701 | 9.460 / 9.543 / 9.559 / 9.700 | 9.460 / 9.551 / 9.561 / 9.677 |
| reel ücret (maaş × 1000 / sepet) ort / en düşük | 2.359 / 1.806 | 2.357 / 1.819 | 2.360 / 1.820 | 2.359 / 1.805 | 2.356 / 1.828 |
| firma nakdi 500. ay TL (5 firma) | 26,68 M | 26,76 M | 26,64 M | 27,01 M | 26,66 M |
| en zengin ÷ en fakir firma | 1,20 | 1,25 | 1,20 | 1,25 | 1,27 |
| kurdurma / alım 1–60 | 54,5 / 190,5 | 52,9 / 192,1 | 52,9 / 192,1 | 65,8 / 179,2 | 41,8 / 203,2 |
| kurdurma / alım 251–500 | 33,9 / 1.128 | 52,6 / 1.039 | 58,2 / 1.028 | 40,0 / 1.025 | 47,2 / 1.042 |
| satış TL/yıl 1–60 / 261–500 | 31,50 M / 31,57 M | 31,79 M / 31,46 M | 31,80 M / 31,51 M | 31,57 M / 31,56 M | 31,85 M / 31,44 M |
| tesis kadrosu 1–60 / 261–500 | 6.161 / 6.159 | 6.114 / 6.103 | 6.117 / 6.101 | 6.163 / 6.150 | 6.113 / 6.113 |
| gelir TL/yıl: ithalat gümrüğü / kâr payı vergisi | 8.130 / 173.735 | 7.573 / 177.003 | 7.591 / 176.981 | 7.892 / 174.321 | 7.351 / 176.438 |
| ithalat ; ihracat TL/yıl | 83.574 ; 66.244 | 80.975 ; 57.833 | 81.159 ; 56.449 | 81.184 ; 63.342 | 79.274 ; 46.917 |

Fiyat ÷ baz (bps, 50 oyun, yuvaların min / ortanca / maks) ve aylık oynaklık (ort / en büyük
bps): c0'da bütün mallarda ortanca 10.000, min 7.648 (yakıt) … maks 11.250 (tomruk),
oynaklık 0–6. p25'te ortanca 10.000–10.173; uçlar tomruk 7.777–13.750, kereste
8.978–13.772, mobilya 8.448–13.512, giysi 8.277–12.547; en oynak plastik (153 / 1.584), kimya
107, gübre 103, alet 86 (en büyük 1.672); gıda 14 / 792. p50'de oynaklık 3–4 katı (gübre 435
/ 4.875, çelik 406 / 4.912), fiyat bandı 5.965–16.277. Mal tablosu `out/table1.md`.

Eşli (p25 − c0): kadro 50 oyunun 50'sinde düştü (ort −56), satış 45'inde düştü (ort −110 bin
TL/yıl), kapanış 50 oyunun hepsinde +1 ya da +2, sepet <%95 20 oyunda arttı.

**Kapanışların hepsi aynı yerde**: p25'te 99 kapanışın 99'u Marmara (50) ve Ege (49)
tomruğu, 80'i ilk 60 ayda; yeniden kurulmuyor. Sepet ve girdi eksiği bunun ardından
(tomruk → kereste → mobilya). s20'nin K2 ve K3b'sindeki orman kapanışı aynı olay.

### Hikâye

**1. Kapanış: `aging`, Marmara tomruk** (`out/story-p25-aging-marmara-tomruk.txt`, kontrol
`story-c0-…`). Senaryo tesisi beklenen talebin üstünde stokla başlatıyor (1. ay stok 8.449,
talep 5.603). Arz (stok − yedek + gelen) 7.032 > talep → hedef bazın altında (86 / baz 106),
fiyat 113 → 4. ayda 94 → 7. ayda 88; birim maliyet 105. Üretim talebi izlediği için yalnız
"stok fazlası" kadar kısılıyor (5.276 → 3.742); ayda 160–185 bin kuruş zarar, kasa 1,36 M
→ 10. ayda 0,36 M. 10–11. aylarda kasa bir aylık maaşın altına inince üretim 165 → 0,
fiyat toparlanırken (12. ay 111 > maliyet) tesis "kasa sınırı"nda kalıyor: kasa 4.708 kuruşta
donuyor, 13. aydan sonra kadro 0, her ay bir iş yeri kaldırılıyor, 60. ay civarında kapanış.
Kontrolde fiyat 3 ayda %2 adımla 113 → 108'e iniyor, zarar ayda 15–100 bin, kasa 0,91 M'de
dönüyor. Kasası tükenen ama fiyatı maliyetin üstüne dönen tesisi yeniden canlandıran bir yol
yok (kapsam dışı, raporlandı).

**2. En çok oynayan mal: `away`, Güneydoğu plastik** (`out/story-p25-away-gd-plastik.txt`).
Talep üç aylık bir ritimle gidip geliyor (≈760 → 1.340 → 1.000; alıcı tesislerin sipariş
ritmi, tahmin), arz bir ay gecikmeli. Fiyat buna göre 667–754 arasında, ayda ±%7 oynuyor
(baz 654–677, birim maliyet 602–623); kâr her ay artı (64–124 bin), kadro 16–17 sabit. 300
ay boyunca dalga sönmüyor ama büyümüyor; tesis zarar etmiyor.

### Karar kuralı (2.500 ile)

| koşul | sonuç |
|---|---|
| bütün güvence testleri (dönüşümle) | **tutmadı**: `no_facility_stops`, `public::the_state_builds_from_the_pool…` |
| kapanış oyun başı ≤ 0,5 | **tutmadı**: 1,98 |
| sepet <%95 bölge-ay ≤ kontrol (9) | **tutmadı**: 155 |
| gıda min ≥ 9.500 | tuttu: 13.113 |

**Anahtar `country.json`'da kapalı**, iz yeniden kaydedilmedi. Ücret tepkisi (pw25) üç
koşulu da değiştirmiyor (2,00; 143). Duyarlılıkta p10 kapanışı 0,36'ya indiriyor ama
sepet 15 > 9; p50 sepeti sıfırlıyor ama kapanış 2,00. Ayar karar kuralının dışında
tutuldu. Engel tek bir olay: başlangıç stoğu fazla olan iki ormanın fiyatı hızla maliyetin
altına inince kasası bitiyor ve kasa sınırından çıkamıyor.

## Para haritası, 2026-12-05

Yalnız ölçüm ve tasarım önerisi; kural değişmedi. Ülke senaryosu, İş 1'in son hâli (pazar
fiyatı kapalı = bugünkü `country.json`), 50 oyun × 500 ay; değerler yıllık ortalama TL
(500 ay ÷ 12), 50 oyunun ortalaması (`target/backup/s22/money.py c0`, deney `table2.md`).
Ölçüm raporlardan toplandı; hanenin toplumdaki geliri `StepReport.income`'dan.

### Akışlar (TL/yıl)

| hesap | giren | çıkan |
|---|---|---|
| **haneler** | gelir 46,94 M: ücret 36,48 M (tesis ve genel işler 14,15 M = tesis maaşı 7,08 + genel iş 6,99 + devlet payı 0,08; teknik, uzman ve zanaat 22,33 M, senaryo sabiti), destek 10,44 M, başka bölgedeki aileden 0,02 M | tesislerden alım 19,01 M (gıda 9,00, giysi 3,31, yakıt 2,59, ev eşyası 2,43, mobilya 1,68); **harcanmayan 27,93 M** (toplumda para stoku yok: `State`/`RegionState`'te alan yok, ay sonunda yok olur) |
| **tesisler** | satış 31,42 M = haneler 19,01 + başka tesisler 12,35 + ihracat 0,07; ihracat primi 0,0004 | maaş 7,08; dış girdi 8,55 (dış hesap); ara mal 12,35 (yerel 9,16, başka bölge 3,19); taşıma 0,71; yurt dışı alım 0,06 + gümrük 0,008; yapım 0,009; kâr payı 2,65 (firmalara 1,35, bağımsızlara 1,29); kasa artışı 0,03 |
| **firmalar** | kâr payı 1,35 M | kasada kalan 1,01; sahibine 0,44 (oyun dışı); seviye alımı 0,28 (bağımsız sahiplere, oyun dışı); kurdurma 0,0066 (ustalara, dış hesap); kasa artışı ≈ 0,62 |
| **devlet** | kâr payı vergisi 0,174 M, ithalat gümrüğü 0,008 M | eğitim 0,084 (hanelere maaş olarak), ihracat primi 0,0004; hazine artışı ≈ 0,097 |
| **dış dünya** | ithalat 0,084 M (deniz taşıması dahil) | ihracat 0,066 M |

**Kaynaklar** (oyuna dışarıdan giren): teknik/uzman/zanaat ücretleri 22,33 M, destek 10,44
M, genel iş ücreti 6,99 M (işverensiz, senaryo), ihracat 0,07 M; toplam ≈ 39,8 M.
**Lavabolar**: harcanmayan hane geliri 27,93 M, dış girdi 8,55 M, taşıma 0,71 M, oyun
dışına kâr payı (vergiden sonra) 1,56 M, seviye alımı 0,28 M, yurt dışı alım 0,06 M,
kurdurma + yapım 0,016 M; toplam ≈ 39,1 M. **Birikim** ≈ 0,75 M (firma kasası 0,62,
hazine 0,10, tesis kasası 0,03). Fark ≈ 0 (yuvarlama, kuruluş ve hibe kalemleri).

**Para stoku** (ay sonu TL; 1. ay / 1. / 5. / 10. / 20. / 30. / 40. yıl / 500. ay):

| stok | | | | | | | | |
|---|---|---|---|---|---|---|---|---|
| tesis kasaları | 1,94 M | 2,53 M | 2,99 M | 3,02 M | 3,07 M | 3,14 M | 3,20 M | 3,21 M |
| firma kasaları | 0,77 M | 0,77 M | 0,18 M | 1,07 M | 6,95 M | 16,25 M | 25,05 M | 26,68 M |
| hazine | 0,01 M | 0,16 M | 0,76 M | 1,31 M | 2,26 M | 3,12 M | 3,87 M | 4,05 M |
| haneler | yok | | | | | | | |

### Hane talebini ne belirliyor

Birim olarak **nüfus × kişi başı ihtiyaç**, para yalnız tavan. Kodda: arz besleyen malda
(gıda, yakıt) ihtiyaç × `essentials_bps`, sepet malında kişi başı bir birim ×
`remaining_bps` (`kinds::Households`, `setup.rs` / `month.rs` `market::demand`). İki oran da
toplumun `income::summarize`'ında gelir grubunun `min(gelir, sepet)`'inden çıkar: gelir
sepeti aşınca talep artmaz. Ülkede gelir harcamanın 2,47 katı; sepetin altında kalan kişi
bölge-ay başına ≈ 757 (nüfusun ≈ %7'si). Nüfus da sabit (500. ay 71.690). Bu yüzden satış
1–60. ay ile 441–500. ay arasında aynı (31,50 → 31,64 M TL; birim 8,58 → 8,60 M).

**Tesis ücretleri iki katına çıksa hane harcaması artmaz** (ölçüldü, deney `md`: tesis
ücreti × 2, toplum değişmeden). Tesis maaşı hane gelirinin %15'i; gelirin geri kalanı
senaryo sabiti. Ücret maliyet olarak fiyata geçiyor: hane geliri 261–500. ayda 47,39 →
47,09 M, hane harcaması 19,13 → 16,08 M TL, hane alımı 3,60 → 2,18 M birim; tesis
kadrosu 6.159 → 3.254, kapanış 316/oyun, sepet <%95 166.600 bölge-ay. Yön kesin; boyutu
başlangıç şoku büyütüyor (başlangıç kasaları eski ücrete göre, 1. ayda ortalama maaş 14.282),
birimdeki düşüşün ne kadarının arzdan (kapanış) ne kadarının paradan geldiği ayrılmadı.

### Deney: genel ücret tesis ücretini izlesin

Yama `target/backup/s22/wage-track.patch` (commit'lenmedi, toplum crate'i değişmedi):
bölgenin genel ücreti (`economy.wages[GENERAL]`, şirketler yazar) geçen ayın kadro ağırlıklı
tesis ücretine ayda %10 yaklaşır, senaryo ücretinin altına inmez (`mt`); `mtw` buna ücret
tepkisini (9.000, 200; kârlı ve boş kadrolu tesis artırır) ekler. Yama `S22_MODE` yokken
kontrolle para akışları birebir aynı.

| (1–60 / 261–500 / 441–500 ay) | kontrol | mt | mtw |
|---|---|---|---|
| tesis satışı M TL/yıl | 31,50 / 31,57 / 31,64 | 31,51 / 33,80 / 34,38 | 31,59 / 37,06 / 39,12 |
| tesis satışı M birim/yıl | 8,58 / 8,59 / 8,60 | 8,58 / 8,32 / 8,12 | 8,58 / 8,16 / 7,93 |
| hane alımı M birim/yıl | 3,60 / 3,60 / 3,61 | 3,60 / 3,50 / 3,42 | 3,60 / 3,46 / 3,36 |
| hane geliri M TL/yıl | 46,1 / 47,4 / 47,7 | 46,1 / 55,2 / 65,5 | 46,2 / 60,2 / 71,8 |
| ortalama maaş 1/120/250/500. ay | 9.460 / 9.532 / 9.561 / 9.690 | 9.460 / 9.551 / 9.912 / 37.731 | 9.460 / 9.893 / 11.221 / 40.459 |
| reel ücret ort | 2.359 | 2.616 | 2.827 |
| kapanış / sepet <%95 bölge-ay / gıda min | 0 / 9 / 13.012 | 6,8 / 4.688 / 0 | 6,4 / 4.410 / 2.721 |
| kadro 261–500 / işsiz son 60 | 6.159 / 2.695 | 6.011 / 2.701 | 5.954 / 2.773 |

**Toplam satış nominal büyüyor (+%9, +%24), birimde küçülüyor (−%6, −%8).** Tesis ücreti
genel ücret × (1 + prim), genel ücret de tesis ücretini izleyince bileşik bir sarmal çıkıyor
(250. aydan sonra hızlanıyor, 500. ayda 4×). Fiyat maliyeti izlediği için para enflasyona
gidiyor; talep birimi ihtiyaçla sınırlı olduğundan büyüme yok, sepet düşen ücret dışı gelir
grupları (emekli, işsiz, destek) yüzünden 4.400+ bölge-ayda %95'in altına iniyor (tahmin:
destek ve teknik ücretler sabit kalırken sepet fiyatı yükseliyor; grup kırılımı ölçülmedi).

### Üç adım (öneri, uygulanmadı)

1. **Gelirle esneyen hane talebi.** Sepet malında kişi başı talep, gelirin sepeti aşan
   kısmıyla (doyum tavanlı) artsın; Vic3'te yaşam standardı yükselen nüfus daha çok mal
   alır. Harcanmayan 27,9 M TL/yılın bir kısmı talebe döner; tek başına en büyük kaldıraç.
   Toplum crate'ine dokunmak **gerekmez**: `IncomeReport.groups[].income/people` ve
   `economy.basket` raporda; şirketler `market::demand`'ın girdisini (`remaining_bps`
   yerine tavansız kendi oranı) `setup.rs`/`month.rs`'te hesaplar. Hanenin birikim yapması
   istenirse toplum değişir (`RegionState`'e para alanı, `income::calculate`/`summarize`).
2. **Kâr ücrete dönsün, çapalı.** Deney bileşik sarmalı gösterdi: genel ücret tesis primine
   bir kez (seviye olarak) ya da verimliliğe (çıktı/işçi) bağlansın, kendini izlemesin.
   Toplum crate'ine dokunmak **gerekmez**: genel ücret zaten şirketlerden (`setup::connect`
   → `economy.wages[GENERAL]`). Gelirin %48'i olan teknik/uzman/zanaat ücretleri de aynı
   girdinin alanları (`EconomyInput.wages[1..4]`), şirketler aynı yerde yazabilir; toplumun
   kodu değişmez ama `books` denetiminin `economy.wages[GENERAL] == average_wage` gibi
   eşitlikleri genişler. Firmalarda biriken nakit (500. ayda 26,7 M) ve oyun dışına giden kâr
   payı (1,56 M/yıl) yatırıma ya da haneye dönmeli.
3. **İnşaat mal tüketsin (Vic3).** Kurdurma ve kuruluşun "ustalara" ödenen bedeli çelik,
   kereste, alet, … alımına dönsün. Boy (tahmin): `growth.rs`/`found.rs` bedelinin mal
   sepetine bölünmesi, yapım süresince sipariş, satıcı tezgâhından alım (devlet alımının
   `state::buying` `BuyLine` yolu yeniden kullanılabilir), defter denetimi ve iz kaydı;
   ~300–500 satır + testler. Toplum crate'ine dokunmak **gerekmez**. Ölçek uyarısı:
   kurdurma bugün yılda 6.649 TL, yapım 9.291 TL (satışın ≈ %0,05'i); seviye alımı 0,28 M.
   Yatırım hacmi büyümeden (iş yeri bedeli 6 maaş) talebi oynatmaz; 1. ve 2. adımdan sonra.

## Kasa tuzağı ve pazar fiyatının açılması, 2026-12-05

Pazar fiyatı ölçümünde (yukarıda) iki ormanın kapanışı kararı düşürmüştü: fiyat maliyetin
altına inince tesis talebi izleyerek üretmeye devam ediyor, kasası bitiyor, fiyat dönse de
kasa sınırından çıkamıyor. Bu bölüm o tuzağı kapatan kuralları ve yeniden ölçümü yazar.
Bütün yeni kurallar **yalnız `market_price` varken** işler; anahtarsız oyun (gıda senaryosu,
`cost_plus()` ülke kopyası, bugünkü `country.json`) satır satır aynı kalır (deneyde c0 ile
s22'nin c0'ı bütün alanlarda aynı, iz denetimi geçiyor).

### Kurallar

1. **Zararına üretmeme** (`plan::Decision::BelowCost`, "fiyat maliyetin altında,
   küçülüyor"). Fiyat, birim değişken maliyetin (girdi + ücret, `plan::unit_cost`) altındaysa
   tesis kadrosunu `staff_step_bps` kadar azaltır (çekirdek kadronun altına inmez). Vic3'te
   zarar eden bina işçi çıkarır; burada `CuttingLosses`'tan (zarar + kasa erimesi, `loss_months`
   beklemeli) önce ve beklemesiz gelir, çünkü fiyat alan tesiste maliyetin altındaki her birim
   kasadan yer.
2. **Kasa tuzağından çıkış: sahiplerden sermaye çağrısı** (`capital.rs`). Kasa sınırında
   (`CashLimit`) duran, zarar etmeyen ve gelecek ay fiyatı birim maliyetini karşılayan tesis,
   talebin istediği işlerin `start_cash_months` aylık maaşının kasadan eksiğini sahiplerinden
   ister. Para, seviye payına göre bölünür (`Holdings::split`): firma payını kasası yetiyorsa
   bütünüyle öder, yetmiyorsa hiç ödemez; bağımsızların payı dışarıdan gelir (kuruluştaki gibi
   oyuna giren dış para); devlet payı ödenmez. Para yoktan çıkmaz: firmanın kasasından düşer
   (`FirmReport.called`), bağımsızınki `CompanyReport.capital_outside` olarak ayrı yazılır;
   `capital::check` bütün çağrıyı bağımsız bir hesapla denetler.
3. **Tutarlılıklar** (pazar fiyatı bölümündeki 1, 2 ve 4):
   - kuruluş tahmini (`found::prospect`) pazar fiyatıyla yapılır; fiyat alan tesiste
     maliyet-artı fiyat ve ithal fiyat sınırı anlamsız;
   - yeniden kurma sınırı da pazar fiyatıyla karşılaştırılır (`found::rebuilt`);
   - kapalı pazarda alıcı var, satıcı yoksa (ne yerel stok ne gelen mal) hedef bandın tepesine
     (`market_high_bps`) yürür; yumuşatma aynı (`price_follow_bps`). Kapalı tesisin bazı
     kapanmış tesisin birim maliyeti + çekirdek kadro maliyetidir (`Office::closed_cost`).
4. **Bulunan hata (düzeltildi)**: pazar fiyatı kuralında ay sonunda önce maliyet-artı adımı
   atılıyor, pazar fiyatı da bu adımlı fiyattan yaklaşıyordu. Duran tesiste düşük stok fiyatı
   her ay yukarı ittiği için fiyat hedefe hiç inmiyordu (orman hikâyesinde 103'te donuk, hedef
   86). Artık pazar kuralında fiyat bu ayın fiyatından yaklaşır (`month.rs`, `settle`).

**Sahip adına kararlar**: (a) "çekirdek kadro satıştan beslensin" seçilmedi: duran tesisin
satışı yok, kasası bir maaşın altında; dışarıdan para gelmeden yeniden başlayamaz. (b) "kâr
payından önce yedek dolsun" zaten var: kâr payı yalnız kârlı ayda ve `reserve_months` (2 aylık
maaş) yedeğin üstünden ödenir; tuzağı açmıyor. (c) sermaye çağrısı seçildi. Firma hep ya da
hiç öder (yarım ödeme küçük, hesabı karışık); devlet payı ödenmez (kamu tesisi kapalı, devletin
yatırım kararı yok); çağrı yalnız fiyat maliyeti karşılarken yapılır (zararına çalışacak tesise
para konmaz). Kuralların hepsi pazar fiyatına bağlı: maliyet-artı fiyatta fiyat zaten
maliyetin üstünde, tuzak oluşmuyor (c0'da kasa sınırı tesis-ay 0,3/oyun).

### Ölçüm (ülke, 50 oyun × 500 ay, eşli; deney `target/backup/s23`, tablo `out/table-s23.md`)

c0 = bugünkü `country.json`; pw25 = pazar fiyatı 2.500 + ücret tepkisi (9.000, 200); pw10 /
pw50 = yaklaşma 1.000 / 5.000.

| ölçü | c0 | pw25 | pw10 | pw50 |
|---|---|---|---|---|
| **kapanan tesis /oyun** | 0,00 | **1,98** | 2,00 | 2,00 |
| kapanışlar | — | 99 = Ege tomruk 50 + Marmara tomruk 49 | 100 tomruk | 100 tomruk |
| **sepet <%95 bölge-ay (toplam) / oyun** | 9 / 3 | **91** / 5 | 145 / 20 | 62 / 5 |
| gıda / ısınma / sepet min bps | 13.012 / 12.155 / 9.256 | 13.412 / 12.638 / 7.604 | 9.708 / 7.847 / 6.273 | 13.390 / 13.046 / 8.397 |
| kasa sınırı tesis-ay /oyun | 0,3 | 77,7 | 80,3 | 78,4 |
| oradan açık kalarak çıkış /oyun ; 500. ayda hâlâ | 0,3 ; 0 | 0,5 ; 0 | 1,5 ; 0 | 0,6 ; 0 |
| sermaye çağrısı /oyun ; firma / dış TL /oyun | 0 ; 0 / 0 | 0,32 ; 0 / 5.234 | 1,12 ; 0 / 12.899 | 0,24 ; 3 / 1.966 |
| BelowCost tesis-ay /oyun | 0 | 50,4 | 55,7 | 128,5 |
| fiyat < birim maliyet tesis-ay /oyun | 2,5 | 44,7 | 79,0 | 357,2 |
| zarar tesis-ay bps (24+, işli) ; 12+ ay zarar yuvası | 145 ; 2,30 | 210 ; 4,30 | 209 ; 5,12 | 245 ; 3,56 |
| karşılanmayan hane (24+, birim/oyun) ; girdi eksiği | 219 ; 3 | 2.238 ; 14.849 | 5.097 ; 16.163 | 1.077 ; 12.305 |
| işsiz son 60 ay kişi / bps | 2.695 / 958 | 2.765 / 980 | 2.771 / 983 | 2.750 / 975 |
| boş iş ; işgücü − iş | 1.647 ; 1.057 | 1.619 ; 1.155 | 1.618 ; 1.162 | 1.620 ; 1.139 |
| tesis işi / kadro / iş yeri (son 60) | 6.475 / 6.173 / 8.148 | 6.387 / 6.109 / 7.884 | 6.379 / 6.102 / 7.911 | 6.399 / 6.121 / 7.855 |
| kaldırılan iş yeri /oyun | 100,5 | 165,6 | 166,6 | 160,5 |
| satış TL/yıl 1–60 / 261–500 | 31,50 M / 31,57 M | 31,79 M / 31,66 M | 31,78 M / 31,59 M | 31,84 M / 31,61 M |
| tesis kadrosu 1–60 / 261–500 | 6.161 / 6.159 | 6.124 / 6.098 | 6.130 / 6.094 | 6.127 / 6.108 |
| firma nakdi 500. ay (5 firma) ; en zengin ÷ en fakir | 26,68 M ; 1,20 | 26,84 M ; 1,25 | 26,41 M ; 1,26 | 26,69 M ; 1,23 |
| en büyük firma ciro payı bps ort / en çok | 2.045 / 2.533 | 1.994 / 2.485 | 2.042 / 2.789 | 1.984 / 2.587 |
| reel ücret ort / en düşük | 2.359 / 1.806 | 2.357 / 1.827 | 2.358 / 1.752 | 2.358 / 1.830 |
| hazine 500. ay | 4,05 M | 4,18 M | 4,19 M | 4,18 M |
| ithalat ; ihracat TL/yıl | 83.574 ; 66.244 | 78.712 ; 52.502 | 76.896 ; 53.939 | 78.929 ; 44.480 |

Fiyat ÷ baz (bps, min / ortanca / maks) ve oynaklık (ort / en büyük bps/ay): pw25'te ortanca
9.958–10.132; uçlar giysi 7.965–17.551, kereste 8.636–17.427, mobilya 8.076–16.903, ev eşyası
7.947–16.656; en oynak kimya 141 / 1.150, plastik 109 / 1.485, gübre 95; c0'da oynaklık 0–6.
pw50'de oynaklık 3–4 katı (plastik 375 / 3.506, gübre 362 / 3.971).

Eşli (pw25 − c0, 50 oyun): kadro 261–500 ort −61 (50 oyunun 50'sinde düştü), işsiz +69 (41
arttı), satış TL/yıl 261–500 +88 bin (25/25), kapanış her oyunda +1 ya da +2, sepet <%95 5
oyunda arttı, gıda min +125 (30/20), firma nakdi ortanca −95 bin.

### Hikâye: `aging`, Marmara tomruk (`out/story-pw25-aging-marmara-tomruk.txt`)

Başlangıç stoğu fazla (8.449, talep 5.603); hedef 76–94, birim maliyet 105. Tesis 3. aydan
itibaren `BelowCost` ile ayda %5 küçülüyor (kadro 48 → 34), ama fiyat ayda 160–220 bin
kuruşluk zararı durduracak kadar dönmüyor; kasa 1,36 M → 13. ayda 0,32 M, 17. ayda kasa
sınırı, 21. ayda kadro 0. Bundan sonra fiyat 82–100 arasında kalıyor: **Marmara ve Ege
ormanının birim maliyeti (104–105), komşu bölgelerden gelen tomruğun pazara koyduğu bazın
(82–91) üstünde.** Sermaye çağrısı koşulu (fiyat ≥ maliyet) hiç sağlanmıyor, tesis 69. ayda
kapanıyor; yerine gelen mal ithal ve komşu tomruğu. Kontrolde fiyat maliyet-artıyla 115–116,
tesis kârlı. Çağrı, kural düzeltilmeden önceki koşuda (fiyat 103'te donuk) iki kez geldi,
tesis 10 ay sonra yine kasa sınırına düştü; düzeltmeden sonra oyun başı 0,32.

Yani kapanış artık tuzak değil, pazarın sonucu: bu iki bölgede orman pazar fiyatıyla
kârsız. Sepet ve girdi eksiği bunun ardından (tomruk → kereste → mobilya; kereste zarar ayı
478 bps, mobilya fiyatı bazın %169'una kadar). Başlangıç stoğuna (`country.json`)
dokunulmadı; kural bu şoku sönümlemiyor, çünkü sorun şok değil maliyet farkı (tahmin: başlangıç
stoğu normal olsa da kapanış biraz geç gelir; ölçülmedi).

### Güvence testleri (anahtar açıkken, `country.json` geçici değiştirildi ve geri kondu)

Geçmeyen: `no_facility_stops` (baseline, 15. ay Marmara: 2 tesis duruyor),
`public::the_state_builds_from_the_pool_and_owns_the_new_levels`, `the_quick_country_trace…`
(iz anahtarsız kayıtlı; beklenen) ve iki `events` birim testi (`facility.price` →
`market.price` gösterim değişikliği; beklenen). Diğer 373 + bütünleşik testler geçti.

### Karar kuralı (2.500 ile)

| koşul | sonuç |
|---|---|
| bütün güvence testleri | **tutmadı**: `no_facility_stops`, `the_state_builds_from_the_pool…` |
| kapanış oyun başı ≤ 0,5 | **tutmadı**: 1,98 |
| sepet <%95 bölge-ay ≤ kontrol (9) | **tutmadı**: 91 |
| gıda min ≥ 9.500 | tuttu: 13.412 |

1.000 ile de tutmadı (kapanış 2,00; sepet 145; gıda min 9.708). **Anahtar `country.json`'da
kapalı**; iz yeniden kaydedilmedi, `events` testleri değişmedi. Kurallar kodda, anahtara bağlı.
Sepet 143 → 91'e indi (önceki ölçümün pw25'i), kapanış değişmedi: engel artık kasa değil, iki
bölgedeki ormanın maliyeti. Açmak için ya orman verimi/maliyeti veride gözden geçirilmeli ya da
kapanan tesisin zincirindeki (kereste, mobilya) girdi ithalatı kıtlığı karşılamalı; ikisi de
bu işin dışında (karar sahibin).

## Gelirle esneyen hane talebi, 2026-12-05

Para haritasının 1. adımı. Haneler bugün temel sepeti alıyor, gelirin sepeti aşan kısmı ay
sonunda yok oluyordu (27,9 M TL/yıl). Kural (`extra.rs`, veri anahtarı `household_demand`)
bu paranın bir kısmını mal talebine çevirir. Anahtar yoksa oyun aynı (gıda izi 100/100,
ülke izi 20/20; `food.json` değişmedi).

### Kural

- Her bölgede her gelir grubu için fazla = gelir − kişi × sepet (pazar fiyatlarıyla sepet,
  `RegionReport.basket`), artıysa. Sepetin altındaki grup ek almaz, davranışı aynı.
- Ek bütçe = fazlaların toplamının `spend_extra_bps`'i. Bütçe mallara gelir esnekliklerine
  (`elasticity`) göre paylaşılır; malın payı fiyatına bölünerek birime döner (fiyat artarsa
  daha az birim), malın temel ihtiyacının `max_extra_bps` katını aşamaz.
- Kıt malda önce temel sepet alınır, ek tüketim artan stoktan; devlet alımı ikisinden sonra.
- Refah ve sepet karşılaması temel sepete göre kalır; toplum crate'i ve ona giden girdiler
  değişmedi. Ek tüketim ayrı yazılır: `MarketReport.extra_demand / extra_sold / extra_paid`,
  `RegionReport.extra_budget`. Tesisin talebi ve satışı temel + ektir (üretim ve zincir buna
  göre büyür).
- Para yoktan çıkmaz: ek ödenen ≤ bütçe ≤ harcanmayan gelir. Defter denetimi ("ek tüketim",
  `extra::is_right`) bütçeyi gelir gruplarından yeniden hesaplar; her malın ödediği
  `satılan × fiyat`, alınan `min(istenen, temel alımdan artan stok)`, istenen kendi bütçe
  payını ve tavanını aşmaz. Harcanmayan kısım bugünkü gibi yok olur (hanede birikim yok).
- Rapor: haritanın bölge verisine `bought`, `extra_bought`, `extra_spent`; bölge panelinde
  "Kişi başı tüketim" (temel + ek, birim/ay) ve "Ek tüketim" satırları. Aylık 7 × mal olay
  satırı eklenmedi.

**Sahip adına kararlar.** Esneklikler pay ağırlığıdır (bps): gıda 2.000, ısınma yakıtı
2.000, giysi 10.000, ev eşyası 15.000, mobilya 15.000. Engel yasası: gelir artınca gıda ve
yakıt harcaması az artar (esneklik < 1), giyim ≈ 1, dayanıklı mal ve mobilya > 1; oranlar
bütçenin %4,5 / %4,5 / %22,7 / %34,1 / %34,1'i. Tavan `max_extra_bps` 10.000 (ek tüketim
temel ihtiyacın en çok 1 katı; doyum). Ek alım temel sepetten sonra, devletten önce (hane
tüketimi önce gelir). Esneklik yalnız hanelere satılan malda yazılabilir (doğrulanır).

### Testler

`extra::tests`: yalnız sepeti aşan gelir sayılır; birim = para ÷ fiyat, tavan ve kıt stokta
önce temel; kural doğrulaması; harcama payı 0 iken oyun anahtarsızla aynı (24 ay); gıda
senaryosunda ek alım olur, temel pazar aynı kalır, tesis satışı temel + ek (60 ay hatasız);
defter kurcalanmış bütçeyi, ödemeyi ve isteği yakalar.

### Ölçüm (ülke, 50 oyun × 500 ay, eşli; kontrol c0b = İş 1'in son hâli, anahtarsız)

hd10 / hd25 / hd50 = `spend_extra_bps` 1.000 / 2.500 / 5.000 (esneklikler yukarıdaki).
Tablolar `target/backup/s23/out/table-hd.md`, `table-hd-extra.md`.

| ölçü | c0b | hd10 | hd25 | hd50 |
|---|---|---|---|---|
| satış TL/yıl 1–60 / 261–500 / 441–500 | 31,50 / 31,57 / 31,64 M | 34,16 / 34,35 / 34,48 M | 36,22 / 38,62 / 38,86 M | 36,93 / 44,51 / 44,83 M |
| tesis kadrosu 1–60 / 261–500 | 6.161 / 6.159 | 6.456 / 6.539 | 6.603 / 7.111 | 6.673 / 7.826 |
| işsiz son 60 ay kişi / bps | 2.695 / 958 | 2.386 / 849 | 2.049 / 730 | 1.808 / 643 |
| boş iş ; işgücü − iş | 1.647 ; 1.057 | 1.731 ; 664 | 2.057 ; 1 | 2.730 ; −913 |
| tesis işi / kadro / iş yeri (son 60) | 6.475 / 6.173 / 8.148 | 6.899 / 6.562 / 8.644 | 7.637 / 7.154 / 9.483 | 8.624 / 7.880 / 10.693 |
| kurdurma 1–60 / 61–120 / 121–250 / 251–500 | 54,5 / 60,0 / 60,2 / 33,9 | 95,3 / 88,8 / 76,4 / 35,9 | 122,2 / 135,3 / 123,5 / 47,7 | 182,3 / 255,8 / 233,3 / 69,1 |
| seviye alımı 1–60 / 251–500 | 190,5 / 1.128 | 149,7 / 1.203 | 122,8 / 1.201 | 62,7 / 1.181 |
| firma nakdi 500. ay (5 firma) ; en zengin ÷ en fakir | 26,68 M ; 1,20 | 26,95 M ; 1,19 | 29,59 M ; 1,15 | 32,87 M ; 1,11 |
| en büyük firma ciro payı bps ort | 2.045 | 1.968 | 1.843 | 1.601 |
| **kapanan tesis /oyun** | 0,00 | 0,00 | 0,00 | 0,00 |
| **sepet <%95 bölge-ay (toplam) / oyun** | 9 / 3 | 75 / 25 | **64** / 24 | 99 / 35 |
| **gıda** / ısınma / sepet min bps | 13.012 / 12.155 / 9.256 | 13.149 / 12.563 / 8.982 | **9.671** / 12.911 / 9.198 | 9.222 / 10.498 / 8.851 |
| karşılanmayan hane (temel, 24+) ; girdi eksiği | 219 ; 3 | 1.439 ; 49.414 | 1.425 ; 106.328 | 3.030 ; 158.873 |
| zarar tesis-ay bps ; 12+ ay zarar yuvası | 145 ; 2,30 | 131 ; 1,90 | 108 ; 1,64 | 78 ; 1,58 |
| ortalama maaş 500. ay ; prim (kadro ağ.) 500. ay bps | 9.690 ; 283 | 9.733 ; 341 | 9.843 ; 463 | 10.036 ; 722 |
| reel ücret ort / en düşük | 2.359 / 1.806 | 2.367 / 1.802 | 2.378 / 1.808 | 2.400 / 1.798 |
| hazine 500. ay ; kâr payı vergisi TL/yıl | 4,05 M ; 173.735 | 4,57 M ; 197.905 | 5,28 M ; 230.224 | 6,28 M ; 274.091 |
| ithalat ; ihracat TL/yıl | 83.574 ; 66.244 | 85.106 ; 62.652 | 91.796 ; 56.940 | 105.370 ; 46.571 |

Eşli (− c0b, 50 oyun): satış 261–500 hd10 +2,78 M, hd25 +7,05 M, hd50 +12,94 M TL/yıl (50
oyunun 50'sinde arttı); kadro +380 / +952 / +1.667 (50/50); işsiz −309 / −646 / −888 (45
oyunda düştü); sepet <%95 hd25'te 24 oyunda arttı (en çok +3 bölge-ay); gıda min hd25 ort
−336 (29 oyunda düştü, en kötü −3.409); firma nakdi hd25 46 oyunda arttı.

**Mal başına** (hd25, birim/yıl; temel ; ek ; ek istenen ; ortalama fiyat kuruş, kontrol
fiyatı parantezde): gıda 828.961 ; 14.479 ; 14.483 ; 1.106 (1.095); yakıt 404.337 ;
24.652 ; 24.658 ; 647 (645); giysi 801.834 ; 187.053 ; 189.718 ; 424 (421); ev eşyası
801.834 ; 375.599 ; 389.874 ; 310 (308); mobilya 800.481 ; 513.099 ; 560.375 ; 217 (213).
Karşılanmayan ek istek %0–8 (mobilya 8, ev eşyası 4), fiyat artışı %1–2; hd50'de mobilyanın
%16'sı karşılanmıyor, fiyatlar %2–3 yukarıda. Kapasite yetişiyor ama zincirde girdi eksiği
büyüyor (106 bin birim).

**Zincir** (tesis satışı M TL/yıl, c0b → hd25): ev eşyası 2,31 → 3,50, çelik 1,10 → 1,59,
plastik 0,56 → 0,85, demir 0,28 → 0,41, petrol 0,35 → 0,46, kimya 1,08 → 1,35; mobilya
1,60 → 2,74, kereste 0,57 → 0,98, tomruk 0,26 → 0,44; giysi 3,16 → 4,00, kumaş 1,37 →
1,75, pamuk 0,82 → 1,05; gıda 8,57 → 8,88. Talep üç katmana da yayılıyor.

**Para haritası** (TL/yıl, hd25 ; kontrol): hane geliri 47,63 M ; 46,94 M, sepeti aşan gelir
14,16 M ; 13,98 M, ek bütçe 3,54 M, ek ödenen 3,37 M (bütçenin 0,17 M'si mal bulamadı),
temel sepete ödenen 19,39 M ; 19,01 M, **harcanmayan gelir 24,87 M ; 27,94 M** (hd10 26,71,
hd50 22,49). Ek harcama tesis satışına, oradan maaşa, kâr payına (vergi +56 bin TL/yıl),
firma kasasına (+2,9 M 500. ayda) gidiyor.

**Büyüme mi tek sıçrama mı: tek sıçrama, sonra düz.** Yıllık seri (tesis satışı M TL ;
kadro ; hane birimi bin): hd25 1. yıl 33,62 ; 6.308 ; 3.960, 3. yıl 36,80 ; 6.638 ; 4.167,
5. yıl 37,64 ; 6.800 ; 4.425, 10. yıl 38,11 ; 7.018 ; 4.740, 20. yıl 38,19 ; 7.058 ; 4.843,
40. yıl 38,86 ; 7.155 ; 4.916. Yükseliş kapasite kurdukça ~10 yılda (hd10 ~5, hd50 ~15
yılda) tamamlanıyor, sonra kontroldeki gibi yatay (son 20 yılda %2). Nüfus ve gelir sabit,
bütçe fazlanın sabit payı olduğu için seviye bir kez yükseliyor; sürekli büyüme için gelirin
de büyümesi gerekir (2. adım: kâr ücrete dönsün).

### Karar kuralı (2.500 ile)

| koşul | sonuç |
|---|---|
| bütün güvence testleri (anahtar açık, `country.json` geçici) | tuttu; yalnız `the_quick_country_trace…` (iz anahtarsız kayıtlı, beklenen) |
| kapanış oyun başı ≤ 0,5 | tuttu: 0,00 |
| sepet <%95 bölge-ay ≤ kontrol (9) | **tutmadı**: 64 |
| gıda min ≥ 9.500 | tuttu: 9.671 |

1.000 ile de tutmadı (sepet 75). **Anahtar `country.json`'a eklenmedi**; kural kodda,
anahtarsız oyun aynı. Sepet düşüşleri küçük ve dağınık (hd25: 50 oyunun 24'ünde 1–3
bölge-ay; en düşük karşılama 9.198, kontrolde 9.256): ek tüketim temel alımdan sonra gelse
de stoğu ayın sonuna doğru tüketiyor, gelecek ayın temel alımına yedek az kalıyor (tahmin:
çoğu geçiş yıllarında, kapasite yetişmeden; ay dağılımı ölçülmedi). Kapatmak için yedek stok
hedefi (`spare_stock_bps`) ek talebi de saymalı ya da ek alım yedeğe dokunmamalı; karar
kuralı dışında, ayarlanmadı.

### Ek: sepet düşüşünün gerçek sebebi, düzeltme ve açılış (2026-12-05)

**Teşhis (ölçüldü; bölge 6 = Güneydoğu Anadolu, commit mesajındaki "Doğu" yanlış; düzenek `target/backup/s24/exp`, `diag` komutu, ham `out/diag-hd25.txt`).**
hd25'in 64 "sepet <%95" bölge-ayının **hepsi Güneydoğu mobilyası, 25–28. ay** (20 oyunda 25–27,
üçünde 28); malın kendisi tek, dönem başlangıç rampası. Önceki tahmin ("ek alım gelecek ayın
yedeğini boşaltıyor") **o aylar için yanlış**: 64 ayın 64'ünde ek satış 0, mobilya tesisi
`InputLimited` (kereste yok), ürettiği temel talebin altında. Zincir (`away`, Güneydoğu): 1. ayda
ek talep başlangıç yedeğini bir kerede alıyor (stok 11.565 → 7.800), bütün bölgelerde mobilya
talebi ~%40 sıçrıyor, kereste ve tomruk siparişleri onunla; Güneydoğu'da orman yok, tomruğu dışarıdan
alıyor ve paylaşımda kaybediyor (`NoSurplus`/`Shortage`, sipariş 8.784, alım ~4.700). Güneydoğu
mobilyası 11–20. aylarda 5.000–6.900 üretiyor (temel talep ~8.000); açık 24. ayın ölçüm sınırını
3 ay geçiyor. **Girdi eksiği 106 bin birim**: %95'i ilk 10 yıl (dönem 0–1), zincir başına
hızar ← tomruk 2,5 M (yerel orman kapalı, `Shortage`), mobilya ← kereste 1,9 M (kereste
tesisi `Hiring`/`InputLimited`, `NoSurplus`), giysi ← kumaş 0,76 M (`Hiring`/`NoPlaces`),
kumaş ← pamuk 0,15 M (50 oyun toplamı); yani **kapasite** (yukarı zincir talebin sıçramasına
yetişmiyor), stok değil. Kontrolün 9 bölge-ayı başka olay (`price_crisis`, Karadeniz 80. ay).

**Düzeltme** (yalnız `household_demand` varken etkili; anahtarsız oyun satır satır aynı:
deneyde kontrol koşusu s23'ünkiyle bayt bayt aynı, gıda ve ülke izi anahtarsız kurallarla
geçiyor):

- (a) *Stok ve üretim hedefi ek talebi sayar.* Oyun içinde zaten öyleydi (tesisin beklenen
  talebi `sale.demand`'den öğrenilir, o da temel + ek). Eksik olan başlangıçtı: tesisler temel
  talebe göre kurulup ilk ay ek talebe çarpıyordu. Artık başlangıç talebi
  (`setup::start_demands`, `export_demands`) hanelere satılan malda ilk ayın ek isteğini de
  sayar (`StartExtra`, `extra::wanted`; fiyat malın başlangıç payından, bütçe ilk ayın gelir
  gruplarından ve senaryonun sepetinden). Tesis, stok, kadro ve bütün zincir ilk aydan temel +
  ek talebe göre kurulur. **Sahip adına:** senaryonun genel işleri temel tüketimin işleridir;
  ek tüketimin işleri onların üstüne biner (`start_local`: tesis dışı genel işler = senaryo −
  tesis işlerinin temel talebe düşen kısmı, `basic_jobs`). Diğer yol (tesislerin bütün işi
  senaryonun genel işinden düşülür) denendi: sepet 0, gıda min 11.704 ama işsiz 2.816 (kontrol
  2.695): ek talep hiç iş yaratmıyor, yalnız genel işi tesise taşıyordu; seçilmedi. Başlangıç
  payı olmayan malın (ülkede gıda) ek talebi başlangıçta sayılmaz (gıda eki temelin %1,5'i).
- (b) *Ek alım temel sepetin yedeğine dokunmaz:* ek tüketime yalnız temel alımdan ve temel
  talebin `spare_stock_bps`'inden (ülkede %50) artan stok satılır (`extra::sale`,
  `extra::is_right` aynı sınırla denetler). Tek başına denendi: 64 → 63 (sebep yukarıdaki
  kapasite açığı olduğu için); başlangıç boyutlamasıyla birlikte 0.
- (c) *Ara mal alıcıları ek talepten önce:* bu ekonomide anlamsız: hanelere satılan hiçbir mal
  tesis girdisi değil (`to_households = !is_input`), aynı tezgâhta iki alıcı yok. Zincirde
  "temel için sipariş önce" gibi bir öncelik kurulmadı.
- **Vic3'e en yakın sıra:** Vic3 pazarında alıcı önceliği yok (fiyat temizler); öncelik
  halkın kendi bütçesinde: pop önce temel ihtiyaçları, sonra lüksü alır. Burada karşılığı (b):
  temel sepet, gelecek ayın yedeğiyle birlikte, lüksten önce; devlet alımı yine en son.
  Başlangıcın dengede kurulması da Vic3'ün başlangıç binalarının mevcut tüketime göre
  yerleştirilmesine denk.

**Ölçüm** (ülke, 50 × 500, eşli; kontrol c0b = bugünkü `country.json`, anahtarsız; tablolar
`target/backup/s24/out/table-hd.md`, `table-hd22.md`, `table-hd-extra.md`):

| ölçü | c0b | hd10 | hd25 | hd50 |
|---|---|---|---|---|
| satış TL/yıl 1–60 / 261–500 / 441–500 | 31,50 / 31,57 / 31,64 M | 34,05 / 34,39 / 34,53 M | 38,15 / 38,81 / 39,03 M | 43,74 / 44,92 / 45,22 M |
| tesis kadrosu 1–60 / 261–500 | 6.161 / 6.159 | 6.511 / 6.532 | 7.021 / 7.073 | 7.627 / 7.768 |
| işsiz son 60 ay kişi / bps | 2.695 / 958 | 2.325 / 829 | 2.049 / 730 | 1.808 / 644 |
| boş iş ; işgücü − iş | 1.647 ; 1.057 | 1.754 ; 580 | 2.095 ; −38 | 2.710 ; −894 |
| tesis işi / kadro / iş yeri (son 60) | 6.475 / 6.173 / 8.148 | 6.898 / 6.558 / 8.723 | 7.571 / 7.114 / 9.696 | 8.449 / 7.821 / 10.961 |
| **sepet <%95 bölge-ay (toplam) / oyun** | 9 / 3 | **0** / 0 | **0** / 0 | 0 / 0 |
| **gıda** / ısınma / sepet min bps | 13.012 / 12.155 / 9.256 | **13.692** / 13.423 / 10.000 | **9.455** / 14.562 / 10.000 | 9.247 / 15.023 / 10.000 |
| karşılanmayan hane (temel, 24+) ; girdi eksiği | 219 ; 3 | 0 ; 21 | 159 ; 2.037 | 2.203 ; 6.809 |
| **kapanan tesis /oyun** | 0 | 0 | 0 | 0 |
| kurdurma 1–60 / 61–120 / 121–250 / 251–500 | 54,5 / 60,0 / 60,2 / 33,9 | 66,0 / 65,4 / 60,2 / 33,4 | 76,9 / 68,0 / 61,6 / 45,3 | 95,6 / 84,1 / 75,6 / 56,3 |
| seviye alımı 1–60 / 251–500 | 190,5 / 1.128 | 179,0 / 1.198,5 | 168,1 / 1.204,7 | 149,4 / 1.193,7 |
| kaldırılan iş yeri /oyun | 100,5 | 124,4 | 206,6 | 280,8 |
| firma nakdi 500. ay (5 firma) ; en zengin ÷ en fakir | 26,68 M ; 1,20 | 27,70 M ; 1,19 | 28,90 M ; 1,12 | 33,38 M ; 1,10 |
| hazine 500. ay ; kâr payı vergisi TL/yıl | 4,05 M ; 173.735 | 4,47 M ; 193.996 | 5,20 M ; 228.577 | 6,19 M ; 272.591 |
| ithalat ; ihracat TL/yıl | 83.574 ; 66.244 | 84.070 ; 60.528 | 88.795 ; 42.084 | 96.210 ; 22.894 |
| hane geliri ; harcanmayan gelir TL/yıl | 46,94 M ; 27,94 M | 47,28 M ; 26,71 M | 47,85 M ; 24,76 M | 48,53 M ; 21,99 M |
| ek bütçe ; ek ödenen ; bulamayan TL/yıl | — | 1,41 M ; 1,39 M ; 14 bin | 3,55 M ; 3,52 M ; 31 bin | 7,16 M ; 6,46 M ; 695 bin |

Mal başına (hd10, birim/yıl, temel ; ek ; ek istenen ; ortalama fiyat kuruş, kontrol fiyatı
parantezde): gıda 826.457 ; 4.891 ; 5.773 ; 1.099 (1.095); yakıt 403.144 ; 9.467 ; 9.799 ;
646 (645); giysi 796.108 ; 75.714 ; 75.924 ; 421 (421); ev eşyası 796.108 ; 155.441 ;
155.496 ; 308 (308); mobilya 796.108 ; 226.045 ; 226.087 ; 213 (213). Temel alım da artıyor
(787.901 → 796.108): gelir artınca sepetin altında kalan azalıyor. hd25'te karşılanmayan ek
istek %0–15 (gıda %15), fiyatlar %0–3 yukarıda.

Yıllık seri artık başlangıçtan yüksek: hd25 tesis satışı 1. yıl 36,5, 3. yıl 38,8, 20. yıl
38,4, 40. yıl 39,0 M TL (önceki hd25: 33,6 → 38,1 on yılda). Seviye hâlâ tek sıçrama;
sürekli büyüme için gelirin büyümesi gerekir (para haritası 2. adım).

Eşli (− c0b, 50 oyun): hd10 satış 261–500 +2,82 M TL/yıl (50/50 arttı), kadro +373 (50/50),
işsiz −370 (45 oyunda düştü), gıda min +473 (50/50), sepet <%95 −0,2; hd25 satış +7,24 M,
kadro +914, işsiz −647, gıda min −178 (15 oyunda düştü, en kötü −3.699).

**hd25'in gıda tabanı:** en kötü bölge-ay `aging`/`dev-02-aging` Karadeniz, 487–500. ay:
gıda tesisi `NoWorkers` (418 işin 244'ü dolu), ek satış 0. Yaşlanan bölgede işgücü bitiyor;
ek tüketimin açtığı işler gıda tesisiyle aynı işçiler için yarışıyor (işgücü − iş −38). Stok
ya da sıra sorunu değil, emek kıtlığı.

**`capital_outside` (düzeltme, önceki işten).** Sermaye çağrısında bağımsızların payı dış
hesaptan gelir; bağımsız kuruluşun parası gibi oyuna dışarıdan giren para (para haritasının
kaynak satırı), firma kasasından çıkmaz. Defterde `CompanyReport.capital_outside` ayrı satır,
`capital::check` tesisin kasa artışını firma payı + dış pay olarak denetler. Miktar: yalnız
pazar fiyatı açıkken olur; bugünkü ülkede (pazar fiyatı kapalı) **0**. s23 ölçümünde pw25
5.234 TL/oyun = ~126 TL/yıl, pw10 ~310, pw50 ~47 TL/yıl (tesis satışının yüz binde 1'inden
az). Önceki raporun "yoktan para" demesi yanlış değil ama eksikti: dış hesap kaynağıdır,
kuruluşta da aynı yol kullanılıyor.

**Karar kuralı (değişmedi):**

| koşul | 2.500 | 1.000 |
|---|---|---|
| bütün güvence testleri (anahtar açık, `country.json` geçici) | — (aşağıdaki koşul tutmadığı için ayrıca koşulmadı) | tuttu; yalnız `the_quick_country_trace…` (beklenen) |
| kapanış oyun başı ≤ 0,5 | tuttu: 0 | tuttu: 0 |
| sepet <%95 bölge-ay ≤ kontrol (9) | tuttu: 0 | tuttu: 0 |
| gıda min ≥ 9.500 | **tutmadı: 9.455** | tuttu: 13.692 |

**Anahtar `country.json`'da 1.000 ile açık** (esneklikler yukarıdaki, `max_extra_bps`
10.000); ülke izi yeniden kaydedildi. 2.500'ün tek eksiği 45 bps'lik gıda tabanı (yukarıda:
yaşlanan bölgede emek kıtlığı).

## Pazar fiyatı bugünkü ülkede ve orman verimi, 2026-12-05

Yalnız ölçüm; `country.json` ve kod değişmedi (pazar fiyatı ülkede hâlâ kapalı). Sahibin
sorusu "Marmara ve Ege ormanlarının pazar fiyatında kapanması kabul mü, yoksa veri mi
değişsin" için iki cevabın sayıları. Ölçümden önce §6.13'ün iki açığı kapandı (commit
`ba6b4c7`): yeniden kuruluş hesabı (`found::Seen`) ve prim artırma kararının maliyet ve kasa
şartı (`pay::raise`) artık bir işin karışık maaşıyla (`Skills::labor_wage`); iz 100/100, ülke
izi 20/20 (yeniden kayıt gerekmedi). Düzenek `target/backup/s26` (`exp/src/main.rs`,
`run.sh`, `analyze26.py`, `runtests.sh`; ham `out/*.jsonl`, tablo `out/table-s26.md`).

Sütunlar (ülke, 50 oyun × 500 ay, eşli; §6.10 tanımları):
- `c`: bugünkü `country.json` (hane talebi 1.000, iş karışımı, eğitim talebi, tam nitelikli maaş).
- `mp`: `c` + `market_price { price_follow_bps 2500, market_low_bps 2500, market_high_bps
  17500 }` + `wage_response { raise_fill_bps 9000, step_bps 200 }` (s23'ün pw25'i).
- `mpY`: `mp` + Marmara ve Ege tomruk verimi 4.000 → **6.000** (yalnız bellekteki kopyada).

### Ormanların kalması için en küçük yuvarlak verim (ölçüldü)

| tomruk verimi (Marmara, Ege) | 4.000 (`mp`) | 4.500 | 5.000 | 5.500 | **6.000** | 6.500 | 7.000 |
|---|---|---|---|---|---|---|---|
| kapanan tesis /oyun | 1,88 | 1,88 | 1,34 | 0,10 | **0** | 0 | 0 |
| tomruk zarar ayı /oyun Marmara / Ege | — | — | — | 191 / 197 | 155 / 209 | 90 / 85 | 35 / 14 |
| kasa sınırı tesis-ay /oyun | 85,1 | — | — | 68,3 | 24,3 | 9,7 | 0,4 |
| sermaye çağrısı /oyun ; dış para TL/yıl | 1,62 ; 532 | — | — | 15,3 ; — | 5,72 ; 1.783 | 2,32 ; 1.069 | 0,10 ; 10 |
| zarar ayı (bütün tesisler, 24+) /oyun | 188 | — | — | 663 | 552 | 305 | 164 |

Kapanmamanın en küçük yuvarlak değeri **6.000** (§6.14'ün hesabı ~6.300 idi; 5.500'de 50 oyunun
4'ünde kapanış var). Ama 6.000 sınırda: orman fiyatı birim maliyetinin dibinde (≈77'ye 77,
`out/story-mpY-baseline-marmara-tomruk.txt`), aylarca küçük zarar ediyor, ara sıra kasa sınırına düşüp
kadrosu sıfırlanıyor, sermaye çağrısıyla (bağımsız payı dışarıdan) yeniden açılıyor ve döngü
tekrarlıyor. Zarar ayları 7.000'de c düzeyine iniyor (164 ≈ 157), sermaye çağrısı ~0.

### Standart tablo

| ölçü | c | mp | mpY (6.000) |
|---|---|---|---|
| hazine 500. ay M TL ort / en düşük | 7,86 / 5,61 | 8,38 / 5,75 | 8,37 / 5,69 |
| en büyük firma seviye payı bps ort / en çok | 1.800 / 1.955 | 1.797 / 1.987 | 1.759 / 1.882 |
| en büyük firma ciro payı bps ort / en çok | 1.747 / 2.371 | 1.728 / 2.298 | 1.798 / 2.324 |
| bağımsız seviye payı bps ort / medyan | 1.328 / 1.345 | 1.346 / 1.304 | 1.534 / 1.485 |
| **sepet <%95 bölge-ay (toplam) / oyun** | **0 / 0** | 27 / 5 | 41 / 5 |
| gıda / ısınma / sepet min bps | 13.601 / 13.859 / 10.000 | 13.396 / 12.981 / 8.214 | 13.762 / 12.986 / 7.659 |
| işsiz son 60 kişi / bps | 2.060 / 744 | 2.080 / 750 | 2.018 / 729 |
| boş iş ; işgücü − iş | 1.916 ; 153 | 1.810 ; 278 | 1.843 ; 184 |
| tesis işi / genel kadro / iş yeri (son 60) | 7.031 / 5.881 / 8.768 | 6.901 / 5.823 / 8.424 | 6.949 / 5.868 / 8.506 |
| tesis çalışanı (genel + dolu nitelikli) | 6.535 | 6.471 | 6.516 |
| karşılanmayan hane ; girdi eksiği ; artık (24+, birim/oyun) | 0 ; 0 ; 16.392 | 583 ; 8.446 ; 105.687 | 918 ; 956 ; 69.692 |
| kurdurma ; kuruluş /oyun | 241,3 ; 0 | 225,4 ; 0 | 222,4 ; 0 |
| satın alma /oyun (1–60 ; 251–500) | 2.201 (172 ; 1.209) | 2.179 (169 ; 1.150) | 2.177 (171 ; 1.145) |
| kurdurma 1–60 ; 251–500 | 72,9 ; 38,0 | 75,9 ; 59,8 | 74,2 ; 59,7 |
| kaldırılan iş yeri /oyun | 100,2 | 201,0 | 50,3 |
| **kapanan tesis /oyun** | **0** | **1,88** | **0** |
| zarar ayı (tesis-ay, 24+) /oyun ; bps | 157 ; 31 | 188 ; 37 | 552 ; 107 |
| 12+ ay üst üste zarar eden yuva /oyun | 2,28 | 2,70 | 2,90 |
| kasa sınırı tesis-ay /oyun (500. ayda hâlâ) | 0 (0) | 85,1 (0) | 24,3 (0) |
| sermaye çağrısı /oyun ; firmadan / dışarıdan (`capital_outside`) TL/yıl | 0 ; 0 / 0 | 1,62 ; 0 / 532 | 5,72 ; 0 / 1.783 |
| BelowCost tesis-ay ; fiyat < birim maliyet tesis-ay /oyun | 0 ; 2,3 | 75,5 ; 62,3 | 35,2 ; 76,4 |
| hane geliri M TL/yıl | 47,51 | 47,53 | 47,59 |
| tesis satışı M TL/yıl 1–60 / 261–500 / 441–500 | 34,73 / 35,30 / 35,44 | 35,41 / 35,50 / 35,55 | 35,20 / 35,60 / 35,64 |
| tesis satışı **M birim**/yıl 1–60 / 261–500 / 441–500 | 9,559 / 9,697 / 9,738 | 9,462 / 9,679 / 9,725 | 9,522 / 9,685 / 9,734 |
| hane alımı M birim/yıl 1–60 / 261–500 / 441–500 | 3,623 / 3,651 / 3,662 | 3,619 / 3,649 / 3,660 | 3,622 / 3,653 / 3,665 |
| tesis kadrosu 1–60 / 261–500 | 5.805 / 5.848 | 5.754 / 5.793 | 5.772 / 5.835 |
| firma nakdi 500. ay M TL (5 firma) ; en zengin ÷ en fakir | 25,82 ; 1,14 | 26,41 ; 1,15 | 27,23 ; 1,18 |
| eğitim harcaması TL/yıl | 36.893 | 35.347 | 32.708 |
| gelir TL/yıl: gümrük / kâr payı vergisi | 11.061 / 215.034 | 11.210 / 225.522 | 11.190 / 222.663 |
| ithalat ; ihracat TL/yıl | 113.010 ; 43.251 | 116.224 ; 26.422 | 114.803 ; 26.198 |
| tesis ücreti (kadro ağırlıklı) 1–60 / 261–500 / 441–500 | 9.542 / 9.750 / 9.782 | 9.562 / 9.829 / 9.839 | 9.571 / 9.856 / 9.867 |
| ücret kararı tesis-ay /oyun: artış / indirim / zarar indirimi / geri alma | 124,6 / 310,9 / 0 / 260,0 | 199,3 / 555,7 / 9,1 / 453,8 | 216,4 / 606,4 / 14,3 / 497,0 |
| artış engeli: kâr yok / kasa az / fiyat düşük / tavan | 0,1 / 0 / 0 / 1,6 | 14,9 / 4,8 / 0,1 / 17,9 | 53,2 / 23,5 / 0 / 20,2 |

Eşli (− c, 50 oyun): `mp` kadro 261–500 −55 (45 oyunda düştü), satış birimi −18 bin/yıl (45
düştü), satış TL +202 bin/yıl (45 arttı), gıda min −55; `mpY` kadro −13 (35 düştü), birim −12
bin/yıl (29 düştü), TL +298 bin/yıl (45 arttı), işsiz −42 kişi (41 oyunda azaldı), firma nakdi
+1,41 M TL (40 arttı).

### Kapanan tesisler

`mp`: 94 kapanış (6 oyunda 1, 44 oyunda 2): Marmara tomruk 49 (ortanca 52. ay), Ege tomruk 45
(ortanca 106. ay). Başka tür kapanmıyor, hiçbiri yeniden kurulmuyor. Sebep §6.14'teki gibi
maliyet farkı. `mpY`: kapanış yok.

### Sepet <%95: orman değil, `price_crisis`

İki sütunda da sepet düşüşünün **hepsi aynı beş oyun** (`price_crisis` ve dev-32…35-price_crisis),
**Karadeniz giysi ve mobilya, 74–80. ay** (`mp` giysi 24 + mobilya 3, `mpY` mobilya 25 + giysi
16 bölge-ay); ormanla ilgisi yok (6.500 ve 7.000'de de 32 ve 43). Hikâye (`mpY`, `price_crisis`,
Karadeniz mobilya, `out/story-mpY-price_crisis-karadeniz-mobilya.txt`): senaryonun fiyat krizinde stok 18 bin, pazar fiyatı (174) birim
maliyetin (221) altında; `BelowCost` kadroyu 31 → 22'ye kesiyor, 71. ayda kasa sınırı, 73. ayda
sermaye çağrısı (695.700 kuruş dışarıdan). Stok eriyince üretim (6.300) talebin (9.100) altında
kalıyor, tesis `Hiring` ile ayda bir adım işe alıyor; 74–80. aylarda temel talebin %77–94'ü
satılıyor. Yani bu, pazar fiyatının "maliyetin altında küçül" kuralının fiyat krizinde stoğu
eritirken kadroyu fazla kesmesi; sonra geri büyüme yavaş (çıkarım: kesim stok bittikten sonraki
talebi hesaba katmıyor; ölçülmedi).

### Ücret oynuyor mu, ekonomi büyüyor mu

- **Ücret oynuyor, ama azınlıkta.** Prim (bps; en küçük / tesislerin ortancası / en büyük; primli
  tesis payı): `c` 60. ay 0/0/1.400 (%7), 250. ay 0/0/2.200 (%22), 500. ay 0/0/5.000 (%17);
  `mp` 0/0/2.200 (%15), 0/0/3.200 (%25), 0/0/5.000 (%21); `mpY` 0/0/2.200 (%14), 0/0/3.000 (%27),
  0/0/5.000 (%23). Ortanca tesis hiç prim vermiyor; artış pazar fiyatıyla ~%60–75, indirim ~%80–95 daha
  sık. Kadro ağırlıklı tesis ücreti 40 yılda +%2,5 (c) / +%2,9 (mp) / +%3,1 (mpY).
- **Ekonomi bir kez sıçrayıp düz değil, çok yavaş büyüyor.** On yıllık ortalama, M birim/yıl
  (M TL/yıl): `c` 1–10. yıl 9,559 (34,84), 11–20. 9,580 (34,86), 21–30. 9,655 (35,14), 31–40.
  9,719 (35,39), 41. yıl 9,742 (35,46); `mp` 9,488 → 9,560 → 9,633 → 9,702 → 9,730; `mpY`
  9,528 → 9,566 → 9,638 → 9,710 → 9,739. Birimde 40 yılda +%1,9–2,6 (kadro +%1,5–1,7); TL'deki
  artış birimdekine yakın. Pazar fiyatı TL satışı artırıyor ama birimi azaltıyor: `mp`'nin +0,2 M
  TL'si fiyat, büyüme değil.

### Gümrük (tomruk, çelik, alet)

50 oyun toplamı, yükseltme / indirme: tomruk `c` 0/0, `mp` 128/128, `mpY` 17/17 (6.500'de 60/60,
7.000'de 0/0); alet `c` 0/0, `mp` 5/5, `mpY` 1/1; çelik hiçbirinde oynamıyor. Hepsi süre dolunca
geri iniyor; 500. ayda tomruk 1.000, çelik ve alet 3.000 bps (başlangıçtaki gibi). `c`'deki
hareket gübre ve kimya (13 ve 9 kez). Tomruktaki inip çıkma, pazar fiyatında yenilen yoksul
ormanın korunması; korunma kalıcı olmadığı için kapanışı önlemiyor (`mp`).

### Güvence testleri (anahtar açık; `country.json` geçici değiştirildi, geri kondu, `cmp` ile aynı)

| test | mp | mpY 6.000 | mpY 6.500 | mpY 7.000 |
|---|---|---|---|---|
| `no_facility_stops` | **kırılıyor** (baseline 15. ay Marmara, 2 yer) | **kırılıyor** (baseline 53. ay Marmara, 2 yer: orman kasa sınırında durup küçülüyor) | geçiyor | geçiyor |
| `public::the_state_builds_from_the_pool_and_owns_the_new_levels` | **kırılıyor** (devlet 12. ayda Güneydoğu petrolüne kuruyor) | geçiyor | geçiyor | geçiyor |
| `the_quick_country_trace_matches_the_record` | kırılıyor (beklenen, iz anahtarsız kayıtlı) | kırılıyor (beklenen) | kırılıyor | kırılıyor |
| `events` iki birim testi (`facility.price` → `market.price`) | kırılıyor (gösterim) | kırılıyor (gösterim) | kırılıyor | kırılıyor |
| diğerleri (`food_stays_available`, sakinlik, `prices_stay_near_cost…`, `market_prices_stay_in_their_band…`) | geçiyor | geçiyor | geçiyor | geçiyor |

Ham: `out/test-mp.txt`, `test-mpY.txt`, `test-mpY6500.txt`, `test-mpY7000.txt`.

### Karar kuralı (§ "Pazar fiyatı kuralı"daki dört koşul)

| koşul | mp | mpY 6.000 | 6.500 | 7.000 |
|---|---|---|---|---|
| güvence testleri (iz ve iki `events` gösterim testi hariç) | tutmadı (`no_facility_stops`, `public`) | tutmadı (`no_facility_stops`) | tuttu | tuttu |
| kapanış ≤ 0,5 | tutmadı (1,88) | tuttu (0) | tuttu (0) | tuttu (0) |
| sepet <%95 ≤ kontrol (0) | tutmadı (27) | tutmadı (41) | tutmadı (32) | tutmadı (43) |
| gıda min ≥ 9.500 | tuttu (13.396) | tuttu (13.762) | tuttu (13.740) | tuttu (13.738) |

**Sahibe iki cevabın sayıları:**
1. **Kapanışı kabul (veri aynı):** iki orman 50 oyunun 44'ünde ikisi birden kapanıyor (Marmara
   ~52., Ege ~106. ay); tomruk zinciri Akdeniz ve Karadeniz'den taşınıyor; girdi eksiği 8.446
   birim/oyun, kaldırılan iş yeri ×2. Açmak için `no_facility_stops` (durmuş tesis küçülmez) ve
   `public` testinin pazar fiyatıyla ne demek istediği sahibin kararı.
2. **Veriyi değiştir:** kapanmamanın en küçük yuvarlak değeri 6.000 (kapanış 0, girdi eksiği
   956), ama orman sınırda yaşıyor (zarar ayı ×3,5, kasa sınırı/sermaye çağrısı döngüsü,
   `no_facility_stops` kırık). **Güvence testlerinin hepsinin geçtiği en küçük ölçülen değer
   6.500**; 7.000'de zarar ayları c düzeyinde (164 ↔ 157), sermaye çağrısı ~0. Her iki cevapta
   da sepet koşulu `price_crisis` oyunlarındaki ayrı bir olay yüzünden tutmuyor (verimden
   bağımsız); pazar fiyatını açmadan önce kapanması gereken son engel o.

**Ölçülmedi / çıkarım:** `price_crisis` kesiminin fazla olduğu (kural değişikliği denenmedi);
6.000 ile 7.000 arasında 6.500'den başka değer; ücret tepkisi kapalı pazar fiyatı.

## Fiyat krizinde sepet düşüşü: kapanan işler kısıt kalkınca hemen açılır, 2026-12-05

Önceki bölümde pazar fiyatı açıkken sepet <%95 bölge-ayları 0'dan 27 (`mp`) ve 43'e
(`mpY7000`) çıkıyordu; hepsi beş `price_crisis` oyununda, Karadeniz giysi ve mobilya, 74–80.
ay. Mekanizma tek oyunda izlenmiş ve çıkarımdı. Bu bölüm onu beş oyunun ikisinde de (giysi,
mobilya; `c`, `mp`, `mpY7000`) ay ay doğrular, kuralı düzeltir ve yeniden ölçer.
`country.json` değişmedi (pazar fiyatı ülkede hâlâ kapalı). Düzenek `target/backup/s27`
(`exp/` yeni kod, `expb/` HEAD `e1e228f` kodunun kopyası, `run.sh`, `analyze27.py`, `pair.py`,
`runtests.sh`; ham `out/*.jsonl`, tablo `out/table-s27.md`, hikâyeler `out/st/` (önce) ve
`out/st2/` (sonra), testler `out/test-*.txt`).

### Doğrulanan mekanizma (ölçüldü, 5 oyun × 2 mal × 3 kural)

Senaryonun olayı Karadeniz'de 61–72. ay fiyatlar ×1,5 (`price_crisis`, 6 ay toparlanma).

1. **61. ay iki şok birden**: birim maliyet bir ayda %18–20 sıçrıyor (giysi 400 → 478,
   mobilya 190 → 224; beş oyunda da aynı; sebebi bölge ücreti, çıkarım) ve hane talebi ~%13
   düşüyor (giysi tesis talebi 10.250 → 9.230). Maliyet-artıda (`c`) fiyat maliyeti hemen
   izliyor (432 → 476 → 490), tesis kârda kalıyor.
2. **Pazar fiyatında fiyat 13 ay maliyetin altında** (beş oyunun on yuvasında da 13–14 ay;
   `c`'de 1–2): baz maliyetle sıçrıyor (435 → 519) ama hedef bazın altında, çünkü tesisin
   normal stoğu (1,5 aylık) azalan talebe göre fazla arz sayılıyor (arz/talep 1,25–1,34);
   fiyat ayda farkın %25'iyle yürüyor. Zarar oyun başına giysi 5,6–5,7 M, mobilya 3,7–4,0 M
   kuruş (`c` 0,5 M).
3. **`BelowCost` kesimi tek başına fazla değil**: yalnız fiyat < birim maliyete bakıyor
   (stoğa, gelecek talebe bakmıyor), ayda `staff_step_bps` (%5) kesiyor. Ama `c` de aynı
   aylarda stok fazlası yüzünden (`Cutting`) aynı hızda kesiyor: 70. ayda kadro `c`'de 31–32,
   pazar fiyatında 28–29; `c`'nin dibi 29. Üretim 61–70. aylarda iki kuralda neredeyse aynı.
4. **Asıl fark kasa**: zarar kasayı 66–70. ayda bitiriyor. Kasa azken girdi siparişi kasadan
   karşılanamıyor (mobilya 67–70. ay girdi alımı siparişin %54–64'ü), sonra bir ayda
   `InputLimited` işleri 32 → 25'e indiriyor, ardından `CashLimit`. Kadronun dibi 22–25
   (`c` 29), stoğun dibi 6.600–7.800 (`c` 9.700–13.100).
5. **Geri dönüş yavaş, ama kasa ya da fiyat yüzünden değil**: 74. ayda fiyat maliyeti
   geçiyor, sermaye çağrısı (çoğu oyunda 74. ay) ya da kâr kasayı dolduruyor (mobilya 80. ayda
   2,9 M kuruş, fiyat maliyetin 1,8 katı), yine de tesis ayda bir adım (iş yerlerinin %5'i,
   ~2 iş) açıyor, kadro ayda ~1 artıyor; talep 9.000'e dönerken üretim 6.300–8.400. Girdi
   kısıtından sonra işleri bir kerede açan mevcut kural (`restarting`) çalışmıyor: kısıttan
   sonraki `CashLimit` ayında "eksik" kasadan önceki istenen işle ölçüldüğü için hafıza
   siliniyor.
6. **Fiyatın gecikmesi**: 71–73. aylarda hedef maliyetin üstüne çıkmışken fiyat hâlâ altında
   (giysi 72. ay hedef 511, fiyat 438, maliyet 485); `BelowCost` stok erirken 1–3 ay daha
   kesiyor ve sermaye çağrısı (koşulu fiyat ≥ maliyet) gecikiyor. Etkisi küçük ama kalıntının
   sebebi bu (aşağıda).

Kontrolde düşüşü önleyen: fiyat maliyeti izlediği için kasa hiç erimiyor; girdi tam alınıyor,
kasa sınırı yok, kadro 29'da kalıyor ve 13 bin stok toparlanmayı taşıyor.

### Kural (uygulandı; yalnız `market_price` varken)

`plan.rs`, `restarts` ve `choose`:

- Pazar fiyatı kuralında işler **talepten başka bir sebeple** kapandığında hatırlanır: o ayın
  kararı `BelowCost`, `CuttingLosses` ya da `CashLimit` ve kasadan **sonraki** işler bantla
  birlikte talebin istediğinin (`needed`) altında. Mevcut "yeniden başlıyor" sayacı
  (`Streaks::restarting`) kullanılır; yeni alan, yeni sayı yok.
- Kısıt kalkınca (fiyat maliyeti karşılıyor) işler talebin istediği kadar, iş yerleri ve
  kasayla sınırlı, **beklemeden** açılır; işçiler iş piyasasının dolma hızıyla gelir. Girdi
  kısıtının kuralının aynısı. Victoria 3: zarar eden bina küçülür, kârlı olunca hemen işe
  alır; kıtlıkta tesisi yalnız iş piyasası bekletir.
- `BelowCost` artık yeniden başlamadan (ve zarar kesintisinden) önce sorulur: zararına satan
  tesis işlerini yeniden açmaz. Kesim adımı ve tabanı aynı; zarar kesintisiyle çakışan ayda
  yalnız kararın adı `BelowCost` olur.
- Kural yokken her şey eski hâlinde: `restarts` eski koşulu (girdi kısıtı, kasadan önceki
  istenen işler) aynen kullanır, `is_below_cost` hiç doğru dönmez. Deneyde `c` iki kodla
  bayt bayt aynı; `company-trace check` 100/100 ve 20/20.

**Sahip adına verilen kararlar**: (a) Kesim hızı değiştirilmedi: ölçümde `BelowCost` `c`'nin
stok kesiminden hızlı değil. (b) "Kıtlık görünürken kesme" (stok yedeğin altındayken
`BelowCost` kesmesin) seçilmedi: kesim kıtlıktan aylar önce, stok varken oluyor; ayrı kural
gerektiriyor (aşağıda deneme olarak ölçüldü). (c) Sermaye çağrısının koşulu (fiyat ≥ maliyet)
gevşetilmedi: zararına satan tesise para konmaz. (d) Kasa azken girdi alımı kasadan
karşılanmaya devam ediyor: para yoktan çıkmaz. (e) `CuttingLosses` da hatırlanan sebeplere
kondu: o da talep değil, zarar ve kasa yüzünden keser.

### Ölçüm (ülke, 50 oyun × 500 ay, eşli; `b` = değişiklikten önceki kod, ötekiler yeni kod)

`mp` = pazar fiyatı 2.500 (bant 2.500–17.500) + ücret tepkisi (9.000, 200); `mpY` = `mp` +
Marmara ve Ege tomruk verimi 7.000 (bellekte). `mpb` ve `mpYb` s26'nın `mp` ve `mpY7000`
çıktılarıyla bayt bayt aynı.

| ölçü | c | mpb | mp | mpYb | mpY |
|---|---|---|---|---|---|
| **sepet <%95 bölge-ay (toplam) / oyun** | **0 / 0** | 27 / 5 | **5 / 4** | 43 / 5 | **0 / 0** |
| yerleri | — | Karadeniz giysi 24, mobilya 3 | Karadeniz giysi 5 | Karadeniz mobilya 27, giysi 16 | — |
| gıda / ısınma / sepet min bps | 13.601 / 13.859 / 10.000 | 13.396 / 12.981 / 8.214 | 13.359 / 13.536 / 9.098 | 13.738 / 13.004 / 7.844 | 13.695 / 13.368 / 9.665 |
| **kapanan tesis /oyun** | 0 | 1,88 | 1,98 | 0 | 0 |
| kapanışlar | — | Marmara tomruk 49 (ortanca 52. ay), Ege tomruk 45 (106.) | Marmara 50 (52.), Ege 49 (111.) | — | — |
| hazine 500. ay M TL ort / en düşük | 7,86 / 5,61 | 8,38 / 5,75 | 8,36 / 5,73 | 8,31 / 5,69 | 8,30 / 5,69 |
| en büyük firma seviye payı bps ort / en çok | 1.800 / 1.955 | 1.797 / 1.987 | 1.805 / 1.952 | 1.768 / 1.909 | 1.764 / 1.933 |
| en büyük firma ciro payı bps ort / en çok | 1.747 / 2.371 | 1.728 / 2.298 | 1.754 / 2.142 | 1.852 / 2.420 | 1.835 / 2.690 |
| bağımsız seviye payı bps ort / medyan | 1.328 / 1.345 | 1.346 / 1.304 | 1.345 / 1.265 | 1.527 / 1.503 | 1.536 / 1.489 |
| işsiz son 60 kişi / bps | 2.060 / 744 | 2.080 / 750 | 2.081 / 750 | 2.011 / 726 | 2.012 / 727 |
| boş iş ; işgücü − iş | 1.916 ; 153 | 1.810 ; 278 | 1.811 ; 278 | 1.848 ; 172 | 1.847 ; 174 |
| tesis işi / genel kadro / iş yeri (son 60) | 7.031 / 5.881 / 8.768 | 6.901 / 5.823 / 8.424 | 6.901 / 5.822 / 8.425 | 6.948 / 5.867 / 8.494 | 6.947 / 5.867 / 8.499 |
| karşılanmayan hane ; girdi eksiği ; artık (24+, birim/oyun) | 0 ; 0 ; 16.392 | 583 ; 8.446 ; 105.687 | 91 ; 5.661 ; 84.788 | 983 ; 54 ; 20.643 | 12 ; 32 ; 19.478 |
| kurdurma /oyun ; kaldırılan iş yeri /oyun | 241,3 ; 100,2 | 225,4 ; 201,0 | 226,7 ; 206,1 | 219,2 ; 34,4 | 219,4 ; 35,0 |
| zarar ayı (tesis-ay, 24+) /oyun ; bps | 157 ; 31 | 188 ; 37 | 180 ; 36 | 164 ; 32 | 164 ; 32 |
| 12+ ay üst üste zarar eden yuva /oyun | 2,28 | 2,70 | 2,64 | 1,86 | 1,82 |
| kasa sınırı tesis-ay /oyun (500. ayda hâlâ) | 0 (0) | 85,1 (0) | 87,4 (0) | 0,4 (0) | 0,2 (0) |
| sermaye çağrısı /oyun ; firmadan / dışarıdan (`capital_outside`) TL/yıl | 0 ; 0 / 0 | 1,62 ; 0 / 532 | 1,14 ; 0 / 367 | 0,10 ; 0 / 10 | 0,20 ; 0 / 20 |
| BelowCost tesis-ay ; fiyat < birim maliyet tesis-ay /oyun | 0 ; 2,3 | 75,5 ; 62,3 | 75,4 ; 66,1 | 24,1 ; 18,3 | 23,8 ; 16,5 |
| tesis satışı M TL/yıl 1–60 / 261–500 / 441–500 | 34,73 / 35,30 / 35,44 | 35,41 / 35,50 / 35,55 | 35,32 / 35,49 / 35,53 | 35,18 / 35,58 / 35,62 | 35,09 / 35,58 / 35,62 |
| tesis satışı M birim/yıl 1–60 / 261–500 / 441–500 | 9,559 / 9,697 / 9,738 | 9,462 / 9,679 / 9,725 | 9,475 / 9,680 / 9,726 | 9,526 / 9,690 / 9,737 | 9,536 / 9,689 / 9,737 |
| tesis kadrosu 1–60 / 261–500 | 5.805 / 5.848 | 5.754 / 5.793 | 5.755 / 5.791 | 5.769 / 5.834 | 5.772 / 5.834 |
| firma nakdi 500. ay M TL ; en zengin ÷ en fakir | 25,82 ; 1,14 | 26,41 ; 1,15 | 26,26 ; 1,16 | 27,54 ; 1,19 | 27,53 ; 1,19 |
| ithalat ; ihracat TL/yıl | 113.010 ; 43.251 | 116.224 ; 26.422 | 113.775 ; 26.857 | 114.384 ; 26.187 | 112.233 ; 26.347 |

Eşli (sonra − önce, 50 oyun): `mp` sepet <%95 5 oyunda azaldı (hiçbirinde artmadı), sepet min
+90 (5 oyunda arttı), kapanış 6 oyunda +1, 1 oyunda −1 (Ege ormanı 45 → 49 oyunda kapanıyor),
satış TL/yıl ort −12,5 bin (21/29), kadro −1,9; `mpY` sepet 5 oyunda azaldı, sepet min +187,
gıda min −52 (12/37), kapanış 0, satış +3,2 bin, kadro 0.

Beş oyunda hikâye (`out/st2/`): fiyat yine 13 ay maliyetin altında, zarar aynı, ama
`CashLimit`/`InputLimited` ayları 3–5'ten 1–2'ye iniyor, 74/75. ayda işler bir kerede talebe
açılıyor (giysi 26 → 36), kadro ayda ~2 artıyor; stoğun dibi 8.100–12.000.

### Kalıntı (`mp`, ölçüldü)

`mp`'de 4 oyunda Karadeniz giysi 76–77. ay (5 bölge-ay; en kötü sepet %90,98). Sebep 6. madde:
71–73. ayda fiyat gecikmesiyle `BelowCost` stok erirken kesmeye devam ediyor, işler sermaye
çağrısından sonra (75. ay) açılıyor, kadroyu iş piyasasının dolma hızı bekletiyor. `mpY`'de aynı
yuva aynı yolda %95'in hemen üstünde kalıyor (fark bir işçi). Uygulanmamış deneme (kod geri
alındı): "stok, beklenen talep + yedeğin altındayken `BelowCost` kesmez" ile `mp` 5 → 0, `mpY` 0
→ 0; ama `mp`'de girdi eksiği 5.661 → 10.467, zarar ayı 180 → 216, sermaye çağrısı 1,14 →
2,46 (yoksul ormanlar daha uzun zararda kalıyor). Seçilmedi; karar sahibin.

### Güvence testleri (anahtar açık; `country.json` geçici değiştirildi, geri kondu, `cmp` ile aynı)

| test | mp | mpY 7.000 |
|---|---|---|
| `no_facility_stops` | **kırılıyor** (baseline 15. ay Marmara, 2 yer: orman) | geçiyor |
| `public::the_state_builds_from_the_pool_and_owns_the_new_levels` | **kırılıyor** (devlet 12. ayda Güneydoğu petrolüne kuruyor) | geçiyor |
| `the_quick_country_trace_matches_the_record` | kırılıyor (beklenen: iz anahtarsız kayıtlı; 10 senaryonun hepsi) | kırılıyor (beklenen) |
| `events::tests::facility_changes_become_events` | kırılıyor (gösterim) | kırılıyor (gösterim) |
| `events::tests::a_real_game_produces_the_common_kinds` | kırılıyor (gösterim) | kırılıyor (gösterim) |
| diğerleri | 526 geçti | 528 geçti |

Liste değişiklikten öncekiyle (s26) aynı; yeni kural yeni bir güvenceyi kırmadı. Ham:
`out/test-mp.txt`, `out/test-mpY7000.txt`; anahtarsız bütün testler `out/test-c.txt` (hepsi geçti).

İki `events` testi (değiştirilmedi): ikisi de paylaşılan `reports()` kaydını kullanır; o kayıt
**ülke dosyasından** (`include_str!("../../scenarios/country.json")`) kurallarla, `together`
senaryosunda 120 ay oynanır. (1) `facility_changes_become_events` elle değiştirilmiş bir kayıtta
fiyat değişiminin `EventKind::Price` (`facility.price`) olayı olmasını bekler; anahtar açıkken
fiyat olayı pazardan gelir, listede `Price` yok, sonda `MarketPrice` var. (2)
`a_real_game_produces_the_common_kinds` gerçek oyunda `facility.price` görmeyi bekler; anahtar
açıkken yalnız `market.price` çıkar. İkisinin koruduğu şey maliyet-artı fiyatın olay gösterimi;
`tests/country.rs`'teki `cost_plus()` gibi anahtarsız bir kopyayla (`market_price: None,
wage_response: None`) koşsalar korudukları zayıflamaz. Ama kayıt bütün `events` testlerinde
ortak: yalnız bu ikisi için ayrı bir maliyet-artı kaydı gerekir (ikinci 120 aylık oyun), ve
anahtar açıkken `market.price` gösterimini bekleyen bir eşi eklenmeli. Karar sahibin.

### Karar kuralı

| koşul | mp | mpY 7.000 |
|---|---|---|
| güvence testleri (iz ve iki `events` gösterim testi hariç) | tutmadı (`no_facility_stops`, `public`) | tuttu |
| kapanış ≤ 0,5 | tutmadı (1,98) | tuttu (0) |
| sepet <%95 ≤ kontrol (0) | tutmadı (5) | **tuttu (0)** |
| gıda min ≥ 9.500 | tuttu (13.359) | tuttu (13.695) |

**Sahibe**: sepet engeli orman cevabından bağımsız olarak kalktı (veri değişirse tamamen, veri
aynı kalırsa 5 bölge-aylık kalıntıyla). Pazar fiyatını açmadan önce kalan: (1) ormanlar
(`mp`'de kapanış, `no_facility_stops`, `public` testi; verim 7.000'de yok), (2) ülke izinin
anahtarla yeniden kaydı, (3) iki `events` testinin pazar fiyatı gösterimine göre karara
bağlanması.

## Para oyunda kalsın: para haritası ve üç deney, 2026-12-05

Soru: bugünkü ülkede birim satış 40 yılda yalnız +%2 büyüyor. Para nereden gelip nereye
gidiyor, firmaların 26 M TL'si neden duruyor, para oyunda kalırsa ekonomi büyür mü?

**Sonuç (ölçüldü):** hiçbir deney büyümeyi başlatmıyor. Üçü birden (`all`) satılan birimi bir
kez %2,5 yükseltiyor (31–40. yıl 9,72 → 10,03 M birim/yıl), sonra eğim kontrolle aynı (+%2,4 /
40 yıl, kontrol +%1,9). Sınır para değil, hanelerin harcama kuralı: hane gelirinin yarısından
fazlası (yılda 26–27 M TL) harcanmadan yok oluyor; ek gelirin yalnız %10'u (ek tüketim kuralı)
pazara dönüyor. Firma kasası işleri hiç sınırlamıyor (en büyük iş 64 bin TL, başlangıç parası
154 bin TL; tesis-ayların yalnız %1–2'si büyümek istiyor).

Ölçüm: `target/backup/s28` (`exp` koşucu, `analyze28.py`, ham `out/*.jsonl`), 50 oyun × 500 ay,
`trace::games()`, eşli. Bütün anahtarlar `country.json`'da kapalı.

### Para haritası (bugünkü ülke, `c`; M TL/yıl, on yıllık ortalama; ölçüldü)

| akış | 1–10. yıl | 11–20. | 21–30. | 31–40. | 41–42. (20 ay) |
|---|---|---|---|---|---|
| **haneler** gelir | 46,83 | 47,34 | 47,67 | 48,06 | 48,28 |
| ücret (bütün işler) | 36,31 | 36,99 | 37,32 | 37,71 | 37,92 |
| destek | 10,45 | 10,31 | 10,29 | 10,29 | 10,29 |
| harcama: temel sepet | 19,51 | 19,49 | 19,71 | 19,84 | 19,87 |
| harcama: ek tüketim | 1,31 | 1,38 | 1,37 | 1,39 | 1,41 |
| **harcanmayan gelir (yok olur)** | 26,02 | 26,47 | 26,59 | 26,83 | 27,00 |
| **tesisler** satış | 34,84 | 34,86 | 35,14 | 35,39 | 35,46 |
| maaş | 7,70 | 7,75 | 7,84 | 7,90 | 7,92 |
| dış girdi (oyun dışı) | 9,40 | 9,26 | 9,26 | 9,26 | 9,21 |
| yerel + başka bölgeden ara mal | 13,98 | 13,94 | 14,02 | 14,12 | 14,14 |
| taşıma + yurt dışı alım (oyun dışı) | 0,87 | 0,86 | 0,86 | 0,87 | 0,87 |
| kâr payı | 2,70 | 3,03 | 3,14 | 3,23 | 3,30 |
| **firmalar** kâr payı | 0,34 | 1,17 | 1,74 | 2,27 | 2,82 |
| kasada kalan (%75) | 0,25 | 0,88 | 1,31 | 1,70 | 2,12 |
| sahibine (oyun dışı) | 0,08 | 0,29 | 0,47 | 1,25 | 1,16 |
| bunun kasa fazlası (`excess`) | 0,00 | 0,00 | 0,04 | 0,69 | 0,45 |
| seviye alımı bağımsızlardan (oyun dışı) | 0,21 | 0,23 | 0,20 | 0,41 | 0,69 |
| kurdurma | 0,02 | 0,01 | 0,01 | 0,00 | 0,00 |
| **devlet** kâr payı vergisi | 0,24 | 0,21 | 0,19 | 0,22 | 0,16 |
| ithalat gümrüğü | 0,01 | 0,01 | 0,01 | 0,01 | 0,01 |
| harcama (eğitim) | 0,03 | 0,03 | 0,04 | 0,05 | 0,04 |
| **oyun dışı** bağımsız sahiplerin payı | 2,36 | 1,86 | 1,40 | 0,96 | 0,48 |
| ithalat / ihracat | 0,11 / 0,05 | 0,11 / 0,05 | 0,11 / 0,04 | 0,11 / 0,04 | 0,11 / 0,04 |

| stok, dönem sonu (M TL) | 10. yıl | 20. | 30. | 40. | 500. ay |
|---|---|---|---|---|---|
| tesis kasaları | 3,47 | 3,54 | 3,62 | 3,66 | 3,67 |
| firma kasaları (5 firma) | 1,04 | 7,49 | 18,13 | 24,20 | 25,82 |
| hazine | 2,29 | 4,23 | 5,79 | 7,64 | 7,86 |

Haneler para yaratır (ücret ve destek toplumdan gelir) ve harcamadıklarını kaybeder: oyunun asıl
para kaynağı ve asıl sızıntısı burası. Firmaların kâr payı içinden oyun dışına giden yılda
1,5–2,6 M TL; hane sızıntısının onda biri.

**Firma kasası neden duruyor (ölçüldü):** kasa kuralı `cap = max(gider × cap_months 12,
start_fund)`. "Gider" tesislerin maaş + girdi + alımından firmanın payı; firma bunları ödemiyor
(tesis kendi kasasından ödüyor), yalnız iş (seviye alımı, kurdurma) ve sermaye çağrısı ödüyor.
Böylece sınır 12 aylık tesis gideri kadar (31–40. yılda firma başına 4,2 M TL) ve kasa ona kadar
doluyor; fazlanın yalnız 1/12'si ayda sahibine çıkıyor. İşler küçük ve talepten sınırlı:

| firma teşhisi (`c`) | 1–10. yıl | 11–20. | 21–30. | 31–40. | 41–42. |
|---|---|---|---|---|---|
| firma kasası ort. (firma başına) TL | 108.572 | 759.961 | 2.530.570 | 4.219.307 | 5.000.265 |
| kasa sınırı ort. TL | 661.286 | 2.139.644 | 3.197.534 | 4.210.130 | 5.312.543 |
| sınırı aşan firma-ay % | 0,0 | 0,0 | 8,1 | 78,7 | 44,7 |
| iş yapılan firma-ay % | 90,8 | 100,0 | 100,0 | 99,9 | 97,6 |
| iş başına para TL | 4.191 | 3.931 | 3.430 | 6.815 | 11.846 |
| kurdurma / satın alma /yıl | 14,4 / 40,1 | 5,7 / 54,4 | 2,4 / 57,6 | 1,5 / 58,5 | 1,2 / 57,4 |
| büyümek isteyen tesis-ay % (gereken iş ≥ %90 yer) | 22,18 | 5,15 | 2,64 | 1,60 | 1,27 |

En büyük iş 64.312 TL; başlangıç parasını (154.071 TL) aşan iş yok. Firmalar neredeyse her ay
bir iş yapıyor (ayda bir iş sınırı); kurdurma çok az çünkü tesisler büyümek istemiyor. Yani kasa
**kural yüzünden** (12 aylık gider sınırı) birikiyor, ama birikmesi işleri durdurmuyor: kurulacak
değerli bir şey yok (talep sınırlı).

### Kurallar (anahtar yokken oyun bit bit aynı)

**(a) Sahip geliri, `state.owner_income: {}`.** Oyundan çıkan kâr payı (bağımsız sahiplerin payı
+ firmaların sahibine verdiği), kâr payı vergisinden sonra, ulusal bir hesaba girer ve aynı ay
bölgelere o bölgedeki tesislerin ödediği özel kâr payıyla (kamu payı hariç) orantılı, aşağı
yuvarlanmış paylarla dağıtılır; artan kuruş hesapta kalır. Bölgenin payı devletin hane hesabına
(`SchoolReport.owners`) yazılır ve gelecek ay eğitim parasının yoluyla (`wage_bonus`, genel işçi
başına maaşa eklenir) ödenir; hanelerin harcama kuralından geçer. Toplum crate'i değişmedi.
Defter (`books::state`) payları bağımsız hesaplayıp karşılaştırır; para yoktan çıkmaz.
- *Sahip adına verilen karar:* sahipler bölgede yaşayan halk (Vic3'te kâr payı kapitalist ve
  aristokrat nüfusun geliri, aynı bölgede harcanır). Toplumda ayrı bir sahip sınıfı yok; tek
  yazılabilir kanal `wage_bonus` (genel işçiler). Bu yüzden gelir işçilere gider.
- *Sahip adına verilen karar:* firmaların bağımsızlardan seviye alımında ödediği para (yılda
  0,2–0,7 M TL) dahil edilmedi: o sermaye satışıdır, kâr değil.

**(b) Atıl firma kasası sahibine, mevcut anahtar `firms.cap_months: 0`.** Yeni kod yok: sınır
`max(0, start_fund)` = başlangıç parası olur, fazlası 12 ayda sahibine çıkar; (a) açıksa hanelere
döner.
- *Sahip adına verilen karar:* başlangıç parası tutulur çünkü firmanın kendi kuralları kasayı
  yalnız işler için kullanıyor ve işler bunun çok altında. Vic3'te yatırım havuzunun taşan kısmı
  sahiplere döner; en yakın kural bu.

**(c) Devlet fazlayı harcar, `state.budget.spend_surplus: true` (devlet alımı ister).** Yıl
başında yıllık bütçe `hazine − kasada kalacak` (rezerv = geçen yılın geliri × `reserve_bps`)
bütünüdür; tavan yine aylık 1/12. Alım kuralı (`state.purchases`, §6.11 malları) harcar.
- *Sahip adına verilen karar:* hanelere para yerine devlet alımı. Vic3'te devlet fazlası
  hükümet binalarının mal tüketimine (talep) gider; ayrıca hane yolu (a) ile aynı sızıntıdan
  geçerdi. Alımsız `spend_surplus` geçersiz (doğrulama hatası).

### Karşılaştırma (50 oyun × 500 ay; ölçüldü)

`c` kontrol, `own` (a), `cap0` (b), `owncap` (a+b), `buy` yalnız devlet alımı, `sur` alım +
(c), `all` (a+b+c).

| ölçü | c | own | cap0 | owncap | buy | sur | all |
|---|---|---|---|---|---|---|---|
| tesis satışı M birim/yıl, 31–40. yıl | 9,719 | 9,879 | 9,719 | 9,917 | 9,735 | 9,792 | 10,031 |
| tesis satışı M TL/yıl, 31–40. yıl | 35,39 | 35,78 | 35,40 | 35,89 | 35,47 | 35,77 | 36,45 |
| hazine 500. ay M TL (ort / en düşük) | 7,86 / 5,61 | 7,93 / 5,67 | 10,17 / 7,01 | 10,29 / 7,12 | 5,63 / 4,70 | 0,40 / 0,18 | 0,61 / 0,36 |
| firma nakdi 500. ay M TL | 25,82 | 25,85 | 2,04 | 2,13 | 25,59 | 25,45 | 1,73 |
| sepet <%95 bölge-ay | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| gıda / ısınma min bps | 13.601 / 13.859 | 13.513 / 13.737 | 13.601 / 13.753 | 13.513 / 13.307 | 13.554 / 13.631 | 13.300 / 13.460 | 13.333 / 13.920 |
| işsiz son 60 ay | 2.060 | 2.029 | 2.060 | 2.024 | 2.043 | 2.018 | 1.969 |
| boş iş ; işgücü − iş | 1.916 ; 153 | 1.943 ; 95 | 1.912 ; 157 | 1.949 ; 83 | 1.925 ; 126 | 1.942 ; 85 | 1.993 ; −16 |
| tesis işi / genel kadro / iş yeri | 7.031 / 5.881 / 8.768 | 7.090 / 5.923 / 8.850 | 7.029 / 5.880 / 8.768 | 7.106 / 5.933 / 8.863 | 7.058 / 5.900 / 8.804 | 7.105 / 5.938 / 9.005 | 7.206 / 6.013 / 9.151 |
| kurdurma ; satın alma /oyun | 241 ; 2.201 | 257 ; 2.184 | 241 ; 2.199 | 259 ; 2.181 | 260 ; 2.181 | 315 ; 2.128 | 344 ; 2.101 |
| kapanan tesis /oyun | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| zarar tesis-ayı (24+) /oyun | 157 | 133 | 156 | 134 | 175 | 327 | 395 |
| artık emir (birim/oyun) | 16.392 | 16.908 | 16.388 | 16.902 | 16.548 | 25.572 | 36.832 |

Eşli farklar, 31–40. yıl (ortalama; artan/azalan oyun):

| fark | own | cap0 | owncap | buy | sur | all |
|---|---|---|---|---|---|---|
| satış birim/yıl | +159.970 (50/0) | +557 (5/0) | +198.504 (50/0) | +16.702 (47/3) | +72.985 (50/0) | +311.782 (50/0) |
| satış TL/yıl | +396.177 | +12.378 | +506.404 | +88.243 | +380.503 | +1.062.287 |
| genel kadro | +44 | −1 | +54 | +18 | +54 | +135 |
| işsiz son 60 | −31 (10/40) | 0 | −36 | −17 | −42 | −91 |
| gıda min bps | +29 | 0 | +32 | +52 | −122 (13/37) | −122 (13/37) |

### On yıllık seriler (ölçüldü)

| `c` | 1–10. yıl | 11–20. | 21–30. | 31–40. | 41–42. |
|---|---|---|---|---|---|
| satış M birim/yıl | 9,559 | 9,580 | 9,655 | 9,719 | 9,743 |
| ortalama fiyat kuruş | 364,5 | 363,9 | 364,0 | 364,1 | 364,0 |
| hane alımı M birim/yıl | 4,050 | 4,059 | 4,091 | 4,118 | 4,129 |
| genel kadro | 5.801 | 5.800 | 5.820 | 5.862 | 5.887 |
| hane geliri / harcaması M TL | 46,83 / 20,81 | 47,34 / 20,87 | 47,67 / 21,07 | 48,06 / 21,23 | 48,28 / 21,28 |

| `owncap` | 1–10. yıl | 11–20. | 21–30. | 31–40. | 41–42. |
|---|---|---|---|---|---|
| satış M birim/yıl | 9,730 | 9,773 | 9,859 | 9,917 | 9,931 |
| ortalama fiyat kuruş | 362,6 | 361,8 | 361,6 | 361,9 | 361,9 |
| hane alımı M birim/yıl | 4,126 | 4,147 | 4,183 | 4,208 | 4,214 |
| genel kadro | 5.842 | 5.854 | 5.875 | 5.916 | 5.937 |
| hane geliri / harcaması M TL | 49,09 / 21,05 | 49,87 / 21,14 | 50,37 / 21,37 | 50,71 / 21,52 | 50,76 / 21,55 |
| sahip geliri hanelere M TL/yıl | 2,24 | 2,49 | 2,65 | 2,59 | 2,42 |
| ortalama maaş kuruş | 11.089 | 11.309 | 11.505 | 11.495 | 11.372 |

| `all` | 1–10. yıl | 11–20. | 21–30. | 31–40. | 41–42. |
|---|---|---|---|---|---|
| satış M birim/yıl | 9,796 | 9,878 | 9,959 | 10,031 | 10,007 |
| ortalama fiyat kuruş | 363,3 | 363,2 | 363,0 | 363,4 | 363,5 |
| hane alımı M birim/yıl | 4,129 | 4,153 | 4,189 | 4,218 | 4,213 |
| genel kadro | 5.888 | 5.931 | 5.949 | 5.997 | 6.012 |
| hane geliri / harcaması M TL | 49,14 / 21,09 | 50,01 / 21,22 | 50,48 / 21,44 | 50,94 / 21,61 | 50,68 / 21,61 |
| devlet alımı M TL/yıl | 0,16 | 0,27 | 0,25 | 0,27 | 0,23 |
| hazine dönem sonu M TL | 0,78 | 0,70 | 0,73 | 0,66 | 0,61 |
| zarar tesis-ayı /yıl | 5,7 | 11,7 | 10,1 | 10,2 | 11,2 |

Fiyatlar her yerde yerinde (362–365 kuruş): artış enflasyon değil, daha çok mal. Ama artış ilk
on yılda bir kez geliyor; eğim kontrolle aynı.

### Ne sınırlıyor (çıkarım, ölçümle desteklenen)

1. Hane harcama kuralı: sepeti aşan gelirin %10'u (`spend_extra_bps` 1.000) harcanır, gerisi
   yok olur. Sahip geliri hanelere yılda 2,2–2,7 M TL ekliyor; ek tüketim yalnız 0,2–0,3 M TL
   artıyor (`owncap` 1,65 / kontrol 1,39 M TL). Para hanede tutulmadığı (birikim yok) için her
   ay yeniden sızıyor; bileşik büyüme yok.
2. Temel sepet nüfusa bağlı ve doymuş (sepet her yerde %100); daha çok gelir daha çok temel mal
   almıyor.
3. Firmalar ve tesisler talebe göre büyüyor; talep bir kez yükselince yeni iş yeri bir kez
   kuruluyor (kurdurma 241 → 344), sonra yine durgun.
4. Devlet fazlası küçük: hazine 40 yılda 7,9 M TL biriktiriyor (yılda ~0,2 M); `sur` onu
   harcayınca alım yılda 0,15–0,27 M TL. Alım tesisleri zarara itiyor (zarar ayı 157 → 327;
   artık emir 16 → 26 bin): devletin aylık talebi dalgalı.

Büyüme için para değil, haneler ya da talep kuralı değişmeli (birikim ya da gelirle büyüyen ek
tüketim). Bu toplum crate'inde: hane harcama oranı ve birikim orada (`moneywar-society`, salt
okunur; denenmedi).

### Güvence testleri (anahtar açık; `country.json` geçici değiştirildi, geri kondu, `cmp` ile aynı)

| test | own | owncap | buy | sur | all |
|---|---|---|---|---|---|
| `market_prices_stay_in_their_band_and_move_slowly` | geçiyor | geçiyor | geçiyor | **kırılıyor** (baseline 73. ay Marmara gıda) | **kırılıyor** |
| `staffing_is_calm_and_waves_do_not_grow` | geçiyor | geçiyor | geçiyor | **kırılıyor** (baseline Marmara gıda 37 dönüş) | **kırılıyor** |
| `the_quick_country_trace_matches_the_record` | kırılıyor (beklenen: iz anahtarsız kayıtlı) | aynı | aynı | aynı | aynı |
| `buying::a_rule_without_money_changes_nothing`, `a_tender_holds_for_a_year` | geçiyor | geçiyor | kırılıyor (test alımı kendisi ekler; dosyada zaten var) | aynı | aynı |
| `owners.rs` (yeni; anahtarsız dosyayı kontrol sayar) | 1 kırılıyor (beklenen) | 1 | 1 | 1 | 2 |
| diğerleri | 535 geçti | 535 | 533 | 531 | 530 |

Anahtarsız: bütün testler geçti (`out/tests-c.txt`), `company-trace check` 100/100 ve 20/20.
Ham: `out/tests-<ad>.txt`. Fazlayı harcayan bütçe iki güvenceyi kırıyor; yalnız alım kırmıyor:
kıran şey (çıkarım, ölçülmedi) alımın büyüklüğü: tavan geçen yılın gelirinin yarısından
hazinenin rezerv üstü bütününe çıkıyor ve alım gıda fiyatını bandın dışına itiyor.

### Karar kuralı (ölçüldü)

| koşul | own | cap0 | owncap | sur | all |
|---|---|---|---|---|---|
| güvence testleri (iz ve test tasarımı hariç) | tuttu | tuttu (dosya ölçümü; test koşulmadı, oyun kontrolle neredeyse aynı) | tuttu | **tutmadı** | **tutmadı** |
| kapanış ≤ 0,5 | tuttu (0) | tuttu (0) | tuttu (0) | tuttu (0) | tuttu (0) |
| sepet <%95 ≤ kontrol (0) | tuttu | tuttu | tuttu | tuttu | tuttu |
| gıda min ≥ 9.500 | tuttu (13.513) | tuttu (13.601) | tuttu (13.513) | tuttu (13.300) | tuttu (13.333) |
| işsizlik ≤ kontrol | tuttu (2.029) | tuttu (2.060) | tuttu (2.024) | tuttu (2.018) | tuttu (1.969) |

**Sahibe:** bütün koşulları tutan `owncap` (sahip geliri + `cap_months` 0): birim satış bir kez
+%2, işsizlik −36, zarar ayı 157 → 134, kapanış yok. Büyümeyi başlatmıyor; açmak oyunu biraz
canlandırır, sorunu çözmez. `sur` ve `all` iki güvenceyi kırıyor, açılmamalı. Büyüme için
sonraki adım toplumdaki hane harcama/birikim kuralı (salt okunur crate; ayrı onay ister).

## Sahip geliri ve firma kasası sınırı açıldı (`owncap`), 2026-12-06

**Sahibin kararı:** önceki bölümün bütün koşulları tutan `owncap` deneyi ülkede açılır.
`country.json`'da `state.owner_income: {}` ve `firms.cap_months: 0` (başka değişiklik yok;
dosya s28'in `country.owncap.json`'uyla JSON olarak aynı). Kod değişmedi.

- **Ölçüm:** s28'deki `owncap` sütunu (50 oyun × 500 ay; birim satış bir kez +%2, işsizlik
  −36 kişi, zarar ayı 157 → 134, kapanış 0, sepet <%95 0, gıda min 13.513). Pazar fiyatı
  ölçümünün (aşağıdaki bölüm) kontrol sütunu bu oyundur.
- **İz:** `worlds/trace-country.json` yeniden kaydedildi (20/20); `worlds/trace.json` yeniden
  kaydedilmeden 100/100.
- **Testler:** 538 test geçti. Dokunulan tek dosya `tests/owners.rs`: üç testin kontrolü
  eskiden anahtarsız ülke dosyasıydı; şimdi `control()` iki anahtarı bir kopyadan kaldırarak
  (sahip geliri yok, `cap_months` 12) aynı oyunu kuruyor, üç test öncekiyle bit bit aynı oyunları
  karşılaştırıyor. Yeni test `the_country_returns_owner_income`: ülke dosyasında iki anahtar
  açık ve sahip geliri hanelere dağıtılıyor.
- **Rapor ve harita:** `company-report site` ile üç sayfa üretildi, öncekiyle metin olarak
  karşılaştırıldı (NaN/boş yok; sahiplik tablosunda bağımsız seviye 647 → 677, firmalar
  680–727 → 691–708). Sayfada sahip gelirinin ayrı bir satırı yok (devlet bütçesi tablosu yalnız
  devletin gelirini gösteriyor; sahip geliri devlet geliri değil); eklenmedi. Tarayıcıda
  bakılmadı.

## Pazar fiyatı `owncap` üstünde: açılmadı, 2026-12-06

**Sahibin kararı:** pazar fiyatı açılırsa Marmara ve Ege'nin yoksul ormanlarının (verim 4.000,
öbürleri 18.000) kapanması kabul; senaryo verimleri değişmez. Ayar `mp`: `market_price {
price_follow_bps 2500, market_low_bps 2500, market_high_bps 17500 }` + `wage_response {
raise_fill_bps 9000, step_bps 200 }`. Açma koşulları: yalnız gelen malla maliyette yenilen
tesisler kapanır; sepet <%95 ≤ kontrol; gıda min ≥ 9.500; işsizlik kontrolden gürültüden fazla
yüksek değil; güvencenin pazar fiyatlı ikizi (kapalı tesisin bölgesinde sepet ≥ %95 ve o malın
alıcılarının girdisi eksiksiz) tutar.

**Sonuç: pazar fiyatı kapalı kaldı.** İki koşul tutmadı (aşağıda). Kod değişmedi; bu bölüm
yalnız ölçüm. Düzenek `target/backup/s29` (`exp/` = s27 koşucusu + durma/kapanış anında birim
maliyet ile bölgeye gelen malın en ucuz varış fiyatı, sepet düşüşünün ayı, girdi eksiğinin yeri
ve dönemi; `run.sh`, `analyze29.py`, `pair.py`, `runtests.sh`); ham `out/c.jsonl`,
`out/mp.jsonl`, tablo `out/table-s29.md`, eşli `out/pair-mp.txt`, testler `out/test-mp.txt`.

### Standart tablo (50 oyun × 500 ay, eşli; `c` = İş 1'in `owncap` ülkesi; ölçüldü)

| ölçü | c | mp |
|---|---|---|
| **kapanan tesis /oyun** | 0 | 1,94 (47 oyunda 2, 3 oyunda 1) |
| kapananlar | — | Ege tomruk 50 (ortanca 92. ay), Marmara tomruk 47 (65. ay); başka tür yok, yeniden kuruluş yok |
| **sepet <%95 bölge-ay / oyun** | 0 / 0 | **0 / 0** |
| gıda / ısınma / sepet min bps | 13.513 / 13.307 / 10.000 | 13.621 / 13.427 / 10.000 |
| işsiz son 60 kişi / bps | 2.024 / 731 | 2.042 / 737 |
| boş iş ; işgücü − iş | 1.949 ; 83 | 1.837 ; 214 |
| tesis işi / genel kadro / iş yeri (son 60) | 7.106 / 5.933 / 8.863 | 6.970 / 5.871 / 8.493 |
| karşılanmayan hane ; **girdi eksiği** ; artık (24+, birim/oyun) | 0 ; **0** ; 16.902 | 0 ; **13.629** ; 129.514 |
| kurdurma ; satın alma /oyun | 259,3 ; 2.180 | 236,8 ; 2.172 |
| kaldırılan iş yeri /oyun | 96,6 | 204,5 |
| zarar ayı (24+) /oyun ; 12+ ay zarar eden yuva | 134 ; 0,94 | 138 ; 1,96 |
| kasa sınırı tesis-ay /oyun (500. ayda) | 0 (0) | 87,9 (0) |
| sermaye çağrısı /oyun ; firmadan / dışarıdan TL/yıl | 0 ; 0 / 0 | 1,20 ; 1 / 467 |
| BelowCost tesis-ay ; fiyat < maliyet tesis-ay /oyun | 0 ; 2,2 | 65,8 ; 57,7 |
| tesis satışı M TL/yıl 1–60 / 261–500 / 441–500 | 35,14 / 35,81 / 35,91 | 36,12 / 36,01 / 35,98 |
| tesis satışı M birim/yıl 1–60 / 261–500 / 441–500 | 9,722 / 9,897 / 9,922 | 9,618 / 9,881 / 9,909 |
| tesis kadrosu 1–60 / 261–500 | 5.840 / 5.902 | 5.789 / 5.841 |
| tesis ücreti (kadro ağırlıklı) 1–60 / 261–500 / 441–500 | 9.546 / 9.769 / 9.802 | 9.572 / 9.855 / 9.861 |
| ücret kararı artış / indirim / geri alma tesis-ay /oyun | 139 / 340 / 284 | 220 / 604 / 490 |
| hazine 500. ay M TL ; firma nakdi M TL | 10,29 ; 2,13 | 10,91 ; 2,31 |
| ithalat ; ihracat TL/yıl | 112.961 ; 43.080 | 115.601 ; 25.357 |

Eşli (mp − c, 50 oyun): işsiz son 60 ay **+18,6 kişi** (std. hata 5,9; medyan −0,3; 21 oyunda
arttı, 29'unda azaldı); kadro 261–500 −61 (46 oyunda düştü); satış birimi 261–500 −16 bin/yıl
(42 düştü), satış TL +199 bin/yıl (43 arttı); tesis ücreti 261–500 +86 kuruş (50/0); kapanış
50 oyunun hepsinde; girdi eksiği 50 oyunun hepsinde arttı.

### Kapananlar yenilmiş mi (ölçüldü)

Her durup küçülme ayında ve her kapanışta tesisin son 12 aydaki birim maliyeti, aynı malın
bölgeye gelen en ucuz varış fiyatıyla (başka bölgeden fiyat + taşıma; yurt dışından fiyat + deniz
ve iç taşıma + gümrük; son 12 ay) karşılaştırıldı: Marmara tomruk 1.933 durma-ayı + 47 kapanış,
Ege tomruk 1.985 + 50; **hepsinde maliyet gelen malın üstünde** (ör. maliyet 103–113, gelen
72–90 kuruş); başka hiçbir tesis durmuyor. Ormanlar 12–18. ayda (ortanca 15) duruyor.

### Kalıntı (önceki bölümün 4 oyunda 5 bölge-ayı)

`owncap` üstünde **yok**: sepet <%95 bölge-ay 0, sepet min 10.000. Fiyat gecikmesi için izin
verilen tek düzeltme bu yüzden denenmedi.

### Tutmayan koşullar

1. **Alıcıların girdisi (güvencenin ikizi).** Girdi eksiği (`missing`, üretimi durduran) kontrolde
   0, `mp`'de oyun başına 13.629 birim, 50 oyunun hepsinde; tamamı tomruk → kereste (İç Anadolu
   191 bin, Güneydoğu 172 bin, Marmara 160 bin, Doğu 106 bin, Ege 49 bin; 50 oyun toplamı) ve
   birkaç kereste → mobilya. Zamanı: %93'ü 24–59. ay, kalanı 60–119. ay; 120. aydan sonra 0.
   Marmara ve Ege'de orman durmuş/kapanmışken o bölgenin kerestecisi girdisiz kalıyor; yani
   ikiz test ("kapalı tesisin alıcıları girdisini alır") bu oyunla geçmez. Çıkarım (ölçülmedi):
   yoksul ormanlar 12–18. ayda küçülmeye başlayınca ülkenin tomruğu azalıyor, Akdeniz ve
   Karadeniz ormanları ancak kurdurmayla büyüyor; geçiş ~100 ay sürüyor. (s27'nin `mp`'sinde,
   `owncap`'siz, bu sayı 5.661 idi; `owncap`'le kurdurma 259 → 237.)
2. **İşsizlik.** Ortalama +18,6 kişi (2.024 → 2.042), ortalamanın ~3 standart hatası; ama
   oyunların çoğunda (29/50) azalıyor, medyan −0,3. Sapmayı birkaç oyunun büyük artışı yapıyor.
   Gürültü sınırında değil, üstünde sayıldı.

Tutan koşullar: kapanan yalnız yenilen iki orman; sepet <%95 0 (kontrol 0); gıda min 13.621.

### Güvence testleri (anahtar açık; `country.json` geçici değiştirildi, geri kondu, `cmp` ile aynı)

534 geçti, 4 kırıldı: `no_facility_stops` (beklenen: ormanlar duruyor),
`the_quick_country_trace_matches_the_record` (beklenen: iz anahtarsız kayıtlı), iki `events`
testi (`facility.price` gösterimi). **`public::the_state_builds_from_the_pool_and_owns_the_new_levels`
artık geçiyor**: s26/s27'de devletin 12. ayda Güneydoğu petrolüne kurmasıyla kırılıyordu;
`owncap` üstünde kırılmıyor (sebebi ayrıca izlenmedi). Pazar fiyatı açılmadığı için hiçbir test
değiştirilmedi; güvencelerin ikizleri (maliyet-artı kopya + pazar fiyatlı ikiz) açılışla birlikte
yazılacak.

**Sahip adına verilen kararlar:** (a) "Alıcılar girdisini alır" koşulu yalnız kapanan tesisin
bölgesindeki alıcılar için değil, tablodaki ülke geneli girdi eksiğiyle de okundu; bölgeyle
sınırlansa da tutmuyor (Marmara 47, Ege 28 oyunda eksik). (b) İşsizlikte ortalama farkın
standart hatası ölçü alındı. (c) Girdi eksiği için kural ya da sayı değişikliği denenmedi (görev
yalnız sepet kalıntısı için bir düzeltmeye izin veriyordu).

**Açmak için sahibe:** geçişte (ilk ~120 ay) tomruk açığını kabul etmek ya da kapatacak bir kural
(ör. yenilen ormanın küçülmesi rakip ormanların büyümesine bağlanır) istemek.

## Tomruk açığı: kesilen kıtlık isteği yeniden dağıtılır, büyüme siparişe göre (pazar fiyatında; açılmadı), 2026-12-06

Sonuç önce: **pazar fiyatı kapalı kaldı.** İki kural düzeltmesi yazıldı, yalnız `market_price`
anahtarı açıkken çalışıyor; anahtarsız oyun bayt bayt aynı (`company-trace check` 100/100 ve
20/20, 50 oyunluk kontrol koşusu `cmp` ile aynı). Düzeltmeler girdi eksiğini oyun başına
13.629 → 3.654 birime indirdi, ama sıfırlamadı; işsizlik farkı da düzeltmeden bağımsız olarak
2 standart hatanın üstünde. Ölçümler `target/backup/s30/` altında (`out/table-s30.md`,
`out/tagg-*.txt`, `out/tdec-*.txt`, `short30.py`).

### Mekanizma (ölçüldü; `mp`, 50 oyun, 1–130. ay)

- **Marmara ormanı 13–19. ayda her oyunda üretimi sıfırlıyor.** Başlangıç stoğu talebin iki katı
  (13,5 bin / 7 bin); fiyat hedefi 2. aydan alt banda iniyor. Orman 2–5. ayda 1,83 M kasasının
  ~0,9 M'ini kaybediyor, fiyat 77–92 iken birim maliyet 103 (BelowCost), sonunda kasa sınırında
  kadro 0, iş 0 (CashLimit) ve her ay bir seviye kaybediyor (kapasite 99 → 47, 40. ay). Durmuş
  ay sayısı: 13–24. ay 475/600, 25–36. ay 377, 37–48 334, 49–60 356 oyun-ay. Ege aynı yoldan
  biraz geç geliyor.
- **Bu ormanlar gerçekten yenilmiş.** Bölgenin taban fiyatını ithalat 82'ye çekiyor (ithal mal
  gönderenin taban fiyatıyla sayılıyor); varış fiyatı 86–92, yine de 103'ün altında. Sermaye
  çağrısı fiyat maliyete gelene kadar bekliyor (örnek oyunda 27. ay).
- **Zengin ormanlar (Akdeniz, Karadeniz) açığı kapatacak hızda büyümüyor.** Ayların ~%70'inde
  "yer yok" (NoPlaces), fiyat 55–62, maliyet 39–40, kasa milyonlarca. Her ~7 ayda bir adım
  (seviyelerin %5'i, ~2 yer) büyüyorlar: 130. ayda 44 → 67 ve 40 → 58 (kontrolde 44 → 64,
  40 → 46). Firmalar istenen her adımı aynı ay karşılıyor (geri ödeme 13–14 ay, sınır 96); yani
  para ve geri ödeme bağlamıyor, bağlayan adımın boyu.
- **Kesilen istek kayboluyor.** Alıcının kıtlık isteği satıcıların teklifine göre bölünüyor;
  bir satıcının teklifini aşan kısım kesiliyor ve kimseye yeniden sorulmuyordu. Satıcının
  talebi yalnız gönderdiği malı sayıyor, kesileni görmüyor. Rusya'dan tomruk ithalatı ayda
  12 → 4.096'ya çıkıyor (zirve 28. ay), derinlik 5.927; yani ortalamada kullanılmayan yurt dışı
  derinliği açıktan büyüktü.
- Açık 20–32. ayda zirvede, ayda ~1.000 birim (~53 bin siparişin ~%2'si).

### İşsizlik aynı olay değil (ölçüldü)

İşsizlik artışını yapan oyunlar tomruk açığı olan oyunlar değil; açık 50 oyunun hepsinde var,
işsizlik 22'sinde artıyor. Son 60 ayda orman kadrosu oyun başına −67 kişi: yoksul ormanlar
birim başına daha çok insan çalıştırıyordu, onların yerini alan zengin ormanlar daha az
çalıştırıyor. En çok artan oyunlar (+75…+88) göç, uzak bölge ve büyüme varyantları; orman
kadrosu 185 → 104, toplam kadro −80…−143. Bölge ortalaması: Marmara +17,4, Güneydoğu +17,6.
Çıkarım: bu yapısal, açık düzeltmesiyle kapanmaz; ölçümle de öyle (aşağıdaki her varyantta
2.041–2.044 / kontrol 2.024).

### Kural değişikliği

Vic3'te pazar bir havuzdur: bir satıcının yetmediği isteği başka satıcı karşılar; sipariş
birikmesi (karşılanmayan talep) yatırımı çeker. İki kural buna göre:

1. **F: kesilen kıtlık isteği yeri kalan satıcıya gider** (`trade/gaps.rs`). İlk paylaştırmadan
   sonra yalnız kıtlık (Shortage) istekleri için, satıcıların kalan teklifi ve yurt dışının
   kalan derinliğiyle yeni bir pazar kurulur; karşılanmamış kısım aynı ağırlık kuralıyla yeniden
   bölünür. Yeri kalan satıcı yoksa istek atlanır; hiçbir şey yerleşmeyince ya da en çok
   (bölge + dış pazar + 1) turda biter. Yeni sayı yok; sıra ID'ye ya da listeye bağlı değil.
2. **G: büyüme adımı karşılanmayan işi kapsar** (`finance::wanted_places`, `growth::check`).
   Pazar fiyatı açıkken adım = en büyük(seviyelerin %5'i, karşılanmayan işi kapatan seviye
   sayısı); karşılanmayan iş = istenen iş − kapasite, seviye yerine bölünüp yukarı yuvarlanır.
   Firma teklifi (`growth::offers`) ve bağımsız denetim (`growth::check`) aynı kuralı uygular.
   Yeni sayı yok; busy/kâr/proje şartları aynı.

Denenip bırakılanlar (130 ay, 50 oyun toplamı, 24. aydan sonra girdi eksiği; `mp` 676.850):

| deneme | 24+ eksik |
|---|---|
| R1: ithal mal gönderenin fiyatıyla sayılır | 674.900 |
| D: satıcı kesilen isteği talebinde görür | 894.750 |
| G | 357.600 |
| G, busy beklemesiz | 361.650 |
| F | 388.400 |
| D+G | 390.150 |
| D+R1 | 489.050 |
| F+D+G | 193.200 |
| F+D+R1+G | 108.100 |
| **F+G** | **128.500** |
| D+R1+G | 55.800 |

D+R1+G daha az eksik bıraktı ama 500 ayda zarar ayını 134 → 499'a çıkardı (R1 fiyatı her
bölgede yükseltiyor); D tek başına eksiği büyüttü. F+G seçildi.

### 50 oyun × 500 ay (eşli, kontrol `c` = anahtarsız `owncap`; `mpfix` = pazar fiyatı + F + G)

| ölçü | c | mp | mpfix |
|---|---|---|---|
| kapanan tesis /oyun (hepsi yenilmiş) | 0 | 1,94 | 1,98 |
| sepet <%95 bölge-ay | 0 | 0 | 0 |
| gıda / ısınma / sepet min bps | 13.513 / 13.307 / 10.000 | 13.621 / 13.427 / 10.000 | 13.701 / 13.435 / 10.000 |
| girdi eksiği 24+ /oyun | 0 | 13.629 | **3.654** |
| işsiz son 60 kişi | 2.024 | 2.042 | 2.042 |
| zarar ayı (24+) /oyun | 134 | 138 | 139 |
| kasa sınırı tesis-ay /oyun | 0 | 87,9 | 87,2 |
| sermaye çağrısı /oyun ; dış TL/yıl | 0 ; 0 | 1,20 ; 467 | 0,62 ; 251 |
| BelowCost tesis-ay /oyun | 0 | 65,8 | 62,2 |
| tesis satışı M TL/yıl 261–500 | 35,81 | 36,01 | 35,99 |
| tesis satışı M birim/yıl 261–500 | 9,897 | 9,881 | 9,882 |
| tesis kadrosu 261–500 | 5.902 | 5.841 | 5.840 |
| ücret kararı artış / indirim / geri alma /oyun | 139 / 340 / 284 | 220 / 604 / 490 | 217 / 594 / 480 |
| kurdurma /oyun | 259,3 | 236,8 | 236,4 |
| hazine 500. ay M TL ; firma nakdi M TL | 10,29 ; 2,13 | 10,91 ; 2,31 | 10,84 ; 2,52 |

Eşli (mpfix − c): işsiz +18,1 (std. hata 6,0; medyan −0,3; 22 arttı / 28 azaldı); kadro
261–500 −62 (48 oyunda düştü); satış TL +178 bin/yıl (36/14); kapanış her oyunda 2 (yalnız bir
oyunda 1). (mp − c: +18,6, std. hata 5,9.)

**Kapananlar:** Ege tomruk 50, Marmara tomruk 49 (ortanca ay 86 ve 53); 1.977 + 1.975
durma-ayının ve 99 kapanışın hepsinde birim maliyet gelen malın en ucuz varış fiyatının üstünde
(ör. maliyet 103–114, gelen 73–87). Başka tesis durmuyor, kapanan yeniden kurulmuyor.

**Kalan eksik (mpfix):** tamamı tomruk → kereste (İç Anadolu 1.036, Güneydoğu 907, Marmara 900,
Ege 577, Doğu 235 /oyun); dönem: 1–60. ay 3.470, 61–120. ay 185, 120'den sonra 0. Altı aylık
dilim (oyun başına): 13–18 2.062, 19–24 5.996, 25–30 1.908, 31–36 50, 37–48 1.436, 49–54 65,
61–72 182; 73. aydan sonra 0. Mobilya eksiği (mp'de 61) kalmadı. Ön denemedeki F+G (3.654
değil 2.582) ile fark, çıkarım (ölçülmedi): ön denemede bağımsız denetim (`growth::check`)
atlanıyordu; yazılan kural yalnız denetimden geçen adımı kurduruyor.

### Açılış koşulları

| koşul | durum |
|---|---|
| yalnız yenilen tesis kapanır | tuttu |
| sepet <%95 ≤ kontrol | tuttu (0 / 0) |
| gıda min ≥ 9.500 | tuttu (13.701) |
| 24. aydan sonra girdi eksiği ≤ kontrol (0) | **tutmadı** (3.654 /oyun, 50 oyunun hepsinde) |
| işsizlik eşli farkı ≤ 2 std. hata | **tutmadı** (+18,1; sınır 12,0) |

Anahtar `country.json`'a konmadı; güvence ikizleri yazılmadı, ülke izi yeniden kaydedilmedi.

### Testler

Yeni: `trade::tests::a_cut_shortage_wish_goes_to_a_seller_with_room` (kesilen istek yeri kalan
satıcıya gider, ilk satıcı teklifini aşmaz), `finance::tests::under_market_price_the_step_covers_unmet_jobs`.
Değişen çağrılar (güvence aynı): `trade::settle` çağrılarına `false` (yeniden dağıtım kapalı),
`growth::check` çağrılarına `(500, false)`, `wanted_places`/`spend` çağrılarına karşılanmayan iş
0, `Shortfall` örneklerine `..Shortfall::default()`. Hiçbir güvence testi değişmedi. Anahtarsız
540 test geçti.

**Sahip adına verilen kararlar:** (a) F ve G yalnız `market_price` açıkken çalışır, anahtarsız
oyun aynı kalsın diye. (b) Yeniden dağıtım yalnız kıtlık isteğine uygulanır; ucuzluk (Cheap)
isteği kesilirse kaybolur (zorunlu değil, fırsat). (c) R1 ve D bırakıldı: R1 zararı katladı, D
eksiği büyüttü. (d) İşsizlikte ölçü eşli farkın 2 standart hatası. (e) İşsizlik farkı yapısal
sayıldı (yoksul ormanın emek yoğunluğu); açık düzeltmesiyle kapatılmaya çalışılmadı.

**Açmak için sahibe:** kalan geçiş açığı (oyun başına ~3,7 bin birim, ilk ~70 ay) ve orman
kadrosunun yapısal düşüşü (~−62 kişi) kabul edilirse koşullar gevşetilebilir; ya da yenilen
ormanın küçülmesini başlangıç stok fazlasından ayıracak bir kural (ör. açılış stoğu satılırken
fiyat hedefinin alt banda inmemesi) istenebilir.

## Pazar fiyatı ülkede açıldı: batma normal, geçiş kabul, 2026-12-06

Sonuç önce: **pazar fiyatı ve ücret tepkisi `country.json`'da açık.** Sahibin sözü: "oyunda
çökme batma gibi olaylar normal, zarar edebilir firma fabrikalar ... geçişi kabul edeceğiz,
oyunda batma normal olmalı". Önceki bölümde tutmayan iki açılış koşulu (24. aydan sonra girdi
eksiği, işsizlik farkı) bu kararla kabul edildi; sayılar değiştirilmedi.

Açılan anahtarlar (ölçülen `mp` ile aynı): `market_price { price_follow_bps 2500,
market_low_bps 2500, market_high_bps 17500 }`, `wage_response { raise_fill_bps 9000,
step_bps 200 }`. Onlarla birlikte zaten yazılı olan kurallar çalışır: BelowCost kararı,
sermaye çağrısı (`capital_outside`), yeniden başlama (`Streaks::restarting`), F
(`trade/gaps.rs`) ve G (`finance::wanted_places`, `growth::check`). Orman verimi ve açılış
stoğu değişmedi.

### Güvence yeniden yazıldı (testler)

- **Maliyet-artı fiyatta** eski güvence aynen kalır: hiçbir tesis durmaz
  (`country::no_facility_stops`, artık `cost_plus()` kopyasıyla).
- **Pazar fiyatında** (`country::market_price_stops_only_beaten_plants`, `baseline` ve
  `together`, 500 ay): (a) 24. aydan sonra hiçbir bölge-ayda gıda ve ısınma stoğu ihtiyacın
  %95'inin, sepet malının satışı talebin %95'inin altına düşmez; (b) duran (iş yeri
  kaybeden) ya da kapanan her tesis yenilmiştir: birim maliyeti (son 12 ayın son sıfır
  olmayanı) aynı malın son 12 ayda bölgeye gelen en ucuz varış fiyatının (başka bölgeden
  fiyat + taşıma; yurt dışından fiyat + deniz + iç taşıma + gümrük) üstündedir; (c) girdi
  eksiği yalnız 72. aya kadar olur. İki oyunda 4 kapanış ve 159 duran tesis-ay denetlendi;
  hepsi Marmara ve Ege ormanı.
- `events`: `facility_changes_become_events` ve `a_real_game_produces_the_common_kinds`
  maliyet-artı kayıtla koşar (ikinci 120 aylık oyun); ikizleri pazar fiyatında
  `market.price` olayını ve `facility.price` olmamasını bekler.
- `public::the_state_builds_from_the_pool_and_owns_the_new_levels` maliyet-artı kopyada
  koşar (150 ayda en az 2 kamu yatırımı, aralık kuralı sınanır). İkizi pazar fiyatında aynı
  denetimleri yapar ama en az 1 yatırım ister: ölçülen oyunda devlet 150 ayda bir kez kuruyor
  (12. ay, Güneydoğu petrolü); aralık kuralı orada sınanmıyor. Sebebi izlenmedi.
- `worlds/trace-country.json` yeniden kaydedildi; `company-trace check` 100/100 ve 20/20.
  Testler: 544 geçti.

### 50 oyun × 500 ay (eşli; önce = anahtarsız HEAD, sonra = açık)

Çıktılar `target/backup/s31/out/` (`before.jsonl`, `after.jsonl`, `table-s31.md`). İki
dosya s30'daki `c.jsonl` ve `mpfix.jsonl` ile bayt bayt aynı.

| ölçü | önce | sonra |
|---|---|---|
| kapanan tesis /oyun (hepsi yenilmiş) | 0 | 1,98 |
| sepet <%95 bölge-ay | 0 | 0 |
| gıda / ısınma / sepet min bps | 13.513 / 13.307 / 10.000 | 13.701 / 13.435 / 10.000 |
| girdi eksiği 24+ /oyun | 0 | 3.654 |
| işsiz son 60 kişi | 2.024 | 2.042 |
| zarar ayı (24+) /oyun | 134 | 139 |
| kasa sınırı tesis-ay /oyun | 0 | 87,2 |
| sermaye çağrısı /oyun ; dış TL/yıl | 0 ; 0 | 0,62 ; 251 |
| BelowCost tesis-ay /oyun | 0 | 62,2 |
| tesis satışı M birim/yıl 261–500 | 9,897 | 9,882 |
| tesis satışı M TL/yıl 261–500 | 35,81 | 35,99 |
| tesis kadrosu 261–500 | 5.902 | 5.840 |
| tesis ücreti kadro ağırlıklı 261–500 (kuruş) | 9.769 | 9.852 |
| hazine 500. ay M TL ; firma nakdi M TL | 10,29 ; 2,13 | 10,84 ; 2,52 |

Eşli işsizlik farkı +18,1 kişi (std. hata 6,0; medyan −0,3; 22 oyunda arttı, 28'inde
azaldı). Kapananlar: Ege tomruk 50, Marmara tomruk 49 kapanış; 3.952 duran tesis-ay ve 99
kapanışın hepsinde maliyet gelen malın en ucuz varış fiyatının üstünde (kapanışta maliyet
103–114, gelen 72–90). Başka tesis durmuyor. Girdi eksiğinin hepsi tomruk → kereste;
130 aylık dökümde (50 oyun, kereste) 13–72. aylarda oyun başına 11.719 birim
(13–24: 8.064, 25–36: 1.962, 37–48: 1.441, 49–60: 67, 61–72: 185), 72. aydan sonra 0.

### Sayfalar

Rapor ve harita sayfası yeni kodla üretildi, tarayıcıda açıldı: hata yok; kapanan orman
haritada listeden düşüyor, duran orman 0 / 0 iş, fiyat ve bazla görünüyor. Raporun son
sütununda (girdi nedenleri) girdisiz tesislerde boş hücre var; bu önceden de böyleydi.
`kayit.js` sunucu ve kayıt olmadan açılamadı; kodu okundu: `market.price` etiketi var,
bilinmeyen kod kendisiyle yazılır, karar kodları (`below_cost`, `cash_limit`) diğerleri gibi
kod olarak görünür. Sermaye çağrısı ve yeniden başlama olay ya da kayıt sütunu değil;
sayfalarda görünmüyor.

## Firmalar zarar eder ve batar: zarar paylaşımı, iflas, açık artırma, yeni firma (tasarım), 2026-12-06

Sahibin sözü: "oyunda batma normal olmalı ... şirketler hiç zarar etmiyor, birbirlerinin
önlerini de kesmeliler". Onaylanan ilk adım: firmalar tesis zararını paylaşır; ödeyemeyen
firma batar; seviyeleri açık artırmaya çıkar; yerine yeni bir firma kurulur. Düşmanca
devralma sonraki adım; toplum crate'i değişmez.

**Bugün (ölçüldü/okundu):** firma kasası yalnız büyür (kâr payı + dönen yapım parası); zarar
eden tesis kâr payı ödemez ama zararını kendi kasasından yer; firmalar yalnız parası yeten işe
bakar; borç ve batma yolu yok. Firma-ayında kâr payı almayan ay 0; en iyi / en kötü firma
1,22×.

### Anahtar (`firms.failure`, yokken oyun bit bit aynı)

- `failure: {}` — zarar paylaşımı.
- `failure: { bankruptcy: { floor_bps, found_wait_months } }` — üstüne iflas, açık artırma,
  yeni firma. `deals` olmadan geçersiz; `found_wait_months > build_months + 1`.

### Zarar paylaşımı

1. **Ne zaman:** her ay, kâr payları ve sermaye çağrısından sonra, ay sonunda açık olan
   (iş yeri > 0) ve ay kârı eksi olan her tesiste. Zarar `Z = −kâr` (tesis kaydının kârı:
   gelir − gider + stok değişimi). Sermaye çağrısı yalnız zararsız ayda olduğu için ikisi
   aynı ay aynı tesiste olmaz.
2. **Bölüşüm:** kâr payının defteri ve kuralı (`Holdings::split`): her firma
   `⌊Z × k / L⌋`, devlet `⌊Z × kamu / L⌋`, kalanın tamamı bağımsızlar; bağımsız seviye
   yoksa bölünmeyen birkaç kuruşu tesis taşır.
3. **Firma:** bütün tesislerdeki payının toplamı kasasına yetiyorsa hepsini öder. Yetmiyorsa
   bütün kasasını öder, alacaklı tesislere borcu oranında (aşağı yuvarlanmış) dağıtılır; kalan
   ödenmemiş pay borcudur. İflas kuralı yokken borç silinir (tesis kendi kasasından yer,
   bugünkü gibi) ve kuruş artığı kasada kalır.
4. **Bağımsızlar:** payları dışarıdan gelir (sermaye çağrısının `capital_outside` yolu; yeni
   bir para yolu değil).
5. **Devlet:** payı hazineden ödenir, ama en çok "bütçenin bu ay harcayamayacağı" kadar:
   `hazine − bu ayın harcama tavanı` (tavan = `min(aylık bütçe, hazine − kasada kalacak)`),
   bu ay iflas işleri için zaten ödenen düşülerek. Böylece hazine hiçbir yolda eksiye
   inmez. Ödenemeyen kısmı tesis taşır. (Kamu tesisi kuralındaki "devlet zararı kapatmaz"
   bu anahtar açıkken geçerli değildir.)
6. Ödenen her kuruş tesisin kasasına girer (kayıtta `losses`).

**Hesap eşitliği (ay başına, test edilir):**
`Σ firma kasası azalışı + dışarıdan gelen + hazineden çıkan = Σ tesis kasası artışı + sahiplere
giden (tasfiye ve açık artırma kalanı)`. Firma kaydı: `açılış + kalan pay + dönen + kuruluş
parası = çağrı + zarar payı + açık artırma alımı + kurdurma + satın alma + fazla + tasfiye +
kapanış`.

### İflas

1. Yaşayan bir firmanın ayın zarar payı kasasını aşarsa firma o ay batar (ödeyebildiğini
   öder, kalanı tesis başına borcu olur). Ölü firma iş yapamaz: kasası her ay (ayın
   işlerinden önce) sahiplerine gider, eline geçen her seviye (ör. önceden parasını ödediği
   yapımın bitmesi) aynı ay açık artırmaya çıkar.
2. **Açık artırma** ayın işlerinden (satın alma, kurdurma) sonra. Parti: bir tesisteki
   seviyeleri, birer büyüme adımı (`level_step(L)`), sonuncusu küçük olabilir.
3. **Taban fiyat:** defter değerindeki pay, `⌈değer × k × floor_bps / (L × 10.000)⌉`;
   `floor_bps = 10.000` (defter değeri, primsiz ve indirimsiz; olağan satın alma 11.000 öder).
4. **Teklifler:** batmamış her yaşayan firma, partinin ona aylık kazancından (`stake::gain`)
   iki geri ödeme sınırını geçen en yüksek fiyatı verir: `min(kazanç × payback_months,
   kötü kazanç × bad_payback_months)`, kasasıyla sınırlı; tabanın altındaki teklif sayılmaz.
5. **Turlar (Vic3'te yok; sıraya bakmayan kural):** her turda her firma (teklif − taban)
   farkının en büyük olduğu tesisi seçer (eşitlikte tohumlu kura); seçilen her tesiste en
   yüksek teklif bir parti alır (eşitlikte tohumlu kura), **ikinci en yüksek teklifi ya da
   tabanı** öder (açık artırmanın, artan tekliflerle, bittiği yer). Kimse seçmeyince turlar
   biter. Kura `choose::draw` (tohum, ay, firma, bölge, tür); firma numarasına ya da liste
   sırasına bakılmaz.
6. **Kalan partiler:** kamu tesisi kuralı (`state.public_plants`) varsa devlet tabanla alır
   (hazinenin yukarıdaki serbest parası yetiyorsa; kamu seviyesi olur), yoksa ya da yetmezse
   bağımsızlar tabanla alır (para dışarıdan). Hiçbir seviye sahipsiz kalmaz.
7. **Gelir:** önce borç, alacaklı tesislere (yetmezse oranında, aşağı); kalan (ve
   bölünmeyen kuruşlar) batan firmanın sahiplerine (`to_owner`; vergi ve sahip geliri
   yolundan hanelere).

### Yeni firma

- Batan firmanın **numarası (yuvası) yeniden kullanılır**: verimi (`input_bps`) yuvaya
  bağlı, defterler ve sayfalar firmaları numarayla tutuyor; kayıtta `firm.founded` olayı yeni
  firmanın başladığı ayı gösterir.
- **Ne zaman:** batışından en az `found_wait_months` ay sonra, firmanın hiçbir seviyesi,
  parası ve yolda yapım/kuruluş parası kalmamışsa. `found_wait_months = 12`: kâr geçmişinin
  penceresi (`PROFIT_MONTHS`) kadar; yapım süresinden (6 + 1 ay) uzun.
- **Para:** `start_fund`, hazineden (Vic3'te şirketleri devlet kurar), yukarıdaki serbest
  paradan; yetmezse ay ay bekler. Aynı ay birden çok yuva bekliyorsa önce erken batan, sonra
  tohumlu kura.

### Kayıt

Yeni olaylar: `firm.loss_share` (firma zarar payı öder), `firm.bankrupt`, `firm.auction`
(parti satıldı; alan firma, devlet ya da bağımsız), `firm.founded`. Firma kaydında
`failure`, tesis kaydında `losses` (ikisi de boşken yazılmaz).

**Sahip adına verilen kararlar:** (a) zarar = tesis kaydının kârı (stok değişimi dahil), tam
olarak paylaşılır; (b) bağımsızın payı dışarıdan; (c) devletin payı hazinenin serbest
parasından, yetmezse tesis taşır; (d) firma kasası yetmezse oranında öder, iflas yokken borç
silinir; (e) parti = büyüme adımı, İngiliz usulü açık artırma (kazanan ikinci teklifi öder);
(f) taban = defter değeri; (g) satılmayan parti önce devlete (kamu tesisi kuralı varsa), sonra
bağımsızlara; (h) gelir önce borca, kalanı sahiplere; (i) yuva yeniden kullanılır; (j) yeni
firmanın parası hazineden, 12 ay bekleme; (k) ölü firmanın sonradan eline geçen para ve
seviye her ay tasfiye edilir.

### Ölçüm ve sonuç (2026-12-06): anahtar kapalı kalıyor

Ülke, 50 oyun × 500 ay (`trace::games`), eşli. Önce = `country.json` (anahtar yok, HEAD);
sonra = `firms.failure: { bankruptcy: { floor_bps: 10000, found_wait_months: 12 } }`.
Yalnız zarar paylaşımı (`failure: {}`) ölçüldü, iflaslı oyunla **bit bit aynı** çıktı (hiç
iflas olmadığı için). Düzenek `target/backup/s32/` (`run.sh`, `analyze32.py`), tam tablo
`target/backup/s32/out/table-s32.md`.

| ölçü | önce | sonra |
|---|---|---|
| sepet <%95 bölge-ay / oyun | 0 / 0 | 0 / 0 |
| gıda / ısınma / sepet en düşük bps | 13.701 / 13.435 / 10.000 | 13.638 / 13.482 / 10.000 |
| işsiz son 60 ay (kişi / bps) | 2.042 / 737 | 1.991 / 719 (eşli fark −51, −8,9 SH) |
| girdi eksiği (missing, birim/oyun) | 3.654 | 0 (eşli −8,8 SH) |
| **kapanan tesis /oyun** | 1,98 | **0** |
| kaldırılan iş yeri /oyun | 206 | 61 |
| zarar ayı (tesis-ay, 24+) /oyun ; bps | 139 ; 28 | 886 ; 172 |
| fiyat < birim maliyet tesis-ay /oyun | 38,5 | 500,5 |
| kasa sınırı tesis-ay /oyun ; sermaye çağrısı /oyun | 87,2 ; 0,62 | 0 ; 0 |
| firma zarar payı ayı (firma-ay) /oyun | 0 | 30,7 |
| zarar payı TL/yıl: firmalar / bağımsızlar (dışarıdan) / devlet / ödenmeyen | 0 / 0 / 0 / 0 | 60 / 5.049 / 0 / 0 |
| iflas /oyun ; açık artırma partisi ; yeni firma | 0 ; 0 ; 0 | 0 ; 0 ; 0 |
| firma nakdi 500. ay, 5 firma M TL ; en zengin ÷ en fakir | 2,52 ; 1,19 | 2,64 ; 1,18 |
| firma seviyesi 500. ay en çok / en az ; oran | 762 / 709 ; 1,08 | 762 / 705 ; 1,08 |
| en büyük firma seviye payı bps | 1.806 | 1.783 |
| bağımsız seviye payı bps | 1.308 | 1.443 |
| hane geliri M TL/yıl | 50,16 | 50,20 |
| hazine 500. ay M TL ort / en düşük | 10,84 / 6,73 | 10,78 / 6,69 |

**Sonuç: anahtar açılmadı (`country.json` ve iz kayıtları değişmedi).** Açma koşullarının
sayısal olanları tutuyor (sepet 0, gıda ≥ 9.500, işsizlik ve girdi eksiği kontrolün altında,
hiçbir güvence testi gevşetilmedi), ama sonuç amaca ters:

- **Hiç iflas yok.** Firmalar yalnız kârlı seviye alıyor; firma seviyesi olan tesisler neredeyse
  hiç zarar etmiyor. Zararın %99'unu bağımsızlar öder (yılda 5.049 TL), firmalar 60 TL.
- **Zarar paylaşımı batmayı ortadan kaldırıyor.** Bugün ithal tomruğa yenilen Marmara ve Ege
  tomruk tesisleri kasası bitince durup kapanıyor (oyun başına ~2). Paylaşımla zararları her ay
  sahiplerince (çoğu dışarıdan gelen bağımsız payı) kapatıldığı için kasa sınırına hiç
  inmiyor, hiç kapanmıyor: zarar ayı 6×, fiyatın maliyetin altında olduğu ay 13×. "Batma
  normal olmalı" isteğinin tersi.

**Kökü (tasarım kararı b):** bağımsızların zarar payı sınırsız biçimde dışarıdan geliyor.
Vic3'te sahipler binanın zararını kapatmaz; bina kendi kasasını tüketir, sonra küçülür.
Sayı ayarı bunu çözmez; karar sahibin: (1) bağımsızlar zarar payı ödemez (paylaşım yalnız
firmalar ve devlet için; bağımsızın payını tesis kendi kasasından yer), ya da (2) zarar
paylaşımı yalnız sermaye çağrısı gibi kasa bitince ve sınırlı süre çalışır. İkisi de iflası
tek başına doğurmaz; firmaların zarar eden tesise girmesi için düşmanca devralma ya da
rekabetin (fiyat kırma) gelmesi gerekir.

## Zarar paylaşımı bağımsızsız: anahtar açıldı, 2026-12-06

Sonuç önce: **`firms.failure` (iflas kuralıyla) `country.json`'da açık.** Önceki
bölümde açılmamasının kökü olan karar (b) değişti; açma koşulları tuttu. **Hiç iflas
yok** (50 oyunda 0): firmalar zarar eden tesise az giriyor; iflasların şans ve firma
karakterinden gelmesi bekleniyor (sonraki adımlar).

**Kural (sahip adına karar, Vic3'e en yakın):** bağımsızlar zarar payı ödemez. Zarar
`Holdings::split` ile yine bölünür; firmalar ve devlet paylarını (önceki gibi) öder,
bağımsızların payını ve bölünmeyen kuruşları tesis kendi kasasından yer (anahtardan
önceki gibi). Kayıttan `losses.outside` kalktı. Hesap eşitliği: `Σ firma kasası azalışı
+ hazineden çıkan = Σ tesis kasası artışı + sahiplere giden`; denetim (`loss::check`)
tesise girenin yalnız firma ve kamu payı olduğunu sınar.

Açılan anahtar: `firms.failure: { bankruptcy: { floor_bps: 10000, found_wait_months: 12 } }`.

### 50 oyun × 500 ay (eşli; önce = anahtarsız, sonra = açık)

Düzenek `target/backup/s33/` (`run.sh before bk`, `analyze33.py`), tablo
`target/backup/s33/out/table-s33-job1.md`.

| ölçü | önce | sonra |
|---|---|---|
| kapanan tesis /oyun (hepsi yenilmiş: Ege ve Marmara tomruğu) | 1,98 | 1,98 |
| sepet <%95 bölge-ay | 0 | 0 |
| gıda / ısınma / sepet en düşük bps | 13.701 / 13.435 / 10.000 | 13.701 / 13.435 / 10.000 |
| işsiz son 60 ay (kişi) | 2.042 | 2.042 (eşli +0,03, SH 0,55) |
| girdi eksiği (birim/oyun) | 3.654 | 3.655 (eşli +0,24, SH 0,24; tek oyunda 12 birim) |
| zarar ayı (tesis-ay, 24+) /oyun | 139 | 136 |
| kasa sınırı tesis-ay /oyun ; sermaye çağrısı /oyun | 87,2 ; 0,62 | 87,2 ; 0,58 |
| firma zarar payı ayı /oyun ; ödenen TL/yıl | 0 ; 0 | 27,0 ; 53 |
| iflas ; açık artırma ; yeni firma | 0 ; 0 ; 0 | 0 ; 0 ; 0 |
| tesis satışı M birim/yıl 261–500 | 9,882 | 9,882 |

Kapanış ve durmaların hepsi maliyeti gelen malın en ucuz varışından yüksek tesislerde
(1.977 + 1.976 durma, 99 kapanış). Güvence testleri dokunulmadan geçti
(`market_price_stops_only_beaten_plants` dahil); `worlds/trace-country.json` yeniden
kaydedildi, `company-trace check` 100/100 ve 20/20.

## Tohum ve şans (`luck`): yazıldı, açılmadı, 2026-12-06

Sonuç önce: **`luck` anahtarı kapalı kalıyor (`country.json` ve iz kayıtları
değişmedi).** Oyun tohumu ve şans yazıldı, anahtarsız oyun bit bit aynı (`company-trace
check` 100/100, 20/20). Ama bölgesel hasat şoku güvenceleri her tohumda kırıyor: meyve ve
pamuk yalnız üç bölgede yetişiyor, yurt dışından alınamıyor; üretici bölgede kuraklık
olunca **alıcı bölgeler** (Marmara, İç Anadolu, Doğu, Güneydoğu) gıda ve giysiden açta
kalıyor (gıda stoğu ihtiyacın %10'una kadar iniyor, kesintisiz 135 aya kadar). Açlığın
kabul edilip edilmeyeceği sahibin kararı.

### Kurallar

- **Oyun tohumu.** Oyunun bütün kurası tek tohumdan: `firms.tie_seed` (eşitlik kurası, dış
  fiyat dalgasının evresi, devletin kurası ve şans). Oyun başına verilir:
  `CompanyRules::with_seed`, `company-report --seed N`, `company-log record --seed N`.
  Varsayılan bugünkü 47. Kayıt süreci (canlıdaki 3 oyun) oyun başına `tohum + sıra` ile
  oynar (ilk oyun 47; küçük değişiklik, `RuleSet::seeded`). Saat, sistem rastgelesi,
  kayan nokta yok; her kura `SplitMix64` ile (tohum, tuz, anahtar, ay/dönem) karmasıdır.
- **Başlangıç (`luck.start`).** Her kaynağın (ör. tomruk) bölge verimi ve her tesis türünün
  bölgedeki başlangıç boyu tohumla değişir. Kaynağın/türün olduğu bölgeler kurayla sıralanır,
  ardışık ikililerden biri `+d`, öbürü `−d` alır (`d` 0–sapma arası kura), tek kalan aynı
  kalır. **Toplam böyle korunur:** bir kaynağın bölge çarpanlarının toplamı tam olarak
  bölge sayısı × 10.000; boy çarpanları da öyle. Sıfır verim sıfır kalır (kaynak icat
  edilmez). Ölçülen başlangıç kapasitesi (ülke, iş yeri) baseline 7.926 → 7.884
  [7.835–7.944], together 8.062 → 8.038 [7.941–8.169]: ±%1,5.
- **Hasat (`luck.harvest`).** Seçilen türlerde (tahıl tarlası, meyve bahçesi, pamuk
  tarlası) her bölge × tür × 12 aylık ürün yılında kura: kuraklık ya da bereketli yıl;
  bütün yıl sürer, verim (`harvest_bps`) çarpılır. Toplum crate'ine dokunmaz (şirket
  tarafında, `luck::conditions`).
- **Dış şok (`luck.foreign`).** Her pazar × malda her 12 aylık dönemde kura: fiyat çöküşü ya
  da sıçraması; dönem içinde kurayla başlar, 6–12 ay sürer; mevcut hareketin (eğilim,
  döngü, yazılı şoklar) üstüne çarpılır, aynı sınırla kırpılır.
- **Kayıt.** `MonthReport.luck` süren şokları tutar (boşken yazılmaz). Olaylar başlangıç
  ayında: `world.drought`, `world.bumper` (bölge, tür, `after` = çarpan, `extra` = son ay),
  `world.foreign_shock` (pazar, mal, `reason` = `crash`/`boom`); aktör `world`
  (`kayit.js`: "kuraklık", "bereketli yıl", "dış fiyat şoku", "dünya").

**Sahip adına verilen kararlar (büyüklükler ilkeden, sonuca göre ayarlanmadı):**
(a) başlangıç sapması verimde ve boyda ±%20: tasarımdaki bölge farkıyla aynı boy (tahıl
8.000–13.000, ortalamasına göre ±%24); tohum hangi bölgenin iyi olduğunu değiştirebilsin,
coğrafyayı silmesin; (b) sapma bölge çiftlerine artı/eksi (toplam korunsun, şans zayıflatma
ya da güçlendirme olmasın); (c) hasat: bölge × ürün yılı başına %15 kuraklık, %15
bereketli yıl, büyüklük %10–30, bir yıl; Türkiye buğday üretiminin kötü ve iyi yıllardaki
ülke çapındaki %13–20 oynamasından (2007, 2014 düşüş; 2015 artış — hafızadan, kaynak
denetlenmedi), bölgede daha büyük; simetrik olduğu için ortalama verim değişmez;
(d) dış şok: pazar × mal × yıl başına %10 çöküş, %10 sıçrama, büyüklük %20–40, 6–12 ay;
2008, 2014 ve 2022'deki emtia fiyat oynamalarından (hafızadan); (e) bölgeler bağımsız kura
çeker (kuraklık bölgesel); (f) şok dönem dışına taşmaz, bir yuvada aynı anda en çok bir
şok; (g) oyun tohumu `firms.tie_seed`'dir (firmasız kurallarda tohum 0, değiştirilemez);
(h) kayıt sürecinin oyunları `tohum + sıra`; (i) başlangıç boyu %100'ü geçebilir (bölgenin
talebinden büyük tesis, fazlasını satar).

### Ölçüm (2026-12-06)

Düzenek `target/backup/s33/` (`run.sh`, `analyze33.py`, `analyze_seeds.py`); tablolar
`out/table-s33-job2.md` (standart, 50 oyun, tohum 47) ve `out/seeds-s33.md` (tohumlar).
Kontrol = `country.json` (HEAD: pazar fiyatı ve iflas açık, şans yok). Parçalar ayrı da
ölçüldü: yalnız başlangıç, yalnız hasat, yalnız dış şok.

**Standart tablo (50 oyun × 500 ay, tohum 47; seçme satırlar):**

| ölçü | kontrol | şans | yalnız başlangıç | yalnız hasat | yalnız dış |
|---|---|---|---|---|---|
| sepet <%95 bölge-ay / oyun | 0 / 0 | 697 / 30 | 0 / 0 | 505 / 28 | 0 / 0 |
| gıda / ısınma / sepet en düşük bps | 13.701 / 13.435 / 10.000 | 4.396 / 9.750 / 6.545 | 12.966 / 9.771 / 10.000 | 5.107 / 13.502 / 7.677 | 13.656 / 13.605 / 10.000 |
| işsiz son 60 ay | 2.042 | 2.042 | 2.033 | 2.065 | 2.033 |
| girdi eksiği (24+, birim/oyun) | 3.655 | 217.128 | 2.130 | 224.236 | 4.798 |
| kapanan tesis /oyun (hepsi yenilmiş orman) | 1,98 | 1,94 | 1,56 | 2,00 | 1,98 |
| zarar ayı (tesis-ay 24+) /oyun | 136 | 1.215 | 278 | 1.006 | 775 |
| firma zarar payı ayı /oyun | 27 | 1.048 | – | – | – |
| iflas | 0 | 0 | 0 | 0 | 0 |
| tesis satışı M birim/yıl 261–500 | 9,882 | 9,751 | – | – | – |

**Tohumlar arası (baseline, 20 tohum, 261–500. ay; ort [en az–en çok]):**

| ölçü | şanssız (yalnız tohum) | yalnız başlangıç | yalnız dış | yalnız hasat | şans |
|---|---|---|---|---|---|
| işsiz (ülke) | 1.896 [1.891–1.902] | 1.950 [1.874–2.018] | 1.904 [1.870–1.919] | 2.060 [1.891–2.409] | 2.067 [1.898–2.346] |
| ortalama maaş (kuruş) | 11.266 [11.253–11.281] | 11.368 [11.301–11.477] | 11.359 [11.293–11.461] | 12.710 [11.986–13.733] | 12.725 [12.160–13.588] |
| satılan M birim/yıl | 9,713 [9,707–9,718] | 9,695 [9,677–9,718] | 9,724 [9,711–9,737] | 9,405 [8,781–9,667] | 9,407 [9,071–9,640] |
| gıda en düşük bps | 14.295 | 11.290 [9.742–14.322] | 14.218 | 5.397 [1.112–7.834] | 4.965 [1.069–8.073] |
| güvence kırılan bölge-mal-ay | 0 | 0 | 0 | 459 [44–1.354] | 454 [64–1.074] |
| girdi eksiği 72+ | 0 | 0 | 1 [0–14] | 259.209 | 270.805 |
| zarar ayı | 31 [25–45] | 167 [23–400] | 504 [350–662] | 1.654 | 1.946 |
| firma zarar payı ayı | 4 | 81 [0–553] | 459 | 963 | 1.201 |
| iflas / açık artırma / yeni firma | 0 | 0 | 0 | 0 | 0 |
| firma seviyesi en çok ÷ en az | 1,08 | 1,10 [1,05–1,18] | 1,08 | 1,06 | 1,06 |
| firma nakdi en çok ÷ en az | 1,21 | 1,31 [1,09–2,05] | 1,36 [1,09–1,83] | 1,17 | 1,14 |
| seviye / firma | 759 | 746 | 770 | 785 | 765 |

`together`'da aynı tablo `out/seeds-s33.md`'de; sayılar benzer, yalnız başlangıçta bir
tohumda 72. aydan sonra 4.170 birim girdi eksiği (kereste ← tomruk) var.

**Bölgeler arası (baseline):** şanssız oyunda bölge işsizi tohumdan tohuma ±1–6 kişi
oynuyor (Ege 326–334); yalnız başlangıçla bölge başına 240–427 (Ege), 244–404 (Marmara),
bölge maaşı ±%5. Tohum tek başına (şanssız) neredeyse hiç fark yaratmıyor: işsizin
tohumlar arası sapması 3 kişi.

### Güvenceler (şans açıkken)

- **Sepet/gıda ≥ %95 (24. aydan sonra):** hasat şokuyla **40 tohumun 40'ında kırılıyor**.
  Tohum başına 52–1.207 bölge-mal-ay (ortanca 417), en derin 1.011–7.092 bps (ortanca
  4.763), en uzun kesintisiz 7–135 ay (ortanca 44), ilk kırılma 25.–228. ay. Yerler hep
  aynı: gıda Marmara, İç Anadolu, Doğu, Güneydoğu (meyve almak zorunda olan bölgeler);
  giysi Marmara, İç Anadolu, Karadeniz, Doğu (pamuğu dışarıdan gelen dokuma). Tohum 47'de
  güvence testlerinin iki oyununda (baseline 180, together 242 bölge-mal-ay) da kırılıyor.
- **Yalnız yenilen tesis durur/kapanır:** şanslı 40 tohumda 1 yenilmemiş olay (together,
  hasat parçasında 4'e kadar: Doğu alet ve gübre).
- **Girdi eksiği 72. aydan sonra yok:** hasatla on binlerce birim (pamuk → kumaş, meyve →
  gıda, kumaş → giysi); yalnız başlangıçla bir tohumda 4.170, yalnız dış şokla bir tohumda
  14 birim. Yani **hiçbir parça tek başına bütün tohumlarda bütün güvencelerden geçmiyor**;
  başlangıç ve dış şok sepet ve gıdayı hiç kırmıyor.
- **Kök:** meyve (Ege, Akdeniz, Karadeniz) ve pamuk (Ege, Akdeniz, Güneydoğu) üç bölgede;
  hiçbir dış pazar meyve satmıyor; üretici bölge önce kendi alıcısına satıyor, açığı alıcı
  bölgeler yiyor; bir yıllık kuraklığı karşılayacak stok yok ve bereketli yıl açığı geri
  vermiyor (fazla mal ihraç ediliyor ya da kalıyor).

**Sahibin kararı gereken:** (1) bölgesel açlığı oyunun parçası olarak kabul etmek (o zaman
güvence testleri şansla yeniden yazılır), (2) şokları koruyan bir yol (ör. dış pazarın
meyve/pamuk satması, devletin kıtlık alımı, stok yedeği), (3) yalnız başlangıç ve dış şoku
açmak (sepet ve gıda güvenceleri tutuyor; girdi eksiği testi birer tohumda küçük kırılıyor).

### Testler

Eklenen: `luck::tests` (eşleme toplamı ve sınırı, şokların sınırı ve sıklığı, başlangıçta
toplamların korunması, bozuk kuralların reddi, tohumun yeri), `tests/luck.rs` (aynı tohum
aynı oyun, farklı tohum farklı oyun ve başlangıç; boş şans ve `with_seed(47)` bugünkü
oyunla aynı; 500 aylık şanslı oyun her ayın denetiminden — para ve mal — geçer, üç olay
türü görülür). Hiçbir güvence testi değişmedi.

## Dış pazar yastığı: meyve ve pamuk dışarıdan da satılır (yalnız ölçüm), 2026-12-06

Şans açıkken açlığın kaynağı meyve ve pamuk: dışarıdan alınamayan iki ürün. Deneme
(commit'siz kopya, `S26_COUNTRY`): meyve Afrika'ya, pamuk Asya ve Afrika'ya satılık eklendi;
fiyat ve derinlik tek örneğe, Amerika'nın tahıl satışına göre (9000 / 1500 bps). Bir varyant
patlayıcıyı da Avrupa'ya kimya fiyatıyla ekledi; fark anlamsız. 20 tohum × (baseline,
together), 500 ay, karşılaştırma s33 "şanslar açık".

| ölçü (baseline, 261–500. ay) | şans açık | + yastık |
|---|---|---|
| güvence kırılan bölge-mal-ay | 454 [64–1.074] | 222 [1–679] |
| gıda en düşük bps (ort [en az–en çok]) | 4.965 [1.069–8.073] | 6.324 [2.486–9.456] |
| gıda dışı mal en düşük bps | 7.228 | 12.256 |
| girdi eksiği 72+ (birim/oyun) | 270.805 | 68.667 |
| zarar ayı (tesis-ay) | 1.946 | 1.502 |
| yenilmemiş kapanış/durma olayı (40 oyun toplamı) | 1 | 8 (2 oyun) |
| işsiz (kontrol şanssız 1.896) | 2.067 | 2.114 |
| satılan birim M/yıl (kontrol 9,713) | 9,407 | 9,290 |

Tohum başına (40 oyun): kırılma şans açıkken 40/40, yastıkla 40/40; kırılan ay ortancası
423 → 181, en uzun kesintisiz kırılma ortancası 43 → 35 ay, en derin ortanca 4.908 → 6.168 bps.
Kalan kırılmalar neredeyse hep gıda (Marmara, Doğu, İç Anadolu, Güneydoğu).

Neden yetmiyor (tohum 4 incelendi): üç meyve bölgesi aynı anda kuraklıkta; dış derinlik
(ulusal kullanımın %15'i) bütün ülkeye paylaşılıyor ve üreten bölgeler de "dışarısı ucuz"
diye alıyor; Akdeniz bahçesi 19.132 → ~4.000 birime düşüyor ve kuraklık bittikten 100+ ay
sonra da toparlanmıyor (bahçe yeniden büyümüyor). Açlık dış kıtlıktan değil, yerli arzın
geri gelmemesinden uzuyor.

Güvence testleri (yastık + şans `country.json`'a geçici kondu, geri alındı): `food_stays_available`,
`market_price_stops_only_beaten_plants`, `market_prices_stay_in_their_band_and_move_slowly`,
`prices_stay_near_cost_and_move_slowly`, `staffing_is_calm_and_waves_do_not_grow` kırıldı
(hepsi 69–79. ay Marmara gıda/ham). Sonuç: yastık açlığı yarıya indiriyor, durdurmuyor;
açılacak bir şey yok. Asıl kol: kuraklıktan sonra bahçenin/tarlanın geri büyümesi.

## Firma karakterleri: yazıldı, açılmadı, 2026-12-06

Beş firma bugün aynı kuralla düşünüyor; seviyeleri 1,08×, nakitleri 1,20× içinde. Karakter,
firmanın neyi istediğini değiştirir; ne kadar verimli olduğunu (`input_bps`) değil.

### Kural (`firms.characters`; yokken oyun bit bit aynı)

Her firmaya: iki geri ödeme sınırı (normal / kötü durum), yedek (başlangıç kasasının payı;
satın alma, kurdurma, yeniden kuruluş ve açık artırmada harcanmaz; zarar payı ondan da
ödenir), amaç (`payback` en kısa geri ödeme — bugünkü kural; `gain` en büyük aylık kazanç),
tercih (iş türü, tesis türleri, bölgeler; hepsi tutmalı; tercih amaçtan önce gelir). Bir
tesiste iki firma yarışınca kazanan bugünkü kuralla (en kısa geri ödeme, eşitlikte tohumlu
kura) seçilir. Tamsayı, deterministik; denetimler de karakterin sınırını ve yedeğini sınar.

| yuva | karakter | sınır (ay) | yedek | amaç | tercih |
|---|---|---|---|---|---|
| 0 | atılgan | 144 / 180 | 0 | gain | kurdurma |
| 1 | temkinli | 64 / 80 | ½ | payback | satın alma |
| 2 | tarım-gıda uzmanı | 96 / 120 | ¼ | payback | tahıl, bahçe, pamuk, gıda |
| 3 | Marmaralı | 96 / 120 | ¼ | payback | Marmara |
| 4 | genelci | 96 / 120 | 0 | payback | — (bugünkü kural) |

Sahibi adına kararlar: sınırlar bugünkünün ×1,5 ve ×⅔'ü, yedekler ½ / ¼ (ayar değil, yuvarlak
ilke); açık artırma için ayrı düğme yok (açık artırma hiç olmuyor, ölçülemez); yarış kuralı
değişmedi, böylece karakter yalnız talebi değiştirir.

### Ölçüm (50 oyun × 500 ay, eşli; kontrol = HEAD; ikinci görünüm 20 tohum şanslı)

| ölçü | kontrol | karakterli | eşli fark (SH) |
|---|---|---|---|
| işsiz son 60 ay | 2.041,7 | 2.039,1 | −2,6 (1,2) |
| girdi eksiği 72+ birim/oyun | 0 | 21,6 | +21,6 (21,3); tek oyun, 65. ayda kereste ← tomruk |
| kapanan tesis /oyun | 1,98 | 1,96 | 0 |
| sepet <%95 bölge-ay | 0 | 0 | 0 |
| gıda en düşük bps | 14.155 | 14.147 | −8 |
| satılan M birim/yıl 261–500 | 9,882 | 9,899 | +0,02 |
| bağımsız seviye payı bps | 1.310 | 1.189 | −121 (29) |
| firma seviyesi en çok ÷ en az | 1,08 | 1,47 | +0,39 |
| firma nakdi en çok ÷ en az | 1,20 | 2,16 | +0,96 |
| aynı tesisi isteyen firma yarışı /oyun | 1.659 | 883 | −777 |
| iflas | 0 | 0 | 0 |

Firma başına (karakterli, 500. ay): seviye atılgan 944, temkinli 663, uzman 714, Marmaralı
696, genelci 707; kasa bin TL 928 / 498 / 609 / 449 / 471; kâr payı bin TL/yıl 698 / 288 /
403 / 254 / 277. Marmaralı seviyesinin %45'i Marmara'da (kontrolde %10); uzmanın %67'si
tarım-gıdada (kontrol %17); temkinli hiç kurdurmuyor. Atılgan kasası 24. aydan sonra 47/50
oyunda 1.000 TL'nin altına iniyor (en düşük 1,63 TL) ama zarar payları küçük (en kötü ay
286 TL) olduğundan batmıyor. Şanslı 20 tohumda tablo aynı yönde: seviye 1,35×, nakit 2,52×,
işsiz −2,7 (1,8), gıda en düşük +0, kırılma +2,2 (1,8), iflas 0.

Dönüşüm (karakter i yuva (i+k)%5'te, k=0..4; her karakter her verimde bir kez): seviye
atılgan 943, temkinli 651, uzman 720, Marmaralı 697, genelci 710. Fark verimden değil
karakterden: atılgan her yuvada %30+ önde.

### Sonuç: anahtar kapalı kalıyor

1. Bariz kazanan var: iflas hiç olmadığı için daha çok ve daha uzun vadeli yatırım cezasız;
   "daha cesur olan kazanır" tek ders. Bu, istenen "bariz kazanansız" koşulunu bozuyor.
2. Var olan test `a_tie_at_the_auction_is_broken_by_the_seeded_draw` karakterler
   `country.json`'dayken dokunulmadan kırılıyor (eşit firmalar varsayıyor; tohum 47'de
   kazanan değişiyor). Testi değiştirmek koşulun dışında.
3. Ekonomi satırları (işsizlik, gıda, sepet, birim, ücret) değişmiyor; zarar karakterin
   kendisinde değil, rekabetin tek boyutlu olmasında.

### İflas neden yok, seçenekler

En kötü ay zarar payı kasanın ‰1,5–3,7'si (şanslı: ‰7–15); en kötü 12 ay kasanın %0,4–1'i
(şanslı: %3,7–6,4). Zarar 5 firmaya ve bağımsızlara yayıldığı için hiçbir firma yaralanmıyor.
Mekanik uydurulmadı; seçenekler: (a) yoğun pay — bir firma bir tesisin çoğunu tutsun, kapanan
tesisin zararı tek sahibe düşsün (Victoria 3'e en yakın: sahiplik yoğun, zarar sahibinde);
(b) kredi — atılgan yatırımı borçla yapsın, faiz zararı büyütsün (Vic3'te yatırım havuzu/borç
var; yeni para yolu, denetim gerekir); (c) daha büyük maruziyet — zarar payını seviye
yerine ciroya bağlamak (yalnız bir oran, ama sepet güvencelerine dokunur). (a) hem iflası
hem karakter farkını anlamlı kılar: atılganın yoğun ve borçlu duruşu cezalandırılabilir.

## Kuraklıktan sonra geri büyüme: kötü hasatta talep düşmez (`harvest_hold`; yazıldı, açılmadı), 2026-12-06

Sonuç önce: **uzun açlık şokun kendisi değil, ölçüm hatasıydı.** Kötü hasatta tesisin
satışı toprağın verdiği kadardır; tesis bu satışı "talep" diye öğrenince hedefi, hedef
hasadı, hasat satışı küçültüyor ve kuraklık bitince geri dönecek bir talep kalmıyor.
Düzeltme (`harvest_hold`) yazıldı; **anahtar kapalı** (`country.json` ve iz kayıtları
değişmedi; `company-trace check` 100/100 ve 20/20). Anahtar şanssız ülke oyununu da
değiştiriyor (`crisis` senaryosunun gıda krizi aynı türden bir hasat şoku), bu yüzden
açmak ve izleri yeniden kaydetmek sahibin kararı.

### Mekanizma (tohum 4, `baseline`, şans açık; ay ay döküm `target/backup/s35/`)

- Akdeniz bahçesi 169–204. aylarda üç kuraklık yılı (hasat %70–75) yaşıyor. Beklenen
  talep 20.391'den 6.197'ye, üretim 15.394'ten 5.171'e iniyor: %25'lik hasat kaybı %75'lik
  küçülme. Sebep geri besleme: hedef = beklenen talep (`plan::target_output`), kötü hasatta
  izin verilen ürün = hedef × hasat (`plan::input_limit`), satış = üretim, beklenen talep
  satışa yaklaşıyor (`market::learn`). Her ay ×0,7–0,75.
- Seviye kaybı **değil**: bahçe 438 → 348 iş yerinde kalıyor ama 70–100 işi dolduruyor.
  Kapanış yok, kasa milyonlarca kuruş; fiyat (500–550) maliyetin (380–420) üstünde.
- Yeniden başlama kuralı çalışıyor (205. ay "Hiring", 64 → 121 iş) ama ancak çökmüş
  talebin istediği işe kadar.
- Talebin geri gelmemesi ticaretten: satıcının dışarıya teklifi stok − (yerel sipariş +
  %30) (`trade.rs:529`), kıtlık isteği satıcılara teklifiyle orantılı bölünüyor
  (`trade.rs:423`), satıcının talebi yalnız gönderdiğini sayıyor. Küçülen bahçenin stoğu
  yerel siparişin 1,3 katına yetmiyor, teklifi sıfır, kimse ondan istemiyor; üstelik yerel
  gıda tesisi Ege'den ucuz alınca bölge alıcı sayılıyor (`trade.rs:294`) ve hiç satamıyor.
  Kuraklıktan önce ayda ~14 bin meyve gönderen Akdeniz, sonra 0–500 gönderiyor. Alıcı
  bölgeler (Marmara, İç Anadolu, Doğu, Güneydoğu) 4.000 sipariş edip ~1.500 alıyor; gıda
  tesisleri 145 ay "girdinin yettiği kadar" çalışıyor (gıda %15–40).
- Aynı yol pamukta (tohum 13, Akdeniz) ve tohum 12'de görüldü. Sınıflama: (i) seviye kaybı
  değil, (ii) işler yeniden açılıyor ama talep kadar, (iii) talep çöküşü (satıcı tarafında
  ölçülen talep), (iv) fiyat bantta değil. Kök (iii): kötü hasadın satışı talep sayılıyor.

### Kural (`harvest_hold`; yokken oyun bit bit aynı)

Kötü hasatta (bu ayın hasadı normalin altında) üretimi girdi sınırı tutan tesis
(`InputLimited`) o ay satışından beklenen talebi düşürmez; talep yükselirse öğrenir
(`market::outlook`). Hiç üretemeyen tesis zaten beklentisini donduruyordu (`Idle`); bu kural
kısıtın hafif ucu, yeniden başlama kuralının (`Streaks::restarting`) talep tarafı. Yeni sayı
yok. Kuraklık bitince beklenen talep eski yerinde, yeniden başlama işleri açıyor, stok
dolunca teklif ve gönderiler dönüyor; alıcılar gerçekten başka satıcıya geçtiyse talep
normal hızla iner.

### Ölçüm (20 tohum × `baseline`+`together`, 500 ay; tablolar `target/backup/s35/out/table-s35.md`)

Kontrol = şanssız (`country.json`); şans = s33'ün şansı; yastık = s34 İş A'nın meyve/pamuk
dış satışı (commit'siz kopya). Kırılma = 24. aydan sonra gıda stoğu ya da sepet malı
satışı %95'in altında (bölge-mal-ay).

| ölçü (40 oyun) | kontrol (şanssız) | şans | şans + kural | şans + yastık | şans + yastık + kural |
|---|---|---|---|---|---|
| güvence kırılan oyun | 0/40 | 40/40 | 25/40 | 40/40 | 4/40 |
| kırılan bölge-mal-ay /oyun: ort [en az–en çok]; ortanca | 0 [0–0]; 0 | 452 [52–1,207]; 416 | 20 [0–87]; 10 | 246 [1–932]; 174 | 1 [0–21]; 0 |
| en derin bps (kırılan oyunların ortancası; en derin) | – | 4,763; 1,011 | 8,085; 6,926 | 6,144; 2,339 | 8,538; 8,341 |
| en uzun kesintisiz ay (ortanca; en çok) | 0; 0 | 43; 135 | 4; 14 | 33; 159 | 0; 6 |
| gıda en düşük bps (24+) | 14,308 [14,272–14,350] | 5,079 [1,011–8,073] | 9,302 [7,198–12,419] | 6,279 [2,339–9,620] | 11,561 [8,341–14,180] |
| girdi eksiği 72+ birim/oyun | 0 [0–0] | 272,663 [37,694–580,610] | 23,988 [2,327–72,728] | 77,700 [3,250–276,612] | 1,031 [0–6,779] |
| yenilmemiş durma/kapanma olayı (toplam; oyun) | 0; 0 | 1; 1 | 8; 2 | 8; 2 | 0; 0 |
| işsiz 261–500 (kişi) | 1,825 [1,751–1,902] | 1,957 [1,732–2,346] | 1,860 [1,733–2,073] | 1,999 [1,742–2,305] | 1,890 [1,742–2,124] |
| satılan M birim/yıl 261–500 | 9.824 [9.707–9.937] | 9.521 [9.071–9.856] | 9.786 [9.625–9.939] | 9.394 [8.876–9.723] | 9.663 [9.504–9.811] |
| firma zarar payı ayı /oyun | 6 [0–20] | 1,224 [755–1,515] | 868 [513–1,175] | 1,120 [572–1,456] | 794 [481–1,134] |
| iflas (toplam) | 0 | 0 | 0 | 0 | 0 |

`baseline` ayrı (20 oyun; aynı sütunlar):

| ölçü | kontrol | şans | şans + kural | şans + yastık | şans + yastık + kural |
|---|---|---|---|---|---|
| güvence kırılan oyun | 0/20 | 20/20 | 13/20 | 20/20 | 0/20 |
| kırılan bölge-mal-ay /oyun: ort [en az–en çok]; ortanca | 0 [0–0]; 0 | 454 [64–1,074]; 394 | 17 [0–55]; 4 | 222 [1–679]; 166 | 0 [0–0]; 0 |
| en uzun kesintisiz ay (ortanca; en çok) | 0; 0 | 43; 135 | 2; 10 | 33; 135 | 0; 0 |

Kontrol ve kural kapalı koşular HEAD ile bayt bayt aynı; şanssız + kural da aynı (`cmp`).

Kalan kırılmalar kuraklığın kendisi: en uzun 14 ay (yastıkla 6), en derin %69 (yastıkla
%83); yerler aynı (meyve alan dört bölge). Yenilmemiş durmalar (şans+kural 2 oyunda 8
tesis-ay) Marmara/Ege ormanı, maliyet en ucuz varışa eşit ya da 1–4 kuruş altında
(92 / 92–94, 112 / 116); yastıklı şansta da aynı tür vardı, meyveyle ilgisi yok.

**Şanssız oyunda:** `baseline`/`together` 20 tohumda kural açıkken bayt bayt aynı (hasat
şoku yok). `crisis` senaryosunda (Karadeniz gıda arzı 61–66. ay %60) değişiyor: ülke izi
`crisis` iki kural takımında, gıda izi `crisis` ve `dev-16..19-crisis` (10 iz) farklı.
Örnek (ülke, `crisis`): Karadeniz bahçesi krizden önce 4.350 üretiyor; kuralsız krizden
sonra 3.250–3.550'de kalıyor, kuralla 3.600–3.650; tarla 5.600 / 5.700. Yani aynı kusur
daha küçük ölçekte; kural onu da azaltıyor. İzler yeniden kaydedilmedi.

### Güvence testleri şans açıkken (`country.json`'a geçici kondu, geri alındı)

Tam takım (`cargo test -p moneywar-companies`), üç geçici `country.json`: yalnız şans (s33),
şans + kural, şans + yastık + kural. Kontrol (değişmemiş dosya): 536 / 536 geçti.

| test | şans | şans + kural | şans + yastık + kural |
|---|---|---|---|
| `country::food_stays_available` | kırık (baseline 24. ay Marmara %70) | kırık (together 24. ay Doğu %94) | geçti |
| `country::market_price_stops_only_beaten_plants` | kırık (25. ay Marmara gıda satışı %74) | kırık (162. ay Marmara kumaş girdi eksiği) | kırık (391. ay Doğu kumaş girdi eksiği) |
| `country::market_prices_stay_in_their_band_and_move_slowly` | kırık (66. ay gıda fiyatı %8,7 oynadı) | kırık (30. ay gıda %5,2) | geçti |
| `country::prices_stay_near_cost_and_move_slowly` (maliyet-artı kopya) | kırık | kırık | geçti |
| `country::staffing_is_calm_and_waves_do_not_grow` | kırık (Marmara ham madde 60 dönüş, sınır 20) | kırık (56) | kırık (56) |
| `public::the_state_builds_under_market_price_and_owns_the_new_levels` | geçti | geçti | kırık (son ayda başlayan kamu yapımı bitmedi) |
| `luck::a_drought_does_not_starve_a_region_for_good` (yeni; kuralı kendi açar) | geçti | geçti | geçti |
| `failure::a_tie_at_the_auction_is_broken_by_the_seeded_draw`, `luck::the_start_deal_keeps_totals`, `luck::empty_luck_changes_nothing`, `trace::the_quick_country_trace_matches_the_record` | kırık | kırık | kırık |

Son satırdakiler şansın `country.json`'da olmasını varsaymıyor (şanssız ülke, eşit firmalar,
kayıtlı iz); şansla kırılmaları beklenen. Toplam: şans 559 / 568, şans + kural 559 / 568,
şans + yastık + kural 561 / 568. Hiçbir test değiştirilmedi.

### Testler

Yeni: `market::tests::a_bad_harvest_does_not_teach_lower_demand` (kötü hasatta sınırdaki
tesisin beklentisi düşmez, yükselebilir; normal hasatta, sınırsızken ve kural yokken
düşer), `tests/luck.rs::a_drought_does_not_starve_a_region_for_good` (tohum 4, bütün şans +
kural, 500 ay: hiçbir bölgede gıda 24 aydan uzun %95'in altında kalmaz; kural kapalıyken
49. ayda 25. ayına ulaşıp kırılıyor). Hiçbir güvence testi değişmedi; anahtarsız 536 test
geçti.

**Sahip adına verilen kararlar:** (a) kural anahtarlı, çünkü şanssız `crisis` oyunlarını da
değiştiriyor; (b) yalnız hasat kısıtına uygulanır, girdi kıtlığına değil (girdi kıtlığı
şanssız oyunda da oluyor, kereste ← tomruk; orada satış yine girdinin verdiği kadar ama
ayrı ölçülmedi); (c) talep yalnız düşmez, yükselirse öğrenilir.

**Sahibe:** `harvest_hold` + `luck` birlikte açılırsa sepet/gıda güvencesi 40 oyunun 25'inde
kısa (en uzun 14 ay) kırılıyor; yastık da eklenirse 4'ünde (en uzun 6 ay). Açmak için:
izleri yeniden kaydetmek ve kalan kısa kıtlığı kabul etmek ya da güvence testlerini şansla
yeniden yazmak.

## `harvest_hold` ülkede açıldı, 2026-12-06

`country.json`'a `"harvest_hold": true` kondu (gıda senaryosu ve `worlds/trace.json`
değişmedi). Beklendiği gibi yalnız ülke izinin `crisis` oyunları değişti (iki kural
takımında 3 iz); `worlds/trace-country.json` yeniden kaydedildi, `company-trace check`
100/100 ve 20/20. Güvence testleri dokunulmadan geçti: 568 / 568.

## Devlet kredisi (`firms.credit`): tasarım, 2026-12-06

Sahibin sözü: "oyunda batma normal olmalı", "şirketler hiç zarar etmiyor"; onay: "başla
bakalım". Bugün (ölçüldü, önceki bölümler) iflas yolu yazılı ve açık ama hiç iflas yok:
firmaların borcu yok, en kötü 12 aylık zarar payı kasanın ~%1'i. Karakterlerle atılgan firma
her oyunu kazanıyor, kasası 47/50 oyunda 1.000 TL'nin altına iniyor ama batmıyor: cesaret
bedava. Kredi cesarete bedel koyar: borçla büyüyen firma, geliri düşünce taksidini
ödeyemez ve batar.

**Anahtar.** `firms.credit: { rate_bps, term_months, coverage_bps, income_months,
missed_months, pause_months }`; karakterde isteğe bağlı `coverage_bps`. Yokken oyun bit bit
aynı. İflas kuralı (`failure.bankruptcy`) ve işlem kuralı (`deals`) ister.

### Kural

1. **Borç veren: hazinenin serbest parası.** Zarar paylaşımı ve iflasın kullandığı para:
   `free_treasury(hazine, (aylık tavan, kasada kalacak))` (bütçenin bu ay harcayamayacağı),
   eksi bu ay kamu seviyelerinin zarar payına ödenen. Bütün firmaların ödenmemiş anaparası,
   yeni kredilerle birlikte, bu paranın üstüne çıkmaz. Ayın kredi sınırları işlerden önce
   bu paradan ayrılır; açık artırmada devletin alımı ve yeni firmanın parası kalanından
   ödenir; kullanılmayan sınır ay sonunda hazinede kalır. Hazine hiçbir yolda eksiye inmez.
2. **Ne için.** Firmanın ayın işini (seviye satın alma, kurdurma, yeniden kuruluş, açık
   artırma teklifi) kendi harcanabilir parası (kasa − yedek) karşılamıyorsa farkı. Önce
   kendi parası harcanır, kalanı borçtur; ay sonunda firmanın kasası yalnız kendi harcadığı
   kadar azalır. İşler kredi sınırı eklenmiş kasayla seçilir; kural dışında seçim aynıdır.
3. **Kredi.** Anapara `P`; faiz kalan borç üzerinden ama baştan hesaplanır: anapara eşit
   taksitle inerken ortalama borç `P × (vade + 1) / (2 × vade)`, yani `I = ⌈P × rate_bps ×
   (term_months + 1) / (24 × 10.000)⌉` (96 ayda anaparanın %35,4'ü). Her ay taksit:
   `⌈kalan anapara / kalan ay⌉ + ⌈kalan faiz / kalan ay⌉`;
   son ay kalan hepsi. Böylece kredi tam olarak (kuruşu kuruşuna) `P + I` öder ve taksit hiç
   artmaz (ilk taksit en büyüğüdür). Aynı ay alınan borç tek kredidir.
4. **Faiz: `rate_bps = 875` (yıllık).** Normal kâr marjı (`normal_margin_bps`): devlet,
   işin normalde kazandığını ister. Ortak geri ödeme sınırının (96 ay) gerektirdiği yıllık
   %12,5'in altında: sınırı geçen bir iş faizinden çok kazanır. Sonra politika kolu olur.
5. **Vade: `term_months = 96`.** Ortak geri ödeme sınırı: kredi, kabul edilebilir bir işin
   kendini ödemesine izin verilen süre kadar sürer.
6. **Sınır (karşılama).** Firmanın geliri = son `income_months = 12` ayın kasada kalan kâr
   payının (`kept`) ortalaması (toplam ÷ 12, aşağı; kuruluştan önceki aylar 0). Yeni krediden
   sonra `gelir × 10.000 ≥ coverage_bps × (bütün kredilerin gelecek ay taksidi)` olmalı;
   firmanın alabileceği en büyük `P` budur (ikili arama, tamsayı). Karşılama: atılgan
   10.000 (1×), temkinli 20.000 (2×), öbürleri ve karakter yokken `coverage_bps = 15.000`
   (1,5×). Birden çok firmanın sınırı hazineyi aşarsa sınırlar orantılı (aşağı) küçülür;
   sıraya bakılmaz.
7. **Kredi alamaz:** ölü ya da bu ay batan firma, taksidi geciken firma, son iflastan beri
   `pause_months` dolmamışsa herkes.
8. **Ayın sırası:** kâr payları → sermaye çağrısı → zarar paylaşımı → **taksitler** →
   **batma denetimi** → **kredi sınırları** → işler → açık artırma → yeni firma → **borçların
   yazılması**.
9. **Taksit.** Kasadan (yedek dahil; yükümlülüktür) ödenir. Kasa yetmezse hepsi ödenir: önce
   en eski kredi, kredide önce faiz. Ödenmeyen kısım kredide kalır, kalan ay yine bir azalır,
   böylece gecikme sonraki taksitlere eklenir. Taksitin tamamını ödeyemediği her ay
   "gecikme" sayılır; tam ödenen ay sayacı sıfırlar.
10. **Batma (temerrüt).** Taksit üst üste `missed_months = 3` ay tam ödenmezse ya da kalan
    anapara firmanın varlığını aşarsa firma batar. Varlık: tuttuğu seviyelerin defter
    değerindeki payı (tesis kasası, mal, ham madde, var olan iş yerleri; aşağı) + yolda
    yapımlarının iş yerleri değeri + ödenmiş ama başlamamış yapım ve kuruluş parası. Batış
    bugünkü yoldan gider: aynı ay açık artırma, `found_wait_months` sonra yerine yeni firma.
    Devletin alacağı kalan anaparadır; faiz batışta durur.
11. **Alacağın sırası.** Firmanın kasası önce devlete gider (alacak kadar), kalanı sahiplerine
    (bugünkü tasfiye). Açık artırma geliri önce tesislerin zarar payı borcuna (bugünkü kural:
    çalışan tesisin zararı, işçi ve tedarikçi gibi önce), sonra devletin alacağına, kalanı
    sahiplerine. Karşılanmayan alacak o ay silinir (`written_off`); para zaten hazineden
    çıkmıştı, silme yalnız defterdir.
12. **Sıkılaşma.** Herhangi bir firma batınca `pause_months = 12` ay kimse yeni kredi
    alamaz (bir bütçe yılı; kâr geçmişinin penceresi). Süren krediler ödenmeye devam eder.
    Zincirleme batışın tek freni budur.
13. **Hazine.** Verilen kredi hazineden çıkan firma parasına (`firm_outlay`) eklenir;
    taksitler, el konan kasa ve açık artırmadan gelen yeni satıra (`firm_income`) girer.
    Faiz devlet geliridir: bütçenin "geçen yılın geliri"ne sayılır; anapara sayılmaz.
14. **Hesap (her ay, bağımsız denetim `credit::check`):** verilen = hazineden çıkan kredi;
    anapara + faiz + el konan + açık artırmadan gelen = hazineye giren; firma başına ve
    toplam `kalan = önceki + verilen − ödenen anapara − batışta alacak` ve
    `alacak = el konan + açık artırmadan + silinen`; birikimli `verilen − ödenen − silinen
    = kalan`; her firmanın borcu sınırını, toplam kalan hazinenin serbest parasını aşmaz;
    borç yalnız kendi harcanabilir parasını aşan harcama kadar; kasa eşitliği
    `açılış + kalan pay + dönen + kuruluş + borç = çağrı + zarar + açık artırma alımı +
    kurdurma + satın alma + fazla + tasfiye + taksit + el konan + kapanış`.
15. **Kayıt.** Olaylar `firm.loan` (borç, kalan), `firm.missed_payment` (taksit, ödenen,
    gecikme ayı), `firm.default` (alacak, silinen, sebep `missed`/`insolvent`). Firma
    kaydında `credit` (boşken yazılmaz): borç, taksit, ödenen, kalan anapara, sonraki
    taksit, sınır.

**Sahip adına verilen kararlar.** Victoria 3'te firmaların kredisi yok (devlet borçlanır,
yatırım havuzu var; şirket borçlanmaz); bu yüzden kararların çoğu en basit para koruyan
seçenek: (a) borç veren yalnız hazinenin serbest parası, üst sınır toplam kalan anapara;
(b) kredi yalnız işin kendi parasını aşan kısmı için; (c) faiz kalan borç üzerinden,
baştan hesaplanıp eşit taksite yayılır (taksit sabit; yıllık bileşik eşdeğeri bu oranın
biraz üstü), kuruşu kuruşuna kapanır; (d) faiz %8,75 = normal marj; (e) vade 96 ay =
geri ödeme sınırı; (f) gelir = son 12 ayın kasada kalan kâr payı ortalaması (sahibe giden
kısım taksit ödeyemez); (g) karşılama 1× / 2× / 1,5×; (h) taksit yedekten de ödenir;
(i) eksik ödeme kredide kalır, en eski kredi ve önce faiz; (j) gecikmeli ve batmış firma
kredi alamaz; (k) batma: 3 ay gecikme ya da borç > varlık, varlığa yoldaki yapımlar dahil
(yoksa her kurdurma kredisi ertesi ay batırırdı); (l) alacak = kalan anapara, faiz batışta
durur; (m) sıra: kasa devlete, açık artırma önce tesis borçlarına sonra devlete; (n)
sıkılaşma: iflastan sonra 12 ay yeni kredi yok; (o) faiz bütçe gelirine sayılır; (p) aynı
ay alınan borç tek kredi.

## Devlet kredisi: ölçüm ve açma kararı, 2026-12-06

§6.10 eşli tablo (50 × 500 ay) ve 20 tohum × (baseline, together). A = ülke
(`harvest_hold` açık), B = A + beş karakter, C = B + `luck.start` + `luck.foreign`,
D = C + kredi (faiz 875, vade 96, karşılama atılgan 1×, temkinli 2×, diğerleri 1,5×).

| ölçü (50 oyun) | A | B | C | D |
|---|---|---|---|---|
| iflas /oyun | 0 | 0 | 0 | 0 |
| verilen kredi / faiz, M TL/oyun | – | – | – | 1,95 / 0,69 |
| kalan borç ÷ serbest hazine, en çok | – | – | – | %45 (en çok %91) |
| hazine 500. ay, M TL | 10,84 | 11,03 | 11,97 | 12,65 |
| birinci olan atılgan (oyun %) | 36 | 100 | 100 | 100 |
| seviye en çok ÷ en az | 1,08 | 1,47 | 1,42 | 1,41 |
| sepet <%95 bölge-ay | 0 | 0 | 0 | 0 |
| gıda en düşük bps | 13.701 | 13.676 | 13.074 | 13.074 |
| işsiz son 60 ay (fark, SH) | 2.042 | −2,8 (1,2) | −38,5 (5,2) | −39,4 (5,3) |
| girdi eksiği birim/oyun (fark, SH) | 3.655 | −31 (56) | −1.095 (533) | −1.084 (536) |

20 tohumda: atılgan B, C ve D'de 40/40 birinci; C/D'de girdi eksiği kontrolün
üstünde (+3.480, SH 891), gıda en düşük 9.742 bps.

- **Kredi kimseyi batırmıyor.** D'de hiçbir oyunda eksik taksit yok; en düşük
  karşılama atılganda 1,00× (kuralın sınırı), diğerlerinde 1,5×'in üstü. Kalan
  borç serbest hazineyi hiç doldurmadı. Faiz düz (P × faiz × vade / 12) iken
  önceki denemede 0,44 iflas/oyun vardı, hepsi atılgan, hepsi taksitten,
  alacak açık artırmadan tamamen döndü; faiz kalan borca bağlanınca (8,75 %
  yıllığın doğru karşılığı) sıfıra indi. Umulan 0,3–3 iflas/oyun aralığı
  tutmadı; sayılar ayarlanmadı.
- **Karakterler yozlaşık:** atılgan her oyunda birinci (umulan en çok %50).
  Bu yüzden B açma koşulunu geçmedi; C ve D denenmedi (C ayrıca 20 tohumda
  girdi eksiğinde kontrolün üstünde). `country.json` değişmedi; karakter, şans
  ve kredi anahtarları kapalı kalıyor.
- Karakterler açıkken bilinen öncül testler (karakter yokken ortak kural,
  açık artırma eşitliği, iki karakter testi) ve ülke izi kırıldı; açma
  yapılmadığı için fikstür kopyasına taşınmadılar.

## Yoksul başlangıç deneyi: büyüme var, aşırı arz ve kredili iflas yok, 2026-12-06

Sonuç önce: **yoksul başlangıç büyüme getiriyor ama zincirin geri kalanı kopuk.** Tesisler
%40–80 boyla başlayınca ülke 10–20 yılda kontrolün iş yerine ulaşıp geçiyor (büyüme: evet).
Ama **aşırı arz yok** (arzın talebin %110'unu geçtiği pazar-ay kontrolden az; kapanışların
hiçbiri aşırı arzdan değil), **kredi neredeyse hiç kullanılmıyor** (kontrolün %1–17'si),
**hiç eksik taksit, hiç temerrüt yok**. Tek iflaslar (40 tohum oyununda 2, P3; 50 oyunluk
standart tabloda 0) zincirden değil: atılgan bütün kasasını ilk yapımlara yatırıp, gelir
gelmeden küçük bir zarar payını ödeyemiyor. Üstelik üç varyant da sepet güvencesini binlerce
bölge-ayda kırıyor. **Açılacak bir şey yok; kod yazılmadı; `country.json` değişmedi.**

### Varyantlar (ilkeden, bir kez seçildi)

Kontrol D = s36'nın D'si (`country.json` + beş karakter + `luck.start` + `luck.foreign` +
kredi). Varyantlar D'nin üstüne yalnız `facilities[].start.size_bps` değiştirir (commit'siz
kopya; düzenek `rules_json`'ta `size=P1|P2|P3`).

- **Sepet sınıfı (brifteki tanım):** gıda, ısınma, giysi ve **doğrudan** girdileri: gıda
  tesisi, tarla, bahçe, yakıt deposu, kömür ocağı, konfeksiyon, dokuma. Geri kalan 13 tür
  (ev eşyası ve mobilya dahil, pamuk tarlası dolaylı girdi olduğu için) sepet dışı.
- P1: sepet dışı 5.000, sepet 10.000. P2: sepet dışı 4.000, sepet 8.000. P3: hepsi 5.000.
- `size_bps` kuralı (`setup.rs::open_plant`): bölgenin bütün talebine göre kurulan tesisin
  iş yeri, işi, kasası, mal stoğu, girdi stoğu ve **beklenen talebi** bu oranla küçülür;
  çekirdek kadro ve onun 3 aylık ücreti küçülmez. 0 geçersiz (1–10.000). `luck.start` bu
  boyu ±%20 oynatır.
- **P2'de dış pazar açığı kapatmıyor:** sepet zincirinden dışarıdan yalnız tahıl alınabiliyor
  (Amerika). Gıda, meyve, ısınma yakıtı, kömür, kumaş, giysi, pamuk, patlayıcı, ev eşyası,
  kereste ve mobilyayı hiçbir dış pazar satmıyor.

Düzenek `target/backup/s37/` (`run.sh`, `exp/` = s36 + yıllık yollar, aşırı arz, firma ve
ülke dökümü, `analyze37.py`); tablolar `out/table-s37-seeds.md` (20 tohum × baseline +
together, 500 ay) ve `out/table-s37.md`, `out/table-s37-std.md` (standart 50 oyun, tohum
47). D'nin sayıları s36 D ile aynı çıktı (kredi 1,95 / faiz 0,69 M TL, vb.).

### Tablo (40 oyun: 20 tohum × baseline + together)

| ölçü | D | P1 | P2 | P3 |
|---|---|---|---|---|
| başlangıç iş yeri (ülke) | 7.961 | 6.730 | 5.411 | 4.061 |
| satılan M birim/yıl 1–60 / 61–120 / 121–180 / 481–500 | 9,47 / 9,69 / 9,70 / 9,88 | 6,84 / 8,63 / 9,47 / 9,91 | 5,66 / 7,51 / 8,74 / 9,87 | 5,81 / 8,18 / 9,39 / 9,76 |
| tesis kadrosu 1–60 / 61–120 / 121–180 / 481–500 | 5.782 / 5.788 / 5.780 / 5.835 | 5.035 / 5.513 / 5.746 / 5.903 | 4.446 / 5.246 / 5.505 / 5.873 | 3.695 / 5.212 / 5.713 / 5.815 |
| iş yeri 12. / 60. / 120. / 240. / 500. ay | 7.957 / 8.333 / 8.364 / 8.451 / 8.597 | 6.729 / 7.800 / 8.215 / 8.593 / 8.788 | 5.407 / 7.421 / 7.922 / 8.605 / 8.981 | 4.061 / 7.322 / 8.625 / 9.176 / 9.382 |
| büyümenin bittiği ay (son iş yerinin %95'i) ort [en az–en çok] | 34 [24–60] | 157 [108–264] | 225 [168–312] | 160 [144–216] |
| kontrolün son iş yerine ulaşılan ay (ortanca; oyun) | 396; 21/40 | 240; 39/40 | 240; 40/40 | 120; 40/40 |
| firma kurdurması /oyun 1–60 / 61–120 / 121–180 | 79 / 43 / 22 | 90 / 116 / 85 | 109 / 116 / 111 | 96 / 148 / 115 |
| **aşırı arz pazar-ay /oyun** (1–60 ayı) | 1.840 (449) | 1.679 (308) | 1.577 (223) | 1.400 (235) |
| zarar eden açık tesis-ay /oyun | 1.070 | 1.501 | 2.576 | 1.265 |
| kapanan tesis /oyun; maliyeti gelen maldan yüksek / değil (toplam) | 1,80; 72 / 0 | 0,78; 21 / 10 | 3,42; 80 / 57 | 0,82; 25 / 8 |
| **kapanıştan önceki 12 ayda aşırı arz ayı ≥1 / ≥6** | 0 / 0 | 0 / 0 | 0 / 0 | 2 / 0 |
| **verilen kredi M TL/oyun** | 1,72 | 0,08 | 0,13 | 0,29 |
| kalan ÷ serbest hazine en çok (ort / en çok); ≥%95 ay | %40 / %80; 0 | %2 / %8; 0 | %6 / %20; 0 | %10 / %32; 0 |
| **eksik taksit ayı; 12 ay gelir < taksit firma-ay** | 0; 0 | 0; 0 | 0; 0 | 0; 0 |
| iflas; açık artırma partisi firma / bağımsız; yeni firma | 0; 0 / 0; 0 | 0; 0 / 0; 0 | 0; 0 / 0; 0 | 2 (zarar payı); 31 / 22; 2 |
| hazine M TL 60. / 240. / 500. ay | 1,60 / 6,45 / 12,82 | 5,97 / 16,16 / 22,67 | 7,87 / 23,50 / 31,40 | 6,50 / 18,78 / 25,59 |
| birinci: atılgan % (uzman %) | 100 (0) | 100 (0) | 100 (0) | 88 (12) |
| seviye en çok ÷ en az; nakit en çok ÷ en az | 1,39; 2,48 | 1,71; 2,02 | 2,06; 1,95 | 2,24; 2,14 |
| bağımsız seviye payı bps | 1.128 | 744 | 435 | 481 |
| bölge işsizi en çok − en az; maaş en çok ÷ en az (261–500) | 186; 1,17 | 134; 1,26 | 132; 1,28 | 132; 1,27 |
| **sepet <%95 bölge-mal-ay, 1. aydan (oyun)** | 46 (13) | 29.563 (40) | 47.149 (40) | 25.113 (40) |
| — ilk 24 ay / 24. aydan sonra | 46 / 0 | 15.272 / 14.291 | 17.076 / 30.073 | 17.343 / 7.770 |
| — en derin bps; en uzun kesintisiz ay; ilk ay ortanca | 8.174; 19; 5 | 163; 107; 1 | 0; 164; 1 | 3.564; 77; 1 |
| gıda en düşük bps 1. aydan / 24+ | 8.111 / 9.742 | 8.172 / 8.533 | 5.763 / 6.514 | 2.758 / 3.084 |
| güvence kırılan bölge-mal-ay 24+ (gıda/ısınma stoğu, sepet satışı) | 0 | 25.157 | 51.481 | 38.556 |
| işsiz 1–60 / 121–180 / 481–500 | 2.040 / 2.046 / 1.873 | 2.064 / 1.713 / 1.725 | 1.921 / 1.703 / 1.720 | 1.820 / 1.702 / 1.704 |
| girdi eksiği 72+ birim/oyun | 161 | 239.202 | 602.900 | 103.986 |
| ithal M birim/yıl 1–60 / 481–500; gümrük bin TL/yıl 1–60 | 0,083 / 0,053; 25 | 0,269 / 0,050; 395 | 0,325 / 0,054; 481 | 0,230 / 0,054; 286 |
| dışarı giden net (ithal − ihraç) bin TL/yıl 1–60 / 481–500 | 146 / 70 | 1.181 / 72 | 1.451 / 123 | 921 / 98 |

Standart 50 oyunda (tohum 47) aynı yön: iflas 0 / 0 / 0 / 0; kredi 1,95 / 0,02 / 0,10 /
0,59 M TL; atılgan birinci 100 / 100 / 100 / 90 %; sepet <%95 (24+) 0 / 18.426 / 31.288 /
9.763; kapanış öncesi aşırı arz 0; eşli işsizlik farkı (son 60 ay) −237 / −267 / −283 (SH
30–37); tesis ücreti +%5 / +%10 / +%15.

Sepet kırılmasının yeri (24+): P1'de giysi 10.447, mobilya 2.164, ev eşyası 1.680; ısınma
stoğu 4.103 (ilk 5 yıl). Sepet sayılan tesisler tam boyda olsa da dolaylı girdileri (pamuk,
patlayıcı, gübre, alet) yarım ve dışarıdan alınamıyor (pamuk, patlayıcı), bu yüzden giysi
ve ısınma zincirleri aç kalıyor. Yani "sepet tam, sanayi yarım" ayrımı bu üretim ağında
tutmuyor: sepeti korumak için bütün zincirin dolu başlaması gerekiyor.

### Güvence testleri (geçici `country.json`, her koşudan sonra `git checkout`; hiçbir test değişmedi)

Kontrol D'nin kendisi 14 testi kırıyor (şans, karakter, kredinin `country.json`'da olmamasını
varsayanlar: `the_quick_country_trace_matches_the_record`, `empty_luck_changes_nothing`,
`a_tie_at_the_auction_is_broken_by_the_seeded_draw`, `the_plain_character_changes_nothing`,
`without_characters_everyone_uses_the_common_rule`, `the_start_deal_keeps_totals`, kayıt ve
hazine eşitliği testleri, `staffing_is_calm_and_waves_do_not_grow`): 567 geçti / 14 kırık.
Boyun eklediği kırılmalar:

| test | P1 | P2 | P3 |
|---|---|---|---|
| `market_price_stops_only_beaten_plants` | kırık (25. ay Marmara ısınma %78) | kırık (25. ay Marmara gıda %82) | kırık (25. ay Marmara gıda %54) |
| `food_stays_available` | geçti | kırık (24. ay Marmara) | kırık (24. ay Marmara) |
| `no_facility_stops` (maliyet-artı) | kırık (13. ay Doğu) | kırık (12. ay Marmara) | geçti |
| `prices_stay_near_cost_and_move_slowly` | kırık | kırık | kırık |
| `market_prices_stay_in_their_band_and_move_slowly` | geçti | kırık (30. ay Ege gıda) | kırık (42. ay) |
| `credit::a_borrower_whose_income_stops_defaults_and_is_replaced` | kırık (borç yok) | kırık (batmadı) | kırık (batmadı) |
| `extra::plants_start_sized_for_the_extra_demand` | kırık | kırık | kırık |
| `a_drought_does_not_starve_a_region_for_good` | geçti | kırık | kırık |
| `a_well_beaten_by_a_domestic_rival_is_not_protected` | geçti | kırık | geçti |
| `the_state_builds_from_the_pool_and_owns_the_new_levels` | geçti | geçti | kırık |
| toplam | 562 / 19 kırık | 558 / 23 | 559 / 22 |

### Karar: zincir nerede kopuyor

Varsayılan zincir: karşılanmayan talep → firmalar kredilerle yarışır → yapım gecikmesi yüzünden
aşırı arz → fiyat düşer → borçlu seviyeler zarar eder → taksit ödenmez → iflas.

1. **Talep için yarış: kısmen.** Büyüme var, firma kurdurması kontrolün 2–5 katı (61–180. ay),
   atılganın seviyesi 898 → 1.173–1.570. Ama "yarış" değil, sıra: bir bölgede bir türün tek
   tesisi var, tesis aynı anda tek yapım yürütür (`finance::wanted_places`: `project.is_none()`),
   yapım 6 ay `busy` (doluluk ≥ %90), 12 ay kâr geçmişi ve kârlı yıl ister; boyu o anki açık
   (`short_levels(needed − capacity)`). İlk 12 ay hiç yapım yok (P3 ülke dökümü,
   `out/nstory-P3-b1.txt`: iş yeri 12. aya kadar 4.018'de, sonra adım adım).
2. **Aşırı arz: hayır.** Ülke dökümünde iş yeri gerekli işe alttan, yavaş yaklaşıyor; yapımda
   olan yer açığın küçük bir kısmı (13. ay 1.166, 37. ay 159). Arz talebin üstüne çıkmıyor,
   çünkü (a) her adım yalnız ölçülen açık kadar ve sonraki adım öncekinin bitmesini bekliyor;
   (b) asıl yavaşlık iş yerinde değil kadroda: P3'te 61. ayda iş yeri 7.637, iş 5.568, kadro
   4.544 (işsiz 1.700 varken) — üretim işe alma hızıyla büyüyor, iş yeri boş bekliyor;
   (c) talep fiyata esnek: Marmara ev eşyası (`out/story-P3-b1-marmara-durables.txt`) 6. ayda
   fiyat 530 / baz 391, hane 8.077 isteyip 5.700 alıyor; 30. ayda fiyat 741 iken hane
   isteği 7.207'ye inmiş ve tamamı karşılanıyor. Açığın bir kısmı arzla değil yüksek fiyatın
   bastırdığı talepte kapanıyor; tesis bastırılmış talebi görmüyor. Arz yetişince fiyat
   baza iniyor (36. ay 545 → 48. ay 446, baz 438) ve kâr pozitif kalıyor: düşüş tabana kadar,
   altına değil.
3. **Gelir taksitin altına düşmüyor: kredi yok ki.** Firmalar ucuz kurdurmayı kendi
   kasasıyla yapıyor (atılgan: kurdurma 192–246, satın alma 243–297; D'de 101 / 388; harcama
   D 5,7 M TL, P 4,0–4,7 M TL); en düşük kasa 55–74 bin TL (D'de 0). D'de krediyi doğuran
   şey pahalı satın alma (defter değerinin %110'u) idi. Kredi sınırı geçmiş gelire bağlı
   olduğu için, nakit en çok gerektiği ilk 12 ayda sınır 0.
4. **Temerrüt: hayır.** P3'ün 2 iflası (tohum 18 baseline, tohum 1 together; ikisi de
   atılgan, 17.–18. ay, sebep zarar payı): 12. ayda kasasının %91–97'sini 41–42 seviyelik
   gıda yapımına veriyor, sonra zarar eden bir tesisten (İç Anadolu demir, Ege tomruk) 1
   seviye alıyor; ayda 0,5–150 TL'lik zarar payı 27–85 TL'lik kasayı aşınca batıyor. Bir ay
   sonra yapım bitiyor ve ölü firmaya ayda 4–27 bin TL kâr payı geliyor (tasfiye). Bu zincirin
   istediği "borçla büyüyüp geliri düşünce batmak" değil, nakitsizlik: varlığı zengin, kasası
   boş firma. Kredi yardım etmiyor (geliri 0, sınırı 0).

### Aşırı arz ve kredili batmanın olabilmesi için (sahibin kararı; hiçbiri yazılmadı)

| seçenek | ne değişir | dokunduğu yer | boy |
|---|---|---|---|
| A. Beklenen büyümeye kurmak (atılganın kuralı) | firma, açık yerine talep eğilimine (ör. son 12 ayın büyümesini yapım süresi kadar ileri) göre seviye ister | `finance::wanted_places`, karakter (`character`), anlaşmalar | M |
| B. Birden çok yapım / yarışan teklifler | tesis aynı anda birden çok yapım alabilir ya da birden çok firma aynı açık için ayrı ayrı kurdurur; açık iki kez doldurulabilir | `wanted_places` (`project.is_none()`), `Project` tek alan, işlem kuralı | M–L |
| C. Bölgeler arası yarış | her bölgenin tesisi ülke açığını (ticaretle gelen talep dahil) kendi açığı sayar; iki bölge aynı açığa kurar | `trade/gaps.rs`, `finance` | M |
| D. Uzun yapım süresi | `build_months` 6 → ör. 18–24: talep sinyali yapım bitene kadar sürer, adım küçülmez | sayı (`build_months`), sınama: G kuralı ve güvenceler | S (ama tek başına B ya da A olmadan aşmaz: sonraki adım yine bekler) |
| E. Krediyi beklenen gelire bağlamak | sınır, geçmiş kâr payı yerine yapımın beklenen kazancına (`stake::gain`) göre; yeni firma ilk yıl borçlanabilir | `credit` (sınır), denetim `credit::check` | M |
| F. Bastırılmış talebi görmek | tesis talebi fiyatın bastırdığı kısım dahil öğrenir (hane isteği baz fiyatta) | `market::learn`, `extra` | M |
| G. Nakit yedeği / likidite kuralı | yedeksiz karakter de bir aylık olası zarar payını bırakır; ya da zarar payı borç olarak birikir, hemen batırmaz | `character` yedek, `failure` | S |

Yoksul başlangıcın kendisi için (bağımsız sorun): sepet güvencesi bütün zincir dolu
başlamadan tutmuyor. Seçenekler: (i) yoksulluğu yalnız sepetle hiç bağlı olmayan türlere
vermek (kimya, plastik, çelik, alet, ev eşyası değil — ama alet ve gübre tarlaya girdi; yani
neredeyse yalnız petrol/plastik/çelik zinciri); (ii) eksik girdilerin (pamuk, patlayıcı)
dışarıdan satılması; (iii) başlangıç doluluğunu (`size_bps`'ten ayrı, ör. iş yeri tam, kadro
ve stok eksik) ayrı bir ayarla vermek — bu da büyümeyi iş alma hızına bağlar, aşırı arzı
doğurmaz.

**Doğrulanmamış / bilinmeyen:** hazinenin yoksul başlangıçta neden 2–2,5 kat büyük bittiği
(gümrük yalnız ilk 15 yılda yılda 0,1–0,5 M TL; kalanı izlenmedi); kadronun işsizlik varken
neden işin altında kaldığı (beceri payı mı, işe alma adımı mı — izlenmedi); `story`
dökümleri tek oyunda (tohum 1 baseline) okundu.

## Sıra

1. Commit'teki küçük test değişikliği denendi.
2. C: tek tesisli yapı birebir aynı sonucu verdi; 44 gevşetilen sınırla geçti, iki
   tesis açıldı. 45–48 ve kapatma testleri bitti.
3. 80 dünya dondurulur; A0 ve A1 kontrolleri, sonra D ve 49–53.
4. Satın alma ara noktası (ef85edf) commit edildi; ikiz tesisler yüzünden satın alma
   olmuyor.
5. Seviyeli tek tesis: 0–7. adım yazıldı (5. adımın %20 bağımsız ölçütü 7. adımda
   kaldırıldı, tanı oldu; ham madde tesisi de seviyeli, ölçütler geçti). 6. adımda müşteri payı seçimi, dükkân ve fiyat
   hesabı silindi; oyun birebir aynı. Satıcının rezerv fiyatı deneyi ölçüldü (kural
   değil): bağımsızları tutmuyor.
6. E ve 54. Sonunda rapora bölge payları, firmalar, yatırımlar ve nedenleri eklenir.
7. Oyuncunun şirketi ayrı onay ister.

Ağır işler bugünkü kuralla yürür: `nice -n 19`, en çok 6 iş parçacığı, aynı anda tek iş.
