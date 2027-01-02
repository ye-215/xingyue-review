# WP3 Windows 真机测试证据（2027-01-02）

- 构建标签：`build-win-wp3-20270102b`
- 版本：桌面 `0.1.0`、`browser-assist 0.1.0`、`xy-doctor 0.1.0`
- 提交：`361d81db87f48f3991d1b392f6f672eef20f43cb`
- 测试包：`xingyue-windows-test-pack-build-win-wp3-20270102b.zip`
- 测试包 SHA-256：`ac8ca1e58a33b0f3ab9cc7b15f9e8160252c9dd43e09b0d47c08a5e6538b74a1`
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，PowerShell 5.1.19041.7940，WebView2 Runtime `present`
- 测试包脚本：`run-win-test.cmd` / `scripts/run-win-test.ps1`（WP3，含 125% DPI 与可见窗口定位修复 `361d81d`）

## 报告

| 目录 | 原始报告 zip | 运行参数 | 结果 | 耗时 | 说明 |
|---|---|---|---|---|---|
| `all/` | `report-0.1.0-20270102-142647.zip` | 默认 `-Scenario all`（未传 `-Perf`） | PASS | 26233 ms | 7 个场景全部通过；`search-switch`/`import-source-cover` 使用本地 HTTP 夹具；`webview2` 加载本地页面并通过；12 张截图候选采集成功 |

原始报告 zip SHA-256：`deccd34905bc05acd7e61f8f4f966c6e3abdef46a3c19eb36d81d555414e1b30`。

本次运行完成包校验（23 项）、无旧实例检查、本地夹具启停（`fixture_port=63052`）、逐场景 `--self-test`、`report.json` 与 `logs/xingyue.log` 检查点一致性校验、截图候选与清单生成、`xy-doctor` 六项只读诊断和报告 zip 生成。

## 场景结果

| 场景 | 结果 | 关键证据 |
|---|---|---|
| `startup` | pass | 窗口创建 304 ms；书架/设置投影通过 |
| `reader` | pass | 打开示例书、翻页、主题应用/恢复、字号、窗口尺寸、滚动模式全部通过 |
| `discover-shelf` | pass | 示例源发现、书架投影、列数断点均在范围内 |
| `search-switch` | pass | 本地夹具导入、搜索（18 ms）、换源候选（40 ms）/确认（30 ms）、暂停/继续/停止与结果校验通过 |
| `import-source-cover` | pass | 书源导入、本地 HTTP 封面抓取（40 ms）、PNG 校验（68 字节）与缓存登记通过 |
| `webview2` | pass | Runtime `present`；sidecar 版本校验 `browser-assist 0.1.0`（106 ms）；本地页面执行返回 `XINGYUE_WEBVIEW2_OK`（3051 ms） |
| `low-memory` | pass | 低配档启动、书架、阅读、搜索冒烟通过 |

## 截图候选

- 清单：`all/screenshots/manifest.json`；差异清单：`all/screenshots/diff-list.json`；候选图：`all/screenshots/candidates/{shelf,discover,search}/`。
- 页面：`shelf`、`discover`、`search`；尺寸：`default`、`1050×660`、`720×520`、`520×480`，共 12 张，全部 `pass`。
- 全部候选记录 `scale_percent=125`、`theme=paper`、`font_scale=1`；物理尺寸分别为默认/`1050×660` 1313/1312×825、`720×520` 900×650、`520×480` 650×600。
- `baseline_state=pending`；12 项比较均为 `baseline_pending`（`diff_ratio=null`，阈值 `0.01`）；尚未生成差异图或冻结基线，待人工确认候选图后启用基线。

## 未验项与已知边界

- 本次为 **默认 `-Scenario all`（`performance=false`）**；未运行 `-Perf -Repeat 5`，`search_first_result`/`switch_round`/`webview_js_roundtrip` 未产出性能样本，不宣称性能阈值达标。
- 未运行 `external-smoke`/`external-stress`（需用户本地 corpus）；`external-stress` 仍未实现多客户端并发会话压测，`Concurrency` 当前仅限制导入源数量。
- 截图仅覆盖 `shelf`/`discover`/`search` 页面壳；`reader` 窗口驱动截图未实现；搜索页 `ListView` 78px 行高自动断言与专属结果截图未实现。
- 截图基线仍为 `pending`，本证据只证明候选采集与清单生成，不代表基线比对通过。
- 文档偏差：原计划/运行手册按窗口最小宽度 `720×520` 预期 `520×480` 记 `skip: min_window_clamped`；本次在 125% 缩放下经脚本 `MoveWindow` 实际采集到 `520×480` 客户区（650×600 物理像素，3 个页面均 `pass`），界面正常渲染。该尺寸低于 `app.slint` 声明的最小宽度 `720`，需后续评审是否保留为窄屏覆盖或由脚本按最小宽度限制跳过。
- 本证据不包含真实第三方书源、登录/验证码、真实外网冒烟与长窗口压力测试；不关闭 `P6-04`、`P6-05` 或文件规模/警告技术债。

## 后续性能采样失败报告（2027-01-02，修复前）

`perf-failed-20270102-145113/` 归档用户在同一测试包上执行 `-Perf -Repeat 5` 的失败报告：

- 原始 zip：`report-0.1.0-20270102-145113.zip`（SHA-256 `9b37ac4ac2623720667667c5d51dc5cadc431442591cd81b1927b33bf36a8be4`）。
- 结果：`FAIL`（`performance=true`、`repeat=5`、`duration_ms=75597`）；`startup/reader/discover-shelf/import-source-cover/webview2/low-memory` 通过，`search-switch` 5 个样本均记 `report_log_result_mismatch`；12 张截图候选仍全部采集成功。
- 真实根因（`XY-IMPL-109`）：性能模式预热/采样复用同一数据目录，预热阶段导入的 33 个暂停源残留到后续 5 个样本，造成后续样本 `switch_candidates_empty`；同时日志一致性检查只匹配累计日志中第一个 `scenario_end`（预热 pass），将真实失败误报为 `report_log_result_mismatch`。
- 修复情况：`run-win-test.ps1` 已改为预热/各样本使用独立数据目录（`warmup`、`sample-01..05`）、日志一致性只检查最后一次 `scenario_begin` 起的分段、仅通过样本计入指标、失败时透出应用失败步骤类别，并在 `xy-doctor` 前恢复隔离环境；本地仅做静态检查，**待新 Windows 测试包真机复验 `-Perf -Repeat 5`**，本目录保留修复前失败证据。

## 归档说明

- `report-0.1.0-20270102-142647.zip`：用户回传原始报告；经检查未含 `C:\Users`、AppData、cookie、token 或真实书源地址等敏感内容。
- `all/`：原始 zip 的报告解压内容，包含聚合报告、场景报告、夹具信息、`xy-doctor` 输出、版本信息、截图候选与清单；因仓库 `.gitignore` 忽略 `*.log`，七个场景日志另以 `.log.txt` 采样形式保存在 `all/log-samples/`（原始 zip 内保留原始 `logs/xingyue.log`）。
