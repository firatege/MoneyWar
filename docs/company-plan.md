# Şirketler, 1. aşama: gıda (plan, 2026-11-30)

Onay: "güzelce araştır … sonra başla, izin için bekleme". Kaynaklar:
`docs/company-research.md`. **Bu dosyadaki sınırlar ölçümden önce yazıldı ve
gevşetilmez.** Tutmayan sınır gerçek sonucuyla yazılır.

## Kapsam

Yeni crate `moneywar-companies`, `moneywar-society`'nin üstünde çalışır; toplum
kodunu ve canlı oyunu değiştirmez. Her bölgede **bir** gıda şirketi vardır.
Sonraya kalanlar: maaş rekabeti, ham madde, bölgeler arası ticaret, kredi, rakip
şirketler, bozulma, oyuncu.

## Bağlantı

- **Para:** tam sayı para küçük fiyat adımlarını gösteremez (gıda ~12). Şirket
  dünyasında bütün para 100 katıdır (**kuruş**).
- **İşler:** şirketin ilk işleri mevcut genel işlerin **yerine** geçer. İlk toplam
  iş aynıdır. Kalan genel işler senaryodan gelir.
- **İşçi:** toplum kodu işçiyi iş türüne göre sayar. Önce kalan işçiler eski
  paylarına göre, sonra yeni işe girenler boş işlere göre paylaştırılır. Bir
  şirketten çıkan, aynı ay bölgedeki boş genel işe geçebilir. Başka bölgeden
  gelenlerin yalnız net artışı bilindiği için bu bir yaklaşımdır.
- **Gıda:** senaryonun gıda arzı kullanılmaz; bölgenin arzı şirketin **ay başı
  stoğudur**. Gıda olayları hasadı aynı oranda düşürür.
- **Fiyat:** gıda fiyatı sepetin ve temel ihtiyaçların parçasıdır. İlk fiyatta
  ikisi de senaryodakiyle aynıdır.
- **İhtiyaç, talep ve satış ayrıdır:** talep = ihtiyaç × paranın yetme oranı;
  satış = min(talep, stok).

## Ayın sırası

kadro planı → toplum ayı → satış → maaş → üretim → kâr payı ve yatırım → fiyat →
gelecek ayın beklentisi. Üretim **bu ayın** işçisiyle yapılır.

## Kurallar (sayılar `scenarios/food.json`; hepsi oyun değeri)

1. **Beklenen talep:** farkın ¼'ü kadar ilerler.
2. **Stok hedefi:** ay başında 1,5 aylık talep (satılacak ay + yarım ay yedek).
3. **Üretim hedefi:** beklenen talep + stok farkının ¼'ü; işçi başına sabit üretim.
4. **Kadro:** fark iş sayısının %2'sinden (en az 1) büyükse ve 2 ay sürerse iş
   açar, 3 ay sürerse azaltır. Yalnız gerektiği kadar, ayda en çok %5 (en az 1).
   Boş kalan işler öğrenilir (en az %70 doluluk varsayılır) ve hesaba katılır.
   - Birim maliyet fiyattan düşük değilse ya da zarardayken kasa yedeğin
     yarısından azsa işçi almaz.
   - 3 ay zarar **ve** kasası yedeğin yarısından azsa kadroyu küçültür.
   - İş sayısı ay başı kasasının ödeyebileceğini aşamaz: **maaş her zaman ödenir**.
5. **Maaş:** 1. aşamada senaryonun genel iş maaşıydı; artık aşağıdaki "Maaş
   rekabeti" kuralları geçerli.
6. **Fiyat:** 3 ayda bir, en çok %2. Aralık, normal üretimdeki birim maliyetin
   1,025–1,15 katıdır. Yedek stok 0,25 aydan azsa üst sınıra, 1 aydan fazlaysa alt
   sınıra, arada ise normal fiyata (1,0875 kat) gider. Fiyat aralığın **dışında**
   kalırsa en yakın sınıra kadar her ay, en çok %10 değişir.
   - **Girdi parası:** önce gelecek ayın maaşı ayrılır, girdi kalan parayla alınır.
7. **Yedek:** 2 aylık maaş gideri. Başlangıç kasası 3 aylık.
8. **Kâr payı:** yedeğin üstündeki paradan, kârın yarısı; kalan fazlanın bir
   aylık maaş giderini aşan kısmının 1/12'si de ödenir. Sahiplere gider.
9. **Büyüme:** hedef kadro 6 ay kapasitenin %90'ını geçtiyse, 12 aylık kâr
   pozitifse ve yedek bozulmuyorsa %5 yeni iş yeri. Yapım 6 ay; iş yeri başına
   bedel 6 maaş, ustalara ödenir.
10. **Küçülme:** hedef kadro 12 ay kapasitenin %60'ının altındaysa iş yerlerinin
    %5'i (en az 1) kapanır.
11. **Batma:** kasa, kapasitenin %10'luk kadrosunun maaşını ödeyemiyorsa şirket
    yeni sahibe geçer. Yeni sahip, normal verimde talebe yetecek kadar iş
    açar (var olan iş yerlerini aşmadan). Kasayı yedeğe (en az iki aylık maaş) ve
    bir aylık girdi parasına tamamlar (**dış kaynak, kayıtlı**).
    Aynı şirket 12 ayda bir kez el değiştirebilir. Kredi yok.

## Kodlarken netleşenler (ölçümden önce)

- **Verim:** şirket verimi de talep gibi yavaşça öğrenir. Öğrenmeseydi kalıcı
  verim düşüşünde hep az işçi isterdi. Kadro hedefi ve "normal" birim maliyet
  beklenen verimi kullanır; beklenen verim en az %10 sayılır.
- **Kadro farkı** gereken işçi ile **iş sayısı** arasındadır, çalışanlarla değil.
  İşçi bulunamadığında boş iş yığılmaz.
- **İlk fiyat** birim maliyetin 1,0875 katıdır (aralığın ortası). Maaş farkı
  yüzünden bölgeye göre değişir; bölge adı kullanılmaz.
- **Fiyat krizi** gıda dışı sepeti ve şirketin girdi maliyetini aynı oranda değiştirir.
- **Kalan genel işler** = senaryonun genel işleri × başlangıçtaki kalan pay. İş
  krizleri ve büyüme onları etkiler, şirketin işlerini etkilemez.
- **Stok ve iş yeri değeri** bölgenin ilk birim maliyeti ve yapım bedelidir, sabittir.
  Aşınma henüz yoktur.
- **Büyüme ihtiyacı**, yapımı süren iş yerleri de sayılarak ölçülür.
- **El değiştirme** yalnız gıdaya talep varsa olur.

## Her ay tam tutması gereken hesaplar

- **Gıda:** açılış + üretim = satış + kapanış.
- **Kasa:** açılış + satış + yeni sahibin parası = maaş + girdi + yapım + kâr payı
  + kapanış. Her ödemenin alıcısı bellidir: haneler, tedarikçiler, ustalar, sahipler.
- **Kâr:** satış − maaş − girdi + stok değişimi × sabit stok değeri.
- **Net değer** (kasa + stok + iş yerleri + yapım) değişimi = kâr − kâr payı +
  yeni sahibin parası − kapanan iş yerlerinin değeri.
- **Satış:** ay başı stoğu, fiyat ve ihtiyaç toplumun kaydıyla aynıdır;
  satış = satılan × fiyat.
- **İşçi:** kadro ≤ iş sayısı ≤ kapasite; kadro + diğer genel işçiler = toplumdaki
  genel işçiler (gelenler dahil).
- Gıda harcaması, hanelerin ve gelen işçilerin buna yeten parasını aşamaz.

Senaryodaki diğer maaşlar, destekler, girdi, yapım ve kâr payı **dış hesaptan**
gelir ya da oraya gider. Yani ekonomi henüz kapalı değildir; bu gizlenmez.

## Sınırlar (ölçümden önce)

Senaryolar: `baseline` (dengeli) ve `together` (hepsi). Kontrol: aynı toplumun
senaryo gıdasıyla oynanması. Krizsiz, 500 ay:

1. Hesaplar her ay tam tutar; 1.200 ay hata vermez.
2. 24. aydan sonra her bölgede stok, gıda ihtiyacının en az **%95'i**.
3. El değiştirme **0**.
4. 500. ayda bölge nüfusu kontrolden en çok **%2**, işsizlik en çok **3 puan**
   (yalnız kötü yönde), refah en çok **3 puan** farklı.
5. 24. aydan sonra fiyat birim maliyetin **1,025–1,15** katında; değişim adımı ≤%2.
6. 24. aydan sonra iş açmadan kapatmaya (ya da tersine) dönüş bölge başına en çok
   **20** (yaklaşık 2 yılda bir).
7. 24. aydan sonra kasa en çok **6 aylık** maaş gideri.
8. Dalga büyümez: talebe göre stoğun son 120 aydaki genişliği, 61–180. aylardaki
   genişlikten en çok **10 puan** fazla.

Diğer denemeler:

9. Tek bölgede 6 ay hasat −%20: bitişten 12 ay sonra stok ≥%95, el değiştirme 0,
   kadro kontrolün ±%10'unda.
10. Kalıcı +%5 maaş ya da −%20 verim: 36 ay sonra stok ≥%95, el değiştirme 0.
11. `growing` ve `aging` nüfusunda iş sayısı nüfusla aynı yönde değişir; 24. aydan
    sonra stok ≥%95 (500 ay).
12. Beklenti, kadro ve fiyat hızları yarıya/iki katına: 2, 3 ve 8. sınırlar.
13. Aynı girdi aynı sonucu verir; iki bölge yer değiştirince sonuçları da değişir
    (240 ay). Rastgele girdilerde hesaplar tutar.
14. **Ters kontrol:** kâr payı kapatılınca hesaplar tutar ama 7. sınır bozulur;
    yani kontrol para birikmesini gerçekten yakalar.

## Ölçümden sonra değişenler (2026-11-30)

Yukarıdaki 14 sınırın hiçbiri değişmedi. Her değişiklikten önce neden bulundu:

| Sorun | Neden | Değişiklik |
|---|---|---|
| Stok dalgası, işe al–çıkar döngüsü | İşlerin %4–9'u boştu, şirket hepsini dolu sayıyordu | Doluluk öğrenilir |
| Para birikmesi | Yükselen fiyat geri inmiyordu | Stok normalse normal fiyata dönülür |
| Marmara nüfusu kontrolden %2,15 fazla | Şirketler, herkes gıdasını alabiliyormuş gibi büyük kuruluyordu | Kuruluş, krizsiz ilk aydaki gerçek talebe göre |
| İşçi kıtlığında gıda sınırı tutmuyordu | %90 doluluk tabanı bir tahmindi | Taban %70 (aşağıdaki 11. sınıra bak) |
| Geç gelen stok dalgaları | %5'lik fark beklenirken açık büyüyordu | %2'de, gerektiği kadar |
| Maliyet iki katına çıkınca yaklaşık 55 ay gıdasızlık | Fiyat maliyete çok yavaş yetişiyor, zararına satış kasayı boşaltıyordu | Aylık yetişme |
| Aynı durumda kadronun bir anda dağılması (403 → 54 iş) | Girdi alınca maaşa para kalmıyordu | Önce gelecek ayın maaşı ayrılır |
| Geçici krizden sonra gıdanın 72 ay pahalı kalması | Aylık yetişme yalnız yukarı çalışıyordu | Aşağı da çalışır (72 → 5 ay) |
| 12 ay sıfır hasattan sonra 428 ay gıda açığı, 36 el değiştirme (üstteki düzeltmeyle ortaya çıktı) | Yeni sahip 360 yerine 43 iş açıyordu ve girdiye para kalmıyordu; maaş ayırma kuralı bunu güçlendirdi | Yeni sahip talebe göre iş açar, girdi parası da koyar (5 ay, 1 el değiştirme) |

Son dört satırın ilk ikisini ilk Rust incelemesi, son ikisini ikinci inceleme
ortaya çıkardı. Yeni sınırlar **düzeltmelerden önce** yazıldı.

15. Kalıcı artış: girdi ve gıda dışı fiyatlar Ege'de kalıcı 1,5 ya da 2 katına
çıkarsa 36 ay sonra stok ≥%95; 1,5 katta el değiştirme 0.

16. Geçici kriz (Ege; 12 ya da 24 ay 2 kat, 24 ay 1,5 kat fiyat, 24 ay %50 hasat,
12 ay sıfır hasat): bitişten 36 ay sonra stok ≥%95, fiyat maliyetin 1,025–1,15
katında ve o aydan sonra el değiştirme 0.

İncelemelerden sonra her ay yapılan kontrollere satış ve alım gücü de eklendi.
El değiştirilen ayda kâr payını yasaklayan kural kaldırıldı: bozulunca testler
fark etmiyordu, yani etkisi kanıtlanamadı. Kadro kararına "işçi bulunamıyor"
eklendi; davranışı değiştirmez.

## Sonuç (1. aşama, sabit maaş)

Maaş rekabetinden sonraki sonuçlar belgenin sonundadır.

- **500 ay:** 1–10. ve 12–16. sınırlar tuttu. `baseline`/`together` için en düşük
  stok %145/%139, en yüksek kasa 4,64/4,79 aylık maaş.
- **11. sınırın yarısı TUTMADI:** stok sınırı tuttu (`aging` en az %95,4), ama
  `aging`'de iş sayısı nüfusla birlikte azalmıyor (360 → 400). Test `#[ignore]` ile
  duruyor: `jobs_shrink_with_an_aging_population`. %90 tabanda iş sayısı azalıyordu
  ama gıda sınırı tutmuyordu. Çalışan sayısı ise işçilerle birlikte azalıyor.
- **Ayar sırasında kullanılmayan maliyet artışları:** 1,25 / 1,5 / 1,75 / 2 kat ×
  4 senaryo × tek bölge (Karadeniz) ya da bütün bölgeler = 32 oyun. El değiştirme
  0; 36 ay sonra stok en az %129,6. Geçişte 2 katta en düşük %87, diğerlerinde %135.
- **Olaylı senaryolar, 500 ay:** `price_crisis` en az %144 (en yüksek kasa 7,89 yerine 5,23 ay); `crisis` en az %61
  (5 bölge-ay %95'in altında), el değiştirme 0.
- **Geçici krizler, 14 oyun** (ek olarak 24 ay %70 ve 60 ay sıfır hasat): 36 ay
  sonra stok en az %138. Kriz bitince gıda iki kat fiyatta 5, sıfır hasatta 17–19 ay
  daha pahalı kalıyor. Sıfır hasatta stok 5–8 ayda %95'e dönüyor. El değiştirme:
  12 ay sıfır hasatta 1, 60 ayda 5, diğerlerinde 0.
- **Rastgele deneme:** son kodla 3.000 durumun hepsinde hesaplar tuttu.
- **Bozma denemesi:** 42 bozmanın 42'sini testler yakaladı (zarar sayacı ilk
  listede kaçmıştı, test eklendi). Bozulmamış kodun testleri geçmesi ön koşuldu.

500 aydan sonrası sınırlara dahil değildi; yalnız hesaplar 1.200 ay denendi:

| Senaryo | 100 yıl: en az stok | 200 yıl: en az stok |
|---|---|---|
| `baseline` | %140 | %126 |
| `growing` | %125 | %113 |
| `together` | %95,1 | **%57** (1.188 bölge-ay %95'in altında) |
| `aging` | **%41** (4.879 bölge-ay) | **%0** |
| `craft` | %137 | %96 |
| `mixed` / `away` / `migration` | %135 / %136 / %138 | %106 / %106 / %125 |
| `crisis` / `price_crisis` | %61 / %139 | %61 / %119 |

`growing`'in nüfusu 100 yılda kontrolden %2,4, 200 yılda %22,6 fazla. `aging`'inki
%13,7 ve %56,6 az. `together`'da 200 yılda bir bölge %18,8 az. Kasa da birikiyor;
`aging`'in 200. yılında kadro neredeyse kalmadığı için kasa/maaş oranı anlamsız.

## Bilinen sınırlar

- **Uzun süren işçi kıtlığı:** maaş rekabetiyle büyük ölçüde çözüldü; kalan
  sınırlar belgenin sonundadır.
- **Şirketin işçi sayısı yaklaşıktır;** toplum işçiyi işverene göre saymaz. Gelen
  işçilerin parası ayrıca kontrol edilmez; toplumun "gelen işçi yaşam giderini
  karşılar" kuralına güvenilir.
- **Kapalı ekonomi değil:** başlangıçtaki para, stok ve iş yerlerinin kaynağı
  kayıtlı değildir; kapanan iş yerlerinin değeri silinir.
- Senaryoda normal gıda arzı 0 ise gıda olayları hasadı etkilemez.
- 10.000'den büyük senaryo parası, ×100 çevrimden sonra reddedilir.
- `run` en çok 6.000 ay oynatır (yaklaşık 570 MB bellek); tek tek `step` çağırmanın
  ay sınırı yoktur.
- Yeni sahip hasadın düzelmesini beklemez; hasat uzun süre sıfırsa 12 ayda bir
  büyük dış para gelebilir.
- Test kapsamı (%) ölçülmedi: `cargo-llvm-cov` kurulu değil.

## Rapor

```text
cargo run --release -p moneywar-companies --bin company-report
```

`target/companies/report.html` dosyasını yazar.

# Maaş rekabeti (plan, 2026-11-30)

Onay: "okey devam et". Amaç: uzun süren işçi kıtlığında gıda üretimini korumak.
Kaynaklar `company-research.md` içindedir. **Aşağıdaki kurallar ve sınırlar kod ve
ölçümden önce yazıldı; sınırlar gevşetilmez.** Toplum kodu değişmez.

## Neden yalnız daha yüksek maaş yetmez?

Toplum kodunda bölgedeki bütün genel işlerin tek maaşı vardır; işe alım maaşa
bakmaz ve işten işe geçiş yoktur. `aging`'de kaba hesapla 100. yılda gıdaya genel
işçilerin yaklaşık dörtte biri yeter: işçi vardır, **paylaşım yanlıştır**. Diğer
işler azalmadığı için boş işlerin çok azı şirkettedir. Kaba modelde yalnız yeni
alımları etkilemek yetmedi, işten işe geçiş eklenince yetti. O modelin bu hâli
kaydedilmedi; **kanıt değil, denenecek varsayımdır**.

## Kurallar (hepsi oyun değeri)

`Şirket maaşı = o ayın diğer maaşı × (1 + prim)`. Prim 0'dan başlar. Karar ayın
başında, geçen ayın kadrosuna göre verilir.

1. **Artış:** doluluk 3 ay %85'in altındaysa +2 puan; sonra sayaç baştan başlar.
   Normalde işlerin %4–9'u boştur, eşik bunun altındadır.
2. **Koşullar:** son 12 ayın kârı pozitif; kasa, yeni maaşla en az 2 aylık gideri
   karşılar; yeni birim maliyet × 1,025 ≤ fiyat. **Tavan %50.** Maaş, toplumun
   kabul ettiği en büyük para değerini de aşamaz.
3. **Düşüş:** doluluk 12 ay ≥%90 ise −2 puan, sürerse her 6 ayda bir −2 puan. 3 ay
   zarar edilmiş ve kasa yedeğin yarısından azsa 3 ayda bir −2 puan. %85–90
   arasında beklenir. El değişince prim kalır.
4. **Yeni işçi:** ağırlık = boş iş × maaş². Şirkete sığmayan diğer işlere geçer;
   şirket daha az ödemediği için diğer taraf taşmaz.
5. **İşten işe geçiş:** ayda diğer işçi × prim × %1 (en çok %0,5). Şirketin boş
   işini aşamaz; kesir sonraki aya taşınır. Yeni alımdan önce yapılır. Toplam işçi
   sayısı değişmez.
6. **Kararın nedeni** kaydedilir ve raporda gösterilir.

## Para hesabı

Toplum bütün genel işçilere ortalama maaşı (`W`) öder. `W`, geçen ayın kadrosuyla
hesaplanır; bu ayın dağılımı değişince işverenlerin borcu ile ödenen toplam
arasında fark kalır:

`fark = genel işçiler × W − şirketin maaşları − diğer genel maaşlar`

Fark **maaş hesabında** birikir ve sonraki `W`'den düşülür. `W` her zaman iki
maaşın arasında kalır. Böylece fazla ya da eksik ödeme sürekli büyümez. Prim 0'sa
iki maaş aynıdır; eski sonuçlar değişmez ve kalan küçük bakiye kayıtlı kalır.
Kişilere dağılım yaklaşıktır: gelirler, başka bölgede çalışma ve göç ortalamayı görür.

## Sınırlar (ölçümden önce)

"Sabit maaş" = aynı oyun, prim tavanı 0. Stok sınırları 24. aydan sonradır.

17. **Para:** her senaryoda 1.200 ay bütün hesaplar tam tutar. Maaş hesabının
    mutlak bakiyesi, o ayki genel maaş toplamının en çok **%1'i**.
18. **Eski sınırlar:** 1–16 tutar; `jobs_shrink_with_an_aging_population` artık
    `#[ignore]` olmadan geçer.
19. **`aging` ve `together`:** 1.200 ay her bölgede stok ≥%95, 2.400 ay ≥%90; el
    değiştirme 0.
20. **`baseline`, 500 ay:** bölge-ayların ≥%95'inde prim 0; prim en çok 4 puan.
21. **On senaryo, 500 ay:** prim 0–50 puan, ayda en çok 2 puan değişir. Artıştan
    düşüşe (ya da tersine) dönüş bölge başına ≤8. Fiyat, aynı koşulda primsiz
    normal fiyatın en çok %25 üstünde.
22. **On senaryo, 500 ay, sabit maaşa göre:** her bölgede diğer genel işçiler
    ≥%90, bütün genel işçi farkı ≤%1, işsizlik artışı ≤1 puan, temel ihtiyaçlara
    paranın yetme oranındaki düşüş ≤2 puan (500. ay).
23. **Geçici kıtlık** (Ege'de 24 ay genel işler +%30, `baseline` ve `together`):
    bitişten 36 ay sonra stok ≥%95, 72 ay sonra prim ≤2 puan.
24. **Ters kontrol:** işten işe geçiş kapanınca 19. sınır bozulmalı. Düşüş
    kapanınca prim geri inmemeli. Bozulmazsa o parça gereksizdir ya da test zayıftır.
25. **Hassasiyet:** prim adımı ve geçiş hızı ayrı ayrı yarıya/iki katına çıkınca
    `aging` ve `together` 500 ay stok ≥%95, el değiştirme 0.
26. **Doğruluk:** aynı girdi aynı sonucu verir; bölgeler yer değiştirince
    sonuçları da değişir. Rastgele girdilerde hesaplar tutar.

Önceden bilinen riskler: toplam işçi azlığını maaş çözemez; `together`'da teknik
işler genel işçileri önce alır; diğer işler azalmaz; gıda pahalanır. `together`'ın
200 yıllık açığının nedeni ölçülmedi.

## Ölçümden sonra değişenler

| Sorun | Neden | Düzeltme |
|---|---|---|
| `aging`'de prim 500 ayda 11 kez yön değiştiriyordu (sınır 8), 200 yılda stok %87'ye iniyordu (sınır %90) | Kadro küçülürken işler dolu görünüyor, şirket maaşın fazla olduğunu sanıyordu | Kadro fazlayken geçen aylar "işler dolu" sayılmaz: 6 dönüş, 200 yılda en az %120,6 |
| Maaş toplumun kabul ettiği sınıra takılırsa işçiler gerçekte ödenmeyen primi görüyordu (%11 yerine %50) | Prim oranı kullanılıyordu | Gerçekten ödenen maaş farkı kullanılır; ölçülen senaryolar birebir aynı kaldı |
| Hesap kontrolü, kendi içinde tutarlı ama yanlış maaşı yakalamıyordu | Kayıt yalnız kendisiyle karşılaştırılıyordu | Maaş formülü, senaryodaki diğer maaş ve toplumun ödediği maaşlar ayrıca kontrol edilir |

**Denenip alınmayan:** fazladan açılan işlerin sınırını %70'ten %85'e çıkarmak.
500 ayda dönüşü 0'a indirdi ama 200 yılda `aging` %87'de kaldı; seçilen düzeltmeyle
birlikte de %88,9'a düştü.

**Eklenmeyen kontrol:** incelemede önerilen "bakiye ≤ işçi × maaş farkı" yanlıştır.
Prim 0'a inince fark 0 olur ama küçük bir bakiye kalabilir.

## Maaş rekabetinin sonucu

17–25. sınırlar tuttu; 26'nın hesap kısmı rastgele testlerle, diğer kısımları 13.
sınırın testleriyle sınandı. 11. sınırın önceden tutmayan yarısı da artık tutuyor
(atlanan test kalmadı). 1. aşamanın testleri, 500 aylık on senaryosu ve kalıcı/geçici
krizleri son kodla tekrarlandı.

| Senaryo | 500 ay: en az stok | 100 yıl | 200 yıl |
|---|---|---|---|
| `baseline` | %145 | %140 | %127 |
| `growing` | %135 | %125 | %113 |
| `together` | %139 | %119 (sabit maaşla %95) | **%109** (sabit maaşla %57) |
| `aging` | %134 | **%121** (%41) | **%121** (%0) |
| `craft` | %139 | %134 | %123 (%96) |
| `mixed` / `away` / `migration` | %135 / %141 / %138 | %135 / %136 / %138 | %125 / %125 / %125 |
| `crisis` / `price_crisis` | %61 / %144 | %61 / %139 | %61 / %127 |

El değiştirme bütün bu oyunlarda 0.

- **Para (17):** en büyük bakiye 100 yılda genel maaşların %0,56'sı, 200 yılda %0,96'sı.
- **Normal durum (20):** `baseline`'da 500 ay boyunca prim hep 0.
- **Prim (21):** on senaryoda 500 ayda en çok %30, en çok 6 dönüş; fiyat primsiz
  normal fiyatın en çok 1,11 katı (`price_crisis`, prim 0).
- **Sabit maaşa göre (22):** diğer genel işçiler en az %99,3; toplam ve işsizlik aynı.
- **Geçici kıtlık (23):** `baseline`'da prim en çok %12, sonra 0. Kıtlık sırasında
  stok bir ay %94,7. `together`'da bu olay kıtlık yaratmadı; **güçlü bir deneme değildir**.
- **Ters kontrol (24):** geçiş kapalıyken `aging` 100 yılda %64, 200 yılda %0;
  `together` 200 yılda %87. Düşüş kapalıyken prim %12'de kalıyor.
- **Ayar sırasında kullanılmayan kıtlıklar** (+%15 / +%50 / +%100 iş; `baseline`,
  `growing`, `aging`): el değiştirme 0. Geçişte en düşük %82,6; bitişten 36 ay sonra
  en az %124. 72 ay sonra prim `baseline`'da 0, `growing`'de en çok %4; `aging`'de
  kendi kıtlığı sürdüğü için inmiyor. `aging`'de +%15 ve +%50'de Ege'de dönüş 11 ve 10.
- **Rastgele deneme:** maaş ayarları da rastgeleyken 3.000 oyunda hesaplar tuttu.
- **Bozma denemesi:** 43 yeni bozma ve 1. aşamanın 42 bozması yakalandı. İlk turda
  39 maaş bozmasının 9'u kaçtı: 8'ine test eklendi, biri gereksiz bir kod
  parçasıydı ve silindi. İkinci turda kaçan 3'üne de test eklendi. Satırı değişen bir
  eski bozma, yeni koda uyarlanarak denendi.

## Maaş rekabetinin bilinen sınırları

- **200 yıllık `aging` ayarlara duyarlı:** geçiş hızı yarıya inince stok %30, iki
  katında %87, prim adımı yarıya inince %89. 25. sınır yalnız 500 ayı kapsar.
- **Uzun oyunlarda prim dalgalanıyor:** 200 yılda bir bölgede en çok 42 dönüş (500
  ay sınırı 8). `aging`'de stok da dalgalanıyor.
- Maaş işçi yaratmaz. Diğer işler azalmaz, diğer işverenler maaşı artırmaz;
  `together`'da teknik işler genel işçileri önce alır. 22. sınır 500. ay içindir:
  `aging`'de 100 yılda diğer işçiler %88'e, genel işçi farkı %6,1'e ulaşıyor.
- Kişilerin geliri yaklaşıktır (para hesabı bölümü). Hesap kontrolü bölgenin kendi
  işçilerinin gelirini doğrular; gelen işçilerde toplumun kuralına güvenilir.
- El değiştirince doluluk sayaçları sıfırlanır, prim kalır. Açık iş yoksa prim
  değişmez. Zarar yüzünden düşüş takvime göre 3 ayda birdir.
- `pay_low_fill_bps` normal doluluktan yüksek seçilirse kıtlık olmadan da maaş artar.
