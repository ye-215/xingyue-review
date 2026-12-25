# G0-A 前置准入初始判定（M5-1，2026-12-25）

> 状态：**初始判定待用户确认（建议 No-Go）**。本文件只记录 M5-1 实测事实与阻塞项，不修改生产代码、schema、UI 或旧引擎；未进入 M5-2。

## 1. 已取得的证据

| 项 | 结果 | 证据 |
|---|---|---|
| M5-0 干净基线 | 419 passed / 105 目标、切片 18、`engine_gate` 23 members、`ui_gate` `app.slint=686`、schema v11、fixture 200 OK | `m5_baseline_snapshot_20261225.md` |
| `pre-e6-m5` tag | 已打，指向 `7b52ecd`（M5-0 后）；M5-5 前可回退 `EngineBackend::Legacy` | 主仓库 git tag |
| Native-only S-7 基线 | 通过：Linux x86_64 / 2 核 / release；20 源含 `java.ajax`、3 流式批次、0 失败；P50=52ms、P95=84ms、max=91ms、wall=95ms；CPU 池 1w wall=194ms / 4w wall=175ms；取消 wall=30ms、取消后响应 0ms；VmRSS 3840→9768→13788KB；与 E5 量级一致、无劣化 | `s7_source_bench_native_only_20261225.json` |
| Host 主线程耗时采样 | 首次 search=33ms detail=8ms reader_open=18ms；三次重复 34/9/20、31/10/18、30/9/18（debug 回环测试） | `/tmp/host_timing_m5.log`（E5 量级内） |
| 真实外网 R-1（Native，主源链路） | **主链路通过**：`🎃潇湘书院🎃#2`（`https://m.xxsy.net#🎃`）查询《凡人修仙传》作者忘语：import 2 源 → search 27 条（1 条准确匹配）820ms → detail 2611 章 3199ms → add_to_shelf 37ms → update_catalog 2611 章 2981ms → content 1081 字/13 页 11747ms；`fixture_fetches=0` | `r1_real_native_partial_20261225.json`（本次 v12） |
| 真实外网 R-1（Native，副源） | **未通过**：配对 `墨坛文学`（`http://www.22mt.net/`）搜索可返回 7 条含 `[玄幻]凡人修仙传/忘语`，但详情/目录失败；另测 `🎃墨坛文学🎃`（`http://www.22mt.net#🎃`）搜索报“网络连接失败”；`言情小说吧`（`https://m.xs8.cn`）搜索准确命中但详情报“书源脚本执行失败”；`QQ阅读`、`塔读` 等无准确同期可换源条目或详情失败 | `r1_real_native_secondary_fail_20261225.json`、`r1_real_native_partial_20261225.json` |
| 真实外网 R-1（Native，换源） | **未完成**：`shelf_book_switch_candidates` 两轮仅返回当前主源候选（14/15 条），副源候选 0；无第二源可切换，未走到 `switch_source`/`content_after_switch`/`clear_cache` | `r1_real_native_partial_20261225.json` |
| 真实外网 R-1（Legacy 对照） | **未完成**：本轮未取得可提交的 Legacy 全链路记录；早期候选测试中 Legacy 多次报“网络连接失败”，需作为独立项复测 | 待补 |
| 基线快照/UI 哈希复核 | 本轮未改动 `apps/reader-slice/ui/**`、schema、生产代码；主工作区仍有另一会话并发 UI WIP（`ui/**` 多文件、`src/layout.rs`、未跟踪组件与原型），未纳入本轮改动 | `git status`；M5-0 `m5_ui_hashes_20261225.txt` |

## 2. 本轮发现的具体阻塞/兼容问题（均未修改生产代码）

1. **R-1 换源副源缺失（P0，直接阻断 G0-A）**：可稳定完成主源全链路的 `m.xxsy.net` 书源，未找到同书、同流程可用的第二公网书源；`shelf_book_switch_candidates` 只产出主源候选，导致换源步骤无法执行。
2. **多值 `bookUrl` 语义不兼容（P1）**：`墨坛文学` 公开书源 `ruleSearch.bookUrl: "a@href"` 在含多个 `<a>` 的书目项上产生换行拼接的非法详情 URL。仅在隔离 worktree 试验性地对 `bookUrl` 取首个非空行后，搜索详情键恢复为合法 URL，但该源详情/分页目录仍报“网络连接失败”，未形成通过记录；该试验改动**未落主仓库**。
3. **JS/HTML 规则兼容缺口（P1）**：`m.xs8.cn` 详情依赖较重 JS（`org.jsoup`、`java.get` 等）报“书源脚本执行失败”；部分公开源搜索依赖 HTML 正则规则或 `java.get(...).headers(...)` 对象方法，当前 Native 规则/JS 宿主不兼容。
4. **移动 UA 与搜索编码差异（P1）**：`biquge001.com` 在默认 Mobile UA 下返回无结果页，且搜索键为 GBK；换桌面 UA/GBK 编码可见结果。说明仅用默认 UA/UTF-8 会漏掉部分真实站点。
5. **主源瞬态取消（P1，稳定性）**：`m.xxsy.net` 的 detail/content 偶发“请求已取消”，driver 对 detail/content 各做最多 3 次重试后才稳定通过；该现象需定位到网络层/取消令牌或明确可重试分类，不能带病算通过。

## 3. G0-A 六维初始判定

| 维度 | 初始结论 | 说明 |
|---|---|---|
| 等价性 | **No-Go** | 真实外网 R-1 全链路未通过（换源未完成）；Legacy 对照未完成；P0 未关闭 |
| 性能 | **Pass（Native-only）** | S-7 与 E5 量级一致，无劣化；Host 主线程耗时未见退化 |
| 稳定性 | **No-Go/待修** | 主源 detail/content 偶发取消需重试；副源详情/脚本失败；长时/并发/连接级取消仅完成 S-7 子集 |
| 数据与安全 | **待复核** | 本轮未改 schema/生产代码；`engine_gate`/`ui_gate`/全量测试未在本轮重跑；主工作区并发 UI WIP 仍为外部阻塞 |
| 发布阻塞 | **No-Go** | R-1 换源与 Legacy 对照未完成，G0-A 核查项不满足 |
| 文档 | **部分完成** | 本文件与 R-1/S-7 证据、驱动快照已落盘；计划/索引/README 状态待用户确认结论后同步 |

**建议：G0-A = No-Go（待用户确认）**。按 `XY-PLAN-014` §7：No-Go 则立即停止 E6-M5，禁止进入 M5-2，回到 `XY-ADR-0012` 原路径（默认 `Legacy`、按 `XY-PLAN-009` 发布 1.0）。若用户希望继续 E6-M5，则需先批准修复上述 P0/P1 后重跑真实外网 R-1（取得至少一份 Native 全链路通过 + 换源 + Legacy 对照）再复判 Go。

## 4. 待用户确认

- 选择 A：接受 G0-A No-Go，停止 E6-M5，转回 `Legacy` 1.0 发布路径；
- 选择 B：批准修复 P0/P1（换源副源兼容/多值 URL/JS/GBK/瞬态取消）后重跑 R-1 再判；
- 选择 C：书面豁免真实外网全链路要求（不推荐；当前仅主链路真实通过，换源无证据）。