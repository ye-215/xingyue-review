# XY-PLAN-038：Windows 真机测试自动化与一键测试包方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-038 |
| 版本 | v1.0 |
| 日期 | 2027-01-02 |
| 状态 | **已完成并归档（2027-01-02）**：WP1–WP4 已完成；WP1/WP2/WP3 真机证据见 `docs/test/evidence/windows-real-test-wp2-20270102/` 与 `docs/test/evidence/windows-real-test-wp3-20270102/`；WP4 以 `build-win-wp3-20270102c` 作为最新代码承载构建完成覆盖矩阵标注（`closed/partial/manual/not-covered` 见 `XY-IMPL-106 §8`）；P6-04、P6-05、真实外网 `external-*`、reader 窗口截图/720×520 口径/隐藏页眉页脚恢复自动断言、搜索 `ListView` 78px 行高断言、可见窗口卡片/列表切换、多客户端并发压测、截图基线人工确认、高 DPI/字体观感、520×480 最小宽度口径偏差与技术债如实保留，不由本计划关闭 |
| 层级 | L3 执行方案（仅约束本任务，不替代现行规范；实施完成后按 `XY-DOC-000` 归档） |
| 关联规范 | `XY-DOC-000 v1.0`、`XY-ENG-001 v2.1`、`XY-ENG-002 v2.2`、`XY-ARCH-007 v2.2`、`XY-ARCH-008 v1.2`、`XY-RUNBOOK-001 v0.4` |
| 关联计划/记录 | `XY-PLAN-030/032/033/034/035/036`、`XY-IMPL-101/102/105` |
| 基线 | 分支 `task/adr0020-search-session-20261231`，HEAD `cdb7caa`（WP1 实施前） |
| 目的 | 把 Windows 真机验证从人工点击清单改为一键测试包 + 应用内测试入口 + 日志/诊断/截图自动收集，降低真机复验成本 |
| 不包含 | 不改页面布局/视觉参数、Route/Overlay、`XY-SPEC-003` 公开契约、`app.slint` 路由映射、token 默认值、Cargo target 依赖；不新增 crate/外部测试框架；不把真实第三方书源登录、验证码、反爬纳入全自动；不包含 P6-04 同步桥/DB/启动线程、P6-05 JS `java.ajax` Check gate、文件拆分/告警清理等独立工程任务（继续由原计划或后续批次跟踪） |

---

## 1. 背景与现状

### 1.1 待验证的真机缺口

按当前计划与实施记录，以下内容仍明确依赖 Windows 真机或真实图形环境：

| 来源 | 待验证内容 |
|---|---|
| `XY-PLAN-030/032` | 搜索/换源/校验的 Xvfb 与 Windows 真机交互、低配档、真实外网与长窗口压测 |
| `XY-PLAN-033` | WebView2/JS 页面执行链路、真实书源兼容性 |
| `XY-PLAN-034` | 页面改版与阅读页页眉页脚在 Windows 的字体回退、缩放、窗口尺寸、滚动模式复验 |
| `XY-PLAN-035/036` | 发现/书架虚拟化真机验收、性能阈值采集、`ListView` 行高/行距视觉差异核对 |
| `XY-IMPL-105` | 本轮架构边界修复不改 UI；GUI/真机未作为本批验证内容 |

这些验证目前以“人工启动程序、按页面点击、手工截图、人工抄日志”为主，流程长、结果难复核，且不同轮次容易遗漏。

### 1.2 现有可复用能力（按当前代码核对）

| 能力 | 当前实际情况 | 可复用点 |
|---|---|---|
| 日志 | `composition::logging::install` 安装全局 `logs/xingyue.log`，格式为 `<毫秒时间戳> [LEVEL] target: message`；`Info` 级别；有界队列 1024、专用日志线程、`FileLogSink` 每行 flush；无显式 flush/shutdown API | 真机脚本可以收集原始日志；需新增测试检查点标记与退出前确保落盘 |
| 只读诊断 | `apps/xy-doctor` 支持 `env`、`schema`、`migrations`、`cache`、`sources`、`diagnostics` 六个命令；支持 `--data-dir DIR`、`--output FILE`；只读、默认仅 stdout；输出为文本，无 JSON 输出；当前未打进 Windows 产物 | 可由脚本调用并归档诊断文本；后续可作为测试包固定组件 |
| 测试开关 | 已有 `XINGYUE_DATA_DIR`、`XINGYUE_LOW_MEMORY`、`XINGYUE_DESKTOP_SEED_SAMPLE`、`XINGYUE_DESKTOP_SEED_SOURCES_DEMO`、`XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO`；`XINGYUE_SLICE_DATA_DIR`/`XINGYUE_DESKTOP_DATA_DIR` 仅 debug 开发测试 | 脚本可隔离数据目录并预置示例数据；低配档可独立跑场景 |
| Windows 产物 | `.github/workflows/windows-build.yml` 在 `workflow_dispatch` 或 `build-win-*` 标签构建；产物含 `xingyue-reader-desktop.exe`、`browser-assist/browser-assist.exe`、`WebView2Loader.dll`、`VERSION.txt`、`SHA256.txt`；artifact 与 `windows-build-latest` prerelease | 可直接扩展为测试包；无需重新引入打包体系 |
| 进程/退出 | 单实例子进程保护当前为全局；关闭主窗口由 `shell::install_close_handler` 保存状态；release 为 `windows_subsystem = "windows"`，控制台不可见；`main()` 启动失败只写 `log_warn!`，进程仍以 0 退出；当前无命令行自测参数 | 脚本需检测并避免已有实例；不能仅靠退出码判断普通启动失败；自测模式需单独设计退出码与报告文件 |
| 已有证据 | `docs/test/evidence/windows-real-machine-20261228`、`adr0020/phase*_verification.md` 等仍以人工记录为主；无固定截图基线与自动差异比较 | 新测试包统一输出目录与报告格式，历史证据不回写 |

### 1.3 关键限制

1. 真机测试要测的是 Windows 平台差异（字体回退、DPI、渲染、WebView2、文件路径/锁、单实例），跨平台逻辑继续由 CI 和单元测试覆盖。
2. 不把屏幕坐标模拟点击作为主方案：窗口焦点、DPI、控件位置变化会使脚本脆弱。
3. 测试必须使用独立 `XINGYUE_DATA_DIR`，不得读写用户默认 `%APPDATA%\XingYueReader` 数据。
4. 日志和报告不得记录书源 URL、规则正文、cookie 等敏感内容；沿用 `xy-doctor` 的脱敏口径。
5. 新增测试入口不得改变正常启动、UI 布局、Route/Overlay、Slint 公共属性或 `XY-SPEC-003` 契约。

---

## 2. 目标与原则

### 2.1 目标

- 测试人员只需解压测试包、双击一个脚本、等待结束、上传一个结果 zip。
- 自动化覆盖可稳定判断的启动、数据、页面状态、缓存、搜索/换源、WebView2 本地页等场景。
- 结果可复核：每个检查点有日志/JSON 结果，诊断输出、截图和版本信息一起归档。
- 运行失败能明确区分产品失败、环境缺失（如 WebView2 未安装）、脚本失败和跳过项。
- 不要求管理员权限、不依赖 Python、Node 或额外安装的测试框架。

### 2.2 自动化边界

| 层级 | 负责内容 | 运行位置 |
|---|---|---|
| L1 基础自动化 | 格式化、编译、单元测试、门禁、纯逻辑/存储/投影测试 | GitHub Actions / 本地 CI |
| L2 真机一键自动化 | 启动/迁移、页面状态切换、核心交互、缓存/本地夹具、WebView2 本地页、低配档冒烟 | Windows 真机一键脚本 |
| L3 少量人工 | 125%/150% DPI 视觉、系统字体回退观感、真实第三方站点登录/验证码/反爬、差异图人工确认 | Windows 真机按脚本提示确认 |

---

## 3. 测试包设计

### 3.1 交付形态

Windows 构建额外生成 `xingyue-windows-test-pack-<tag>.zip`（目录名默认 `xingyue-win-test-<版本>/`），包含：

```text
xingyue-win-test-<版本>/
├── xingyue-reader-desktop.exe
├── xy-doctor.exe
├── browser-assist/
│   ├── browser-assist.exe
│   └── WebView2Loader.dll
├── run-win-test.cmd
├── scripts/
│   └── run-win-test.ps1
├── fixtures/
│   ├── sources/             # 本地测试书源（固定 ID/URL 指向 127.0.0.1 夹具服务）
│   ├── books/               # 小体积示例书/封面/字体夹具
│   ├── webview2/            # 本地 HTML/JS 页面
│   └── expected/            # 期望计数/版本/场景配置
├── baseline/
│   ├── manifest.json        # 截图尺寸、场景、阈值
│   └── screenshots/         # 可选基线图；首次为空并标记待建立
├── VERSION.txt
├── SHA256.txt
└── README.txt               # 一页操作说明与报告上传位置
```

测试包保留现有桌面/浏览器组件单文件产物不变；测试包作为新增 zip 上传到 Actions artifact 与 `windows-build-latest` prerelease。`xy-doctor.exe` 在 Windows 工作流中增加根 workspace release 构建并拷入测试包。

### 3.2 脚本入口与默认行为

- 根入口固定为 `run-win-test.cmd`，内部调用 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/run-win-test.ps1`；不要求用户修改系统执行策略。
- 默认运行 `-Scenario all`，可选 `-Scenario startup|reader|discover-shelf|search-switch|import-source-cover|webview2|low-memory|external-smoke|external-stress`、`-KeepData`、`-NoScreenshots`、`-TimeoutSeconds <N>`、`-Perf`、`-Repeat <N>`、`-ExternalCorpusDir <dir>`、`-DurationSeconds <N>`、`-Concurrency <N>`。`external-*` 不在默认 `all` 中，必须显式指定。
- 默认在 `%TEMP%\xingyue-win-test-<时间戳>\` 下创建隔离数据目录和报告目录，不触碰默认数据目录。
- 脚本启动前检查：
  - 产物文件齐全、`SHA256.txt` 校验通过（可配置跳过）；
  - 当前没有正在运行的 `xingyue-reader-desktop`（全局单实例，发现时提示先关闭，不擅自杀用户进程）；
  - PowerShell 版本、Windows 版本、系统缩放、WebView2 Runtime 是否存在。
- 脚本结束输出 PASS/FAIL/SKIP 摘要，并生成 `report-<版本>-<时间>.zip`。

### 3.3 推荐测试场景

| 场景 | 自动化动作 | 断言/收集 | 默认属性 |
|---|---|---|---|
| `startup` | 隔离数据目录启动、等待主窗口、正常关闭 | 进程持续存活、无启动失败日志、`xy-doctor schema/migrations/diagnostics` 可读、日志/报告落盘 | 必跑 |
| `reader` | 打开内置示例书，执行翻页/滚动/主题/字号切换；覆盖 `font-scale > 1.0`、`720×520`、滚动模式与隐藏页眉页脚后的恢复入口 | Host/Binder 状态与日志检查点、页眉页脚/布局状态；记录窗口尺寸/主题/font-scale 并保存可选截图 | 必跑 |
| `discover-shelf` | 使用 `XINGYUE_DESKTOP_SEED_SAMPLE=1` 或示例夹具执行发现→书单→加入书架、卡片/列表切换；窗口宽度 `520` 以下（或当前允许的最小窗口）切换列数/视图 | 书籍数量、行模型/列数、路由状态、无错误日志；记录窗口尺寸并保存可选截图 | 必跑 |
| `search-switch` | 启动本地 HTTP 夹具服务，使用测试书源执行搜索/换源/暂停/继续/停止；记录搜索首结果/换源轮次耗时（配合 `-Perf`）；截图核对搜索页 `ListView` 固定 78px 行高与行距变化 | 会话状态计数、结果/失败分类、超时/取消路径、无敏感数据泄露；记录 `metrics` | 必跑（仅本地夹具） |
| `import-source-cover` | 通过本地路径/本地 HTTP 导入测试书源与封面 | 导入结果、缓存文件/元数据、`xy-doctor cache/sources` 计数 | 必跑 |
| `webview2` | 启动本地 HTML 页面，检查 browser-assist/WebView2 加载与 JS 结果回传 | sidecar 版本、页面结果标记、进程退出码；Runtime 缺失记 SKIP 并说明 | 可选（环境缺失不阻断） |
| `low-memory` | 设置 `XINGYUE_LOW_MEMORY=1` 重跑启动/核心页面 | 低配档日志/报告字段、无崩溃、核心状态可用；仅冒烟，不替代长窗口压力测试 | 必跑 |
| `external-smoke` | 使用 `-ExternalCorpusDir` 指定的本地真实书源 corpus（不打包进测试包）执行少量搜索/详情/正文/WebView2 真实站点冒烟 | 按失败类别记录结果与日志；不因站点/网络失败误判本地功能 | 可选（需自备 corpus 与网络） |
| `external-stress` | 使用 `-ExternalCorpusDir`、`-DurationSeconds`、`-Concurrency` 执行低配/长窗口压测，采集会话计数、超时/取消、耗时样本与日志 | 产出可复核证据；不自动宣称阈值达标，阈值冻结由对应计划评审 | 可选（显式触发） |

`all` 顺序执行上述除 `external-*` 外的默认场景（`webview2` 缺失记 `skip`）；每个场景使用独立数据目录与独立报告子目录，失败后继续执行其余场景以一次性收集完整结果（`startup` 失败时可后续场景标记 `blocked`）。

### 3.4 应用自测入口（仅测试开关）

为减少点击，建议在桌面壳增加仅在显式参数下启用的入口：

```text
xingyue-reader-desktop.exe --self-test <scenario> --report-dir <dir> [--data-dir <dir>]
```

约定：

- 未传 `--self-test` 时正常启动行为不变；不新增 Slint 公共属性、不改 Route/Overlay。
- 参数解析和报告写入放在组合根/壳层测试驱动中；`bindings` 不直接做文件 I/O，遵守 `ARCH-BINDER-001`。
- 自测驱动优先调用现有 Host/Feature/Binder 能力，不复制业务逻辑；页面切换使用现有 `navigate`/`sync_route_projection` 等入口，必要时只在 `shell` 增加 `pub(crate)` 测试驱动函数。
- 自测模式下启动错误、场景失败、超时返回非 0 退出码；正常模式维持现有行为。
- 每个场景输出 `report.json`，并写标准日志检查点；自测结束前必须显式等待/刷新日志队列或由报告写入保证结果落盘。

**WP2 实施补充约定（2027-01-01 核对时发现原文缺口，随实施补齐）：**

- 命令行扩展可选 `--perf`：计划 §3.9 要求默认 `performance=false`、显式 `-Perf` 才采样，但 §3.4 原 CLI 未给应用传参入口；WP2 增加可选 `--perf`，仅由脚本 `-Perf` 传入，采样真实步骤耗时并写入 `metrics`。
- 退出码固定：`0` 通过（含 `skip` 场景）；`1` 启动/场景失败、超时或报告写入失败；`2` 自测参数错误（未知场景、缺少 `--report-dir` 等）。`all` 由脚本逐场景调度，应用进程只接受单个场景；`webview2`、`external-*` 在 WP2 尚未实现时由脚本明确记 `skip`/`unsupported`，不伪造通过。
- 平台字段来源：`commit` 由 `apps/reader-desktop/build.rs` 构建期注入（git 不可用时为 `unknown`）；`scale_percent` 取 `xy_reader_platform::primary_work_area().scale_factor`（无图形环境为 `null`）；`webview2_runtime` 取平台 `webview2_runtime_available()`（`present|missing`）；`windows_version` 由脚本经环境变量 `XINGYUE_TEST_WINDOWS_VERSION` 传入，缺失时为 `unknown`。
- WP2 场景边界（避免与 WP3 夹具/截图矛盾；WP2 本地仅完成编译检查与平台层单测，六场景真机运行与 `-Perf` 采样结果已由 2027-01-02 Windows 10 真机复验通过，见 `XY-IMPL-106 §6.6`）：`search-switch` 只验证无在线书源时搜索收敛与换源候选空态，`search_first_result`/`switch_round` 在 `-Perf` 下写 `null`/N/A 说明，真实本地 HTTP 夹具搜索/换源留 WP3；`discover-shelf` 用真实 Binder 列数函数校验 `520` 与宽屏断点，真实窗口缩放/截图留 WP3；`import-source-cover` 验证书源 JSON 导入与本地 1×1 PNG 封面缓存登记/概览，网络封面夹具留 WP3；`webview2` 由脚本占位 `skip`，本地页面夹具留 WP3。
- 日志落盘：`xy-reader-platform::logging` 新增显式 `flush_global(timeout)`（有界队列计数等待），桌面 `composition::logging::flush()` 在自测报告写入前调用，最多等待 1 秒。

**WP3 实施补充约定（2027-01-02 实施，并已由 `build-win-wp3-20270102b` 真机默认链路复验；未验项与偏差见 §4、§8 与 `XY-IMPL-106 §7.4–§7.6`）：**

- 本地 HTTP 夹具由 `tools/windows-real-test/scripts/fixture-server.ps1` 提供（Windows PowerShell 5.1 兼容、UTF-8 BOM），使用 `System.Net.Sockets.TcpListener` 仅监听 `127.0.0.1:0` 由系统分配随机端口，端口写入报告 `fixture_port` 与 `report/fixture.txt`；不依赖 Python/Node/管理员权限。脚本启动后经 `WebClient` 拉取 `/health`、测试书源、暂停源、封面与字体夹具，下载失败或超时按 `fixture_*` 分类失败；测试结束在 `finally` 停止并清理服务进程。
- `search-switch`：导入单源 `fixture-source.json` 后设置直连代理（`ProxyMode::Direct`），经本地 `/search` 采集首条结果到达耗时 `search_first_result`；`ensure_sample_book` 后用 `shelf_book_switch_candidates`/`shelf_book_switch_to` 验证候选与确认换源并采集 `switch_round`；随后导入 33 个慢源（每次请求 `/pause-search` 延迟 180ms，加正常源共 34 源），启动会话 40ms 后暂停等待 `Paused`、`continue_search` 等待 `Completed` 且结果非空，再启动新会话 40ms 后 `stop_search` 验证 `Stopped` 且 `continue_search` 返回 `None`。`-Perf` 下应用每次输出单样本，脚本按预热+多次采样汇总 `samples/P50/P95`；不宣称性能阈值达标。
- `import-source-cover`：导入夹具书源后由应用网络层实际 HTTP GET `XINGYUE_TEST_FIXTURE_BASE_URL/cover.png`（`NetClient`/`NetHttpFetcher`，5s 超时、2MB 上限），校验 PNG 魔数，写入 `cache_dir/covers/selftest-cover.png` 并登记图片缓存、校验 `cache_overview` 的 Image 条目。
- `webview2`：Runtime 缺失直接记 `skip`（`webview2_runtime_missing`）；存在时定位 `XINGYUE_TEST_PACK_ROOT/browser-assist/browser-assist.exe`，先 `--version` 校验前缀 `browser-assist `，再用 sidecar 加载本地 `/webview2/index.html`（等 3000ms），断言 JS 回传 `document.body.getAttribute('data-fixture') == XINGYUE_WEBVIEW2_OK`；成功记录单样本指标 `webview_js_roundtrip`。本地页只证明 sidecar/JS 桥，不替代真实站点兼容性。
- `external-smoke`/`external-stress`：仅显式指定 `-ExternalCorpusDir` 运行，目录不存在/参数越界（`DurationSeconds` 1..3600、`Concurrency` 1..64）退出码 `2`；脚本在报告中脱敏 corpus 为 `<external-corpus>`，不打包/不提交真实 corpus。应用最多递归扫描 64 个 `.json`（深度 2、单文件 ≤64MB），`external-smoke` 最多导入 3 个源并执行搜索/详情/加入书架/正文/真实站点 WebView2，站点/网络失败记 `skip` 步骤与分类，不阻断本地验收；`external-stress` 按 `Concurrency` 上限导入源（默认 4）、默认持续 30s、最多 5000 轮、保留最多 500 条 `external_search_round` 样本，另验证启动搜索后立即停止的取消路径；`Concurrency` 当前仅限制导入源数量，单轮搜索仍由现有引擎按每 host 并发限制展开，**未实现多客户端并发会话压测**，不宣称无死锁/吞吐阈值达标。
- 截图与基线：默认（非 `external-*`、未传 `-NoScreenshots`）在存在可执行图形桌面时，通过 `startup` 自测的可见主窗口（`XINGYUE_TEST_WINDOW_HOLD_MS=4500`）按隔离数据目录预写 `window-state.conf` 路由，采集 `shelf`/`discover`/`search` 页面壳候选图（`all` 采集三页，`startup`/`discover-shelf`/`search-switch` 采集对应页；其余场景记 `skip: scenario_not_in_screenshot_matrix`）。每页尝试默认尺寸、`1050×660`、`720×520`、`520×480`；脚本对 `520×480` 在无法达到目标尺寸时记 `skip: min_window_clamped` 并记录实际尺寸，不伪造截图（2027-01-02 真机复核：修复 DPI 感知后，125% 缩放下经 `MoveWindow` 实际采集到 `520×480` 客户区、三页均 `pass`，未触发 clamp；该尺寸低于 `app.slint` 声明的 `min-width: 720px`，已作为口径偏差在 §8 与 `XY-IMPL-106 §7.4/§7.5` 登记待评审）。无法取得窗口/最小化/尺寸未达/截图失败均记 `skip`。`reader` 页当前无窗口驱动，记 `skip: reader_window_driver_pending`；搜索页 `ListView` 固定 78px 行高的自动断言与专属截图**未实现**，现有搜索页截图仅覆盖页面壳，留待后续补充。候选图写 `report/screenshots/manifest.json` 并记录 `window_size`、`theme`、`font_scale`、`scale_percent`；`baseline/manifest.json` 默认 `state=pending`，比较结果记 `baseline_pending`，人工确认基线并置 `state=active` 且登记 `screenshots[].file`（相对 `baseline/screenshots/`）后按 `thresholds.pixel_diff_ratio`/`channel_delta` 比较，超阈值输出 `diff` 图与 `screenshots/diff-list.json`，仅记 `skip` 步骤（`pixel_diff_exceeds_threshold`）与人工确认项，不误报产品失败。
- 报告补充：顶层新增 `fixture_port`（本地夹具启用时）、`external_parameters`（corpus 脱敏、duration_seconds、concurrency）、`screenshots`（baseline_state/candidate_count/comparison_count/diff_count/manifest/diff_list）；`artifacts` 收录 fixture.txt、截图清单、候选图与差异图；`manual_items` 增加真实外网登录/验证码确认。`webview2` 等 `skip` 场景不再使整体失败；全部场景 `skip` 时整体 `skip`（退出码 0），有通过且其余为通过/跳过时整体 `pass`。

### 3.5 日志与报告格式

**日志检查点**（写入现有 `logs/xingyue.log`，保持单行、可 grep）：

```text
[test] scenario=startup step=process_ready result=pass duration_ms=...
[test] scenario=reader step=turn_page result=fail error=...
```

约束：

- 字段固定包含 `scenario`、`step`、`result`、`duration_ms`；失败可带 `error` 类别，不写敏感正文；
- 场景开始/结束写明确标记，脚本以标记和 `report.json` 为准，不解析自然语言句子；
- `report.json` 作为主结果，日志作为诊断补充；两者不一致时脚本标记失败并归档双方。

**`report.json` 最小字段**：

```json
{
  "schema_version": 1,
  "run_id": "...",
  "app_version": "...",
  "commit": "...",
  "scenario": "startup",
  "windows_version": "...",
  "arch": "x86_64",
  "scale_percent": 100,
  "webview2_runtime": "present|missing",
  "started_at": "...",
  "duration_ms": 0,
  "result": "pass|fail|skip",
  "repeat": 1,
  "performance": false,
  "steps": [
    { "name": "...", "result": "pass|fail|skip", "duration_ms": 0, "error": null }
  ],
  "metrics": [
    { "name": "startup_to_window", "unit": "ms", "samples": [0], "p50": 0, "p95": 0, "note": "..." }
  ],
  "artifacts": ["logs/xingyue.log", "screenshots/xxx.png"],
  "manual_items": []
}
```

报告不得写入书源 URL、规则正文、代理凭据、cookie 或完整本地用户路径（可写相对数据目录名）。

### 3.6 截图与基线（WP3 引入）

- 固定截图窗口尺寸：默认宽屏（按现有窗口记忆逻辑）、`1050×660`、`720×520`、`520` 以下允许的最小窗口；场景可配置额外尺寸，截图记录 `window_size`、`theme`、`font_scale`。
- 首次建立基线由人工确认后放入 `baseline/screenshots/`；后续像素差异超过 `baseline/manifest.json` 阈值时输出 diff 图与差异清单，交人工确认。
- 无可执行图形桌面、窗口最小化、最小宽度限制无法达到目标尺寸或截图失败时，记录 `skip`/环境错误及原因，不误报产品失败。
- 高 DPI 125%/150% 作为人工确认项，列入脚本提示和 `manual_items`。

### 3.7 本地夹具服务

- 使用 PowerShell 内置 `System.Net.Sockets.TcpListener` 在 `127.0.0.1` 启动最小 HTTP 夹具服务，端口由系统分配并写入报告，不依赖 Python/Node、不要求管理员权限。
- 夹具服务提供：测试书源 JSON、搜索/详情/目录/正文响应、封面图片、字体/许可证文件、WebView2 本地 HTML/JS 页面。
- 真实外网书源验证不作为默认必跑项；`external-smoke`/`external-stress` 需显式指定 `-ExternalCorpusDir`，真实 corpus 仅使用用户本地目录，不提交仓库、不打进测试包。
- `external-smoke` 只做少量真实站点链路冒烟，`external-stress` 按指定时长/并发采集长窗口和低配证据；两者失败只记录分类和日志，不因站点失效阻断本地验收。
- WebView2 本地 HTML 只验证 sidecar/JS 桥；真实站点兼容性仍由 `external-smoke` 或人工项补证，不把本地页通过等同于真实书源全部兼容。

### 3.8 剩余任务覆盖矩阵

| 任务/来源 | 本计划覆盖方式 | 关闭方式与剩余归属 |
|---|---|---|
| `XY-PLAN-030/032` P6-03 真机交互 | `search-switch`、`low-memory`、日志/报告/截图 | 可关闭真机交互与本地夹具冒烟；真实外网体验由 `external-*` 或人工证据补充 |
| `XY-PLAN-030/032` P6-02 真实外网/低配/长窗口 | `low-memory` 冒烟；`external-smoke`/`external-stress` 显式可选，使用用户本地 corpus | 产出证据但不自动宣称达标；阈值冻结仍由 `XY-PLAN-030/032` 评审 |
| `XY-PLAN-030/032` P6-06 基准 P50/P95 | `-Perf -Repeat N` 采集场景/步骤耗时并计算 P50/P95 | 覆盖 UI/操作侧指标；引擎微基准仍由现有基准工具/原计划证据补齐 |
| `XY-PLAN-032` P6-04 同步桥/DB/启动线程 | 不覆盖（代码/线程治理） | 继续由 `XY-PLAN-032` 跟踪 |
| `XY-PLAN-032` P6-05 JS `java.ajax` Check gate | 不覆盖（功能/门禁实现） | 继续由 `XY-PLAN-032` 跟踪 |
| `XY-PLAN-033` WebView2/真实书源 | `webview2` 本地 HTML/JS；真实站点用可选 `external-smoke` 或人工 | 本地桥可自动关闭；真实书源兼容性需外部/人工证据，不能由本地页替代 |
| `XY-PLAN-034` 阅读页/页面改版 | `reader` 覆盖 `font-scale > 1.0`、`720×520`、滚动模式、隐藏页眉页脚恢复；截图基线 | 自动断言与截图可关闭可自动部分；高 DPI/字体观感为人工项 |
| `XY-PLAN-035/036` 虚拟化、搜索行高、性能阈值 | `discover-shelf`/`search-switch` 覆盖 520 以下窗口与搜索 `ListView` 行高截图；`-Perf` 采集指标 | 可自动验收主要交互与截图；性能阈值需真机实测证据评审后冻结 |
| 最新 Windows 包重建 | WP1/WP4 触发 `build-win-*`，记录 tag、commit、`VERSION.txt`、`SHA256.txt` | 可关闭打包交付；真机运行结果由 WP4 证据归档 |
| 文件行数告警、UI 规模告警、编译警告 | 不覆盖 | 独立技术债，后续单独立项或维护批次处理 |

### 3.9 性能与压力指标采集

- 默认不采样性能（`performance=false`）；显式 `-Perf` 开启，`-Repeat N` 默认 `5`（1 次预热 + N 次采样，由脚本或自测运行器重复执行并汇总）；样本带场景、窗口尺寸、主题、font-scale、是否首启和系统缩放，避免跨环境直接比较。
- 优先采集可复核指标：`startup_to_window`、`reader_page_turn`、`reader_theme_apply`、`discover_load`、`shelf_projection`、`search_first_result`、`switch_round`、`webview_js_roundtrip`；单位默认 ms，输出 `samples`、`p50`、`p95` 和 `note`。
- 指标来源优先复用现有日志/投影耗时检查点，缺失埋点的项记 `null`/`N/A` 并在 `note` 说明，不伪造数字；`XY-PLAN-030/032` 的引擎压测和阈值冻结不由本计划替代。
- `external-stress` 单独运行，参数包含 corpus 目录、持续时长、并发/窗口设置；断言无崩溃/死锁、计数一致、取消/超时路径生效并归档日志/报告；阈值达标结论留给对应计划评审。
- 外部场景的报告不得包含书源 URL、规则正文或完整用户路径；只保留失败类别、计数、耗时与脱敏路径。

---

## 4. 工作包与实施顺序

| 步骤 | 工作包 | 内容 | 完成标志 |
|---|---|---|---|
| 1 | WP0 文档 | 建立本计划并登记索引；明确测试包结构、场景、报告字段和文档更新边界 | 本计划落盘、`doc_gate` 通过 |
| 2 | WP1 最小测试包与脚本 | Windows 工作流加入 `xy-doctor.exe` 与测试脚本/夹具打包；脚本用现有环境变量启动/关闭应用、收集日志、运行 `xy-doctor`、打 zip；不引入应用自测参数 | 干净 Windows 真机运行一次，生成完整报告 zip |
| 3 | WP2 应用自测入口（**已完成**，真机复验通过） | 增加 `--self-test`/`--report-dir` 测试入口、报告 JSON、检查点日志、失败退出码、单实例/数据目录保护；加入 `metrics` 计时点；覆盖 startup/reader/discover-shelf/search-switch/import-source-cover/low-memory | 各场景可无人值守运行，重复两次结果稳定；`-Perf` 可产出样本与 P50/P95（2027-01-02 已满足） |
| 4 | WP3 夹具与截图（**真机默认链路通过，未验项保留**） | PowerShell 本地 HTTP 夹具服务、WebView2 本地页面、截图与基线/差异清单、`external-smoke`/`external-stress` 参数与报告（可选）；`webview2` 缺失时 SKIP | 本地夹具场景不依赖外网；截图差异可复核；外部场景可用用户 corpus 显式运行（2027-01-02 已满足默认 `all`/本地夹具/WebView2/12 张截图候选真机通过并归档；`-Perf`/`external-*`/基线确认/reader 截图/搜索 78px 行高断言/多客户端并发及 520×480 口径偏差保留，见 `XY-IMPL-106 §7.4–§7.6`） |
| 5 | WP4 收口 | 触发最新 `build-win-*` 构建并记录 tag/commit/`VERSION.txt`/`SHA256.txt`；真机跑 `-Scenario all` 与 `-Perf`（有网络/corpus 时补 `external-*`）；按覆盖矩阵标注 closed/partial/manual/not-covered；补 `XY-IMPL-106`、更新 `XY-RUNBOOK-001`/`XY-ENG-002`（如改 CI）、总索引；计划归档登记 | 最新包与真机证据齐全、未验项/剩余归属如实登记、CI 通过 |

执行顺序固定为 WP0 → WP1 → WP2 → WP3 → WP4；WP1 可先独立验证“下载测试包→双击脚本→上传 zip”流程，再进入 WP2。

---

## 5. CI 与产物改动边界

1. `.github/workflows/windows-build.yml`：
   - 增加 `cargo build -p xy-doctor --release --locked`；
   - 将 `xy-doctor.exe`、`tools/windows-real-test/` 下脚本/夹具/说明、现有桌面与 browser-assist 产物组装为 `xingyue-windows-test-pack-<tag>.zip`；
   - 上传新 artifact，并加入 `windows-build-latest` prerelease 资产（保留现有单文件资产）；
   - 不在托管 Windows runner 上依赖交互式 GUI 执行完整场景，只构建产物与打包；可选执行纯脚本自检。
2. 不新增 Rust crate、Cargo 依赖或 Python 运行时依赖；新增脚本/文档放在 `tools/windows-real-test/`，不改变 11 crate + 壳层依赖矩阵。
3. 若 Windows 工作流步骤变化，先完成打包并在真机验证，再按 `XY-ENG-002` 同步 CI 规范说明。

---

## 6. 文档与验证计划

### 6.1 本次 WP0 只改文档

- 新增并补强本计划 `docs/plan/XY-PLAN-038_Windows真机测试自动化与一键测试包方案_v1.0.md`（含覆盖矩阵、性能/压力指标、外部冒烟与具体界面验收项）；
- 更新 `00-项目文档总索引.md`：加入本计划入口，并同步 `XY-IMPL-105` 的 CI 已通过事实；
- 不修改 `XY-SPEC-003`、`XY-DESIGN-*`、`XY-ARCH-*`、`XY-ENG-001/002`、`XY-RUNBOOK-001`、历史实现记录或归档正文。

### 6.2 实施阶段需同步的文档

| 时点 | 文档 | 动作 |
|---|---|---|
| WP1/WP2/WP3 完成 | `docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.4.md` | 增加“Windows 真机一键测试”章节：测试包内容、运行命令、报告位置、失败处理、`xy-doctor`/日志/性能与外部场景说明（WP1 已完成 §10 初版，WP2/WP3 后继续补全） |
| Windows 工作流改动完成 | `docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v2.2.md` | 已同步 §1.1 Windows 按需构建工作流与测试包构建/上传职责（2027-01-01） |
| 实现完成 | `docs/engineering/XY-IMPL-106_..._v1.0.md` | 记录 commit、脚本/代码改动、命令结果、真机构建号/版本、证据路径、覆盖矩阵关闭状态与未验项 |
| WP4 真机结果完成 | `XY-PLAN-030/032/033/034/035/036` | 依据证据关闭或保留各自未验项并更新计划状态；不改历史 `XY-IMPL-*` 正文 |
| 全部完成 | `00-项目文档总索引.md`、`docs/archive/README.md` | 替换计划入口为 `XY-IMPL-106` 摘要；归档本计划并登记 |
| 若自测入口改变公开契约 | `XY-SPEC-003` / `XY-ADR-0000` | 停止并先评估升版；默认方案不改变公开契约，不新增 ADR |

### 6.3 验证命令

**本次 WP0（仅文档）**：

```bash
python3 tools/doc_gate.py
git diff --check
```

**实施阶段（按 WP 补齐）**：

```bash
cargo fmt --all -- --check
cd apps/reader-desktop && cargo fmt -- --check && cargo check --tests --locked
cargo test -p xy-reader-platform --locked
cd apps/reader-desktop && cargo check --locked
python3 tools/engine_gate.py
python3 tools/ui_gate.py
python3 tools/doc_gate.py
```

Windows 真机证据目录建议 `docs/test/evidence/windows-real-test-20270101/`（或实际测试日期），归档 `report-*.zip` 解压后的 `report.json`、`summary.txt`、日志采样、`xy-doctor` 输出和少量关键截图；不归档含个人路径/cookie 的原始文件。

---

## 7. 验收标准

1. 全新目录解压测试包后，仅双击 `run-win-test.cmd` 即可完成默认场景并生成报告 zip；无需管理员权限、Python、Node 或修改系统设置。
2. 测试过程不读写默认 `%APPDATA%\XingYueReader`；每个场景使用独立 `XINGYUE_DATA_DIR`，重复运行结果可比较。
3. `report.json` 含场景结果、步骤、耗时、失败类别、版本/commit/OS/缩放/WebView2 状态；日志含固定 `[test]` 检查点；`xy-doctor` 输出一并归档。
4. 至少覆盖 `startup`、`reader`、`discover-shelf`、`search-switch`、`import-source-cover`、`low-memory`；`webview2` 在 Runtime 缺失时明确 `skip`；`external-smoke`/`external-stress` 不进入默认 `all`，显式运行时可生成脱敏报告。
5. 正常不传 `--self-test` 启动、UI 布局、Route/Overlay、回调签名和现有测试不受影响；`engine_gate`/`ui_gate`/`doc_gate` 无新增错误。
6. 失败可定位到场景/步骤/错误类别；日志和报告不泄露书源 URL、规则正文、凭据或完整用户路径。
7. 人工项仅保留高 DPI、字体观感、真实外网登录/验证码和差异截图确认，且在报告中列为 `manual_items`。
8. `-Perf` 能输出带样本数、P50/P95 的 `metrics`；缺失埋点标记 `null`/`N/A` 并说明，不伪造数字；不自行冻结性能阈值。
9. WP4 按 §3.8 覆盖矩阵记录每项为 closed/partial/manual/not-covered，并明确 P6-04、P6-05 与技术债仍未由本计划关闭。

---

## 8. 风险与对策

| 风险 | 对策 |
|---|---|
| 单实例保护导致测试启动被已有实例挡住 | 脚本先检测运行中的桌面进程并提示关闭；场景使用独立数据目录；不擅自结束非本次进程 |
| 有界日志线程在快速退出时未写完检查点 | 自测模式写独立 `report.json` 并在退出前显式刷新/等待；脚本以 report 为主、日志为辅，发现不一致标失败 |
| 普通启动失败当前返回 0 | 不依赖普通模式退出码；WP2 自测模式明确返回非 0，启动失败写报告 |
| PowerShell 执行策略/杀软拦截 | 使用 `-ExecutionPolicy Bypass` 的 `cmd` 包装；不下载远程脚本；测试包附 SHA-256 与说明 |
| WebView2 Runtime 未安装或 sidecar 启动失败 | `webview2` 场景标记 SKIP/环境分类，不阻断其他场景；日志保留确切错误 |
| 截图受 DPI、窗口遮挡、主题影响 | 固定窗口尺寸与主题，记录缩放/主题到报告；差异图人工确认；无法截图时记 SKIP |
| 本地夹具服务端口冲突或权限问题 | 使用 `TcpListener` 绑定 `127.0.0.1:0` 取临时端口并写入报告；无需管理员权限 |
| 测试入口污染生产代码 | 仅显式 `--self-test` 启用；I/O 放 composition/测试报告模块，`bindings` 不直接读写文件，遵守 `ARCH-BINDER-001` |
| 打包体积/构建时间增加 | 测试包只在 Windows 工作流额外构建 `xy-doctor` 并压缩脚本/夹具，不改变业务产物和依赖矩阵 |
| 性能样本受真机负载、首启缓存影响 | 预热 + 多次采样，报告记录样本数、窗口/主题/缩放/是否首启；不达标只记录证据，不宣称阈值达标 |
| 外部站点/网络不稳定或含隐私数据 | `external-*` 不进入默认 `all`；使用用户自备 corpus，报告脱敏；站点失败按类别记录，不阻断本地验收 |
| 最小窗口宽度限制导致 520 以下场景无法构造 | 记录实际限制和 `skip` 原因，不伪造截图；留待有该尺寸能力的真机/环境复验。2027-01-02 真机 125% 下程序化 `MoveWindow` 实际采到 520×480 客户区（低于 `app.slint` 的 `min-width: 720px`），需评审保留为窄屏覆盖或按最小宽度跳过，不据此宣称正式支持该窗口尺寸 |

---

## 9. 本计划默认决策与待确认项

默认按以下方案推进，若无异议实施时直接采用：

1. 测试包脚本使用 `.cmd` 包装 PowerShell，不依赖 Python/Node；本地 HTTP 夹具用 PowerShell `TcpListener`。
2. 自测入口使用 `--self-test <scenario> --report-dir <dir>`，默认不改变正常启动；低配档通过 `XINGYUE_LOW_MEMORY=1` 设置。
3. `xy-doctor.exe` 纳入 Windows 测试包；保留现有单文件产物和 release 资产。
4. 截图基线先建目录与 manifest，不把未经确认的截图当基线；视觉差异只输出差异清单/人工确认。
5. 本计划只新增 L3 计划和索引更新；实施完成后更新 runbook/实现记录，不新建 ADR/规范，除非测试入口引入公开契约变化。
6. 性能采集默认关闭，`-Perf` 开启；默认 1 次预热 + 5 次采样；缺失埋点标记 `N/A`，不伪造指标，不自行设定或冻结性能阈值。
7. `external-smoke`/`external-stress` 不在默认 `all` 中，真实 corpus 由用户通过 `-ExternalCorpusDir` 指定，不提交仓库、不打进测试包。
8. 本计划不关闭 P6-04、P6-05 与文件规模/警告技术债；WP4 按覆盖矩阵记录剩余归属。

---

## 10. 变更记录

| 日期 | 说明 |
|---|---|
| 2027-01-01 | 新建 `XY-PLAN-038 v1.0`：基于当前日志、`xy-doctor`、环境变量、Windows 工作流和待验清单，规划一键测试包、应用自测入口、本地夹具、截图基线与文档收口；本次仅建立文档，未改代码/脚本/CI。 |
| 2027-01-01 | 补强 `XY-PLAN-038 v1.0`：新增 §3.8 剩余任务覆盖矩阵、§3.9 性能/压力指标与外部冒烟设计，补充具体界面验收项、`metrics` 报告字段、WP4 最新 Windows 构建步骤及 P6-04/P6-05/技术债范围边界；仍仅修改文档。 |
| 2027-01-01 | 实施 WP1 并落盘：新增 `tools/windows-real-test/`（`run-win-test.cmd`、`scripts/run-win-test.ps1`、README、夹具与基线占位），Windows 工作流增加 `xy-doctor` release 构建、测试包 zip/SHA256/artifact/prerelease 资产；脚本仅支持 startup 最小闭环，未改应用代码；提交 `308a285`；随后修复测试包 zip 根目录与性能默认采样（`eeac9d3`），标签 `build-win-wp1-20270101b` 的 Windows 构建 `53147163862` 成功并生成测试包；用户完成 Windows 10 真机 `startup` 测试并回传报告（13/13 步骤 PASS，退出码 0），证据归档 `docs/test/evidence/windows-real-test-20270101/`；同步 `XY-RUNBOOK-001 v0.4` 与 `XY-ENG-002 v2.2`；WP1 完成。 |
| 2027-01-01 | 实施 WP2 应用自测入口：桌面壳新增 `--self-test <scenario> --report-dir <dir> [--data-dir <dir>] [--perf]`（仅显式参数启用，不新增 Slint 属性/不改 Route/Overlay），组合根新增 `composition/self_test.rs`，覆盖 startup（真实窗口首帧就绪后写报告退出）、reader、discover-shelf、search-switch、import-source-cover、low-memory；报告 JSON 含计划最小字段，日志写固定 `[test]` 检查点并显式 flush；平台日志新增 `flush_global`，`build.rs` 注入 commit；Windows 脚本改为逐场景调用自测入口、独立数据目录与报告子目录、校验 report.json 与日志检查点一致性、`-Perf` 汇总样本与 P50/P95；原计划 CLI 无 `--perf`、退出码/平台字段来源、search-switch/discover-shelf/import-source-cover/webview2 与 WP3 夹具先后矛盾已在 §3.4 补充约定，`webview2` 在 WP2 脚本明确 `skip`。 |
| 2027-01-02 | WP2 真机复验完成：最新 Windows 构建 `build-win-wp2-20270101c`（提交 `ff7df9f`，运行 `53162259829`）成功；测试包 `xingyue-windows-test-pack-build-win-wp2-20270101c.zip` 校验通过；Windows 10 真机默认 `all`（报告 `004617`）与 `-Perf -Repeat 5`（报告 `004720`）均 PASS；`startup/reader/discover-shelf/search-switch/import-source-cover/low-memory` 通过，`webview2` 按设计 skip，`search_first_result`/`switch_round` 按设计 N/A；证据归档 `docs/test/evidence/windows-real-test-wp2-20270102/`；回写 `XY-IMPL-106 §6.5–§6.7`、`XY-RUNBOOK-001 §10.6` 与总索引；WP2 完成，进入 WP3。 |
| 2027-01-02 | 实施 WP3 本地夹具、WebView2 本地页、截图候选与 `external-*` 参数：新增 `composition/self_test/wp3.rs`、`scripts/fixture-server.ps1`、`fixtures/{sources,books,fonts,webview2}` 素材，脚本接入夹具启停、skip/pass 聚合、截图采集/基线比较与外部参数校验；补齐 §3.4 WP3 补充约定；记录实现缺口（`reader` 窗口驱动截图、搜索页 ListView 78px 自动断言、多客户端并发压测未实现，520×480 受最小宽度 720×520 限制记 skip）；本地 `cargo check --manifest-path apps/reader-desktop/Cargo.toml --locked` 通过（提交 `f1c4ae6`）；待 Windows 构建与真机复验。 |
| 2027-01-02 | WP3 真机默认链路复验通过：截图脚本提交 `361d81d` 修复可见窗口枚举、DPI 感知与每窗口缩放记录，标签 `build-win-wp3-20270102b` 的 `windows-build #24` 成功；Windows 10 125% 真机默认 `all` 报告 `report-0.1.0-20270102-142647.zip` PASS（26233 ms，7 场景全部通过，WebView2 本地页 `XINGYUE_WEBVIEW2_OK`，12 张截图候选全部 pass 且 `scale_percent=125`，`baseline_state=pending`）；证据归档 `docs/test/evidence/windows-real-test-wp3-20270102/`；回写 `XY-IMPL-106 §7.4–§7.6`、`XY-RUNBOOK-001 §10.7` 与总索引；登记未验项（`-Perf`、`external-*`、基线人工确认、reader 截图、搜索 ListView 78px、多客户端并发）及 520×480 低于声明最小宽度 720 的口径偏差，WP4 未实施。 |
| 2027-01-02 | `-Perf -Repeat 5` 首次回传失败（`report-0.1.0-20270102-145113.zip`，`search-switch` 5 样本 `report_log_result_mismatch`，真实步骤 `switch_candidates_empty`）：根因为脚本预热/样本复用同一数据目录导致 33 个慢源残留，且日志一致性匹配旧运行；修复脚本为预热/样本独立数据目录、按最后 `scenario_begin` 分段校验日志、仅通过样本计入指标、失败类别透出及 `xy-doctor` 前恢复隔离环境，见 `XY-IMPL-109`；失败报告归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-failed-20270102-145113/`；仍待新 Windows 构建包真机复验，不宣称 `-Perf` 通过。 |
| 2027-01-02 | `-Perf -Repeat 5` 修复后复验通过：标签 `build-win-wp3-20270102c` 的 `windows-build #25` 成功，测试包 `xingyue-windows-test-pack-build-win-wp3-20270102c.zip` 校验通过；Windows 10 真机 `-Scenario all -Perf -Repeat 5` 报告 `report-0.1.0-20270102-152234.zip` 为 `PASS`（64318 ms），7 个场景及 `sample_1..5` 全部通过，`search_first_result`/`switch_round`/`webview_js_roundtrip` 产出 5 个有效样本，`xy-doctor` 环境已恢复；证据归档 `docs/test/evidence/windows-real-test-wp3-20270102/perf-pass-20270102-152234/`；回写 `XY-IMPL-109`、`XY-IMPL-106 §7.5`、`XY-RUNBOOK-001 §10.7` 与总索引；仍保留 `external-*`/基线人工确认/reader 截图/搜索 78px 行高断言/多客户端并发未验项与 520×480 口径偏差，不宣称性能阈值达标，WP4 未实施。 |
| 2027-01-02 | WP4 收口完成并归档：以 `build-win-wp3-20270102c`（`windows-build #25`，tag/commit/`VERSION.txt`/`SHA256.txt`/外层 SHA-256 全部核对）作为最新代码承载构建（其后提交仅文档/归档/`doc_gate.py`，无应用/脚本/夹具变更，不重复构建）；按 §3.8 覆盖矩阵在 `XY-IMPL-106 §8` 逐项标注 `closed/partial/manual/not-covered`，登记 P6-03 本地夹具/真机交互 `closed`、P6-02 `partial`、P6-06 UI/操作侧 `partial`、P6-04/P6-05 `not-covered`、`XY-PLAN-033` 本地 WebView2 `partial`、`XY-PLAN-034`/`XY-PLAN-035/036` 自动部分 `partial`、最新包重建 `closed`、技术债 `not-covered`；更新 `XY-PLAN-030/032/033/034/035/036`、`XY-RUNBOOK-001 §10.7`、总索引与 `docs/archive/README.md`，计划归档至 `docs/archive/plan/`；保留真实外网/reader 截图与 720×520 口径/隐藏页眉页脚恢复自动断言、搜索 78px 行高与专属截图、可见窗口卡片/列表切换、多客户端并发、截图基线/高 DPI/字体人工项、520×480 口径偏差、性能阈值未冻结及技术债，不宣称全部验收项通过。 |
