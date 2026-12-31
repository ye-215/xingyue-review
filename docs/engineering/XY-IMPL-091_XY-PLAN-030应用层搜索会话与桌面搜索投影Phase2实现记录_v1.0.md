# XY-IMPL-091：XY-PLAN-030 应用层搜索会话与桌面搜索投影 Phase 2 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-091 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 2 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/010/011`、`XY-SPEC-003 v1.8`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 实现分支 | `task/adr0020-search-session-20261231`（基线 `ecfd1e3`） |
| 状态 | Phase 2 已实现；本地轻量验证通过；GitHub Actions run `52915562478` success；Phase 3～6 未实施 |

## 1. 实施摘要

- **规范先行**：`XY-SPEC-003` 升版 v1.8，新增 §2.14.8（Phase 2 App `SearchSession`、Native 真会话、桌面搜索 lane 与投影），更新 §2.14.2/§2.14.5/§2.14.6；旧 v1.7 移至 `docs/archive/spec/` 并登记 `docs/archive/README.md`。未新增依赖、未改 `Cargo.lock`/schema/迁移/Route/Overlay/global。
- **App `SearchSession`（`xy-reader-app::features::search::session`）**：权威持有查询、阶段、进度快照、结果（按 `detail_key` 去重）、失败列表、`SearchResumeState`（剩余队列/deferred 最小恢复状态）、取消令牌与是否丢弃后续事件。`apply_event` 消费 `Result/SourceFinished/Progress/PhaseChanged/Final`；`begin_continue` 仅对 `Paused` 且存在 `resume` 生效并立即切 `Running`，重复调用返回 `None`；`stop` 立即取消令牌、把 `pending` 计入 `cancelled`、进入 `Stopped` 并丢弃后续事件；`cancel_for_replace` 用于新搜索替换/关闭/清空。`apply_search_error` 将适配器错误投影为安全文案 Error 并终止会话。
- **`BookSearchFeature` 会话入口**：`prepare_search_session`（取消并替换旧会话、返回 `SearchSessionTask`）、`continue_search`、`apply_search_event`、`apply_search_error`、`stop_search`、`cancel_search_session`、`session()`；`SearchState` 新增 `Draining/Paused/Stopped { items, snapshot }` 投影，`Completed` 复用 `Ready/Partial/Empty/Error` 既有判定；旧同步/流式 API 保留兼容。
- **Native 会话接线**：桌面 `composition/native_source/discovery.rs` 与 `test_support/native_source/discovery.rs` 均实现 `search_books_session`：读取启用文本书源，使用默认 `SearchSessionOptions`（软截止 120s 待压测候选、单源 60s 策略值）调用 `SyncSource::search_session`，并包装事件与结果补齐 `source_name`；`search_books` 旧入口去除 `.min(8_000)` 与 `overall_timeout_ms=15_000`，改为单源 60s、无 15s 总硬超时。`SyncSource::search_session` 仅当 `ctx.timeout_ms > 0` 时覆盖选项超时，`0` 保留策略 60s。`CompositeBookDiscovery` 转发 `search_books_session`，真实/夹具路由不再回落旧同步搜索。
- **桌面搜索 lane（`apps/reader-desktop/src/search_lane.rs`）**：1 个专用 OS 线程 `xy-search-lane`，任务队列容量 2、事件队列容量 256；lane 串行运行 `SearchSessionTask::run`，Paused 时调用返回后线程回到待命，继续由 UI 重新提交；事件满时阻塞 lane 等待 UI 16ms drain，不建临时线程、不丢弃控制事件；适配器 Err 以 `SearchLaneEvent::Failed` 上报。
- **桌面投影与 UI**：`AppState` 持有 `search_lane/search_events/search_started_at`，移除旧 `search_cancel`；`execute_search` 经 `prepare_search_session` 提交 lane；`continue_search`/`stop_search` 与 `SearchUi` 新回调绑定；16ms 轮询 drain 当前代次事件，先全部应用再单次刷新结果模型/状态条，旧代次丢弃；停止立即投影 `stopped` 并禁用继续。`SearchPage` 状态条显示 Drain/Paused/Stopped 计数与继续/停止按钮；运行 ≥15s 仅追加进度提示；`app.slint=752 ≤760`。
- **测试与门禁**：新增 `session_tests.rs` 5 项覆盖暂停继续防连点、停止终态、替换取消旧会话、Draining 投影与令牌状态；桌面绑定测试移至 `bindings/search/tests.rs` 并覆盖新状态码；未新增 Slint 全局、未新增 Route/Overlay。

## 2. 主要文件

- `crates/xy-reader-app/src/features/search/{session.rs(358),session_tests.rs(252),mod.rs(354)}`、`features/mod.rs`、`lib.rs`、`composite_discovery.rs`、`search/usecases/search_books.rs`、`test_support/native_source/discovery.rs`。
- `crates/xy-reader-source/src/sync.rs`（会话超时仅在显式 `ctx.timeout_ms` 时覆盖）。
- `apps/reader-desktop/src/{search_lane.rs(75),app_state.rs,async_tasks.rs,main.rs}`、`bindings/{search.rs(394),search/tests.rs,search_callbacks.rs}`、`composition/native_source/discovery.rs`、`ui/{app.slint,page_ui.slint,pages/SearchPage.slint}`。
- 文档：`docs/spec/XY-SPEC-003_内部接口契约_v1.8.md`、`docs/archive/spec/XY-SPEC-003_内部接口契约_v1.7.md`、`docs/archive/README.md`、`docs/plan/XY-PLAN-030_*`、`docs/design/XY-ARCH-010_*`、`docs/design/XY-ARCH-011_*`、`docs/adr/XY-ADR-0000_*`、`00-项目文档总索引.md`、`docs/test/evidence/adr0020/phase2_verification.md`。

## 3. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` / `cd apps/reader-desktop && cargo fmt -- --check` | 通过（独立桌面壳需单独格式化，见 §4） |
| `cargo check -p xy-reader-app --lib --offline` | 通过、0 warning |
| `cargo test -p xy-reader-app --lib --offline` | 47 passed / 0 failed（含搜索会话新增 5 项） |
| `cargo test -p xy-reader-source --offline` | 全量通过：lib 18、phase1 7、content 5、core 6、failures 4，共 40 passed / 0 failed（`SyncSource::search_session` 改动回归） |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline` | 通过 |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --tests --offline` | 通过、0 warning（删除 `bindings/search/tests.rs` 重复 `use super::*` 后） |
| `python3 tools/engine_gate.py` | `v1.6 errors=0 warnings=0` |
| `python3 tools/ui_gate.py` | `app.slint=752`，errors=0 / warnings=0 |
| `git diff --check` | 通过 |

说明：按 `XY-PLAN-030 §1.3`，本机不跑完整 workspace/桌面链接与 GUI，完整编译、桌面壳测试与全量门禁由推送后的 GitHub Actions `ci.yml` 负责；未执行 Xvfb/Windows 真机 GUI 交互验证，不写成已通过。

## 4. GitHub Actions

- 最终通过：run `52915562478`（`ci.yml` #104，job `fmt-test-gates`，commit `d7e7d84`，分支 `task/adr0020-search-session-20261231`）：**success**（总时长 8m 2s，`fmt-test-gates` 7m 57s）。根 workspace fmt + test（含 `xy-doctor`）、独立桌面壳 fmt/build/test、`xy-doctor`、UI 边界门禁、引擎切片架构门禁均通过。
- 首次迭代 run `52914661473`（#103，commit `aa5acee`）失败：独立桌面壳步骤 `cargo fmt -- --check` 不通过（根 workspace `cargo fmt --all` 不覆盖被排除的 `apps/reader-desktop`，4 个桌面改动文件未按桌面壳 rustfmt 排序/换行）；已在桌面目录单独 `cargo fmt` 并核对双 fmt check，提交 `d7e7d84` 后 #104 转绿。

## 5. 问题与边界

- **已知边界（不得写成已完成）**：换源两轮/deferred 自动切换与候选补齐归 Phase 3；书源批量校验归 Phase 4；共享 engine runtime/线程池/DB/JS/日志基线归 Phase 5；压测冻结与 GUI 真机/Xvfb 验收归 Phase 6。
- `SyncSource::search_session` 仍由每实例自建 runtime `block_on`；桌面搜索 lane 为独立线程桥接，共享 runtime 改造未做。
- 软截止 120s、结果队列 256、换源 60/30s、校验 600s、补齐 8/30s 等仍为待压测冻结候选，未写成达标。
- `SearchSessionTask` 运行中若被替换，新搜索任务会排在 lane 队列中等待旧任务取消返回；取消令牌已即时触发，UI 代次过滤旧事件。
- 桌面 `SearchPage` 的 Paused/Stopped 仅通过既有状态条与结果区展示，未做 GUI 像素级验证；`app.slint` 752 行仍低于 760 冻结上限。
- 独立桌面壳是被根 workspace 排除的 crate：`cargo fmt --all` 不会格式化其源码，Phase 2 首轮 CI 因此失败；后续改动桌面壳必须在 `apps/reader-desktop` 内单独执行 `cargo fmt -- --check`。

## 6. 约束符合性

- 遵循 `XY-ARCH-007/008/009/010/011` 与 `XY-SPEC-003 v1.8`：业务状态机/队列恢复状态/取消令牌归 `xy-reader-app`；桌面 Binder 只读快照并做显示格式化；搜索 lane 是唯一对会话异步流执行 `block_on` 的专用桥接线程；Slint 只绑定快照与回调，不含业务状态机。
- 无新增依赖、`Cargo.lock`、schema/迁移、Route/Overlay/页面 ID/global；新增源码/测试文件均 ≤400 行，既有超线文件未增长；`engine_gate`、`ui_gate` 通过。
