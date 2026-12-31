# XY-IMPL-093：XY-PLAN-030 书源校验与批量执行 Phase 4 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-093 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 4 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/010/011`、`XY-SPEC-003 v2.0`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 实现分支 | `task/adr0020-search-session-20261231`（基线 `dc60f84`） |
| 状态 | Phase 4 已实现；本地轻量验证通过；GitHub Actions CI 通过（run `52933010051` #106，commit `891d5c2`，10m 32s）；Phase 5～6 未实施；待压测冻结项保持候选 |

## 1. 实施摘要

- **规范先行**：`XY-SPEC-003` 升版 v2.0，新增 §2.14.10 Phase 4 书源批量校验契约与 §2.14.11 验收边界，更新 §2.14 状态为 Phase 0～4 已实现；旧 v1.9 移入 `docs/archive/spec/` 并登记 `docs/archive/README.md`。未新增依赖、未改 `Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；`app.slint` 保持 756 行 ≤760。
- **模型与端口（`xy-reader-model`）**：新增 `search/source_check.rs`（`SourceCheckStage/Status/StageResult/Result/ProgressSnapshot/ResumeState/SessionLimits/Outcome/Event`）与 `search/ports/source_check_port.rs`（`BookSourceCheckPort::check_sources_session`），`search/mod.rs`、`search/ports/mod.rs` 导出；进度计数为独立字段（由引擎原子计数生成），不依赖结果队列。
- **引擎校验（`xy-reader-source`）**：
  - `tests/source_check_batch.rs` 使用现有回环/夹具驱动的 `SourceEngine::check_sources_session`；`check_batch.rs` 用 `JoinSet` 在既有 runtime 按 `policy::effective_check_concurrency` 派发（桌面 8/低配 4/上限 16），不建池；软截止 `Running→Draining→Paused`（不派发新源、在途不补位、Paused 仅返回未开始源 keys），父/用户取消 `Stopped`（终态、未派发计 `cancelled`、保留部分结果），正常 `Completed`；每源完成即时 `on_event`，结果按输入序排序。
  - `check_source.rs::check_one` 单源 180s 共享预算：静态检查（`ensure_text_source`、编译诊断、URL/名称、搜索/发现入口存在性，失败不触网）→ 搜索（探针词 `"我"`，`detail_key` 解码书 URL）→ 发现（若启用）→ `load_detail`（含目录）→ 首章 `load_content` 非空；失败映射 `failed_stage`/`timeout_stage` 与截断消息/规则片段，`chapters_checked` 回填已探测章节数。
  - 请求类别隔离：`policy.rs` 新增 `effective_check_concurrency`；`SourceEngine` 新增 `check_http` 与 `with_parts_and_raw_http`（旧 `with_parts` 保留兼容），`scheduler.scheduled_fetcher_for(RequestClass::Check, raw_http)` 使直连阶段探测受每 host gate 2 限制；`pipeline/fetch.rs` 新增 `FETCH_CLASS` task-local 与 `with_check_fetch_class`；桌面/测试装配改用 `with_parts_and_raw_http`。
- **同步桥与应用层（`xy-reader-app`）**：
  - 桌面 `composition/native_source/check.rs` 与 test_support `native_source/check.rs` 新增 `NativeSourceCheck`（经现有 runtime `block_on`，不新建 runtime）；`SyncSource::check_sources_session`；`ReaderAppParts`/bootstrap 注入 `Arc<dyn BookSourceCheckPort>`。
  - 新增 `CheckBookSources` 用例；`features/source/check.rs` 实现 `SourceCheckLimits`（默认 180s/600s）、`SourceCheckTask::run`、`SourceCheckFeature`：`start` 清空旧会话并取消旧令牌，`continue_check` 仅 Paused 且有 resume 生效并立即 Running 防连点，`stop` 取消令牌并丢弃后续事件、Stopped 不可继续，`retry_failed` 仅重试失败项且保留通过/取消项、Running/Draining 返回 None、沿用原 limits，`apply_event/apply_error/task_rejected` 维护进度/最后错误，`result_for` 只读查询；`verify_source_with_check` 接入真实校验并在失败时仅暴露阶段中文名（不泄漏 URL/规则），旧 `verify_book_source_candidate` 保留兼容。
- **桌面 Binder/UI**：新增 1 OS 线程 `source_check_lane.rs`（`xy-source-check-lane`，job 队列 2/事件队列 256，不占搜索 lane）；`bindings/source_check.rs` 实现 `start_source_check/refresh_source_check_ui/apply_source_check_events/install_source_check_callbacks`，`on_recheck_source` 改为真实单源校验，新增 `check_all_sources/continue_source_check/stop_source_check/retry_failed_sources`（经 `SearchUi` global 属性/回调，不扩 `ui_model.rs`）；`async_tasks.rs` 16ms 轮询 drain；`source_projection.rs` 的 `source_state_text` 投影校验状态；`bindings/source.rs` 读取 `result_for` 并在行键顺序不变时用 `VecModel::set_row_data` 按行合并；`page_ui.slint` 新增 `source-check-summary/source-check-can-continue/source-check-can-stop/source-check-can-retry` 与回调，`SourceRoute.slint`/`SourcePage.slint` 转发并在书源页头增加“校验全部”按钮和状态条（继续/停止/重试失败项按状态显示）。

## 2. 主要文件

- 模型：`crates/xy-reader-model/src/search/{source_check.rs,mod.rs,ports/source_check_port.rs,ports/mod.rs}`
- 引擎：`crates/xy-reader-source/src/{check_batch.rs,check_source.rs,policy.rs,engine.rs,sync.rs,pipeline/fetch.rs,lib.rs}`、`tests/source_check_batch.rs`、`examples/s7_source_bench/support.rs`、`tests/source_pipeline_core.rs`
- 应用：`crates/xy-reader-app/src/{library/usecases/{check_book_sources.rs,verify_book_source_candidate.rs,mod.rs},features/source/{check.rs,check_tests.rs,mod.rs},features/mod.rs,lib.rs,assemble.rs,host.rs}`、`test_support/{bootstrap.rs,native_source/{check.rs,mod.rs}}`
- 桌面：`apps/reader-desktop/src/{source_check_lane.rs,bindings/{source_check.rs,source.rs,source_projection.rs,mod.rs},composition/{bootstrap.rs,native_source/{check.rs,mod.rs}},app_state.rs,main.rs,async_tasks.rs}`、`ui/{page_ui.slint,routes/SourceRoute.slint,pages/SourcePage.slint}`
- 文档：`docs/spec/XY-SPEC-003_内部接口契约_v2.0.md`、`docs/archive/spec/XY-SPEC-003_内部接口契约_v1.9.md`、`docs/archive/README.md`、`docs/plan/XY-PLAN-030_*`、`docs/design/XY-ARCH-010_*`、`docs/design/XY-ARCH-011_*`、`docs/adr/XY-ADR-0000_*`、`00-项目文档总索引.md`、`docs/test/evidence/adr0020/phase4_verification.md`。

## 3. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` / `cd apps/reader-desktop && cargo fmt` | 通过（桌面壳需单独格式化） |
| `cargo test -p xy-reader-model --offline` | 41 passed / 0 failed（lib；另 1 个 0-test 目标） |
| `cargo test -p xy-reader-source --offline` | 全量通过（lib 19、search_session 7、source_check_batch 6、content 5、pipeline_core 6、source_pipeline_failures 4） |
| `cargo test -p xy-reader-app --lib --offline` | 59 passed / 0 failed（含校验会话状态机、仅重试失败、防连点、停止终态、`verify_source_with_check`） |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline` | 通过（仅既有 warning：`spawn_fallbacks::candidates_failed`、`CoverMemoryCache` 未用方法新增 1 条未用变量提示） |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11`，errors=0 warnings=0（`host.rs=398`、桌面 bootstrap=350、test_support bootstrap=573、`check.rs=340`） |
| `python3 tools/ui_gate.py` | `app.slint=756`，errors=0 / warnings=0 |
| `git diff --check` | 通过 |

## 4. 测试覆盖

- 引擎 `tests/source_check_batch.rs`（6 项）：`check_passes_roundtrip_source_with_ordered_stages`、`check_failure_isolates_other_sources_and_records_failed_stage`、`check_soft_deadline_pauses_and_resume_runs_only_remaining`、`check_cancel_stops_and_keeps_partial_progress`、`check_uses_independent_host_gate_two`（MockFetcher 峰值 ≤2）、`static_precheck_fails_without_network_entry`。
- App `features/source/check_tests.rs`：默认 limits；仅 Paused 可继续/继续防连点/停止后不可继续；结果按 key 合并且仅重试失败源；运行中禁止 retry/错误停止会话；task_rejected；`verify_source_with_check` 通过章节数与失败阶段文案。
- 桌面：`cargo check` 通过；UI/Binder 仅走 `ui_gate` 行数/语法门禁，未做运行时 GUI 验证。

## 5. 未验边界与如实注记

- 待压测冻结候选：单源 180s、软截止 600s、并发 8/4/16、Check host gate 2、队列容量均未做真实外网压测，不写成达标。
- JS 内 `java.ajax` HTTP 仍绑定 Search-gated 共享 JS/http 池；Phase 4 仅保证引擎直连阶段探测经 `RequestClass::Check` 门，该隔离边界留待 Phase 5 统一。
- 桌面校验 lane 为专用 1 OS 线程，共享 engine runtime 化归 Phase 5；`check_source.rs` 的 `load_content` 可能命中既有缓存（首次校验无缓存）。
- 未执行：Xvfb/Windows 真机 GUI 交互（校验全部/继续/停止/重试失败项/行内状态更新）、真实外网 711 源压测、Phase 5/6。
- GitHub Actions run `52933010051`（#106，`ci.yml`，commit `891d5c2`）：**success**，耗时 10m 32s；覆盖根 workspace fmt/test、独立桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate`、基准骨架编译冒烟。CI 通过不等同于 GUI 真机验收。

## 6. 约束符合性

- 遵守 `XY-ARCH-007/008/010/011` 分层：模型只放只读契约，引擎放调度与阶段探测，App 放会话状态机与用例，桌面只做 lane/Binder/投影/回调；状态机未进入 Slint。
- 新源码文件均 ≤400 行（`check.rs=340`、`source_check.rs`、`check_source.rs=386` 等）；既有超线文件未增长（`host.rs=398`、`ui_model.rs=3572` 冻结、`app.slint=756`）。
- 无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；旧校验/验证入口保留兼容。
- 编译/全量测试以 GitHub Actions 为准，本地只做轻量 check/test/gate。
