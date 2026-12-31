# ADR-0020 Phase 3 验证证据

日期：2026-12-31
分支：`task/adr0020-search-session-20261231`
提交：`b77e982`（`task/adr0020-search-session-20261231`）

## 本地轻量验证

- `cargo fmt --all` 与 `cd apps/reader-desktop && cargo fmt -- --check`：通过。
- `cargo test -p xy-reader-app --lib --offline`：53 passed / 0 failed；新增 `features::book_switch::tests` 6 项全部通过。
- `cargo test -p xy-reader-source --offline`：全量通过；`source_pipeline_failures` 4 项通过（含 Twenty source 流式批处理/去重）。
- `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline`：通过（仅余既有 dead_code warning）。
- `python3 tools/engine_gate.py`：`v1.6 members=15 target_crates=11/11`，errors=0 warnings=0。
- `python3 tools/ui_gate.py`：`app.slint=756`，errors=0 warnings=0。
- `git diff --check`：通过。

## 覆盖边界

- App 换源会话：成功候选即时出现且 `detail_pending=true`、首轮超时进 deferred、首轮完成自动第二轮（15s/60s 与 25s/30s 限额、只重试 deferred）、暂停继续防连点、停止终态取消令牌不可继续、补齐成功按 `detail_key` 合并、当前书源+URL 剔除、补齐失败不重试且保留“详情待补齐”、无正文章节失败、取消后补齐中止。
- 桌面：补齐/校验共用 8 线程有界许可池（`SWITCH_ENRICH_WORKERS=8`、job 队列 32、结果队列 256，满时拒绝回退下一帧）；搜索/换源共用单 lane；补齐结果按候选键顺序复用 `VecModel::set_row_data` 按行合并；`ReaderUi/ReaderPage` 继续、停止回调与“详情待补齐”标注。
- 未执行：Xvfb/Windows 真机 GUI 交互；真实外网 711 源压测与队列水位；Phase 4～6。

## GitHub Actions

- run：`52925871737`（#105，workflow `ci.yml`，commit `b77e982`）
- 结论：**success**，耗时 10m 33s
- 覆盖：根 workspace fmt/test、独立桌面壳 fmt/build/test、`xy-doctor` fmt/build/test、`ui_gate`、`engine_gate`、基准骨架编译冒烟。
- CI 通过不等同于 GUI 真机验收。
