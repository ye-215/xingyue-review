#!/usr/bin/env python3
"""E1 200 源引擎切片夹具：确定性抽样 + 脱敏清单（XY-PLAN-014 E1 / XY-SPEC-005 v0.2 §6）。

输入：`corpus/private/unique.json`（本地语料，已 .gitignore，不入库）
输出：`docs/compat/engine-slice-200/manifest.json`（只含 id/名称/域名/hash/特征/边界标记，不含书源规则正文）

用法：
    python3 tools/engine_fixture.py                 # 生成/覆盖 manifest
    python3 tools/engine_fixture.py --check         # 校验已有 manifest 与重算结果一致（CI 用）
    python3 tools/engine_fixture.py --out <path>    # 指定输出

确定性：分层配额固定、同 seed 结果完全一致（按 sha256("<seed>:<hash>") 排序，不依赖 Python 随机数实现）。
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from collections import OrderedDict
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CORPUS = ROOT / "corpus" / "private" / "unique.json"
DEFAULT_OUT = ROOT / "docs" / "compat" / "engine-slice-200" / "manifest.json"

SEED = 20261225
FIXTURE_ID = "engine-slice-200"
# 主标签优先级：最高依赖层优先（与 S0 分层口径一致：STATIC < JS < JSON < ENCODING < WEBVIEW < LOGIN）
STRATA_ORDER = ["STATIC", "JS", "JSON", "ENCODING", "WEBVIEW", "LOGIN"]
# 配额合计 200；某层不足时由剩余池按 hash 顺序补齐
QUOTAS = OrderedDict([
    ("STATIC", 60),
    ("JS", 70),
    ("JSON", 7),
    ("ENCODING", 30),
    ("WEBVIEW", 7),
    ("LOGIN", 26),
])

JS_FIELDS = (
    "ruleSearch", "ruleExplore", "ruleBookInfo", "ruleToc", "ruleContent", "ruleReview",
    "searchUrl", "exploreUrl", "loginCheckJs", "coverDecodeJs",
)
WEBVIEW_RE = re.compile(r"java\.(?:webView\w*|startBrowser\w*|getVerificationCode)\s*\(")
JAVA_RE = re.compile(r"\bjava\.\w+\s*\(")
JS_ANY_RE = re.compile(r"@js:|<js>", re.IGNORECASE)
ENCODING_RE = re.compile(r"gbk|gb2312|gb18030|big5|iso-8859-1|windows-1252", re.IGNORECASE)
# B-1：@js: 后 200 字符内出现 ## 或 ||（333 源 / 7.5% 口径的近似扫描，与 013 §5.1 第 1 条一致）
BOUNDARY_RE = re.compile(r"@js:.{0,200}?(?:##|\|\|)", re.DOTALL)


def _text(value) -> str:
    if value is None:
        return ""
    if isinstance(value, str):
        return value
    return json.dumps(value, ensure_ascii=False, sort_keys=True)


def _host(url: str) -> str:
    try:
        p = urlparse(url if "://" in url else "http://" + url)
        return p.netloc.lower()
    except Exception:
        return ""


def canonical_hash(src: dict) -> str:
    payload = json.dumps(src, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def classify(src: dict) -> tuple[str, dict, list[str]]:
    rule_texts = [_text(src.get(k)) for k in JS_FIELDS]
    all_text = " ".join(rule_texts) + " " + _text(src.get("ruleToc")) + _text(src.get("ruleContent"))
    rules_text = " ".join(rule_texts)
    js_fields = [k for k in JS_FIELDS if JS_ANY_RE.search(_text(src.get(k)))]
    has_js = bool(js_fields) or bool(JS_ANY_RE.search(all_text))
    uses_webview = bool(WEBVIEW_RE.search(all_text))
    java_calls = sorted(set(JAVA_RE.findall(all_text)))
    needs_login = bool(_text(src.get("loginUrl")).strip() or _text(src.get("loginUi")).strip()
                       or _text(src.get("loginCheckJs")).strip())
    cookie_jar = bool(src.get("enabledCookieJar"))
    js_lib = bool(_text(src.get("jsLib")).strip())
    concurrent_rate = _text(src.get("concurrentRate")).strip()
    encoding = bool(ENCODING_RE.search(all_text) or ENCODING_RE.search(_text(src.get("bookSourceComment"))))
    json_api = "@json:" in all_text
    boundary_b1 = bool(BOUNDARY_RE.search(rules_text))

    if needs_login:
        stratum = "LOGIN"
    elif uses_webview:
        stratum = "WEBVIEW"
    elif encoding:
        stratum = "ENCODING"
    elif json_api:
        stratum = "JSON"
    elif has_js:
        stratum = "JS"
    else:
        stratum = "STATIC"
    boundaries = []
    if boundary_b1:
        boundaries.append("B-1")
    if uses_webview:
        boundaries.append("B-8")
    features = {
        "has_js": has_js,
        "js_fields": js_fields,
        "uses_webview": uses_webview,
        "needs_login": needs_login,
        "cookie_jar": cookie_jar,
        "js_lib": js_lib,
        "concurrent_rate": concurrent_rate,
        "encoding": encoding,
        "json_api": json_api,
        "java_api_count": len(java_calls),
        "boundary_b1": boundary_b1,
    }
    return stratum, features, boundaries


def build(corpus_path: Path) -> dict:
    corpus = json.loads(corpus_path.read_text(encoding="utf-8"))
    if not isinstance(corpus, list):
        raise SystemExit("unique.json 应为数组")
    records = []
    for idx, src in enumerate(corpus):
        if not isinstance(src, dict):
            continue
        h = canonical_hash(src)
        stratum, features, boundaries = classify(src)
        records.append({
            "corpus_index": idx,
            "hash": "sha256:" + h,
            "name": _text(src.get("bookSourceName")),
            "host": _host(_text(src.get("bookSourceUrl"))),
            "stratum": stratum,
            "features": features,
            "boundaries": boundaries,
        })

    def order_key(rec):
        return hashlib.sha256(f"{SEED}:{rec['hash']}".encode("utf-8")).hexdigest()

    by_stratum: dict[str, list[dict]] = {k: [] for k in STRATA_ORDER}
    for rec in records:
        by_stratum[rec["stratum"]].append(rec)
    for k in by_stratum:
        by_stratum[k].sort(key=order_key)

    selected: "OrderedDict[str, dict]" = OrderedDict()
    reasons: dict[str, list[str]] = {}
    # 1) 必含样本：jsLib 非空、全部 WEBVIEW、全部 JSON（语料稀缺）
    forced = [r for r in records if r["features"]["js_lib"]]
    for r in by_stratum["WEBVIEW"]:
        forced.append(r)
    for r in by_stratum["JSON"]:
        forced.append(r)
    for r in sorted(forced, key=order_key):
        if r["hash"] not in selected:
            selected[r["hash"]] = r
            reasons.setdefault(r["hash"], []).append("forced")

    # 2) 分层配额（B-1 边界源在 JS 层优先纳入）
    for stratum in STRATA_ORDER:
        quota = QUOTAS[stratum]
        pool = sorted(by_stratum[stratum], key=lambda r: (0 if r["features"]["boundary_b1"] else 1, order_key(r)))
        taken = sum(1 for r in selected.values() if r["stratum"] == stratum)
        for r in pool:
            if taken >= quota:
                break
            if r["hash"] in selected:
                continue
            selected[r["hash"]] = r
            reasons.setdefault(r["hash"], []).append(f"stratum:{stratum}")
            taken += 1

    # 3) 不足 200 时从剩余池按 hash 顺序确定性补齐
    rest = sorted((r for r in records if r["hash"] not in selected), key=order_key)
    it = iter(rest)
    while len(selected) < 200:
        try:
            r = next(it)
        except StopIteration:
            break
        selected[r["hash"]] = r
        reasons.setdefault(r["hash"], []).append("fill")

    selected_list = list(selected.values())[:200]
    strata_selected = {k: sum(1 for r in selected_list if r["stratum"] == k) for k in STRATA_ORDER}
    feature_counts = {
        "has_js": sum(1 for r in selected_list if r["features"]["has_js"]),
        "uses_webview": sum(1 for r in selected_list if r["features"]["uses_webview"]),
        "needs_login": sum(1 for r in selected_list if r["features"]["needs_login"]),
        "cookie_jar": sum(1 for r in selected_list if r["features"]["cookie_jar"]),
        "js_lib": sum(1 for r in selected_list if r["features"]["js_lib"]),
        "boundary_b1": sum(1 for r in selected_list if r["features"]["boundary_b1"]),
        "concurrent_rate_nonempty": sum(1 for r in selected_list if r["features"]["concurrent_rate"]),
        "encoding": sum(1 for r in selected_list if r["features"]["encoding"]),
        "json_api": sum(1 for r in selected_list if r["features"]["json_api"]),
    }
    corpus_strata = {k: sum(1 for r in records if r["stratum"] == k) for k in STRATA_ORDER}
    items = []
    for i, r in enumerate(selected_list, 1):
        feature = r["features"]
        items.append({
            "index": i,
            "id": f"ES-{i:04d}",
            "corpus_index": r["corpus_index"],
            "hash": r["hash"],
            "name": r["name"],
            "host": r["host"],
            "stratum": r["stratum"],
            "features": {
                "has_js": feature["has_js"],
                "js_fields": feature["js_fields"],
                "uses_webview": feature["uses_webview"],
                "needs_login": feature["needs_login"],
                "cookie_jar": feature["cookie_jar"],
                "js_lib": feature["js_lib"],
                "concurrent_rate": feature["concurrent_rate"],
                "encoding": feature["encoding"],
                "json_api": feature["json_api"],
                "java_api_count": feature["java_api_count"],
            },
            "boundaries": r["boundaries"],
            "selected_reason": reasons.get(r["hash"], []),
        })
    return {
        "schema_version": 1,
        "fixture_id": FIXTURE_ID,
        "created_at": "2026-12-25",
        "seed": SEED,
        "source_corpus": "corpus/private/unique.json（本地语料，不入库；正文不入夹具）",
        "redaction": "只保留 序号/名称/域名/sha256/静态特征/边界标记；不保存规则正文、响应、Cookie、Token、登录数据",
        "selection": {
            "method": "forced(jsLib 非空 + 全部 WEBVIEW/JSON) → 分层配额 → 剩余池按 hash 补齐",
            "quotas": dict(QUOTAS),
            "strata_selected": strata_selected,
            "strata_corpus": corpus_strata,
            "order_key": "sha256(\"<seed>:<hash>\") 升序",
        },
        "totals": {
            "corpus": len(records),
            "selected": len(items),
            "boundary_b1_corpus": sum(1 for r in records if r["features"]["boundary_b1"]),
            "boundary_b1_selected": feature_counts["boundary_b1"],
            "feature_counts": feature_counts,
        },
        "items": items,
        "verify": {
            "checker": "python3 tools/engine_fixture.py --check",
            "match_rule": "按 hash 在 corpus/private/unique.json 中反查原始书源（只本地持有）",
        },
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="生成/校验 E1 200 源引擎切片夹具清单")
    ap.add_argument("--corpus", type=Path, default=DEFAULT_CORPUS)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--check", action="store_true", help="只校验已有清单与重算结果一致")
    args = ap.parse_args()
    if not args.corpus.exists():
        print(f"[engine_fixture] 缺少本地语料 {args.corpus}（已 gitignore，只本地持有）", file=sys.stderr)
        return 2
    payload = build(args.corpus)
    text = json.dumps(payload, ensure_ascii=False, indent=2) + "\n"
    if args.check:
        if not args.out.exists():
            print(f"[engine_fixture] 缺少夹具清单 {args.out}", file=sys.stderr)
            return 1
        current = args.out.read_text(encoding="utf-8")
        if current != text:
            print("[engine_fixture] 夹具清单与重算结果不一致（修改了语料或抽样规则后请重新生成并提交）", file=sys.stderr)
            return 1
        print(f"[engine_fixture] OK：{payload['totals']['selected']} 条夹具与重算一致，b1={payload['totals']['boundary_b1_selected']}")
        return 0
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(text, encoding="utf-8")
    t = payload["totals"]
    print(f"[engine_fixture] 写入 {args.out.relative_to(ROOT)}：selected={t['selected']} / corpus={t['corpus']}，b1={t['boundary_b1_selected']}/{t['boundary_b1_corpus']}，分层={payload['selection']['strata_selected']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())