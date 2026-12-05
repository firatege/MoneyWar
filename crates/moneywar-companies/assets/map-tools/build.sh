#!/usr/bin/env bash
# Natural Earth -> MoneyWar 7 bölge haritası. Kullanım: build.sh <ne_dizini> <çıktı_dizini>
set -euo pipefail
NE="$1"; OUT="$2"; HERE="$(cd "$(dirname "$0")" && pwd)"
MS="npx -y mapshaper@0.6.102"
PROJ="+proj=lcc +lat_1=36.5 +lat_2=41.5 +lat_0=39 +lon_0=35 +datum=WGS84"
BBOX="21,31,49.5,45.5"
mkdir -p "$OUT"
# 1) Türkiye illeri (81) + bölge ataması
python3 -I "$HERE/extract_tr.py" "$NE/admin1.geojson" "$OUT/tr_prov.geojson" > /dev/null
# 2) Komşu ülkeler, çerçeveye kırpılmış
$MS -i "$NE/admin0.geojson" \
  -filter 'ADM0_A3 != "TUR"' \
  -clip bbox=$BBOX -filter-fields NAME_TR,ADM0_A3 \
  -each 'ADM0_A3 = /Kıbrıs|Ağrotur|Dhekelia|Yeşil Hat/.test(NAME_TR) ? "CYP" : ADM0_A3' \
  -dissolve ADM0_A3 copy-fields=NAME_TR \
  -o "$OUT/neighbors.geojson" force
# 3) Hepsi tek çalıştırmada: izdüşüm, sadeleştirme, katmanlar, SVG
$MS -i "$OUT/tr_prov.geojson" "$OUT/neighbors.geojson" "$HERE/cities.geojson" combine-files \
  -proj "$PROJ" \
  -target tr_prov -join "$HERE/regions.csv" keys=iso_3166_2,iso string-fields=iso \
  -simplify 18% weighted keep-shapes target=tr_prov,neighbors \
  -filter-islands min-area=4km2 target=tr_prov \
  -target tr_prov -dissolve region + name=regions \
  -target tr_prov -innerlines + name=prov_lines \
  -target regions -innerlines + name=region_lines \
  -target regions -dissolve + name=outline \
  -target regions -points inner + name=labels \
  -rectangle source=outline offset=3%,5%,3%,4% name=frame \
  -clip frame target=neighbors \
  -target neighbors -filter-islands min-area=4km2 \
  -style r=2 target=cities,labels \
  -o "$OUT/raw.svg" format=svg target=neighbors,regions,prov_lines,region_lines,outline,cities,labels id-field=region svg-data=region,name,NAME_TR precision=0.1 width=1000 margin=0 fit-extent=frame
python3 -I "$HERE/clean_svg.py" "$OUT/raw.svg" "$OUT/turkiye-bolgeler.svg"
ls -la "$OUT"
