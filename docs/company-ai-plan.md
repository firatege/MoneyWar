# Şirket yapay zekâsı (araştırma ve plan, 2026-11-30)

**Durum: yalnız plan, kod yok.** Yatırım ve karakter katmanları rakip şirketlerle
birlikte, ayrı onayla yapılır. Günlük kuralların kaynakları `company-research.md`,
kuralları `company-plan.md` içindedir. Oyunlardan yalnız genel mekanik alınır.

İlkeler: deterministik, tam sayı, rastgelelik yok, 1 adım = 1 ay. Oyun çalışırken
LLM ya da öğrenen model yok. Her kararın nedeni bir cümleyle gösterilir. Oyuncunun
şirketi **aynı sistemle** çalışır; oyuncu hedef, risk ve bütçe seçer.

## Araştırma ilk fikri nasıl değiştirdi?

İlk fikir: günlük kurallar → kâr, risk ve paraya göre puanlanan yatırım → puan
ağırlıklarını değiştiren karakter. Araştırma bunu yalnız kısmen destekledi:

1. **Tek tek mantıklı kararlar birlikte zarar verebilir.** Aşağıdaki ✔ Sterman
   modelinde, yavaş pazarda iki saldırgan şirket, kapasite gecikmeliyse 7,0'şer
   milyar $ **kaybeder**, anında ayarlanıyorsa 3,2'şer **kazanır**. Bizde yapım 6 ay
   sürer. Ama yavaş pazarda, temkinli bir rakibe karşı saldırmak yine kazandırır:
   4,8 (ikisi de temkinliyse 3,5). Bu yüzden yalnız
   şirketlerin temkinli davranmasına güvenilmez.
2. **Para bir puan değil, kesin sınırdır.** Yüksek kâr puanı, maaşa yetmeyen
   kasayı telafi edemez.
3. **Yalnız ağırlık, karakter yaratmaz.** Tek uygun seçenek varsa ağırlıklar
   kararı değiştirmez (çıkarım).
4. **Daha akıllı görünen yöntem daha iyi olmayabilir.** Eski oyunda beyin
   etkilerini kapatan şirketler aynı dünyada yaklaşık %9 daha iyiydi. Dosi
   modelinde karmaşık öğrenme de krizleri artırdı.

## Katmanlar

### 1. Günlük işler (büyük ölçüde hazır)

İşçi, üretim, stok, fiyat ve kâr payı kuralları; maaş kuralı `company-plan.md`'ye
eklenecek. Şimdiki %5'lik büyüme ve küçülme, 2. katman gelince **oraya taşınır**.
Yoksa iki sistem aynı ihtiyaca ayrı ayrı yatırım yapar.

### 2. Yatırım

- **Ne zaman:** kapasite yetmez, sonuç hedefin altında kalır ya da para birikirse
  ve durum 3 ay sürerse. Proje bitince 6 ay beklenir.
- **Seçenekler:** bekle, büyüt, yeni bölge ya da iş, satın al, küçül ya da çık.
- **Önce kesin sınırlar:** bütçe, maaş yedeği, işçi, girdi, süren proje.
- **Sonra tek ölçü:** şirketin **bütününe** ek kazanç. Kendi tesisinden çalınan
  satış, yapım süresi, çıkış değeri ve rakiplerin **yapımdaki** kapasitesi
  hesaba girer. Seçenek hem normal hem kötü durumda sınanır; aynı risk iki kez
  cezalandırılmaz. Geri ödeme sınırı için 24/48/72 ay denenir.
- **Sıralama:** net kazanç / maliyet, tam sayı çapraz çarpımla.
- **Giriş ve çıkış eşikleri farklıdır;** yoksa gir–çık döngüsü oluşur.
- **Süren proje:** harcanmış para devam nedeni değildir; bundan sonraki kazanç
  karşılaştırılır. Nakit krizinde bekleme kuralı uygulanmaz.
- **Satın alma:** yeni kapasite yaratmaz. Alıcının tavanı, ek kazanç ile aynı
  tesisi kurma maliyetinin küçüğü; satıcının tabanı, devam ve tasfiye
  değerlerinin büyüğüdür. Pazar payı sınırı ayrıca gerekir.

### 3. Karakter = eşik + sınır + tercih

Gizli bonus yoktur. Dört ayar vardır: **sabır** (geri ödeme süresi), **güvenlik**
(yedek, kötü durum), **odak** (bildiği ya da yeni alan) ve **yol** (kur ya da satın
al). İlk karakterler: Temkinli, Büyümeci, Uzman, Fırsatçı. Oyuncunun hedefi ve
riski de aynı ayarlara çevrilir; bütçesi asla aşılmaz.

### Açıklama

Cümle, kararı gerçekten belirleyen koşuldan üretilir: "Ege'ye girmedik; yapımdaki
iki tesis bitince geri ödeme 48 ay sınırını aşıyor."

## Herkes aynı yere gitmesin

1. Herkes aynı ay başı verisine ve rakiplerin süren yapımlarına bakar.
2. Yatırım alanı; talep, yapımdaki kapasite, işçi ve yatırımdan sonraki fiyatla
   hesaplanır. **Var olan şirketlerin kârını korumak için daraltılmaz;** yoksa kural
   gizli bir kartele dönüşür.
3. İstekler toplamı aşarsa, parası hazır ve doğrulanmış miktara göre orantılı
   küçültülür. Fazla istemek pay kazandırmaz.
4. Herkes küçülen payını, onaylanan toplam kapasiteyle bir kez daha kontrol eder.
   Vazgeçilen pay ve küsurat o ay dağıtılmaz.
5. Tam eşitlikte pay eşit bölünür ya da beklenir. Liste sırası, ID ve ID'ye göre ay
   kaydırma kullanılmaz.

**Mantıksal sınır:** her şeyi aynı olan iki şirkete, rastgelelik ve ID olmadan
farklı karar verdirilemez. Fark; kasa, yer, geçmiş ya da karakterden gelmelidir.
Beklemenin kilitlenmeye dönüşmesi ayrıca test edilir. Bu paylaştırma yöntemini
doğrudan sınayan bir kaynak bulunamadı; **bizim testlerimiz şarttır**.

## Seçilmeyenler

| Yöntem | Neden |
|---|---|
| Yalnız puanlama | Birlikte fazla yatırımı önlemez; yakın puanlar karar salınımı yaratabilir |
| Davranış ağacı, GOAP | Sıralı işlere uygun; burada asıl sorun yatırımın değerini tahmin etmek (çıkarım) |
| MCTS | Standart hali rastgele dener; maliyet ve açıklama zor. **Zayıf olduğu için değil:** bir oyunda en iyi puanlı/davranış ağaçlı AI'a karşı %73 kazandı, %15 berabere kaldı. Oyun dışında kıyas olabilir |
| Öğrenen AI | Kurallar değişiyor, yeniden eğitim ve açıklama zor; açıkları sömürebilir |
| LLM | Yavaş ve masraflı, tekrarı ve hata ayıklaması zor. İleride yalnız haber metni için düşünülebilir |
| Yalnız son ayın en kârlısı | Geç kalmış sinyali izler; **kontrol grubu** olarak kullanılır |

## Sınırlar (ölçümden önce; hepsi oyun değeri)

Kod başlamadan 40 geliştirme ve **hiç bakılmayacak 40 test dünyası** dondurulur. Bir
dünya **bir** gözlemdir. A0 = şimdiki kurallar, A1 = son dönemin en kârlısı + kasa
koşulu, N = yeni sistem. Dünyalar eşleştirilir, N her başlangıç yerinde denenir.
500 ay; N kullananların oranı: 0, tek şirket, %50, %100.

1. **Doğruluk:** 1.200 ayda hesap hatası 0. ID ve liste sırası karışınca
   eşleşen şirketlerin sonuçları birebir aynı.
2. **Sahibine fayda:** tek şirket A0 → N olunca dünyaların ≥%70'inde daha iyi,
   ortanca ≥+%5, en kötü %10'luk sınır ≥−%5. A1'e göre ortanca fark ≥0; iflas iki
   kontrolden de fazla değil. Ölçü: kâr payı + kasa + tasfiye değeri − borç −
   sahibin koyduğu para. Defter değeri kullanılmaz (kandırılabilir).
3. **Halk:** herkes N iken A0 ve A1'e göre, dünyaların ≥%95'inde her bölgede ve en
   yoksul grupta refah, işsizlik ve temel ihtiyaçlar en çok 1 puan, hiçbir dünyada
   3 puandan fazla kötüleşmez. Ortanca refah düşmez.
4. **Yatırım dengesi:** yeni şok yoksa projelerin ≥%90'ı bitişten 24 ay sonra ≥%80
   dolu. Kârlı, parası hazır ve yapılabilir alanların ≤%5'i 36 aydan uzun boş
   kalır. Eşit şirket ve bölgelerde kilitlenme 0. **Yapımdaki kapasiteyi yok saymak bu
   sınırı bozmalıdır;** bozmazsa test zayıftır.
5. **Kararlılık:** projelerin ≤%2'si 24 ayda tersine döner (≥%20 şok ve nakit krizi
   ayrı yazılır); 12 ayda geri satış 0. Son 120 aydaki kapasite/talep dalgası
   61–180. aylardan en çok 10 puan geniş.
6. **Karakter:** ilk 120 ayın davranışından (para, yer ve ID gizli) kör
   sınıflandırma ≥%70, her karakterde ≥%50 (şans %25). Karakter değişince
   dünyaların ≥%80'inde önceden yazılan yönde değişim. Hiçbir karakter
   birinciliklerin >%40'ını ya da <%10'unu almaz.
7. **Açıklama:** kararların %100'ü kayıttan yeniden üretilir. 1.000 kararda (azsa
   hepsinde) yazan nedenler giderilince ≥%95'inde karar değişir.
8. **Hız:** 40 şirket × 7 bölge × 10 iş, 1.200 ay: önceden seçilen bilgisayarda ek
   süre ≤2 sn.

**Kapatma testleri:** yapımdaki kapasite, paylaştırma, kötü durum, giriş–çıkış
farkı, karakter ve satın alma tek tek kapatılır. İşe yaradığı gösterilemeyen parça
oyuna girmez. Herkes N iken bir şirketin A1'e ya da saldırgan ayara geçmesi de
denenir.

## Ne zaman yapılır?

1. Maaş rekabeti (1. katman)
2. Ham madde ve bölgeler arası ticaret: seçilecek gerçek farklar oluşur
3. Rakipler: önce paylaştırma ve A0/A1 kontrolleri, sonra yatırım, en son karakter
4. Oyuncunun şirketi: aynı sistem + hedef, risk ve bütçe

## Kaynaklar

✔ bu projede ilgili sayı ya da özet asıl metinde kontrol edildi · ● araştırma ajanı
ilgili bölümü okudu · ○ ajan yalnız araç özeti ya da makale özeti gördü · △ yalnız
arama sonucu. **Hiçbiri baştan sona okunmadı.**

| Kaynak | Ders |
|---|---|
| ✔ [Sterman vd.](https://web.mit.edu/jsterman/www/StermanHendersonetalR2-061015.pdf), Tablo 1–2 | Gecikmeli kapasitede saldırganlık; yukarıda. Hızlı pazarda iki taraf için de temkinli olmak daha iyi |
| ✔ [Dosi vd.](https://www.nber.org/system/files/working_papers/w26922/w26922.pdf), Tablo 4 | Basit ve karmaşık (RLS) beklenti birlikteyken işsizlik, **en basit beklentiye göre** 4,55 katı, kriz 1,62 katı |
| ✔ [Roelofs, MCTS](http://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter28_Pitfalls_and_Solutions_When_Using_Monte_Carlo_Tree_Search_for_Strategy_and_Tactical_Games.pdf) | Berlin oyununda %73 galibiyet, %15 beraberlik |
| ✔ [Danková–Servátka](https://mpra.ub.uni-muenchen.de/87147/1/MPRA_paper_87147.pdf), özet | Aşırı güvenin fazla girişe yol açtığı bulgusu **kısmen** tekrarlandı; koşula duyarlı. Tasarım buna dayanmaz |
| ● [Arango–Moxnes](https://proceedings.systemdynamics.org/2007/proceed/papers/ARANG279.pdf) | Beş üreticili deneyde dış şoksuz dalga; yapımdaki kapasite gözden kaçıyor |
| ● [Lewis](http://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter13_Choosing_Effective_Utility-Based_Considerations.pdf), [Graham](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter09_An_Introduction_to_Utility_Theory.pdf) | Puanlama: kesin engeller; karara bağlılık bonusu salınımı yok etmez, kaydırır |
| ● [Jagannathan vd.](https://www.nber.org/papers/w16770.pdf) | Ankette ortalama reel getiri eşiği %12,3; geri ödeme süresine doğrudan çevrilemez |
| ● [McDonald](https://www.kellogg.northwestern.edu/faculty/mcdonald/htm/realopt.pdf), ○ [Dixit](https://ideas.repec.org/a/ucp/jpolec/v97y1989i3p620-38.html) | Beklemenin değeri; giriş ve çıkış eşikleri arasında boşluk |
| ● [Caiani vd.](https://business.columbia.edu/sites/default/files-efs/imce-uploads/Joseph_Stiglitz/Agent%20based-stock%20flow.pdf) §3.1.4 | Kapasite, kâr oranı ve doluluğa göre büyür; yer ya da iş **seçmez** |
| ● Victoria 3 Steam notları (appid 529340; 1.9.6 gid 1803527891960755, 1.9.7 gid 1805431065337938, 1.12.2 gid 1819386365090105), ○ [DD71](https://paradoxinteractive.com/games/victoria-3/news/dev-diary-71-autonomous-investment-in-1-2) | Ek seviye yerine bütün kârın hesabı; aynı yere aynı bina; hatanın sonra tekrar çıkması |
| ● Stellaris Steam notları (appid 281990; DD432 gid 1843481262691857, DD424 gid 1835236783559987) | Tek kaynağa yığılma ve planda takılma |
| ● [OpenTTD AI tezi](https://www2.imm.dtu.dk/pubdb/edoc/imm6091.pdf) | Şirket değeri ölçütü sömürülebilir (ikincil kaynak) |
| ○ [NoNoCAB](https://github.com/Wormnest/nonocab), [Capitalism Lab ayarları](https://www.capitalismlab.com/cap_lab_files/scripts/sample_script_competitors.txt), [Anno 1800](http://www.anno-union.com/turing-tested-asimov-proofed/) | Kâr tahmini; yayılma, fiyat ve odak ayarları; karaktere göre ekonomi. Karar kodları okunmadı |
| ○ [Offworld röportajı](https://www.gamewatcher.com/interviews/offworld-trading-company-interview/12129), [görünür kişilik](https://gamedeveloper.com/design/maximizing-the-impact-of-procedural-personalities) | Karakter, davranıştan tanınmalı (geliştirici görüşü) |
| ○ [Hedefin altı/üstü meta-analizi](https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2023.1166185/full) (~%56'sı) | Yalnız kötü sonuca tepki zayıf bir açıklama |
| ● [Orkin, GOAP](https://pages.cs.wisc.edu/~dyer/cs540/handouts/gdc2006_orkin_jeff_fear.pdf), △ [AI üretimi görüşmeleri](https://arxiv.org/pdf/2009.00541) | Planlama; öğrenen AI'da kontrol ve yeniden eğitim sorunu |
| ○ [Eşleştirilmiş deney](https://arxiv.org/abs/2512.24145v3), △ [simülasyonla oyun analizi](https://arxiv.org/abs/2403.04018) | Aynı dünyada karşılaştırma ve strateji değiştirme testi |

**Zayıf yanlar:** kapalı oyunların formülleri görünmüyor; yama notu çözümün
kalıcılığını kanıtlamaz. Sterman ve Arango–Moxnes başka sektörleri inceler,
sayıları bize taşınmaz. Simon, Cyert–March ve Nelson–Winter'ın asıl eserleri
okunmadı. EU ve Patrician için yeterli kaynak bulunamadı; Dixit'in tam metni ve AIIDE
kişilik makalesi açılamadı.
