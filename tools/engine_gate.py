#!/usr/bin/env python3
"""引擎切片架构门禁（v2.1 / XY-DOC-000 / XY-ENG-002 / XY-ARCH-007）。

检查项（v2.1：11 个目标 `xy-reader-*` crate + 2 壳 `apps/reader-desktop` / `apps/xy-doctor`；CI 与本地同一脚本）：
  - 硬约束：members 白名单、依赖矩阵、平台隔离、旧 `xy-*` 归零、禁用万能文件/目录、壳层边界；
  - 规模告警：不再按行数成败；生产 Rust >600 行告警、>800 行评审，测试/示例 >800 行告警；
  G1 workspace.members 白名单：只允许 11 个目标 crate（`crates/xy-reader-*`）+ `apps/xy-doctor` + `spikes/*`；
     `apps/reader-desktop` 为独立 workspace（自带 Cargo.toml [workspace]），由壳层检查覆盖；旧工具链 crate 不得回潮
  G2 目标 crate 默认依赖矩阵：
     model 零内部依赖；rule/js/net/store/text/local → model；render → model+text（M5-4 排版依赖）；
     source → model+rule；platform → model+text（另允许 net/store 方向，M5-4 字体注册表依赖 text）；
     app → model（`test-support` 可选实现依赖仅限非默认 feature，默认构建不得启用）；
     任何成员不得依赖旧 `xy-*` 或非目标 `xy-reader-*`
  G3 内部开发依赖白名单（source dev 允许 xy-reader-js；app dev 允许自身 test-support）
  G4 平台源码条件（`cfg(target_os)` / `cfg!` / `#[cfg(windows)]` 等）：仅 `xy-reader-platform` 允许；
     排除 `apps/browser-assist`（Windows sidecar）；Cargo `[target.'cfg(...)']` 依赖表不进入源码检查
  G6 禁止万能文件：utils.rs / helpers.rs / common.rs / misc.rs（含同名目录下的 .rs）
  G7 旧引擎/旧 `xy-*` 依赖边为 0（root 成员、apps/xy-doctor、apps/reader-desktop 均检查）
  G8 11 个目标 crate 与 `apps/xy-doctor` 必须在 members；11 个目标 crate 必须位于 `crates/<name>/`
  G9 旧 crate 已退场校验：`crates/` 下不存在旧 `xy-*` 目录；`apps/reader-slice` 旧目录不存在
  G10 壳层检查：`apps/reader-desktop`（包名 `xingyue-reader-desktop`）与 `apps/xy-doctor`（包名 `xy-doctor`）
     只能依赖目标 11 个 `xy-reader-*`，不得依赖旧 `xy-*`
  G11 Binder I/O 边界：`apps/reader-desktop/src/bindings/**/*.rs` 生产文件不得直接引用网络/文件 I/O
  G5 为规模报告：不形成硬失败，输出 warnings / size_warnings / top_large_files。

用法：
    python3 tools/engine_gate.py            # 检查根 workspace + 2 壳
    python3 tools/engine_gate.py --json     # 机器可读输出
退出码：0 通过（允许规模告警）；1 有 error；2 参数/环境错误。
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

try:
    import tomllib  # Python 3.11+
except ModuleNotFoundError:  # Ubuntu 22.04 runner 默认 Python 3.10
    import tomli as tomllib  # type: ignore[no-redef]

ROOT = Path(__file__).resolve().parents[1]

ENGINE_CRATES = (
    "xy-reader-model",
    "xy-reader-text",
    "xy-reader-local",
    "xy-reader-render",
    "xy-reader-rule",
    "xy-reader-js",
    "xy-reader-net",
    "xy-reader-source",
    "xy-reader-store",
)
APP_CRATE = "xy-reader-app"
PLATFORM_CRATE = "xy-reader-platform"
TARGET_CRATES = set(ENGINE_CRATES) | {APP_CRATE, PLATFORM_CRATE}

# 默认正常依赖（含非 optional 的 target.* 依赖）允许的内部 crate 集合。
INTERNAL_MATRIX: dict[str, set[str]] = {
    "xy-reader-model": set(),
    "xy-reader-rule": {"xy-reader-model"},
    "xy-reader-js": {"xy-reader-model"},
    "xy-reader-net": {"xy-reader-model"},
    "xy-reader-text": {"xy-reader-model"},
    "xy-reader-local": {"xy-reader-model"},
    # M5-4：排版渲染依赖文本层测量/分段。
    "xy-reader-render": {"xy-reader-model", "xy-reader-text"},
    "xy-reader-store": {"xy-reader-model"},
    "xy-reader-source": {"xy-reader-model", "xy-reader-rule"},
    # 计划方向 model + net + store；M5-4 字体注册表实际依赖 text（已在 XY-IMPL-055/057 登记）。
    "xy-reader-platform": {
        "xy-reader-model",
        "xy-reader-net",
        "xy-reader-store",
        "xy-reader-text",
    },
    "xy-reader-app": {"xy-reader-model"},
}
# 内部 dev-dependencies 白名单（测试专用；不得进入默认正常依赖）。
DEV_INTERNAL_ALLOW: dict[str, set[str]] = {
    "xy-reader-source": {"xy-reader-js"},
}
# app 的 `test-support` 可选实现依赖：只允许由非默认 feature 启用。
APP_TEST_SUPPORT_OPTIONAL = {
    "xy-reader-store",
    "xy-reader-platform",
    "xy-reader-rule",
    "xy-reader-js",
    "xy-reader-net",
    "xy-reader-source",
    "xy-reader-text",
    "xy-reader-local",
}
# 壳层：路径 -> 期望包名。
SHELLS: dict[str, str] = {
    "apps/reader-desktop": "xingyue-reader-desktop",
    "apps/xy-doctor": "xy-doctor",
}
# 已退场的旧 crate 名（黑名单：不得作为目录/成员/依赖出现）。
LEGACY_CRATES = {
    "xy-cli",
    "xy-source",
    "xy-rule",
    "xy-js",
    "xy-net",
    "xy-domain",
    "xy-storage",
    "xy-text",
    "xy-local",
    "xy-render",
    "xy-reader",
    "xy-reader-core",
    "xy-reader-data",
    "xy-reader-feature",
    "xy-reader-host",
}
BANNED_STEMS = {"utils", "helpers", "common", "misc"}
BANNED_DIRS = {"utils", "helpers", "common", "misc"}

# 规模仅作维护信号（XY-DOC-000 / XY-ENG-002）；不参与阻断。
RUST_PRODUCTION_WARN_LINES = 600
RUST_PRODUCTION_REVIEW_LINES = 800
RUST_TEST_WARN_LINES = 800
TOP_LARGE_FILES = 15
PLATFORM_TOKENS = re.compile(r"\b(?:target_os\s*=|windows\b|macos\b|android\b|unix\b)")
QUOTED_TEXT = re.compile(r'"[^"]*"|\'[^\']*\'')
BINDER_IO_PATTERNS = (
    "xy_reader_net",
    "NetHttpFetcher",
    "NetClient",
    "std::fs",
    "std::net",
    "File::",
    "OpenOptions",
)


def has_platform_cfg(text: str) -> bool:
    """检测源码中的平台条件编译（支持 cfg!/cfg 与嵌套括号；忽略字符串字面量）。"""
    for match in re.finditer(r"\bcfg!?\s*\(", text):
        depth = 0
        start = match.end() - 1
        end = None
        for index in range(start, len(text)):
            ch = text[index]
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
                if depth == 0:
                    end = index
                    break
        if end is None:
            continue
        content = QUOTED_TEXT.sub("", text[start + 1 : end])
        if PLATFORM_TOKENS.search(content):
            return True
    return False


def is_test_or_example(rel_path: str) -> bool:
    """测试/基准/示例文件；其余源码按生产文件报告。"""
    parts = set(Path(rel_path).parts)
    return bool(parts & {"tests", "benches", "examples"})


def load_toml(path: Path) -> dict:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        raise SystemExit(f"[engine_gate] 解析失败 {path}: {exc}")


def _section_entries(table: object) -> dict[str, dict]:
    """规范化一个依赖表：返回 {包名: 条目字典}。"""
    out: dict[str, dict] = {}
    if not isinstance(table, dict):
        return out
    for key, value in table.items():
        entry = value if isinstance(value, dict) else {}
        name = str(entry.get("package") or key)
        out[name] = entry
    return out


def dep_sections(data: dict) -> dict[str, dict[str, dict]]:
    """收集 dependencies / dev-dependencies / build-dependencies 与 target.* 对应段。"""
    merged = {
        "dependencies": _section_entries(data.get("dependencies")),
        "dev": _section_entries(data.get("dev-dependencies")),
        "build": _section_entries(data.get("build-dependencies")),
    }
    for _tname, tval in (data.get("target") or {}).items():
        if not isinstance(tval, dict):
            continue
        merged["dependencies"].update(_section_entries(tval.get("dependencies")))
        merged["dev"].update(_section_entries(tval.get("dev-dependencies")))
        merged["build"].update(_section_entries(tval.get("build-dependencies")))
    return merged


def all_dep_names(data: dict) -> set[str]:
    names: set[str] = set()
    for section in dep_sections(data).values():
        names |= set(section)
    return names


def is_legacy(name: str) -> bool:
    return name in LEGACY_CRATES or (name.startswith("xy-") and not name.startswith("xy-reader-"))


def main() -> int:
    ap = argparse.ArgumentParser(
        description="引擎切片架构门禁（v2.1 / XY-DOC-000 / XY-ENG-002 / XY-ARCH-007）"
    )
    ap.add_argument("--json", action="store_true", help="机器可读 JSON 输出")
    args = ap.parse_args()

    root_toml = ROOT / "Cargo.toml"
    if not root_toml.exists():
        print("[engine_gate] 找不到根 Cargo.toml", file=sys.stderr)
        return 2
    root = load_toml(root_toml)
    members = list((root.get("workspace") or {}).get("members") or [])
    member_info: dict[str, tuple[str, str]] = {}
    for m in members:
        path = ROOT / m / "Cargo.toml"
        pkg = load_toml(path).get("package", {}).get("name", Path(m).name) if path.exists() else Path(m).name
        member_info[pkg] = (m, pkg)

    errors: list[str] = []
    warnings: list[str] = []
    size_warnings: list[dict[str, object]] = []
    large_files: list[dict[str, object]] = []


    def report_size(rel: str, lines: int, *, test_like: bool) -> None:
        large_files.append({"path": rel, "lines": lines, "kind": "test" if test_like else "production"})
        if test_like:
            if lines > RUST_TEST_WARN_LINES:
                size_warnings.append(
                    {
                        "rule": "SIZE-RS-002",
                        "severity": "warn",
                        "path": rel,
                        "lines": lines,
                        "kind": "test",
                        "message": f"{rel} 行数 {lines} 超过测试文件告警线 {RUST_TEST_WARN_LINES}",
                    }
                )
                warnings.append(f"SIZE-RS-002 {rel} 行数 {lines} 超过测试文件告警线 {RUST_TEST_WARN_LINES}")
            return
        if lines > RUST_PRODUCTION_REVIEW_LINES:
            size_warnings.append(
                {
                    "rule": "SIZE-RS-001",
                    "severity": "review",
                    "path": rel,
                    "lines": lines,
                    "kind": "production",
                    "message": f"{rel} 行数 {lines} 超过评审线 {RUST_PRODUCTION_REVIEW_LINES}，建议拆分评审",
                }
            )
            warnings.append(f"SIZE-RS-001 {rel} 行数 {lines} 超过评审线 {RUST_PRODUCTION_REVIEW_LINES}，建议拆分评审")
        elif lines > RUST_PRODUCTION_WARN_LINES:
            size_warnings.append(
                {
                    "rule": "SIZE-RS-001",
                    "severity": "warn",
                    "path": rel,
                    "lines": lines,
                    "kind": "production",
                    "message": f"{rel} 行数 {lines} 超过告警线 {RUST_PRODUCTION_WARN_LINES}",
                }
            )
            warnings.append(f"SIZE-RS-001 {rel} 行数 {lines} 超过告警线 {RUST_PRODUCTION_WARN_LINES}")

    # G1: members 白名单（11 目标 crate + apps/xy-doctor + spikes/*）
    allowed_member_paths = {f"crates/{name}" for name in TARGET_CRATES} | {"apps/xy-doctor"}
    for m in members:
        norm = m.replace("\\", "/").rstrip("/")
        if norm.startswith("spikes/"):
            continue
        if norm not in allowed_member_paths:
            errors.append(
                f"G1 workspace.members 含白名单之外的成员：{m}（只允许 crates/xy-reader-* 11 个 + apps/xy-doctor + spikes/*）"
            )
        tail = Path(norm).name
        if tail in LEGACY_CRATES:
            errors.append(f"G1 workspace.members 仍含已退场的旧 crate：{m}")
        if tail.startswith("xy-reader-") and tail not in TARGET_CRATES:
            errors.append(f"G1 workspace.members 含未批准的 xy-reader-* crate：{m}")

    # G8: 11 个目标 crate + apps/xy-doctor 均须在 members 且位于约定目录
    member_paths_norm = {m.replace("\\", "/").rstrip("/") for m in members}
    for name in sorted(TARGET_CRATES):
        if name not in member_info:
            errors.append(f"G8 目标 crate {name} 不在 workspace.members")
        if f"crates/{name}" not in member_paths_norm:
            errors.append(f"G8 目标 crate {name} 未位于 crates/{name}/ 且登记为 member")
    if "xy-doctor" not in member_info or "apps/xy-doctor" not in member_paths_norm:
        errors.append("G8 壳层 apps/xy-doctor 必须作为根 workspace 成员登记")

    # G9: 旧 crate 已退场校验
    crates_dir = ROOT / "crates"
    if crates_dir.is_dir():
        for entry in sorted(crates_dir.iterdir()):
            if entry.is_dir() and entry.name in LEGACY_CRATES:
                errors.append(f"G9 旧 crate 目录仍存在：crates/{entry.name}")
    if (ROOT / "apps" / "reader-slice").exists():
        errors.append("G9 旧目录 apps/reader-slice 仍存在（M5-6 应已改名为 apps/reader-desktop）")

    # G2/G3/G4/G5/G6：11 个目标 crate
    target_stats: dict[str, dict[str, int]] = {}
    for name in sorted(TARGET_CRATES):
        crate_dir = ROOT / "crates" / name
        cargo_path = crate_dir / "Cargo.toml"
        if not cargo_path.exists():
            errors.append(f"G8 目标 crate 缺失目录或 Cargo.toml：crates/{name}")
            continue
        data = load_toml(cargo_path)
        sections = dep_sections(data)
        normal = dict(sections["dependencies"])
        normal.update(sections["build"])
        dev = dict(sections["dev"])
        all_deps = set(normal) | set(dev)

        old_hits = sorted(d for d in all_deps if is_legacy(d))
        if old_hits:
            errors.append(f"G2 {name} 依赖了已退场/非目标 xy-* crate：{old_hits}")
        foreign_new = sorted(
            d for d in all_deps if d.startswith("xy-reader-") and d not in TARGET_CRATES
        )
        if foreign_new:
            errors.append(f"G2 {name} 依赖了非目标 xy-reader-* crate：{foreign_new}")

        non_optional = {
            dep
            for dep, entry in normal.items()
            if dep.startswith("xy-reader-") and not entry.get("optional", False)
        }
        optional = {
            dep
            for dep, entry in normal.items()
            if dep.startswith("xy-reader-") and entry.get("optional", False)
        }
        allowed_default = INTERNAL_MATRIX[name]
        extra = sorted(non_optional - allowed_default)
        if extra:
            errors.append(
                f"G3 {name} 默认内部依赖超出矩阵 {sorted(allowed_default)}：{extra}"
            )
        if optional:
            if name != APP_CRATE:
                errors.append(f"G3 {name} 不得声明 optional 内部依赖：{sorted(optional)}")
            else:
                unexpected = sorted(optional - APP_TEST_SUPPORT_OPTIONAL)
                if unexpected:
                    errors.append(f"G3 {APP_CRATE} optional 内部依赖不在 test-support 白名单：{unexpected}")
                features = data.get("features") or {}
                test_support = set(features.get("test-support") or [])
                default_features = set(features.get("default") or [])
                for dep in sorted(optional):
                    if f"dep:{dep}" not in test_support:
                        errors.append(f"G3 {APP_CRATE} optional 依赖 {dep} 未绑定到非默认 test-support feature")
                    if f"dep:{dep}" in default_features or dep in default_features:
                        errors.append(f"G3 {APP_CRATE} 的 optional 依赖 {dep} 不得由默认 feature 启用")
        if name == APP_CRATE:
            if non_optional != {"xy-reader-model"}:
                errors.append(
                    f"G3 {APP_CRATE} 默认正常依赖的内部 crate 只允许 ['xy-reader-model']，实际 {sorted(non_optional)}"
                )
        dev_internal = {d for d in dev if d.startswith("xy-reader-")}
        allowed_dev = allowed_default | DEV_INTERNAL_ALLOW.get(name, set()) | ({name} if name == APP_CRATE else set())
        bad_dev = sorted(dev_internal - allowed_dev)
        if bad_dev:
            errors.append(f"G3 {name} dev-dependencies 内部 crate 超出允许集 {sorted(allowed_dev)}：{bad_dev}")

        # G4/G5/G6 源码
        rs_files = sorted(p for p in crate_dir.rglob("*.rs") if "target" not in p.parts)
        max_lines = 0
        for p in rs_files:
            rel = p.relative_to(ROOT).as_posix()
            lines = len(p.read_text(encoding="utf-8").splitlines())
            max_lines = max(max_lines, lines)
            report_size(rel, lines, test_like=is_test_or_example(rel))
            if p.stem.lower() in BANNED_STEMS:
                errors.append(f"G6 {rel} 使用禁用万能文件名 {p.name}")
            if BANNED_DIRS & {part.lower() for part in p.parts}:
                errors.append(f"G6 {rel} 位于禁用万能目录（utils/helpers/common/misc）")
            text = p.read_text(encoding="utf-8")
            if name != PLATFORM_CRATE and has_platform_cfg(text):
                errors.append(f"G4 {rel} 含平台条件编译（只允许 {PLATFORM_CRATE}）")
        target_stats[name] = {"files": len(rs_files), "max_lines": max_lines}

    # G7: 根 members（含 apps/xy-doctor）不得依赖旧 crate
    for name, (path_str, _pkg) in sorted(member_info.items()):
        norm = path_str.replace("\\", "/").rstrip("/")
        if norm.startswith("spikes/"):
            continue
        cargo_path = ROOT / path_str / "Cargo.toml"
        if not cargo_path.exists():
            continue
        deps = all_dep_names(load_toml(cargo_path))
        hit = sorted(d for d in deps if is_legacy(d))
        if hit:
            errors.append(f"G7 {name} 仍依赖已退场的旧 crate：{hit}")

    # G10: 壳层检查（apps/reader-desktop 独立 workspace + apps/xy-doctor 根成员）
    shell_stats: dict[str, dict[str, object]] = {}
    for rel_path, expected_name in SHELLS.items():
        shell_dir = ROOT / rel_path
        cargo_path = shell_dir / "Cargo.toml"
        if not cargo_path.exists():
            errors.append(f"G10 壳层缺失：{rel_path}/Cargo.toml")
            continue
        data = load_toml(cargo_path)
        pkg_name = data.get("package", {}).get("name")
        if pkg_name != expected_name:
            errors.append(f"G10 {rel_path} 包名应为 {expected_name}，实际 {pkg_name}")
        deps = all_dep_names(data)
        old_hits = sorted(d for d in deps if is_legacy(d))
        if old_hits:
            errors.append(f"G7 {rel_path} 直接依赖已退场的旧 crate：{old_hits}")
        foreign = sorted(
            d for d in deps if d.startswith("xy-reader-") and d not in TARGET_CRATES
        )
        if foreign:
            errors.append(f"G10 {rel_path} 依赖了非目标 xy-reader-* crate：{foreign}")
        shell_rs = sorted(p for p in shell_dir.rglob("*.rs") if "target" not in p.parts)
        max_lines = 0
        for p in shell_rs:
            rel = p.relative_to(ROOT).as_posix()
            lines = len(p.read_text(encoding="utf-8").splitlines())
            max_lines = max(max_lines, lines)
            report_size(rel, lines, test_like=is_test_or_example(rel))
            if p.stem.lower() in BANNED_STEMS:
                errors.append(f"G6 {rel} 使用禁用万能文件名 {p.name}")
            if BANNED_DIRS & {part.lower() for part in p.parts}:
                errors.append(f"G6 {rel} 位于禁用万能目录（utils/helpers/common/misc）")
            text = p.read_text(encoding="utf-8")
            if has_platform_cfg(text):
                errors.append(f"G4 {rel} 含平台条件编译（只允许 {PLATFORM_CRATE} 或 browser-assist sidecar）")
        shell_stats[rel_path] = {"package": expected_name, "files": len(shell_rs), "max_lines": max_lines}

    # G11: Binder 生产文件不得直接做网络/文件 I/O（ARCH-BINDER-001）
    binder_dir = ROOT / "apps" / "reader-desktop" / "src" / "bindings"
    binder_checked = 0
    binder_errors = 0
    if binder_dir.is_dir():
        for p in sorted(binder_dir.rglob("*.rs")):
            if "target" in p.parts or p.name.endswith("_tests.rs"):
                continue
            rel = p.relative_to(ROOT).as_posix()
            binder_checked += 1
            text = p.read_text(encoding="utf-8")
            hits = [pattern for pattern in BINDER_IO_PATTERNS if pattern in text]
            if hits:
                binder_errors += 1
                errors.append(f"G11 {rel} 直接网络/文件 I/O（ARCH-BINDER-001）：{hits}")

    large_files.sort(key=lambda item: (-int(item["lines"]), str(item["path"])))
    result = {
        "gate": "engine_gate",
        "version": "v2.1",
        "target_crates": sorted(TARGET_CRATES),
        "engine_stats": target_stats,
        "shells": shell_stats,
        "binder_io": {"checked_files": binder_checked, "errors_count": binder_errors},
        "members": len(members),
        "size_policy": {
            "production_warn_lines": RUST_PRODUCTION_WARN_LINES,
            "production_review_lines": RUST_PRODUCTION_REVIEW_LINES,
            "test_warn_lines": RUST_TEST_WARN_LINES,
        },
        "size_warnings": size_warnings,
        "top_large_files": large_files[:TOP_LARGE_FILES],
        "errors": errors,
        "warnings": warnings,
        "errors_count": len(errors),
        "warnings_count": len(warnings),
    }
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        print(
            f"[engine_gate] v2.1 members={len(members)} "
            f"target_crates={len(target_stats)}/11 shells={sorted(shell_stats)}"
        )
        for w in warnings:
            print("WARN", w)
        for e in errors:
            print("ERROR", e)
        print(f"[engine_gate] errors={len(errors)} warnings={len(warnings)}")
    return 0 if not errors else 1


if __name__ == "__main__":
    raise SystemExit(main())
