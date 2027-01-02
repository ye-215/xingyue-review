# 截图基线冻结 Windows 真机复验证据（2027-01-02）

- 构建标签：`build-win-wp4-baseline-20270102a`（`windows-build #27` 成功）
- 版本：桌面 `0.1.0`、`browser-assist 0.1.0`、`xy-doctor 0.1.0`
- 提交：`1bceb430a5df6d6ef360f97c7d93d6b7521c9215`
- 测试包：`xingyue-windows-test-pack-build-win-wp4-baseline-20270102a.zip`，23,108,639 字节，SHA-256 `e148bf22b6773a27b39b9828fdb0854445c87fe009ffdee5b89c1898f74b8297`
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，WebView2 Runtime `present`
- 运行参数：默认 `-Scenario all`（未传 `-Perf`）
- 原始报告：`report-0.1.0-20270102-172630.zip`（1,696,023 字节），SHA-256 `d9393d9cb0a005a5f6339ea51bba14565a4e437a650733cf4491d0d362163dc6`，`run_id=20270102-172630-c8dbaadf`
- 结果：`PASS`，`all/report.json` 记录耗时 34,086 ms；7 个场景全部通过；包校验 `pack_hash` 39 项通过；`fixture_port=52041`

## 归档内容

- `report-0.1.0-20270102-172630.zip`：原始报告 zip（内部保留各场景 `logs/xingyue.log`）。
- `all/`：解压后的聚合报告、场景报告、`doctor/`、`fixture.txt`、`system.txt`、`versions/VERSION.txt`、16 张候选图、`screenshots/manifest.json`、`screenshots/diff-list.json` 与 16 张差异图；因仓库忽略 `*.log`，各场景日志另存 `all/log-samples/<scenario>.log.txt`。
- 已检查归档文本与报告未包含 `C:\Users`、AppData、cookie、token 或真实书源地址/规则正文。

## 截图基线比对结果

| 检查 | 结果 |
|---|---|
| 基线与比较 | `baseline_state=active`；`pixel_diff_ratio=0.01`、`channel_delta=24`；16 张候选与 16 项比较一一对应 |
| 比较结果 | 16/16 为 `pass`，`diff_ratio` 全部为 `0`，`exceeds_threshold=false`，`diff_count=0` |
| 候选与基线一致性 | 16 张候选图与包内 `baseline/screenshots/` 基线文件逐字节 SHA-256 相同 |
| 步骤记录 | `screenshots/<page>/<size>` 16 项全部 `pass`；顶层 `screenshots` 步骤 `candidates=16; baseline=active` |

## reader 与其他场景

- `reader-ui/window_created`、`reader_window_open`、`reader_chrome_restore`、`reader_viewport_720x520`、`reader_viewport_640x480`、`process_exit` 全部 `pass`，`screenshots/reader/*` 4 项全部 `pass`。
- `startup`、`reader`（headless 场景）、`discover-shelf`、`search-switch`、`import-source-cover`、`webview2`、`low-memory` 全部 `pass`；具体步骤与耗时见 `all/summary.txt` 与 `all/scenarios/*/report.json`。

## 仍未验/保留项

- 高 DPI 125%/150% 视觉确认与系统字体回退观感确认仍为人工项；`manual_items` 保留“差异截图人工确认”提示，本次无超阈值差异。
- 520×480 仍低于 `app.slint` 声明的 `min-width: 720px`，最小宽度口径偏差继续保留待评审。
- `discover-shelf` 可见窗口卡片/列表切换交互驱动、搜索页 `ListView` 78px 行高自动断言与专属结果截图未实现。
- `external-smoke`/`external-stress` 未运行（无本地真实书源 corpus）；性能阈值未冻结，本报告为默认运行（不含 `-Perf`），不宣称阈值达标。
