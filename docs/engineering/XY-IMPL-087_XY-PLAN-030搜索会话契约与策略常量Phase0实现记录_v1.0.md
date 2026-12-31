# XY-IMPL-087：XY-PLAN-030 搜索会话契约与策略常量 Phase 0 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-087 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 0 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-010 v1.2`、`XY-ARCH-011 v1.2`、`XY-SPEC-003 v1.6`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 基线 | `task/remove-legacy-text-engine-20261230`，`fb7aadc` |
| 实现分支 | `task/adr0020-search-session-20261231` |
| 状态 | Phase 0 已实现；本地轻量验证通过；GitHub Actions 编译/测试通过，`engine_gate` 因 4 项既有超线红（非本轮引入）；Phase 1～6 未实施 |

## 1. 实施摘要

- **契约先行**：`XY-SPEC-003` 升版 v1.6，新增 §2.14 搜索/换源/书源校验会话契约；旧 v1.5 移入 `docs/archive/spec/` 并登记 `docs/archive/README.md`。未改 schema/迁移/依赖/`Cargo.lock`/Route/Overlay/页面。
- **共享模型**（`crates/xy-reader-model/src/search/session.rs` 新）：新增 `SearchSessionPhase`、`SearchRound`、`SearchTimeoutStage`、`SearchProgressSnapshot`、`SearchResumeState`、`SearchEvent`、`SearchSessionOutcome`，均 serde 兼容并带默认值。
- **诊断字段兼容**（`source_failure.rs`）：`SourceFailure` 新增 `timeout_stage`/`elapsed_ms`/`rule_fragment`（均 `#[serde(default)]`，规则片段最多 512 字符）及对应 builder；旧 JSON 缺字段可读，旧构造函数默认 `None`。`phase` 诊断沿用既有 `stage`，不重复建字段。
- **端口默认退化**（`ports/book_discovery_port.rs`）：新增 `search_books_session(query, ctx, resume, on_event)` 默认实现，调用旧 `search_books_streaming` 并转成 `Result/Progress/PhaseChanged/Final` 事件，返回 `Completed`；忽略 `resume`，旧实现/夹具无需改动，生产 `NativeBookDiscovery` 未改，行为不变。
- **策略常量**（`crates/xy-reader-source/src/policy.rs` 新）：实现桌面/低配并发分档与 `C_eff` 取 min；冻结搜索/校验/下载/全局网络与 host gate、HTTP/WebView/JS 超时、搜索/换源/校验单源预算；待压测项（搜索软截止 120s、换源 60/30s、校验 600s、候选补齐 8/30s、队列 256/512、阈值 1000）以候选默认值标注“待压测冻结”，未写成达标。
- **超时预算**（`deadline.rs` 新）：`TimeoutBudget`/`effective_timeout_ms` 实现 `min(源剩余预算, 内层阶段超时)`；内层 0 视为无额外限制；饱和减防下溢；`exhaustion_stage` 仅在源预算耗尽时归 `SourceBudget`。
- **未触碰**：未改桌面壳/Binder/Slint，未改 `AsyncTasks`/`SyncSource`/DB/JS/日志/下载池，未开始 Phase 1 会话调度与软截止状态机。

## 2. 主要文件

- `crates/xy-reader-model/src/search/{session.rs(新),mod.rs,source_failure.rs,ports/book_discovery_port.rs}`。
- `crates/xy-reader-source/src/{policy.rs(新),deadline.rs(新),lib.rs}`。
- 文档：`docs/spec/XY-SPEC-003_内部接口契约_v1.6.md`、`docs/archive/spec/XY-SPEC-003_内部接口契约_v1.5.md`、`docs/archive/README.md`、`docs/plan/XY-PLAN-030_*`、`00-项目文档总索引.md`、`docs/test/evidence/adr0020/phase0_verification.md`。

## 3. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p xy-reader-model --lib --offline` | 39 passed / 0 failed |
| `cargo test -p xy-reader-source --lib --offline policy::` | 5 passed / 0 failed（7 filtered out） |
| `cargo test -p xy-reader-source --lib --offline deadline::` | 4 passed / 0 failed（8 filtered out） |
| `python3 tools/ui_gate.py` | `app.slint=750`，errors=0 / warnings=0 |
| `python3 tools/engine_gate.py` | 4 个既有超线错误（非本轮文件，见证据 `phase0_verification.md`）；未改这些文件 |
| `git diff --check` | 通过 |

说明：按 `XY-PLAN-030 §1.3`，本机 3.9 GiB 环境不跑完整 workspace/桌面链接；完整编译、桌面壳 test、`xy-doctor`、`engine_gate`/`ui_gate`、bench 骨架由推送后的 GitHub Actions `ci.yml` 负责，结果待回填 §4。未将本地轻量结果写成全量通过。

## 4. GitHub Actions

- run：`52881756040`（`ci.yml`，job `fmt-test-gates`，commit `358f341`，分支 `task/adr0020-search-session-20261231`）。
- 通过步骤：`根 workspace fmt + test（含 xy-doctor 成员）`（success）、`独立桌面壳 apps/reader-desktop fmt/build/test`（success）、`xy-doctor fmt/build/test`（success）、`UI 边界门禁`（success，`app.slint=750`）。
- 失败步骤：`引擎切片架构门禁（v1.6：11 crate + 2 壳）`（failure）——失败项与本地一致，为 4 个既有超线：`crates/xy-reader-app/src/features/explore/feature.rs` 746>478、`crates/xy-reader-net/src/client.rs` 423>400、`crates/xy-reader-platform/src/browser/assist.rs` 486>400、`apps/reader-desktop/src/bindings/explore.rs` 1010>795；均非本轮新增/修改，本轮未抬高基线或改无关文件。
- 跳过步骤：`200 源夹具校验`（无私有语料）、`引擎基准骨架编译与冒烟`（因前序失败跳过）。
- 未推送 `build-linux-*`/`build-win-*` 标签。结论：Phase 0 代码编译与全部测试在 GitHub 通过；CI 整体红为基线 `engine_gate` 债务，需后续批次拆分超线文件或由用户确认单独治理后再进入 Phase 1。

## 5. 问题与偏差

- `engine_gate.py` 本地存在 4 个基线超线错误（`xy-reader-app/src/features/explore/feature.rs` 746>478、`xy-reader-net/src/client.rs` 423>400、`xy-reader-platform/src/browser/assist.rs` 486>400、`apps/reader-desktop/src/bindings/explore.rs` 1010>795），不属于本轮新增；是否由后续批次处理以 CI 结果为准，本轮不擅自改动探索页/网络/平台文件。
- 待压测项（软截止、队列容量、补齐并发/超时、低配单源是否调整）仍为候选值，未冻结、未声称达标。
- 本次为 Phase 0 契约/常量落地，无运行时行为变化；`search_books_session` 默认实现仅提供兼容退化路径，尚未被生产调用。

## 6. 约束符合性

- 遵循 `XY-ARCH-007/008/010/011` 与 `XY-SPEC-003 v1.6`：模型只放契约，源引擎只放策略/预算纯函数；未新增依赖、未改 `Cargo.lock`/schema/Route/Overlay；新文件行数均低于 400。
- 文档同 commit 更新：规范先行（SPEC-003 v1.6）、实现记录、计划状态、归档登记、总索引与证据同步。
