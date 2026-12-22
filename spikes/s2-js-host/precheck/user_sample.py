#!/usr/bin/env python3
"""对用户提供的 bookSource.json 全量做低强度预检，生成 harness 候选清单。"""
import argparse, concurrent.futures as cf, json, re, sys, time
from collections import Counter
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import precheck as P

BAD = re.compile(r"R18|成人|18禁|色情|情色|AV|里番|禁漫|porn", re.I)

def rough_stratum(s):
    txt = json.dumps({k: s.get(k) for k in ("ruleSearch", "ruleBookInfo", "ruleToc", "ruleContent", "searchUrl", "exploreUrl")}, ensure_ascii=False)
    if "@js:" in txt or "<js>" in txt:
        return "JS"
    if any(str((s.get(k) or {})).lower().find("gbk") >= 0 or "gb2312" in str(s.get(k) or "").lower() for k in ("searchUrl",)):
        return "ENCODING"
    return "STATIC"

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--input", required=True)
    ap.add_argument("--out-dir", default="corpus/reports/s2-user")
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--exclude", default="", help="已有预检结果 JSON，跳过其中 id")
    ap.add_argument("--fast", action="store_true")
    a = ap.parse_args()
    out = Path(a.out_dir); out.mkdir(parents=True, exist_ok=True)
    if a.fast:
        P.TIMEOUT = 5.0
        P.MIN_HOST_INTERVAL = 0.35
    excluded = set()
    if a.exclude:
        for r in json.load(open(a.exclude, encoding="utf-8")):
            excluded.add((r.get("url") or "").strip())
    raw = json.load(open(a.input, encoding="utf-8-sig"))
    items = []
    seen = set()
    for s in raw:
        name = (s.get("bookSourceName") or "").strip()
        url = (s.get("bookSourceUrl") or "").strip()
        grp = (s.get("bookSourceGroup") or "").strip()
        if not url.startswith("http") or url in seen: continue
        if BAD.search(grp + " " + name): continue
        if (s.get("bookSourceType") or 0) != 0: continue
        if not (s.get("searchUrl") or "").strip() and not (s.get("exploreUrl") or "").strip(): continue
        seen.add(url)
        items.append((name or url, url, grp, s))
    if excluded:
        items = [(n, u, g, s) for (n, u, g, s) in items if u not in excluded]
    if a.limit and len(items) > a.limit:
        step = max(1, len(items) // a.limit)
        items = items[::step][:a.limit]
    print(f"[user] precheck candidates={len(items)}", file=sys.stderr)
    t0 = time.time()
    results = []
    def work(idx_item):
        idx, (name, url, grp, s) = idx_item
        item = {"id": f"USR-{idx:04d}", "name": name, "url": url, "stratum": rough_stratum(s),
                "estimated_level": "", "warnings": []}
        try:
            r = P.precheck_source(item, s)
        except Exception as e:
            r = {"id": item["id"], "name": name, "url": url, "stratum": item["stratum"], "result": "ERROR", "error": repr(e)}
        r["group"] = grp
        r["search_rule"] = bool((s.get("searchUrl") or "").strip())
        r["explore_rule"] = bool((s.get("exploreUrl") or "").strip())
        return r
    with cf.ThreadPoolExecutor(max_workers=a.workers) as ex:
        for r in ex.map(work, list(enumerate(items, 1))):
            results.append(r)
    json.dump(results, open(out / "precheck.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    cands = [{"id": r["id"], "name": r.get("name") or r["id"], "url": r["url"], "stratum": r["stratum"],
              "result": r.get("result"), "via": r.get("via")}
             for r in results if r.get("result") in ("OK", "HOME_ONLY")]
    json.dump({"generated_at": time.strftime("%Y-%m-%d %H:%M:%S"), "total_input": len(raw),
               "prechecked": len(results), "primary": cands},
              open(out / "candidates.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(f"[done] {len(results)} in {time.time()-t0:.0f}s; results={dict(Counter(r.get('result') for r in results))}", file=sys.stderr)
    print("by stratum:", {st: dict(Counter(r['result'] for r in results if r['stratum']==st)) for st in ['STATIC','JS','ENCODING']}, file=sys.stderr)
    print("reachable by stratum:", dict(Counter(c['stratum'] for c in cands)), file=sys.stderr)

if __name__ == "__main__":
    main()
