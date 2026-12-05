# Bölge haritasının üretimi

`../turkiye-bolgeler.svg` bu araçlarla üretildi. Sayfa (`/sirketler/harita.html`) onu
`include_str!` ile gömer; harita yeniden üretilmedikçe bu klasör kullanılmaz.

## Kaynak ve lisans

- Natural Earth, 1:10m, il sınırları (admin-1) ve ülkeler (admin-0), sürüm 5.2.0-pre:
  - `https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_1_states_provinces.geojson` (40,7 MB)
  - `https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_0_countries.geojson` (13,3 MB)
- Lisans: **kamu malı** (public domain). Atıf zorunlu değil; sayfada yine de kaynak satırı var.
- İndirilen veri repoya girmez.
- Bölgeler il sınırlarından birleştirildi (`regions.csv`, 81 il, il bazlı yaygın atama).
  Gerçekte bazı iller iki bölgeye bölünür.

## Gerekenler

`python3` (yalnız standart kütüphane), `node` + `npx` (mapshaper 0.6.102 npm'den iner).

## Komutlar

```sh
# 1) Veriyi indir: güvenilmeyen veri, kendi boş klasörüne
mkdir -p /tmp/ne && cd /tmp/ne
curl -L -o admin1.geojson https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_1_states_provinces.geojson
curl -L -o admin0.geojson https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_0_countries.geojson

# 2) Üret (repo kökünden) ve kopyala
crates/moneywar-companies/assets/map-tools/build.sh /tmp/ne /tmp/map-out
cp /tmp/map-out/turkiye-bolgeler.svg crates/moneywar-companies/assets/
```

## Dosyalar

- `build.sh`: bütün adımlar (Lambert konik izdüşüm, sadeleştirme %18, katmanlar, SVG).
- `extract_tr.py`: dünya dosyasından Türkiye'nin 81 ilini ayırır.
- `regions.csv`: il kodu (`TR-01` … `TR-81`) → oyundaki bölge kimliği (`country.json` ile aynı).
- `cities.geojson`: haritadaki 14 büyük şehir (elle yazıldı).
- `clean_svg.py`: mapshaper çıktısını sınıflı, renksiz SVG'ye çevirir; her bölge
  `<a href="#bolge-<kimlik>" data-region="<kimlik>">` içinde. Deniz, komşu adları ve etiket
  kaydırmaları bu dosyada elle ayarlı.

Ayrıntı: `docs/map-plan.md`, 3. bölüm.
