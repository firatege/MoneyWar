# Şirket araştırması (2026-11-30)

Oyunlardan yalnız **genel mekanik** alınır; isim, görsel, harita ve içerik alınmaz.
Sayılar oyun değeridir, gerçek istatistik değildir.

**Okuma durumu:** ✔ bu projede doğrudan kontrol edildi · ● araştırma ajanı ilgili
bölümleri okudu · ○ ajan sayfanın araçla çıkarılmış özetini ya da yalnız makale
özetini okudu. Yama notu neyin değiştiğini gösterir, **çözümün kalıcı olduğunu
kanıtlamaz**.

## Oyunlar

| Kaynak | Ders |
|---|---|
| ✔ Victoria 3, 1.5.10 (Steam gid 5395937983656791756) | Daha az kişi, daha sık çıkarılır. İşe alım sonrası kâr tahmini ve bir hafta geriden gelen mal verisi düzeltilmiş |
| ✔ Victoria 3, 1.3 (gid 5140340943305332253) | Kasası ve kârı düşük bina işçi almaz; aldıklarını birkaç hafta sonra çıkarıyordu. Otomatik büyüme dolu kasa ister |
| ✔ Victoria 3, 1.15 (gid 1847920302235107) | Daha temkinli işe alım, kısmi kadroda denge, kararın nedeni ekranda. "Çıkar, geri al" hatası yıllar sonra yine düzeltilmiş |
| ● Victoria 3, DD9 (gid 3938951840894481548) | Fiyat, taban fiyat etrafında alış/satışa göre değişir; mal stoğu yok. Para arzı sabit değil: kapalı para hesabımızı bu oyunla doğrulayamayız |
| ○ [Victoria 2 güncellemesi](https://store.steampowered.com/oldnews/4443) | Eşit öncelikli fabrikaların sırası her gün döner (rakipler gelince gerekli) |
| ○ [OpenTTD kodu](https://raw.githubusercontent.com/OpenTTD/OpenTTD/master/src/industry_cmd.cpp) | Küçük değişimler, kapanmadan önce uzun süre. Rastgelelik alınmadı |
| ○ [Offworld notları](https://www.designer-notes.com/otc-designer-notes-12-offworld-market/) | Yerel fazla üretim fiyatı çökertebilir. Dış alıcı, parası bir hesaptan gelmezse para üretir (çıkarım) |
| ○ [Prosperous Universe](https://handbook.apex.prosperousuniverse.com/wiki/efficiency-factors/index.html) | Üretim, mevcut/gereken işçi oranına bağlıdır |

Steam kaydı: `api.steampowered.com/ISteamNews/GetNewsForApp` (appid 529340).
Doğrudan kontrolde indirme yarıda kesildi; üç yama notu inen kısımda bulundu.

## Gerçek şirketler

| Kaynak | Ders |
|---|---|
| ● [Euro Bölgesi fiyat anketi](https://www.ecb.europa.eu/pub/pdf/scpwps/ecbwp535.pdf) | Firmaların %54'ü maliyet + kâr payı kullanır; ortanca firma yılda ~1 kez fiyat değiştirir |
| ● [Nakamura–Steinsson](https://business.columbia.edu/sites/default/files-efs/pubfiles/3556/fivefacts.pdf) | ABD'de indirimler hariç fiyatların ayda %9–12'si değişir |
| ● [Bewley](https://www.ecb.europa.eu/pub/pdf/scpwps/ecbwp776.pdf) | Firmalar çoğu zaman maaş indirmek yerine işçi çıkarır |
| ● [Stok araştırması](https://www.nber.org/papers/w3408.pdf) | Üretim genelde satıştan **fazla** dalgalanır; satışa bağlı stok hedefi olası açıklamalardandır |
| ● [Parça parça yatırım](https://nber.org/system/files/working_papers/w7925/w7925.pdf), [yapım süresi](https://www.wiwi.uni-bonn.de/bgsepapers/boncrc/CRCTR224_2020_160.pdf) | Yatırım ara sıra ve büyük yapılır; ABD ekipman siparişlerine dayalı gösterge 3–10 ay |
| ○ [Küçük şirket kasası](https://www.jpmorganchase.com/institute/all-topics/business-growth-and-entrepreneurship/report-cash-flows-balances-and-buffer-days) | ABD'de ortanca 27 günlük gider (2015) |
| ○ [Gıda talebi](https://pmc.ncbi.nlm.nih.gov/articles/PMC3685509/), [bütçe payı](https://www.ers.usda.gov/amber-waves/2014/april/new-international-evidence-on-food-consumption-patterns-a-focus-on-cross-price-effects-based-on-2005-international-comparison-program-data) | Gıda talebi fiyata az tepki verir (−0,74…−0,56); bütçe payı %48,5…20,4 |

## Ekonomi modelleri

| Model | Alınan |
|---|---|
| ✔ [Lengnick 2013](https://legacy.econ.tuwien.ac.at/lva/compeco.se/artikel/jebo_2013_agent_based_macroeconomics_a_baseline_model.pdf) (Tablo 1) | Stok 0,25–1 ay; fiyat marjinal maliyetin 1,025–1,15 katı; adım ≤%2 (kaynak: aylık ve rastgele) |
| ● [Caiani vd. 2016](https://business.columbia.edu/sites/default/files-efs/imce-uploads/Joseph_Stiglitz/Agent%20based-stock%20flow.pdf) | Beklenti farkın ¼'ü kadar ilerler (kaynak: **üç aylık**) |
| ● [BAM kopyası](https://www.uv.es/grimo/publications/isci2020.pdf) | Pozitif kârın %15'i dağıtılır; batan firma yerine yenisi gelir |
| ● [EURACE genel anlatım](https://arxiv.org/pdf/1405.0733) | Batan firma borcunu kısmen siler, bir süre durur |
| ● [Lavoie, stok–akış hesabı](https://levyinstitute.org/pubs/wp325.pdf) | Her ödemenin karşılığı vardır; "kara delik" olmaz |
| ● [Branch, cobweb](https://www.economics.uci.edu/files/docs/faculty_review/jedc_locconv_2002.pdf) | Son fiyatı aynen beklemek dalga yaratabilir. Kendi sistemimizin kararlılığı ayrıca ölçülmeli |

## Çelişkiler ve kararlar

- **Stok:** Victoria 3'te mal stoğu yok; Lengnick'te var → **stok var**. Bu ay
  üretilen gelecek ay satılır.
- **Maaş:** kaynaklar farklı → 1. aşamada **senaryo maaşı** (yerini aşağıdaki maaş araştırması aldı). Böylece işe alımdaki
  sorun maaştan ayrılır.
- **Yedek para:** 27 gün, 0,1 maaş gideri ve 3 ay arasında değişiyor → 2 aylık
  maaş gideri (oyun değeri).
- **Kâr dağıtma:** %15'ten fazlanın tamamına kadar → yarısı, artı fazla kasadan
  yavaş ödeme (oyun değeri).
- **Tek satıcı:** Modeller genelde çok şirketli; kararlılıkları bize taşınmaz.
  Talep fiyata az tepki verdiği için tek satıcı fiyatı artırarak kazanır (çıkarım)
  → **tavan şart**.

**Ulaşılamayanlar:** BAM'ın asıl kitabı ve 2008/2010 K+S makaleleri okunmadı;
güncel Eurace@Unibi kılavuzu engelliydi; Poledna ek A okunmadı. Victoria 3
wiki/forumu açılmadı. Gıdada gelir esnekliği bulunamadı.

# Maaş araştırması (2026-11-30)

İşaretler yukarıdakiyle aynıdır; ✔ yalnız yazılan sayıları kapsar. △ yalnız arama sonucu.

| Kaynak | Ders |
|---|---|
| ✔ [Grigsby–Hurst–Yildirmaz, 2019 taslağı](https://www.nber.org/system/files/working_papers/w25628/w25628.pdf) | ABD'de aynı işte kalanların temel maaşı bir yılda %63,9 arttı, %2,4 düştü; aynı işte ortalama ~6 çeyrek sabit kalır → **düşüş daha yavaş** |
| ○ [Barattieri vd.](https://www.nber.org/papers/w16130) | Maaş değişim olasılığı 12. ayda en yüksek |
| ✔ [Sokolova–Sorensen, IZA taslağı](https://docs.iza.org/dp11966.pdf) | Şirkete işçi arzı esnekliği: 801 tahminde ortalama 3,75, ortanca 1,27. Uzun dönemdir, **aylık hız değildir** |
| ● [Bassier–Dube–Naidu](https://nber.org/system/files/working_papers/w27755/w27755.pdf), ○ [Dube–Giuliano–Leonard](https://www.nber.org/papers/w24906) | Daha yüksek maaş, ayrılmayı azaltır; esneklik yöntem ve işe göre değişir |
| △ [Burdett–Mortensen](https://ideas.repec.org/a/ier/iecrev/v39y1998i2p257-73.html), △ [iş değiştirme](https://fredblog.stlouisfed.org/?p=24544) | İşten işe geçiş; ABD'de ayda ~%2,3. Bizim %1 × prim **ölçülmüş bir değer değildir** |
| ● [Lengnick 2013](https://legacy.econ.tuwien.ac.at/lva/compeco.se/artikel/jebo_2013_agent_based_macroeconomics_a_baseline_model.pdf) | İş boş kalırsa maaş artar; işler 24 ay hep doluysa düşer; işçi iş değiştirebilir |
| ● [BAM kopyası](https://www.uv.es/grimo/publications/isci2020.pdf), ● [Eurace@Unibi 2011](https://faculty.sites.iastate.edu/tesfatsi/archive/tesfatsi/eurace-unibi-model-2011-v1.pdf) | Maaş yalnız artıyor → **düşüş kuralı şart** |
| ● [Caiani](https://business.columbia.edu/sites/default/files-efs/imce-uploads/Joseph_Stiglitz/Agent%20based-stock%20flow.pdf), ● [K+S 2016](https://ife.eco/ofce/pdf/dtravail/WP2016-07.pdf) | İşçi talebi işsizliğe bağlı; K+S'te maaş tavanı verim × fiyat → **kâr koşulu** |
| ● Victoria 3 Steam kayıtları (Günlük 11 gid 4022264629311737606; 1.2 gid 5070528810292400202; 1.5 gid 5141476355657728365; 1.9.6, 1.10.6 gid 1813041031333529, 1.13.1 gid 1831432155565267) | Rekabet artışı kâr ister. "Çıkar → maaşı artır → al" döngüsü, aşırı yüksek ve aşırı düşen maaş hataları |
| △ [IMF](https://www.imf.org/en/publications/wp/issues/2022/11/11/wage-price-spirals-what-is-the-historical-evidence-525073) | Kalıcı maaş–fiyat sarmalı tarihte seyrek; **bizim model için kanıt değil** |

**Kararlar:** yalnız ortalama maaşı artırmak yerel alımı bölmez; yalnız alım
ağırlığı kaba modelde yetmedi; sınırsız kâr tavanı fiyatla birlikte yükselir; toplumu
ay içinde tekrar hesaplamanın yakınsaması garanti değil. Boş **diğer** işleri kapatmak
güçlü bir yedektir ama işsizliği değiştirir, ayrı onay ister.

**Ulaşılamayanlar:** Manning'in kitabı ve K+S 2010 okunmadı; Victoria 3 wikisi ve
forumu açılmadı, CEPR engelliydi. Forumun bir yönetim adresini izin sistemi reddetti;
tekrar denenmedi.

# Ham madde ve ticaret araştırması (2026-11-30)

İşaretler yukarıdakiyle aynıdır; △ yalnız özet. Yazılan sayıları ve yama satırlarını
asıl metinde kontrol ettim; diğerleri araştırma ajanlarının okumasıdır. **Yama notu
neyin değiştiğini gösterir, düzeltmenin kalıcı olduğunu göstermez.**

| Kaynak | Ders |
|---|---|
| ✔ Victoria 3 yamaları: 1.1 (gid 4979322040030661768), 1.9.1 (1802893906696248) | Aynı mal iki yöne kârla gidebiliyordu; sonra destekler, üretimden fazla malın döndüğü bir ticaret döngüsü yarattı → **alınan ham madde satılamaz** |
| ✔ 1.2 (5070528810292400202), 1.4 (5141475722342109095) | Satıcı daha ucuz olmalı; tutarsız kâr hesabı yolu her hafta artırıp azaltıyordu → **aynı fiyatlarla, farkla orantılı karar** |
| ✔ 1.9.3 (1803527891475413) | Bölgeler arası toplam, gerçek dış satışı aşabiliyordu → **her yol kaydedilir** |
| ✔ 1.13 (1830797770233209), 1.13.4 (1832065502811429) | Uzaklık taşıma talebini artırır; düğüm sayısı yerine yol uzunluğu. Bizdeki komşuluk adımı kaba bir yaklaşımdır |
| ✔ Manor Lords 0.8.117 (1847920302241640) | İhtiyaç için alınan mal yeniden satılıyordu |
| ✔ [Hallegatte, WPS6047](https://openknowledge.worldbank.org/bitstreams/96666995-f3db-50fc-8dec-461eedbacbb5/download) | Kayıp stok ≥120 günde $7,5 milyar, 90'da $11 milyar, 30'da model çöküyor. Stoğu 7 günde kapatmak sayısal kararsızlık, 90 günde kapatmak çöküş. **Günlük model; sayıları alınmadı** |
| ✔ [Pichler–Farmer](https://arxiv.org/pdf/2101.07818) | Rastgele ve öncelikli paylaşım ekonomiyi çökertiyor; orantılıda bile üretim %20'nin altında → orantılı paylaşım tek başına koruma değil |
| ● [Pichler vd.](https://arxiv.org/pdf/2102.09608) | Her girdiyi şart koşmak, biri bitince üretimi durdurur |
| ✔ [Goodwin–Piggott, 1999 taslağı](https://ageconsearch.umn.edu/record/21489/files/sp99go02.pdf) | Mısır ve soya fiyatları genelde 15 günde uyum sağlıyor; küçük farkta tepki yok |
| ● [Nagurney](https://supernet.isenberg.umass.edu/austria_lectures/fspesli.pdf) | Ticaret varsa satıcı fiyatı + taşıma = alıcı fiyatı |
| ● [Croson–Donohue](https://faculty.wharton.upenn.edu/wp-content/uploads/2012/04/%5B34%5D.pdf) | 44 oyuncu: yoldaki mal yeterince hesaba katılmıyor → alınan mal hemen stok sayılır |
| ● [Lee vd.](https://courses.ie.bilkent.edu.tr/ie102/wp-content/uploads/sites/12/2019/02/Lee-Padmanabhan-Whang-1997-MS.pdf) | Siparişe göre paylaştırmak şişirilmiş sipariş üretir; bizde sipariş hesaplanır, rakip ve oyuncu gelince yeniden bakılmalı |
| △ [Martin–Anderson](https://ideas.repec.org/p/wbk/wbrwps/5645.html), △ [Giordani vd.](https://www.wto.org/english/res_e/reser_e/ersd201208_e.htm), △ [Porteous](https://ideas.repec.org/a/eee/jfpoli/v71y2017icp17-26.html) | Satış yasağı krizi büyütebilir → yasak yok; ama yedek de yumuşak bir sınırdır |
| ● [BPM7 **taslağı**](https://www.imf.org/-/media/files/data/statistics/bmp7/final-chapters/draft-bpm7-chapter-10-v11c-goods-account.pdf) | Mal, sahibi değişince kaydedilir; taşıma ayrı tutulur |

**Seçim:** ajanlardan biri önce ham madde, diğeri önce gıda ticaretini önerdi. Ham
madde seçildi: yalnız üretici sattığı için mal dönüp dolaşamaz. Kıtlıkta sınırın
gıdanın değerinden gelmesi ve yol bekleme süresinin olmaması bizim çıkarımımızdır;
kaynaklarda yoktur. Ekonomi ajanının kaba modeli (`toy_v3.py`, `aee039381022…`) gıda
ticaretini, fiyatsız ve işçisiz dener: **gerçek kod için kanıt değildir**.

**Ulaşılamayanlar:** CEPR, Cardiff, MIT DSpace ve CESifo dosyaları engelliydi ya da
açılmadı; Exeter, UT Dallas ve Berkeley dosyaları alınamadı. Aynı adresler tekrar
denenmedi. İhracat yasağı makalelerinin yalnız IDEAS ve WTO'daki özetleri okundu.
Patrician, Railway Empire, Capitalism Lab ve Simutrans araştırılmadı.

# Rakip şirket araştırması (2026-11-30)

Yatırım ve karakter kaynakları `company-ai-plan.md` içindedir. Burada yalnız pazar
paylaşımı, giriş ve çıkış vardır. ✔ yazılan bölüm asıl metinde okundu, makalenin
tamamı okunmadı · △ yalnız arama sonucu.

| Kaynak | Ders |
|---|---|
| ✔ [Bresnahan–Reiss, 1991](https://www.its.caltech.edu/%7Emshum/gradio/papers/bresreiss_jpe.pdf), giriş ve s. 996 | Beş ya da daha az firmalı pazarda rekabet değişiminin neredeyse tamamı 2. ve 3. firmanın girişinde; 3–5 firmadan sonra yeni giriş az etkiliyor. Beş perakende ve hizmet sektörü → **bölge başına 2 tesisle başla** |
| ✔ [Dosi vd., OFCE 2014-19](https://www.ofce.sciences-po.fr/pdf/dtravail/WP2014-19.pdf), denklem 4–6 | Pay, fiyat ve karşılanmayan talebe bağlı göreli güçle yavaş değişir; giren firma ortalamadan küçüktür. Pay eski payla çarpıldığı için payı sıfır olan büyüyemez (çıkarım). Modelde batanın yerine hep yenisi gelir ve payı artan kâr payını artırır → **bu üçü alınmadı** |
| ✔ [Gourio–Rudanko](https://www.nber.org/papers/w17191.pdf), δn ayarı | Anketten yıllık süpermarket değiştirme oranı %10–25; model %15 kullanıyor. Yazarlar düzenli kanıtın az olduğunu söylüyor → **müşteriler yavaş seçer**. Bizdeki aylık %2, geçiş değil **yeniden seçimdir** |
| △ [Foster vd. özeti](https://www.philadelphiafed.org/the-economy/macroeconomics/the-value-of-loyal-customers) | Yeni işletmelerin yavaş büyümesi düşük verim ya da yüksek fiyatla açıklanmıyor; müşteri yavaş birikiyor |
| △ [Dunne vd., 1988](https://ideas.repec.org/a/rje/randje/v19y1988iwinterp495-515.html) | Yeni firma ile yeni tesis açan var olan firma ayrı giriş türleridir; büyüklük ve kapanma sayıları okunmadı |
| △ [Logit pazar payı](https://pubsonline.informs.org/doi/fpi/10.1287/mnsc.44.10.1396) | Çekicilik ağırlığıyla pazar payı; bizim 8. kuvvetimiz bu makaleden gelmez |
| ✔ [Capitalism Lab eğitim kılavuzu](https://www.capitalismlab.com/cap_lab_files/education/Capitalism_Lab_Educational_Use_Guide.pdf) (yalnız anahtar kelime taraması) | Pazar payı için fiyat savaşı anlatılıyor; taranan satırlarda satış paylaştırma formülü yok |

**Bizim seçimlerimiz (kaynaklarda yok, ölçülecek):** fiyatın 8. kuvveti, stok bitince
%10 geçiş, yeni tesisin %25 büyüklüğü, ortak ölçekle yatırım paylaştırma, eşit
teklifte bağımsız sahip ve karakter sayıları.

**Ulaşılamayan:** K+S 2008 çalışma metni indirilemedi; sitenin güvenlik sertifikası
doğrulanamadı, doğrulama kapatılmadı. Yerine aynı modelin başka bir makalesi okundu.

# D araştırması: firma kasası, işçi, çıkış ve batan tesis (2026-12-02)

İşaretler `company-ai-plan.md`'deki gibidir. ✔ ve ● yalnız adı geçen sayfalar içindir;
hiçbir makale baştan sona okunmadı. Araştırmayı bir ajan yaptı; sayılar burada
yeniden kontrol edilmedi.

| Kaynak | Bulgu | Bize etkisi |
|---|---|---|
| ✔ [Michaely–Roberts 2006](https://rodneywhitecenter.wharton.upenn.edu/wp-content/uploads/2014/04/0618.pdf), s. 4–6 | İngiltere'de hedef dağıtım oranı: sahibi az kişi olan özel şirket 0,29, dağınık özel 0,15, halka açık 0,20. Sahibi az olanlar kâr şokunu hemen dağıtır | Payın %50'si sahibine yüksek; kanıt %15–29 |
| ✔ [Bates–Kahle–Stulz](https://www.nber.org/system/files/working_papers/w12534/w12534.pdf), özet, s. 3 | ABD sanayisinde nakit/varlık 1980'de %10,5, 2004'te %24,0; ihtiyat güdüsü | Büyük şirket ölçüsü; bize doğrudan taşınmaz |
| ● [Opler vd. 1999](https://bpb-us-w2.wpmucdn.com/u.osu.edu/dist/0/30211/files/2016/05/Determinants_cash-holdings-1w4ptsv.pdf), s. 8–11 | Riskli nakit akışı daha çok nakit; fazla nakitteki büyük değişimin asıl nedeni faaliyet zararı | |
| ● [JPMorgan Chase Institute 2016](https://www.jpmorganchase.com/institute/all-topics/business-growth-and-entrepreneurship/report-cash-flows-balances-and-buffer-days) | Küçük işletmenin ortanca nakdi 27 günlük bütün gider; lokanta 16, perakende 19 gün; %25'i 13 günden az | Tesisin bir aylık maaşla yaşaması gerçekçi; 24 aylık maaş tavanı gerçeğin çok üstünde |
| ○ [Hamermesh 1988](https://www.nber.org/papers/w2572), ● [Weingarden 2017](https://www.federalreserve.gov/econres/feds/files/2017040pap.pdf) giriş | Küçük şokta kadro tutulur, büyük şokta tek seferde kesilir | Ayda %5'lik yavaş kesinti kanıtla desteklenmiyor |
| ○ [Fujita–Moscarini](https://www.nber.org/digest/mar14/recalls-unemployment), ○ [SF Fed 2020](https://www.frbsf.org/research-and-insights/publications/economic-letter/2020/11/temporary-layoffs-unemployment-pandemic) | İşsiz kalanların %40'ından fazlası eski işverenine döner; geçici çıkarma 6 aya kadar geri çağırma beklentisidir | Üretim durunca maaşı sürdürmek yerine geçici çıkarma |
| ✔ [Eckbo–Thorburn, ECGI 68/2005](https://www.ecgi.global/sites/default/files/2026-10/fin-068-2005_creditor_financing_and_overbidding_in_bankruptcy_auctions_th.pdf), s. 1–6 | İsveç'te açık birinci fiyat ihalesi; ortalama 2 ay; firmaların ~3/4'ü işler hâlde satılır; tasfiye tahmini taban olur | Kapalı ikinci fiyat (teklif gerçek değer olur) + hurda değeri tabanı |
| ○ [Bernard–Jensen](https://www.nber.org/papers/w9026), △ [222 kapanış](https://ideas.repec.org/a/eee/proeco/v168y2015icp197-210.html) | 5 yılda tesislerin %32'si kapanıyor; kapanıştan önceki 2 yılda satış ve kârlılık düşüyor | 24 ay zarar penceresi uygun |
| ✔ [Graham–Harvey 2002](https://people.duke.edu/~charvey/Research/Published_Papers/P76_How_do_CFOs.pdf), s. 10–12 | Finans yöneticilerinin %56,7'si geri ödeme süresini kullanıyor; eşik verilmiyor. △ küçük işletmelerde ortalama en kısa geri ödeme 2,81 yıl | 48 ay biraz uzun; kanıt zayıf |
| ○ Victoria 3 DD71, △ 1.3 yaması, △ DD119 | Özel yatırım temettünün %20'si; işgücü olmayan yere kurma hatası düzeltildi; şirket binalarının hiç küçülmemesi şikâyeti | İşçi kontrolü (kural 7) ve her sahip için kapanma kuralı gerekli |

**Ulaşılamayan:** Paradox forumu (500), resmî günlük 110/119 sayfaları (404), steamdb
(403), capitalismlab.com (zaman aşımı). Opler'in ortancası, LoPucki–Doherty sayıları ve
Lintner 1956 kontrol edilmedi.

# D2 araştırması: yeni bölgeye giriş (2026-12-02)

İşaretler yukarıdaki gibidir. Araştırmayı iki ajan yaptı; sayılar burada yeniden
kontrol edilmedi. ✔ yalnız adı geçen tablo ve sayfalar içindir.

| Kaynak | Bulgu | Bize etkisi |
|---|---|---|
| ✔ [Dunne–Roberts–Samuelson 1988](https://www.edegan.com/pdfs/Dunne%20Roberts%20Samuelson%20(1988)%20-%20Patterns%20of%20Firm%20Entry%20and%20Exit%20in%20US%20Manufacturing%20Industries.pdf), Tablo 3, 10, 11 | Var olan firmanın yeni tesisi, sektör ortalamasının ~%87'si (0,69–0,98); sıfırdan kurulan firma %23–31. Yeni tesislerin %50–54'ü ~5 yılda kapanıyor. Sektöre giriş, bölgeye değil | %25 yeni firma ölçüsü; firmanın yeni tesisi daha büyük |
| ✔ [Foster–Haltiwanger–Syverson 2016](https://econ.umd.edu/sites/www.econ.umd.edu/files/pubs/Economica_FHS_January_2016.pdf), Tablo 1, s. 95–96, 103–106 | Aynı fiyatta yeni tesis eskinin %41'ini satar (5–9 yaş %62, 10–14 yaş %68); çok tesisli firmanınki ~%64. Başlangıç talebi sermayeyle (esneklik 0,94) ve ana firmanın büyüklüğüyle artar; talep stoku yılda %19 aşınır | Bizim aylık %2 yeniden seçim (yılda ~%21,5) iyi ayarlı. **Müşteri tesis büyüklüğüne göre gelir**, bizde gelmiyor |
| ✔ [Foster–Haltiwanger–Syverson 2008](https://www.nber.org/papers/w11555.pdf), Tablo 4 metni | Yeni tesisler %5'ten fazla ucuz satar, kâr payı zamanla artar | "Maliyet + normal kâr" açılış fiyatı kanıta ters |
| ✔ [Holmes 2011](https://www.nber.org/system/files/working_papers/w13783/w13783.pdf), giriş ve model | Wal-Mart yeni mağazayı hep var olan ağının yanına açtı; yamyamlığı kabul etti | Firmanın yeri, tercihleri ayırır: komşu bölge |
| ● [Koeva 2000](https://ideas.repec.org/p/imf/imfwpa/2000-138.html) | Yeni tesis çoğu sektörde ~2 yılda kurulur; süre büyüklüğe az bağlı | 6 ay kısa |
| ○ Gilbert–Lieberman 1987, ○ Christensen–Caves 1997, ○ Mankiw–Whinston 1986 | Birinin yatırımı rakipleri bir süre caydırır; duyuru yarış da başlatabilir; benzer üründe serbest giriş fazla olur | Ortak ölçek gerçekte yok; duyurulan proje sonraki tahminlere girer |
| △ Ellickson 2007, △ Grocery Outlet (üçüncü kişi yazısı) | Süpermarketler pazar büyüklüğünden bağımsız 4–6 firmalı; yeni mağaza ~4 yılda olgunlaşır ve bedelini öder | Kanıt zayıf |
| ✔ [Victoria 3 DD71](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-71-autonomous-investment-in-1-2), △ 1.3 yaması | Yatırım yapay zekâsı sıradaki binaların fiyata etkisini sayar; 1.3'te altyapısız yere aşırı yapım azaltıldı; işçisiz yere yapım şikâyeti | Yapımdakiler ve işçi kontrolü şart |
| ✔ [OpenTTD SimpleAI](https://wiki.openttd.org/en/Community/AI/SimpleAI), △ forum | Aynı yapay zekâlar aynı iki kasabaya hat çekip sıfır kazandı; çözüm rastgelelik ve "%60'ı taşınıyorsa girme" | Aynı veriye bakan eşit firmalar aynı yere koşar |
| ✔ [Dosi vd. WP2014-19](https://www.ofce.sciences-po.fr/pdf/dtravail/WP2014-19.pdf) §2.2, ✔ [Caiani vd. 2016](https://business.columbia.edu/) §2–3 | Giren, ortalamanın %10–90'ı; giriş yalnız batanın yerine. Caiani "yoktan para" ile girişi eleştirir | Giriş parası firma kasasından çıkar (bizde öyle) |
| ● Halka arzda orantılı paylaştırma | Orantılı kesinti şişirilmiş istek doğurur | İstek büyüklüğü kuralla sabit olmalı |

**Ölçüm (kod, 10 senaryo × 8 an × 7 bölge, D1):** dolu bir iş yeri yalnız yapım
bedeliyle ~22 ayda, işe başlama yedeği ve ilk stokla ~50 ayda kendini öder. Müşteri
kuralı fiyata bakar, büyüklüğe bakmaz; eşit fiyatta her tesis uzun vadede eşit pay
alır. Bu yüzden küçük giren hızla dolar ve küçülmek geri ödemeyi kısaltır. Planlanan
kurallarla (%25, 6 ay, yedek+stok dahil, 36/60) giriş geri ödemesi 62–70 ay: **hiçbir
giriş olmaz**. Yalnız yapım bedeli sayılsa bile normal 40–44 ay > 36. Sakin
senaryolarda yedi bölgenin sayıları aynıdır: giriş açılırsa her yerde birden açılır.

**Ulaşılamayan:** lem.sssup.it (sertifika), CESifo (SSL), steamdb (403), Kingston
(DNS); Geroski, Mata–Portugal, Jia, Ellickson tam metinleri.
