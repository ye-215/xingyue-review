# ADR-0020 Phase 5 验证证据

日期：2026-12-31
分支：`task/adr0020-search-session-20261231`
基线：Phase 4 文档提交 `baa237e`；Phase 5 实现提交 `6ad92ce`，测试修正 `b713a11`/`47de751`（`task/adr0020-search-session-20261231`）

## 本地轻量验证

- `cargo fmt --all` 与 `cd apps/reader-desktop && cargo fmt`：通过。
- `cargo test -p xy-reader-model --lib --offline`：41 passed / 0 failed。
- `cargo test -p xy-reader-store --lib --offline`：36 passed / 0 failed；新增文件库只读连接池（桌面 2）与提交后读池可见用例。
- `cargo test -p xy-reader-js --lib --offline`：1 passed / 0 failed（JS 池桌面 4 / 低配 2）。
- `cargo test -p xy-reader-platform --lib --offline`：32 passed / 0 failed；新增日志 3、下载协调 4、sidecar gate 1。
- `cargo test -p xy-reader-app --lib --offline`：59 passed / 0 failed。
- `cargo test -p xy-reader-source --offline`：全量通过（lib 21 含 runtime 2、search_session 7、source_check_batch 6、content 5、pipeline_core 6、source_pipeline_failures 4）。
- `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline`：通过。
- `python3 tools/engine_gate.py`：`v1.6 members=15 target_crates=11/11`，errors=0 warnings=0。
- `python3 tools/ui_gate.py`：`app.slint=756`，errors=0 warnings=0。
- `git diff --check`：通过。

## 覆盖内容

- UI 任务池：容量常量 32+96=128、默认/低配 worker 4/2、池不可用/满返回 `false` 不建 overflow、交互优先于后台；`prelayout` 满时回退忙态；详情首屏与阅读内搜索交互优先。
- 引擎：runtime worker 2/1（上限 4）；`SyncSource` 复用 `SourceEngine::shared_runtime()`，不再每桥建 runtime。
- DB：文件库桌面 2 只读连接、WAL 读已提交写；内存库回退写连接保持既有测试。
- JS/词典：通用 JS 池 4/2；词典 JS 2/1 且 `timeout_ms=250`；`CompositeDictionaryExecutor` 成功缓存 64 条，失败/超时回退最近命中。
- 日志：队列 1024、满时 trace→debug→info 丢弃最低优先级、不阻塞入队；专用 `xy-log` 线程经 sink 写；桌面技术日志（原 eprintln）全量迁移。
- 下载/更新：协调线程 2/1、队列 64、全局 4 在途、per-host 1 并发 + 400ms 令牌桶、取消响应；字体下载/导入改走协调器，满队列回显可读忙态。
- WebView sidecar：并发 2/1 门禁、取消等待；桌面装配按低配档位注入 1。
- 低配档位：`XINGYUE_LOW_MEMORY=1/true` 统一控制 UI 池、引擎 runtime、JS/词典池、DB 只读池、下载协调、sidecar。

## 未验/未迁边界

- 桌面完整单测/链接未在本地运行（3.9 GiB 内存限制），以 GitHub Actions 独立桌面壳 `cargo test` 结果为准；待推送后回填。
- 未执行 Xvfb/Windows 真机 GUI、低配真机、真实外网 711 源、队列满载、日志高压、下载限流压力测试。
- 未迁项：搜索 lane 1 / 书源校验 lane 1 / 换源补齐池 8 仍为固定同步桥 OS 线程（内部共用共享 engine runtime）；App/Store 同步 DB 端口未全面改 `spawn_blocking`；章节缓存启动维护仍为 1 个一次性启动对账线程；其他未来下载/更新入口尚未出现。

## GitHub Actions

- run：`52945292916`（#109，workflow `ci.yml`，commit `47de751`）
- 结论：**success**，耗时 7m 35s
- 覆盖：根 workspace fmt/test、独立桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate`、基准骨架编译冒烟。
- 说明：run #107（`6ad92ce`）因桌面 ignored 字体活测试随 `font_tasks.rs` 拆出后未同步编译（`b713a11` 修正）失败；run #108（`b713a11`）因 `AsyncTasks::with_workers(0)` 测试池仍强制 1 worker 导致断言失败（`47de751` 修正）失败；#109 全绿。
- CI 通过不等同于 GUI 真机验收。
