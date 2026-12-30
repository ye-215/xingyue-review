# XY-IMPL-085：Windows 真机第二批问题修复与 WebView2 组件构建实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-085 |
| 日期 | 2026-12-30 |
| 关联方案 | [`XY-PLAN-028`](../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md) |
| 分支 | `task/remove-legacy-text-engine-20261230` |
| 基线提交 | `b45f56a docs: 新增 WIN-011～016 修复方案 XY-PLAN-028` |
| 状态 | 已实现·本地自动化验证通过·Windows GitHub 构建 #13（build-win-002）成功·待 Windows 真机复核 |

## 1. 用户口径确认与追加需求

- 确认方案待确认项 ①（管理书源菜单保留「管理书源…」+ 含「全部」分组）、②（首页错误大块直接删除）、④（书架单击聚焦、双击打开阅读、右键首项「打开」）。
- **否定第 ③ 项**（保留搜索页宽屏右侧详情双栏）：搜索页严格按最新整合原型单栏落地，删除搜索路由宽屏右侧 `BookDetailPage`/`EmptyPane` 双栏；点击结果进入 `Route::BookDetail` 详情页。保留原型一致的“搜索框无独立搜索按钮（Enter 触发）”与“搜索历史仅会话内存、不落库”。
- 追加 **WebView2 sidecar 组件构建与版本构建**：初始版本号 `0.1`（Cargo `0.1.0`）。

## 2. 已实施改动

### 2.1 WIN-011：PowerShell 文件/字体对话框隐藏控制台

- `crates/xy-reader-platform/src/files_dialogs.rs`：新增 `#[cfg(target_os = "windows")] pub(crate) fn windows_command(program: &str) -> Command`，设置 `CREATE_NO_WINDOW = 0x0800_0000`；`pick_files`/`pick_save_path`/`pick_directory` 改用该辅助。
- `crates/xy-reader-platform/src/fonts/picker.rs::windows_pick` 改用同一辅助；对话框参数/输出/取消语义不变。

### 2.2 WIN-012：发现页分组收进菜单、分类单行下拉悬浮面板

- `ui/components/DiscoverPanels.slint`：`DiscoverSourcesPanel` 删除分组 `FlexboxLayout`/属性/回调；`DiscoverDetailPane` 新增 `selected-category-title`，分类区改为 36px 单行选择器 + `▾` 按钮，根层悬浮面板约 134px 高（约三行、`ScrollView` 滚动），点分类关闭并调用 `open-category`；`FocusScope` 支持 Esc 关闭。
- `ui/pages/DiscoverPage.slint`：标题行右侧改为「管理书源 ▾」菜单按钮；根层 240×278px 菜单含「管理书源…」分隔线与分组列表（含「全部」，高亮当前组），点击外部/Esc 关闭。
- `ui/routes/DiscoverRoute.slint`：透传 `selected-category-title`。

### 2.3 WIN-013：四主页面顶栏与首页错误区

- `ui/components/AppTopBar.slint` 增加 `main-mode`：主模式隐藏「星阅 / 页面」面包屑，标题上移与「读」头像对齐；`ui/app.slint` 对书架(0)/订阅(5)/首页(8)/发现(13)路由启用。
- `BookshelfPage.slint`/`DiscoverPage.slint`/`SubscriptionSourcesPage.slint`/`HomePage.slint`：删除页内大标题；原右侧操作控件移至标题行下一行并右对齐；`HomePage.slint` 删除 `if root.error != ""` 大块错误横幅（诊断仍走维护页）。

### 2.4 WIN-014：搜索页按最新原型单栏对齐

- `ui/pages/SearchPage.slint` 重写：返回+「搜索」标题（无「发现 / 搜索」副标题）、精确搜索/分组筛选图标按钮、大搜索框（占位符、搜索图标、清空按钮，无独立搜索按钮，Enter 触发）、搜索历史 chips/清空历史、状态条、单栏结果/空态/错误/重试；
- `ui/page_ui.slint::SearchUi` 增加 `search-history/search-exact/search-group/search-groups` 与对应回调；`app.slint` 搜索路由删除宽屏右栏双栏改全宽单栏；
- 桌面 Binder 新增 `bindings/search_callbacks.rs` 并控制在 400 行门禁内；`bindings/search.rs` 负责投影/流式执行/过滤/历史/清空/详情跳转；`AppState` 增加 `search_all_results/search_history/search_exact/search_group/search_cancel`；
- 精确搜索为书名/作者 trim 后大小写无关全等；分组过滤按当前书源 `source_url -> group_names` 映射（无映射仅在「全部」显示）；历史去重前置最多 10 条、仅会话内存；点击结果始终 push 详情页。

### 2.5 WIN-015：多源流式搜索链路

- `xy-reader-model`：新增 `SearchProgressBatch`；`BookDiscoveryPort::search_books_streaming` 默认实现兼容旧桩（同步结果单批上报）。
- `xy-reader-source/src/sync.rs`：新增 `search_batch_streaming`，在 runtime 中驱动 `search_batch_with_updates` 并逐批同步回调，返回最终聚合结果。
- `xy-reader-app`：`SearchBooks::execute_streaming`、`SearchTask::run_streaming`、`SearchState::Streaming { items, completed_sources, total_sources }`、`prepare_search_streaming`、`apply_search_progress`（按 `detail_key` 去重、不提前清空结果）；最终批仍走 `apply_search_result` 收敛 Ready/Partial/Empty/Error。
- `apps/reader-desktop/src/composition/native_source/discovery.rs`：实现 `search_books_streaming`，映射 `SearchBatchUpdate` → `SearchProgressBatch` 并补齐 `source_name`。
- `apps/reader-desktop/src/async_tasks.rs`：新增 `spawn_emitting`，允许后台作业多次向 UI 结果队列投递回调；`bindings/search.rs` 按 `generations.search` 丢弃旧批，支持新搜索取消旧 `SourceCancel`，每批增量刷新结果/进度/详情键。
- 新增流式去重单测 1 项。

### 2.6 WIN-016：书架右键菜单、双击打开、首项「打开」

- `ui/pages/BookshelfPage.slint`：`ShelfBookCard` 删除 `ContextMenuArea`，新增 `focused`、`context-requested(index,x,y)`、`focus-requested`；左键单击选择/聚焦，双击打开阅读，右键在根层坐标钳制弹出纸墨菜单 204×236px，首项「打开」后依次查看详情/书籍信息/置顶取消置顶/删除（删除保留确认）；点击外部/Esc 关闭，`Timer` 聚焦菜单。

### 2.7 版本构建与 WebView2 组件构建（初始 0.1）

- 版本：根 `Cargo.toml [workspace.package] version = "0.1.0"`，内部 crate 同步；`apps/reader-desktop` 已 `0.1.0`；`apps/browser-assist` 升级 `0.1.0` 并支持 `--version` 输出 `browser-assist 0.1.0`；根/桌面/组件 `Cargo.lock` 仅更新版本条目，无新增第三方依赖。
- `.github/workflows/windows-build.yml`：桌面 release 后构建 `apps/browser-assist` release（`--locked`），校验组件版本以及桌面版本以 `0.1` 开头；定位 `apps/browser-assist/target/release/build/**/x64/WebView2Loader.dll`，与 `browser-assist.exe` 打包到 `dist-win/browser-assist/` 并生成 `xingyue-browser-assist-windows.zip`；生成 `VERSION.txt`（桌面/组件版本、commit、tag）与 `SHA256.txt`（桌面 exe、组件 exe、loader dll、组件 zip）；上传桌面与组件两个 artifact，并更新 `windows-build-latest` 预发布资产。
- 文档同步：`XY-PLAN-028`（状态、单栏口径、§9 追加记录）、`XY-ARCH-012 §2`（CREATE_NO_WINDOW）、`XY-ARCH-013 §5`（组件构建与版本 0.1）、`XY-DESIGN-005 §9`、`XY-DESIGN-006 §10`、`01_issue_register.md` WIN-011～016 状态、`00-项目文档总索引.md`。

## 3. 验证结果（如实）

| 检查 | 结果 |
|---|---|
| 根 `cargo fmt --all -- --check` | 通过 |
| 桌面 `cargo fmt --all -- --check` | 通过 |
| 组件 `cargo fmt --all -- --check` | 通过 |
| 根 `cargo check --workspace --all-targets --offline` | 0 warning / 0 error |
| 根 `cargo test --workspace --offline` | 539 passed / 104 测试目标 / 0 failed（基线 538 + 新增流式去重 1） |
| 桌面 `cargo check --manifest-path apps/reader-desktop/Cargo.toml --tests --offline` | 0 warning / 0 error（含 Slint UI 编译） |
| 组件 `cargo check --manifest-path apps/browser-assist/Cargo.toml --offline` | 0 warning / 0 error（Linux target；Windows WebView2 分支待 Windows runner 编译） |
| `python3 tools/engine_gate.py` | v1.6 errors=0 warnings=0 |
| `python3 tools/ui_gate.py` | `app.slint=746`，errors=0 warnings=0 |
| `git diff --check` | 通过 |
| 桌面完整 `cargo test` | 未运行：Linux 云主机内存约 3.9 GiB，历史链接阶段 OOM；不宣称通过 |
| Windows `windows-build` / 真机复验 | 未运行：Linux 环境无法构建/运行 Windows WebView2；需推送 `build-win-*` 标签后由 GitHub Windows runner 与真机验证 |

## 4. 未验证与后续

- 不宣称 Windows release 链接成功、不宣称 PE VERSIONINFO 已嵌入（版本由 Cargo package version、`--version`、`VERSION.txt` 体现；未新增 `winresource` 等离线不可用依赖）。
- 不宣称 WebView2 组件真机挑战提取、安装/卸载、退出回收已复核；待 Windows 构建产物下载后按 `XY-PLAN-028 §5` 验证并回写问题登记状态。
- 搜索分组映射依赖当前已加载书源列表；未加载/无分组映射的源仅在「全部」显示，后续若需要可再评估源列表预热。


## 5. 用户复核后的 WIN-013 顶栏微调（2026-12-30）

- 页面操作行上移至顶栏区域（`page-host` 顶部 64px→48px，覆盖书架/订阅/发现），位于「读」头像正下方且右对齐；订阅页操作行补右侧内边距以与头像右边距（宽屏 30px/紧凑 16px）对齐。
- 「读」头像下移 5px；`AppTopBar` 移至 `page-host` 之后绘制且主模式透明底，防止遮挡操作行；`app.slint` 750 行（仍有 `ui_gate` 上限余量）。
- 复验：`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml`、桌面 `cargo check --tests --offline` 0 warning / 0 error、`ui_gate`（`app.slint=750`）0/0、`engine_gate` v1.6 0/0。


## 6. GitHub 构建结果（2026-12-30）

- `windows-build #13`（run `52773233371`，tag `build-win-002`，commit `303c9c3`）：**success**。`windows-build-latest` 预发布资产已核验可下载：
  - `VERSION.txt`：`xingyue-reader-desktop 0.1.0` / `browser-assist 0.1.0` / commit `303c9c3` / tag `build-win-002`；
  - `xingyue-reader-desktop.exe`：51,032,576 B，SHA-256 `9173aa02ad69955759ae7ea981d80ab3cf46fccf11f491c7bfe92089fc2915c3`（与 `SHA256.txt` 一致）；
  - `xingyue-browser-assist-windows.zip`：303,599 B，SHA-256 `118164d5169a44b7e8db1733372ca674c16642d51f6f8822b8ea31bdbc5436e3`，压缩包内含 `browser-assist.exe` 与 `WebView2Loader.dll` 两文件；
  - `SHA256.txt` 同时登记 `browser-assist.exe` 与 `WebView2Loader.dll` 哈希；artifact 名 `xingyue-reader-desktop-windows` 与 `xingyue-browser-assist-windows`。
- `ci #92`（run `52773781444`，commit `f5c5e0c`）：**success**；此前重复的 `ci #90/#91` 已由 `ci.yml` 增加 `branches: ['**']` 修正（标签 push 不再触发 ci）。
- Windows 真机复验（WIN-011～016 交互、WebView2 组件安装/挑战/退出回收）仍待执行，本轮仅确认 GitHub 构建与产物/版本清单成功。
