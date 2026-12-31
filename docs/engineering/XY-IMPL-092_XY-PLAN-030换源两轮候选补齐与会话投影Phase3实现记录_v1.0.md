# XY-IMPL-092：XY-PLAN-030 换源两轮、候选补齐与会话投影 Phase 3 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-092 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 3 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/010/011`、`XY-SPEC-003 v1.9`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 实现分支 | `task/adr0020-search-session-20261231`（基线 `4670214`） |
| 状态 | Phase 3 已实现；本地轻量验证通过；GitHub Actions CI 通过（run `52925871737` #105，commit `b77e982`）；Phase 4～6 未实施 |

## 1. 实施摘要

- **规范先行**：`XY-SPEC-003` 升版 v1.9，新增 §2.14.9（Phase 3 换源两轮/deferred、补齐任务、桌面共用许可池、换源会话投影与按行合并），并更新 §2.14.5/§2.14.6；旧 v1.8 移至 `docs/archive/spec/` 并登记 `docs/archive/README.md`。未新增依赖、未改 `Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global。
- **模型层**：`SearchSessionLimits` 新增 `round`、`deferred_source_keys`、`round2_scanned`、`round2_total`（均 `serde(default)`）；`BookDiscoveryPort` 新增 `search_books_session_with_limits` 默认退化旧会话方法；`SourceSwitchCandidate` 新增 `detail_pending: bool`（旧同步路径填 `false`）。
- **App 换源会话（`xy-reader-app::features::book_switch`）**：
  - `BookSwitchRunLimits` 默认首轮 15s/60s 软截止、第二轮 25s/30s、补齐 30s（待压测冻结候选）。
  - `BookSwitchSearchTask` 首轮完成后从 `result.failures` 收集超时源进入 deferred，发 `RoundChanged{Second,deferred_source_keys}` 后自动以 `SearchResumeState{remaining_source_keys:[], deferred_source_keys, round:Second}` 跑第二轮，最多重试一次；Paused/Stopped/Completed 结束当前任务。
  - `BookSwitchSession` 权威持有轮次/阶段/恢复态/取消令牌/候选/补齐派发与失败集合/分轮快照；候选按 `detail_key` 去重并即时进入（`detail_pending=true`）；`begin_continue` 仅 `Paused && resume.is_some()` 生效并立即切 `Running`（防连点）；`stop` 取消令牌进入 `Stopped` 并丢弃后续事件，之后不可继续；`peek_enrichment_task` 按候选顺序（前部/可见优先）选取，失败不重试，成功按 `detail_key` 合并并剔除当前书源+URL；`progress()` 输出分轮快照、deferred、待补齐/失败数与 `resume_available`。
  - `BookSwitchEnrichTask` 在 30s 总预算内 `load_book_detail`，目录为空时 `fetch_chapters`，统计非卷章节；0 章返回 `InvalidInput("目标书源没有可阅读章节，暂不可用")`；任务前后检查取消令牌，取消返回 `SourceFailed(Cancelled)`。
- **App Feature 接线**：`BookSwitchFeature` 新增 `prepare_load_candidates_session`、`continue_load_candidates`、`stop_load_candidates`、`apply_switch_search_event/error`、`cancel_switch_session`、`has_session_candidates`、`peek_enrichment_task`、`mark_enrichment_dispatched`、`apply_enrichment_result`；`snapshot()` 填 `BookSwitchProgress`；旧同步 `prepare_load_candidates/load_candidates`、`prepare_switch/verify` 保留兼容，成功换源或新会话时取消旧会话。
- **桌面共用许可池（`apps/reader-desktop/src/switch_enrich.rs`）**：固定 8 个 OS 线程（`xy-switch-enrich-0..7`），任务队列 32、结果队列 256；`SwitchJob::{Enrich,Verify}` 共用，队列满 `try_send` 拒绝、下一帧重试，不建临时线程、不占搜索 lane；`verify_runner` 改为提交该池并经代次令牌校验回写，去掉旧 `AsyncTasks` 串行回调路径。
- **桌面搜索/换源共用 lane 与投影**：`search_lane.rs` 支持 `SearchLaneKind::{Search,Switch}` 与 `SearchLaneEvent::{Event,SwitchEvent,Failed}`，共用单专用线程（任务队列 2/事件队列 256）；`bindings/switch_lane.rs` 按 kind 路由、代次过滤并刷新投影；`bindings/book_switch/session.rs` 负责继续/停止、补齐提交与结果合并；候选键顺序不变时复用 `AppState.switch_candidate_model` 以 `VecModel::set_row_data` 按行合并，仅过滤/顺序变化时重建模型；`ReaderUi` 新增 `switch-session-running/switch-session-paused` 与 `continue-switch-search()/stop-switch-search()`，`ReaderPage` 状态条显示继续/停止按钮，行/章节文案显示“详情待补齐”。
- **门禁与拆分**：为满足 `engine_gate` 既有文件基线，新增 `bindings/book_switch/session.rs`、`bindings/switch_lane.rs`、`bindings/switch_ui.rs` 并保持 `book_switch.rs=907`、`search.rs=371`、`ui_model.rs=3572` 不增长；`app.slint=756 ≤760`。

## 2. 主要文件

- `crates/xy-reader-model/src/{search/session.rs,search/mod.rs,search/ports/book_discovery_port.rs,library/source_switch.rs}`
- `crates/xy-reader-source/src/event_queue.rs`（`SessionCounters` 第二轮计数 `round2_enabled/set_round2/round2_scanned`）
- `crates/xy-reader-app/src/{features/book_switch/{feature.rs,state.rs,session.rs,task.rs,enrich.rs,mod.rs,tests.rs},features/mod.rs,lib.rs,assemble.rs,composite_discovery.rs,search/usecases/search_books.rs,library/usecases/find_book_source_candidates.rs,test_support/native_source/discovery.rs}`
- `apps/reader-desktop/src/{search_lane.rs,switch_enrich.rs,main.rs,app_state.rs,async_tasks.rs}`、`composition/native_source/discovery.rs`、`bindings/{search.rs,book_switch.rs,book_switch/{projection.rs,session.rs,verify_runner.rs},switch_lane.rs,switch_ui.rs}`
- `apps/reader-desktop/ui/{app.slint,page_ui.slint,pages/ReaderPage.slint}`
- 文档：`docs/spec/XY-SPEC-003_内部接口契约_v1.9.md`、`docs/archive/spec/XY-SPEC-003_内部接口契约_v1.8.md`、`docs/archive/README.md`、`docs/plan/XY-PLAN-030_*`、`docs/design/XY-ARCH-010_*`、`docs/design/XY-ARCH-011_*`、`docs/adr/XY-ADR-0000_*`、`00-项目文档总索引.md`、`docs/test/evidence/adr0020/phase3_verification.md`。

## 3. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` / `cd apps/reader-desktop && cargo fmt -- --check` | 通过（桌面壳需单独格式化） |
| `cargo test -p xy-reader-app --lib --offline` | 53 passed / 0 failed（含 Phase 3 新增 6 项） |
| `cargo test -p xy-reader-source --offline` | 全量通过（含 `source_pipeline_failures` 4 项） |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline` | 通过（仅余既有 dead_code warning：`candidates_failed`、`CoverMemoryCache` 未用方法） |
| `python3 tools/engine_gate.py` | `v1.6 errors=0 warnings=0` |
| `python3 tools/ui_gate.py` | `app.slint=756`，errors=0 / warnings=0 |

说明：按 `XY-PLAN-030 §1.3`，本机不跑完整 workspace/桌面链接/GUI；完整编译、桌面测试与门禁由推送后的 GitHub Actions `ci.yml` 负责（run `52925871737` #105，commit `b77e982`，success，10m 33s）；未执行 Xvfb/Windows 真机 GUI 交互验证，不写成已通过。

## 4. 测试覆盖（新增 6 项）

- `immediate_candidate_deferred_and_progress_do_not_mix`：成功候选即时出现（`detail_pending=true`），首轮超时源计入 deferred，不计入首轮 `scanned` 混用。
- `pause_continue_only_from_paused_and_stop_cancels`：仅 `Paused` 可继续；继续后再次 `begin_continue` 返回 `None`（防连点）；`stop` 后 `Stopped` 且取消令牌、不可继续。
- `first_round_timeout_auto_second_round_and_resume_order`：首轮传 15s/60s、第二轮传 25s/30s；首轮超时进 deferred 并自动发 `RoundChanged{Second}` 后只重试 deferred；第二轮结果出现在 `RoundChanged` 之后。
- `enrichment_merges_removes_current_and_failures_not_retried`：成功补齐按 `detail_key` 合并目录/详情/章节数（卷不计入），当前源+URL 候选被剔除；失败保留 `detail_pending` 且不再派发。
- `enrichment_zero_readable_chapters_is_failure`：目录无正文章节时补齐任务报错，不进入可切换候选。
- `enrichment_task_observes_session_cancel`：`stop` 取消令牌后补齐任务中止。

## 5. 问题与边界

- **未验项（不得写成已完成）**：Xvfb/Windows 真机 GUI 交互；711 源真实外网压测；补齐池 8 线程在真实 711 源下的并发/队列水位；`u_i` 继续按钮在真机上的实际交互；Phase 4～6。
- 换源首轮 60s、第二轮 30s、补齐 8 并发/30s、结果队列 256/512 仍为待压测冻结候选，未写成达标。
- `SwitchEnrichPool` 的补齐任务复用搜索 host gate 5 依赖底层 `NativeBookDiscovery`/`SyncSource` 调度（Phase 5 共享 runtime 未实施，仍由实例 runtime `block_on`）。
- 旧同步 `BookSwitchCandidatesTask`、`BookSwitchVerifyTask` 兼容入口保留；`spawn_fallbacks::candidates_failed` 因换源会话迁入 lane 后暂无调用点（保留兼容兜底，CI/build 仅 warning）。
- 独立桌面壳被根 workspace 排除：根 `cargo fmt --all` 不覆盖其源码，后续改动必须在 `apps/reader-desktop` 内单独 `cargo fmt`。

## 6. 约束符合性

- 遵循 `XY-ARCH-007/008/009/010/011` 与 `XY-SPEC-003 v1.9`：状态机/轮次/deferred/补齐去重/取消令牌归 `xy-reader-app`；桌面 Binder 只读 `BookSwitchProgress` 与投影；Slint 只绑定属性/回调，不含业务状态机。
- 无新增依赖、`Cargo.lock`、schema/迁移、Route/Overlay/页面 ID/global；新源码文件 ≤400 行，既有超线文件未增长；`engine_gate`、`ui_gate` 通过。
