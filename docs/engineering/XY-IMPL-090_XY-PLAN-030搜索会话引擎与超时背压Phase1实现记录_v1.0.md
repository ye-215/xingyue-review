# XY-IMPL-090：XY-PLAN-030 搜索引擎会话、软截止与超时背压 Phase 1 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-090 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 1 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-010 v1.2`、`XY-ARCH-011 v1.2`、`XY-SPEC-003 v1.7`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 基线 | `task/remove-legacy-text-engine-20261230`，`fb7aadc`；前序提交 `41cdaa5`（Phase 0 文档收口） |
| 实现分支 | `task/adr0020-search-session-20261231` |
| 状态 | Phase 1 已实现；本地轻量验证通过；GitHub Actions run `52907807257` success；Phase 2～6 未实施 |

## 1. 实施摘要

- **契约先行**：`XY-SPEC-003` 升版 v1.7 新增 §2.14.7（Phase 1 引擎会话入口与状态机），补充请求类别 host gate、可注销取消监听与超时诊断；旧 v1.6 移入 `docs/archive/spec/` 并登记 `docs/archive/README.md`。未改 schema/迁移/依赖/`Cargo.lock`/Route/Overlay/页面/Slint。
- **取消令牌可注销监听（`xy-reader-model`）**：`SourceCancel` 新增 `CancelListenerHandle`（Drop 时移除监听）、`on_cancel_handle`、`child_handle`；旧 `on_cancel` 保持兼容（监听器随令牌存活到 cancel/Drop）。新增 `ScopedCancel`（根 `AppScope` 取消或用户取消任一触发即取消本会话令牌，Drop 自动注销两个监听器），crate 根导出新类型。
- **会话调度（`xy-reader-source::search_session`）**：新增 `SourceEngine::search_session` 与 `SearchSessionOptions`；固定 `C_eff` 个异步 worker 从共享队列取源（worker 槽位即源并发许可，替换全量 spawn），保留每源 `acquire_job` 与既有 host/全局门。`SyncSource::search_session` 作为同步入口由该实例 runtime `block_on` 调用；共享 runtime 改造仍归 Phase 5。
- **软截止/暂停/停止状态机**：
  - 软截止到点 `Running → Draining`：`stop_dispatch()` 停派新源、在途继续、不补位；在途归零进入 `Paused`，返回 `SearchResumeState`（剩余源顺序、deferred、round、query）；本次调用返回后 `block_on` 结束、lane 可释放。
  - `resume` 仅对 `Paused` 有效，按 `remaining_source_keys` 顺序继续（`round=Second` 且 remaining 为空时取 deferred keys）；Phase 1 不自动跨轮，换源两轮/deferred 自动切换归 Phase 3，`round2_*` 仅初始化与上报。
  - 父取消或内部硬超时：取消会话子令牌、与 `wait_cancelled` select 快速退出不等阻塞 HTTP、join worker、`cancel_pending()`，进入 `Stopped` 终态且 `resume=None`；`SourceEngine::search_session` 父取消返回 `Ok(SearchSessionOutcome{phase:Stopped})`（不是 `Err`），停止后不可继续。
  - 所有结束路径上报最终 `PhaseChanged`、必要时补 `Progress` 与一次 `Final`（`Paused` 的 `Final.resume=Some`，其余 `None`）。
- **立即事件与背压（`event_queue.rs` 新）**：worker 每源成功后立即上报 `SearchEvent::Result` 再 `SourceFinished`；`SearchEventQueue` 容量只计 `Result`，满时先按 `detail_key`/`source_key` 合并同源，否则淘汰最旧 Result 并计数，控制事件不占容量始终保留；`SessionCounters` 用独立原子变量记录 scan/success/failed/timeout/cancelled/pending/active/deferred/round2，`scanned` 不含用户取消，`pending` 停止时转入 `cancelled` 保持总数守恒；`FailureRing` 保存失败明细环形缓冲（256）。
- **请求门与 host gate（`scheduler/gate.rs` 新）**：新增 `RequestClass::{Search,Check,Download,Interactive}`，`SchedulerConfig::search_host_gate()=min(max_requests_per_host,5)`（桌面配置 32 实际映射 5，测试显式 1 仍为 1）；`host_gate_for` 按类别限制 Search 5 / Check 2 / Download 1 / Interactive 原值；`ScheduledFetcher` 非交互全局门 48（64−16 交互保底）、交互全局门 64。`EngineConfig` 新增 `low_memory: bool`（默认 false，`low_memory()` 置 true）。
- **超时诊断与健康度**：`map_http_failure` 超时按 message 区分 `Connect`/`Call`；`map_rule_error` 超时按 webview/浏览器 区分 `Webview`/`Js` 并填 `rule_fragment`；`fetch_spec` 外层超时归 `Call`；runner 单源外层超时与预算耗尽补 `SourceBudget`/`elapsed_ms`/`rule_fragment`；取消/暂停通过 `HealthInput::exempt` 只记 `cancelled`、不计 `failures`。
- **旧 `search_batch` 兼容 shim**：`SearchBatchOptions`/`SourceRunResult`/`SearchBatchUpdate`/`SearchBatchOutcome` 字段不变，内部驱动新会话（显式 `soft_deadline_ms=None` 保持旧语义）；`overall_timeout_ms` 映射内部硬超时返回 `Ok` 部分结果，父取消返回 `Err(cancelled_failure)`；旧 120ms 固定定时器移除，按 `batch_max_items`/`SourceFinished` 合批并保证一次 `final_batch=true`。末批只由已收到的 `SourceFinished` 数（`finished_sources >= total_sources`）触发，`Progress.scanned` 仅用于展示，不能触发末批（避免进度快照先于源事件排空时漏掉晚到的 `Result`）。
- **结果聚合**：按 `input_index` 排序、按 `dedupe_key` 去重；`Completed`/`Paused` 保留所有失败（含传输层源级 `Cancelled` 以兼容旧行为），`ParentCancel`/`HardTimeout` 排除 `Cancelled` 失败；源过滤沿用 disabled/非文本/fixture 语义。

## 2. 主要文件

- `crates/xy-reader-model/src/{scope.rs,lib.rs,search/mod.rs,search/source_request.rs}`。
- `crates/xy-reader-source/src/{config.rs,failure.rs,lib.rs,pipeline/fetch.rs,scheduler.rs,search_batch.rs,search_batch_runner.rs,sync.rs}`。
- 新增：`crates/xy-reader-source/src/event_queue.rs`(314) + `event_queue/tests.rs`(122)、`scheduler/gate.rs`(127)、`search_session.rs`(292) + `search_session/{options.rs(41),plan.rs(105),worker.rs(223)}`、`tests/search_session_phase1.rs`(402，集成测试)。
- 文档：`docs/spec/XY-SPEC-003_内部接口契约_v1.7.md`、`docs/archive/spec/XY-SPEC-003_内部接口契约_v1.6.md`、`docs/archive/README.md`、`docs/plan/XY-PLAN-030_*`、`docs/design/XY-ARCH-010_*`、`docs/design/XY-ARCH-011_*`、`docs/adr/XY-ADR-0000_*`、`00-项目文档总索引.md`、`docs/test/evidence/adr0020/phase1_verification.md`。

## 3. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo check -p xy-reader-model -p xy-reader-source --lib --offline` | 通过、0 warning |
| `cargo test -p xy-reader-model --lib --offline` | 41 passed / 0 failed（含监听句柄注销/子令牌移除 2 项新增） |
| `cargo test -p xy-reader-source --lib --offline` | 18 passed / 0 failed（含 event_queue 5 项、旧 shim 末批判定回归 1 项、policy/deadline 既有项） |
| `cargo test -p xy-reader-source --test search_session_phase1 --offline` | 7 passed / 0 failed（首结果即时与输入序、软截止暂停与恢复、停止快速返回且不记健康失败、超时诊断与容量 1 计数守恒、旧 shim 硬超时部分结果、JS 超时映射、host gate 5/2/1） |
| `cargo test -p xy-reader-source --offline` | 全量通过：lib 18、phase1 7、content 5、core 6、failures 4，共 40 passed / 0 failed |
| `cargo fmt --all` | 已执行 |
| `python3 tools/engine_gate.py` | `v1.6 errors=0 warnings=0` |
| `python3 tools/ui_gate.py` | `app.slint=750`，errors=0 / warnings=0 |
| `git diff --check` | 通过 |

说明：按 `XY-PLAN-030 §1.3`，本机 3.9 GiB 环境不跑完整 workspace/桌面链接；完整编译、桌面壳测试、`xy-doctor` 与全量门禁由推送后的 GitHub Actions `ci.yml` 负责，结果待回填 §4。未推送 `build-linux-*`/`build-win-*` 标签（本 Phase 无桌面 UI 行为变化）。未将本地轻量结果写成全量通过。

## 4. GitHub Actions

- 最终通过：run `52907807257`（`ci.yml` #102，job `fmt-test-gates`，commit `dcc6182`，分支 `task/adr0020-search-session-20261231`）：**success**（10m 13s）。根 workspace fmt + test（含 `xy-doctor`）、独立桌面壳 fmt/build/test、`xy-doctor`、UI 边界门禁、引擎切片架构门禁均通过；200 源私有夹具按无 corpus 跳过。
- 迭代失败记录：run `52902931879`（#100，`10731cd`）根 workspace test 因 Phase 1 时间断言对慢 runner 敏感而失败（已改相对/宽松断言）；run `52905975560`（#101，`697907f`）旧流式测试暴露 shim 末批竞态（streamed 18 vs final 19），已修复并补回归单测；run #102 转绿。
- 未推送 `build-linux-*`/`build-win-*` 标签（本 Phase 无桌面 UI 行为变化）。

## 5. 问题与偏差

- `on_cancel` 最初注册监听后立即丢弃句柄导致监听器被注销，旧测试 `parent_cancel_propagates_to_child_and_listener_fires_once` 失败；改为保留监听器随令牌存活后通过。
- `event_queue` 容量淘汰测试预期写错（merge 后最旧结果随后被最新 Result 淘汰），已按正确语义修正测试断言。
- 旧测试 `failure_normalization_and_health_counting` 的 mock 传输层返回 `HttpFailureKind::Cancelled` 且期望进入 `outcome.failures`；已改为仅在 `ParentCancel`/`HardTimeout` 排除 `Cancelled` 失败，`Completed` 保留源级取消失败，旧测试通过。
- 集成测试时间断言在负载较高的 3.9 GiB 本机及 GitHub runner 上出现波动：改为相对/宽松边界——首结果测试慢源延迟 1_500ms、单源预算 10s、断言首结果 <1s 且比总完成早 ≥500ms；软截止恢复测试改为断言“暂停时 pending=8−scanned、请求数=scanned、resume 后恰好完成 pending 数”，不再依赖固定 80ms/2 源；用户停止与旧 shim 硬超时改用 800ms 慢源与 500ms 返回上界，resume 窗口 `soft_deadline_ms=None`。仅调整测试稳定性，不改生产语义；`tests/search_session_phase1.rs` 400 行满足新文件 ≤400 行门禁。
- **CI run `52905975560` 暴露真实竞态（已修）**：`twenty_source_streaming_batches_order_and_dedupe` 在旧 shim 上出现 streamed 18 vs final 19。根因：`SessionCounters::mark_finished` 先于源事件入队，`drain_events` 生成的 `Progress.scanned` 可先于该源 `Result/SourceFinished` 被 `BatchCollector` 看到并使其把 `completed_sources` 推到总数，随后任一 `SourceFinished` 提前触发 `final_batch=true`，晚到的 `Result` 被留在 pending 永不刷新。修复：`BatchCollector` 拆出 `finished_sources`，只按非取消 `SourceFinished` 计数触发末批；`Progress.scanned` 仅用于展示。新增单测 `collector_progress_snapshot_does_not_trigger_premature_final_batch` 并本地重复运行旧流式测试 5 次通过。
- **实现边界（如实记录，不得写成已完成）**：
  - `SyncSource::search_session` 仍由每个实例自建 runtime `block_on`，共享 engine runtime/线程池基线归 Phase 5。
  - 换源两轮/deferred 自动切换、候选详情/目录/字数补齐与并发/超时约束归 Phase 3；Phase 1 仅初始化/上报 `round2_*`。
  - 书源批量校验归 Phase 4；`NativeBookDiscovery`/`BookDiscoveryPort::search_books_session` 生产接线、App `SearchSession`、桌面 16ms 投影与 UI 状态归 Phase 2。
  - `SearchSessionOptions` 软截止默认 120s 与结果队列容量 256 仍为待压测冻结候选值，未写成达标；换源 60s/30s、校验 600s、补齐 8/30s 等未在本 Phase 冻结。
  - 旧 `search_batch` shim 保留 `overall_timeout_ms` 硬停与 `max_inflight_sources` 并发映射；旧 120ms 定时器已移除但 shim 按 `batch_max_items`/末批合批，旧调用方行为以外层接口兼容为准。

## 6. 约束符合性

- 遵循 `XY-ARCH-007/008/010/011` 与 `XY-SPEC-003 v1.7`：模型只放契约/取消令牌 API，源引擎只放调度/会话/事件队列/纯策略；未新增依赖、未改 `Cargo.lock`/schema/Route/Overlay/Slint；新增源码文件均 ≤400 行，`mod.rs`/`lib.rs` 仅声明/重导出。
- 文档同 commit 更新：规范先行（`XY-SPEC-003 v1.7` + 归档 v1.6）、实现记录、计划状态、ARCH/ADR 现状、总索引与证据同步；未实测项标注待验。
