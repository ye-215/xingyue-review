#!/usr/bin/env python3
"""XY-PLAN-015 排版旧/新模式对比脚手架。

对比 `crates/xy-reader-text/examples/typography_probe.rs` 输出的两份 JSON：
- 基线（历史 `--mode old` 归档 JSON）与候选（当前 Parley 模式，探针仅支持 `--mode new`）。
- 输出每样例的分类差异；任何丢字/重复字/文本完整性破坏返回非零。

用法：
  python3 tools/typography_compare.py --baseline old.json --candidate new.json
  python3 tools/typography_compare.py --baseline old.json --candidate old.json --json-out diff.json
"""

import argparse
import json
import sys
from pathlib import Path

FIELDS = (
    "page_count",
    "line_count",
    "char_count",
    "doc_sha256",
    "page_text_sha256",
    "fingerprint",
    "first_anchor",
    "last_anchor",
)


def load_probe(path: str):
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    if data.get("schema_version") != 1:
        raise SystemExit(f"{path}: unsupported probe schema_version={data.get('schema_version')!r}")
    samples = {item["name"]: item for item in data.get("samples", [])}
    return data, samples


def classify(base, cand):
    diffs = []
    severe = []

    if cand["doc_sha256"] != cand["page_text_sha256"]:
        severe.append("candidate_text_integrity")
    if base["doc_sha256"] != base["page_text_sha256"]:
        severe.append("baseline_text_integrity")

    for key in FIELDS:
        if base.get(key) != cand.get(key):
            diffs.append(key)

    page_geometry_changed = base.get("pages") != cand.get("pages")
    if page_geometry_changed and "fingerprint" not in diffs:
        diffs.append("page_geometry")

    if base.get("line_count") == cand.get("line_count") and "fingerprint" in diffs:
        diffs.append("line_break_or_justify_changed")
    if base.get("page_count") != cand.get("page_count"):
        diffs.append("pagination_changed")
    if cand.get("missing_glyphs", 0) > base.get("missing_glyphs", 0):
        severe.append("missing_glyphs_increased")
        diffs.append("missing_glyphs")

    # 分类标签（用于人工判断是预期改进还是回归）
    categories = []
    if "candidate_text_integrity" in severe:
        categories.append("丢字/重复字风险")
    if "pagination_changed" in diffs:
        categories.append("分页变化")
    if "line_break_or_justify_changed" in diffs:
        categories.append("断行/对齐变化")
    if "missing_glyphs" in diffs:
        categories.append("缺字回退变化")
    if not diffs:
        categories.append("完全一致")
    return {
        "name": cand["name"],
        "identical": not diffs,
        "changed_fields": diffs,
        "page_count": [base.get("page_count"), cand.get("page_count")],
        "line_count": [base.get("line_count"), cand.get("line_count")],
        "missing_glyphs": [base.get("missing_glyphs"), cand.get("missing_glyphs")],
        "elapsed_us": [base.get("elapsed_us"), cand.get("elapsed_us")],
        "fingerprint": [base.get("fingerprint"), cand.get("fingerprint")],
        "categories": categories,
        "severe": severe,
    }


def main():
    parser = argparse.ArgumentParser(description="对比 XY-PLAN-015 排版 probe 输出")
    parser.add_argument("--baseline", required=True, help="旧模式 probe JSON")
    parser.add_argument("--candidate", required=True, help="候选 probe JSON")
    parser.add_argument("--json-out", help="可选：写出完整对比结果 JSON")
    args = parser.parse_args()

    base_meta, base_samples = load_probe(args.baseline)
    cand_meta, cand_samples = load_probe(args.candidate)
    missing = sorted(set(base_samples) - set(cand_samples))
    extra = sorted(set(cand_samples) - set(base_samples))
    rows = []
    for name in sorted(set(base_samples) & set(cand_samples)):
        rows.append(classify(base_samples[name], cand_samples[name]))

    report = {
        "baseline_mode": base_meta.get("mode"),
        "candidate_mode": cand_meta.get("mode"),
        "missing_samples": missing,
        "extra_samples": extra,
        "rows": rows,
    }
    severe_count = len(missing) + sum(len(r["severe"]) for r in rows)
    changed = sum(0 if r["identical"] else 1 for r in rows)
    print(
        f"baseline={report['baseline_mode']} candidate={report['candidate_mode']} "
        f"samples={len(rows)} changed={changed} severe={severe_count} extra={len(extra)}"
    )
    print(f"{'sample':<22}{'pages':<10}{'lines':<12}{'glyphs':<10}categories")
    for row in rows:
        pages = f"{row['page_count'][0]}->{row['page_count'][1]}"
        lines = f"{row['line_count'][0]}->{row['line_count'][1]}"
        glyphs = f"{row['missing_glyphs'][0]}->{row['missing_glyphs'][1]}"
        cats = "、".join(row["categories"])
        if row["severe"]:
            cats += " [" + ",".join(row["severe"]) + "]"
        print(f"{row['name']:<22}{pages:<10}{lines:<12}{glyphs:<10}{cats}")
    if missing:
        print("missing samples:", ", ".join(missing))
    if extra:
        print("extra samples:", ", ".join(extra))

    if args.json_out:
        Path(args.json_out).write_text(
            json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
    return 1 if severe_count else 0


if __name__ == "__main__":
    sys.exit(main())