#!/usr/bin/env python3
"""T21 50 源冒烟驱动：调用 xy-cli chain，归档逐源原始 JSON 并生成归因汇总。

用法：
  python3 tools/t21_smoke.py --cli target/debug/xy-cli --sources corpus/reports/t21/sample-50.json \
      --out corpus/reports/t21/run1 --workers 8 --timeout-ms 8000 --detail-attempts 2
"""
import argparse
import concurrent.futures as cf
import json
import subprocess
import time
from collections import Counter
from pathlib import Path


def classify_error(err):
    """把单阶段错误归类为 engine / site / network，并返回简短原因。"""
    if not isinstance(err, dict):
        return "engine", str(err)[:160]
    kind = (err.get("kind") or "").lower()
    msg = str(err.get("message") or "")
    status = err.get("status")
    if kind == "network":
        if "builder error" in msg.lower() or "relative url without a base" in msg.lower():
            return "engine", msg[:160]
        if status in (401, 403, 404, 410, 429, 500, 502, 503, 504):
            return "site", f"http {status}: {msg}"[:160]
        low = msg.lower()
        if "http" in low and any(s in low for s in (" 403", " 404", " 429", " 503")):
            return "site", msg[:160]
        return "network", msg[:160]
    if kind in ("rule", "script", "parse"):
        low = msg.lower()
        engine_markers = (
            "js_exception", "unsupported", "not supported", "未实现", "not a function",
            "is not defined", "undefined is not", "syntaxerror", "xpath", "css",
        )
        if any(m in low for m in engine_markers):
            return "engine", msg[:160]
        site_markers = ("未找到", "为空", "empty", "not found", "没有", "no result", "无结果")
        if any(m in low for m in site_markers):
            return "site", msg[:160]
        return "engine", msg[:160]
    return "engine", msg[:160]


def stage_error(stage):
    if not isinstance(stage, dict) or stage.get("ok"):
        return None
    err = stage.get("error")
    cat, reason = classify_error(err)
    fields = {}
    if isinstance(err, dict):
        fields = {k: err.get(k) for k in ("kind", "stage", "field", "rule", "status", "url", "message") if err.get(k) not in (None, "")}
        fields["message"] = str(fields.get("message", ""))[:240]
    return {"category": cat, "reason": reason, "detail": fields}


def run_one(cli, src, idx, raw, key, timeout_ms, detail_attempts, out_dir, sub_timeout):
    sid = f"{idx + 1:03d}"
    raw_path = out_dir / "raw" / f"{sid}.json"
    raw_path.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        str(cli), "chain", "--source", str(src), "--source-index", str(idx),
        "--key", key, "--timeout-ms", str(timeout_ms),
        "--detail-attempts", str(detail_attempts),
    ]
    t0 = time.time()
    timed_out = False
    stdout = stderr = ""
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=sub_timeout)
        stdout, stderr = p.stdout, p.stderr
        try:
            data = json.loads(stdout)
        except Exception:
            timed_out = True
            data = None
    except subprocess.TimeoutExpired:
        timed_out = True
        data = None
    elapsed = round(time.time() - t0, 1)
    raw_path.write_text(stdout or json.dumps({"_stderr": stderr}, ensure_ascii=False), encoding="utf-8")

    base = {
        "id": sid,
        "source_index": idx,
        "s2_id": raw.get("_s2_id"),
        "name": raw["_name"],
        "url": raw["_url"],
        "stratum": raw["_stratum"],
        "elapsed_s": elapsed,
        "explore_configured": bool(raw.get("_has_explore")),
        "raw": str(raw_path),
    }
    if timed_out or not isinstance(data, dict):
        base.update({
            "outcome": "FAIL", "failure_stage": "chain", "category": "network",
            "reason": "subprocess_timeout_or_invalid_json",
            "stages": {},
        })
        return base

    stages = data.get("stages") or {}
    ok = {k: bool((stages.get(k) or {}).get("ok")) for k in ("search", "explore", "detail", "toc", "content")}
    # G2a/T21 主链路 = 搜索→详情→目录→正文；发现（explore）对配置了 exploreUrl 的源单独统计，不影响主链路判定。
    required = ["search", "detail", "toc", "content"]
    passed = [k for k in required if ok.get(k)]
    failed = [k for k in required if not ok.get(k)]
    outcome = "PASS" if not failed else ("PARTIAL" if passed else "FAIL")
    first_fail = failed[0] if failed else ""
    info = stage_error(stages.get(first_fail)) if first_fail else None
    explore_info = stage_error(stages.get("explore")) if base["explore_configured"] and not ok.get("explore") else None
    base.update({
        "outcome": outcome,
        "book": data.get("book"),
        "stages_ok": ok,
        "stage_status": {k: ("PASS" if ok[k] else ("N/A" if k == "explore" and not base["explore_configured"] else "FAIL")) for k in ("search", "explore", "detail", "toc", "content")},
        "failure_stage": first_fail,
        "category": info["category"] if info else "",
        "reason": info["reason"] if info else "",
        "error_detail": info["detail"] if info else None,
        "all_errors": {k: stage_error(stages.get(k)) for k in required if not ok.get(k)},
        "explore_error": explore_info,
    })
    return base


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cli", required=True)
    ap.add_argument("--sources", required=True, help="sample-50.json（原生书源数组）")
    ap.add_argument("--meta", default="", help="sample-meta.json，注入 s2_id/分层以便对照")
    ap.add_argument("--out", required=True)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--key", default="剑来")
    ap.add_argument("--timeout-ms", type=int, default=8000)
    ap.add_argument("--detail-attempts", type=int, default=2)
    ap.add_argument("--sub-timeout", type=int, default=120)
    ap.add_argument("--only", default="", help="仅跑指定源索引（逗号分隔）")
    a = ap.parse_args()

    src = Path(a.sources)
    out_dir = Path(a.out); out_dir.mkdir(parents=True, exist_ok=True)
    sources = json.loads(src.read_text(encoding="utf-8"))
    meta = {}
    if a.meta and Path(a.meta).exists():
        for item in json.loads(Path(a.meta).read_text(encoding="utf-8")).get("items", []):
            meta[item["url"]] = item

    items = []
    for i, s in enumerate(sources):
        url = (s.get("bookSourceUrl") or "").strip()
        m = meta.get(url, {})
        items.append({
            **s,
            "_s2_id": m.get("id", ""),
            "_name": m.get("name") or (s.get("bookSourceName") or url),
            "_url": url,
            "_stratum": m.get("stratum", ""),
            "_has_explore": bool((s.get("exploreUrl") or "").strip()),
        })
    idxs = [int(x) for x in a.only.split(",")] if a.only else list(range(len(items)))

    results = []
    with cf.ThreadPoolExecutor(max_workers=a.workers) as ex:
        futs = {
            ex.submit(run_one, a.cli, src, idx, items[idx], a.key, a.timeout_ms, a.detail_attempts, out_dir, a.sub_timeout): idx
            for idx in idxs
        }
        done = 0
        for fut in cf.as_completed(futs):
            r = fut.result()
            results.append(r)
            done += 1
            print(f"[{done}/{len(idxs)}] {r['id']} {r['stratum']} {r['outcome']} {r['failure_stage']} {r['category']} {r['elapsed_s']}s", flush=True)
    results.sort(key=lambda x: x["id"])
    (out_dir / "results.json").write_text(json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")

    stage_order = ["search", "explore", "detail", "toc", "content"]
    by_stratum = {}
    for st in sorted({r["stratum"] for r in results}):
        rs = [r for r in results if r["stratum"] == st]
        by_stratum[st] = {
            "total": len(rs),
            "PASS": sum(r["outcome"] == "PASS" for r in rs),
            "PARTIAL": sum(r["outcome"] == "PARTIAL" for r in rs),
            "FAIL": sum(r["outcome"] == "FAIL" for r in rs),
            "stage_pass": {k: sum((r.get("stages_ok") or {}).get(k) for r in rs) for k in stage_order},
        }
    summary = {
        "meta": {
            "cli": a.cli, "sources": a.sources, "out": a.out, "key": a.key,
            "workers": a.workers, "timeout_ms": a.timeout_ms, "detail_attempts": a.detail_attempts,
            "generated_at": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        },
        "total": len(results),
        "outcome": dict(Counter(r["outcome"] for r in results)),
        "by_stratum": by_stratum,
        "stage_pass": {k: sum((r.get("stages_ok") or {}).get(k) for r in results) for k in stage_order},
        "failure_stage": dict(Counter(r["failure_stage"] for r in results if r["outcome"] != "PASS")),
        "category": dict(Counter(r["category"] for r in results if r["outcome"] != "PASS")),
        "explore": {
            "configured": sum(r.get("explore_configured", False) for r in results),
            "PASS": sum(r.get("explore_configured", False) and (r.get("stages_ok") or {}).get("explore") for r in results),
            "FAIL": sum(r.get("explore_configured", False) and not (r.get("stages_ok") or {}).get("explore") for r in results),
        },
    }
    (out_dir / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(summary, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()