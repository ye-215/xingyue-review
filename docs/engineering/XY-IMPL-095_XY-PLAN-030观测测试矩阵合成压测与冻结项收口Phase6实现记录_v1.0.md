# XY-IMPL-095：XY-PLAN-030 观测、测试矩阵、合成压测与冻结项收口 Phase 6 实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-095 |
| 日期 | 2026-12-31 |
| 对应方案 | [`XY-PLAN-030`](../plan/XY-PLAN-030_搜索换源与书源校验超时并发及线程模型实施方案_v1.0.md) Phase 6 |
| 上位依据 | `XY-ADR-0020`、`XY-ARCH-007/008/010/011`、`XY-SPEC-003 v2.1`、`XY-ENG-001 v1.1`、`XY-ENG-002 v1.1` |
| 实现分支 | `task/adr0020-search-session-20261231` |
| 状态 | Phase 6 观测/合成测试/压测已实施并本地轻量验证通过；GitHub Actions CI 通过（run `52949390501` #110，commit `17cdd36`，11m 38s）；发现 P6-G1 阻塞池并发截断，真实外网/低配真机/GUI/Windows 真机未验，计划保持实施中 |

## 1. 实施摘要

- **诊断与脱敏落地**：`xy-reader-model` 的 `SourceFailure::with_request` 统一清洗请求摘要——去掉 query/fragment 与 userinfo（`user:pass@` → `***@`），按字符截断到 512（`MAX_REQUEST_FRAGMENT_CHARS`）；配合既有 `rule_fragment` 512 截断、`response_snippet` 2048 截断与 `user_message()` 不泄漏原始摘要/正文，形成模型层兜底。`source_failure.rs` 的单元测试拆到 `source_failure/tests.rs`，保持单文件 ≤400 行（`engine_gate` 0/0）。
- **原子计数快照与队列背压矩阵**：新增 `crates/xy-reader-source/tests/synthetic_scale.rs` 两项集成测试，用 711 个合成脱敏书源覆盖：①结果队列容量 4 时队列满载淘汰/合并仍保持 `scanned=success=total_sources=711`，进度快照序列守恒且 `active/pending=0`；②加速软截止（60ms 窗口、15ms 模拟抓取）触发 `Paused`，计数守恒、剩余 711-scanned 源可恢复并最终 `Completed`，请求总数 711、无重复派发。
- **Phase 6 合成压测基准**：新增 `crates/xy-reader-source/examples/adr0020_phase6_bench.rs`（357 行，无外网，进程内 `MockFetcher`，每合成源独立 host），输出 `xingyue.adr0020.phase6_bench.v1` JSON：队列容量 256/512 的 711 源会话、首结果延迟、队列满直推淘汰统计、24/12 并发档位、20ms 加速软截止暂停/继续、RSS 增量。原始结果落 `docs/test/evidence/adr0020/phase6_bench.json`。
- **CI 冒烟**：`.github/workflows/ci.yml` 在引擎基准骨架步骤之后增加“ADR-0020 Phase 6 合成 711 源压测冒烟（无外网）”步骤，运行上述 example 并输出 JSON 到 `/tmp`（不覆盖仓库证据，证据由本地运行落盘）。
- **测试矩阵与冻结结论**：`docs/test/evidence/adr0020/phase6_verification.md` 将方案 §5 各层要求映射到具体测试/证据与状态，并记录合成基准关键结果与冻结结论。

## 2. 合成基准结果要点（本地 Linux x86_64，2 核，debug）

| 场景 | 结果 |
|---|---|
| 711 源队列会话（容量 256） | `completed`，`scanned=success=total=711`，`final_items=711`，墙钟 453ms，首成功事件距首次 fetch 返回 11ms |
| 711 源队列会话（容量 512） | `completed`，`scanned=success=total=711`，`final_items=711`，墙钟 364ms，首成功事件距首次 fetch 返回 10ms |
| 队列满直推 711 唯一 key | 256 容量淘汰 455/保留 256；512 容量淘汰 199/保留 512；推入 2.8ms / 2.5ms |
| 20ms 加速软截止（711 源、3ms 模拟抓取） | `paused`：scanned 39 / pending 672 / active 0 / 43ms；继续后仅跑 672 源并 `completed`（553ms），总请求 711 |
| 并发档位 24 vs 12（20ms 模拟抓取） | 两者 `peak_concurrency=4`、墙钟 3601ms / 3604ms；**P6-G1**：HTTP 同步阻塞池固定 `(cores*2).clamp(4,16)`，2 核为 4，桌面高核也最多 16，截断 24 档位 |

**P6-G1 说明**：`xy-reader-source/src/blocking.rs` 的全局 `CpuPool` 是同步 `HttpFetcher` 的唯一执行处；搜索 worker 虽按 `C_eff` 创建（24/12），HTTP 实际在途受阻塞池线程数限制。当前未在 Phase 6 扩大线程池（会改动 `XY-ADR-0020 §3.1`/`XY-ARCH-011` 固定线程基线，需单独修订 ADR/ARCH 后实施）；在修复前，计划不得将并发档位写为已达标。

## 3. 冻结结论

| 项 | 计划默认 | Phase 6 结论 | 依据/边界 |
|---|---:|---|---|
| 结果队列容量 | 256/512 待选 | **冻结 256** | 合成 711 源下 256/512 均首结果 ≤16ms（11/10ms）、计数与最终聚合完整，256 保留上限更低；真实外网内存/延迟复核未做 |
| 普通搜索软截止 | 120s | 保持候选 | 仅验证加速 20ms 状态机与计数守恒，真实 120s 外网长尾未测 |
| 换源首轮/第二轮软截止 | 60s / 30s | 保持候选 | 分轮逻辑由 Phase 3 测试覆盖；真实 60/30s 外网压测未做 |
| 书源校验软截止 | 600s | 保持候选 | Phase 4 测试覆盖暂停/继续；800+ 源真实批量校验未测 |
| 候选补齐并发/单源超时 | 8 / 30s | 保持候选 | 补齐实现与单测已落，补齐吞吐/对搜索影响真机测未做 |
| 源数提示阈值 | 1000 | 保持候选 | 未做 UI 可用性/内存测量 |
| 低配单源是否调整 | 保持 60s | 保持候选 | 未上低配真机/外网 |

## 4. 主要文件

- 模型诊断：`crates/xy-reader-model/src/search/source_failure.rs`、`crates/xy-reader-model/src/search/source_failure/tests.rs`
- 引擎规模测试/基准：`crates/xy-reader-source/tests/synthetic_scale.rs`、`crates/xy-reader-source/examples/adr0020_phase6_bench.rs`
- CI：`.github/workflows/ci.yml`（Phase 6 合成压测冒烟）
- 文档/证据：`docs/test/evidence/adr0020/phase6_verification.md`、`docs/test/evidence/adr0020/phase6_bench.json`、`docs/plan/XY-PLAN-030_*`、`docs/design/XY-ARCH-010_*`、`docs/design/XY-ARCH-011_*`、`docs/adr/XY-ADR-0020_*`、`docs/adr/XY-ADR-0000_*`、`00-项目文档总索引.md`

## 5. 验证结果（本地轻量）

| 命令 | 结果 |
|---|---|
| `cargo test -p xy-reader-model --lib --offline` | 42 passed / 0 failed（新增请求脱敏/截断测试） |
| `cargo test -p xy-reader-source --offline` | 全量通过（lib 21、phase1 7、source_check_batch 6、content 5、pipeline_core 6、failures 4、synthetic_scale 2） |
| `cargo test -p xy-reader-app --lib --offline` | 59 passed / 0 failed |
| `cargo check --manifest-path apps/reader-desktop/Cargo.toml --offline` | 通过（仅既有 warning） |
| `cargo fmt --all -- --check`、桌面 `cargo fmt -- --check` | 通过 |
| `python3 tools/engine_gate.py` | v1.6 members=15，errors=0 warnings=0 |
| `python3 tools/ui_gate.py` | `app.slint=756`，errors=0 warnings=0 |
| `git diff --check` | 通过 |
| `cargo run -p xy-reader-source --example adr0020_phase6_bench --offline -- --out docs/test/evidence/adr0020/phase6_bench.json` | 通过，结果见上表与 `phase6_bench.json` |
| GitHub Actions `ci.yml` | run `52949390501`（#110，commit `17cdd36`）**success**，11m 38s；覆盖根 workspace fmt/test、桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate`、engine-bench 冒烟与新增 Phase 6 合成 711 源压测冒烟 |

## 6. 未验项与后续

- **P6-G1（阻塞并发收口）**：同步 HTTP 阻塞池 `workers=(cores*2).clamp(4,16)` 截断并发档位；需单独修订 `XY-ADR-0020 §3.1`/`XY-ARCH-011` 线程基线后修复（例如扩大固定阻塞池或改异步 HTTP 适配），修复前不得宣称 24/12 档位在 HTTP 层达标。
- **真实外网/低配真机**：711 源真实书源、低配 `XINGYUE_LOW_MEMORY` 真机、800+ 源校验、60/30/120/600s 真实窗口与候选补齐影响未测。
- **GUI/Windows 真机**：Linux Xvfb 与 Windows 真机搜索/换源/校验链路未跑；本轮仅合成测试与本地轻量验证。
- **桌面测试**：桌面壳完整 `cargo test` 由 GitHub CI 独立 job 执行；本地只 `cargo check`。
