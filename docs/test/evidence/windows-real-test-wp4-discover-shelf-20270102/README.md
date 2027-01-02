# discover-shelf 可见窗口切换补验 Windows 真机证据（2027-01-02）

- 构建标签：`build-win-wp4-discover-shelf-20270102a`（`windows-build #28` 成功）
- 版本：桌面 `0.1.0`、`browser-assist 0.1.0`、`xy-doctor 0.1.0`
- 提交：`ea058fe8846f2c9d01722bae04c0ca1f665a23d6`
- 测试包：`xingyue-windows-test-pack-build-win-wp4-discover-shelf-20270102a.zip`，23,128,524 字节，SHA-256 `a2868c0efa6da19f1335aab4d2503068f5547690fb20bcd14cfe21b78566c435`；包内 `SHA256.txt` 39 项逐项校验通过
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，WebView2 Runtime `present`
- 运行参数：默认 `-Scenario all`（未传 `-Perf`）
- 原始报告：`report-0.1.0-20270102-181641.zip`（1,696,174 字节），SHA-256 `636b816cc0923e77cc5780f0eeb90d07d3cd73d9ca957d132159ecb851afbffd`，`run_id=20270102-181641-da1e3562`
- 结果：`PASS`，`all/report.json` 记录耗时 34,608 ms；96/96 步骤 `pass`；7 个场景全部通过；包校验 `pack_hash` 39 项通过；`fixture_port=52681`

## 归档内容

- `report-0.1.0-20270102-181641.zip`：原始报告 zip（内部保留各场景 `logs/xingyue.log`）。
- `all/`：解压后的聚合报告、场景报告、`doctor/`、`fixture.txt`、`system.txt`、`versions/VERSION.txt`、16 张候选图、`screenshots/manifest.json`、`screenshots/diff-list.json` 与 16 张差异图；因仓库忽略 `*.log`，各场景日志另存 `all/log-samples/<scenario>.log.txt`。
- 已检查归档文本与报告未包含 `C:\Users`、AppData、cookie、token 或真实书源地址/规则正文。

## discover-shelf 可见窗口补验结果

| 检查 | 结果 |
|---|---|
| 发现页窗口与列表初始态 | `discover-shelf-ui/window_created`、`discover_window_open`、`discover_list_layout` 全部 `pass`；路由 `Discover`、夹具源已选、3 本夹具书、`grid-view=false`、列表 2 列与行模型 2 行一致 |
| 发现页视图切换 | `discover_toggle_grid`、`discover_toggle_list` 全部 `pass`；列表 → 网格（4 列、1 行）→ 列表（2 列、2 行）恢复 |
| 书架返回与视图切换 | `shelf_window_open`、`shelf_toggle_list`、`shelf_toggle_cards` 全部 `pass`；路由 `Shelf`、卡片 6 列/2 行 → 列表 3 列/1 行 → 卡片恢复，`shelf-error` 为空 |
| 进程退出与汇总 | `discover-shelf-ui/process_exit` `pass`；9 项 `discover-shelf-ui/*` 步骤均汇总至顶层报告 |
| 原 discover 基线截图 | `discover-shelf-ui` 独立进程未干扰 `screenshots/discover/*` 采集，4 张候选仍与基线逐字节一致 |

## 截图基线及其他场景

| 检查 | 结果 |
|---|---|
| 基线与比较 | `baseline_state=active`；`pixel_diff_ratio=0.01`、`channel_delta=24`；16 张候选与 16 项比较一一对应 |
| 比较结果 | 16/16 为 `pass`，`diff_ratio` 全部为 `0`，`exceeds_threshold=false`，`diff_count=0` |
| 候选与基线一致性 | 16 张候选图与包内 `baseline/screenshots/` 基线文件逐字节 SHA-256 相同 |
| 其他窗口与场景 | `reader-ui/*` 6 项全部 `pass`；`startup`、`reader`（headless）、`discover-shelf`（headless）、`search-switch`、`import-source-cover`、`webview2`、`low-memory` 全部 `pass`；具体步骤与耗时见 `all/summary.txt` 与 `all/scenarios/*/report.json` |

## 仍未验/保留项

- 高 DPI 125%/150% 视觉确认与系统字体回退观感确认仍为人工项；`manual_items` 保留“差异截图人工确认”提示，本次无超阈值差异。
- 搜索页 `ListView` 78px 行高自动断言与专属结果截图未实现。
- 520×480 仍低于 `app.slint` 声明的 `min-width: 720px`，最小宽度口径偏差继续保留待评审。
- `external-smoke`/`external-stress` 未运行（无本地真实书源 corpus）；性能阈值未冻结，本报告为默认运行（不含 `-Perf`），不宣称阈值达标。
