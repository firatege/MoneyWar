"""D ve E için dondurulmuş dünyalar.

Dünya = senaryo + bölge başına çocuk/yaşlı kaydırması. 44–46 tohumlarının 600
kaydırması kullanılmaz. Eski firma–bölge kayması (`shift`, 1–3) 2026-12-04'te
silindi: oyun onu okumuyordu. Rastgele dizi bozulmasın diye sayı hâlâ çekilir.

    python3 -I make.py dev    -> dev.json yazar (40 dünya)
    python3 -I make.py test   -> yalnız SHA-256 basar; dosya son ölçümde üretilir
"""

import hashlib
import json
import random
import sys

SCENARIOS = ["aging", "away", "baseline", "craft", "crisis", "growing",
             "migration", "mixed", "price_crisis", "together"]
PER_SCENARIO = 4


def used():
    seen = set()
    for seed, count in ((44, 200), (45, 400)):
        rng = random.Random(seed)
        while len(seen) < count:
            delta = tuple(rng.randint(-2, 2) for _ in range(7))
            if any(delta):
                seen.add(delta)
    rng, taken = random.Random(46), 0
    while taken < 200:
        delta = tuple(rng.randint(-2, 2) for _ in range(7))
        if delta in seen or not any(delta):
            continue
        seen.add(delta)
        taken += 1
    return seen


def worlds(seed, seen):
    rng, out = random.Random(seed), []
    for name in SCENARIOS:
        for _ in range(PER_SCENARIO):
            while True:
                delta = tuple(rng.randint(-2, 2) for _ in range(7))
                if any(delta) and delta not in seen:
                    break
            seen.add(delta)
            # Eski firma–bölge kayması: alan silindi (kullanılmıyordu), ama sayı
            # yine çekilir ki sonraki dünyaların kaydırmaları değişmesin.
            rng.randint(1, 3)
            out.append({"scenario": name, "children": list(delta)})
    return out


def main():
    seen = used()
    dev = worlds(47, seen)
    test = worlds(48, seen)
    text = {"dev": json.dumps(dev, indent=1), "test": json.dumps(test, indent=1)}
    kind = sys.argv[1]
    if kind == "dev":
        with open("dev.json", "w", encoding="utf-8") as f:
            f.write(text["dev"] + "\n")
    elif kind == "test-write":
        with open("test.json", "w", encoding="utf-8") as f:
            f.write(text["test"] + "\n")
    print(kind, hashlib.sha256(text[kind.split("-")[0]].encode()).hexdigest())


main()
