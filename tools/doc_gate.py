#!/usr/bin/env python3
"""文档门禁（v1.1 / XY-DOC-000 §7）。

检查项（只做机械可验证部分）：
  1. 核心现状规范与补充现行文档存在且非空；
  2. 核心/补充现行规范、总览与总索引中的相对 Markdown 链接可解析；
  3. 现行规范表格声明的规则编号在全部现行规范中唯一；
  4. 核心现行规范不再包含已废弃的硬阈值标记 `MIGRATED_OVER_400`；补充长文只查链接与规则编号。

文档层级、内容质量、冻结到期与历史记录真实性由人工评审负责。
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

ACTIVE_DOCS = (
    "docs/engineering/XY-DOC-000_文档体系与维护规范_v1.0.md",
    "docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.2.md",
    "docs/design/XY-ARCH-008_多平台UI架构规范_v1.2.md",
    "docs/engineering/XY-ENG-001_代码与命名规范_v2.1.md",
    "docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v2.1.md",
    "docs/spec/XY-SPEC-003_内部接口契约_v2.3.md",
    "docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md",
    "docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md",
)
NAV_DOCS = (
    "docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v2.0.md",
)
SUPPLEMENTARY_DOCS = (
    "docs/design/XY-ARCH-010_源与规则执行架构_v1.2.md",
    "docs/design/XY-ARCH-011_横切与非功能架构规范_v1.2.md",
    "docs/design/XY-ARCH-013_可选浏览器验证组件契约_v1.0.md",
    "docs/spec/XY-SPEC-002_排版引擎规格书_v0.3.md",
    "docs/spec/XY-SPEC-005_XY-IR规则引擎规格书_v0.2.md",
    "docs/spec/XY-SPEC-006_数据库设计_v1.0.md",
    "docs/spec/XY-SPEC-007_主路径数据基础设计_v2.1.md",
    "docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.5.md",
    "docs/adr/XY-ADR-0000_ADR模板与决策索引_v2.0.md",
)
INDEX_DOC = "00-项目文档总索引.md"
CHECKED_DOCS = ACTIVE_DOCS + NAV_DOCS + SUPPLEMENTARY_DOCS

RULE_ROW = re.compile(
    r"^\|\s*`?([A-Z][A-Z0-9]+(?:-[A-Z0-9]+)+-\d{3})`?\s*\|\s*\[?([HWT])M?\]?\s*\|"
)
MD_LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
CODE_SPAN = re.compile(r"`[^`]*`")
STALE_MARKERS = ("MIGRATED_OVER_400", "app.slint=686", "reader-slice/src/main.rs")


def iter_markdown_links(text: str):
    for match in MD_LINK.finditer(text):
        target = match.group(1).strip()
        if not target or target.startswith(("#", "http://", "https://", "mailto:")):
            continue
        target = target.split("#", 1)[0].strip()
        if target:
            yield target


def main() -> int:
    ap = argparse.ArgumentParser(description="文档门禁（v1.1 / XY-DOC-000）")
    ap.add_argument("--json", action="store_true", help="机器可读 JSON 输出")
    args = ap.parse_args()

    errors: list[str] = []
    warnings: list[str] = []
    checked_links = 0
    rules: dict[str, str] = {}

    for rel in CHECKED_DOCS:
        path = ROOT / rel
        if not path.exists():
            errors.append(f"ACTIVE-DOC-001 现行规范缺失：{rel}")
            continue
        text = path.read_text(encoding="utf-8")
        if not text.strip():
            errors.append(f"ACTIVE-DOC-001 现行规范为空：{rel}")
            continue

        for target in iter_markdown_links(text):
            checked_links += 1
            if target.startswith("/") or target.startswith("~"):
                errors.append(f"DOC-LINK-001 {rel} 使用非相对链接：{target}")
                continue
            resolved = (path.parent / target).resolve()
            try:
                resolved.relative_to(ROOT.resolve())
            except ValueError:
                errors.append(f"DOC-LINK-001 {rel} 链接越界：{target}")
                continue
            if not resolved.exists():
                errors.append(f"DOC-LINK-001 {rel} 链接不存在：{target}")

        for lineno, line in enumerate(text.splitlines(), 1):
            match = RULE_ROW.match(line)
            if match:
                rule_id = match.group(1)
                owner = f"{rel}:{lineno}"
                if rule_id in rules:
                    errors.append(
                        f"DOC-RULE-001 规则编号重复 `{rule_id}`：{rules[rule_id]} 与 {owner}"
                    )
                else:
                    rules[rule_id] = owner
            if rel not in ACTIVE_DOCS:
                continue
            if any(marker in line for marker in STALE_MARKERS):
                # 历史迁移说明里可以提到旧标记；只有非说明性引用才告警。
                if not any(word in line for word in ("旧", "撤销", "不再", "删除", "迁移", "归档")):
                    warnings.append(f"STALE-MARKER {rel}:{lineno} 含旧口径标记：{line.strip()[:120]}")

    index = ROOT / INDEX_DOC
    if not index.exists():
        errors.append(f"DOC-LINK-001 总索引缺失：{INDEX_DOC}")
    else:
        text = index.read_text(encoding="utf-8")
        for target in iter_markdown_links(text):
            checked_links += 1
            if target.startswith(("#", "http://", "https://", "mailto:")):
                continue
            resolved = (index.parent / target).resolve()
            if not resolved.exists():
                errors.append(f"DOC-LINK-001 {INDEX_DOC} 链接不存在：{target}")

    result = {
        "gate": "doc_gate",
        "version": "v1.1",
        "active_docs": len(ACTIVE_DOCS),
        "supplementary_docs": len(SUPPLEMENTARY_DOCS),
        "checked_docs": len(CHECKED_DOCS),
        "checked_links": checked_links,
        "declared_rules": len(rules),
        "errors": errors,
        "warnings": warnings,
        "errors_count": len(errors),
        "warnings_count": len(warnings),
    }
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        print(
            f"doc_gate v1.1: active_docs={len(ACTIVE_DOCS)} supplementary={len(SUPPLEMENTARY_DOCS)} docs={len(CHECKED_DOCS)} links={checked_links} "
            f"rules={len(rules)} errors={len(errors)} warnings={len(warnings)}"
        )
        for item in warnings:
            print("WARN:", item)
        for item in errors:
            print("ERROR:", item)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
