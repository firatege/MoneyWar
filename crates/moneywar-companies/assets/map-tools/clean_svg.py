"""mapshaper'ın ham SVG'sini sayfaya gömülecek temiz bir SVG'ye çevirir.

Kullanım: python3 -I clean_svg.py <raw.svg> <out.svg>

Çıktı yalnız geometri ve sınıflar taşır; renkler sayfanın CSS'inden gelir.
Bölge şekilleri <a href="#bolge-<id>"> içinde: betik olmadan da tıklanır ve
klavyeyle odaklanır.
"""
import re
import sys

REGIONS = {
    "marmara": "Marmara",
    "ege": "Ege",
    "akdeniz": "Akdeniz",
    "ic_anadolu": "İç Anadolu",
    "karadeniz": "Karadeniz",
    "dogu_anadolu": "Doğu Anadolu",
    "guneydogu_anadolu": "Güneydoğu Anadolu",
}
# Oyundaki sıra (Region::ALL): Marmara, Ege, Akdeniz, İç Anadolu, Karadeniz, Doğu, Güneydoğu.
ORDER = list(REGIONS)
# Dar ekranda (375 px) gösterilen kısa adlar.
SHORT = {
    "marmara": "Marmara",
    "ege": "Ege",
    "akdeniz": "Akdeniz",
    "ic_anadolu": "İç An.",
    "karadeniz": "Karadeniz",
    "dogu_anadolu": "Doğu",
    "guneydogu_anadolu": "G.doğu",
}

# Etiket konumu: mapshaper'ın iç noktası + elle kaydırma (dx, dy).
LABEL_NUDGE = {
    "marmara": (20, 6),
    "ege": (10, 0),
    "akdeniz": (-60, 8),
    "ic_anadolu": (10, -10),
    "karadeniz": (0, 4),
    "dogu_anadolu": (0, 0),
    "guneydogu_anadolu": (0, 0),
}
# Deniz ve komşu adları: elle yerleştirildi (viewBox 1000 genişlik).
SEAS = [
    ("Karadeniz", 600, 36, ""),
    ("Akdeniz", 330, 432, ""),
    ("Ege Denizi", 26, 372, ' transform="rotate(-90 26 372)"'),
]
NEIGHBOURS = [
    ("Bulgaristan", 6, 16, ""),
    ("Gürcistan", 905, 60, ""),
    ("Ermenistan", 996, 132, ' text-anchor="end"'),
    ("İran", 996, 300, ' text-anchor="end"'),
    ("Suriye", 640, 432, ""),
]


def layer(svg: str, name: str) -> str:
    m = re.search(r'<g id="%s"[^>]*>(.*?)</g>\n(?=<g id=|</svg>)' % name, svg, re.S)
    if not m:
        raise SystemExit("katman yok: " + name)
    return m.group(1)


def paths(block: str):
    for m in re.finditer(r'<path d="([^"]+)"([^>]*)/>', block):
        yield m.group(1), m.group(2)


def attr(rest: str, key: str):
    m = re.search(r'%s="([^"]*)"' % key, rest)
    return m.group(1) if m else None


def tidy(d: str) -> str:
    """mapshaper 'M x y x y …' yazar; '.0' ve fazla boşluk atılır."""
    d = re.sub(r"(\d)\.0\b", r"\1", d)
    d = re.sub(r" ?([MZ]) ?", r"\1", d)
    return d


def main() -> None:
    raw = open(sys.argv[1], encoding="utf-8").read()
    view = re.search(r'viewBox="([^"]+)"', raw).group(1)
    w, h = view.split()[2:]

    regions = {}
    for d, rest in paths(layer(raw, "regions")):
        key = attr(rest, "data-region")
        if key not in REGIONS:
            raise SystemExit("bilinmeyen bölge: %r" % key)
        regions[key] = tidy(d)
    if set(regions) != set(REGIONS):
        raise SystemExit("eksik bölge: %s" % (set(REGIONS) - set(regions)))

    land = " ".join(tidy(d) for d, _ in paths(layer(raw, "neighbors")))
    prov = "".join(tidy(d) for d, _ in paths(layer(raw, "prov_lines")))
    borders = "".join(tidy(d) for d, _ in paths(layer(raw, "region_lines")))
    coast = "".join(tidy(d) for d, _ in paths(layer(raw, "outline")))

    cities = []
    for m in re.finditer(r'<circle cx="([\d.]+)" cy="([\d.]+)"[^>]*data-name="([^"]+)"', layer(raw, "cities")):
        cities.append((float(m.group(1)), float(m.group(2)), m.group(3)))

    anchors = {}
    for m in re.finditer(r'<circle cx="([\d.]+)" cy="([\d.]+)"[^>]*data-region="([^"]+)"', layer(raw, "labels")):
        dx, dy = LABEL_NUDGE[m.group(3)]
        anchors[m.group(3)] = (round(float(m.group(1)) + dx, 1), round(float(m.group(2)) + dy, 1))

    out = []
    a = out.append
    a('<svg xmlns="http://www.w3.org/2000/svg" class="atlas" viewBox="0 0 %s %s" '
      'role="group" aria-labelledby="atlas-title">' % (w, h))
    a('<title id="atlas-title">Türkiye’nin yedi coğrafi bölgesi</title>')
    a('<defs><pattern id="sea-hatch" width="7" height="7" patternUnits="userSpaceOnUse" '
      'patternTransform="rotate(-28)"><line x1="0" y1="0" x2="7" y2="0" class="hatch"/></pattern></defs>')
    a('<rect class="sea" width="%s" height="%s"/>' % (w, h))
    a('<rect class="sea-lines" width="%s" height="%s"/>' % (w, h))
    a('<path class="coast-glow" d="%s"/>' % coast)
    a('<path class="neighbour" fill-rule="evenodd" d="%s"/>' % land)
    a('<g class="regions">')
    for key in ORDER:
        a('<a href="#bolge-%s" class="region" data-region="%s" aria-label="%s">'
          '<path d="%s"/></a>' % (key, key, REGIONS[key], regions[key]))
    a('</g>')
    a('<path class="province-lines" d="%s"/>' % prov)
    a('<path class="region-lines" d="%s"/>' % borders)
    a('<path class="coast" d="%s"/>' % coast)
    a('<g class="seas" aria-hidden="true">')
    for name, x, y, extra in SEAS:
        a('<text x="%s" y="%s"%s>%s</text>' % (x, y, extra, name))
    a('</g><g class="neighbours" aria-hidden="true">')
    for name, x, y, extra in NEIGHBOURS:
        a('<text x="%s" y="%s"%s>%s</text>' % (x, y, extra, name))
    a('</g><g class="cities" aria-hidden="true">')
    for x, y, name in cities:
        cls = ' class="capital"' if name == "Ankara" else ""
        a('<g%s><circle cx="%g" cy="%g" r="2.6"/><text x="%g" y="%g">%s</text></g>'
          % (cls, x, y, x + 5, y - 4, name))
    a('</g><g class="labels" aria-hidden="true">')
    for key in ORDER:
        x, y = anchors[key]
        a('<text x="%s" y="%s" data-region="%s"><tspan class="full">%s</tspan>'
          '<tspan class="short">%s</tspan></text>' % (x, y, key, REGIONS[key], SHORT[key]))
    a('</g></svg>')
    open(sys.argv[2], "w", encoding="utf-8").write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
