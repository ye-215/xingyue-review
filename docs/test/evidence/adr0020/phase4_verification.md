# ADR-0020 Phase 4 验证证据

日期：2026-12-31
分支：`task/adr0020-search-session-20261231`
基线：`dc60f84`（Phase 3 文档提交）；实现提交：`891d5c2`（`task/adr0020-search-session-20261231`）

## 本地轻量验证

- `cargo fmt --all` 与 `cd apps/reader-desktop && cargo fmt`：通过。
- `cargo test -p xy-reader-model --offline`：41 passed / 0 failed（lib）。
- `cargo test -p xy-reader-source --offline`：全量通过；新增 `tests/source_check_batch.rs` 6 项全部通过（lib 19、search_session 7、content 5、pipeline_core 6、source_pipeline_failures 4）。
- `cargo test -p xy-reader-app --lib --offline`：59 passed / 0 failed（含 `features::source::check_tests` 与 `verify_source_with_check`）。
- `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline`：通过（仅既有 warning）。
- `python3 tools/engine_gate.py`：`v1.6 members=15 target_crates=11/11`，errors=0 warnings=0（`host.rs=398`、桌面 bootstrap=350、test_support bootstrap=573、`check.rs=340`）。
- `python3 tools/ui_gate.py`：`app.slint=756`，errors=0 warnings=0。
- `git diff --check`：通过。

## 覆盖边界

- 引擎：回环源静态→搜索→详情/目录→正文按序通过；单源失败隔离并记录失败阶段；软截止暂停后继续只跑 `remaining_source_keys`；取消停止保留部分进度且不可继续；独立 Check host gate 峰值 ≤2；无网络入口静态预检失败不触网。
- App：默认 180s/600s；仅 Paused 可继续且继续立即 Running 防连点；停止后不可继续；结果按 key 合并；`retry_failed` 仅重试失败项并保留通过/取消项；运行中禁止 retry；错误停止会话；`task_rejected`；`verify_source_with_check` 通过/失败阶段文案。
- 桌面：新增单专用线程 `xy-source-check-lane`、`SearchUi` 校验状态属性与回调、`SourcePage`“校验全部”按钮/状态条与行内校验状态投影；仅 `cargo check` 与 `ui_gate`，未做运行时 GUI 验证。
- 未执行：Xvfb/Windows 真机 GUI 交互；真实外网 711 源校验与 600s 软截止/并发 8·4·16/host gate 2 压测；JS `java.ajax` 的 Check 门隔离（归 Phase 5）；Phase 5～6。

## GitHub Actions

- run：`52933010051`（#106，workflow `ci.yml`，commit `891d5c2`）
- 结论：**success**，耗时 10m 32s
- 覆盖：根 workspace fmt/test、独立桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate`、基准骨架编译冒烟。
- CI 通过不等同于 GUI 真机验收。
