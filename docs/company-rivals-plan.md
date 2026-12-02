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
`1fee7f53…079a5b`). 40 test dünyası (tohum 48) yalnız son ölçümde üretilir; özeti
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

## Sıra

1. Commit'teki küçük test değişikliği denendi.
2. C: tek tesisli yapı birebir aynı sonucu verdi; 44 gevşetilen sınırla geçti, iki
   tesis açıldı. 45–48 ve kapatma testleri bitti.
3. 80 dünya dondurulur; A0 ve A1 kontrolleri, sonra D ve 49–53.
4. E ve 54. Sonunda rapora bölge payları, firmalar, yatırımlar ve nedenleri eklenir.
5. Oyuncunun şirketi ayrı onay ister.

Ağır işler bugünkü kuralla yürür: `nice -n 19`, en çok 6 iş parçacığı, aynı anda tek iş.
