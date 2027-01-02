# WP4 后 reader 窗口补验 Windows 真机证据（2027-01-02）

- 构建标签：`build-win-wp4-reader-20270102a`（`windows-build #26` 成功）
- 版本：桌面 `0.1.0`、`browser-assist 0.1.0`、`xy-doctor 0.1.0`
- 提交：`252aeb0df06268fe983c9c1ced29ec90747da954`
- 测试包：`xingyue-windows-test-pack-build-win-wp4-reader-20270102a.zip`，22,178,152 字节，SHA-256 `5e271a4dbef2fab42712dac4d576fad5a2f4483853017168e759329ab77afa26`
- 真机环境：Windows 10 家庭中文版（NT 10.0.19045.0），x86_64，缩放 125%，WebView2 Runtime `present`
- 运行参数：默认 `-Scenario all`（未传 `-Perf`）
- 原始报告：`report-0.1.0-20270102-165727.zip`（940,951 字节），SHA-256 `3913352732b1b8f0fb6de3188de11f0471259dd33357c5627ec664a599655118`，`run_id=20270102-165727-f9c46d68`
- 结果：`PASS`，耗时 33,470 ms；7 个场景全部通过；包校验 `pack_hash` 23 项通过；`fixture_port=51490`

## 归档内容

- `report-0.1.0-20270102-165727.zip`：原始报告 zip（内部保留各场景 `logs/xingyue.log`）。
- `all/`：解压后的聚合报告、场景报告、`doctor/`、`fixture.txt`、`system.txt`、`versions/VERSION.txt`、`screenshots/` 候选图与清单；因仓库忽略 `*.log`，各场景日志另存 `all/log-samples/<scenario>.log.txt`。
- 已检查归档文本与报告未包含 `C:\Users`、AppData、cookie、token 或真实书源地址/规则正文。

## reader 自动化补验结果

顶层报告新增并以 `pass` 记录以下步骤（均为本次 `all` 运行中截图采集阶段实际执行）：

| 步骤 | 结果 | 耗时 | 说明 |
|---|---|---|---|
| `reader-ui/window_created` | pass | 280 ms | `--self-test reader --window` 窗口创建完成 |
| `reader-ui/reader_window_open` | pass | 0 ms | 示例书通过 `open_reading_async` 进入阅读页；路由与 Host `Ready`/content/layout/page_count 断言通过 |
| `reader-ui/reader_chrome_restore` | pass | 0 ms | 初始页眉页脚显示（`reader_chrome_visible=false`），切换隐藏为 `true`，再次切换恢复为 `false`，窗口属性与 `AppState` 一致 |
| `reader-ui/reader_viewport_720x520` | pass | 2 ms | 显式 `720×520` 视口重排后 content/layout/page_count 有效 |
| `reader-ui/reader_viewport_640x480` | pass | 2 ms | 显式 `640×480` 视口重排后 content/layout/page_count 有效，随后恢复原视口 |
| `reader-ui/process_exit` | pass | 5832 ms | reader 自测进程正常退出，退出码 0 |
| `screenshots/reader/default`、`1050x660`、`720x520`、`520x480` | pass | 0 ms | reader 候选截图 4 张全部采集成功 |

- `screenshots/candidates/reader/` 4 张候选图：`reader-default.png`（1313×825）、`reader-1050x660.png`（1312×825）、`reader-720x520.png`（900×650）、`reader-520x480.png`（650×600）；记录 `scale_percent=125`、`theme=paper`、`font_scale=1`。
- 人工复核 `reader-1050x660.png`：内容为“第一章 初见星阅”阅读页，可见固定页眉（返回、书名、本地示例、菜单）与页脚（字数、上一页/下一页、进度条、第 1/3 页），确为阅读页而非页面壳。
- 截图总计 16 张候选（`shelf`、`discover`、`search`、`reader` 各 4 张），全部 `pass`；`baseline_state=pending`，16 项比较均为 `baseline_pending`，`diff_count=0`（无基线，不宣称基线通过）。

## 其余场景结果

`startup`、`reader`（原 headless 场景）、`discover-shelf`、`search-switch`、`import-source-cover`、`webview2`、`low-memory` 全部 `pass`；具体步骤与耗时见 `all/summary.txt` 与 `all/scenarios/*/report.json`。

## 仍未验/保留项

- 截图基线仍需人工确认（`baseline_state=pending`）；高 DPI 125%/150% 视觉、系统字体回退观感、真实外网登录/验证码为人工项。
- `reader_chrome_restore` 通过既有 `toggle-reader-chrome` 回调断言隐藏/恢复状态，不包含指针命中测试与视觉人工确认（不新增 Slint 公共属性）。
- `520×480` 候选图仍实际采集成功，但低于 `app.slint` 声明的 `min-width: 720px`，最小宽度口径偏差继续保留待评审。
- `discover-shelf` 可见窗口卡片/列表切换交互驱动、搜索页 `ListView` 78px 行高自动断言与专属结果截图未实现。
- `external-smoke`/`external-stress` 未运行（无本地真实书源 corpus）；性能阈值未冻结，本报告为默认运行（不含 `-Perf`），不宣称阈值达标。
