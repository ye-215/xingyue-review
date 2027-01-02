# 搜索页 ListView 行高断言与专属结果截图 Windows 真机证据（2027-01-02）

- 构建标签：`build-win-wp4-search-results-20270102c`（`windows-build #31` 成功）
- 版本：桌面 `0.1.0`；提交 `7b8ada9bd50b530effb6af0ba85d472cca01473e`
- 测试包：`xingyue-windows-test-pack-build-win-wp4-search-results-20270102c.zip`，23,131,815 字节，SHA-256 `dc2326c670b3d601a5efd81f34eaaa03684bdc5a18c32296a10ab497b571d55b`；包内 `SHA256.txt` 39 项逐项校验通过
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，WebView2 Runtime `present`
- 运行参数：默认 `-Scenario all`（未传 `-Perf`）
- 原始报告：`report-0.1.0-20270102-195635.zip`（1,691,255 字节），SHA-256 `7b1a50818ee2213792cb9a69cbf2ddcd0484051b72314d7b7fa0020b12eeff18`，`run_id=20270102-195635-055e7bea`
- 结果：`PASS`，`all/report.json` 记录耗时 40,984 ms；103/103 步骤 `pass`（无 `skip`、无非 `pass` 步骤）；7 个场景全部通过；包校验 `pack_hash` 39 项通过；`fixture_port=57689`

## 归档内容

- `report-0.1.0-20270102-195635.zip`：最终原始报告 zip（内部保留各场景 `logs/xingyue.log`）。
- `all/`：解压后的聚合报告、7 个场景报告、`doctor/`、`fixture.txt`、`system.txt`、`versions/VERSION.txt`、17 张候选图（含 `search-results/search-results-default.png`）、`screenshots/manifest.json`、`screenshots/diff-list.json` 与 16 张差异图；因仓库忽略 `*.log`，各场景日志另存 `all/log-samples/<scenario>.log.txt`。
- `baseline-correction/`：基线更正前的两份原始报告 `report-0.1.0-20270102-185950.zip`、`report-0.1.0-20270102-192737.zip`，用于追溯 `reader/720x520` 缺陷基线发现过程；其中第一份报告对应测试包 a（`308ebbc`），第二份对应测试包 b（`cc2c8f8`）。
- 已检查归档文本与报告未包含 `C:\Users`、AppData、cookie、token 或真实书源地址/规则正文。

## 搜索页结果与专属截图验证结果

| 检查 | 结果 |
|---|---|
| 搜索窗口与数据准备 | `search-results-ui/window_created`（316 ms）、`search_window_open` 通过；隔离目录预置 1050×660 / route=2，导入本地 HTTP 夹具源并直连 |
| 搜索结果收敛 | `search-results-ui/search_results_ready` 通过；路由与查询词“星阅”正确，`search_state=ready/partial`，结果非空，首条为“星阅示例书”，作者/副标题非空 |
| 固定行高断言 | `search-results-ui/search_result_row_height`、`search_result_present` 通过；运行时读取 `Theme.search-result-row-height == 78`（`<length> 78px`），结果项高度绑定该 token |
| 专属候选截图 | `screenshots/search-results/default`（1468 ms）通过；`all/screenshots/candidates/search-results/search-results-default.png`，SHA-256 `9f1890a230d3944bf23b47ec87ce8b5fcf87f55a34b8f2212eb9d920766d2721`，画面可见搜索词“星阅”、找到 1 条结果与结果项“星阅示例书 / 星阅 / 星阅夹具源 · text” |
| 进程退出与汇总 | `search-results-ui/process_exit`（5977 ms）通过；7 项 `search-results-ui/*` 步骤均汇总至顶层报告，无 `search_results_ui_failed` |
| 原 `search` 页面壳候选 | 仍由 `--self-test startup` 采集 4 张，未与专属搜索结果候选混用；与冻结基线比较均 `pass`（`default`/`720x520` `diff_ratio=0`，`1050x660` `1.8e-05`，`520x480` `5.1e-05`，20 像素微小差异在阈值内） |

## 截图基线及其他场景

| 检查 | 结果 |
|---|---|
| 基线与比较 | `baseline_state=active`；`pixel_diff_ratio=0.01`、`channel_delta=24`；17 张候选与 17 项比较一一对应；`diff_count=0` |
| 比较结果 | 16/16 已冻结基线比较 `pass`（`diff_ratio` 均 ≤ `5.1e-05`，`exceeds_threshold=false`）；新增 `search-results/default` 为预期 `baseline_missing`（不伪造基线、不改动 16 张 active 基线） |
| 更正后的 `reader/720x520` | 候选与包内更正基线逐字节一致（SHA-256 `1317edb903325c38bda7ec625a57a41325d9f0113caa3ef5e7216a4c1a676fba`），比较 `pass`、`diff_ratio=0` |
| 其他窗口与场景 | `reader-ui/*` 全部 `pass`；`startup`、`reader`（headless）、`discover-shelf`、`search-switch`、`import-source-cover`、`webview2`、`low-memory` 全部 `pass`；具体步骤与耗时见 `all/summary.txt` 与 `all/scenarios/*/report.json` |

## 基线缺陷发现与更正记录

1. 首轮 `report-0.1.0-20270102-185950.zip`（1,663,558 字节，SHA-256 `0f2ea2822c1143d5d82669694576b0d1800aa982996ccf1476b84037f238e20b`，`run_id=20270102-185950-819c146c`，commit `308ebbc`）整体 `PASS`（41,044 ms，104 步骤中 `search-results-ui/*` 与专属截图全通过）；但 `reader/720x520` 基线比较 `diff_ratio=0.178381`（步骤记为 `skip`），其余 15 张通过。
2. 先在脚本每次 `SetWindowClientLogicalSize` 后补 500 ms 重绘等待（提交 `cc2c8f8`）并构建测试包 b；第二轮 `report-0.1.0-20270102-192737.zip`（1,663,919 字节，SHA-256 `d34efa830b5e4e7ce5bdf6aca298480f5f5c4492401363814a79da1a6e51659a`，`run_id=20270102-192737-6f20c78e`）仍为同一 `diff_ratio=0.178381`，且 `reader/720x520` 候选 SHA-256 与首轮完全相同。
3. 像素行分析确认根因是原冻结基线 `baseline/screenshots/reader/reader-720x520.png` 本身为旧脚本尺寸切换后立即截图捕获的未重绘拉伸帧（仅 15 组文本行、标题 25/正文 16，反常小于相邻 520×480 的标题 30/正文 19）；补等待后候选为 11 组文本行、标题 33/正文 21，与 1050×660、520×480 正常缩放关系一致。
4. 在 `baseline/manifest.json` 的 `note` 与 `baseline/screenshots/README.txt` 登记该 1 张基线缺陷及更正来源后，仅替换 `reader/reader-720x520.png` 为修正候选（134,737 字节，SHA-256 `1317edb903325c38bda7ec625a57a41325d9f0113caa3ef5e7216a4c1a676fba`），其余 15 张基线不变；提交 `7b8ada9` 后测试包 c 真机复验 `16/16 pass`、`diff_count=0`。

## 仍未验/保留项

- 高 DPI 125%/150% 视觉确认与系统字体回退观感确认仍为人工项；`manual_items` 保留“差异截图人工确认”“真实外网登录/验证码确认”提示，本次无超阈值差异。
- 520×480 仍低于 `app.slint` 声明的 `min-width: 720px`，最小宽度口径偏差继续保留待评审，不作为正式支持窗口尺寸证明。
- `external-smoke`/`external-stress` 未运行（无本地真实书源 corpus）；性能阈值未冻结，本报告为默认运行（不含 `-Perf`），不宣称阈值达标。
- 多客户端并发压测未运行。
