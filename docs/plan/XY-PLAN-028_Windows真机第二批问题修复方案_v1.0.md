# XY-PLAN-028：Windows 真机第二批问题（WIN-011～WIN-016）修复方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-028 |
| 日期 | 2026-12-30 |
| 基线 | 分支 `task/remove-legacy-text-engine-20261230`，提交 `845d2fd` |
| 输入 | Windows 真机问题登记 [`01_issue_register.md`](../test/evidence/windows-real-machine-20261228/01_issue_register.md) WIN-011～WIN-016 及现场截图 |
| 范围 | WIN-011 文件对话框 PowerShell 控制台；WIN-012 发现页分组菜单/分类下拉；WIN-013 四主页面顶部栏与首页错误块；WIN-014 搜索页原型对齐（单栏）；WIN-015 流式搜索；WIN-016 书架右键菜单/双击打开/菜单「打开」项；追加：WebView2 sidecar 组件构建与版本构建（初始版本 0.1） |
| 状态 | 已实施（WIN-011～WIN-016 + WebView2 组件构建/版本 0.1）·待 Windows 构建与真机复核（2026-12-30） |

## 1. 目标与约束

### 1.1 目标

按 `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md` 登记的问题和用户最新补充，给出逐项可执行、文件级、可验证的修复方案；按批次实施后重新触发 GitHub Windows `windows-build` 真机复验并回写实现记录。

### 1.2 必须遵守的规范与依据

- **XY-ARCH-005 v1.2（主路径边界与模块职责）**：桌面壳只做 Binder/投影与路由装配；`xy-reader-platform` 只封装平台能力，不把平台类型带入共享 Feature。
- **XY-ARCH-007 v2.0（目录组织与模块划分规范）**：不新增临时大目录；页面/组件/平台适配按现有归属落位；不改旧分支历史。
- **XY-ARCH-008 v1.0（多平台 UI 架构规范）**：
  - Screen 只渲染 PageUiState 并发出用户意图，Binder 负责投影/命令；`.slint` 不写业务规则/数据访问/平台服务；长耗时任务后台化，经 UI 主线程回调更新；
  - §6.2 列表-详情类页面（搜索/详情等）在 `Expanded+` 支持双栏，单页聚焦场景保持单内容区；宽屏布局不得改变页面语义；
  - §6.3 平台交互差异（Windows 鼠标右键、键盘快捷键、文件选择器等）放在 Platform/App Shell。
- **XY-ARCH-009 v1.0（平台能力矩阵与适配边界）**：不伪造平台能力；Windows PowerShell 文件对话框保留现有 WinForms 方案，本轮只修复控制台窗口显示。
- **XY-ARCH-011 v1.1（横切与非功能架构规范）**：UI 线程不做阻塞 IO/网络；错误结构化、安全中文文案；清缓存/搜索不污染用户数据；后台任务必须有代次/取消边界。
- **XY-ARCH-012 v1.0（平台文件端口与 SAF 契约）**：桌面 `pick_files/pick_save_path/pick_directory` 端口与统一错误模型不变；补充 Windows 子进程隐藏控制台约束。
- **XY-DESIGN-005 v1.0（桌面自适应界面设计）**：§2.3 双栏规则（列表选择驱动详情、断点保留状态、空态）；§3.1 鼠标与焦点（右键菜单、Esc 关闭浮层/菜单、hover/pressed/focus-visible）；§3.2 键盘快捷键。
- **XY-DESIGN-006 v1.0（纸墨阅读界面设计规范）**：纸墨 token、气泡/浮层高度与尺寸规则、按钮/菜单样式与文案保持统一；新增文字/组件不得硬编码 hex 或 px 字号。
- **XY-PLAN-016（UI 按整合原型改造）与最新整合原型**：`docs/design/ui-prototype-paper-ink-integrated-v1.html`；`#view-search`（约 2177 行）、搜索历史/精确搜索/分组筛选（约 3714～3753 行）、`#view-discover`、`#view-home` 等为视觉与交互依据。
- **XY-SPEC-003 v1.5 / XY-SPEC-004 v0.1 / XY-SPEC-006 v1.0**：内部接口契约、验收清单、数据库 schema v11 不变；不改数据库迁移。
- **XY-ENG-001（文档规范）**：实施完成后新增 `XY-IMPL-085` 及后续实施记录，更新 `00-项目文档总索引.md`、问题登记状态与受影响设计规范/原型补充注记。
- 硬约束：不新增依赖、不改根/桌面 `Cargo.lock`、不改 schema v11、不重写历史、不恢复已删除旧引擎/旧架构工程；不把业务逻辑写入 `.slint`；不抬高原有的 `app.slint` 行数门禁；新组件文件 ≤400 行。

### 1.3 非目标

- 不把 Windows PowerShell WinForms 对话框迁移到原生 `IFileOpenDialog`（列为 WIN-011 后续可选优化）。
- 不修改书源规则解析、网络客户端、搜索引擎协议与书源健康算法。
- 不把搜索历史落库（无 schema 变更）；搜索历史仅作为本次会话运行时内存状态。
- 不新增 Android/Web 端交互实现；本轮面向 Windows 桌面真机验收。
- 不在本方案内解决 WIN-001～010 或 Linux 侧问题；不复测/关闭既有已实现待复核条目。

## 2. 实施顺序

1. **批次 A（平台/壳层低耦合）**：WIN-011 → WIN-013 → WIN-016。先解决控制台窗口、主页面顶部栏与书架右键/双击交互，改动集中在 `xy-reader-platform`、`AppTopBar.slint`、`app.slint`、`BookshelfPage.slint` 与少量 Binder。
2. **批次 B（发现/搜索 UI 布局）**：WIN-012 → WIN-014。改动集中在 `DiscoverPage.slint`、`DiscoverPanels.slint`、`SearchPage.slint`、`app.slint`、`page_ui.slint` 与对应 Binder；先按原型收敛 UI，不碰搜索调度后端。
3. **批次 C（搜索流式架构）**：WIN-015。涉及 `xy-reader-model`、`xy-reader-source`、`xy-reader-app`、桌面 `async_tasks.rs`/`bindings/search.rs` 与 WIN-014 已收敛的 `SearchPage.slint`；在批次 B 完成后实施，避免搜索页组件重排冲突。
4. 每批完成执行 §4 自动化验证，批次 A+B+C 完成后统一触发 GitHub Windows 构建，按 §5 做真机复验并回写 §6 文档。未确认的细节以 §3 各项「设计决议」为准，若用户另行调整则先改本文档再实施。

## 3. 逐项修复方案

### 3.1 WIN-011（P2，Windows 平台/文件对话框）：隐藏 PowerShell 子进程控制台窗口

**现状与根因**

- `crates/xy-reader-platform/src/files_dialogs.rs` 的 `pick_files`、`pick_save_path`、`pick_directory` 以 `Command::new("powershell").args(["-NoProfile","-STA","-Command",&script]).output()` 调用 WinForms 文件对话框；
- `crates/xy-reader-platform/src/fonts/picker.rs::windows_pick` 同样如此；
- 桌面主程序为 `windows_subsystem = "windows"` GUI 子系统，但子进程未设置 `CREATE_NO_WINDOW`，Windows 会为 `powershell.exe` 分配控制台窗口，导致所有文件/保存/目录/字体选择入口闪现或弹出 PowerShell 控制台。

**设计决议**

- 保留 PowerShell STA + `System.Windows.Forms` 对话框方案（遵守 `XY-ARCH-012` 当前桌面适配口径），本轮不做 `IFileOpenDialog` 迁移。
- 在 platform 内部统一隐藏控制台构造，不改变命令参数、编码输出、取消/失败语义，不改 `xy-reader-platform::files` 对外端口。

**文件级改动**

1. `crates/xy-reader-platform/src/files_dialogs.rs`（仅 `#[cfg(target_os = "windows")]`）：
   - 新增 `pub(crate) fn windows_command(program: &str) -> Command`：使用 `std::os::windows::process::CommandExt::creation_flags(0x0800_0000 /* CREATE_NO_WINDOW */)`；
   - `pick_files`、`pick_save_path`、`pick_directory` 三处 `Command::new("powershell")` 改为 `windows_command("powershell")`；其余参数与 `-NoProfile -STA -Command` 保持不变。
2. `crates/xy-reader-platform/src/fonts/picker.rs`（Windows 分支）：
   - `windows_pick` 改用 `crate::files_dialogs::windows_command("powershell")`；保持错误文案「无法打开系统文件选择器」与取消返回 `Ok(None)` 语义。
3. 文档同步（实施时）：`docs/design/XY-ARCH-012_平台文件端口与Android_SAF契约_v1.0.md` §2 桌面适配补充「Windows PowerShell 子进程必须设置 `CREATE_NO_WINDOW`，防止 GUI 壳弹出控制台窗口」；若需要版本号变更仅追加补充注记，不改历史正文。

**测试与验收**

- 非 Windows 构建不受影响；Windows 目标代码路径用 `cargo check -p xy-reader-platform --target x86_64-pc-windows-gnu --offline`（或项目可用 Windows target）通过；如目标未安装则在实施记录登记未跑原因。
- 单元测试：为 `windows_command` 的创建标志封装提供 `#[cfg(windows)]` 测试或在 platform 层仅做不依赖系统的构造函数断言（不新增依赖）；Linux/macOS 现有文件端口测试全通过。
- Windows 真机复验 4 个入口：导入书源文件选择、保存路径、目录选择、字体文件选择，均不出现 `powershell.exe` 控制台窗口；对话框正常置前、可多选/取消，选择路径返回与导入/保存功能正常。

**边界与风险**

- `CREATE_NO_WINDOW` 只影响控制台可见性，不影响 `-STA` 与 stdout 捕获；若 `.output()` 仍阻塞，问题在 PowerShell/WinForms 启动而非窗口标志，另行排查。
- 不改 `files.rs` 公共 API、不改 `FileToolError` 变体、不改调用方。

---

### 3.2 WIN-012（P2，发现页布局/交互）：书源管理菜单承载分组，右栏分类改单行下拉悬浮面板

**现状与根因**

- `DiscoverPage.slint` 顶部标题行右侧是独立「管理书源」按钮（约 145～158 行）；`DiscoverSourcesPanel.slint` 在搜索框下方直接以 `FlexboxLayout` 铺开全部 `root.groups` 分组标签（约 335～344 行），占用左栏大量高度。
- `DiscoverDetailPane.slint` 当前以 `FlexboxLayout` 多行铺开分类胶囊并用 `category-cols/category-rows/categories-height` 撑满卡片（约 490～520 行），分类区占据右栏首屏，下面书单不可见；`DiscoverDetailPane` 外层 `clip: true` 还会裁剪悬浮层。

**设计决议（明确口径）**

1. 右上角「管理书源」改为菜单入口，菜单内**同时保留「管理书源…」跳转项**（调用现有 `open-sources()`）和分组列表（`全部` + `root.groups` 其他分组）；选择分组后触发现有 `select-group(name)` 过滤左侧书源列表，当前选中分组高亮，点击菜单项/外部/按 Esc 关闭。
2. 左侧 `DiscoverSourcesPanel` 不再渲染分组标签区域，只保留搜索框、错误/状态提示、书源列表/空态；`groups` 与分组点击由 `DiscoverPage` 顶栏菜单承担。
3. 右栏分类区固定为单行高度（36px/34px 视觉规范内），左侧显示当前分类标题（`ExploreUi.selected-category-title`，无选中时显示「选择分类」），右侧为下拉展开按钮；点击展开悬浮面板，面板固定高度约 3 行分类（例如 3×34px + 2×8px 间距 + 内边距 ≈ 124～132px），超出部分在面板内 `ScrollView` 垂直滚动；面板不占文档流、不推动书单。
4. 点击分类胶囊：调用 `open-category(source-id, category-key)` 并立即关闭面板；切换分类后 `Explore` Binder 既有的 `open_category` 负责加载对应书单，下方显示该分类书籍/加载/空/失败态。点击外部或 Esc 关闭面板。

**文件级改动**

1. `apps/reader-desktop/ui/pages/DiscoverPage.slint`
   - 顶栏标题行右侧按钮改为菜单触发器（保留原 `open-sources()` 关联）：绑定 `source-menu-open`（页面本地 UI 状态或由 Binder 提供 `in-out` 属性）与 `in-out property <bool> source-menu-open: false;`；
   - 在根层（页面内容之上、`clip` 不受卡片限制）渲染管理菜单浮层：宽度约 220～260px、右对齐标题行右侧；首项「管理书源…」调用 `root.open-sources()` 并关闭；分隔线后渲染 `root.groups`（逐项 `DiscoverChip` 或菜单行，高亮 `is-selected`，点击 `root.select-group(group.name)` 后关闭）；内容过高时 `ScrollView` 滚动（约 6 行高度内滚动）；点击外部透明层关闭、Esc 关闭。
   - 将 `groups` 继续传给顶栏菜单；不再向 `DiscoverSourcesPanel` 传分组展示职责（可移除其 `groups`/`select-group`，或保留兼容参数但面板不渲染，优先清理无调用属性）。
2. `apps/reader-desktop/ui/components/DiscoverPanels.slint`
   - `DiscoverSourcesPanel` 删除分组 `FlexboxLayout` 区块及不再使用的 `groups`/`select-group` 属性/回调；搜索框、错误条、空态、`ScrollView` 书源列表保持不变；窄屏 `compact-list: false` 同步验证。
   - `DiscoverDetailPane`：
     - 删除 `category-cols/category-rows/categories-height` 及分类 `FlexboxLayout`；
     - 增加 `in-out property <bool> category-menu-open: false;`（或局部状态 + 根层浮层联调），单行选择器：`Text` 当前分类/「选择分类」+ 下拉图标按钮（`PaperIconButton`/`TouchArea`，hover/focus-visible/Esc）；`selected-categories.length == 0` 时显示「暂无分类」或加载/错误文案，不显示空下拉；
     - 悬浮面板放在不被外层卡片 `clip: true` 裁剪的层级（推荐：`DiscoverDetailPane` 外层去掉 `clip`，内部卡片 `Rectangle` 负责圆角裁剪，或把面板作为 `DiscoverPage` 根层 overlay 并按选择器位置定位）；面板高度三行、`ScrollView` 垂直滚动，分类胶囊沿用 `DiscoverChip` 样式；面板与选择器同宽或 ≥200px，窄屏 clamp 到窗口内；
     - 点击胶囊调用 `root.open-category(...)` 并设置 `category-menu-open = false`；点击面板外遮罩关闭；Esc 关闭；`open-category` 回调不变。
3. `apps/reader-desktop/ui/explore_ui.slint` / `apps/reader-desktop/src/bindings/explore.rs`
   - 复用现有 `ExploreUi.groups`、`select_group` 回调、`selected_category_title` 投影；如 `selected-category-title` 尚未透传给 `DiscoverDetailPane`，在 `app.slint`/属性链补齐；不改变发现数据查询、分类抓取与书单加载状态机。
4. `apps/reader-desktop/ui/app.slint`：如补充属性透传，仅传 `groups`/分组回调/分类标题与菜单状态，不新增业务逻辑。

**测试与验收**

- `ui_gate.py` 0/0；`cargo fmt` 根与桌面通过；桌面 `cargo check --tests --offline` 通过；不抬高 `app.slint` 行数门禁（必要时拆分 `DiscoverHeaderMenu`/`CategorySelector` 新组件 ≤400 行）。
- 桌面/单测：现有 explore 相关测试通过；如增加 UI 状态映射逻辑（过滤/选择），补单元测试验证 `select-group` 保持、`selected-category-title` 更新。
- Windows 真机：
  - 发现页左栏搜索框下不再出现分组标签；搜索框输入回车/搜索正常；
  - 右上角「管理书源」菜单可打开，首项「管理书源…」进入书源管理页；分组完整可见可滚动，选中某分组后左侧书源列表按分组过滤/刷新，当前分组高亮；点击外部/Esc 关闭；
  - 右栏分类只占一行，首屏可见书单区域；点击右侧箭头弹出约三行高度面板，超出部分可滚动；点分类后下拉关闭，下方加载并显示对应书籍；切换分类、空/错误/加载态正常；720×520 窄屏不溢出/不遮挡。

**边界与风险**

- 菜单/面板浮层与 `DiscoverDetailPane` 卡片裁剪、点击穿透是主要风险；必须按 `XY-DESIGN-005 §3.1` 做点击外部关闭且不穿透，面板打开时鼠标滚轮只滚动面板/书单，不联动背景误滚动。
- 「全部」分组由现有 `groups` 数据提供，若后端未返回「全部」项则在 UI 菜单固定渲染首项「全部」并调用 `select-group("全部")`，不凭空新增分组语义。
- 不改发现源抓取、`ExploreBooksPage` 路由、书源启用/置顶/编辑/刷新操作。

---

### 3.3 WIN-013（P1，四主页面顶部栏/首页错误区）：删除面包屑、标题与「读」头像对齐、首页大块错误删除

**现状与根因**

- `apps/reader-desktop/ui/components/AppTopBar.slint` 对所有非阅读路由渲染「星阅 / {page-title}」+ 右侧「读」头像；四主页面自身又渲染大标题，形成双层标题并占用垂直空间。
- 各主页面标题行右侧存在页面操作按钮（如发现页「管理书源」）；首页 `HomePage.slint` 的 `if root.error != ""` 横幅把大量 `书源规则未匹配` 拼接文本直接 `word-wrap` 铺开，无高度上限，占满首屏。
- 根路由编号（`navigation.rs::Route::code`）：`Shelf=0`、`SubscriptionSources=5`、`Home=8`、`Discover=13`；其余为二级/子页面。

**设计决议（明确口径）**

1. **四主页面**（书架 `route 0`、订阅 `route 5`、首页 `route 8`、发现 `route 13`）顶部不再显示「星阅 / 页面」面包屑；`AppTopBar` 在该四路由切换为**主页面模式**：左侧直接显示页面大标题（serif display 样式，与现页面标题一致），右侧保留「读」头像，标题与头像在同一 64px 顶栏内垂直居中；原来页面自身重复的大标题删除。
2. 原标题行右侧的页面操作控件（发现页「管理书源」、书架搜索/更多等，逐页按代码核对）移到「读」头像下方一行：即主页面内容区首行右对齐的操作行（位于顶栏 64px 之下、头像正下方），不遮挡标题和头像；窄屏/宽屏均保持可点击。
3. 二级/子页面（搜索、书源、规则、维护、书源详情等）保持 `AppTopBar` 面包屑模式「星阅 / 页面」与原返回/标题行为，不改其语义。
4. **首页错误块**：删除 `HomePage.slint` 中标题下方直接铺开 `root.error` 长文本的 `if root.error != ""` 大块横幅；不在首页新增错误摘要/诊断长文（错误仍写入诊断/维护页既有链路，不在 UI 丢失诊断能力）。首页卡片/统计/列表布局恢复正常。
5. 不改主导航、页面路由与业务数据；仅改 `AppTopBar`/四页面布局与本页错误渲染。

**文件级改动**

1. `apps/reader-desktop/ui/components/AppTopBar.slint`
   - 增加 `in property <bool> main-mode: false;`（或 `show-breadcrumb: true`）；
   - `main-mode == true`：不渲染「星阅」「/」文本，左侧直接渲染 `page-title` 大标题（`Theme.font-serif`、`Theme.font-display`、`font-weight: 700`、`color: Theme.ink`、`vertical-alignment: center`），高度 64px 内与头像同中心；保留右侧「读」头像及其 `account-clicked()`、`account-open`、`account-scope` 焦点/无障碍逻辑；
   - `main-mode == false`：保留现有面包屑与头像布局不变；
   - `page-title` 仍由 `app.slint` 的 `topbar-title` 传入，避免页面手写重复标题。
2. `apps/reader-desktop/ui/app.slint`
   - 向 `AppTopBar` 传 `main-mode: root.current-route == 0 || root.current-route == 5 || root.current-route == 8 || root.current-route == 13`（或根据 route 常量/已暴露的 `topbar-title` 判断，保持根壳集中路由数字）；
   - 页面宿主 `page-host` 的 y/height 尽量保持 64px 顶栏高度，主页面内容不再额外留出被删标题行的高度。
3. 四主页面布局：
   - `BookshelfPage.slint`：删除页内顶部重复「书架」大标题行；将右上搜索/更多等操作移到内容区首行右对齐（头像下方一行）；保持书架分组页签/卡片列表间距不挤压；确认 `grid`/窄屏断点顶部不重叠。
   - `DiscoverPage.slint`：删除页内重复「发现」大标题行；将「管理书源」按钮（与 WIN-012 菜单入口联动）移到内容区首行右对齐（头像下方一行）；`full-page-books` 模式（窄屏 route 14）仍由 `ExploreBooksPage` 自行接管页头，不叠加主页面操作行。
   - `SubscriptionSourcesPage.slint` / 订阅主页面：删除页内重复「订阅」大标题行，原标题行右侧操作（订阅菜单等）移到内容区首行右对齐；窄屏子路由页头不改。
   - `HomePage.slint`：删除页内顶部「首页」标题行（由 `AppTopBar` main-mode 显示）；删除 `if root.error != ""` 错误横幅大块（约 301～318 行）；首页内容 `pad-y` 调整至贴近顶栏但保留纸墨留白；页面滚动内容自然上移。
4. 文档同步（实施时）：
   - `docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md` 补充主页面顶栏模式与标题/操作区排版；
   - 最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 对应 `#view-shelf/#view-discover/#view-subscription/#view-home` 顶部栏结构同步更新为「无面包屑 + 标题与头像同一行 + 操作行在头像下方」，或在其补充注记中明确以本方案为准；
   - `XY-ARCH-008 §5.1` 组件层级说明只增补 `AppTopBar` 双模式契约（不改变根壳职责）。

**测试与验收**

- `ui_gate.py` 0/0；桌面 `cargo check --tests`；根 workspace 测试不受影响（页面标题/错误渲染变更不改变业务测试）。
- 真机/渲染检查：书架、发现、订阅、首页顶部均无「星阅 / 书架|发现|订阅|首页」面包屑；四页标题在 64px 顶栏内与右上角「读」头像上下中心对齐；原标题行右侧按钮（发现页管理书源菜单入口等）位于头像下方一行右对齐且可点击；宽屏 1280×800/1440×900 与窄屏 720×520、高 DPI 不重叠/不截断。
- 首页：标题下方不再出现大块「xxx：书源规则未匹配」文本，首屏直接进入首页卡片/继续阅读/统计区域；故意触发源失败场景下首页不被长错误撑开，诊断/维护页仍可查看完整失败信息（保持既有诊断链路）。
- 阅读页沉浸模式（route 1）不显示 `AppTopBar` 的约束不变；其他二级页仍显示合理面包屑与返回。

**边界与风险**

- 四主页面删除页内标题后需逐页核对 padding/margin，避免内容贴近顶栏或窄屏溢出；`app.slint` 不增加业务逻辑；行数门禁不抬高。
- 首页错误横幅删除不删除错误产生/日志/诊断数据；若用户后续想要首页错误提示，可另立轻量 toast 需求，不把长错误重新塞回首页。

---

### 3.4 WIN-014（P2，搜索页/原型还原）：搜索页按最新整合原型与 UI 规范对齐

**现状与根因**

- `SearchPage.slint` 当前是简化版：返回 +「搜索」+「发现 / 搜索」副标题、搜索框内右侧追加「搜索」按钮、固定说明句、绿色状态条、大块加载空态面板（重复「正在搜索…」与示例书源说明）；缺失精确搜索/分组筛选/清空输入/搜索历史/清空历史。
- `app.slint` 在 route 2 宽屏下将 `SearchPage` 与右侧详情/`EmptyPane` 并排；这是 `XY-ARCH-008 §6.2` + `XY-DESIGN-005 §2.3` 允许的桌面双栏适配，原型 HTML 为单栏演示，不以该双栏本身判错，但左侧搜索面板与原型必须一致。
- 状态文字由 `bindings/search.rs` 的 `apply_search_state` 设置 `search_message`/`search_state`，当前 UI 在状态条与大空态中重复展示同一提示，并硬编码「当前示例书源仅用于本地阅读验证」。

**设计决议（明确口径）**

1. **顶栏/标题**：保留返回按钮 +「搜索」主标题（单行），删除「发现 / 搜索」副标题；右侧补回原型两个图标按钮：
   - 「精确搜索」切换（on/off 状态高亮、tooltip/无障碍文案「精确搜索：已开启/已关闭」，对应 `SearchUi.exact-search`）；
   - 「分组筛选」菜单按钮（弹出按书源分组筛选的浮层，`SearchUi.search-group`）。
2. **搜索区**：大搜索框（左侧搜索图标、占位符「输入书名、作者或关键词…」、右侧清空按钮；输入为空隐藏清空按钮）；删除原型中不存在的右侧「搜索」按钮（Enter/提交触发搜索；清空按钮点击清空输入并重置结果态）。搜索历史展示在搜索框下方：最近 10 条 chips +「清空历史」，点击 chip 回填并搜索；无历史显示「暂无搜索历史」。搜索历史仅保存在桌面 `AppState`/Binder 内存（不落库、不改 schema），会话内有效。
3. **状态与结果流**：
   - 删除固定说明句（「搜索结果只是派生数据…」）与示例书源硬编码说明；
   - 状态条按原型：spinner + 状态文本 + 右侧搜索范围/结果数提示，加载时只在此处显示「正在搜索…」（WIN-015 接入后显示源进度），不在结果面板重复大字加载态；
   - 结果/空态在结果面板内：`empty` 显示原型文案「没有找到相关书籍 / 换个关键词，或调整分组筛选 / 精确搜索。」；`error` 显示安全错误与重试按钮；`idle`/`prompt` 显示轻量引导（不出现示例书源硬编码）；
   - 结果行继续展示封面/书名/作者/来源与书型，沿用现有事件 `select-result(index)`，右侧详情投影逻辑不变。
4. **宽屏双栏（已按用户 2026-12-30 否定修订）**：用户明确否定“保留宽屏右侧详情双栏”，搜索页严格按最新整合原型单栏落地：`app.slint` 删除宽屏右侧 `BookDetailPage`/`EmptyPane` 双栏，`SearchPage` 全宽；点击结果始终进入 `Route::BookDetail` 详情页（返回回到搜索结果）。不再保留「从左侧搜索结果选择一本书」占位面板。
5. **精确/分组过滤口径**：不新增后端搜索参数。Binder 保留本次搜索完整结果 `Vec<BookSearchResult>` 与原始 `search_result_items`；根据 `exact_search` 对书名/作者做精确匹配过滤（大小写无关、trim 后相等，原型语义）；根据 `search_group` 按 `source_key` 对应的书源分组过滤（从现有书源分组/`SourceUi` 或 Host 快照读取，若某结果来源无法映射分组则仅在「全部」显示）；过滤仅影响投影列表与结果计数，不改变重新搜索的后端查询。若当前宿主没有书源分组映射，先只支持「全部」并用现有数据，不伪造分组。
6. 不改搜索后端调度、书源规则、详情加载；不改 `Cargo.lock`/schema；不抬高 `app.slint` 行数门禁（需要时拆 `SearchTopActions`/`SearchHistory` 等组件到 `ui/components/`）。

**文件级改动**

1. `apps/reader-desktop/ui/pages/SearchPage.slint`
   - 顶部行：返回 `PaperIconButton` + 标题「搜索」；右侧新增精确搜索/分组筛选两个 `PaperIconButton`（图标使用 `PaperIcon` 已有 glyph 或按原型补充 ICON 定义；不引入外部图标依赖）；移除「发现 / 搜索」副标题；
   - 搜索框：保留 `LineEdit` 双向绑定，左侧搜索图标，右侧清空按钮（`TouchArea`/`PaperIconButton`，调用 `clear-search()` 回调）；去掉右侧「搜索」按钮（提交仅 Enter `accepted`/`run-search()`）；占位符保留原型文案；
   - 新增 `in property <[...]> search-history`、`in property <bool> exact-search: false;`、`in property <string> search-group: "全部";`、`in property <bool> group-menu-open: false;` 等展示属性；回调 `toggle-exact-search()`、`toggle-group-menu()`、`select-search-group(string)`、`use-history(string)`、`clear-history()`、`clear-search()`；
   - 搜索历史 chips 行 +「清空历史」；分组筛选浮层（与 WIN-012 菜单视觉复用或独立小组件，选项来自 Binder 注入的分组列表，点击回调 Binder 过滤，点击外部/Esc 关闭）；
   - 状态区 `stream-bar` 样式（spinner/状态文案/右侧范围提示）与结果面板空态/错误/结果列表重构；删除固定说明句和重复示例说明；
   - 保持 `focus-tick` 聚焦输入框逻辑与键盘无障碍。
2. `apps/reader-desktop/ui/page_ui.slint` / `apps/reader-desktop/ui/app.slint`
   - 在 `SearchUi` 增加对应展示属性/回调：`search-history`、`exact-search`、`search-group`、`search-group-options`、`group-menu-open`、`toggle-exact-search`、`toggle-group-menu`、`select-search-group`、`use-search-history`、`clear-search-history`、`clear-search`；
   - `app.slint` 的 `SearchPage` 实例传递新增属性和回调，不改路由编号与双栏结构；若需要实时显示过滤结果，由 Binder 更新 `SearchUi.search-results`/`search-message`。
3. `apps/reader-desktop/src/bindings/search.rs`（及必要的 `AppState` 字段）
   - 增加搜索会话字段：`search_history: Vec<String>`（trim 去重、最多 10、新搜索成功/提交后插入，清空清空）、`search_all_results: Vec<BookSearchResult>`（当前查询完整结果）、`search_exact: bool`、`search_group: String`、`search_groups: Vec<String>`（来自现有源分组）；
   - 保留 `apply_search_state` 主链路，但将 `search_message`/state 投影与新 UI 状态对齐：加载状态只给 stream-bar 文案；最终结果做过滤后投影到 `search_results`；`search_message` 存简短状态/错误，不再把长说明/示例源文案硬编码在 UI；
   - `clear-search` 回调清空输入、清空结果、重置详情/代次；`use-history` 回填查询并调用 `execute_search`；`clear-history` 清空内存历史；切换精确/分组后对 `search_all_results` 立即重新过滤并更新结果/空态/计数，不重新发网络搜索；分组选项从现有源分组数据读取（不新增 DB schema）。
4. `apps/reader-desktop/ui/app.slint` 宽屏双栏（已按用户否定修订）：删除宽屏右侧详情双栏，搜索页单栏全宽；点击结果进入 `Route::BookDetail` 详情页。
5. 文档同步（实施时）：更新 `XY-DESIGN-005`/`ui-prototype-paper-ink-integrated-v1.html` 的对应说明（搜索历史仅会话内存、宽屏双栏为桌面适配）；实现记录中说明与原型一致项/桌面适配项。

**测试与验收**

- `ui_gate.py` 0/0（`app.slint` 行数不抬高，必要时拆组件 ≤400 行）；`cargo fmt` 根与桌面通过；桌面 `cargo check --tests --offline`；根 workspace 相关测试通过。
- Binder/单测：精确匹配（大小写/空白）、分组过滤（全部/单组/映射缺失）、清空输入重置、历史去重上限 10 与清空、空关键词不请求后端、错误/空态/结果计数投影；`search_result_items` 与既有测试适配（新字段默认不影响旧测试）。
- Windows 真机：顶部返回+搜索标题、无副标题；精确搜索开关切换并高亮、分组筛选浮层选项及选中态；大搜索框输入→Enter 搜索、清空按钮清空；搜索历史 chips 显示、点击可重搜、清空历史；加载/空/失败/结果状态仅出现一次且与原型文案一致；宽屏右侧详情选择与窄屏详情路由均正常。

**边界与风险**

- 若 `BookSearchResult` 缺少现有书源分组映射，过滤只能在「全部」下工作；需在实施前检查 `SourceUi`/Host 是否能提供 `source_key -> groups`，无法提供时不得伪造分组，保留「全部」并记录限制。
- 删除「搜索」按钮后依赖 `LineEdit.accepted`（Enter）触发搜索；需确认 Slint 桌面端输入框回车可靠触发 `accepted`，并保留按钮回调兼容测试（若发现输入法/回车问题再以原型一致的图标按钮补齐，先更新原型/规范）。
- 搜索历史不落库；不改变 `SearchState` 业务语义与后端失败文案。

---

### 3.5 WIN-015（P1，搜索体验/流式结果）：多源搜索边搜边显示

**现状与根因**

- `xy-reader-source::search_batch.rs::search_batch_with_updates` 已支持 `mpsc::UnboundedSender<SearchBatchUpdate>` 流式批次（`batch_window_ms`/`batch_max_items` 窗口、末批 `final_batch`）；
- `SyncSource::search_batch` 调用无通道的 `engine.search_batch`，只返回最终 `SearchBatchOutcome`；
- `xy-reader-app::SearchBooks::execute` / `BookDiscoveryPort::search_books` 是同步聚合结果；
- 桌面 `bindings/search.rs::execute_search` 用 `AsyncTasks::spawn` 等最终结果回来才 `apply_search_result`，搜索期间 UI 仅 `SearchState::Loading`，慢源/多源导致「遮天」长时间停在「正在搜索…」且先前成功源结果不可见。

**设计决议（明确口径）**

1. **分层边界**：模型层定义流式进度契约；源/适配层复用已有 `search_batch_with_updates`；应用层合并增量并维护状态；桌面壳通过 UI 主线程事件队列更新 Slint，禁止后台线程直接触碰 Slint（遵守 `XY-ARCH-008 §5.2/5.3`、`XY-ARCH-011`）。
2. **增量语义**：每批结果按 `book_url`（引擎已去重）或 `detail_key` 在应用层再次去重，保留源输入顺序；首批结果到达即可投影到 `search_results`（`SearchState::Streaming` 或 `Partial` 扩展字段，明确见下）；最终批后按现有规则落入 `Ready`/`Partial`/`Empty`/`Error`，不得清空已显示成功结果。
3. **取消/代次**：新关键词/关闭搜索/重置时递增 `generations.search` 并取消旧 `SourceCancel`；旧任务的增量批次与最终结果在 UI 回调入口按代次丢弃；后台收到取消后停止等待/不再发批（引擎已支持 `SourceCancel`）。
4. **UI 展示**：保留 WIN-014 收敛后的状态条，加载中显示「正在搜索… 已完成 x/y 源，已找到 n 条」；结果列表随批次追加（可做 ~80～100ms UI 合并节流但不得延迟首个结果超过一个批窗口）；有结果时不再显示「正在搜索…」大空态面板；最终显示成功/部分失败/空/失败状态，失败源仍按现有中文安全摘要。
5. 保留同步 `BookDiscoveryPort::search_books` 兼容实现（默认调用流式接口并把最终结果作为单批上报），CLI/桩/既有测试无需全部重写；不为流式引入新第三方依赖。

**文件级改动**

1. `crates/xy-reader-model/src/search/`（`ports/book_discovery_port.rs` 及导出类型）
   - 新增模型契约（命名实施时按现有风格落位，建议 `SearchProgressBatch`）：`{ items: Vec<BookSearchResult>, completed_sources: usize, total_sources: usize, final_batch: bool }`；
   - `BookDiscoveryPort` 新增带默认实现的方法：
     ```rust
     fn search_books_streaming(
         &self,
         query: &str,
         ctx: &SourceRequestContext,
         on_batch: &(dyn Fn(SearchProgressBatch) + Send + Sync),
     ) -> Result<SearchBooksResult, ReadingError> {
         let result = self.search_books(query, ctx)?;
         on_batch(SearchProgressBatch { items: result.items.clone(), completed_sources: 1, total_sources: 1, final_batch: true });
         Ok(result)
     }
     ```
     默认实现兼容现有 Mock/Stub；`BookDiscoveryPort` 仍为对象安全（用 `&dyn Fn` 而非泛型）。
2. `crates/xy-reader-source/src/sync.rs`（+ 必要时 `search_batch.rs` 注释）
   - 新增 `SyncSource::search_batch_streaming(&self, sources, query, options, ctx, on_update: &(dyn Fn(SearchBatchUpdate) + Send + Sync)) -> Result<SearchBatchOutcome, SourceFailure>`：
     - 使用现有 `tokio::runtime::Runtime`，创建 `tokio::sync::mpsc::unbounded_channel::<SearchBatchUpdate>()` 传给 `engine.search_batch_with_updates(..., Some(tx))`；
     - 在该 runtime 上驱动 future/接收端：收到 `SearchBatchUpdate` 即调用 `on_update`（或按批次转交）；直到 search future 完成并通过 oneshot/共享结果返回 `SearchBatchOutcome`；保留取消 token 与超时；
     - 不改变现有 `search_batch` 签名/行为；不修改 `search_batch_with_updates` 去重/健康记录逻辑（若发现边界 bug 另补测试）。
3. `crates/xy-reader-app/src/search/`
   - `SearchBooks` 增加 `execute_streaming(&self, query, on_progress: &(dyn Fn(SearchProgressBatch)+Send+Sync)) -> Result<SearchBooksResult, ReadingError>`，内部 `SourceRequestContext` 带取消控制（如支持 `SourceCancel` 则暴露取消句柄/上下文构造），调用 `discovery.search_books_streaming`；
   - `BookSearchFeature`：增加 `prepare_search_streaming(&mut self, query) -> SearchTask` 或让 `SearchTask` 提供 `run_streaming`；状态新增增量合并所需信息（建议新增 `SearchState::Streaming { items, completed_sources, total_sources }`，或为 `Loading` 增加独立 `SearchProgress` 字段，选一处并在所有 match 分支处理）；提供 `apply_search_batch(&mut self, batch)` / `apply_search_result` 合并逻辑：
     - 维护当前查询的 `items` 去重表（按 `book_url` 或 `detail_key`）与 `failures`；批次 items 追加并重新生成 `SearchState::Streaming`；`final_batch` 后根据最终 failures/items 收敛到 `Ready/Partial/Empty/Error`；
     - `reset`/`prepare_search` 清空进度与 items；新查询不得混入旧批次。
   - 更新现有测试 stub：保留同步 `search_books`，流式默认实现测试；新增多批测试（A 成功→B 延迟/失败→final）、去重、取消/重置后丢弃旧批次。
4. `apps/reader-desktop/src/composition/native_source/discovery.rs`
   - `NativeBookDiscovery` 实现 `search_books_streaming`：完成现有启用/类型校验与 eligible/failures 构造后调用 `sync.search_batch_streaming(...)`；把 `SearchBatchUpdate` 映射为模型 `SearchProgressBatch`（保留 `completed_sources/total_sources/final_batch`），最终补齐 source_name、校验阶段 failures；全部源为空时也要通过默认语义给一次最终空批或返回 `SearchBooksResult` 让上层收敛；失败映射保持 `ReadingError::SourceFailed` 与取消语义。
5. `apps/reader-desktop/src/async_tasks.rs`
   - 扩展现有固定线程池/结果队列，支持流式事件回调投递到 UI 线程：
     - 增加如 `spawn_streaming<F, E>(&self, job: F, apply: impl Fn(E, ...) + Send + Sync + 'static) -> bool`，其中 `job` 通过线程安全 emitter 多次发送事件 `E`（最终完成/错误事件也走同一 emitter）；emitter 复用 `results_tx` 把 `AppCallback` 投递到现有 `drain` 队列，不新增线程，不跨线程操作 Slint；队列满时按现有溢出策略（记录日志/丢弃非最终批并保证最终事件可送达）；或提供 `post_ui_callback` 供 worker 逐批投递；
     - 保留现有 `spawn` 语义不变，补异步任务测试验证多事件顺序/最终事件与线程数约束。
6. `apps/reader-desktop/src/bindings/search.rs`
   - `execute_search`：设置 loading、清空旧 results/detail/代次；创建/重置搜索取消句柄（如新增 `search_cancel: Option<SourceCancel>` 字段于 `AppState`）；提交流式任务（`SearchTask::run_streaming`），事件回调按 `generations.search == token` 校验：
     - 进度/批次事件：调用 `host.search_mut()` 的增量合并，更新 `search_detail_keys` 与 `apply_search_state`，调用 `sync_route_projection`（注意仅在结果变化时重建 `VecModel`，避免每批全量闪烁；合并节流可在 UI 线程按 token 丢弃相同批/计时）；
     - 最终结果/错误事件：调用 `apply_search_result` 或流式最终收敛接口，清 loading 状态，更新结果/失败摘要/详情键并 `sync_route_projection`；
   - 新搜索/`close_search`/`reset` 时：`RequestGenerations::next(&mut generations.search)`、取消旧 `SourceCancel`（如可用）、清空流式累加器与 `search_detail_keys`；`spawn`/队列提交失败时保持现有错误回填路径；
   - `apply_search_state` 增加 `Streaming` 分支：更新 `search_results`、`search_message`（进度文案）、`search_state="loading/partial"` 对应投影；不破坏 WIN-014 新增的过滤/历史投影。
7. `apps/reader-desktop/ui/pages/SearchPage.slint`（配合 WIN-014）
   - 支持 `search_state == "streaming"`/loading 且 `results.length > 0` 时正常显示结果列表；状态条用 `message`/进度展示（文本由 Binder 提供，不在 Slint 拼接业务数据）；空态仅在 `results.length == 0 && state != "loading/streaming"` 时显示（加载中不显示大空态重复「正在搜索」）。

**测试与验收**

- 源层：`search_batch` 既有测试全通过；新增流式包装测试（可用 mock/延迟本地源）验证先收到非末批 items、最终收到 `final_batch`、取消后停止、结果与同步 `search_batch` 一致。
- 应用层：`BookSearchFeature` 流式状态机测试：批次 1 结果立即进入 `Streaming`；批次 2 追加去重；失败源只进最终 failures；最终收敛 `Partial/Ready/Empty/Error`；`prepare_search`/`reset` 后旧批次 apply 被丢弃（或由桌面代次测试覆盖）；`BookDiscoveryPort` 默认 `search_books_streaming` 单批兼容。
- 桌面：`cargo test` 相关 (`async_tasks`/`search` binding 单元测试如可运行)；`cargo check --tests --offline`；UI 投影测试验证 loading→streaming→partial/ready 的 `search_results`/`search_message`/`SearchUi.search_state`。
- Windows 真机输入「遮天」：点击/回车后 1 个批次窗口内出现首批成功源结果，状态显示「正在搜索… x/y 源」，随后结果逐步追加；慢源/失败源不阻塞已返回结果；新关键词/关闭搜索后旧结果不会回填；全部完成/空/全部失败/部分失败态正确；GPU/CPU 与滚动列表不闪退。
- `engine_gate.py`/`ui_gate.py`、`cargo fmt`、`git diff --check` 全通过；未运行桌面完整测试时按 3.9 GiB 内存现实如实登记。

**边界与风险**

- `BookDiscoveryPort` 新方法必须有默认实现，避免大量既有桩/测试断裂；若无法默认满足取消语义，至少保留同步方法行为并新增明确实现测试。
- `AsyncTasks` 结果队列是有界队列（256）；流式批次可能高频，需按 `batch_window_ms`（现有 100–200ms）与节流合并，避免队列拥塞；最终批/错误事件必须保证可送达（队列满时记录日志并确保最终回调重试/专用通道）。
- 不改变现有 `SearchBatchOptions` 超时/健康记录/去重算法；流式与同步搜索的结果排序/去重口径必须一致，由测试断言。
- UI 事件中 `sync_route_projection` 不可导致长时阻塞或二次触发搜索；流式更新只重建结果模型，不重置路由栈。

---

### 3.6 WIN-016（P2，书架交互）：书架右键菜单可靠弹出、双击打开阅读、菜单首项「打开」

**现状、根因与用户补充（2026-12-30）**

- `BookshelfPage.slint::ShelfBookCard`（约 157 行）已有 `ContextMenuArea` 菜单，但用户真机右击**没有菜单出现**；菜单声明位于 `DragArea`/`TouchArea` 之前且卡片内部有覆盖全卡的 `TouchArea`/`DragArea`，右键事件被上层指针处理/命中路径吞掉（Slint 桌面后端中 `ContextMenuArea` 需位于可命中层级；具体以实现阶段真机复验为准）。
- 用户补充明确：书籍**左键双击**打开书籍进入阅读页面；当前 `TouchArea.clicked` 左键单击直接调用 `open-book()` 进入阅读，不符合“双击打开”；
- 右键菜单第一项增加「打开」（左键点击进入阅读页面）；现有项「阅读」语义与其重复，改为「打开」置首，其余查看详情/书籍信息/置顶/删除保留；删除仍走现有确认弹窗。

**设计决议（明确口径）**

1. 书架书籍卡片左键行为：
   - 单击：仅选中/聚焦该卡片（显示纸墨聚焦/选中边框），不跳转阅读；选择模式下单击切换多选状态（保持现有多选语义）；
   - 双击：调用 `open-book(index)`（进入阅读页）；键盘 Enter/Space 仍触发 `open-book(index)`（无障碍等价于打开），选择模式下 Enter/Space 保持 `toggle-select()`；
   - 拖拽排序/跨分组 `DragArea` 保持可用，右键不触发拖拽、不触发打开。
2. 右键菜单：
   - 本轮采用**页面级自定义纸墨上下文菜单**（避免 Slint 原生 `ContextMenuArea` 被卡片子层吞事件及系统样式不统一）：卡片顶层 `TouchArea`/`pointer-event` 捕获右键 `PointerEventButton.right` 的 `down`，发出 `context-requested(index, x, y)`；`BookshelfPage` 根层渲染浮层菜单；
   - 菜单项顺序：**「打开」（首项，左键点击 → `open-book(index)` 进入阅读）**、查看详情、书籍信息、置顶/取消置顶、分隔线、删除；文案与现有回调一致；删除调用 `delete-shelf-book(index)` 走既有确认弹窗；
   - 菜单支持点击外部关闭、按 Esc 关闭、hover/focus-visible/键盘 Enter 操作；窄屏/宽屏边界自动 clamp，不遮挡头像/标题、不穿透底层卡片；选择模式下禁用右键菜单（保持多选操作纯净）。
3. 不改书架数据模型、排序/置顶/删除业务语义与持久化 schema；不改 `ShelfUi` 已有业务状态机；上下文菜单开关/坐标/卡片索引属于页面本地 UI 状态，回调向上触发已有 `ShelfUi` 命令。

**文件级改动**

1. `apps/reader-desktop/ui/pages/BookshelfPage.slint`
   - `ShelfBookCard`：
     - 移除现有不可靠的 `ContextMenuArea` 菜单声明；
     - 增加 `callback open-book()`（已有）与 `callback context-requested(int, length, length)`（或复用根级回调参数）；
     - 在覆盖卡片的顶层触摸/拖拽事件层处理：左键 `clicked` → 仅选中/聚焦（通过页面 `focused-book-index` 或 `selected` 属性表现，不调用 `open-book`）；`double-clicked` → `root.open-book()`；右键 `pointer-event`（`event.kind == PointerEventKind.down && event.button == PointerEventButton.right`）→ `root.context-requested(book-index, mouse-x, mouse-y)`，并且 `DragArea` 的 `drag-pressed` 只处理左键，避免右键触发拖拽；
     - 保留 `card-scope` 键盘处理：非选择模式 Enter/Space → `open-book()`，选择模式 Space/Enter → `toggle-select()`；焦点态样式保留。
   - `BookshelfPage` 根组件：
     - 新增本地状态 `context-menu-open: bool`、`context-menu-index: int`、`context-menu-x/y: length`（页面级 UI 状态）；
     - 卡片 `context-requested` 时记录索引与坐标（坐标按页面坐标系并 clamp 到页面边界），打开菜单；点击外部遮罩、Esc、执行任意菜单项后关闭；
     - 根层渲染自定义菜单浮层（可用 `PaperPanel`/新 `ShelfContextMenu` 组件，纸墨 token、阴影、最大宽度 180～220px、行高与现有 `ShelfMenuItem` 一致）；菜单项顺序：打开、查看详情、书籍信息、置顶/取消置顶、分隔线、删除；各项触发 `open-book(index)`/`open-detail(index)`/`open-shelf-info(index)`/`pin-book(index)`/`delete-shelf-book(index)` 后关闭；
     - 删除/置顶/详情列表状态投影保持原 callbacks；`focused-book-index` 仅用于单击视觉选中，不改变 `ShelfUi` 选择模式数据（选择模式仍由 `book.selected`/`selection-mode` 控制）。
   - `ShelfBookCard` 实例接线：`open-book => root.open-book(book.index)`、`context-requested(index, x, y) => { ... }`；确保窄屏/多列/滚动容器中菜单浮层不被卡片 `clip` 裁剪（菜单声明在 `BookshelfPage` 根层）。
2. `apps/reader-desktop/ui/app.slint`：若 `BookshelfPage` 新增回调或属性需透传，仅绑定到 `ShelfUi` 已有 `open-book`/`open-shelf-detail`/`open-shelf-info`/`pin-book`/`delete-shelf-book`；不新增业务状态机。
3. 文档同步（实施时）：`docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md §3.1` 增补「书籍左键单击聚焦、双击打开；右键菜单首项打开，Esc/外部关闭」口径；`docs/design/XY-DESIGN-006` 如涉及菜单视觉 token 补充；最新原型 `#view-shelf` 同步右键菜单/双击行为或加补充注记；问题登记 `WIN-016` 更新用户补充并最终关闭。

**测试与验收**

- `ui_gate.py` 0/0；`cargo fmt` 根与桌面通过；桌面 `cargo check --tests --offline`；相关书架 Binder 单测（`open-book`/`pin`/`delete` 语义不变）通过；不抬高 `app.slint` 行数门禁（新菜单组件放 `BookshelfPage.slint` 或拆 `ShelfContextMenu.slint` ≤400 行）。
- Windows 真机：
  - 右击任意书架书籍卡片（非选择模式）在鼠标位置/卡片附近弹出纸墨菜单，菜单首项「打开」；左键点击「打开」进入阅读页面；其余项分别进入详情/书籍信息、切换置顶、弹出删除确认；点击外部、Esc 关闭菜单且不触发卡片打开/拖拽；
  - 单击书籍卡片：只出现聚焦/选中态，不进入阅读；双击书籍卡片：进入阅读页面；键盘 Enter/Space 可打开；选择模式下单击切换多选、右键不弹菜单、双击不误触批量外跳转；
  - 拖拽排序/跨分组仍正常，右键不会触发拖拽；宽屏/窄屏/滚动状态下菜单不超出窗口、不遮挡标题/头像、不卡死。
- 若真机验证发现 Slint 右击事件仍被子元素吞掉，按方案以根层 `TouchArea.pointer-event` 捕获右键的兜底实现调整并记录；不得退回依赖系统原生 `ContextMenuArea` 样式而牺牲可用性。

**边界与风险**

- Slint 1.19.1 `TouchArea` 支持 `double-clicked`（已在本地 Slint 1.19.1 参考文档中确认可用）；实现时需用 `clicked` 与 `double-clicked` 组合避免双击被当作两次单击误触发打开以外的操作，并通过真机确认单击/双击节奏。
- 菜单浮层定位涉及坐标换算与滚动容器裁剪；优先声明在 `BookshelfPage` 根层、用绝对定位/clamp，避免放进 `ShelfBookCard` 内部被裁剪或被 `DragArea` 吞事件。
- 不改删除确认流程与数据操作；不把上下文菜单业务逻辑写进 Slint（只发既有回调）。

## 4. 自动化验证清单

每批提交前必须执行，并在对应 `XY-IMPL-*` 记录中如实填写（受本机 3.9 GiB 内存限制的桌面完整测试不可宣称通过）：

1. 根与桌面：`cargo fmt --all -- --check`（根）、`cd apps/reader-desktop && cargo fmt --all -- --check`。
2. 门禁：`python3 tools/engine_gate.py`、`python3 tools/ui_gate.py` 均 0 errors / 0 warnings；不抬高既有行数门禁。
3. 编译/测试：`cargo check --workspace --all-targets --offline`、`cargo test --workspace --offline`；桌面独立 workspace `cargo check --tests --offline`；受内存限制未跑的桌面完整 `cargo test` 在实施记录中明确标注原因。
4. Windows 交叉/目标检查：`cargo check -p xy-reader-platform --target x86_64-pc-windows-gnu --offline`（若目标工具链可用）；WIN-011/016 涉及 Windows 条件编译必须验证 Windows target 编译通过。
5. `git diff --check`；确认无新增依赖、无 schema 迁移；`Cargo.lock` 仅允许因用户追加的初始版本 0.1.0 需求更新内部 crate / browser-assist / desktop 版本条目。

## 5. GitHub Windows 构建与真机复验

1. 每批完成后提交并推送到任务分支；整批（A+B+C）完成后创建 `build-win-*` 标签触发 `.github/workflows/windows-build.yml`，记录 run id/commit/产物 SHA-256（同时可从 `windows-build-latest` release 下载 exe）。
2. 真机复验矩阵：
   - **WIN-011**：导入书源文件选择、保存路径、目录选择、字体选择四入口均无 PowerShell 控制台窗口；对话框功能正常。
   - **WIN-012**：发现页左栏无分组标签；管理书源菜单可展开/选择分组/过滤/关闭；右栏分类单行 + 三行滚动悬浮面板；点分类关闭并展示书籍；窄屏正常。
   - **WIN-013**：四主页无面包屑，标题与「读」头像对齐，操作行在头像下一行；首页无大块「规则未匹配」错误文本，首屏正常；二级页面面包屑仍正常。
   - **WIN-014**：搜索页按原型单栏展示标题/精确搜索/分组筛选/大搜索框+清空/搜索历史/状态条/空态；无宽屏右侧占位/详情双栏；点击结果进入详情页并可返回。
   - **WIN-015**：输入「遮天」首批结果及时出现、进度更新、慢源不阻塞、切换关键词无旧结果；空/失败/部分失败正确。
   - **WIN-016**：书架右击弹出菜单，首项「打开」进阅读；单击仅聚焦、双击进阅读；详情/信息/置顶/删除确认正常；选择模式与拖拽不回归。
3. 每项留存截图/日志/必要时录屏；将结果回写 `01_issue_register.md` 对应 WIN-011～016 状态与证据路径。

## 6. 文档同步与实施记录

实施阶段按批次新增实施记录并同步总索引（编号从 `XY-IMPL-085` 起，以索引当前最大编号顺延）：

1. `XY-IMPL-085`：批次 A（WIN-011/013/016）实施与验证记录；
2. `XY-IMPL-086`：批次 B（WIN-012/014）实施与验证记录；
3. `XY-IMPL-087`：批次 C（WIN-015）实施与验证记录（若分批提交可按实际 commit 拆分）。

同步文件：
- `00-项目文档总索引.md`：顶部新增条目（索引版本从 v6.03 起按批次递增/合并记录），状态表与文档地图同步；
- `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md`：逐项把 `WIN-011`～`WIN-016` 状态更新为「已实现·待 Windows 真机复核」或「已修复·已复核关闭」，附截图证据路径；
- `docs/design/XY-ARCH-012_平台文件端口与Android_SAF契约_v1.0.md §2`：补充 PowerShell `CREATE_NO_WINDOW` 约束；
- `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md`：如顶栏双模式/搜索双栏适配需要登记则追加补充注记；
- `docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md`：补充主页面顶栏排版、搜索双栏口径、书架单击/双击/右键菜单语义；
- `docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md`：如新增菜单/悬浮面板样式需要补充纸墨组件规范；
- `docs/design/ui-prototype-paper-ink-integrated-v1.html`：按 §3.2/3.3/3.4/3.6 设计决议同步原型或追加目标态注记（先明确原型与实现的一致性口径）；
- `docs/plan/XY-PLAN-028_*` 本文件状态改为「已实施·待复核/已关闭」并链接实施记录。

## 7. 风险、回退与待确认项

1. **WIN-012 浮层层级**：`DiscoverDetailPane` 外层 `clip: true` 与窄屏溢出是高风险点；实现优先在 `DiscoverPage` 根层放菜单/分类浮层，若 Slint 命中/裁剪难以满足则拆分独立 overlay 组件，保持回调与数据不变。
2. **WIN-013 顶部高度**：四主页面删除页内标题后，滚动区高度与 `pad-y` 需要逐页验证；`full-page-books` 等窄屏子路由不能叠加主页面标题行。
3. **WIN-014 单栏**：用户已否定保留宽屏右侧详情双栏，已按单栏原型实施并删除右栏；搜索历史不落库、不新增 schema。
4. **WIN-015 流式队列/取消**：`AsyncTasks` 有界结果队列与流式批次高频可能造成拥塞，实施时必须限制批频率并确保最终事件必达；若不修改 `BookDiscoveryPort` 默认实现兼容性，旧桩会编译失败，必须保留默认方法。
5. **WIN-016 Slint 事件**：`ContextMenuArea` 与 `DragArea/TouchArea` 的命中冲突已确定用自定义根层菜单兜底；双击与单击的时序、菜单坐标 clamp 需真机确认，不能破坏拖拽/选择模式。
6. **待用户确认项（如无异议按本方案执行）**：
   - WIN-012 管理书源菜单保留「管理书源…」跳转项，分组选中过滤左侧列表，含「全部」；
   - WIN-013 首页错误大块直接删除、不新增摘要，诊断入口仍走维护页；
   - WIN-014（用户已否定“保留宽屏右侧详情双栏”，已改单栏）：搜索框不保留独立「搜索」按钮、搜索历史仅会话内存；
   - WIN-016 单击聚焦、双击打开、右键菜单首项「打开」；如用户要求额外菜单项（移动分组/换源等）另行追加，不在本轮擅自扩张。

## 8. 实施完成判定（DoD）

- 代码符合 `XY-ARCH-005/007/008/009/011/012`、`XY-DESIGN-005/006`、`XY-SPEC-003/004/006` 与最新原型/补充注记；
- §4 全部门禁/检查通过或有环境限制的如实记录；§5 Windows 真机复验矩阵逐项有截图/日志证据；
- `WIN-011`～`WIN-016` 问题登记状态、总索引、XY-IMPL-085～087 实施记录与相关设计/原型文档同步完成；
- 未新增依赖、未改 schema v11、未引入旧引擎/旧架构残留；`Cargo.lock` 仅因用户追加的版本 0.1.0 需求更新版本条目。
- 追加交付：WebView2 sidecar 组件（`apps/browser-assist`）纳入 Windows 构建工作流，初始版本 0.1.0；`WebView2Loader.dll` 与 `browser-assist.exe` 同目录打包上传并附 `VERSION.txt`/`SHA256.txt`。


## 9. 用户确认与追加需求落地记录（2026-12-30）

### 9.1 对 §7 待确认项的确认结果

- 确认①：WIN-012 管理书源菜单保留「管理书源…」跳转项与分组列表（含「全部」）。
- 确认②：WIN-013 首页大块错误文本直接删除、不新增摘要，诊断仍走维护页。
- **否定③**：否定“保留搜索页宽屏右侧详情双栏”。已按最新整合原型改为严格单栏，删除 `app.slint` 搜索路由的右侧 `BookDetailPage`/`EmptyPane` 双栏；点击搜索结果进入 `Route::BookDetail` 详情页。保留与原型一致的“搜索框无独立搜索按钮（Enter 触发）”与“搜索历史仅会话内存、不落库”。
- 确认④：WIN-016 书架单击聚焦、双击打开阅读、右键菜单首项「打开」，其余查看详情/书籍信息/置顶取消置顶/删除保留，删除走确认。

### 9.2 追加范围：WebView2 组件构建与版本构建（初始版本 0.1）

1. **版本号**：根 workspace 内部 crate 与 `apps/reader-desktop`、`apps/browser-assist` 初始产品版本统一为 `0.1.0`（显示为 `0.1`）；桌面继续由 `env!("CARGO_PKG_VERSION")` 注入 `with_app_version`，组件支持 `browser-assist.exe --version` 输出 `browser-assist 0.1.0` 供构建校验。
2. **组件构建**：`.github/workflows/windows-build.yml` 在桌面 release 构建后执行 `apps/browser-assist` `cargo build --release --locked`，收集 `webview2-com-sys` 构建产物中的 `x64/WebView2Loader.dll` 与 `browser-assist.exe` 同目录放入 `dist-win/browser-assist/`，并打包 `xingyue-browser-assist-windows.zip`；上传独立 artifact `xingyue-browser-assist-windows`，同时随桌面 artifact 与 `windows-build-latest` 预发布提供。
3. **版本清单**：`dist-win/VERSION.txt` 写入 `xingyue-reader-desktop 0.1.0`、`browser-assist 0.1.0`、commit 与 tag；`dist-win/browser-assist/VERSION.txt` 同步组件版本；`SHA256.txt` 覆盖桌面 exe、组件 exe、loader dll 与组件 zip。
4. **组件安装口径**：遵循 `XY-ARCH-013 §1`：安装目录为 `browser-assist/browser-assist.exe` 且同目录必须有 `WebView2Loader.dll`（≤16 MiB）；组件仍只由用户本地选择导入，不自动下载执行。
5. **未做/不宣称**：本轮在 Linux 环境执行，不宣称 Windows release 链接成功、不宣称已生成 Windows 产物或 PE VERSIONINFO 已嵌入；需推送 `build-win-*` 标签由 GitHub Windows runner 实际构建，并在真机验证组件安装/挑战/退出回收后再更新状态。`Cargo.lock` 仅更新内部 crate/组件/桌面版本条目，不新增第三方依赖。


### 9.3 WIN-013 布局微调（2026-12-30 用户复核反馈）

- 页面操作行由独立下一行改为上移进入顶栏区域：书架/订阅/发现页 `page-host` 顶部偏移 64px→48px，页面首行操作控件落在「读」头像正下方并保持右对齐（右侧边距与顶栏一致：宽屏 30px、紧凑 16px）；首页无操作行保持 64px。
- 「读」头像在顶栏内下移 5px（34px 圆头像置于 44px 容器内偏移 10px，绝对顶 y=20..54），与操作行顶部（约 y=56）留 2px 间距。
- `AppTopBar` 在 `app.slint` 中改为页面承载区之后绘制，主模式使用透明底，仅叠加标题与头像，避免顶栏背景遮挡上移后的操作控件；非主模式仍保持不透明底与原位置。
