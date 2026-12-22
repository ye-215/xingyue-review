#!/usr/bin/env python3
"""S2 扩大抽样：分层随机抽取书源 -> 低强度可达性预检 -> 生成 harness 候选清单。"""
import argparse, concurrent.futures as cf, json, random, re, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import precheck as P

BAD_NAME = re.compile(r"成人|色情|情色|AV|里番|禁漫|本子|porn|18禁|福利", re.I)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--classified", default="corpus/work/classified.json")
    ap.add_argument("--unique", default="corpus/private/unique.json")
    ap.add_argument("--out-dir", default="corpus/reports/s2-expanded")
    ap.add_argument("--seed", type=int, default=20261222)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--sizes", default="STATIC:40,JS:40,ENCODING:25,JSON:5,LOGIN:10")
    a = ap.parse_args()
    out = Path(a.out_dir); out.mkdir(parents=True, exist_ok=True)
    sizes = {k: int(v) for k, v in (x.split(":") for x in a.sizes.split(","))}
    cls = json.load(open(a.classified, encoding="utf-8"))
    raw_by_url = {}
    for rec in json.load(open(a.unique, encoding="utf-8")):
        raw_by_url.setdefault((rec.get("bookSourceUrl") or "").strip(), rec)
    rng = random.Random(a.seed)
    sample = []
    for st in ["STATIC", "JS", "ENCODING", "JSON", "LOGIN"]:
        pool = []
        seen = set()
        for s in cls["sources"]:
            if s["stratum"] != st: continue
            rec = raw_by_url.get(s["url"].strip())
            if not rec: continue
            u = (rec.get("bookSourceUrl") or "").strip()
            if not u.startswith("http") or u in seen: continue
            if (rec.get("bookSourceType") or 0) != 0: continue
            if not (rec.get("searchUrl") or "").strip() and not (rec.get("exploreUrl") or "").strip(): continue
            nm = (rec.get("bookSourceName") or "") + " " + (s.get("name") or "")
            if BAD_NAME.search(nm): continue
            seen.add(u)
            pool.append((s, rec))
        rng.shuffle(pool)
        chosen = pool[:sizes.get(st, 0)]
        print(f"[sample] {st}: pool={len(pool)} chosen={len(chosen)}", file=sys.stderr)
        sample += [{"src": s, "raw": rec} for s, rec in chosen]
    t0 = time.time()
    results = []
    with cf.ThreadPoolExecutor(max_workers=a.workers) as ex:
        futs = {ex.submit(P.precheck_source, it["src"], it["raw"]): it for it in sample}
        for fu in cf.as_completed(futs):
            it = futs[fu]
            try:
                r = fu.result()
            except Exception as e:
                r = {"id": it["src"]["id"], "name": it["src"].get("name"), "url": it["src"]["url"],
                     "stratum": it["src"]["stratum"], "result": "ERROR", "error": repr(e)}
            results.append(r)
    order = {r["id"]: i for i, r in enumerate([x["src"] for x in sample])}
    results.sort(key=lambda r: order.get(r["id"], 0))
    json.dump(results, open(out / "precheck.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    cands = []
    for r in results:
        if r.get("result") in ("OK", "HOME_ONLY"):
            cands.append({"id": r["id"], "name": r.get("name") or r["id"], "url": r["url"],
                          "stratum": r["stratum"], "result": r["result"], "via": r.get("via")})
    json.dump({"generated_at": time.strftime("%Y-%m-%d %H:%M:%S"), "seed": a.seed,
               "sizes": sizes, "primary": cands}, open(out / "candidates.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    from collections import Counter
    print(f"[done] prechecked={len(results)} reachable={len(cands)} in {time.time()-t0:.0f}s", file=sys.stderr)
    print("by stratum:", dict(Counter(r["stratum"] for r in results)), file=sys.stderr)
    print("results:", dict(Counter(r.get("result") for r in results)), file=sys.stderr)
    print("candidates by stratum:", dict(Counter(c["stratum"] for c in cands)), file=sys.stderr)

if __name__ == "__main__":
    main()
