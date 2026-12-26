#!/usr/bin/env python3
"""引擎切片架构门禁（XY-PLAN-014 E1 / M5-4 过渡 / XY-ENG-002 v1.1 §2.3 / XY-ARCH-007 v2.0 §2.7）。

检查项（E1 起，CI 与本地同一脚本）：
  G1 workspace.members 白名单：只允许存量 members + 1.0 前引擎 crate
     （xy-reader-model / xy-reader-text / xy-reader-local / xy-reader-render /
      xy-reader-rule / xy-reader-js / xy-reader-net / xy-reader-source / xy-reader-store）
     + M5-2 应用层 crate（xy-reader-app）
  G2 新引擎 crate 不依赖任何旧 xy-*（xy-rule/xy-js/xy-net/xy-source/xy-domain/xy-storage/xy-text/xy-local/xy-render/xy-reader/xy-cli）
     且不依赖 xy-reader-data/platform/feature/host/... 等非引擎新基线 crate
  G3 新引擎 crate 内部依赖矩阵：model 零内部依赖；text→model；local→model；render→model+text；
     rule→model；js→model(+net)；net→model；source→model+rule；store→model（dev-dependencies 允许 js）
  G4 新引擎 crate 源码不含 cfg(target_os) / cfg(not(target_os)) 平台判断
  G5 新引擎 crate 新文件 ≤ 400 行（含 tests/benches 下的 .rs；逐文件告警+错误）
  G6 禁止万能文件：utils.rs / helpers.rs / common.rs / misc.rs（大小写不敏感，也不允许
     utils/helpers/common/misc 目录下的 .rs）
  G7 旧引擎四件（xy-rule/xy-js/xy-net/xy-source）只允许被 xy-reader-platform
     或旧工具链 crate（xy-cli/xy-source/xy-reader/xy-local/xy-render/xy-js/xy-rule/xy-net/xy-storage/spikes/*）依赖；
     其他 xy-reader-* 新基线 crate 不得直接依赖旧引擎；
     apps/reader-slice 作为 M5-2 壳层组合根允许依赖 xy-reader-platform/新文本渲染层，但仍不得直接依赖旧引擎/旧 xy-text|local|render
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
LEGACY_ENGINE_CARRIERS = {"xy-reader-platform"}
LEGACY_TOOLCHAIN = {"xy-cli", "xy-source", "xy-rule", "xy-js", "xy-net", "xy-domain", "xy-storage", "xy-reader", "xy-reader-core", "xy-reader-data", "xy-reader-feature", "xy-reader-platform", "xy-reader-host"}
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

    # G1: members 白名单：只允许存量 members + 5 个引擎 crate；spikes/* 放行
    allowed_extra = set(ENGINE_CRATES) | {APP_CRATE}
    baseline_names = {n for n in member_names if not member_paths.get(n, "").startswith("spikes/")} - allowed_extra
    # 允许的存量成员：仓库历史成员（旧工具链 + 新基线五 crate；spikes/* 放行）
    baseline_allow = LEGACY_TOOLCHAIN
    unknown = sorted(baseline_names - baseline_allow)
    if unknown:
        errors.append(f"G1 workspace.members 含白名单之外的 crate：{unknown}（1.0 前只允许新增 {list(ENGINE_CRATES)}）")
    for m in members:
        name = Path(m).name
        if name.startswith("xy-reader-") and name not in set(ENGINE_CRATES) | set(LEGACY_TOOLCHAIN) | {APP_CRATE}:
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
        hit = sorted(d for d in deps if d in LEGACY_ENGINE)
        if name == APP_CRATE and hit:
            # M5-3 过渡：app 默认/非 optional 依赖不得含旧引擎；test-support 可选 feature
            # 可保留 legacy_bridge 对照依赖，但 default feature 不得开启它。
            optional_legacy = set()
            for key, value in (data.get("dependencies") or {}).items():
                if isinstance(value, dict) and value.get("optional") and key in LEGACY_ENGINE:
                    optional_legacy.add(key)
            default_features = (data.get("features") or {}).get("default") or []
            if "test-support" in default_features or any(
                str(item).endswith("test-support") for item in default_features
            ):
                errors.append("G7 xy-reader-app default feature 不得开启 test-support 旧引擎过渡依赖")
            non_optional_legacy = sorted(set(hit) - optional_legacy)
            if non_optional_legacy:
                errors.append(f"G7 {name} 非 optional 依赖旧引擎 {non_optional_legacy}")
        elif hit and name not in LEGACY_ENGINE_CARRIERS:
            errors.append(f"G7 {name} 直接依赖旧引擎 {hit}（只允许 xy-reader-platform / xy-reader-host 过渡层）")

    # 额外：apps/reader-slice 在 M5-2 作为壳层组合根允许依赖 platform，但不得直接依赖旧引擎
    slice_toml = ROOT / "apps" / "reader-slice" / "Cargo.toml"
    if slice_toml.exists():
        deps = dep_names(load_toml(slice_toml))
        hit = sorted(d for d in deps if d in LEGACY_ENGINE or d in {"xy-text", "xy-local", "xy-render"})
        if hit:
            errors.append(f"G7 apps/reader-slice 直接依赖旧引擎/旧文本渲染 crate：{hit}")

    result = {
        "gate": "engine_gate",
        "version": "v1.4",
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