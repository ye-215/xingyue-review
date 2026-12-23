# XY-TEST-002：T21 50 源冒烟与 G2a 评审报告 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-TEST-002 |
| 版本 | v1.0（T21 实测报告） |
| 状态 | 已完成（Linux CLI 50 源）；K40 完整手工清单转入 1b 首轮补录 |
| 日期 | 2026-12-23 |
| 关联 | XY-PLAN-004 v1.4 T21/G2a；XY-TEST-001 v0.2；XY-RUNBOOK-001 v0.1；XY-OVERVIEW-001 v1.2 |

## 1. 结论摘要

- **样本**：从 S2 v3 可达源帧（`corpus/reports/s2-user-v3/run_all.json`，399 条）按固定种子 `20261223` 分层抽样 50 条：JS 26、STATIC 17、ENCODING 7；抽样清单 `corpus/reports/t21/sample-50.json`。
- **主链路结果**（搜索→详情→目录→正文）：**PASS 18 / PARTIAL 11 / FAIL 21**，完整通过率 **36.0%**；搜索阶段通过 29/50（58%），详情 25、目录 19、正文 18。
- **发现链路**（34 个配置了 `exploreUrl` 的源单列）：PASS 20 / FAIL 14；不计入主链路 PASS 判定。
- **失败归因**：规则/引擎侧 23 条、站点侧 9 条、网络侧 0 条；均定位到阶段/字段/规则片段，原始 JSON 归档 `corpus/reports/t21/final2/raw/`。
- **本轮顺带修复的引擎缺口**（修复前首轮仅 2 PASS）：① `@js:` / `<js>` URL 模板与相对 URL 解析；② `@put` 多变量与 `@get` 直接取值；③ CSS `:contains`、多索引 `.3:4:5`、排除索引 `!0:1…`、`class.a b` 多 class。修复后 18 PASS（+16）。
- **G2a 结论**：**带条件通过**。1a Android Alpha 已具备可安装运行产物，Linux 50 源报告与失败归因产出；K40 已由用户确认安装/启动/图标/版本正常，但阅读、搜索、进度恢复等完整手工复核与截图在 1b 首轮回归补录；23 条引擎侧缺口登记为 1b backlog（不阻断 1b UI 启动，1b 末 G2 前需收敛）。

## 2. 抽样与方法

| 项 | 值 |
|---|---|
| 帧 | `corpus/reports/s2-user-v3/run_all.json`（2026-12-22 S2 v3 可达 399 源，JS 211 / STATIC 137 / ENCODING 51） |
| 抽样 | Python `random.Random(20261223)`，按分层配额无放回抽取：JS 26 / STATIC 17 / ENCODING 7 |
| 输入清单 | `corpus/reports/t21/sample-50.json`（原生书源数组）；`sample-meta.json`（编号/分层/S2 v3 结果） |
| 驱动脚本 | `tools/t21_smoke.py`（并发调用 `xy-cli chain`，归档逐源 JSON，生成 `summary.json`/`results.csv`） |
| 命令 | `python3 tools/t21_smoke.py --cli target/debug/xy-cli --sources corpus/reports/t21/sample-50.json --meta corpus/reports/t21/sample-meta.json --out corpus/reports/t21/final2 --workers 8 --timeout-ms 8000 --detail-attempts 2` |
| 参数 | 搜索词 `剑来`；page=1；每源超时 8000ms；候选书详情最多尝试 2 个；并发 8；单项子进程上限 120s |
| 判定 | 主链路四阶段全 PASS=PASS；至少一阶段 PASS 但未全通=PARTIAL；四阶段均未 PASS=FAIL；`exploreUrl` 非空才统计发现 |
| 证据目录 | `corpus/reports/t21/final2/`（`summary.json`、`results.json`、`results.csv`、`raw/NNN.json`） |

> 说明：首轮（修复前）运行结果保留在 `corpus/reports/t21/run1/`；`final2` 为修复后按同一样本全量重跑，最终口径以 `final2` 为准。

## 3. 总体结果

### 3.1 分层汇总

| 分层 | 样本 | PASS | PARTIAL | FAIL | 搜索 PASS | 详情 PASS | 目录 PASS | 正文 PASS | 发现 PASS（已配置源） |
|---|---|---|---|---|---|---|---|---|---|
| JS | 26 | 9 | 8 | 9 | 17 | 16 | 10 | 9 | 10 |
| STATIC | 17 | 7 | 3 | 7 | 10 | 7 | 7 | 7 | 8 |
| ENCODING | 7 | 2 | 0 | 5 | 2 | 2 | 2 | 2 | 2 |
| **合计** | **50** | **18 (36.0%)** | **11 (22.0%)** | **21 (42.0%)** | **29 (58.0%)** | **25 (50.0%)** | **19 (38.0%)** | **18 (36.0%)** | **20 / 34 (58.8%)** |

### 3.2 失败阶段与归因

| 维度 | 数量 | 说明 |
|---|---|---|
| 失败阶段：搜索 | 21 | 15 条页面返回 0 条/规则未命中（引擎侧），2 条 JS 异常（引擎侧），4 条 HTTP 404/503（站点侧） |
| 失败阶段：详情 | 4 | 2 条 CSS 选择器语法（`0`/空选择器），1 条 JSON 规则，1 条 HTTP 404（站点） |
| 失败阶段：目录 | 6 | 3 条 JS 异常（`Unexpected end of input`/JSON 解析），2 条站点目录为空，1 条 HTTP 500（站点） |
| 失败阶段：正文 | 1 | HTTP 404（站点） |
| 归因：引擎/规则 | 23 | 可修复的规则/JS 缺口；清单见 §4 |
| 归因：站点 | 9 | 404/503、目录为空、搜索页无结果或站点改版 |
| 归因：网络 | 0 | 本轮超时/重试后均未作为最终归因 |

## 4. 引擎侧缺口与后续处理

| 缺口类别 | 命中源（示例） | 现象 | 处置 |
|---|---|---|---|
| `@js:` exploreUrl 返回分类数组 | 008/013/020/021/036 等（8 条失败） | 引擎按单 URL 脚本求值，脚本以 `sort.push`/`result.push` 结尾返回空 | 1b 前补齐 Legado 发现脚本结果协议（识别数组/JSON）；不影响 `exploreUrl` 为 JSON/行文本的源 |
| JS 宿主 API 缺口 | 038/042/028 | `js_exception: not a function`（3 条）；另 exploreUrl 脚本含 `Parser` 未定义（042 发现） | 补宿主 API 清单（含 `Parser`、部分全局函数）并加离线用例 |
| 目录/正文 JS 返回非 JSON | 001/036 | `Unexpected end of input` / `Unexpected end of JSON input` | 排查 JS 结果空串/非 JSON 的容错与诊断 |
| CSS/规则扩展 | 030/027/025 等 | `css_parse: 0`、空选择器、`p.3:4:5`（已修）、`:contains`（已修） | 已修部分见 §5；`0` 选择器与模板转义残留进入规则缺口清单 |
| 搜索解析规则未命中 | 009/016/017/018/020/023/024/026/032/041/045/047/048/050 | 响应有页面但 `bookList` 解析 0 条（部分站点已改版/反爬） | 逐源保留响应摘要；1b 抽样复核，若为选择器语法缺口则补规则引擎 |

> 归因口径：HTTP 404/503、站点空结果、目录空等归为站点侧；`js_exception`/`css_parse`/`json_rule_unparsed` 等归为引擎侧；本轮无网络侧最终归因。站点侧 9 条不进入引擎回归。

## 5. 本轮代码修复（T21 发现即修）

| 文件 | 修复 |
|---|---|
| `crates/xy-source/src/url.rs` | `analyze_url` 支持 `@js:` / `<js>…</js>` URL 模板（返回字符串或含 `url` 的对象，可带 `,{options}`），再走统一 options 解析；相对 URL 按 `source.url`（搜索/发现）或页面 `base_url`（详情/目录/正文）补全；新增 URL 回归测试 |
| `crates/xy-rule/src/rule.rs` | `@put` 支持多变量与 Legado 非严格对象字面量（键无引号/多行/值含逗号）；整条规则为 `@get:{k}` 时直接返回变量值，避免 URL 被二次当作 CSS 解析 |
| `crates/xy-rule/src/html_dom.rs` | CSS 支持 `:contains(text)`、`.3:4:5` 多索引、`!0:1…` 排除索引（修正尾点）、`class.a b` 多 class 合并 |
| `tools/t21_smoke.py` | 新增 50 源冒烟驱动：并发、逐源归档、错误归因（引擎/站点/网络）、CSV/JSON 汇总 |

## 6. 逐源结果

> 阶段列：✅ PASS / ❌ FAIL / — 未配置；归因列为引擎/规则或站点；证据为 `raw/NNN.json`。

| # | 源名 | 类型 | 搜索 | 详情 | 目录 | 正文 | 发现 | 结果 | 失败阶段 | 归因 | 失败原因摘要 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 🌙 得奇小说 | JS | ✅ | ✅ | ❌ | ❌ | ✅ | PARTIAL | toc | 引擎/规则 | js_exception: Unexpected end of input \|     a |
| 2 | 📂得奇小说网 | STATIC | ✅ | ✅ | ✅ | ✅ | — | PASS | - | - |  |
| 3 | 车群小说（优） | JS | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 4 | 🔞52书库 | JS | ✅ | ✅ | ✅ | ✅ | — | PASS | - | - |  |
| 5 | 📖笔趣阁 | STATIC | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 6 | 📂阁笔趣网 | STATIC | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 7 | 🔞PO18脸红心跳 | ENCODING | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 站点 | http 503: http_status_503 |
| 8 | 全本小说（优++） | JS | ✅ | ✅ | ✅ | ✅ | ❌ | PASS | - | - |  |
| 9 | 📂得奇小说网 | STATIC | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 10 | 笔趣阁 | JS | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 站点 | http 503: http_status_503 |
| 11 | ⚡📂鬼吹灯 | STATIC | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 12 | 🎃笔趣阁🎃#50 | JS | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 13 | 📂茶马小说 | JS | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 14 | 📂夜伴书屋 | JS | ✅ | ✅ | ✅ | ✅ | ❌ | PASS | - | - |  |
| 15 | 🎃得间小说🎃#4 | JS | ✅ | ✅ | ✅ | ❌ | — | PARTIAL | content | 站点 | http 404: http_status_404 |
| 16 | 🎃伪版主🎃 | ENCODING | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 17 | 精华书阁手机版 | STATIC | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 18 | 🎃顶点小说🎃#8 | STATIC | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 19 | 🔞新御书屋 | ENCODING | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 20 | 🎉 聚合书库 | JS | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 21 | 🎃镇魂小说网🎃 | JS | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 站点 | http 404: http_status_404 |
| 22 | ⚡📂顶点小说 | STATIC | ✅ | ✅ | ✅ | ✅ | — | PASS | - | - |  |
| 23 | 笔趣阁#71 | STATIC | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 24 | 桃色小说🎃#2 | STATIC | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 25 | 🔞第一版主 | JS | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 26 | 📂东滩小说 | STATIC | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 27 | 星星小说#书源.com | JS | ✅ | ❌ | ❌ | ❌ | — | PARTIAL | detail | 引擎/规则 | css_parse: {{: UnexpectedSelectorParseError(Em |
| 28 | 阅读书库（优） | JS | ✅ | ✅ | ❌ | ❌ | ✅ | PARTIAL | toc | 引擎/规则 | js_exception: not a function \|     at <eval>  |
| 29 | k小说 | STATIC | ✅ | ❌ | ❌ | ❌ | ✅ | PARTIAL | detail | 引擎/规则 | json_rule_unparsed: http://api.17k.com/book/@g |
| 30 | PO18文学2 | STATIC | ✅ | ❌ | ❌ | ❌ | ✅ | PARTIAL | detail | 引擎/规则 | css_parse: 0: UnexpectedSelectorParseError(Emp |
| 31 | 我是盐神（优+） | JS | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 站点 | http 404: http_status_404 |
| 32 | ⚡📂️笔趣阁⁵ | ENCODING | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 33 | 🔞第一版主 | JS | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 34 | 书旗小说 | JS | ✅ | ✅ | ❌ | ❌ | ✅ | PARTIAL | toc | 站点 | 目录为空（已解析 1 页） |
| 35 | 📂稻草人书屋·言璃版 | JS | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 36 | 爱推书君 | JS | ✅ | ✅ | ❌ | ❌ | ❌ | PARTIAL | toc | 引擎/规则 | js_exception: Unexpected end of JSON input \|  |
| 37 | 笔趣阁[5200]#书源.com | JS | ✅ | ✅ | ❌ | ❌ | ✅ | PARTIAL | toc | 站点 | http 500: http_status_500 |
| 38 | 全本小说 | JS | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | js_exception: not a function \|     at <eval>  |
| 39 | 🔞欲望社 | ENCODING | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 40 | 🔞御书房文学网 | JS | ✅ | ✅ | ✅ | ✅ | — | PASS | - | - |  |
| 41 | 📂头文字 | JS | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 42 | 📂格格党网 | JS | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | js_exception: not a function \|     at <eval>  |
| 43 | 🔞肉文NP | STATIC | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 44 | 📂梦芳小说 | STATIC | ✅ | ✅ | ✅ | ✅ | ✅ | PASS | - | - |  |
| 45 | 📂言情小说 | ENCODING | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 46 | 🔞PO18文学#14 | JS | ✅ | ✅ | ❌ | ❌ | ✅ | PARTIAL | toc | 站点 | 目录为空（已解析 1 页） |
| 47 | 🔞新御宅屋 | STATIC | ❌ | ❌ | ❌ | ❌ | ❌ | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 48 | 🔞高腐屋 | JS | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |
| 49 | 📂大米小说 | STATIC | ✅ | ❌ | ❌ | ❌ | ✅ | PARTIAL | detail | 站点 | http 404: http_status_404 |
| 50 | 📂63书吧 | ENCODING | ❌ | ❌ | ❌ | ❌ | — | FAIL | search | 引擎/规则 | 未解析到有效书籍（原始条目 0） |

## 7. K40 手工复核（Alpha）

| 项 | 状态 | 说明 |
|---|---|---|
| 安装/覆盖安装、启动、桌面图标、版本显示 `0.1.0-alpha.1` | ✅ 用户确认 | 2026-12-23 用户回传：安装完成、启动、图标、版本显示正常 |
| 书架示例书、阅读翻页/切章、进度恢复 | 🟡 待补录 | 转 1b 首轮真机回归（T22 验收时按 `XY-TEST-001 v0.2` §5 补截图） |
| 搜索输入法、书源导入、返回手势、三主题 | 🟡 待补录 | 同上；1b 改版后按新 UI 清单复测 |
| P0/P1 缺陷 | 无已知 | Linux 50 源与主机测试未发现崩溃/数据丢失；真机完整链路待补录后确认 |

## 8. G2a 评审记录

| 判定项 | 结果 | 证据 |
|---|---|---|
| 50 源五链路报告产出 | ✅ | 本报告 §3/§6；`corpus/reports/t21/final2/` |
| 失败逐源归因（站点单列） | ✅ | §3.2/§4；站点侧 9 条独立 |
| Android alpha APK 可安装运行 | ✅（安装/启动/图标/版本） | 用户 2026-12-23 K40 回传；APK 20.82 MiB / arm64 |
| 主链路无 P0/P1 | 🟡（Linux/主机侧通过；K40 完整手工清单待 1b 首轮补录） | `XY-TEST-001 v0.2` §5 |
| 性能不劣于 Phase 0 基线 | ✅（主机/Alpha 代理由既有测试覆盖） | `XY-TEST-001 v0.2` §7；K40 完整指标 1b 回归补测 |
| 范围与延期清单明确 | ✅ | PLAN-004 §1 排除清单 + §7 T22–T28 |

**结论：G2a 带条件通过，进入 Phase 1b（UI 改版 T22–T28）。** 条件：① 1b 首轮真机回归补录 K40 阅读/搜索/进度恢复截图；② 23 条引擎侧缺口进入 1b backlog，G2（内测版）前按优先级收敛（发现脚本协议、JS 宿主 API、规则语法残留优先）；③ 不新增 1a 范围外功能，按 PLAN-004 §7 推进。

## 9. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v1.0 | T21 初版：50 源抽样与实测、逐源表、归因、修复清单与 G2a 评审结论 |
