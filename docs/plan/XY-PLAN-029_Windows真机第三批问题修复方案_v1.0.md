# XY-PLAN-029：Windows 真机第三批问题（WIN-017～WIN-025）修复方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-029 |
| 日期 | 2026-12-30 |
| 基线 | 分支 `task/remove-legacy-text-engine-20261230`，提交 `10dfb21`（`build-win-002`） |
| 输入 | 用户基于 Windows `build-win-002` 的新一批真机反馈、711 条 `reader-book-sources-20261230-195109.json` 书源样本及现有截图 |
| 范围 | WIN-017 书源解析失败；WIN-018 WebView 组件不起作用；WIN-019 发现/搜索 UI 卡顿；WIN-020 发现页分类区单行多胶囊+右侧展开面板（自适应行高、最多 5～6 行后滚动、默认第一排第一个）；WIN-021 发现书单每页 20 本；WIN-022 发现页书源卡片文字；WIN-023 订阅页重复标题；WIN-024 搜索页布局与搜索过慢；WIN-025 发现页右上菜单仅保留三点图标 |
| 状态 | 已实施（2026-12-30）·待 `build-win-003` Windows 构建与真机复核 |

## 1. 目标与约束

按 `XY-ARCH-005/007/008/009/011/012/013`、`XY-DESIGN-005/006`、`XY-SPEC-003/004/006`、`XY-PLAN-016/021/023/028` 与 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 修复本批真机反馈；不新增依赖（`xy-reader-platform` 复用已有 `zip` 解包组件包）、不改 schema v11、不改数据库迁移、不恢复旧引擎/旧架构；业务规则不写入 `.slint`；长耗时操作全部后台化并按 `RequestGenerations` 代次丢弃过期结果。

## 2. 根因与逐项修复方案

### WIN-017 书源解析不出来（711 条样本）

- **根因**：`xy-reader-rule` 对 Legado 常用 CSS 索引伪类（`:eq/:gt/:lt/:first/:last`）、`:containsOwn`/`:matchesWholeOwnText` 未支持；裸 JS 语句被当 CSS 报错；`||` 备用链不允许“CSS 规则 + JS 兜底”混用。样本中 199 条 `css_invalid`、31 条 `connector_disallows_js_regex`、23 条 `unsupported_field`、27 条 `xpath_unsupported` 等导致源被判定不可用。
- **修复**：`exec/css.rs` 支持上述索引伪类与别名；`ir/compile/compile_parts.rs` 将裸 JS 识别为 JS 表达式；`ir/compile/connectors.rs` 允许 `||` 中非 JS 规则与 JS 兜底混用（继续拒绝正则及 `&&`/`%%` 混用 JS）。Search 阶段可编译 711 条中的 685 条；其余为 JSON 本身不支持字段/连接器限制，按真实失败记录、不伪造成功。

### WIN-018 WebView 组件不起作用

- **根因**：发布包为 zip（`browser-assist.exe`+`WebView2Loader.dll`），原安装逻辑只复制单个 exe 并要求同目录 DLL；WebView2 求解后的 `cf_clearance` Cookie 与 UA 未在未开启 cookieJar 时重放，且 NET 默认 UA 与 WebView2 UA 不一致导致挑战继续失败。
- **修复**：`xy-reader-platform::browser::assist` 新增 `install_component_bundle`，支持直接选择官方 zip 解压安装到组件目录；桌面文件选择器接受 zip/exe；`ChallengePage`/sidecar 输出新增 `user_agent`；`NetClient` 记录求解 origin 的 UA，求解成功后重放及同域后续请求发送求解 Cookie 并覆盖 UA（即使未开 cookieJar）；`windows_host.rs` 读取 `navigator.userAgent` 写入输出。跨平台协议与 Linux 单测覆盖，Windows 行为待 `build-win-003` 真机复核。

### WIN-019 UI 太卡顿

- **根因**：发现页 `select_source/select_category/refresh_source/refresh_books/load_more` 在 UI 主线程同步发起网络；左栏一次投影并渲染 436～599 条源；搜索引擎 `max_inflight_sources=4`、编译缓存 64 导致 711 源排队/反复编译。
- **修复**：发现页 `ExploreFeature` 新增 `repository()`、`begin_select_source/begin_toggle_source/finish_categories/begin_select_category/begin_refresh_books/begin_load_more_books/begin_refresh_source/finish_books` 后台流程；桌面 `bindings/explore.rs` 通过 `AsyncTasks::spawn` 在后台线程加载分类/书单，使用 `RequestGenerations::explore_categories/explore_books` 丢弃过期结果；发现源列表首屏 36 条，`load_more_entries()` 每次追加 36；桌面 `EngineConfig` 调至 32 在途源、32 请求/主机、编译缓存 1024、默认超时 15s。

### WIN-020 发现页分类区布局

- **修复**：`DiscoverPanels.slint` 分类栏改为固定单行 `Height 40` 的多胶囊（`DiscoverChip compact` 横向排布，超出裁切）+ 右侧展开按钮（`⌄`）；点击展开后悬浮面板按可用宽度估算列数、随分类行数向下增高，最多 5 行（`category-visible-rows = min(5, rows)`，行高 38px），超出后 `ScrollView` 滚动；面板用 `FlexboxLayout wrap` 成排排列；`finish_categories` 在未显式选择分类时自动选中第一排第一个分类并触发其书单加载。修复 `PaperIcon` 缺少 `▾` 映射导致图标成方框的问题（改用已支持的 `⌄`）。

### WIN-021 发现书单每页 20 本

- **根因**：`BOOK_PAGE_SIZE` 原为 2。
- **修复**：改为 `20`；后台按页加载并支持“加载更多”；`o_explore` 夹具测试按每页 20 本更新断言。

### WIN-022 发现页书源卡片文字

- **修复**：发现源列表过滤为 `is_text && exploreUrl` 非空的源，避免空入口/非文本源占位；`SourceCompactRow` 明确跟随布局宽度展示名称与“置顶/分组/类型”两行文本，避免被尾部操作区挤压；右栏书单网格卡继续显示书名、作者与类型；左栏条目数与“加载更多”提示由 `entries-total` 驱动。

### WIN-023 订阅页重复标题

- **修复**：`SubscriptionWorkspace.slint` 宽屏页头删除页内大标题“订阅”，只保留顶栏标题与右对齐“添加订阅”按钮。

### WIN-024 搜索页布局与搜索过慢

- **来源布局**：`app.slint` 对搜索路由隐藏 `AppTopBar`、`page-top=0`，由 `SearchPage.slint` 自带“返回 + 搜索标题 + 精确搜索/分组筛选”并按原型收敛；删除 idle/prompt/ready 时的大块空态面板，仅 empty/error/busy 显示结果区提示。
- **搜索速度**：`SearchBatchOptions` 新增 `overall_timeout_ms`，`search_batch_with_updates` 到总时限取消剩余源并刷新尾批、保留已收集结果；桌面 `NativeBookDiscovery` 两条搜索路径单源超时 `min(effective, 8s)`、总超时 `15s`，并沿用流式回调边搜边显示；引擎并发/缓存调大见 WIN-019。

### WIN-025 发现页右上菜单

- **修复**：`DiscoverPage.slint` 右上角由 `PaperButton(label="管理书源 ▾")` 改为单个三点图标 `PaperIconButton(glyph="⋯", description="更多", size=34)`；点击仍弹出既有菜单（“管理书源…”+分组）。

## 3. 文件级改动

- 规则：`crates/xy-reader-rule/src/exec/css.rs`、`ir/compile.rs`、`ir/compile/compile_parts.rs`、`ir/compile/connectors.rs`。
- 搜索/引擎：`crates/xy-reader-source/src/search_batch.rs`、examples/s7 与 `xy-reader-app` test_support；桌面 `composition/native_source/{mod.rs,discovery.rs}`。
- WebView：`crates/xy-reader-model/src/ports/challenge.rs`、`xy-reader-net/src/{challenge_solve.rs,client.rs}`、`xy-reader-platform/{Cargo.toml,src/browser/*}`、`apps/browser-assist/src/{protocol.rs,main.rs,windows_host.rs}`、桌面 `composition/browser_assist.rs`。
- 发现/应用层：`xy-reader-store/src/explore/repository.rs`、`xy-reader-app/src/features/explore/*`、`assemble.rs`、桌面 `async_tasks.rs`、`bindings/explore.rs`、`tests/o_explore.rs`。
- UI：`DiscoverPage.slint`、`DiscoverPanels.slint`、`explore_ui.slint`、`DiscoverRoute.slint`、`SearchPage.slint`、`SubscriptionWorkspace.slint`、`app.slint`。

## 4. 验证与真机复验

- 自动化：`cargo test -p xy-reader-rule`、`cargo check -p xy-reader-source --all-targets`、`cargo check -p xy-reader-net -p xy-reader-platform`、`cargo test -p xy-reader-app --test o_explore`、桌面 `cargo check --bins`（含 Slint 编译）、`browser-assist cargo check --all-targets`、`cargo fmt`、`git diff --check`。
- Windows：提交并推送 Gitee/GitHub 后打标签 `build-win-003` 触发 `windows-build`；下载 exe/组件 zip 真机复验：导入 711 条书源可搜索/发现；组件从 zip 安装后求解挑战并重试成功；发现页切换源/分类不卡 UI、默认选中第一分类、书单每页 20 本、分类单行+展开面板最多 5 行后滚动；左栏源卡显示名称/分组/类型、首屏 36 条可加载更多；订阅页只有一个“订阅”标题；发现页右上仅三点图标；搜索“遮天”边搜边显示且 15 秒内收敛。
- 每条真机结果回写 `XY-IMPL-086` 与 `01_issue_register.md`；未真机确认前保持“已实现·待复核”。
