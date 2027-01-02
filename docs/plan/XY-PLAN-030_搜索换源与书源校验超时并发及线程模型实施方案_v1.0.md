# XY-PLAN-030：搜索、换源与书源校验超时并发及线程模型实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-030 |
| 日期 | 2026-12-31 |
| 状态 | 实施中·Phase 0 已完成（`XY-IMPL-087`）；Phase 1 已实现并 CI 通过（`XY-IMPL-090`，GitHub CI run `52907807257` success）；Phase 2 已实现（`XY-IMPL-091`，本地轻量验证通过，GitHub CI run `52915562478` success）；Phase 3 已实现并 CI 通过（`XY-IMPL-092`，GitHub CI run `52925871737` success）；Phase 4 已实现并 CI 通过（`XY-IMPL-093`，GitHub CI run `52933010051` success）；Phase 5 缺口已实现并 CI 通过（`XY-IMPL-094`，GitHub CI run `52945292916` success）；Phase 6 观测/合成测试与压测已实施并 CI 通过（`XY-IMPL-095`，GitHub CI run `52949390501` success）；发现 P6-G1 阻塞池并发截断且真实外网/低配真机/GUI 未验，计划保持实施中；**2027-01-02 WP4 核对**：P6-03 真机本地夹具交互与低配冒烟已由 Windows 10 真机证据关闭（见 `XY-IMPL-106 §8`），P6-02 真实外网/长窗口仍待 `external-*`/人工证据，P6-04/P6-05、引擎微基准与阈值冻结仍保留，计划保持实施中 |
| 基线 | 分支 `task/remove-legacy-text-engine-20261230`，提交 `fb7aadc`（实现分支累计见 `XY-IMPL-087/090`） |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-010 v1.2`、`XY-ARCH-011 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-007 v2.0`、`XY-ARCH-009 v1.0`、`XY-ADR-0013`、`XY-SPEC-003 v2.1`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1`、`XY-PLAN-013/014` |
| 协同依据 | `XY-PLAN-029`（WIN-024 的 15s 流式现状）、`XY-RUNBOOK-002`（GitHub 构建按需触发）、`XY-IMPL-086`（当前 711 源背景） |
| 范围 | 搜索引擎调度与超时/取消/软截止、应用层会话状态与计数、桌面搜索/换源/书源校验投影、共享线程与网络配额、测试/压测/文档收口 |
| 不包含 | 新页面/新路由/新浮层、视觉改版、数据库 schema 变更、新增依赖或改 `Cargo.lock`、Android 新壳实现、旧引擎回退、真实外网书源语料入库 |

> **遗留问题收口**：Phase 6 后的剩余问题（P6-01 阻塞池并发、P6-02 真实外网/低配/长窗口、P6-03 GUI/Windows 真机、P6-04 同步桥/DB/启动线程、P6-05 校验 JS Check 门、P6-06 基准代表性）及对应方案见 [`XY-PLAN-032`](XY-PLAN-032_XY-PLAN-030遗留问题清单与收口方案_v1.0.md)；在本清单收口前本计划保持“实施中”。

---

## 1. 目标与硬约束

### 1.1 目标

按 `XY-ADR-0020` 把以下目标态落地为可测试、可观测、可回滚的实现：

1. 线程数固定；按可搜索源数 `N` 调整异步并发许可，不以并发数创建 OS 线程；搜索/换源/校验/补齐共享 engine runtime。
2. 搜索 lane 1 个专用线程、同一时刻只归属一个搜索/换源会话；`Paused` 释放 lane，`Stopped` 终态不可继续。
3. 三层超时取 `min`（内层 HTTP/WebView/JS、外层单源预算、会话软截止）；取消普通搜索 15s 硬总超时，15s 仅作进度提示。
4. 软截止状态机 `Running → Draining → Paused → Running/Stopped`；`Draining` 不派发新源、不补位，`Paused` 保留队列/deferred。
5. 任一源成功立即上前端；UI 16ms drain 并按帧合并；结果队列有界按 `source_key`/`detail_key` 合并，进度使用独立原子计数。
6. 换源首轮/第二轮分开计时与计数，deferred 只重试一次；候选补齐并发 8、单源 30s、复用搜索 host gate 5。
7. 书源校验真实批量执行：桌面 8/低配 4/最大 16、单源 180s、软截止 600s、独立每 host 2、失败不自动重试。
8. 诊断字段 `timeout_stage`、`phase`、`source_key`、`elapsed_ms`、`rule_fragment`（或规则 hash）可定位；取消与软截止暂停不算源失败。
9. 线程基线落地：UI 池 4/2（队列 128=交互 32+后台 96，无 overflow 线程）、CPU/JS 4/2、词典 JS 2/1、DB 写 1/读 2/1、日志 1（队列 1024）、下载协调 2/1、WebView sidecar 并发 2/1。

### 1.2 文档与代码约束

- 遵守 `XY-ARCH-007/008/009/010/011`：`xy-reader-model` 放契约/只读数据；`xy-reader-source` 放调度、超时、管道；`xy-reader-app` 放用例与业务状态机；`apps/reader-desktop` 仅 Binder/投影/回调；业务状态不得进入 `.slint`。
- 不新增 Route/Overlay/页面 ID；搜索/换源/校验控件复用现有页面结构与 `SearchUi` 回调风格，`app.slint` 不得超过 760 行；若必须拆 Slint，先更新 `XY-ARCH-008` 与 `ui_gate` 基线，不得悄悄抬线。
- UI 只读 App 快照：会话状态、队列、deferred、轮次、取消令牌归 App/Feature；Binder 不复制状态机，不自行推进轮次。
- 线程/池由 Host/Platform 注入；Feature 不创建线程池/runtime；async 上下文禁止 `block_on`；共享 engine runtime 只在 `SyncSource`/搜索 lane 桥接层使用。
- 不新增依赖、不改 `Cargo.lock`、不改 schema v11、不改迁移；诊断字段新增须 `serde(default)` 保持既有 JSON/缓存读取兼容。
- 新文件 ≤400 行，优先拆分而非继续膨胀 `search_batch.rs`、`discovery.rs`、`search.rs`、`book_switch.rs`；超阈值前先拆模块。
- 目标态参数未经实测不得写成“达标”；待压测冻结项在计划/实现记录中保持“待冻结”标注。
- 实现完成后同步 `XY-ARCH-010/011 §10` 现状差距、`XY-ADR-0000` 索引、`00-项目文档总索引.md` 与实施记录 `XY-IMPL-087`（拟名）；证据放 `docs/test/evidence/adr0020/`。

### 1.3 编译、测试与构建位置（GitHub 优先）

- **不在本地 3.9 GiB 环境跑完整 `cargo build/test`**；只做文档检查、`git diff --check`、轻量静态检查（必要时单个无链接文档脚本）。
- 每次推送实现分支自动触发 GitHub Actions `.github/workflows/ci.yml`：根 workspace fmt/test、桌面壳独立 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate`、bench 骨架编译。
- Linux release/GUI 产物：CI 绿后推送 `build-linux-*` 标签触发 `linux-build.yml`；用于 Xvfb GUI 回归，不替代 Windows 真机。
- Windows 产物/真机：推送 `build-win-*` 标签触发 `windows-build.yml`；真机结论由人工回写，未真机不得写通过。
- 不在实现分支推送时打构建标签；同一提交只保留一次 CI 运行，构建标签单独触发 release 工作流。

---

## 2. 现状差距（代码核查，2026-12-31）

| 领域 | 当前实现 | 与 ADR-0020 差距 |
|---|---|---|
| 搜索超时 | `NativeBookDiscovery` 单源 `min(effective, 8000)` + `overall_timeout_ms=Some(15_000)` | 单源应为 60s、取消 15s 硬总超时、120s 软截止；15s 仅提示 |
| 搜索调度 | `search_batch_with_updates` 为全部 eligible 源 `tokio::spawn`，靠调度器 gate | 应按 `C_eff` 固定异步 worker 从队列取源；无搜索 lane 单会话 |
| 结果回传 | `mpsc::unbounded_channel`；`batch_window_ms=120`/`batch_max_items=8` 固定合批 | 应首成功即发事件、有界队列按 key 合并、UI 16ms 合并；计数用原子变量 |
| 会话状态 | 仅 `SearchState::Loading/Streaming/...`，停止即取消、无暂停/继续/deferred | 需 `Running/Draining/Paused/Stopped/Completed` 会话对象，Paused 释放 lane，Stopped 不可继续 |
| 网络配额 | `SourceScheduler` 单一 `max_requests_per_host`（桌面装配 32）与 `max_inflight_sources=32` | 需全局 64/交互保底 16、搜索/换源 24+host 5、校验 8+host 2、下载 4+host 1 |
| 换源 | `FindBookSourceCandidates` 先等全部搜索完，再逐个 `load_book_detail`/`fetch_chapters`；`verify_runner` 串行 tick | 需候选即显示、首轮 15s/60s 软截止、第二轮 25s/30s、deferred 重试一次、补齐并发 8/30s/复用 host 5 |
| 书源校验 | `on_recheck_source` 仅设置提示文案；无真实批量/单源校验任务 | 需真实校验执行、并发 8/4、180s/源、600s 软截止、独立 host 2、每源完成即更新 |
| UI/线程池 | `AsyncTasks` 桌面 4 线程、Job 队列 256、结果队列 256；满时创建 `xy-ui-task-overflow` 线程 | 需队列 128=交互 32+后台 96，池满拒绝不回退临时线程；低配 2 线程配置 |
| 其他横切 | `SyncSource` 每实例自建 1 worker tokio runtime；`SqliteReaderStore` 单连接；`JsPool` clamp 1–6、默认 4；无独立日志队列/词典独立池基线 | 需共享 runtime、DB 只读连接 2/1、JS/词典池分档、日志队列 1024、下载协调/WebView 并发上限 |

> 当前 `recheck_source` 无真实网络校验；实施阶段 4 需先定义清晰的“校验”语义（编译规则 + 搜索/发现/详情/目录/正文按源能力执行阶段探测），不得以编译通过冒充可用。

---

## 3. 分层方案

### 3.1 契约层 `xy-reader-model`

新增/扩展（建议名称，语义不得改变）：

- `SearchSessionPhase`：`Running | Draining | Paused | Stopped | Completed`。
- `SearchProgressSnapshot`：`phase/scanned/active/pending/success/failed/timeout/cancelled/deferred/round2_scanned/round2_total/total_sources`。
- `SearchTimeoutStage`：`connect/read/call/source_budget/js/webview`；`SearchPhase` 复用现有 `stage` 值 `search/explore/info/toc/content`。
- `SearchEvent`：结果项事件（按 `detail_key`）、源完成事件（成功/失败/超时/取消 + 诊断）、进度快照事件、阶段变化与最终事件。
- `SearchResumeState`：`remaining_source_keys`、`deferred_source_keys`、`round`、`query`；由 App 会话持有并传回端口续跑，不把 `BookSource` 暴露到 UI。
- `SourceFailure` 兼容扩展：新增 `timeout_stage: Option<SearchTimeoutStage>`、`elapsed_ms: Option<u64>`、`rule_fragment: Option<String>`（均 `serde(default)`），`phase` 序列化映射到现有 `stage`；用户取消 `kind=Cancelled` 且诊断 `cancelled_by_user`，不记超时。
- 新端口能力：在 `BookDiscoveryPort` 增加默认退化为旧 `search_books_streaming` 的会话方法（或独立 `BookSearchSessionPort` 由 `SearchBooks` 持有）；`NativeBookDiscovery` 实现真会话，旧测试/夹具实现无需大改。

### 3.2 源引擎层 `xy-reader-source`

- `policy.rs`：并发分档、host/global gate 默认值、场景预算常量与 `low_memory` 档位；纯函数可单测。
- `deadline.rs`：`TimeoutBudget` 组合 `min(源剩余预算, HTTP 阶段超时, WebView 10s, JS job 超时)`；预算耗尽时产生带 `timeout_stage`/`phase`/`elapsed_ms` 的 `SourceFailure`。
- `search_batch.rs` 拆分：调度/worker 池（按 `C_eff` 取源）、`Draining/Paused` 协调、最终聚合；结果回调不再经 120ms 定时批。
- `event_queue.rs`：有界结果队列（256/512 待压测）+ 按 key 合并 + 非阻塞 `try_emit`；`SessionCounters` 独立原子计数，供每帧快照读取。
- `scheduler.rs`：请求类别配额（`Search`/`Check`/`Download`/`Interactive`）；搜索/换源共用 host 5，校验独立 host 2；全局 64 交互保底 16；`EngineConfig` 旧字段保留兼容映射但生产不再使用 32。
- `check_batch.rs`：书源校验批量执行器（共享 runtime 并发许可、每源 180s、完成即事件、软截止 600s）。
- `SyncSource`/桥接：提供搜索 lane 单线程执行入口与 resume 重提交；共享 engine runtime 由装配层注入，禁止每个 `SyncSource` 自建 runtime。

### 3.3 应用层与桌面壳

- `xy-reader-app`：新增 `SearchSession`（状态机、队列/deferred/resume、取消/继续/停止、原子计数/快照）；`BookSwitchFeature` 改为会话式候选流，补齐与候选校验共用独立补齐池；新增 `CheckBookSources` 用例与 Feature 状态。
- `apps/reader-desktop`：`search.rs`/`search_callbacks.rs` 提交/继续/停止搜索会话，16ms drain 合并投影；`book_switch.rs`/`projection.rs`/`verify_runner.rs` 改消费流事件；`source.rs` 接真实单源/批量校验；`async_tasks.rs` 双队列与低配档位，移除临时线程。
- Slint：搜索页/换源页/书源管理页显示进度、在途、待搜索、deferred、分轮计数、继续/停止按钮与“详情待补齐”；只绑定 App 快照与回调，不写状态机。

---

## 4. 分阶段实施

### Phase 0：契约、策略常量与迁移兼容（已完成，`XY-IMPL-087`，2026-12-31）

- 文件：`crates/xy-reader-model/src/search/{source_failure.rs,source_request.rs}`、`crates/xy-reader-source/src/{config.rs,policy.rs(新),deadline.rs(新)}`、`xy-reader-app/src/search/**`。
- 文档先行：同步 `XY-SPEC-003 v1.5`（新会话端口/快照/诊断字段与 `§2.13` UI 回调契约；若改现有接口先升版本并记变更）；不改 `XY-SPEC-001`/schema；`XY-ARCH-008` 仅在新增回调/投影字段时按现有补充惯例更新，不新增 Route/Overlay。
- 工作：定义 §3.1 类型/端口默认实现；策略常量和 `low_memory` 档位；`SourceFailure` 兼容字段；测试固定值表（N 分档、超时 min、host gate）。
- 退出：旧测试全绿（由 GitHub CI 验证）；无生产行为变化；`cargo fmt`、`engine_gate`、`ui_gate` 通过。
- 实施结果（2026-12-31）：已完成上述契约/策略/超时纯函数与兼容字段；`XY-SPEC-003 v1.6` 已先行同步、v1.5 归档；本地轻量验证 `xy-reader-model --lib` 39 passed、`xy-reader-source --lib` policy 5 / deadline 4 passed；GitHub CI run `52881756040`（`358f341`）根 workspace/桌面壳/`xy-doctor`/`ui_gate` 通过，`engine_gate` 因既有 4 项超线失败（非 Phase 0 引入），Phase 1 起需先处理该基线债务。详见 `XY-IMPL-087`。

### Phase 1：搜索引擎会话语义与超时/背压

- 文件：`crates/xy-reader-source/src/{search_batch.rs,search_batch_runner.rs,scheduler.rs,engine.rs,scope.rs,sync.rs,event_queue.rs(新),deadline.rs(新)}`、`xy-reader-net`/`xy-reader-js` 对应超时映射点。
- 工作：
  1. 以 `C_eff` 个异步 worker 从队列取源，替换全量 spawn；搜索/换源/校验各自配额，host gate 共用/独立按 ADR。
  2. 实现 soft-deadline：到点进入 Draining、停派新源、在途继续、不补位；在途归零返回 Paused + `SearchResumeState` + 快照；父取消返回 Stopped 终态；继续按新窗口重提交剩余。
  3. 结果事件立即入有界队列，满时按 `source_key`/`detail_key` 合并；计数器在源完成/超时/取消/软截止各路径准确更新；失败明细环形缓冲。
  4. HTTP connect/write/read/call、WebView 10s、JS 3s(3～8s)、单源预算按 `min` 生效；`timeout_stage/phase/elapsed_ms/rule_fragment` 写入失败；用户取消与暂停不记源健康失败。
  5. 旧 `search_batch_with_updates` 保留为兼容 shim（由新会话驱动，末批汇总），生产路径不再等待 120ms 定时器。
  6. 补 `SourceCancel` 子令牌/监听器可注销句柄（`xy-reader-model`），为会话替换/停止时的 `SourceCancel` 泄漏收口提供 API；旧 `on_cancel` 保持兼容。
- 退出：新增引擎单测通过；旧引擎 API 兼容测试全绿；`search_batch.rs` 拆分后单文件 ≤400 行。
- 实施结果（2026-12-31）：已完成引擎侧会话调度/软截止/暂停/停止/事件队列/超时诊断映射与旧 shim（`XY-IMPL-090`、`XY-SPEC-003 v1.7 §2.14.7`）。实际文件为 `xy-reader-model/src/{scope,search/source_request,search/mod,lib}.rs` 与 `xy-reader-source/src/{scheduler.rs,scheduler/gate.rs,search_session.rs,search_session/{options,plan,worker}.rs,event_queue.rs,event_queue/tests.rs,search_batch.rs,search_batch_runner.rs,sync.rs,config.rs,failure.rs,pipeline/fetch.rs,lib.rs}` + 集成测试 `tests/search_session_phase1.rs`；`deadline.rs` 已在 Phase 0 落盘、本 Phase 直接接线，未新改 HTTP/JS 网络层超时常量，只完成阶段归因与源预算耗尽标注。`SyncSource::search_session` 仍由实例 runtime `block_on`；换源两轮/deferred 自动切换、候选补齐、书源校验、`NativeBookDiscovery`/App/桌面 UI 与共享 runtime 仍归后续 Phase。本地验证：`xy-reader-model --lib` 41 passed、`xy-reader-source` 全量 40 passed（lib 18、phase1 7、content 5、core 6、failures 4）、`engine_gate` 0/0、`ui_gate` `app.slint=750` 0/0；GitHub CI run `52907807257`（`dcc6182`）success。软截止 120s/队列 256 等仍为待压测冻结候选，未写成达标。

### Phase 2：应用层搜索会话与桌面搜索 UI

- 文件：`xy-reader-app/src/search/**`、`features/search/**`、`assemble.rs`、`host.rs`；桌面 `bindings/search.rs`、`search_callbacks.rs`、`async_tasks.rs`、`SearchPage.slint`（按需）。
- 工作：
  1. `SearchSession` 持有队列/deferred/取消令牌/句柄；AppScope/门面只保留当前句柄；新搜索取消并替换旧暂停会话，停止/替换注销子令牌。
  2. Paused 时 `SearchSession` 提交的任务返回、搜索 lane 回待命；继续只对 Paused 有效并立即禁用按钮防连点；Stopped 不可继续。
  3. `SearchState` 扩展 Draining/Paused/Stopped 投影并保留 Streaming 首结果即显；15s 仅显示进度提示；停止 UI 1s 内进入停止中/已停止。
  4. 桌面改为通过搜索 lane 单会话提交；事件经 UI 16ms drain 合并模型更新，绑定只读快照。
- 退出：Feature/绑定测试覆盖状态转移与连续点击；无新增 Route/Overlay；`app.slint` 行数不超基线；Windows/Linux 真机或 Xvfb 验证后回写结果。

#### Phase 2 实施结果（2026-12-31）

- 已完成 App `SearchSession`/`SearchSessionTask` 状态机（Paused 可继续且防连点、Stopped 终态不可继续、新搜索替换取消旧令牌、16ms 投影）、`BookSearchFeature` 会话方法、`SearchState` 新增 Draining/Paused/Stopped、Native/Composite 真会话接线、`SyncSource::search_session` 超时语义修正、桌面 `xy-search-lane` 单线程 lane 与 256 事件队列、`SearchUi` 继续/停止回调与 15s 进度提示；`app.slint=752 ≤760`，无新 Route/Overlay/global。本地验证：`xy-reader-app --lib` 47 passed、`xy-reader-source` 40 passed、app/desktop `cargo check` 通过、`engine_gate` 0/0、`ui_gate` 752/0/0；GitHub CI run `52915562478`（#104，`d7e7d84`）success（8m 2s）。未执行 Xvfb/Windows 真机 GUI 交互验证；初始 run #103 暴露桌面壳单独 fmt 要求，已修。细节见 `XY-IMPL-091` 与 `docs/test/evidence/adr0020/phase2_verification.md`。

### Phase 3：换源两轮、候选即时显示与补齐

- 文件：`xy-reader-app/src/library/usecases/find_book_source_candidates.rs`、`verify_book_source_candidate.rs`、`features/book_switch/{feature.rs,state.rs}`、`xy-reader-source` 补齐/批处理模块、桌面 `bindings/book_switch/{mod.rs,projection.rs,verify_runner.rs}`、`BookSwitchPage.slint` 相关状态行。
- 工作：
  1. 首轮 15s/源、软截止 60s；超时进 deferred 不立即重排；首轮清空自动第二轮 25s/源、软截止 30s、最多重试一次。
  2. 每个成功候选立即发事件并进入列表；候选详情/目录/字数补齐与候选校验共用独立许可池（并发 8、单源 30s、复用搜索 host 5、失败不重试），结果按 `source_key` 合并更新，优先可见/前部候选，随会话取消。
  3. UI 分轮显示“首轮已扫描 X/N、在途 Z、待搜索 Y、deferred D”“第二轮已重试 W/D”；deferred 不混入首轮计数；未补齐行标“详情待补齐”。
- 退出：换源测试覆盖 deferred、第二轮、继续顺序、补齐并发/超时/取消；旧串行 `verify_runner` 移除或仅保留兼容单测。

#### Phase 3 实施结果（2026-12-31）

- `XY-IMPL-092`：App `BookSwitchSession/BookSwitchSearchTask/BookSwitchEnrichTask` 落首轮 15s/60s、deferred 自动第二轮 25s/30s 且最多重试一次、暂停继续防连点/停止终态不可继续、候选即时显示与补齐按 `detail_key` 合并/剔除当前书/失败不重试/随会话取消；桌面 `switch_enrich.rs` 固定 8 线程共享许可池（补齐与 `verify_runner` 共用，队列 32/结果 256），搜索/换源共用单 lane，候选行按 `set_row_data` 合并，`ReaderUi/ReaderPage` 增加继续/停止与“详情待补齐”标注；`app.slint=756`。
- 验证：本地 `xy-reader-app --lib` 53 passed（新增 6 项）、`xy-reader-source` 全量通过、桌面 `cargo check` 通过、`engine_gate` 0/0、`ui_gate` 756/0/0；GitHub Actions `ci.yml` run `52925871737`（#105，commit `b77e982`）success（10m 33s）；Xvfb/Windows 真机未验项见 `XY-IMPL-092` 与 `docs/test/evidence/adr0020/phase3_verification.md`。未新增依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；换源 60/30s、补齐 8/30s、队列 256/512 仍为待压测冻结候选。

### Phase 4：书源批量校验

- 文件：`xy-reader-app/src/library/usecases/`（新增 `check_book_sources.rs`，扩展 `verify_book_source_candidate.rs` 语义边界）、新增/扩展 source check Feature、`xy-reader-source/src/check_batch.rs`、桌面 `bindings/source.rs`、`source_projection.rs`、`SourcePage.slint`（仅必要按钮/状态行）。
- 工作：
  1. 定义校验阶段：静态编译/规则诊断 + 按源能力执行搜索/发现/详情/目录/正文探测；阶段失败记录 `stage/timeout_stage`，不把“编译通过”当“可用”。
  2. 并发桌面 8/低配 4/最大 16，单源 180s、软截止 600s、独立每 host 2、共享 runtime 许可不建池；每源完成即更新行和进度；失败不自动重试，可手动重试失败项；支持暂停/继续/停止沿用会话契约。
  3. 当前 `on_recheck_source` 改为真实异步校验；批量入口复用现有书源管理操作区，不新增路由/浮层。
- 退出：校验服务/Feature 测试覆盖 180s/600s、并发与 host 2、单源失败隔离；UI 只读投影验证。

#### Phase 4 实施结果（2026-12-31）

- `XY-IMPL-093`：`xy-reader-model` 新增 `SourceCheckStage/Status/Result/ProgressSnapshot/ResumeState/SessionLimits/Outcome/Event` 与 `BookSourceCheckPort`；`xy-reader-source` 新增 `check_batch.rs`/`check_source.rs`（既有 runtime 上 `JoinSet` 按 `effective_check_concurrency` 派发、不建池；单源 180s 共享预算覆盖静态→搜索/发现→详情（含目录）→首章正文；软截止 600s `Running→Draining→Paused` 仅返回未开始源 keys、取消 `Stopped` 不可继续、每源完成即时事件；`check_http` 直连阶段走 `RequestClass::Check` host gate 2）；`xy-reader-app` 新增 `CheckBookSources`、`SourceCheckFeature`（仅 Paused 可继续且防连点、停止终态、仅重试失败项并保留通过/取消项、运行中禁 retry）与 `verify_source_with_check`；桌面新增 1 线程 `source_check_lane`、`SearchUi` 校验状态属性与继续/停止/重试回调、“校验全部”按钮与行内状态投影（键序不变时按行 `set_row_data`），`verify_book_source_candidate` 保留兼容；`app.slint=756 ≤760`，无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global。
- 验证：本地 `xy-reader-model --lib` 41 passed、`xy-reader-source` 全量通过（新增 `source_check_batch` 6 项）、`xy-reader-app --lib` 59 passed、桌面 `cargo check` 通过、`engine_gate` 0/0、`ui_gate` 756/0/0、fmt/`git diff --check` 通过；GitHub CI run `52933010051`（#106，`891d5c2`）success（10m 32s）。未执行 Xvfb/Windows 真机 GUI、真实外网大批量/600s 软截止压测；JS `java.ajax` 的 Check 门隔离留待 Phase 5；180s/600s/8·4·16/host gate 2 保持待压测冻结候选。详见 `XY-IMPL-093` 与 `docs/test/evidence/adr0020/phase4_verification.md`。

### Phase 5：线程池、网络配额与数据库读写基线

- 文件：`apps/reader-desktop/src/async_tasks.rs`、`composition/native_source/mod.rs`、`xy-reader-source/src/{scheduler.rs,engine.rs,sync.rs,config.rs}`、`xy-reader-store/src/database/connection.rs`、`xy-reader-js/src/pool.rs`、桌面/平台装配与词典/日志/下载/WebView 协调代码。
- 工作：
  1. UI 池桌面 4/低配 2、队列 128=交互 32+后台 96；移除 `xy-ui-task-overflow` 临时线程，池满返回失败并由调用方显示可读忙态。
  2. `SyncSource` 不再自建 runtime；搜索 lane 1 线程 + 共享 engine runtime 2（上限 4）/低配 1～2；网络配额按 §3.2 落地，原 32 配置退役。
  3. SQLite 写 1 + 只读连接桌面 2/低配 1，读写分离、读走只读连接/通道；不新增迁移；测试锁与 WAL 行为。
  4. JS 池 4/2（保留 `XY-ADR-0013` 每线程 Runtime/每 job Context/64MB/3s），词典 JS 独立池 2/1 且等待 200～300ms 回退缓存；日志线程 1 队列 1024 满时降级丢弃；下载/更新协调 2/1、最多 4 在途/每 host 1/令牌桶 300～500ms；WebView sidecar 并发 2/1。
  5. 逐项核查已有实现，只改缺口，不重复造池。
- 退出：线程/队列常量单测与装配测试；`engine_gate`/`ui_gate` 通过；无临时线程创建；低配档位可配置。

#### Phase 5 实施结果（2026-12-31）

- `XY-IMPL-094`：UI 任务池改桌面 4/低配 2 worker + 128 双优先级队列（交互 32/后台 96），满拒绝且删除 overflow 线程；`SourceEngine::shared_runtime()` 桌面 2/低配 1（上限 4）被全部 `SyncSource` 复用，不再每桥自建 runtime；SQLite 单写 + 只读连接桌面 2/低配 1（WAL/`query_only`，内存库回退）并覆盖主要读路径；通用 JS 4/2、词典 JS 独立 2/1 + `timeout_ms=250` 与最近 64 条缓存回退；有界日志线程 1/队列 1024（满时 trace→debug→info 降级丢弃，非阻塞入队），桌面原 `eprintln!` 技术日志迁移并安装 `logs/xingyue.log`；下载协调桌面 2/低配 1、队列 64、全局 4 在途、per-host 1 并发 + 400ms 令牌桶，字体下载/导入不再建每请求线程；WebView sidecar 并发 2/1 可取消门禁；低配统一由 `XINGYUE_LOW_MEMORY=1/true` 配置。
- 验证：`xy-reader-model --lib` 41、`xy-reader-store --lib` 36（新增读池）、`xy-reader-js --lib` 1、`xy-reader-platform --lib` 32（新增日志/下载/sidecar 8 项）、`xy-reader-app --lib` 59、`xy-reader-source` 全量通过（lib 21，新增共享 runtime 2 项）、桌面 `cargo check` 通过、`engine_gate` 0/0、`ui_gate` 756/0/0、fmt/`git diff --check` 通过；GitHub CI run `52945292916`（#109，`47de751`）success（7m 35s）。未迁/未验：搜索 lane 1、校验 lane 1、换源补齐 8 仍为固定同步桥线程（内部共用共享 runtime），DB 同步端口未全面 `spawn_blocking`，章节缓存启动维护仍 1 个一次性启动线程；GUI/真机/低配真机/外网压测未跑；180s/600s/8·4·16/队列 256/512 保持待压测冻结候选。详见 `XY-IMPL-094` 与 `docs/test/evidence/adr0020/phase5_verification.md`。

### Phase 6：观测、测试矩阵、压测与文档收口

- 文件：`xy-reader-source` 指标/诊断、桌面诊断投影、各 Phase 实施记录（已落 `XY-IMPL-087` Phase 0、`XY-IMPL-090` Phase 1）、`docs/test/evidence/adr0020/`、相关 ARCH/ADR 现状节与总索引。
- 工作：
  1. 诊断/日志字段与原子计数快照落地；不记录正文/完整规则/凭证；`rule_fragment` 截断。
  2. 建立测试矩阵（见 §5），补齐 711 源脱敏夹具/合成 200～711 源用例；压测记录真实环境、命令、结果、未测项。
  3. 实测冻结项：软截止 120/60+30/600s、补齐 8/30s、队列 256/512、阈值 1000、低配单源；依据实测回写 ADR/ARCH/计划与实现记录，不得只在代码里改常量。
  4. 同步 `XY-ARCH-010 v1.2 §10`、`XY-ARCH-011 v1.2 §10` 现状差距、`XY-ADR-0020` 实施状态/后果、`XY-ADR-0000` 与总索引；按 Phase 新增 `XY-IMPL-*` 记录每阶段验证与未验项。

#### Phase 6 实施结果（2026-12-31）

- `XY-IMPL-095`：①诊断脱敏兜底——`SourceFailure::with_request` 去 query/fragment/userinfo 并按字符截断 512，测试拆至 `source_failure/tests.rs`（模型文件 244 行 ≤400，`engine_gate` 0/0）；②新增 `tests/synthetic_scale.rs` 2 项合成 711 源测试（队列容量 4 满压测下原子计数与总数守恒；加速 60ms 软截止暂停/继续，剩余源完整恢复、请求总数 711 无重复）；③新增 `examples/adr0020_phase6_bench.rs` + `docs/test/evidence/adr0020/phase6_bench.json`，并接入 CI 冒烟；④`phase6_verification.md` 建立 §5 测试矩阵映射并记录合成压测与冻结结论。
- 合成实测（Linux 2 核 debug、无外网）：711 源队列会话容量 256/512 均 completed、`scanned=success=total=711`、`final_items=711`，首成功事件距首次 fetch 返回 11ms/10ms（≤16ms），墙钟 453/364ms；软截止 20ms 窗口 paused scanned=39/pending=672/active=0，继续后仅跑 672 源 completed，总请求 711；直推队列 711 唯一 key：256 淘汰 455、512 淘汰 199。
- **P6-G1 新发现（阻塞收口）**：并发档位 24 vs 12 合成压测两者 `peak_concurrency=4`、墙钟 3601/3604ms；根因 `xy-reader-source/src/blocking.rs` 的进程级同步 HTTP 阻塞池固定 `(cores*2).clamp(4,16)`，2 核为 4、高核最多 16，截断 24 档位。本轮未改线程模型（需先修订 ADR-0020 §3.1/ARCH-011 线程基线），在修复前并发档位不得写成达标。
- 冻结结论：结果队列默认容量**冻结 256**（合成 711 源两档首结果均 ≤16ms、计数完整、256 占用更低；真实外网复核未做）；普通搜索 120s、换源 60/30s、校验 600s、补齐 8/30s、阈值 1000、低配单源 60s 保持待压测候选。
- 验证：`xy-reader-model --lib` 42、`xy-reader-source` 全量通过（新增 synthetic_scale 2）、`xy-reader-app --lib` 59、桌面 `cargo check`、fmt、`engine_gate` 0/0、`ui_gate` 756/0/0、`git diff --check` 通过；GitHub CI run `52949390501`（#110，commit `17cdd36`）**success**（11m 38s）。真实外网/低配真机/GUI/Windows 真机未验；详见 `XY-IMPL-095` 与 `phase6_verification.md`。

---

## 5. 测试与验收矩阵

| 层级 | 必须覆盖 | 验收方式 |
|---|---|---|
| 引擎单测（`xy-reader-source`） | 并发分档与 `C_eff=min`；host gate 5/2/1；软截止 Draining 不补位、Paused 返回剩余、Stopped 不可继续；队列满合并但计数不丢；超时 min 与 timeout_stage；取消不计健康 | GitHub `ci.yml` `cargo test --workspace` |
| 应用/Feature 测试（`xy-reader-app`） | SearchSession 转移、暂停释放 lane、继续重置窗口防连点、新旧会话替换/取消、换源两轮/deferred/补齐合并、书源校验失败隔离/软截止 | GitHub `ci.yml` 根 workspace test + 定向测试 |
| 桌面绑定/投影测试（`apps/reader-desktop`） | 16ms drain 合并、UI 只读快照、按钮禁用态、停止 1s 内反馈、旧代次丢弃、无 overflow 线程 | GitHub `ci.yml` 独立桌面壳 build/test |
| 兼容/回归 | 旧 `search_batch` API、夹具 `search_books` 默认实现、发现/搜索/换源/书源管理既有测试不回归 | `ci.yml` 全量测试 + `o_explore` 等既有测试 |
| 压测/基准 | 711 源（或合成 711）首轮扫描、120s 软截止、队列满、首结果延迟、并发/内存；低配档位 | GitHub CI bench 冒烟 + 必要时 `workflow_dispatch` 压测记录（未跑标未跑） |
| 人工/环境 | Linux Xvfb GUI 交互，Windows 真机搜索/换源/校验 | 仅 GitHub `build-linux-*` / `build-win-*` 产物验证；未真机不得宣称通过 |

**关键观测断言**：首成功结果事件距源完成 ≤16ms（无 120ms 等待）；同一帧合并后 UI 单次更新；暂停后 lane 不再有阻塞等待；Stopped 后无新源派发；711 源场景下已扫描/成功/失败/超时/取消计数之和与总数一致（失败明细可截断但计数不丢）。

---

## 6. 实施顺序、提交与回退

1. 顺序固定：Phase 0 → 1 → 2 → 3 → 4 → 5 → 6；Phase 1 未过引擎单测不接桌面；Phase 2 未过 Feature/绑定测试不开换源改造；Phase 5 横切可与 Phase 3/4 并行但不得改共享接口语义。
2. 分支/提交：建议从当前基线新建 `task/adr0020-search-session-20261231`；每阶段独立提交并推送，推送即触发 GitHub CI；CI 红先修复，不跳阶段、不打构建标签。
3. 构建标签：阶段 2/4 可推送 `build-linux-*` 验证 GUI；阶段 6 通过后推送 `build-win-*` 真机复核；标签前确认 commit 与 CI 绿。
4. 回退：Phase 0–2 保留兼容 `search_batch` 入口与配置开关；Phase 5 数据库无迁移可回退代码；不恢复 15s 硬总超时作为默认。若软截止状态机出现阻断，降级为“单源 60s + 用户取消 + 无总超时”并保留并发分档/即时上前端，先修订 `XY-ADR-0020` 再继续。
5. 完成定义：全部 Phase 退出条件满足、CI/构建证据与压测记录归档、文档现状同步完成、未验项明确列出；否则计划保持“实施中”，不得标“已关闭”。

---

## 7. 待确认/待压测冻结项

| 项 | 当前计划默认 | 冻结方式 |
|---|---:|---|
| 普通搜索软截止 | 120s | 711 源/低配压测后写入 ADR/ARCH |
| 换源首轮/第二轮软截止 | 60s / 30s | 首轮清空/第二轮真实开始计时的压测 |
| 书源校验软截止 | 600s | 800+ 源批量校验压测 |
| 候选补齐并发/单源超时 | 8 / 30s | 补齐吞吐与对搜索影响测试 |
| 结果队列容量 | 256/512 待选 | 队列满合并与首结果延迟压测 |
| 源数提示阈值 | 1000 | UI 可用性/内存测量 |
| 低配单源是否调整 | 保持 60s | 低配档位实测后决定 |

**Phase 6 冻结结论（2026-12-31，`XY-IMPL-095`）**：结果队列容量冻结 **256**（合成 711 源两档首结果事件距 fetch 返回 11ms/10ms，均 ≤16ms，计数与聚合完整，256 保留上限更低）。其余项因未跑真实外网/低配真机/GUI 可用性保持候选：普通搜索软截止 120s、换源 60s/30s、校验 600s、候选补齐 8/30s、源数提示阈值 1000、低配单源 60s。另发现 P6-G1：同步 HTTP 阻塞池 `(cores*2).clamp(4,16)` 截断 24/12 并发档位（本机 2 核实测 peak=4），需修订 ADR-0020 §3.1 / ARCH-011 线程基线后修复；修复前计划保持实施中。

> **2026-12-31 Phase 6 后续收口补充（`XY-IMPL-096`）**：按 `XY-PLAN-032 §4/§6` 实施搜索主按钮/状态行核心版、手动暂停链路、P6-01 异步 HTTP 端口（合成基准 24/12 峰值达标，P6-G1 合成口径关闭）与 P6-05 JS Check host gate 2；P6-02 真实外网/低配/长窗口、P6-03 Xvfb/Windows 真机、P6-04 同步桥/DB/启动维护线程、P6-06 基准 P50/P95 尚未收口；计划保持“实施中”。

> **2027-01-02 WP4 收口核对（`XY-PLAN-038 §3.8`、`XY-IMPL-106 §8`）**：Windows 10 真机 `build-win-wp3-20270102c` 的默认 `all` 与 `-Perf -Repeat 5` 均已通过，`search-switch` 本地夹具搜索/换源/暂停继续停止与 `low-memory` 冒烟有真机证据；P6-03 按本地夹具/真机交互范围标 `closed`。P6-02 因未提供本地 corpus 未运行 `external-smoke`/`external-stress`，真实外网/长窗口与阈值冻结标 `partial` 保留；P6-04/P6-05 归 `XY-PLAN-032`，P6-06 仅完成 UI/操作侧 P50/P95 采样，引擎微基准仍待原基准工具/计划补齐。整体计划保持“实施中”，不宣称真实外网或阈值达标。
