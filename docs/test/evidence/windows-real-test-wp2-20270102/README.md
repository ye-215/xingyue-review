# WP2 Windows 真机测试证据（2027-01-02）

- 构建标签：`build-win-wp2-20270101c`
- 版本：桌面 `0.1.0`、`browser-assist 0.1.0`、`xy-doctor 0.1.0`
- 提交：`ff7df9f8e759dd03a5d44dffc58ecd5395b675df`
- 测试包：`xingyue-windows-test-pack-build-win-wp2-20270101c.zip`
- 测试包 SHA-256：`1621655f59ae27795d48a402a9693f7dcc4f0250c7a33a0fccbc1315754a2a3f`
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 100%，WebView2 Runtime `present`
- 测试包脚本：`run-win-test.cmd` / `scripts/run-win-test.ps1`（WP2）

## 报告

| 目录 | 原始报告 zip | 运行参数 | 结果 | 耗时 | 说明 |
|---|---|---|---|---|---|
| `all/` | `report-0.1.0-20270102-004617.zip` | 默认 `-Scenario all` | PASS | 3314 ms | 6 个 WP2 场景通过，`webview2` 按 WP2 约定 skip |
| `perf/` | `report-0.1.0-20270102-004720.zip` | `-Scenario all -Perf -Repeat 5` | PASS | 14277 ms | 每场景 1 次预热 + 5 次采样；`search_first_result`/`switch_round` 按 WP2 约定 N/A |

两次运行均执行包校验、无旧实例检查、逐场景 `--self-test`、`report.json` 与 `logs/xingyue.log` 检查点一致性校验、`xy-doctor` 六项只读诊断和报告 zip 生成。

## 场景结果

`startup`、`reader`、`discover-shelf`、`search-switch`、`import-source-cover`、`low-memory` 两次运行均为 `pass`；`webview2` 两次均为 `skip`（`webview2_not_implemented_wp3`，WP3 接入本地页面夹具）。

## 性能采样（perf，n=5）

| 指标 | p50（ms） | p95（ms） | 说明 |
|---|---:|---:|---|
| `startup_to_window` | 250.9 | 269.4 | 进程启动到主窗口创建完成 |
| `reader_page_turn` | 0 | 0.1 | 单页翻页 |
| `reader_theme_apply` | 5 | 6 | 阅读主题应用并重排 |
| `discover_load` | 0.2 | 0.2 | 发现页源列表加载 |
| `shelf_projection` | 0.1 | 0.1 | 书架加载投影 |
| `search_first_result` | N/A | N/A | WP3 本地 HTTP 夹具接入后采集 |
| `switch_round` | N/A | N/A | WP3 本地 HTTP 夹具接入后采集 |

本证据不包含真实第三方书源、登录/验证码、本地 HTTP 夹具搜索/换源、WebView2 页面执行、截图基线或外部压力测试；这些仍归 WP3/WP4。
