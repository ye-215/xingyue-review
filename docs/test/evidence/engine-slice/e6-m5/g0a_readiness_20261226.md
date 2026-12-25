# G0-A 前置准入复核（M5-1，2026-12-26）

> 状态：**M5-1 实测完成，建议 Go；待用户确认 Go/No-Go**。被测提交 `91f7596`；全部实测在隔离干净 worktree `/tmp/xy-m5-clean`（detached HEAD `91f7596`）完成，主工作区并发 UI WIP 已隔离、未纳入。未进入 M5-2。
>
> 历史记录：`g0a_readiness_20261225.{md,json}` 为 2026-12-25 修复前初始 No-Go 判定，保留作演进证据。

## 1. M5-1 证据汇总

| 项 | 结果 | 证据 |
|---|---|---|
| `pre-e6-m5` tag | 已打，指向 `7b52ecd`（M5-0 后）；M5-5 前可回退 `EngineBackend::Legacy` | 主仓库 git tag |
| 真实外网 R-1（Native，固定验收集） | **全链路通过**：`🎃潇湘书院🎃#2` + `墨坛文学`（A 版 `http://www.22mt.net/`），查询《凡人修仙传》作者忘语；`passed=true`、`fixture_fetches=0`、总耗时 120120ms、10/10 步 OK（详见 §2） | `r1_real_native_passed_20261226.json`；驱动 `r1_real_source_driver_20261225.rs`；源 `r1_real_sources_20261226.json` |
| 真实外网 R-1（Legacy 对照） | **未通过，已如实记录**：同一验收集，import 2 源成功；墨坛返回 7 条；主源 `m.xxsy.net` 连续 4 次尝试均报“网络连接失败”，driver 在 search 处中止，未进入后续步骤；`fixture_fetches=0` | `r1_real_legacy_attempts4_20261226.json`（另 `attempts1` 同结果） |
| Native-only S-7（`91f7596` 重跑） | 通过：20 源含 `java.ajax`、3 流式批次、0 失败；P50=50ms、P95=82ms、max=88ms、wall=93ms；CPU 池 1w wall=190ms / 4w wall=169ms；取消 wall=30ms、取消后响应 0ms；VmRSS 3840→9856→13964KB；相对 12-25 基线无劣化 | `s7_source_bench_native_only_20261226.json` |
| Host 主线程耗时（debug 回环，3 次） | Native：search 23–26ms / detail 10–13ms / reader_open 18–19ms；Legacy：search 23–26ms / detail 22–25ms / reader_open 19–25ms；同为短调用，无主线程长阻塞 | `m5_1_host_timing_20261226.log` |
| 全量验收门禁 | 根测试 **424 passed / 0 failed / 0 ignored**（105 目标）；切片 **18 passed**、切片 build 成功零告警、两 workspace fmt 通过；`engine_gate` 23 members errors=0/warnings=0；`ui_gate` 686 行 0/0；fixture 200 OK（`b1=127`）；schema v11 无 `0012+` | `m5_1_gate_results_20261226.md` |
| 基线快照/UI/备份恢复诊断 | UI 25 文件哈希全部 OK、`app.slint=686`、`7b52ecd..91f7596` 未改 `apps/reader-slice`/平台/数据/schema；备份样例 SHA-256 不变；维护/诊断/清缓存/书架级联测试全过 | `m5_baseline_snapshot_20261225.md`、`m5_ui_hashes_20261225.txt`、`m5_backup_restore_diag_sample_20261225.txt` |

## 2. 真实外网 R-1（Native）逐步结果

固定验收集：主源 `🎃潇湘书院🎃#2`（`https://m.xxsy.net#🎃`）+ 副源 `墨坛文学`（A 版 `http://www.22mt.net/`），`--query 凡人修仙传 --author 忘语 --backend native --attempts 1`。

| 步骤 | 结果 | 耗时 | 关键数据 |
|---|---|---|---|
| import | OK | 1ms | 导入 2 源，0 issues |
| search | OK | 1419ms | attempts=1，返回 27 条（主源命中） |
| detail | OK | 3820ms | 目录 2611 章 |
| add_to_shelf | OK | 37ms | 2611 章入架 |
| update_catalog | OK | 3161ms | 2611 章 |
| content | OK | 20982ms | 正文抓取成功 |
| switch_candidates | OK | 71808ms | attempts=1，共 22 个候选（潇湘 15 + 墨坛 7，含墨坛《凡人修仙传》忘语 200 章） |
| switch_source | OK | 2214ms | 切换至墨坛，200 章 |
| content_after_switch | OK | 16588ms | 换源后正文成功 |
| clear_cache | OK | 0ms | 缓存清理成功 |

- 全流程 `passed=true`、`fixture_fetches=0`；`attempts=1` 下主源 detail/content 未再出现“请求已取消”，无重试依赖。
- 本次修复（`91f7596`）覆盖：`bookUrl`/`tocUrl` 单值首条语义；`searchUrl`/`exploreUrl` 的 `@js:`/`<js>` 与按声明字符集编码；`nextTocUrl`/`nextContentUrl` 同时接受 JS 数组与多行首条；`java.get` 响应对象与 `headers()`；详情 `init` `@put` 变量回填。对应 5 项回归测试全部通过，根测试 419→424。

## 3. Legacy 对照结论

同一固定验收集、同一查询与作者，`--backend legacy`：

- `attempts=1`（1.7s）与 `attempts=4`（19.4s）结果一致：import 2 源成功；墨坛返回 7 条；主源 `🎃潇湘书院🎃#2` 全部尝试失败（“网络连接失败”，driver 归类 `failure_class=rule`），`passed=false`，在 `search` 步骤中止，无法取得 Legacy 全链路记录。
- 观察：Legacy 对墨坛结果产出的 `detail_key` 为多行拼接 URL（旧引擎多值 `bookUrl` 行为），与 `91f7596` 修复后的 Native 行为形成对照。
- 处理口径：按计划 M5-1 要求“分别记录 Native 与 Legacy 结果（至少一份真实站点 Native 通过记录）”；Legacy 对照未通过的原因已如实记录，不视为 Native 缺陷，也不以模拟传输替代真实外网。

## 4. 初始阻塞项关闭/降级核对

| 初始编号 | 初始问题 | 当前状态 | 依据 |
|---|---|---|---|
| G0A-P0-1 | 真实外网 R-1 换源无第二源候选 | **已关闭** | Native R-1 `switch_candidates` 返回 22 候选并完成 `switch_source` + `content_after_switch` + `clear_cache` |
| G0A-P1-1 | 多值 `bookUrl` 换行拼接非法 URL | **已关闭** | `ValueMode::SingleUrl` + 执行器首条截取；单测 `bookurl_and_tocurl_take_first_match_only`；真实 R-1 通过 |
| G0A-P1-2 | 部分公开源 JS/HTML 正则规则不兼容 | **对 R-1 固定验收集已关闭；残余降级 P2** | `@js:` URL、`java.get` 响应对象、分页数组/多行、`init @put` 已修复并有回归测试；真实 R-1 通过。残余 `墨坛 B` 详情选择器缺口见 §5，P2 不阻塞 |
| G0A-P1-3 | 默认 Mobile UA/UTF-8 与部分站点 GBK/桌面页差异 | **GBK 部分已关闭；UA/桌面页差异降级 P2** | GBK/GB2312/GB18030 URL options 编码已实现并有测试（`凡人修仙传`→`%B7%B2...`）及真实源搜索验证；UA/桌面页差异未在固定验收集复现，属源级 header/UA 配置限制，列 P2 |
| G0A-P1-4 | 主源 detail/content 偶发请求已取消需重试 | **本轮未复现，降级 P2 观察项** | `91f7596` 后 R-1 以 `attempts=1` 全链路通过，无重试；S-7 取消场景 30ms 返回、取消后响应 0ms。未做根因代码修复，长时/并发稳定性留 M5-7/R-2 观察 |

**结论：G0-A 范围内无未关闭 P0/P1；剩余为 P2 已知限制/观察项（见 §5），不阻断固定验收集 G0-A。**

## 5. 已知限制与未闭合范围（P2，非 G0-A 阻塞）

1. **`墨坛文学` B 版详情缺口（P2）**：`http://www.22mt.net#🎃` 修复后 search 通过（7 条，约 1.3s）；detail 仍报 `书源规则未匹配`（约 6.8s），推测与 `[property$=book_name|title]`、`.book_list[-1]` 等边缘选择器/init 语法兼容有关，尚未定位。R-1 使用 A 版已全链路通过，B 版不纳入固定验收集。
2. **UA/桌面页差异（P2）**：`biquge001.com` 的默认 Mobile UA/桌面页差异未改；不在固定 R-1 验收集内。若 1.0 需覆盖此类站点，由书源级 UA/header 配置或后续兼容项处理。
3. **全公网源范围（P2/范围外）**：M5-1 只验证固定 R-1 验收集与 200 源夹具，未扫 `good.json` 全量 2973 源；不宣称 Legado 全兼容。
4. **平台与长时验证（按计划后置）**：Windows/Android 真机、连接级取消、长时/并发压测归 M5-7/R-2；本阶段仅完成 Linux 2 核 Native-only S-7 子集与 Host 短时采样。
5. **M5-0 外部阻塞（M5-2 前须处置）**：主工作区另一会话并发 UI WIP 仍在（`apps/reader-slice/ui/**`、`src/layout.rs`、未跟踪 `AppTopBar.slint`/`PaperControls.slint`、`docs/design/ui-prototype-paper-ink-v2-win.html`）；本轮隔离未触碰。M5-2 动工前需用户确认该 WIP 不属于本任务或已另行处置。

## 6. G0-A 六维表

| 维度 | 结论 | 证据与说明 |
|---|---|---|
| 等价性 | **Pass（固定验收集 + 200 源夹具范围）** | Native 真实外网 R-1 10/10 步通过（含换源）；Legacy 同集对照失败已记录；初始 P0/P1 兼容缺口关闭；200 源夹具与回归测试通过；残余边缘源列 P2，不作全兼容宣称 |
| 性能 | **Pass** | Native-only S-7 `91f7596` 重跑：20 源 P50 50/P95 82/max 88/wall 93ms（12-25 基线 52/84/91/95ms）；CPU 1w 190 / 4w 169ms（基线 194/175ms）；取消 30ms/响应 0ms；RSS +6.0MB（与基线同量级）；Host 主线程短调用未见退化 |
| 稳定性 | **Pass（M5-1 子集）** | R-1 `attempts=1` 全链路通过、无瞬态取消复现；S-7 20 源含 ajax 0 失败、取消路径通过；长时/并发/连接级取消按计划留 R-2/M5-7；P1-4 降级 P2 观察 |
| 数据与安全 | **Pass** | schema v11、`0001`～`0011`、无 `0012+`；`7b52ecd..91f7596` 未改平台/数据/schema/UI；备份/恢复/诊断样例哈希不变，维护/诊断/清缓存/级联测试通过；失败脱敏与诊断不含正文由现有测试覆盖（根 424 全绿） |
| 发布阻塞 | **Pass（M5-1 内无阻塞；M5-2 外部前置待确认）** | M5-1 固定验收集、S-7、全量门禁全部通过；无 P0/P1 未关闭；主工作区并发 UI WIP 仍为 M5-0 外部阻塞，须在 M5-2 动工前由用户确认处置；剩余 P2 见 §5 |
| 文档 | **Pass（本证据与计划记录已落盘）** | 本文件 + `g0a_readiness_20261226.json` + `m5_1_gate_results_20261226.md` + R-1/S-7/驱动/源证据已落盘；计划 M5-1 核查项 1–4 勾选、第 5 项待用户确认；未进入 M5-2 |

## 7. 建议与待用户确认

- **建议 G0-A = Go（待用户确认）**：M5-1 范围内实测项全部通过、无未关闭 P0/P1，可进入 M5-2。
- 用户确认前不进入 M5-2，不改 `xy-reader-app` 结构、不删除旧引擎，不提交主工作区 UI WIP。
- 请用户确认两项：
  1. **G0-A Go / No-Go**（Go 才进入 M5-2；No-Go 则按计划停止 E6-M5，回 `XY-ADR-0012` Legacy 发布路径）；
  2. 若 Go，同时确认主工作区并发 UI WIP 不属于本任务或已另行处置（M5-2 前置外部阻塞）。

**用户确认：待填写（日期 / Go 或 No-Go）。**