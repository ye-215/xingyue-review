# XY-PLAN-030 Phase 6 观测、测试矩阵与合成压测验证证据

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-31 |
| 对应方案 | `XY-PLAN-030` Phase 6（`XY-ADR-0020`） |
| 实现记录 | `docs/engineering/XY-IMPL-095_XY-PLAN-030观测测试矩阵合成压测与冻结项收口Phase6实现记录_v1.0.md` |
| 分支 | `task/adr0020-search-session-20261231` |
| 环境 | Linux x86_64，2 核，debug profile，无外网（`MockFetcher` 进程内模拟） |
| 结论 | 观测字段/脱敏、合成 200～711 源矩阵、队列/软截止合成压测完成；`XY-IMPL-096` 后 HTTP 改走异步端口，合成基准 24/12 并发峰值恢复 24/12（P6-G1 合成口径关闭）；真实外网 711 源、低配真机、GUI/Windows 真机未验，不宣称通过 |

## 1. 测试矩阵与执行结果

| 层级 | 必须覆盖 | 证据/测试 | 本次状态 |
|---|---|---|---|
| 引擎单测 | 并发分档 `C_eff=min`；host gate 5/2/1；软截止 Draining/Paused/Stopped；队列满合并且计数不丢；超时 min 与 `timeout_stage`；取消不计健康 | `xy-reader-source --lib`（policy 5、deadline 4、event_queue 5 等）；`tests/search_session_phase1.rs` 7 项、`tests/source_check_batch.rs` 6 项、`tests/synthetic_scale.rs` 2 项、`tests/source_pipeline_*` 全量 | 本地通过（见 §3） |
| 诊断/脱敏 | 不记录正文/完整规则/凭证；`rule_fragment` 截断 | `xy-reader-model --lib` `request_diagnostics_drop_query_userinfo_and_overlong_text`、`diagnostic_builders_keep_timeout_stage_elapsed_and_truncated_rule_fragment`、`user_message_is_kind_friendly_and_never_leaks_snippet_or_raw_message` | 本地通过（42 passed） |
| 应用/Feature | SearchSession 转移、手动暂停 Draining/防连点、继续重置窗口防连点、新旧会话替换/取消、换源两轮/deferred/补齐合并、书源校验失败隔离/软截止 | `xy-reader-app --lib` 60 项（含 `features/search/session_tests.rs` 6 项、换源/校验实现测试） | 本地通过（60 passed） |
| 桌面绑定/投影 | 16ms drain 合并、UI 只读快照、按钮禁用态、停止 1s 内反馈、旧代次丢弃、无 overflow 线程 | 桌面壳 `cargo test`（CI 独立 job）；`app.slint=756`，`ui_gate` 0/0 | 本地仅 `cargo check` 通过；桌面测试由 GitHub CI 执行 |
| 兼容/回归 | 旧 `search_batch` API、夹具 `search_books` 默认实现、发现/搜索/换源/书源管理既有测试 | `search_session_phase1.rs::legacy_shim_overall_timeout_returns_partial_quickly`、`source_pipeline_*`、根 workspace 全量 | 本地 source/model/app 通过；全量由 CI 覆盖 |
| 压测/基准 | 合成 711 源首轮扫描、软截止暂停/继续、队列满、首结果延迟、并发/内存、低配档位 | `examples/adr0020_phase6_bench.rs` → `phase6_bench.json`；CI 冒烟步骤 | 已跑合成基准（§2）；真实外网/低配真机未跑 |
| 人工/环境 | Linux Xvfb GUI、Windows 真机搜索/换源/校验 | `build-linux-*` / `build-win-*` 产物 | 本轮未跑，未真机不得宣称通过 |

## 2. 合成 711 源基准结果

命令：`cargo run -p xy-reader-source --example adr0020_phase6_bench --offline -- --out docs/test/evidence/adr0020/phase6_bench.json`

原始数据见 [`phase6_bench.json`](phase6_bench.json)。要点：

- **队列会话（200/711 源合成，0ms 延迟，24 并发上限）**：容量 256 与 512 均 `phase=completed`、`scanned=success=total_sources=711`、`final_items=711`；首成功结果事件距首次 fetch 返回 **11ms / 10ms**（≤16ms 观测口径，合成环境）；墙钟 453ms / 364ms；RSS 全场景增量约 17.4MB（含 711 源对象/结果/多轮场景，非单场景净内存）。
- **队列满直推（711 个唯一 key）**：容量 256 淘汰 455、保留 256；容量 512 淘汰 199、保留 512；推入耗时 2.8ms / 2.5ms。按 key 合并由 `event_queue::tests::queue_caps_results_evicts_oldest_and_merges_same_source` 与 `queue_merges_by_detail_key_when_source_key_empty` 覆盖。
- **加速软截止（20ms 窗口、3ms 模拟抓取、24 并发上限）**：窗口到点 `phase=paused`、`scanned=39`、`pending=672`、`active=0`、`wall=43ms`；继续后仅跑剩余 672 源并 `completed`，`resume_wall=553ms`；总请求 711（无重复、无补位）。该场景验证状态机与守恒，不等价于真实 60/120s 窗口验证。
- **并发档位压测（20ms 模拟抓取，24 vs 12 上限）**：两者 `peak_concurrency=4`、`wall=3601ms / 3604ms`。原因：`xy-reader-source/src/blocking.rs` 的进程级同步 HTTP 阻塞池固定 `workers=(cores*2).clamp(4,16)`，本机 2 核为 4；即使搜索 worker 按 24/12 创建，实际 HTTP 在途被阻塞池截到 ≤4（8 核以上也最多 16 < 24）。**登记为 P6-G1，属并发档位落地缺口，本轮不改线程模型，需单独修订 ADR/ARCH 后修复**。

## 3. 本地轻量验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo test -p xy-reader-model --lib --offline` | 42 passed / 0 failed |
| `cargo test -p xy-reader-source --offline` | 全量通过（lib 21、search_session 7、source_check_batch 6、content 5、pipeline_core 6、failures 4、synthetic_scale 2） |
| `cargo test -p xy-reader-app --lib --offline` | 59 passed / 0 failed |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline` | 通过 |
| `cargo fmt --all -- --check`、桌面 `cargo fmt -- --check` | 通过 |
| `python3 tools/engine_gate.py` | v1.6 members=15，0 errors / 0 warnings |
| `python3 tools/ui_gate.py` | `app.slint=756`，0 errors / 0 warnings |
| `git diff --check` | 通过 |
| GitHub Actions `ci.yml` | run `52949390501`（#110，commit `17cdd36`）**success**，耗时 11m 38s（含新增“ADR-0020 Phase 6 合成 711 源压测冒烟”步骤） |

## 4. 未验项与冻结结论

- **可冻结**：结果队列默认容量 **256**（合成 711 源下与 512 首结果延迟均 ≤16ms、计数与最终聚合完整，256 占用更低；先冻结 256，真实外网复核未做）。
- **保持待压测候选**：普通搜索软截止 120s、换源 60s/30s、校验 600s、候选补齐并发 8/单源 30s、源数提示阈值 1000、低配单源 60s——本轮未跑真实外网/低配真机/GUI 可用性，不能写成已冻结或达标。
- **P6-G1 阻塞池并发缺口**：合成压测发现同步 HTTP 阻塞池上限截断并发档位；在修复前，24/12 并发档位只在 worker 队列层成立，HTTP 实际在途受 `min(2*cores,16)` 限制。该问题阻塞“并发档位达标”的最终收口，计划保持实施中。


## 6. XY-IMPL-096 复跑更新（2026-12-31，异步 HTTP 端口后）

- `phase6_bench.json` 已由新基准复跑覆盖：队列会话容量 256/512 首结果事件距 fetch 返回 14ms/4ms、墙钟 425ms/339ms；加速软截止 20ms `paused` scanned 49/pending 662/active 0，继续后 662 源完成、总请求 711；并发档位 24/12 的 `peak_concurrency` 分别为 **24/12**、墙钟 724ms/1332ms（2 核 debug，合成 711 源、20ms 模拟抓取）。
- 原因：`HttpFetcher::fetch_async` 异步端口 + 异步请求门 + `NetHttpFetcher` runtime spawn 已替代原 HTTP 同步阻塞池；基准模拟端口改为阻塞任务池执行 sleep 以等价异步 HTTP。
- 边界：以上仍为合成加速数据，未跑真实外网/低配真机/长窗口/GUI；P6-02/03/04/06 未验与未迁项见 [`XY-IMPL-096`](../../engineering/XY-IMPL-096_XY-PLAN-032搜索按钮核心版与P6遗留收口实现记录_v1.0.md)。
