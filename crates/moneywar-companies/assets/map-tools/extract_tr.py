import json, sys
src, dst = sys.argv[1], sys.argv[2]
d = json.load(open(src, encoding="utf-8"))
feats = [f for f in d["features"] if f["properties"].get("adm0_a3") == "TUR"]
keep = ("name_tr", "iso_3166_2")
out = {"type": "FeatureCollection", "features": [
    {"type": "Feature", "properties": {k: f["properties"].get(k) for k in keep}, "geometry": f["geometry"]} for f in feats]}
json.dump(out, open(dst, "w", encoding="utf-8"), ensure_ascii=False)
for f in sorted(out["features"], key=lambda f: f["properties"]["iso_3166_2"]):
    p = f["properties"]; print(p["iso_3166_2"], p.get("name_tr"))
print(len(feats))
