#!/usr/bin/env python3
"""W1-R2 UI 边界门禁（XY-ENG-002 §4 / XY-AUDIT-002 R2-06）。

只在独立桌面壳 `apps/reader-desktop`（M5-6 由 `apps/reader-slice` 改名）上检查新增硬约束：
1. Cargo.toml 不允许依赖旧 xy-text/xy-local/xy-render（M5-4 起改用 xy-reader-text/local/render）；
   M5-2 起允许壳层组合根依赖 xy-reader-platform（XY-PLAN-014 M5-2）；
2. src 不允许直接引用旧 xy_text/xy_local/xy_render；允许壳层使用新基线 xy-reader-text/local/render；
   xy_reader_platform 仅允许在 `src/composition/` 组合根内引用，页面/bindings/shell/AppState 等 UI 代码仍不得直接引用；
3. src/bindings 不允许 `let _ =` 吞错；
4. src 不允许 `#![allow(dead_code)]`；
5. ui/app.slint 根壳不得再增长（VS-17 R2-02 拆分后冻结上限 760 行，实测 630 行，上限不突破）；
6. 除 ui/theme.slint 外，页面/组件不得硬编码颜色（#RGB/#RGBA/#RRGGBB/#RRGGBBAA）与字号字面量
   `font-size: <number>px`；必须使用 Theme.* token（VS-19 全局主题/字号缩放）。
"""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1] / "apps" / "reader-desktop"
errors: list[str] = []
warnings: list[str] = []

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

app_slint = ROOT / "ui" / "app.slint"
lines = len(app_slint.read_text(encoding="utf-8").splitlines())
limit = 760
if lines > limit:
    errors.append(f"ui/app.slint 行数 {lines} 超过冻结上限 {limit}（存量只降不升）")
elif lines == limit:
    warnings.append(f"ui/app.slint 行数 {lines} 已达冻结上限 {limit}")

# 设计 token 只允许出现在 theme.slint；页面/组件必须通过 Theme.* 引用，禁止硬编码颜色与字号字面量。
HEX_COLOR = re.compile(r"#[0-9A-Fa-f]{3,8}\b")
FONT_LITERAL = re.compile(r"(?<![\w-])font-size:\s*\d+px")
for path in ROOT.joinpath("ui").rglob("*.slint"):
    if path.name == "theme.slint":
        continue
    text = path.read_text(encoding="utf-8")
    rel = path.relative_to(ROOT)
    if HEX_COLOR.search(text):
        errors.append(f"{rel} 含硬编码颜色，应使用 Theme.* token")
    if FONT_LITERAL.search(text):
        errors.append(f"{rel} 含 font-size 字面量，应使用 Theme.font-* token")

print(f"ui_gate: app.slint={lines} 行；errors={len(errors)} warnings={len(warnings)}")
for item in warnings:
    print("WARN:", item)
for item in errors:
    print("ERROR:", item)
sys.exit(1 if errors else 0)
