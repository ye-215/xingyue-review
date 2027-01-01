#!/usr/bin/env python3
"""UI 边界门禁与 Slint 规模报告（v2.0 / XY-DOC-000 / XY-ENG-002 / XY-ARCH-008）。

硬约束（违反即失败）：
1. Cargo.toml 不允许依赖旧 xy-text/xy-local/xy-render；
2. src 不允许直接引用旧 xy_text/xy_local/xy_render；xy_reader_platform 仅允许在 `src/composition/` 引用；
3. src/bindings 不允许 `let _ =` 吞错；
4. src 不允许 `#![allow(dead_code)]`；
5. 除 `ui/theme.slint` 外，页面/组件不得硬编码颜色或 `font-size: <N>px` 字面量。

规模告警（不阻断，由 `XY-ENG-002` 的 SIZE-UI 规则定义）：
- `ui/app.slint` >800 行告警；
- 任一 `ui/**/*.slint` >800 行告警、>1200 行进入拆分评审；
- 行数不再是冻结上限，根壳结构仍要求只做 RouteHost、主题与浮层装配（人工评审）。
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "apps" / "reader-desktop"
UI_DIR = ROOT / "ui"
SLINT_WARN_LINES = 800
SLINT_REVIEW_LINES = 1200
APP_SLINT_WARN_LINES = 800

HEX_COLOR = re.compile(r"#[0-9A-Fa-f]{3,8}\b")
FONT_LITERAL = re.compile(r"(?<![\w-])font-size:\s*\d+px")


def main() -> int:
    ap = argparse.ArgumentParser(description="UI 边界门禁与 Slint 规模报告（v2.0）")
    ap.add_argument("--json", action="store_true", help="机器可读 JSON 输出")
    args = ap.parse_args()

    errors: list[str] = []
    warnings: list[str] = []
    size_warnings: list[dict[str, object]] = []
    slint_sizes: list[dict[str, object]] = []

    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    for banned in ("xy-text", "xy-local", "xy-render"):
        if banned in cargo:
            errors.append(f"Cargo.toml 仍依赖旧 {banned}")

    src = ROOT / "src"
    composition = src / "composition"
    for path in src.rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        in_composition = composition in path.parents
        for token in ("xy_reader_platform", "xy_text", "xy_local", "xy_render"):
            if token == "xy_reader_platform" and in_composition:
                continue
            if token in text:
                errors.append(f"{path.relative_to(ROOT)} 直接引用 {token}")
        if "#![allow(dead_code)]" in text:
            errors.append(f"{path.relative_to(ROOT)} 含 #![allow(dead_code)]")

    bindings = src / "bindings"
    for path in bindings.rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        if re.search(r"let\s+_\s*=", text):
            errors.append(f"{path.relative_to(ROOT)} 含 `let _ =` 吞错")

    app_slint = UI_DIR / "app.slint"
    slint_files = sorted(UI_DIR.rglob("*.slint"))
    app_lines = 0
    for path in slint_files:
        lines = len(path.read_text(encoding="utf-8").splitlines())
        rel = path.relative_to(ROOT).as_posix()
        slint_sizes.append({"path": rel, "lines": lines})
        if path == app_slint:
            app_lines = lines
            if lines > APP_SLINT_WARN_LINES:
                item = {
                    "rule": "SIZE-SHELL-001",
                    "severity": "warn",
                    "path": rel,
                    "lines": lines,
                    "message": f"{rel} 行数 {lines} 超过根壳告警线 {APP_SLINT_WARN_LINES}",
                }
                size_warnings.append(item)
                warnings.append(f"SIZE-SHELL-001 {item['message']}")
        if lines > SLINT_REVIEW_LINES:
            item = {
                "rule": "SIZE-UI-001",
                "severity": "review",
                "path": rel,
                "lines": lines,
                "message": f"{rel} 行数 {lines} 超过评审线 {SLINT_REVIEW_LINES}，建议拆分评审",
            }
            size_warnings.append(item)
            warnings.append(f"SIZE-UI-001 {item['message']}")
        elif lines > SLINT_WARN_LINES:
            item = {
                "rule": "SIZE-UI-001",
                "severity": "warn",
                "path": rel,
                "lines": lines,
                "message": f"{rel} 行数 {lines} 超过告警线 {SLINT_WARN_LINES}",
            }
            size_warnings.append(item)
            warnings.append(f"SIZE-UI-001 {item['message']}")

    # 设计 token 只允许出现在 theme.slint；页面/组件必须通过 Theme.* 引用，禁止硬编码颜色与字号字面量。
    for path in slint_files:
        if path.name == "theme.slint":
            continue
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(ROOT)
        if HEX_COLOR.search(text):
            errors.append(f"{rel} 含硬编码颜色，应使用 Theme.* token")
        if FONT_LITERAL.search(text):
            errors.append(f"{rel} 含 font-size 字面量，应使用 Theme.font-* token")

    slint_sizes.sort(key=lambda item: (-int(item["lines"]), str(item["path"])))
    result = {
        "gate": "ui_gate",
        "version": "v2.0",
        "app_slint_lines": app_lines,
        "size_policy": {
            "app_slint_warn_lines": APP_SLINT_WARN_LINES,
            "slint_warn_lines": SLINT_WARN_LINES,
            "slint_review_lines": SLINT_REVIEW_LINES,
        },
        "slint_sizes": slint_sizes,
        "size_warnings": size_warnings,
        "errors": errors,
        "warnings": warnings,
        "errors_count": len(errors),
        "warnings_count": len(warnings),
    }
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        print(
            f"ui_gate v2.0: app.slint={app_lines} 行；"
            f"errors={len(errors)} warnings={len(warnings)}"
        )
        for item in warnings:
            print("WARN:", item)
        for item in errors:
            print("ERROR:", item)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
