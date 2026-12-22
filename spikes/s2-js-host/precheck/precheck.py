#!/usr/bin/env python3
"""S2-A 选源预检（Phase 0 · S2 准备）。

从 S0 快照（manifest items）+ 分类语料（classified.json）+ 原始书源（unique.json）中：
1. 按分层候选池选取（排除 no_search_and_explore 警告源，优先文本源）；
2. 对每个候选做低强度可达性预检：
   - 书源首页（bookSourceUrl）；
   - searchUrl 模板（仅静态模板：{{key}}/{{searchKey}}/{{page}}/{{searchPage}}，含 POST 表单与 charset）；
   - searchUrl 为 JS/不可静态求值时，退回 exploreUrl 的第一个可解析栏目；
   - 含 JS 的 URL 不执行（记 NEEDS_JS），不做任何登录/验证码/风控绕过；
3. 输出原始结果 JSON + 汇总 markdown + 锁定候选清单 JSON（主选 / 候补）。

预检只验证"目标 URL 是否能得到非挑战页的 HTTP 响应"，不验证规则求值结果；
规则求值属于 S2（Rust harness）本身。限速：全局并发默认 6，单主机最小间隔 0.6s。
"""
import argparse
import ast
import concurrent.futures as cf
import json
import re
import sys
import threading
import time
import unicodedata
from collections import defaultdict
from datetime import datetime, timezone, timedelta
from urllib.parse import urljoin, urlparse, quote

import requests
import urllib3
from bs4 import BeautifulSoup

urllib3.disable_warnings(urllib3.exceptions.InsecureRequestWarning)

DEFAULT_UA = ("Mozilla/5.0 (Linux; Android 12; Pixel 6) AppleWebKit/537.36 "
              "(KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36")
CST = timezone(timedelta(hours=8))
SEARCH_KEY = "剑来"

POOL_SIZES = {"STATIC": 15, "JS": 24, "JSON": 7, "ENCODING": 3, "WEBVIEW": 7, "LOGIN": 3}
QUOTA = {"STATIC": 5, "JS": 8, "JSON": 3, "ENCODING": 1, "WEBVIEW": 2, "LOGIN": 1}
STRATUM_ORDER = ["STATIC", "JS", "JSON", "ENCODING", "WEBVIEW", "LOGIN"]

# 人工复核后的主选（2026-12-22）：全部来自预检 OK 源（WEBVIEW 的 SRC-1946 为 HOME_ONLY、必需），
# 剔除成人向名站/无关站点（图片搜索、英语学习等）/非文本源（WEBVIEW 仅剩 1 个 OK 且为 type 2，保留并标注）。
CURATED_PRIMARY = {
    "STATIC": ["SRC-0272", "SRC-0553", "SRC-0607", "SRC-2325", "SRC-3850"],
    "JS": ["SRC-0009", "SRC-0118", "SRC-0840", "SRC-0966", "SRC-1146", "SRC-1301", "SRC-1462", "SRC-1760"],
    "JSON": ["SRC-0236", "SRC-0327", "SRC-2584"],
    "ENCODING": ["SRC-3164"],
    "WEBVIEW": ["SRC-1946", "SRC-1274"],
    "LOGIN": ["SRC-2651"],
}

CHALLENGE_MARKERS = [
    "just a moment", "checking your browser", "cf-chl", "cf-browser-verification",
    "安全验证", "访问验证", "人机验证", "请开启javascript", "enable javascript",
    "access denied", "403 forbidden", "verify you are human", "captcha",
]

_host_locks = defaultdict(threading.Lock)
_host_last = defaultdict(float)
_global_lock = threading.Lock()
MIN_HOST_INTERVAL = 0.6
TIMEOUT = 8.0
MAX_BYTES = 160 * 1024


def now_iso():
    return datetime.now(CST).isoformat(timespec="seconds")


def pace(host):
    """单主机最小间隔（进程内）。"""
    with _global_lock:
        lock = _host_locks[host]
    with lock:
        wait = _host_last[host] + MIN_HOST_INTERVAL - time.monotonic()
        if wait > 0:
            time.sleep(wait)
        _host_last[host] = time.monotonic()


def parse_header(raw):
    if not raw:
        return {}
    if isinstance(raw, dict):
        return {str(k): str(v) for k, v in raw.items()}
    try:
        obj = json.loads(raw)
    except Exception:
        try:
            obj = ast.literal_eval(raw)
        except Exception:
            return {}
    if isinstance(obj, dict):
        return {str(k): str(v) for k, v in obj.items()}
    return {}


def decode_body(resp, hint=None):
    raw = resp.content or b""
    enc = hint
    if not enc:
        ct = (resp.headers.get("content-type") or "").lower()
        m = re.search(r"charset=([\w-]+)", ct)
        if m:
            enc = m.group(1)
    if not enc:
        head = raw[:4096].lower()
        m = re.search(rb'charset=["\']?([\w-]+)', head)
        if m:
            enc = m.group(1).decode("ascii", "ignore")
    candidates = [enc] if enc else []
    candidates += ["utf-8", "gb18030"]
    for c in candidates:
        if not c:
            continue
        c = {"gbk": "gb18030", "gb2312": "gb18030"}.get(c.lower(), c)
        try:
            return raw.decode(c, "replace"), c
        except Exception:
            continue
    return raw.decode("utf-8", "replace"), "utf-8"


def charset_hint_from_candidates(src_options, source):
    for obj in (src_options,):
        if isinstance(obj, dict):
            ch = obj.get("charset")
            if ch:
                return ch
    return None


def detect_challenge(text):
    low = text[:20000].lower()
    for mk in CHALLENGE_MARKERS:
        if mk in low:
            return mk
    return None


def http_fetch(url, method="GET", headers=None, body=None, charset=None):
    """低强度 GET/POST；返回统一结构。"""
    parsed = urlparse(url)
    host = parsed.netloc
    res = {
        "url": url, "method": method, "status": None, "bytes": 0,
        "elapsed_ms": None, "final_url": None, "title": None,
        "encoding": None, "challenge": None, "error": None,
    }
    if parsed.scheme not in ("http", "https") or not host:
        res["error"] = "bad_url"
        return res
    pace(host)
    h = {"User-Agent": DEFAULT_UA, "Accept": "*/*", "Accept-Language": "zh-CN,zh;q=0.9"}
    if headers:
        h.update(headers)
    t0 = time.monotonic()
    try:
        if method == "POST":
            data = None
            if body is not None:
                enc = charset or "utf-8"
                if isinstance(body, str):
                    data = body.encode(enc, "ignore")
                else:
                    data = body
            r = requests.post(url, data=data, headers=h, timeout=TIMEOUT,
                              verify=False, allow_redirects=True, stream=True)
        else:
            r = requests.get(url, headers=h, timeout=TIMEOUT, verify=False,
                             allow_redirects=True, stream=True)
        content = b""
        for chunk in r.iter_content(8192):
            content += chunk
            if len(content) >= MAX_BYTES:
                break
        r._content = content  # 供 decode 使用
        res["status"] = r.status_code
        res["bytes"] = len(content)
        res["final_url"] = r.url
        res["elapsed_ms"] = int((time.monotonic() - t0) * 1000)
        text, enc = decode_body(r, charset)
        res["encoding"] = enc
        soup = BeautifulSoup(text, "html.parser")
        res["title"] = (soup.title.get_text(strip=True)[:80] if soup.title else None)
        res["challenge"] = detect_challenge(text)
    except requests.exceptions.Timeout:
        res["error"] = "timeout"
    except requests.exceptions.SSLError:
        res["error"] = "ssl_error"
    except requests.exceptions.ConnectionError as e:
        s = str(e)
        res["error"] = "dns_error" if ("NameResolution" in s or "getaddrinfo" in s
                                      or "Name or service not known" in s) else "conn_error"
    except Exception as e:  # 预检工具：记录异常类型即可
        res["error"] = type(e).__name__
    finally:
        res["elapsed_ms"] = res["elapsed_ms"] or int((time.monotonic() - t0) * 1000)
    return res


def parse_url_options(raw):
    """拆分 Legado 的 `<url>,{选项}`；返回 (url_part, options_dict|None)。"""
    m = re.search(r",\s*(\{[\s\S]*\})\s*$", raw)
    if not m:
        return raw.strip(), None
    opts_txt = m.group(1)
    opts = None
    for fn in (json.loads, ast.literal_eval):
        try:
            opts = fn(opts_txt)
            break
        except Exception:
            continue
    if isinstance(opts, dict):
        return raw[:m.start()].strip(), opts
    return raw.strip(), None


def render_template(tpl, key, page, charset):
    """只支持静态占位符；含 JS/复杂表达式返回 (None, reason)。"""
    s = tpl.strip()
    if s.startswith("@js:") or "<js>" in s or "@js:" in s:
        return None, "needs_js"
    enc = {"gbk": "gb18030", "gb2312": "gb18030"}.get((charset or "").lower(), charset or "utf-8")
    try:
        k = quote(key, encoding=enc, safe="")
    except Exception:
        k = quote(key, encoding="utf-8", safe="")
    s = s.replace("{{key}}", k).replace("{{searchKey}}", k)
    s = s.replace("{{page}}", str(page)).replace("{{searchPage}}", str(page))
    s = s.replace("{{page-1}}", str(page - 1)).replace("{{page+1}}", str(page + 1))
    if "{{" in s or "<js>" in s:
        return None, "needs_js"
    return s, None


def build_targets(src, base):
    """返回 (search_spec|None, search_skip_reason, explore_spec|None, explore_skip_reason)。"""
    # ---- search
    su_raw = (src.get("searchUrl") or "").strip()
    search_spec, search_skip = None, None
    if not su_raw:
        search_skip = "empty"
    else:
        url_part, opts = parse_url_options(su_raw)
        charset = (opts or {}).get("charset") if isinstance(opts, dict) else None
        rendered, why = render_template(url_part, SEARCH_KEY, 1, charset)
        if rendered is None:
            search_skip = why
        else:
            full = rendered if re.match(r"^https?://", rendered) else urljoin(base, rendered)
            method = str((opts or {}).get("method", "GET")).upper() if isinstance(opts, dict) else "GET"
            body = None
            headers = {}
            if isinstance(opts, dict):
                hdr = opts.get("headers")
                if isinstance(hdr, dict):
                    for k, v in hdr.items():
                        if isinstance(v, str) and ("java." in v or "webView" in v or "{{" in v):
                            search_skip = "needs_js_in_options"
                            break
                        headers[str(k)] = str(v)
                b = opts.get("body")
                if b is not None:
                    if isinstance(b, str):
                        rb, w2 = render_template(b, SEARCH_KEY, 1, charset)
                        if rb is None:
                            search_skip = w2 or "needs_js"
                        else:
                            body = rb
                    else:
                        body = b
            if search_skip is None:
                search_spec = {"url": full, "method": method, "body": body,
                               "charset": charset or "utf-8", "headers": headers}
    # ---- explore
    eu_raw = (src.get("exploreUrl") or "").strip()
    explore_spec, explore_skip = None, None
    if not eu_raw:
        explore_skip = "empty"
    elif eu_raw.startswith("@js:") or eu_raw.startswith("<js>"):
        explore_skip = "needs_js"
    else:
        urls = []
        if eu_raw.startswith("["):
            try:
                arr = json.loads(eu_raw)
                for item in arr:
                    if isinstance(item, dict):
                        u = (item.get("url") or "").strip()
                        if u and not u.startswith("#") and not u.startswith("@js:"):
                            urls.append(u)
            except Exception:
                explore_skip = "explore_json_parse_error"
        else:
            for line in eu_raw.splitlines():
                line = line.strip()
                if not line or line.startswith("#"):
                    continue
                if "::" in line:
                    u = line.split("::", 1)[1].strip()
                    if u and not u.startswith("#") and not u.startswith("@js:"):
                        urls.append(u)
        if explore_skip is None and not urls:
            explore_skip = "no_static_explore_url"
        if explore_skip is None:
            for u in urls:
                rendered, why = render_template(u, SEARCH_KEY, 1, None)
                if rendered is None:
                    continue
                full = rendered if re.match(r"^https?://", rendered) else urljoin(base, rendered)
                explore_spec = {"url": full, "method": "GET", "body": None, "charset": "utf-8", "headers": {}}
                break
            if explore_spec is None:
                explore_skip = "needs_js"
    return search_spec, search_skip, explore_spec, explore_skip


def norm_url(u):
    u = (u or "").strip()
    return u


def precheck_source(item, rec):
    base = norm_url(rec.get("bookSourceUrl") or item.get("url"))
    base_fetch = base.split("#", 1)[0]
    headers = parse_header(rec.get("header"))
    out = {
        "id": item["id"], "name": item.get("name") or rec.get("bookSourceName"),
        "url": base, "stratum": item["stratum"], "estimated_level": item.get("estimated_level"),
        "book_source_type": rec.get("bookSourceType"),
        "last_update_time": rec.get("lastUpdateTime"),
        "warnings": item.get("warnings", []),
        "apis_used": (item.get("features") or {}).get("apis_used", []),
        "home": None, "search": None, "explore": None,
        "result": None, "via": None,
    }
    out["home"] = http_fetch(base_fetch, headers=headers)
    search_spec, search_skip, explore_spec, explore_skip = build_targets(rec, base_fetch + "/")
    if search_spec:
        r = http_fetch(search_spec["url"], method=search_spec["method"],
                       headers={**headers, **search_spec.get("headers", {})},
                       body=search_spec.get("body"), charset=search_spec.get("charset"))
        r["rendered_from"] = "searchUrl"
        out["search"] = r
    else:
        out["search"] = {"skipped": search_skip}

    def ok(r):
        return (r and r.get("status") and 200 <= r["status"] < 300 and r.get("bytes", 0) >= 300
                and not r.get("challenge"))

    if ok(out["search"]):
        out["result"], out["via"] = "OK", "search"
        out["explore"] = {"skipped": "not_needed"}
    else:
        if explore_spec:
            r = http_fetch(explore_spec["url"], headers=headers)
            r["rendered_from"] = "exploreUrl"
            out["explore"] = r
        else:
            out["explore"] = {"skipped": explore_skip}
        if ok(out["explore"]):
            out["result"], out["via"] = "OK", "explore"
        else:
            h = out["home"]
            home_ok = bool(h.get("status") and 200 <= h["status"] < 300 and h.get("bytes", 0) >= 300
                           and not h.get("challenge"))
            if home_ok:
                out["result"] = "HOME_ONLY"
            elif (h.get("challenge") or (h.get("status") in (403, 429, 503))
                  or (out["search"].get("challenge") if isinstance(out["search"], dict) else None)):
                out["result"] = "BLOCKED"
            else:
                out["result"] = "DEAD"
    if out["result"] == "DEAD" and isinstance(out["search"], dict) and out["search"].get("skipped") == "needs_js":
        # 首页失败但目标含 JS：标记为 DEAD_JS_TARGET，便于人工判断
        out["result"] = "DEAD"
    return out


def score_for_primary(r):
    """主选排序：OK(文本源优先) > OK(非文本) > HOME_ONLY(文本) > 其他。"""
    text = 0 if str(r.get("book_source_type")) == "0" else 1
    order = {"OK": 0, "HOME_ONLY": 1}.get(r["result"], 2)
    return (order, text, r["id"])


def load_data(classified_path, unique_path, manifest_path):
    classified = json.load(open(classified_path, encoding="utf-8"))
    srcs = {s["id"]: s for s in classified["sources"]}
    unique = json.load(open(unique_path, encoding="utf-8"))
    raw_by_url = {}
    for rec in unique:
        raw_by_url.setdefault((rec.get("bookSourceUrl") or "").strip(), rec)
    snapshot_ids = None
    if manifest_path:
        m = json.load(open(manifest_path, encoding="utf-8"))
        snapshot_ids = {it["id"] for it in m["items"]}
    return srcs, raw_by_url, snapshot_ids


def select_pool(srcs, raw_by_url, snapshot_ids, sizes):
    """候选池：无 no_search_and_explore 警告；优先文本源；按 lastUpdateTime 降序（缺失为 0）；id 升序。"""
    pool = []
    for st in STRATUM_ORDER:
        cands = []
        for s in srcs.values():
            if s["stratum"] != st:
                continue
            if snapshot_ids is not None and s["id"] not in snapshot_ids:
                continue
            if "no_search_and_explore" in (s.get("warnings") or []):
                continue
            rec = raw_by_url.get(s["url"].strip())
            if not rec:
                continue
            if not (rec.get("searchUrl") or "").strip() and not (rec.get("exploreUrl") or "").strip():
                continue
            try:
                lut = int(rec.get("lastUpdateTime") or 0)
            except Exception:
                lut = 0
            text = 0 if str(rec.get("bookSourceType")) == "0" else 1
            cands.append((text, -lut, s["id"], s, rec))
        cands.sort(key=lambda x: (x[0], x[1], x[2]))
        chosen = cands[:sizes.get(st, 0)]
        print(f"[pool] {st}: usable={len(cands)} pool={len(chosen)}", file=sys.stderr)
        for _, _, _, s, rec in chosen:
            pool.append({"src": s, "raw": rec})
    return pool


def summarize(r):
    def one(tag):
        x = r.get(tag)
        if not isinstance(x, dict):
            return "—"
        if "skipped" in x:
            return f"skip:{x['skipped']}"
        if x.get("error"):
            return f"ERR:{x['error']}"
        s = f"{x.get('status')}"
        if x.get("challenge"):
            s += f"/chal:{x['challenge']}"
        if x.get("bytes"):
            s += f"/{x['bytes']}B"
        return s
    return f"home {one('home')} | search {one('search')} | explore {one('explore')}"


def md_escape(s):
    return (s or "").replace("|", "\\|").replace("\n", " ")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--classified", required=True)
    ap.add_argument("--unique", required=True)
    ap.add_argument("--manifest", default="")
    ap.add_argument("--out-raw", required=True, help="原始结果 JSON（本地 corpus/reports，不入库）")
    ap.add_argument("--out-json", required=True, help="锁定候选清单 JSON（可提交）")
    ap.add_argument("--out-md", required=True, help="预检简报 Markdown（可提交）")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--ids", default="", help="逗号分隔的指定 id（调试）")
    ap.add_argument("--pool", default="", help="覆盖候选池大小，如 STATIC:15,JS:24")
    ap.add_argument("--merge-raw", default="", help="合并已有原始结果：跳过已测 id，仅补测新候选")
    ap.add_argument("--from-raw", default="", help="不发起网络请求，直接用已有原始结果重新生成清单与报告")
    args = ap.parse_args()

    sizes = dict(POOL_SIZES)
    if args.pool:
        for part in args.pool.split(","):
            k, v = part.split(":")
            sizes[k.strip()] = int(v)
    srcs, raw_by_url, snapshot_ids = load_data(args.classified, args.unique, args.manifest or None)

    if args.ids:
        pool = []
        for sid in args.ids.split(","):
            s = srcs[sid.strip()]
            rec = raw_by_url[s["url"].strip()]
            pool.append({"src": s, "raw": rec})
    else:
        pool = select_pool(srcs, raw_by_url, snapshot_ids, sizes)

    old_results = []
    if args.merge_raw:
        import os
        if os.path.exists(args.merge_raw):
            old = json.load(open(args.merge_raw, encoding="utf-8"))
            old_results = old.get("results", [])
            tested = {r["id"] for r in old_results}
            before = len(pool)
            pool = [p for p in pool if p["src"]["id"] not in tested]
            print(f"[merge] keep={len(old_results)} tested; pool {before} -> {len(pool)} new", file=sys.stderr)
    results = []
    t0 = time.monotonic()
    if args.from_raw:
        old = json.load(open(args.from_raw, encoding="utf-8"))
        results = old.get("results", [])
        pool = []
    with cf.ThreadPoolExecutor(max_workers=args.workers) as ex:
        futs = {ex.submit(precheck_source, p["src"], p["raw"]): p for p in pool}
        for f in cf.as_completed(futs):
            p = futs[f]
            try:
                r = f.result()
            except Exception as e:
                r = {"id": p["src"]["id"], "name": p["src"]["name"], "url": p["src"]["url"],
                     "stratum": p["src"]["stratum"], "result": "ERROR", "error": repr(e),
                     "home": None, "search": None, "explore": None}
            r["group"] = p["src"].get("group", "")
            r["rule_features"] = p["src"].get("rule_features", {})
            results.append(r)
            print(f"[{r['stratum']:8}] {r['id']} {r['result']:9} {r['name'][:16]} | {summarize(r)}",
                  file=sys.stderr)

    results = old_results + results
    results.sort(key=lambda r: (STRATUM_ORDER.index(r["stratum"]), r["id"]))
    elapsed = round(time.monotonic() - t0, 1)

    # ---- 主选 / 候补
    by_stratum = defaultdict(list)
    for r in results:
        by_stratum[r["stratum"]].append(r)
    locked = {"generated_at": now_iso(), "search_key": SEARCH_KEY, "quota": QUOTA,
              "pool_sizes": sizes, "selection_method": "可达性预检（OK > HOME_ONLY、文本源优先）+ 人工复核剔除（成人向/无关站点）",
              "curated": True, "shortfalls": {}, "primary": [], "backups": [], "all": []}
    for st in STRATUM_ORDER:
        rs = sorted(by_stratum.get(st, []), key=score_for_primary)
        q = QUOTA[st]
        usable = [r for r in rs if r["result"] in ("OK", "HOME_ONLY")]
        if st in CURATED_PRIMARY:
            by_id = {r["id"]: r for r in rs}
            primary = [by_id[i] for i in CURATED_PRIMARY[st]]
            bad = [r["id"] for r in primary if r["result"] not in ("OK", "HOME_ONLY")]
            if bad:
                raise SystemExit(f"curated primary not usable: {st} {bad}")
        else:
            primary = usable[:q]
        if len(primary) < q:
            locked["shortfalls"][st] = q - len(primary)
        locked["primary"].extend({"id": r["id"], "name": r["name"], "url": r["url"], "stratum": st,
                                  "result": r["result"], "via": r["via"],
                                  "book_source_type": r.get("book_source_type")} for r in primary)
        rest = [r for r in rs if r not in primary]
        locked["backups"].extend({"id": r["id"], "name": r["name"], "url": r["url"], "stratum": st,
                                  "result": r["result"], "via": r["via"],
                                  "book_source_type": r.get("book_source_type")} for r in rest)
    locked["all"] = [{"id": r["id"], "name": r["name"], "url": r["url"], "stratum": r["stratum"],
                      "result": r["result"], "via": r["via"],
                      "book_source_type": r.get("book_source_type")} for r in results]

    raw = {"generated_at": now_iso(), "elapsed_s": elapsed, "search_key": SEARCH_KEY,
           "pool_sizes": sizes, "results": results}
    for path in (args.out_raw, args.out_json):
        import os
        os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
        json.dump(raw if path == args.out_raw else locked, open(path, "w", encoding="utf-8"),
                  ensure_ascii=False, indent=2)

    # ---- markdown
    cnt = defaultdict(lambda: defaultdict(int))
    for r in results:
        cnt[r["stratum"]][r["result"]] += 1
    lines = []
    A = lines.append
    A("# S2 选源预检报告（S2-A 准备）")
    A("")
    A("| 项目 | 内容 |")
    A("|---|---|")
    A(f"| 生成时间 | {now_iso()} |")
    A(f"| 预检工具 | `spikes/s2-js-host/precheck/precheck.py`（Python 3.12，requests + bs4） |")
    A(f"| 输入 | 快照 `20261222-200`（manifest）+ `corpus/work/classified.json` + `corpus/private/unique.json` |")
    A(f"| 搜索词 | `{SEARCH_KEY}` |")
    A(f"| 候选池 | {len(results)} 源（排除 `no_search_and_explore`；优先 `bookSourceType=0` 与较新 `lastUpdateTime`） |")
    A(f"| 主选方式 | 预检结果（OK > HOME_ONLY、文本源优先）+ 人工复核剔除成人向名站与无关站点；WEBVIEW 仅剩 2 个可用源（含 1 个 type 2），全部保留并标注 |")
    A(f"| 耗时 | 本次运行 {elapsed} s（并发 {args.workers}，单主机间隔 ≥{MIN_HOST_INTERVAL}s，超时 {TIMEOUT}s） |")
    A("")
    A("> 口径：本预检只验证「书源首页 / searchUrl 静态模板 / exploreUrl 首个栏目」能否返回**非挑战页的 HTTP 响应**；"
      "**不执行 JS、不登录、不绕过验证码或风控**；不验证规则求值是否正确（那是 S2 harness 的工作）。"
      "`searchUrl` 含 `@js:`/`<js>` 时记 `skip:needs_js`，改为尝试 `exploreUrl` 的静态栏目。")
    A("")
    A("## 1. 预检结果总览（按分层）")
    A("")
    A("| 分层 | 需求 | 候选池 | OK（search/explore 可用） | HOME_ONLY | BLOCKED | DEAD | 主选锁定 | 缺口 |")
    A("|---|---|---|---|---|---|---|---|---|")
    for st in STRATUM_ORDER:
        c = cnt[st]
        locked_n = sum(1 for r in locked["primary"] if r["stratum"] == st)
        A(f"| {st} | {QUOTA[st]} | {len(by_stratum.get(st, []))} | {c['OK']} | {c['HOME_ONLY']} | "
          f"{c['BLOCKED']} | {c['DEAD']} | {locked_n} | {locked['shortfalls'].get(st, 0)} |")
    A("")
    A(f"合计：OK {sum(1 for r in results if r['result']=='OK')} / HOME_ONLY {sum(1 for r in results if r['result']=='HOME_ONLY')} / "
      f"BLOCKED {sum(1 for r in results if r['result']=='BLOCKED')} / DEAD {sum(1 for r in results if r['result']=='DEAD')}。")
    A("")
    A("## 2. 锁定候选（主选）")
    A("")
    A("| # | ID | 分层 | 书源名 | bookSourceUrl | 预检结果 | 通道 |")
    A("|---|---|---|---|---|---|---|")
    for i, r in enumerate(locked["primary"], 1):
        A(f"| {i} | {r['id']} | {r['stratum']} | {md_escape(r['name'])} | {md_escape(r['url'])} | {r['result']} | {r['via'] or '—'} |")
    A("")
    A("## 3. 候补（按分层）")
    A("")
    A("| ID | 分层 | 书源名 | 结果 | 通道 |")
    A("|---|---|---|---|---|")
    for r in locked["backups"]:
        A(f"| {r['id']} | {r['stratum']} | {md_escape(r['name'])[:24]} | {r['result']} | {r['via'] or '—'} |")
    A("")
    A("## 4. 逐源明细（候选池全部）")
    A("")
    A("| ID | 分层 | 书源名 | 结果 | 首页 | 搜索目标 | 发现目标 | 备注 |")
    A("|---|---|---|---|---|---|---|---|")
    for r in results:
        def cell(tag):
            x = r.get(tag)
            if not isinstance(x, dict):
                return "—"
            if "skipped" in x:
                return f"skip:{x['skipped']}"
            if x.get("error"):
                return f"ERR:{x['error']}"
            s = str(x.get("status"))
            if x.get("challenge"):
                s += f" chal:{x['challenge'][:16]}"
            return s
        note = ""
        h = r.get("home") or {}
        if h.get("title"):
            note = f"title:{md_escape(h['title'])[:20]}"
        if r.get("book_source_type") not in (0, "0", None):
            note = (note + " " if note else "") + f"type:{r['book_source_type']}"
        A(f"| {r['id']} | {r['stratum']} | {md_escape(r['name'])[:20]} | {r['result']} | "
          f"{cell('home')} | {cell('search')} | {cell('explore')} | {note} |")
    A("")
    A("## 5. 说明与后续")
    A("")
    A("- 主选按分层满足 S2-A 配额（5/8/3/1/2/1）；`HOME_ONLY` 表示首页可达但 search/explore 未能静态验证，只有在 OK 源不足时才用于补位。")
    A("- `BLOCKED` 多为 403/429/503 或 Cloudflare/验证页；按合规红线不做绕过，直接换候补。")
    A("- `DEAD` 含 DNS 失败、连接失败、超时、非 2xx；历史归档源中占比可能较高，属预期（S0 已声明不承诺源长期可用）。")
    A("- 下一步（S2 harness）：对主选 20 源用测试目标完成「搜索 → 详情 → 目录 → 正文前 3 段」，逐源记录 PASS/PARTIAL/FAIL 与失败归因，并写入 `docs/plan/spike-reports/S2.md`。")
    import os
    os.makedirs(os.path.dirname(args.out_md) or ".", exist_ok=True)
    open(args.out_md, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print(f"done: {len(results)} sources, {elapsed}s, shortfalls={locked['shortfalls']}", file=sys.stderr)


if __name__ == "__main__":
    main()