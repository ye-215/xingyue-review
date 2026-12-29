# XY-IMPL-067：XY-PLAN-025 缓存体系 Phase 0 与 Phase 1 实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-067 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-025 v1.1`、`XY-ADR-0019`、`XY-SPEC-006`、`XY-ARCH-009`、`XY-ARCH-011` |
| 状态 | Phase 0/1 已实施并通过 Linux 离线测试；Windows 真机与 Android 未验证；Phase 2–7 未开始 |

## 改动

- **Phase 0 基线**：更新 `XY-PLAN-025` 适用基线为 M5-4～M5-6 已完成后的当前仓库（`apps/reader-desktop`、schema v11、`app.slint=759`）；补齐 2 处 CHAIN-05 遗留测试初始化字段（`parley_font_registry.rs`、`script_conversion.rs`，仅测试）；基线见 `docs/test/evidence/plan025/phase0_baseline.md`。
- **数据根与指针（Platform）**：新增 `xy-reader-platform::paths`：`XINGYUE_DATA_DIR` > 平台指针（Windows `%APPDATA%\XingYueReader\storage.json`；Unix `$XDG_CONFIG_HOME/xingyue-reader/storage.json` / `~/.config/xingyue-reader/storage.json`）> 默认目录；`XINGYUE_SLICE_DATA_DIR` 与既有 `XINGYUE_DESKTOP_DATA_DIR` 仅在 debug 构建作为开发/测试变量；指针损坏、目标缺失/非目录或目录不可用返回明确错误，不静默回退或创建空库；提供指针原子写入（写前检查目标目录锁）与清除、以及只读解析供 `xy-doctor` 使用（不创建目录）。
- **目录锁与单实例（Platform）**：`DataDirLock` 使用 `.xingyue.lock` 操作系统文件锁（`File::try_lock`，异常退出自动释放）；`single_instance` 使用平台配置目录 `instance.lock` 文件锁，第二实例在 Windows 尝试 `FindWindowW("星阅")` + `ShowWindow(SW_RESTORE)` + `SetForegroundWindow` 后退出；无配置目录时退化由数据根锁兜底。桌面壳 `composition::startup::prepare_process` 持有单实例锁与数据根锁直到进程退出；`xy-doctor` 改为复用平台只读解析（新增 `xy-reader-platform` 路径依赖，无新包/无 `Cargo.lock` 新包）。
- **`cache.settings`（Model/Store/App）**：新增 `CacheSettings`（`version=1`，`quota_mib` 512/256–4096、`prefetch_next` 3/0–5、`prefetch_prev` 1/0–5、`threshold_percent` 70/50–95、`auto_enabled` 默认 true、`wifi_only` 默认 false）；缺失使用默认，JSON 损坏/版本不符/越界拒绝，不静默夹取；`SettingsRepository` 增加默认方法，`DefaultSettingsRepository` 读写 `app_settings["cache.settings"]`（独立 key，不新增 schema/迁移）；新增 `LoadCacheSettings`/`SaveCacheSettings` 用例并导出；`XY-SPEC-006` 明确 `auto_enabled` 默认 true。
- **文档**：更新 `XY-PLAN-025` 状态/基线、`XY-ARCH-009` 数据目录与单实例能力行（桌面核心 🟡，Android ⬜）、`XY-SPEC-006`、总索引（v5.63）、变更记录。

## 验证（真实执行）

- `python3 tools/engine_gate.py`：errors=0 warnings=0。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`）。
- `cargo fmt --all -- --check`、`(cd apps/reader-desktop && cargo fmt -- --check)`：通过。
- `cargo test --workspace --offline`：全部通过（485 项）；新增覆盖：`CacheSettings` 默认/往返/越界拒绝（model 3 项）、`cache.settings` 仓储隔离/损坏/非法值拒绝（store 1 项）、数据根优先级/损坏指针不回退/缺失目标不建空库/目录锁互斥释放/指针写入锁检查/只读解析（platform 6 项）、单实例锁第二实例拒绝与释放（platform 1 项）。
- `cargo check -p xy-doctor --offline`：通过。
- `(cd apps/reader-desktop && cargo check --offline)`：通过。
- `cargo check -p xy-reader-platform --target x86_64-pc-windows-gnu --offline`：通过（仅编译检查，未实机运行）。

## 未完成/待复核

- 未在 Windows 真机验证单实例唤醒窗口、`storage.json` 指针与 `.xingyue.lock` 行为；Android 数据根/目录锁/前台服务仍为规划项（归属 `XY-PLAN-010`）。
- 环境变量锁定数据位置的 UI 修改入口与“数据与存储”页面尚未实现（Phase 6）；当前桌面 UI 不暴露数据位置更改入口，符合“不暴露死入口”。
- Windows 主机尚无 GUI 帧时/RSS 实测；Phase 2–7 未开始。
