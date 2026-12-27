#!/usr/bin/env python3
"""只读盘点 Slint 全局/根窗口回调与 Rust Binder `on_*` 注册情况（排查阶段 0，不修改业务代码）。"""

from __future__ import annotations

import pathlib
import re
import sys


def snake(name: str) -> str:
    return name.replace("-", "_")


def main() -> int:
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".") / "apps/reader-desktop"
    ui_dir = root / "ui"
    src_dir = root / "src"
    globals_cb: dict[str, list[str]] = {}
    for file in sorted(ui_dir.rglob("*.slint")):
        text = file.read_text()
        for match in re.finditer(r"export\s+global\s+(\w+)\s*\{(.*?)\n\}", text, re.S):
            name, body = match.group(1), match.group(2)
            callbacks = [snake(x) for x in re.findall(r"^\s*callback\s+([\w-]+)", body, re.M)]
            if callbacks:
                globals_cb.setdefault(name, []).extend(callbacks)

    app_text = (ui_dir / "app.slint").read_text()
    root_match = re.search(
        r"export component ReaderSliceWindow inherits Window \{(.*)", app_text, re.S
    )
    root_callbacks = (
        [snake(x) for x in re.findall(r"^\s*callback\s+([\w-]+)", root_match.group(1), re.M)]
        if root_match
        else []
    )

    rust_text = "\n".join(p.read_text() for p in src_dir.rglob("*.rs"))
    handlers = set(re.findall(r"\.on_([a-z0-9_]+)\s*\(", rust_text))

    print(f"root Callback count: {len(root_callbacks)}")
    print(f"root unbound: {[c for c in root_callbacks if c not in handlers]}")
    total = 0
    for name in sorted(globals_cb):
        callbacks = globals_cb[name]
        unbound = [c for c in callbacks if c not in handlers]
        total += len(callbacks)
        print(f"{name}: callbacks={len(callbacks)} unbound={len(unbound)}")
        if unbound:
            print(f"  unbound names: {unbound}")
    print(f"global Callback total: {total}")
    print(f"rust handler names: {len(handlers)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())