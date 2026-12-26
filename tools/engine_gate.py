#!/usr/bin/env python3
"""引擎切片架构门禁（XY-PLAN-014 E1 / M5-5 旧引擎退场 / XY-ENG-002 §2.3 / XY-ARCH-007 §2.7）。

检查项（E1 起，CI 与本地同一脚本；M5-5 起旧引擎与 Legacy 适配已全部删除）：
  G1 workspace.members 白名单：只允许 1.0 前引擎 crate
     （xy-reader-model / xy-reader-text / xy-reader-local / xy-reader-render /
      xy-reader-rule / xy-reader-js / xy-reader-net / xy-reader-source / xy-reader-store）
     + M5-2 应用层 crate（xy-reader-app）+ spikes/*；旧工具链 crate 已于 M5-5 移出
  G2 新引擎 crate 不依赖任何旧 xy-*（xy-rule/xy-js/xy-net/xy-source/xy-domain/xy-storage/xy-text/xy-local/xy-render/xy-reader/xy-cli）
     且不依赖 xy-reader-data/platform/feature/host/... 等非引擎新基线 crate
  G3 新引擎 crate 内部依赖矩阵：model 零内部依赖；text→model；local→model；render→model+text；
     rule→model；js→model(+net)；net→model；source→model+rule；store→model（dev-dependencies 允许 js）
  G4 新引擎 crate 源码不含 cfg(target_os) / cfg(not(target_os)) 平台判断
  G5 新引擎 crate 新文件 ≤ 400 行（含 tests/benches 下的 .rs；逐文件告警+错误）
  G6 禁止万能文件：utils.rs / helpers.rs / common.rs / misc.rs（大小写不敏感，也不允许
     utils/helpers/common/misc 目录下的 .rs）
  G7 M5-5 起旧引擎四件与旧 xy-* 已从 members 删除，任何成员（含 apps/reader-slice 与
     xy-reader-app test-support）对旧引擎/旧 xy-* 的依赖边必须为 0；
     LEGACY_* 常量保留为退场旧名黑名单用于检测，不再作为放行白名单
  G9 xy-reader-app 默认（非 optional）正常依赖的内部 crate 只允许 xy-reader-model
  G8 新引擎 crate 必须出现在根 Cargo.toml 的 workspace.members 且位于 crates/<name>/（若存在）
     （xy-reader-app 同样检查）

用法：
    python3 tools/engine_gate.py            # 检查根 workspace + apps/reader-slice
    python3 tools/engine_gate.py --json     # 机器可读输出
退出码：0 通过；1 有 error；2 参数/环境错误。
"""
from __future__ import annotations

import argparse
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

ENGINE_CRATES = ("xy-reader-model", "xy-reader-text", "xy-reader-local", "xy-reader-render", "xy-reader-rule", "xy-reader-js", "xy-reader-net", "xy-reader-source", "xy-reader-store")
APP_CRATE = "xy-reader-app"
ENGINE_DEV_DEP_ALLOW = {
    "xy-reader-model": set(),
    # M5-4：旧 xy-text/xy-local/xy-render 迁入新基线文本、本地、渲染层，内部仅依赖 model（渲染另依赖 text）。
    "xy-reader-text": {"xy-reader-model"},
    "xy-reader-local": {"xy-reader-model"},
    "xy-reader-render": {"xy-reader-model", "xy-reader-text"},
    "xy-reader-rule": {"xy-reader-model"},
    "xy-reader-js": {"xy-reader-model", "xy-reader-net"},
    "xy-reader-net": {"xy-reader-model"},
    "xy-reader-source": {"xy-reader-model", "xy-reader-rule", "xy-reader-js"},
    # M5-3 存储层合并原 data/platform DB/备份/诊断实现；M5-4 已迁出 compat-ports，仅依赖 model。
    "xy-reader-store": {"xy-reader-model"},
}
# 迁移旧文件长度棘轮：既有超 400 行文件迁入 store/text/local/render 时保持不增长；
# 其余文件（含新增）仍严格遵守 ≤400。M5-4 文本/本地/渲染迁移沿用同类棘轮。
MIGRATED_OVER_400 = {
    "crates/xy-reader-store/src/explore/repository.rs": 508,
    "crates/xy-reader-store/src/database/stores/book_group_store.rs": 444,
    "crates/xy-reader-text/src/lib.rs": 1589,
    "crates/xy-reader-text/src/parley_continuous.rs": 526,
    "crates/xy-reader-text/src/parley_line.rs": 419,
    "crates/xy-reader-text/tests/golden.rs": 677,
    "crates/xy-reader-local/src/txt.rs": 503,
    "crates/xy-reader-render/src/lib.rs": 723,
    "crates/xy-reader-render/tests/render.rs": 478,
}
LEGACY_ENGINE = {"xy-rule", "xy-js", "xy-net", "xy-source"}
LEGACY_ENGINE_CARRIERS = set()  # M5-5：旧引擎已清零，不再有过渡承载层
# M5-5 已退场的旧工具链/旧业务 crate（黑名单，用于检测残留，不再作为放行白名单）
LEGACY_TOOLCHAIN = {"xy-cli", "xy-source", "xy-rule", "xy-js", "xy-net", "xy-domain", "xy-storage", "xy-reader", "xy-reader-core", "xy-reader-data", "xy-reader-feature", "xy-reader-host"}
# M5-5 保留的新基线系统能力 crate（去 source_bridge 后仍在 workspace）
PLATFORM_CRATE = "xy-reader-platform"
BANNED_STEMS = {"utils", "helpers", "common", "misc"}
BANNED_DIRS = {"utils", "helpers", "common", "misc"}
MAX_LINES = 400


def load_toml(path: Path) -> dict:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        raise SystemExit(f"[engine_gate] 解析失败 {path}: {exc}")


def dep_names(data: dict) -> set[str]:
    names: set[str] = set()
    for section in ("dependencies", "dev-dependencies", "build-dependencies"):
        table = data.get(section) or {}
        if isinstance(table, dict):
            for key, value in table.items():
                if isinstance(value, dict) and value.get("package"):
                    names.add(str(value["package"]))
                else:
                    names.add(key)
    # target-specific dependencies
    for _tname, tval in (data.get("target") or {}).items():
        if isinstance(tval, dict):
            for section in ("dependencies", "dev-dependencies", "build-dependencies"):
                names |= set((tval.get(section) or {}).keys())
    return names


def main() -> int:
    ap = argparse.ArgumentParser(description="引擎切片架构门禁（XY-ENG-002 v1.1 / XY-ARCH-007 v1.3 §2.7）")
    ap.add_argument("--json", action="store_true", help="机器可读 JSON 输出")
    args = ap.parse_args()

    root_toml = ROOT / "Cargo.toml"
    if not root_toml.exists():
        print("[engine_gate] 找不到根 Cargo.toml", file=sys.stderr)
        return 2
    root = load_toml(root_toml)
    members = list((root.get("workspace") or {}).get("members") or [])
    member_names = []
    member_paths = {}
    for m in members:
        p = ROOT / m / "Cargo.toml"
        if p.exists():
            pkg = load_toml(p).get("package", {}).get("name", Path(m).name)
        else:
            pkg = Path(m).name
        member_names.append(pkg)
        member_paths[pkg] = m

    errors: list[str] = []
    warnings: list[str] = []

    # G1: members 白名单：只允许 9 引擎 crate + app + platform + spikes/*；旧工具链不得再出现
    allowed_extra = set(ENGINE_CRATES) | {APP_CRATE, PLATFORM_CRATE}
    baseline_names = {n for n in member_names if not member_paths.get(n, "").startswith("spikes/")} - allowed_extra
    if baseline_names:
        errors.append(f"G1 workspace.members 含白名单之外的 crate：{sorted(baseline_names)}（M5-5 起只允许 {sorted(allowed_extra)} + spikes/*）")
    for m in members:
        name = Path(m).name
        if name in LEGACY_TOOLCHAIN or name in LEGACY_ENGINE:
            errors.append(f"G1 workspace.members 仍含已退场的旧 crate：{m}")
        if name.startswith("xy-reader-") and name not in allowed_extra:
            errors.append(f"G1 workspace.members 含未批准的 xy-reader-* crate：{m}")

    present_engine = [name for name in ENGINE_CRATES if (ROOT / "crates" / name / "Cargo.toml").exists()]
    for name in present_engine:
        if name not in member_names:
            errors.append(f"G8 引擎 crate {name} 存在于 crates/ 但不在 workspace.members")
    app_toml = ROOT / "crates" / APP_CRATE / "Cargo.toml"
    if app_toml.exists():
        if APP_CRATE not in member_names:
            errors.append(f"G8 应用层 crate {APP_CRATE} 存在于 crates/ 但不在 workspace.members")
        app_data = load_toml(app_toml)
        default_deps = []
        for key, value in (app_data.get("dependencies") or {}).items():
            if isinstance(value, dict) and value.get("optional"):
                continue
            default_deps.append(str(value.get("package")) if isinstance(value, dict) and value.get("package") else key)
        internal_default = {d for d in default_deps if d.startswith("xy-")}
        if internal_default != {"xy-reader-model"}:
            errors.append(f"G9 {APP_CRATE} 默认正常依赖的内部 crate 只允许 ['xy-reader-model']，实际 {sorted(internal_default)}")

    # G2/G3/G4/G5/G6：逐引擎 crate
    engine_stats = {}
    for name in present_engine:
        crate_dir = ROOT / "crates" / name
        data = load_toml(crate_dir / "Cargo.toml")
        deps = dep_names(data)
        # G2 禁止旧 xy-* 与非引擎新基线 crate（M5-4 起不再放行 store compat 可选旧依赖）
        bad_old = sorted(
            d for d in deps
            if d in LEGACY_TOOLCHAIN or (d.startswith("xy-") and not d.startswith("xy-reader-"))
        )
        if bad_old:
            errors.append(f"G2 {name} 依赖了旧/非引擎 crate：{bad_old}")
        bad_new = sorted(d for d in deps if d in {"xy-reader-data", "xy-reader-platform", "xy-reader-feature", "xy-reader-host", "xy-reader"})
        if bad_new:
            errors.append(f"G2 {name} 不得依赖新基线业务 crate：{bad_new}")
        # G3 内部矩阵
        internal = {d for d in deps if d.startswith("xy-reader-")}
        not_allowed = sorted(internal - ENGINE_DEV_DEP_ALLOW[name])
        if not_allowed:
            errors.append(f"G3 {name} 内部依赖超出矩阵 {sorted(ENGINE_DEV_DEP_ALLOW[name])}：{not_allowed}")
        # G4/G5/G6 源码
        rs_files = sorted(p for p in crate_dir.rglob("*.rs") if "target" not in p.parts)
        max_lines = 0
        for p in rs_files:
            rel = p.relative_to(ROOT)
            lines = len(p.read_text(encoding="utf-8").splitlines())
            max_lines = max(max_lines, lines)
            rel_text = str(rel).replace("\\", "/")
            baseline = MIGRATED_OVER_400.get(rel_text)
            if baseline is not None:
                if lines > baseline:
                    errors.append(f"G5 {rel} 迁移旧文件行数增长到 {lines}，超过基线 {baseline}")
            elif lines > MAX_LINES:
                errors.append(f"G5 {rel} 行数 {lines} 超过 {MAX_LINES}（新引擎 crate 新文件门禁）")
            if p.stem.lower() in BANNED_STEMS:
                errors.append(f"G6 {rel} 使用禁用万能文件名 {p.name}")
            if BANNED_DIRS & {part.lower() for part in p.parts}:
                errors.append(f"G6 {rel} 位于禁用万能目录（utils/helpers/common/misc）")
            text = p.read_text(encoding="utf-8")
            if "cfg(target_os" in text or "cfg(not(target_os" in text:
                errors.append(f"G4 {rel} 含 cfg(target_os) 平台判断（只允许 xy-reader-platform）")
        engine_stats[name] = {"files": len(rs_files), "max_lines": max_lines}

    # G7 旧引擎边只允许 platform/host 或旧工具链
    for m in members:
        if m.startswith("spikes/"):
            continue
        p = ROOT / m / "Cargo.toml"
        if not p.exists():
            continue
        data = load_toml(p)
        name = data.get("package", {}).get("name", Path(m).name)
        if name in LEGACY_TOOLCHAIN or name in LEGACY_ENGINE:
            continue
        deps = dep_names(data)
        # M5-5：旧引擎四件与旧 xy-* 已全部删除，任何成员（含 app test-support 可选依赖）不得再依赖
        hit = sorted(d for d in deps if d in LEGACY_ENGINE or d in LEGACY_TOOLCHAIN)
        if hit:
            errors.append(f"G7 {name} 仍依赖已退场的旧引擎/旧工具链 crate：{hit}")

    # 额外：apps/reader-slice 为壳层组合根，不得直接依赖旧引擎/旧文本渲染 crate
    slice_toml = ROOT / "apps" / "reader-slice" / "Cargo.toml"
    if slice_toml.exists():
        deps = dep_names(load_toml(slice_toml))
        hit = sorted(d for d in deps if d in LEGACY_ENGINE or d in LEGACY_TOOLCHAIN or d in {"xy-text", "xy-local", "xy-render"})
        if hit:
            errors.append(f"G7 apps/reader-slice 直接依赖旧引擎/旧文本渲染 crate：{hit}")

    result = {
        "gate": "engine_gate",
        "version": "v1.5",
        "engine_crates_present": present_engine,
        "engine_stats": engine_stats,
        "members": len(members),
        "errors": errors,
        "warnings": warnings,
        "errors_count": len(errors),
        "warnings_count": len(warnings),
    }
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        print(f"[engine_gate] members={len(members)} engine_crates={present_engine or '（E2 起新增）'} max_lines={engine_stats or '-'}")
        for w in warnings:
            print("WARN", w)
        for e in errors:
            print("ERROR", e)
        print(f"[engine_gate] errors={len(errors)} warnings={len(warnings)}")
    return 0 if not errors else 1


if __name__ == "__main__":
    raise SystemExit(main())