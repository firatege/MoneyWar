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
- **Maaş:** kaynaklar farklı → ilk adımda **senaryo maaşı**. Böylece işe alımdaki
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
