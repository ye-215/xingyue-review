# XY-IMPL-084：清理旧规则 IR 残留与测试告警实施记录 v1.0

- 日期：2026-12-30
- 分支：`task/remove-legacy-text-engine-20261230`（在 `XY-IMPL-083` 之后继续提交）
- 范围：旧规则 IR 残留变体、未使用测试辅助与导入、仅测试路由/浮层辅助收紧
- 状态：已实现并完成本机验证，已提交并推送至本分支

## 1. 问题来源

`XY-IMPL-083` 清理旧架构工程与生产死代码后，继续按用户要求复核剩余旧代码与死代码。全量 `cargo check --workspace --all-targets --offline` 与旧 IR 扫描发现：

1. `crates/xy-reader-rule/src/ir/ast.rs` 中 `SelectKind::LegacyDom` 仅保留声明，全仓无任何构造、匹配或读取，是旧规则选择器 IR 残留。
2. `crates/xy-reader-store/src/dictionary/dictionary_repository.rs` 测试辅助 `MemoryRules::with_dicts` 无调用。
3. `crates/xy-reader-render/tests/render.rs`、`crates/xy-reader-app/tests/a_source_ready.rs` 存在未使用导入。
4. 桌面壳 `navigation.rs`/`shell/overlay.rs` 中部分路由/浮层辅助仅被测试调用，却以 `#[allow(dead_code)]` 留在生产构建；`window_work_area.rs::work_area_from_rect` 仅在非 Windows 构建下无调用。
5. `crates/xy-reader-app/tests/support/mod.rs` 被每个集成测试分别编译，共享辅助在未用到它们的测试目标中触发 `dead_code` 告警；这些辅助仍被其他测试使用，不能删除。
6. 桌面壳 `cargo check --tests` 另暴露 7 条既有告警：未用导入、多余 `mut`、`first_index`/`last_index` 未读赋值及未使用 `RouteStack::snapshot`。

## 2. 清理内容

| 位置 | 处理 |
|---|---|
| `crates/xy-reader-rule/src/ir/ast.rs` | 删除无引用枚举变体 `SelectKind::LegacyDom` |
| `crates/xy-reader-store/src/dictionary/dictionary_repository.rs` | 删除无调用测试辅助 `MemoryRules::with_dicts` |
| `crates/xy-reader-render/tests/render.rs` | 删除未使用导入 `phase0_sample_doc`、`LayoutOptions` |
| `crates/xy-reader-app/tests/a_source_ready.rs` | 删除未使用 glob 导入 `use xy_reader_app::*;` |
| `crates/xy-reader-app/tests/support/mod.rs` | 参照 `parley_support`/`harness` 等测试支持模块，补模块级 `#![allow(dead_code)]`，保留被其他测试目标使用的共享辅助 |
| `apps/reader-desktop/src/navigation.rs` | `Route::page_id`、`forward`、`has_forward` 改为 `#[cfg(test)]`，删除完全无调用的 `RouteStack::snapshot`，移除对应 `#[allow(dead_code)]` |
| `apps/reader-desktop/src/shell/overlay.rs` | `OverlayStack::pop`、`current`、`snapshot` 改为 `#[cfg(test)]`，移除对应 `#[allow(dead_code)]` |
| `crates/xy-reader-platform/src/window_work_area.rs` | `work_area_from_rect` 的 `#[allow(dead_code)]` 收紧为 `#[cfg_attr(not(windows), allow(dead_code))]`，Windows 生产路径不再被整体豁免 |
| `apps/reader-desktop/src/bindings/{fonts_live_tests,book_detail,home}.rs` | 删除未用导入/重复 `use super::*;`，移除两处多余 `mut` |
| `apps/reader-desktop/src/bindings/reader_cache_task_projection.rs` | `first_index`/`last_index` 移入 `Ok(whole)` 分支内声明，消除先赋 0 再覆盖的未读赋值告警 |
| `apps/reader-desktop/src/composition/bootstrap.rs` | 删除未使用导入 `BookSourceType` |

## 3. 保留项与边界

- `FixtureSource::set_text`/`fail`/`fetches` 与 `seed_book` 虽在部分集成测试目标中报 `dead_code`，但实际被 `c_readings_resume`、`s_vs20_home_goal` 等测试使用，本轮不删除；仅以测试支持模块级标注消除逐目标误报。
- `select_kind` 其余变体保持不动；注释中“与旧引擎一致”均用于说明规则兼容语义，不是旧实现残留。
- `legacy_cipher`/`legacy_crypto`、旧缓存键清理、字体 ID/窗口状态/分组名迁移逻辑继续作为兼容语义保留。
- 历史归档 `spikes/s2-js-host`、`spikes/s4-ebookrs-eval`、`spikes/s5-baseline` 与 `docs/test/evidence` 历史证据保留，不参与当前构建。
- 不改业务行为、schema、Slint 文件、依赖与 `Cargo.lock`。

## 4. 验证

| 项目 | 结果 |
|---|---|
| `cargo check --workspace --all-targets --offline` | 通过，**0 warning / 0 error** |
| `cargo test --workspace --offline` | **538 passed / 104 测试目标 / 0 failed** |
| `apps/reader-desktop` `cargo check --tests --offline` | 通过，**0 warning / 0 error** |
| `apps/reader-desktop` `cargo test --offline` | 未运行（本机 3.9 GiB 内存限制，同 `XY-IMPL-083`） |
| `cargo fmt --all -- --check`（根与桌面独立 workspace） | 通过 |
| `python3 tools/engine_gate.py` | v1.6 **errors=0 warnings=0** |
| `python3 tools/ui_gate.py` | `app.slint=759`，**errors=0 warnings=0** |

## 5. 文档同步

- `00-项目文档总索引.md`：顶部新增索引 v5.96 条目。
- `docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.0.md`：§2.8 旧架构残留清理现状追加 `XY-IMPL-084` 注记，版本记录追加对应行。
- 新增本记录 `XY-IMPL-084`；`XY-IMPL-083` 保持原状。

## 6. 后续

- 历史归档 spike 是否进一步移除仍待用户确认；其余无待清理的生产死代码项。
