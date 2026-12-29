# XY-IMPL-074：XY-PLAN-026 双页装饰开关轻量路径修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-074 |
| 日期 | 2026-12-30 |
| 依据 | `XY-PLAN-026 §0/§5.5/§7`、`XY-SPEC-003 §2.13.4`、`XY-IMPL-073 P-01`、`XY-ARCH-008` |
| 范围 | 仅修复「隐藏页缝」「隐藏纸张边界」回调误走完整设置应用/重排/页图重建的问题；不改视图模式切换、不改排版算法、不改 Slint 契约 |
| 状态 | 代码已修复，静态门禁与桌面 `cargo check --tests` 通过；桌面运行态测试/Windows 真机未验证 |

## 1. 修复前问题（XY-IMPL-073 P-01）

- `apps/reader-desktop/src/bindings/reader_view_settings.rs` 中 `set-hide-page-seam`/`set-hide-page-border` 调用 `run_settings_action`。
- `run_settings_action` 成功后进入 `commit_settings`：`apply_viewport_for_settings -> sync_reader_settings -> ReaderFeature::apply_settings`，会 `reflow_loaded` 重排当前章并执行 `rebuild_reader_page`。
- 两项装饰只影响 Slint 双页容器绘制的页缝/纸张边界，不改变排版视口和页宽；上述路径违反 `XY-SPEC-003 §2.13.4` “`hide_page_*` 仅改 Slint 装饰，不触发重排/重渲染”的目标约束。

## 2. 修复内容

1. `apps/reader-desktop/src/bindings/reader_view_settings.rs` 新增 `run_decoration_action` 轻量路径：
   - 调用 `ReaderSettingsFeature::set_hide_page_seam/set_hide_page_border` 完成校验与持久化（沿用既有 `reader.settings` 仓储，不新增字段/端口/schema）；
   - 只读取当前设置并更新 `ReaderUi.reader-hide-page-seam`、`ReaderUi.reader-hide-page-border` 两个 Slint 布尔属性；
   - 成功清空错误文本；失败时展示既有安全错误，并用 `ReaderSettingsFeature.current()` 的旧值回写两个属性（`update()` 保存失败本就不会替换 `current`）；
   - **不调用** `commit_settings`、`sync_reader_settings`、`apply_viewport_for_settings`、`rebuild_reader_page` 或任何排版/页图接口。
2. `set-view-mode(int)` 仍走 `run_settings_action -> commit_settings`（视图模式会改变视口/需重排，符合方案）。
3. `reset_defaults()` 仍走完整设置提交，重置三项后按新设置重排；装饰字段随设置更新，符合既有语义。
4. 持久化与后续同步：装饰设置立即写入 `reader.settings`；`ReaderFeature` 内部 `settings` 的这两个字段在下一次正常设置提交时随 `sync_reader_settings` 一并同步，字段本身不参与排版/渲染计算，不影响阅读页；重启启动时 `main.rs` 直接读取 `host.settings().current()` 并按保存值投影，无需额外恢复逻辑。

## 3. 约束核对

- 只改桌面 Binder 一处文件，未新增文件/Route/页面 ID/global/Overlay/schema；未改 Slint 属性/回调名称；`app.slint` 仍 759 行。
- 未引入平台 `cfg`，未改变依赖方向；业务设置仍归共享 `xy-reader-model`/`xy-reader-app`，Slint 不保存业务状态。
- 视图模式、滚动模式禁用、`<840` 窄宽回退等逻辑未改动。
- `cargo fmt --all -- --check` 通过。

## 4. 验证

| 命令 | 结果 | 说明 |
|---|---|---|
| `cargo fmt --all -- --check` | 通过 | 格式 |
| `python3 tools/ui_gate.py` | `app.slint=759 行；errors=0 warnings=0` | Slint/边界静态门禁 |
| `python3 tools/engine_gate.py` | v1.6，`members=15 target_crates=11/11`，`errors=0 warnings=0` | 架构/Cargo 边界静态门禁 |
| `CARGO_BUILD_JOBS=1 cargo check --tests --manifest-path apps/reader-desktop/Cargo.toml` | 通过 | 桌面端（含 test）类型检查；有既有/非阻断 warning |
| `CARGO_BUILD_JOBS=1 cargo test -p xy-reader-app --lib` | **41 passed; 0 failed** | 共享应用层单测（含设置/阅读路径既有测试） |
| 桌面运行态测试/UI 实际点击 | **未执行** | 当前 3.9GiB 环境此前链接桌面完整测试二进制 OOM，本次仍未完成链接运行；`window_tests` 等仍待大内存环境/Windows 补跑 |
| Windows 真机 | **未执行** | 需验收：双页下点击两开关即时变化、无重排/闪动、重启保留；设置保存失败路径（只读/异常数据目录）保留旧态并提示 |

> 代码级核对：`run_decoration_action` 函数体内仅出现 `settings_mut()`（设置保存）、`current()`（读取回写）与 `ReaderUi::set_reader_hide_page_seam`/`set_reader_hide_page_border`、`set_error_text`，无 `sync_reader_settings`/`commit_settings`/`apply_settings`/`rebuild_reader_page` 调用；两项回调均已切换到该函数。

## 5. 未完成/边界

- 未新增 Binder 调用计数自动化测试：桌面测试二进制尚未链接运行，待大内存环境补“装饰开关不调用页图重建（调用计数/页面代次不变）”测试并执行。
- Windows 真机界面与持久化/错误提示未验收；`XY-PLAN-026` 仍为**实施中·未关闭**，其余未完成项见 `XY-IMPL-073`（Android 代码背景、跨屏 DPI 缩放、双页书签/搜索/目录专项验证、Windows 真机验收、Git 提交）。
- 本轮改动仍在工作区未提交 Git。