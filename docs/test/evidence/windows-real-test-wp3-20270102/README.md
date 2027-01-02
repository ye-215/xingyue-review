# WP3 Windows 真机测试证据（2027-01-02）

- 构建标签：`build-win-wp3-20270102b`
- 版本：桌面 `0.1.0`、`browser-assist 0.1.0`、`xy-doctor 0.1.0`
- 提交：`361d81db87f48f3991d1b392f6f672eef20f43cb`
- 测试包：`xingyue-windows-test-pack-build-win-wp3-20270102b.zip`
- 测试包 SHA-256：`ac8ca1e58a33b0f3ab9cc7b15f9e8160252c9dd43e09b0d47c08a5e6538b74a1`
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，PowerShell 5.1.19041.7940，WebView2 Runtime `present`
- 测试包脚本：`run-win-test.cmd` / `scripts/run-win-test.ps1`（WP3，含 125% DPI 与可见窗口定位修复 `361d81d`）
- 性能采样复验包：`build-win-wp3-20270102c`（提交 `ef51e6033aeec390e9857fab9ea4894f2b5d7b12`，`windows-build #25` 成功），测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip`，SHA-256 `a446821c06a63b2588ceb1d58f09aa16a85a3b2e0d12b7b58bb75bd08562643a`

## 报告

| 目录 | 原始报告 zip | 运行参数 | 结果 | 耗时 | 说明 |
|---|---|---|---|---|---|
| `all/` | `report-0.1.0-20270102-142647.zip` | 默认 `-Scenario all`（未传 `-Perf`） | PASS | 26233 ms | 7 个场景全部通过；`search-switch`/`import-source-cover` 使用本地 HTTP 夹具；`webview2` 加载本地页面并通过；12 张截图候选采集成功 |
| `perf-pass-20270102-152234/` | `report-0.1.0-20270102-152234.zip` | `-Scenario all -Perf -Repeat 5`（`build-win-wp3-20270102c`） | PASS | 64318 ms | 7 个场景及全部 `sample_1..5` 通过；8 项性能指标各 5 个样本；12 张截图候选采集成功，基线仍 `pending` |

默认链路原始报告 zip SHA-256：`deccd34905bc05acd7e61f8f4f966c6e3abdef46a3c19eb36d81d555414e1b30`；性能采样报告 zip SHA-256：`1fc381f049509ea63972f5a5f356ec9d5e3148706e85ac3bb90fca170d925a31`。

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

- 默认运行（`all/`）为 **默认 `-Scenario all`（`performance=false`）**，不含性能样本；性能采样由 `perf-pass-20270102-152234/` 的 `-Scenario all -Perf -Repeat 5` 单独复验通过，8 项指标各 5 个样本（实测 P50/P95 见 `XY-IMPL-109`/`XY-IMPL-106 §7.5`），但性能阈值仍未冻结，不宣称达标。
- 未运行 `external-smoke`/`external-stress`（需用户本地 corpus）；`external-stress` 仍未实现多客户端并发会话压测，`Concurrency` 当前仅限制导入源数量。
- 截图仅覆盖 `shelf`/`discover`/`search` 页面壳；`reader` 窗口驱动截图未实现；搜索页 `ListView` 78px 行高自动断言与专属结果截图未实现。
- 截图基线仍为 `pending`，本证据只证明候选采集与清单生成，不代表基线比对通过。
- 文档偏差：原计划/运行手册按窗口最小宽度 `720×520` 预期 `520×480` 记 `skip: min_window_clamped`；本次在 125% 缩放下经脚本 `MoveWindow` 实际采集到 `520×480` 客户区（650×600 物理像素，3 个页面均 `pass`），界面正常渲染。该尺寸低于 `app.slint` 声明的最小宽度 `720`，需后续评审是否保留为窄屏覆盖或由脚本按最小宽度限制跳过。
- 本证据不包含真实第三方书源、登录/验证码、真实外网冒烟与长窗口压力测试；不关闭 `P6-04`、`P6-05` 或文件规模/警告技术债。

## 性能采样失败与修复复验（2027-01-02）

`perf-failed-20270102-145113/` 归档 `build-win-wp3-20270102b` 上执行 `-Perf -Repeat 5` 的失败报告；`perf-pass-20270102-152234/` 归档 `build-win-wp3-20270102c` 上修复后的通过报告：

- **修复前失败**：原始 zip `report-0.1.0-20270102-145113.zip`（SHA-256 `9b37ac4ac2623720667667c5d51dc5cadc431442591cd81b1927b33bf36a8be4`）；结果 `FAIL`（`performance=true`、`repeat=5`、`duration_ms=75597`）；`startup/reader/discover-shelf/import-source-cover/webview2/low-memory` 通过，`search-switch` 5 个样本均记 `report_log_result_mismatch`，12 张截图候选仍全部采集成功。真实根因（`XY-IMPL-109`）：性能模式预热/采样复用同一数据目录，预热阶段导入的 33 个暂停源残留到后续 5 个样本，造成后续样本 `switch_candidates_empty`；同时日志一致性检查只匹配累计日志中第一个 `scenario_end`（预热 pass），将真实失败误报为 `report_log_result_mismatch`。
- **修复内容**：`run-win-test.ps1` 改为预热/各样本使用独立数据目录（`warmup`、`sample-01..05`）、日志一致性只检查最后一次 `scenario_begin` 起的分段、仅通过样本计入指标、失败时透出应用失败步骤类别，并在 `xy-doctor` 前恢复隔离环境（提交 `ef51e60`，见 `XY-IMPL-109`）。
- **修复后复验**：原始 zip `report-0.1.0-20270102-152234.zip`（SHA-256 `1fc381f049509ea63972f5a5f356ec9d5e3148706e85ac3bb90fca170d925a31`）；结果 `PASS`（`run_id=20270102-152234-55d9bf34`，`performance=true`、`repeat=5`、`duration_ms=64318`）；7 个场景及 `startup/reader/discover-shelf/search-switch/import-source-cover/webview2/low-memory` 的全部 `sample_1..5` 通过；`search_first_result` p50=12.6/p95=21.8 ms、`switch_round` p50=44.7/p95=45.3 ms、`webview_js_roundtrip` p50=3049.2/p95=3063.1 ms，均产出 5 个样本、无 `report_log_result_mismatch`；`xy-doctor` 的 `want_dir_env` 为 `<data-dir>\startup\sample-05`；12 张截图候选全部成功后 `baseline_state=pending`。性能模式下场景目录仅保留最后一次样本（`sample-05`）的场景报告与日志，逐样本通过结果见 `summary.txt` 与 `report.json` 的 `metrics.samples`。

## 归档说明

- `report-0.1.0-20270102-142647.zip`：默认链路原始报告；`perf-pass-20270102-152234/`：性能采样复验通过报告及解压证据（场景日志按 `.log.txt` 保存），经检查未含 `C:\Users`、AppData、cookie、token 或真实书源地址等敏感内容。
- `all/`：默认运行原始 zip 的报告解压内容，包含聚合报告、场景报告、夹具信息、`xy-doctor` 输出、版本信息、截图候选与清单；因仓库 `.gitignore` 忽略 `*.log`，七个场景日志另以 `.log.txt` 采样形式保存在 `all/log-samples/`（原始 zip 内保留原始 `logs/xingyue.log`）。
- **WP4 收口**：`build-win-wp3-20270102c` 作为最新代码承载构建；`XY-PLAN-038 §3.8` 覆盖矩阵逐项状态、未验项与文档/实现口径偏差见 `XY-IMPL-106 §8`；计划已归档至 `docs/archive/plan/`，不将未验项写成通过。
