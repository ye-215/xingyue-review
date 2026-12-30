# XY-IMPL-083：清理旧架构残留与死代码实施记录 v1.0

- 日期：2026-12-30
- 分支：`task/remove-legacy-text-engine-20261230`（在 `XY-IMPL-082` 之后继续提交）
- 范围：根 workspace 现行 crate / 桌面壳死代码清理、失效过渡装配移除、无法构建的旧架构独立工程删除
- 状态：已实现并完成本机验证，已提交并推送至本分支

## 1. 问题来源

`XY-IMPL-081` 删除旧排版引擎、`XY-IMPL-082` 修复 Parley 生产缺口后，按用户要求继续审计“其他模块是否还有无用代码残留”。审计发现三类残留：

1. 已淘汰且无法构建的旧架构独立工程：`apps/android`、`spikes/s1-slint-android`、`spikes/s6-rquickjs013`，仍引用已删除的旧 crate 或旧 `xy-text` 路径。
2. 现行 crate/桌面壳中多处以 `#[allow(dead_code)]` 掩盖的占位函数、无调用实现和死常量。
3. 旧双引擎过渡期遗留的单变体 `EngineBackend`、只写不读的 `Clock` 参数以及 `engine_gate.py` 过期行数预算。

## 2. 清理内容

### 2.1 删除无法构建的旧架构独立工程

- 删除 `apps/android/`（旧 Android 壳，依赖已删除的 `xy-domain`/`xy-storage`/`xy-local`/`xy-reader`/`xy-source`/`xy-net`/`xy-js`）。
- 删除 `spikes/s1-slint-android/`（引用已删除 `crates/xy-text` 与旧 `LayoutEngine`）。
- 删除 `spikes/s6-rquickjs013/`（引用已删除 `xy-domain`/`xy-rule`/`xy-net`）。
- 根 `Cargo.toml` `exclude` 移除 `apps/android`、`spikes/s1-slint-android`，保留仍归档的 `spikes/s2-js-host`、`spikes/s4-ebookrs-eval`。
- 旧分支 `task/windows-build-plan026-20261230`（`149552b`）完整保留上述目录历史；当前分支仅删除失效旧工程。

### 2.2 现行 workspace 死代码与占位函数

| 位置 | 清理项 |
|---|---|
| `crates/xy-reader-text/src/parley_adapter.rs` | 删除未调用 `build_doc`、`_assert_object_safe` 与 `RichText` 导入 |
| `crates/xy-reader-text/src/parley_images.rs` | 删除 `_keep_image_box_reference` 与 `ImageBox` 导入 |
| `crates/xy-reader-text/src/parley_layout.rs` | 删除 `_assert_fingerprint_type` 与 `FontFingerprint` 导入 |
| `crates/xy-reader-rule/src/exec/list.rs` | 删除无调用 `base_items` 及其唯一调用方 `html_items` |
| `crates/xy-reader-rule/src/ir/lexer/lexer_scan.rs` | 删除无调用 `in_js` |
| `crates/xy-reader-source/src/pipeline/list.rs` | 删除 `_item_marker` 与 `Item` 导入 |
| `crates/xy-reader-source/src/pipeline/search.rs` | 删除 `_hashmap_marker` 与 `HashMap` 导入 |
| `crates/xy-reader-source/src/sync.rs` | 删除 `_response_marker` 与 `JsHttpResponse` 导入 |
| `crates/xy-reader-js/src/worker.rs` | 删除 `_stage_marker` 与 `RuleStage` 导入 |
| `crates/xy-reader-app/src/test_support/engine_adapters/rule_bridge.rs` | 删除 `_js_request_marker` 与 `JsEvalRequest` 导入 |
| `apps/reader-desktop/src/composition/engine_adapters/rule_bridge.rs` | 删除重复副本 `_js_request_marker` 与 `JsEvalRequest` 导入 |
| `apps/reader-desktop/src/layout.rs` | 删除全仓无引用的 `RAIL_WIDTH`、`SIDEBAR_WIDTH`、`BOTTOM_NAV_HEIGHT` 与对应 `#[allow(dead_code)]` |
| `apps/reader-desktop/src/bindings/source_import.rs` | 删除未调用包装 `resolve_import_input`，仅内部保留 `resolve_import_input_with_proxy` |
| `apps/reader-desktop/src/reader_images.rs` | 删除未调用 `image_state_summary` |
| `apps/reader-desktop/src/composition/bootstrap.rs`、`mod.rs` | 清理未使用导入与 `ProcessRuntime` 冗余重导出 |
| `crates/xy-reader-app/src/test_support/bootstrap.rs` | 清理未使用 `LocalTxtParserPort` 导入 |
| `crates/xy-reader-net/src/client.rs` | 清理未使用 `RetryPolicy` 导入 |

### 2.3 失效过渡抽象与参数

- 删除 `crates/xy-reader-app/src/engine_backend.rs`（单变体 `EngineBackend::Native`）及 `lib.rs` 的模块/导出。
- 删除 `ReaderSliceHost::open_with_engine_backend`、`open_in_memory_with_engine_backend` 及 `test_support/bootstrap.rs` 中 `assemble_from_path_with_backend` / `assemble_in_memory_with_backend` / `assemble_in_memory_with_time_and_backend` 过渡装配链。
- 桌面 `composition/bootstrap.rs` 同步删除 `assemble_from_path_with_backend` 与 `_backend` 参数；`tests/e5_native_source_host.rs` 改走 `ReaderSliceHost::open_in_memory`，不再构造 `EngineBackend`。
- 删除 `ChapterCacheService` / `Deps` 只写不读的 `clock: Arc<dyn Clock>`：`new`、`with_options`、`Deps` 与两条测试装配夹具同步移除该参数/字段，并清理测试 `FixedClock`。

### 2.4 门禁行数棘轮收紧

`tools/engine_gate.py` 中三处过期预算按当前实际行数收紧：

| 文件 | 原预算 | 现预算 |
|---|---:|---:|
| `crates/xy-reader-text/src/lib.rs` | 1588 | 873 |
| `crates/xy-reader-app/src/test_support/bootstrap.rs` | 659 | 573 |
| `apps/reader-desktop/src/composition/bootstrap.rs` | 748 | 350 |

## 3. 保留项与边界

- **保留的历史归档 spike**：`spikes/s2-js-host`、`spikes/s4-ebookrs-eval`、`spikes/s5-baseline` 作为历史评估/基准证据保留，不参与根 workspace 构建；其中 `s5-baseline` 脚本里的旧 `spikes/s1-slint-android/dist/星阅Phase0.apk` 路径因旧 s1 删除不再可执行，属于历史快照引用，本轮不修改归档脚本。
- **仅测试使用的状态机辅助**：`apps/reader-desktop/src/navigation.rs` 的 `page_id`/`forward`/`has_forward`/`snapshot`、`shell/overlay.rs` 的 `pop`/`current`/`snapshot`、`xy-reader-platform::window_work_area::work_area_from_rect` 保留，用于测试约束状态语义，不属于死代码。
- **兼容/迁移语义**：`xy-reader-js` 的 `legacy_cipher`/`legacy_crypto`、`xy-reader-store` 的历史数据清理函数、书源名/字体 ID 归一化保持不动。
- 桌面壳 `navigation.rs`/`overlay.rs`/`ui_model.rs` 中剩余 `#[allow(dead_code)]` 服务于测试辅助或 Slint 投影 trait，本轮保留。
- 不改业务行为、不改 schema、不改 Slint 文件、不改依赖版本与 `Cargo.lock`（仅根 workspace exclude 与源文件清理）。

## 4. 验证

| 项目 | 结果 |
|---|---|
| `cargo test --workspace --offline` | **538 passed / 0 failed**（104 个测试结果行） |
| `cargo check -p xy-reader-text -p xy-reader-rule -p xy-reader-source -p xy-reader-js -p xy-reader-app --tests --offline` | 通过 |
| `apps/reader-desktop` `cargo check --tests --offline` | 通过 |
| `apps/reader-desktop` `cargo test --offline` | 未取得最终结果：链接阶段在本机 3.9 GiB 内存下长时间停留（`rustc` RSS 约 3.3 GiB），本轮中止；以桌面 `cargo check --tests --offline` 通过为准 |
| `cargo fmt --all -- --check` | 通过 |
| `python3 tools/engine_gate.py` | v1.6 **errors=0 warnings=0** |
| `python3 tools/ui_gate.py` | `app.slint=759`，**errors=0 warnings=0** |
| 全仓残留扫描 | 现行 crate/壳无 `_*_marker`/`base_items`/`in_js`/`build_doc` 等占位实现；根 `Cargo.toml` 不再引用已删除旧工程 |

## 5. 文档同步

- `docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.0.md`：§2.8 追加“旧架构残留清理现状（2026-12-30，`XY-IMPL-083`）”注记；版本记录追加对应行。
- `00-项目文档总索引.md`：顶部新增索引 v5.95；旧 Android 总计划与文档地图注明旧目录已从当前分支删除、历史见旧分支。
- 新增本记录 `XY-IMPL-083`。

## 6. 后续

- 若后续需要恢复旧 Android 或旧 spike 作为参考，从旧分支 `task/windows-build-plan026-20261230` 或 Git 历史查看，不在当前 1.0 桌面主线继续维护旧架构代码。
- 历史归档 spike `s2-js-host`/`s4-ebookrs-eval`/`s5-baseline` 是否进一步移除，待用户确认后再单独处理。
