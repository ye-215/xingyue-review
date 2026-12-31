# XY-IMPL-094：XY-PLAN-030 线程池、网络配额与数据库读写基线 Phase 5 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-094 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 5 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/010/011`、`XY-SPEC-003 v2.1`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 实现分支 | `task/adr0020-search-session-20261231` |
| 状态 | Phase 5 缺口实现与本地轻量验证通过；GitHub Actions CI 通过（run `52945292916` #109，commit `47de751`，7m 35s）；Phase 6 待实施；未迁项与待压测项保持未验/候选 |

## 1. 实施摘要

- **规范先行**：`XY-SPEC-003` 升版 v2.1，新增 §2.15 Phase 5 基线、§2.16 验收边界与未迁项；旧 v2.0 归档至 `docs/archive/spec/` 并登记 `docs/archive/README.md`。
- **UI 任务池（`apps/reader-desktop/src/async_tasks.rs`）**：桌面 4 / 低配 2 worker（`composition::tier::low_memory_tier` 读取 `XINGYUE_LOW_MEMORY=1/true`）；有界双优先级队列 128 = 交互 32（`spawn_interactive`，worker 优先）+ 后台 96（`spawn`）；满/关闭返回 `false`，删除 `xy-ui-task-overflow` 溢出线程；结果队列 256 不变；详情首屏加载与阅读内搜索改用交互优先提交。`prelayout` 等既有调用继续处理 `spawn == false` 的忙态回退。
- **共享 engine runtime（`xy-reader-source/src/runtime.rs`、`engine.rs`、`sync.rs`）**：`EngineRuntime` 桌面 2 / 低配 1 worker（硬上限 4，线程名 `xy-engine-rt`，drop 500ms 收尾）；`SourceEngine::shared_runtime()` 首次按 `EngineConfig.low_memory` 创建并缓存，`SyncSource::new` 复用之，不再每同步桥自建 runtime。桌面装配由 `XINGYUE_LOW_MEMORY` 同步设置 `EngineConfig.low_memory`、`cpu_workers`（4/2）及 `JsPoolConfig::for_low_memory`。
- **SQLite 只读连接池（`xy-reader-store/src/database/connection.rs` 与 stores）**：单写 `Mutex<Connection>` + 文件库只读连接池（桌面 2 / 低配 1，`PRAGMA query_only=ON`，WAL 读快照，内存库回退写连接）；`lock_read()` 轮询只读连接；书、章节、阅读进度、设置、规则、源、订阅、缓存/发现缓存、本地书、统计、备份导出等 34 处读取改 `lock_read()`，写与事务保持单写锁；无 schema/迁移变化。
- **JS/词典池（`xy-reader-js/src/pool.rs`、桌面 `dictionary_router.rs`）**：`JsPoolConfig::for_low_memory` 4/2（保留每线程 Runtime、每 job Context、64MB、3s）；词典 JS 独立池桌面 2 / 低配 1 且 `timeout_ms=250`（`DICTIONARY_JS_WAIT_MS`，200～300ms 窗口）；`CompositeDictionaryExecutor` 缓存最近 64 条成功命中，真实执行失败/超时回退缓存，无缓存返回原错误。
- **日志线程（`xy-reader-platform/src/logging.rs`、桌面 `log_macro.rs`/`composition/logging.rs`）**：`BoundedLog` 1 条 `xy-log` 线程、队列 1024、满时按 trace→debug→info 丢弃最低优先级并绝不阻塞调用方；`FileLogSink` 仅由日志线程写文件；桌面启动在数据根 `logs/xingyue.log` 安装全局 logger，原 27 处 `eprintln!` 全部迁移为 `log_warn!`，shell 经宏与组合根转出不直接依赖平台。
- **下载/更新协调（`xy-reader-platform/src/download.rs`、桌面 `composition/downloads.rs`/`bindings/font_tasks.rs`）**：`DownloadCoordinator` 专用线程桌面 2 / 低配 1、队列 64、满返回 `false`；`DownloadGate` 全局 4 在途、同 host 1 并发且起始间隔 ≥400ms（300～500ms 令牌桶），支持 `SourceCancel`。字体下载/导入拆至 `font_tasks.rs` 并通过协调器提交，移除每请求 `xy-font-download`/`xy-font-import` 线程；满队列回显可读忙态并记录失败。
- **WebView sidecar 并发（`xy-reader-platform/src/browser/assist_control.rs`、`composition/browser_assist.rs`）**：`BrowserAssistControl` 共享 `AssistGate`，桌面 2 / 低配 1（`new_with_limit`），`solve` 排队可取消，不并发启动超额 sidecar。

## 2. 主要文件

- 引擎：`crates/xy-reader-source/src/{runtime.rs,lib.rs,engine.rs,sync.rs}`、`apps/reader-desktop/src/composition/native_source/mod.rs`
- 存储：`crates/xy-reader-store/src/database/{connection.rs,tests.rs}`、`database/stores/*.rs`
- JS/词典：`crates/xy-reader-js/src/pool.rs`、`apps/reader-desktop/src/composition/dictionary_router.rs`、`crates/xy-reader-app/src/test_support/dictionary_router.rs`
- 平台：`crates/xy-reader-platform/src/{lib.rs,logging.rs,download.rs,browser/assist_control.rs}`
- 桌面：`apps/reader-desktop/src/{async_tasks.rs,main.rs,app_state.rs,log_macro.rs}`、`composition/{mod.rs,tier.rs,logging.rs,downloads.rs,browser_assist.rs,bootstrap.rs}`、`bindings/{mod.rs,fonts.rs,font_tasks.rs,...}`（原 eprintln 所在模块）、`bindings/{book_detail.rs,reader_search.rs}`（交互优先）
- 文档：`docs/spec/XY-SPEC-003_内部接口契约_v2.1.md`、归档 v2.0 与 `docs/archive/README.md`、`docs/plan/XY-PLAN-030_*`、`docs/design/XY-ARCH-010_*`、`docs/design/XY-ARCH-011_*`、`docs/adr/XY-ADR-0000_*`、`00-项目文档总索引.md`、`docs/test/evidence/adr0020/phase5_verification.md`。

## 3. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` / `cd apps/reader-desktop && cargo fmt` | 通过 |
| `cargo test -p xy-reader-model --lib --offline` | 41 passed / 0 failed |
| `cargo test -p xy-reader-store --lib --offline` | 36 passed / 0 failed（新增文件库只读连接池测试） |
| `cargo test -p xy-reader-js --lib --offline` | 1 passed / 0 failed（JS 池 4/2 档位） |
| `cargo test -p xy-reader-platform --lib --offline` | 32 passed / 0 failed（新增日志 3、下载 4、sidecar gate 1） |
| `cargo test -p xy-reader-app --lib --offline` | 59 passed / 0 failed |
| `cargo test -p xy-reader-source --offline` | 全量通过（lib 21 含 runtime 2 项、search_session 7、source_check_batch 6、content 5、pipeline_core 6、source_pipeline_failures 4） |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline` | 通过（无新增 error；仅既有生命周期/既有 warning 提示） |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11`，errors=0 / warnings=0 |
| `python3 tools/ui_gate.py` | `app.slint=756`，errors=0 / warnings=0 |
| `git diff --check` | 通过 |

## 4. 测试覆盖

- 存储：文件库只读连接池大小（桌面 2）、写提交后读池可见；原数据库 36 项全通过（内存库回退写连接）。
- 引擎：runtime worker 档位（2/1、上限 4）与共享 runtime `Arc` 复用/阻塞执行；原 source_search_session/校验/失败回归全通过。
- JS：`JsPoolConfig::for_low_memory(false/true)` worker=4/2，默认 4/64MB/3s 保持。
- 平台：日志队列有界与 trace→debug→info 丢弃顺序、日志线程经 sink 落盘/落记录；下载协调 2/1、host 归一化、per-host 1 并发 + ≥400ms 间隔、worker 提交执行；sidecar gate 2/1 与取消。
- 桌面：`cargo check` 通过；新增/变更桌面单测（`async_tasks` 容量/交互优先、字体/词典相关）在 GitHub CI 独立桌面壳 `cargo test` 中执行，本地因内存限制未链接运行。

## 5. 未迁项与未验边界

- **同步桥 OS 线程仍在**：搜索 lane 1、书源校验 lane 1、换源补齐池 8 仍为固定 OS 线程（不是每请求临时线程），内部 `block_on` 共用 Phase 5 的共享 engine runtime；尚未将 App 任务全面 async 化以消除桥线程。
- **DB 调用模型**：只读连接池已落地并覆盖主要读取路径，但 App/Store 端口仍为同步调用，由 UI 任务池/桥线程执行，未全面改走 `spawn_blocking`；写仍单连接串行。
- **章节缓存启动维护**：`composition/bootstrap.rs` 仍保留 1 个一次性 `std::thread::spawn` 启动对账线程，未并入 UI 任务池/协调器（启动装配早于 AppState）。
- **下载/更新**：目前仅有字体下载/导入入口；未来其他下载/更新入口需复用 `DownloadCoordinator`，未新增独立更新器。
- **低配/真机/压测**：低配仅以 `XINGYUE_LOW_MEMORY` 配置开关与单测验证，未上低配真机；Windows/Linux GUI 与真实外网 711 源、队列满载、日志高压、下载限流实测未跑；180s/600s/8·4·16/队列 256/512 等待压测冻结项保持候选，不写成达标。
- **CI**：GitHub Actions run `52945292916`（#109，`ci.yml`，commit `47de751`）：**success**，耗时 7m 35s；覆盖根 workspace fmt/test、独立桌面壳 fmt/build/test（含新增 `async_tasks` 等桌面单测）、`xy-doctor`、`ui_gate`、`engine_gate`、基准骨架编译冒烟。CI 通过不等同于 GUI/真机验收。

## 6. 约束符合性

- 分层：引擎 runtime 在 source，读取连接池在 store，池/日志/下载/sidecar 在 platform，壳层只做装配与 Binder；`ui_gate` 0/0（shell 不直接引用平台实现，经组合根/宏转出）。
- 无新依赖/`Cargo.lock`/schema/迁移/Route/Overlay/页面 ID/global；`app.slint=756 ≤760`；新文件均 ≤400 行，既有超线文件（`fonts.rs` 拆出 `font_tasks.rs` 后 339 ≤522 基线）未增长，`engine_gate` 0/0。
- 完整 workspace/桌面链接/GUI 测试按约定放 GitHub Actions，本地仅轻量 check/test/gate。
