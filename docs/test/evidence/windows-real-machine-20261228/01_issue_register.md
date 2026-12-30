- **2026-12-29 Wave 1–4 实施（待真机复核）**：按 `XY-PLAN-023` 已实现 WIN-007 后台导入/忙态/代次收尾、CHAIN-02 详情/发现/订阅封面、CHAIN-03 完整文件端口（Android SAF 仅契约）、CHAIN-04 代理设置 UI 与共享全局代理；证据见 `docs/test/evidence/remaining-chains-20261229/verification.md`。未做 Windows 真机复验，原条目状态不关闭；Wave 5 与 CHAIN-05 当时未启动（后续 Wave 5B/5C/5D、CHAIN-03 收尾与 CHAIN-05 已由 `XY-IMPL-062/063/064/065/066` 实现，均待真机复核，见总索引与实现记录）。
# 01 Windows 真机测试问题登记（2026-12-28）
- **2026-12-29 剩余链路与平台能力修复方案指针**：`WIN-007` 收尾（异步导入/拖拽 Spike）与 `CHAIN-02/03/04` 剩余项详见 [`XY-PLAN-023`](../../../plan/XY-PLAN-023_剩余链路缺口与平台能力修复方案_v1.0.md)；本登记表既有条目状态不变，后续实施/真机复核后按证据更新。

- 统一修复方案：见 [`XY-PLAN-022`](../../../plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md)（2026-12-28 整理落库；后续已按用户确认批次实现 WIN-001～010 首版与 CHAIN-01/02/04 首轮修复，均标“已实现·待 Windows 真机复核”，尚未关闭；CHAIN-05 明确后置独立阶段）。

- 测试产物：`xingyue-reader-desktop.exe`（GitHub Actions `windows-build` run `52286873860`，提交 `ebf523d`，SHA-256 `7c28bf2c...405766`）
- 测试环境：Windows 真机，用户本地路径 `D:\下载\xingyue-reader-desktop.exe\xingyue-reader-desktop.exe`
- 记录方式：先登记问题、根因与解决方案，待用户确认后统一修复；本轮不修改业务代码。

## WIN-001（P1，体验/打包配置）：Windows release 启动时出现黑色控制台窗口

**现象**

双击运行 `xingyue-reader-desktop.exe` 后，系统弹出黑色控制台窗口，标题栏显示 exe 完整路径 `D:\下载\xingyue-reader-desktop.exe\xingyue-reader-desktop.exe`，窗口内容全黑；见证据截图 `win001_console_window.png`。

**根因**

- `apps/reader-desktop/src/main.rs` 未声明 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`。
- Rust 在 Windows 默认按 console subsystem 链接，release 版同样分配控制台窗口，并由 Windows 将控制台标题设为可执行文件路径。
- 该问题属于桌面壳入口/链接子系统配置缺失，不是下载路径、解压目录或 UI 渲染问题；目录名以 `.exe` 结尾只是标题栏显示容易混淆。

**影响**

- release 用户启动即出现多余控制台窗口，主界面可能被其遮挡或需手动切到后台，影响首屏体验与验收判断。
- 不影响程序逻辑与数据读写；但若存在启动日志，控制台窗口会成为发布版默认输出面。

**修复方案**

1. 在 `apps/reader-desktop/src/main.rs` 文件顶部（模块注释之后、`use` 之前）增加：
   ```rust
   #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
   ```
2. 保持 debug 构建保留控制台，便于开发期查看日志与 panic；仅 release（`debug_assertions` 关闭）切换为 Windows GUI 子系统。
3. 重新触发 GitHub Actions `windows-build`，发布新的 `xingyue-reader-desktop.exe` 与 `SHA256.txt`；Windows 真机复验启动不再出现控制台窗口，且主窗口正常显示、可操作。
4. 验证口径：启动后任务栏/窗口列表仅出现星阅主窗口，无 `xingyue-reader-desktop.exe` 控制台窗口；不改变 UI 布局、交互、schema、依赖与 `Cargo.lock`。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-004/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型。
- 仅改桌面壳入口属性与构建产物验证，不改业务逻辑/UI 组件/schema；不新增依赖、不改 `Cargo.lock`。
- 修复后仍需重新下载 Windows 构建产物并做真机启动验收；本次只登记，不宣称已修复。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-002（P1，UI 图标/跨平台字体，全应用范围）：非中文字形图标普遍显示为方框（缺字）

**现象（2026-12-28 真机补充复核：不仅阅读页，整个应用均出现）**

- 书架侧栏导航「书架 / 发现 / 订阅 / 首页」左侧图标、书架右上角搜索/更多图标显示为方框；见 `win002_shelf_sidebar_icons.png`。
- 右上角账户菜单 9 项（书源管理 / 规则 / 字典规则 / 设置 / 备份 / 外观 / 缓存 / 诊断 / 应用信息）左侧图标全部显示为方框；见 `win002_account_menu_icons.png`。
- 阅读页顶栏右上角三点菜单、底栏「搜索 / 目录 / 设置」、阅读菜单内各操作图标、换源页/搜索框/设置抽屉/书架菜单/发现/订阅/书源等组件中的同族符号图标同样显示为方框；见 `win002_003_reader_icons_back.png`。
- 仅中文图标（「阅」「记」「字」「文」）与少数基础符号（`←`、`×`）正常，说明不是整体字体失效，而是所选字体缺少符号字形。

**根因（全应用同源，非单页面遗漏）**

- 当前大量图标以 Unicode 符号文本绘制，而非矢量图形：直接写在各 Slint 组件的 `Text { text: "..." }` 或 `glyph` 属性中，并由 `Theme.font-ui`（`Noto Sans CJK SC`）渲染。
- 已核对涉及组件与符号示例：
  - `AppNavigation.slint`：侧栏/底栏导航 `▤ / ◉ / ▭ / ⌂ / ☀ / ☾` 等；
  - `AppTopBar.slint` 与 `app.slint` 账户菜单：`▤ ☰ ▣ ⚙ ⇧ ◐ ▦ ◈ ⓘ`；
  - `BookshelfPage.slint`：搜索 `⌕`、更多 `⋮`、书籍菜单 `▦ ☰ ⇧ ◈ §`；
  - `ReaderPage.slint`：顶栏 `⋮`、底栏 `⌕ ☰ ⚙`、阅读菜单 `⇄ ↻ ✦ ⇩ ★ ☆ ¶ ≡`、章节/书源箭头 `↗ ⌄`、换源页 `⋮ ⚙ ☰ ⚲`；
  - `ReaderSettingsSheet.slint`：`◐ ≡ ↕` 等；
  - `DiscoverPanels.slint` / `SourcePanels.slint` / `SubscriptionPanels.slint` / `PaperControls.slint` / `ContentCards.slint` / `ExploreBooksPage.slint`：`⇩ ⇧ ✎ ↻ ⌃ › … ◎ ! ◈ ▤ ⋯ ≋ ✓` 等；
  - `ReaderSearchSheet.slint`：`⌕`。
- `Noto Sans CJK SC` 不包含上述多数符号字形，Windows 下 Slint 文本渲染未形成有效的逐字符回退，导致全应用统一显示缺字方框。属于图标实现/字体回退问题，不是按钮逻辑未接线、也不是截图缩放或局部布局遮挡。

**修复方案（需按全应用范围统一治理，不能只修阅读页）**

1. 新增共享 `PaperIcon` 矢量图标组件（Slint `Path` + SVG path 命令，几何形状对齐最新整合原型内联 SVG），按语义而非原始字符定义图标枚举；覆盖导航、账户菜单、书架工具/菜单、阅读顶栏/底栏/菜单、换源、设置抽屉、搜索、发现、书源、订阅、空态/状态图标。
2. 全量排查并替换所有以 Unicode 符号文本承载的图标（`AppNavigation`、`AppTopBar`、`app.slint` 账户菜单、`BookshelfPage`、`ReaderPage`、`ReaderSettingsSheet`、`ReaderSearchSheet`、`DiscoverPanels`、`SourcePanels`、`SubscriptionPanels`、`PaperControls`、`ContentCards`、`ExploreBooksPage` 及后续同族位置）；中文单字标识与普通文案保持原样。
3. 同步改造 `PaperIconButton` / `ReaderDockButton` / `ReaderMenuItem` / `AccountMenuItem` / `ShelfMenuItem` / `ShelfIconButton` 等图标容器，保留按钮尺寸、命中区（`TouchArea`）、悬停/激活/禁用配色、无障碍标签。
4. 不新增第三方依赖、不改 `Cargo.lock`；不改页面布局与信息层级；保持 `app.slint`/页面行数门禁不抬高；最新整合原型如使用 SVG 图标，以其路径为几何依据。
5. 增加静态检查：`ui_gate` 禁止 UI 层继续用 `Text`/`glyph` 承载非中文符号图标（可保留白名单基础符号如 `←`/`×` 或一并矢量化），防止回归。
6. Windows 真机复验范围：书架侧栏四项图标、账户菜单 9 项、阅读页面全部图标、菜单/设置/搜索/换源/缓存/日志/发现/书源/订阅等页面无任何方框；宽屏 1280×800 与窄屏 720×520 布局无挤压。

**约束与边界**

- 遵守 `XY-DESIGN-004/006` 纸墨 token、`XY-PLAN-016/017/021` 与最新整合原型；仅替换图标承载方式，不改变功能/路由/后端。
- schema v11、无新依赖、不改 `Cargo.lock`、不重写历史。

**状态**：已登记·待统一修复（2026-12-28，范围已扩展至全应用）。

## WIN-003（P1，交互/返回语义）：阅读页顶栏左上返回按钮点击后无法直接返回书架

**现象**

在阅读页点击左上角「←」按钮，不能直接回到书架；实际只收起/隐藏阅读顶栏，或提示“再按一次返回书架”，需要多次点击才能退出。用户期望顶栏返回按钮一次点击回到书架。

**根因**

- `ReaderPage.slint` 顶栏返回按钮 `back-hit := TouchArea { clicked => { root.reader-back(); } }` 与系统/Esc 返回共用同一个 `reader-back()` 回调。
- `apps/reader-desktop/src/bindings/reader.rs::reader_back` 实现了“统一覆盖浮层 → 清选区 → 阅读 chrome → 2.5 秒内二次确认返回书架”的多段语义：chrome 展开时首次点击只隐藏 chrome，再次点击只写入 `reader_exit_armed_until` 并弹“再按一次返回书架”，第三次才调用 `reader_back_to_shelf`。
- 顶栏可见返回箭头应与系统返回区分：用户显式点箭头即应退出阅读页回书架，多段确认只保留给系统返回/Esc，避免误退。

**修复方案**

1. 在 `ReaderPage.slint` 新增独立回调 `reader-exit-to-shelf()`，顶栏「←」按钮改为触发该回调；`ReaderUi` 与 desktop Binder 同步接线到新的 `reader_exit_to_shelf`。
2. Binder 中该回调直接复用 `reader_back_to_shelf(state, window)`（统一结束阅读会话、保存/刷新书架、清理 toast 与浮层、重置路由到书架）；保留 `reader_back()` 给系统返回/Esc 的既有“覆盖层→选区→chrome→二次确认”语义，不破坏 Android/桌面返回键行为。
3. 补验证：点击顶栏返回后当前路由为书架、阅读会话结束、书架刷新且无残留浮层；系统返回/Esc 的二次确认行为保持既有测试口径；不改 schema、依赖与后端布局。
4. Windows 真机复验：阅读页顶栏可见时单击「←」立即回到书架，重复打开阅读再返回一致。

**约束与边界**

- 遵守 `XY-ARCH-007/008`、`XY-DESIGN-006`、`XY-PLAN-016/017/021` 与最新整合原型；仅拆分顶层返回入口语义，不改章节保存/续读数据口径。
- schema v11、无新依赖、不改 `Cargo.lock`。

**状态**：已登记·待统一修复（2026-12-28）。
## WIN-004（P1，发现页左栏滚动）：发现页左栏书源过多时无法滚动查看

**现象**

Windows 真机发现页左栏书源数量较多时，超出左栏卡片高度的书源条目被裁掉，无法滚动查看后面的书源；右侧书单区有自己的滚动，但左侧书源列表没有可用的滚动行为。截图见 `win004_discover_source_list_no_scroll.png`：左栏列表在「得奇小说」处被卡片底部截断，无可用滚动条/滚轮滚动。

**根因（代码核查）**

- `apps/reader-desktop/ui/components/DiscoverPanels.slint::DiscoverSourcesPanel` 中，书源列表使用 `ScrollView { vertical-stretch: 1; if root.compact-list : VerticalLayout { ... } if !root.compact-list : VerticalLayout { ... } }`，在 `ScrollView` 内直接并列了两个由 `if` 条件切换的 `VerticalLayout` 兄弟内容，而不是单一内容布局。
- Slint 的 `ScrollView` 按唯一内容子项计算 `viewport-height`；当前写法没有形成稳定的单一滚动内容布局，高度未被内容总高度撑开，外层左栏卡片 `clip: true` 直接把超出部分裁掉，导致滚轮/滚动条均无法滚动（宽屏 `DiscoverPage` 左栏卡片与窄屏 `DiscoverSourcesPanel` 共用该组件，均有风险）。
- 这是布局/滚动容器结构问题，不是书源数据被截断或查询条数限制。

**修复方案**

1. 重构 `DiscoverSourcesPanel` 的 `ScrollView` 为**单一、无条件的 `VerticalLayout` 内容容器**；在循环内按 `compact-list` 切换 `SourceCompactRow` / `SourceAccordionCard`，或把条件子布局收敛到该单一 `VerticalLayout` 内部，确保内容高度为全部书源条目之和。
2. 检查左栏卡片与 `DiscoverSourcesPanel` 的高度约束：`ScrollView` 保持 `vertical-stretch: 1` 并限制在父容器可用高度内，避免内容把外层撑开或被 `clip` 裁掉；必要时为 `ScrollView`/内容布局补 `viewport-height` 或明确的 preferred-height 计算，确保出现可用滚动条且滚轮可用。
3. 宽屏与窄屏同步复核：30+ 书源时左栏可滚动到末尾、选中/置顶/编辑/刷新操作区仍可点击，滚动不导致左栏卡片溢出或挤压右侧书单区；收起/展开书源、分组筛选后滚动范围随之更新。
4. 不新增依赖、不改 `Cargo.lock`、不改后端查询与数据结构；保持 `XY-DESIGN-005/006` 双栏布局与最新整合原型不变。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-003/004`、`XY-PLAN-016/017/021` 与最新整合原型。
- schema v11、无新依赖、不改 `Cargo.lock`、不重写历史。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-005（P1，发现页真实源接入）：加载发现分类失败——“发现源适配器尚未接入”

**现象**

在发现页选择真实书源（如「肉文屋2」「台灣小說網 简体版」）后，右栏与左栏均报错「加载分类失败：发现源适配器尚未接入」/「发现源适配器尚未接入」，无法展开分类和书单；见截图 `win005_explore_adapter_missing.png`。

**根因（代码核查）**

- `apps/reader-desktop/src/composition/bootstrap.rs` 构建 `DefaultExploreRepository` 时注入的是 `Arc::new(FixtureExploreSource::new())`。
- `crates/xy-reader-store/src/explore/fixture_explore_source.rs::ensure_fixture` 只接受 `fixture://` 开头的 `explore_url`，对真实书源的 `http(s)://` `exploreUrl` 一律返回 `DataError::Source("发现源适配器尚未接入")`；这是 VS-16 阶段开发夹具的诚实边界，不是书源规则问题。
- 新源引擎侧其实已具备发现能力：`crates/xy-reader-source/src/pipeline/search.rs` 已实现 `explore_categories`（静态 JSON 数组/`名称::url` 行/`@js:`/`<js>`）与 `explore_books`（按分类索引渲染 URL、抓取并按 `ruleExplore` 解析书单），`SyncSource` 目前只暴露了 `explore_books`，桌面端未实现并注入真实源的 `ExploreSourcePort` 适配器。
- 因此当前所有真实书源（非 `fixture://`）在发现页必然失败，与截图中左栏多个真实源均提示“发现源适配器尚未接入”一致。

**修复方案**

1. 在桌面端新增 `NativeExploreSource`（建议 `apps/reader-desktop/src/composition/native_source/explore.rs`）实现 `ExploreSourcePort`：
   - `fetch_categories`：通过新引擎 `explore_categories` 解析真实源 `exploreUrl`（兼容静态 JSON 数组、`名称::url` 多行、`@js:`/`<js>`），映射为 `ExploreCategory` 并生成源内稳定 `category_key`（如按分类索引/规范化标题+URL，保证刷新后同分类键稳定且能反查索引）；
   - `fetch_books`：按 `category_key` 定位分类索引，调用引擎 `explore_books(entry, index, page)` 抓取并按 `ruleExplore` 解析，转换为 `ExploreBook`；`detail_key` 用 `detail_key_for(source.id, 书籍 URL)` 编码，保证与 `NativeBookDiscovery` 的详情/目录/正文链路互通；`source_key` 用 `source_url`，映射 `source_name`/`book_type`/`cover_url`/`intro`；页码、每页数量与 `has_more` 维持既有口径。
2. 为 `SyncSource` 补 `explore_categories` 包装（当前只有 `explore_books`），统一走引擎调度、超时与取消；解析失败/翻页失败复用 `SourceFailure` 中文安全文案，不泄漏 URL/规则细节。
3. 在 `composition/bootstrap.rs` 按源类型选择适配器：`fixture://`（含「星阅示例源」）继续走 `FixtureExploreSource`；真实 `http(s)` 源走 `NativeExploreSource`；`exploreUrl` 为空保持「该源未配置发现入口」；不支持的 scheme 或无发现规则返回明确中文原因，真实源失败不回落伪造数据。
4. 保持 `DefaultExploreRepository` 的发现缓存、分类/书单状态机与按源错误归属（避免坏源→好源旧错残留）；检查 `DiscoverSourcesPanel` 左栏列表滚动（与 WIN-004 一并复验）、错误横幅重试与切源清理。
5. 验证：
   - 单元/集成：静态 JSON、`名称::url`、`@js:` 分类解析；分类键稳定映射与页签切换；`explore_books` 到 `ExploreBook` 的 `detail_key` 可被 `decode_detail_key` 还原；`ruleExplore` 书单解析（含分页 `has_more`）；空 `exploreUrl`/坏源中文错误；真实 `.test` 本地 HTTP 源发现分类→书单→打开详情→加入书架全链路。
   - Windows 真机：在发现页选真实书源（含「肉文屋2」「台灣小說網 简体版」）可加载分类与书单，翻页正常，切源无旧错残留，左侧书源列表可滚动；网络失败显示中文失败原因与重试，不显示“适配器尚未接入”。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-005/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；遵循新引擎五段管线与 `AsyncTasks`/代次约定，不引入旧 Legacy 回退。
- schema v11、不新增依赖/不改 `Cargo.lock`、不重写历史；真实书源抓取失败不伪造数据。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-006（P1，书架搜索入口/行为）：书架搜索只过滤本机书架，无法在线搜索书籍

**现象**

在书架顶部点击搜索按钮后出现内联搜索框，输入「大明」并点击搜索，仅显示「没有匹配的书籍 / 换一个关键词试试」；截图见 `win006_shelf_search_local_only.png`（书架当前只有「全部 1 / 默认 1」，即 1 本示例书）。用户期待的是按原型进入全局搜书并搜索书名/作者，当前行为等同于“搜索没有实现”。

**根因（代码与原型核查）**

- 原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 中书架右上角搜索按钮 `focusSearch()` 的行为是 `showView('search')`，即跳转到全局搜索页并聚焦搜索输入框；书架顶部控件只有分组页签，没有内联本地筛选行。
- 当前实现 `apps/reader-desktop/ui/pages/BookshelfPage.slint` 把搜索按钮改成展开本页 `search-row`（`root.search-open = !root.search-open`），点击「搜索」只触发 `filter-shelf()`；Binder `apps/reader-desktop/src/bindings/bookshelf.rs::on_filter_shelf` 读取 `shelf_query` 后调用 `BookshelfFeature::load_filter_with_query`。
- `crates/xy-reader-app/src/features/bookshelf/feature.rs::set_filtered` 仅对**已加载的本地书架数据**按 `name/author/source_name` 做包含匹配，不请求任何书源；因此书架只有《星阅示例书》时输入「大明」必然返回空态，并不是搜索词被忽略或搜索按钮没接线。
- 全局搜书能力本身已存在（`SearchPage`/`SearchUi`、`NativeBookDiscovery` 及后台搜索任务），但书架搜索入口未按原型路由到该页面，属于入口行为偏离原型与用户预期。

**修复方案**

1. 按原型恢复书架搜索语义：书架右上角搜索按钮改为触发独立回调（如 `open-search()`），由 desktop Binder 路由到全局搜索页（`route 3` / 现有 `SearchRoute`+`SearchUi`）并聚焦搜索输入框；不把“在线搜索”塞进书架内联过滤。
2. 移除书架页内联 `search-row` 与本地 `filter-shelf` 入口（或仅保留为内部能力、不再占用顶栏搜索按钮），清理 `shelf_query`/`query != ""` 空态分支，避免书架空态把“本机无匹配”误显示成搜索失败；保留分组页签过滤。
3. 复用现有搜索页完整链路：输入关键词回车/按钮触发跨已启用书源搜索、结果详情、加入书架；从搜索页返回回到书架并刷新书架数据；搜索页空关键词提示与原行为一致。
4. 若产品仍需要“书架内本地筛选”，作为独立二次入口另评估，不与全局搜索共用顶栏按钮/文案，需先补原型与设计规范确认。
5. 验证：书架点击搜索图标进入全局搜索页并聚焦输入；输入「大明」可展示各已启用书源搜索结果（与搜索页直入结果一致），无结果/网络失败显示对应中文提示；返回书架后分组与书籍状态保持；Windows 真机复验入口、回车搜索、结果打开/加入书架、返回路径；不新增依赖、不改 `Cargo.lock`。

**约束与边界**

- 遵守 `XY-DESIGN-005/006`、`XY-PLAN-016/017/021` 与最新整合原型（书架搜索按钮＝全局搜索入口）；沿用现有搜索状态机与错误安全文案。
- schema v11、无新依赖、不改 `Cargo.lock`、不改本地书架过滤内部能力与数据。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-007（P1，书源导入方式）：导入书源只有 JSON 粘贴框，缺少本地文件选择与网络地址导入

**现象**

书源管理「导入书源」弹窗只有 JSON 文本框和「开始导入」，没有原型中的文件选择/拖放区域，也不能输入网络地址导入；提示条明写「当前支持 Legado JSON 数组或单对象；文件/网络导入暂未接入。」见截图 `win007_import_source_no_file_url.png`。在输入框里填 `http(s)://` 地址或本地文件路径会被当作 JSON 直接解析报错。

**根因（代码与原型核查）**

- 最新原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html::iyOpenImportSourceModal` 除文本框外还有虚线文件区：「拖拽书源 JSON 文件到这里，或点击选择文件」+「选择文件」按钮，输入提示为「粘贴书源 JSON 文本，或输入书源文件 / 网络地址」。
- 当前 `apps/reader-desktop/ui/components/SourcePanels.slint` 的导入弹窗只保留了 `TextEdit` + JSON 提示条，未实现文件区/选择文件按钮，并在文案中直接声明文件/网络导入暂未接入。
- `apps/reader-desktop/src/bindings/source.rs::on_import_sources` 仅把 `window.get_import_json()` 原样交给 `SourcesFeature::import_json` → `LegadoBookSourceImport::parse_legado_json`；后端只接受 JSON 文本，没有“识别 URL/本地路径并读取内容”的预处理，也没有文件对话框或 URL 抓取。
- 桌面壳当前没有本地文件选择能力接线；`crates/xy-reader-platform` 已有 Windows `windows-sys` 依赖但未提供文件对话框端口；网络侧已有 `crates/xy-reader-net` 请求能力但未接到书源导入。

**修复方案**

1. 按原型补全导入弹窗 UI：保留 JSON 粘贴框 + 新增虚线文件区与「选择文件」按钮（显示已选文件名，可清除重选），输入提示保留「粘贴书源 JSON 文本，或输入书源文件 / 网络地址」，提示条改为说明支持 JSON 文本 / 本地文件 / 网络地址及格式校验/失败报告口径；按钮与错误区沿用纸墨风格，不抬高 `app.slint` 行数门禁。
2. 文件导入：
   - 在 `xy-reader-platform`（复用现有 `windows-sys` 依赖，不新增 crate）补桌面文件选择端口（Windows 用 `IFileOpenDialog` 选 `.json`，其他平台提供路径输入/文件选择回退）；选中后读取文件文本（带大小上限，如 ≤10 MB、UTF-8/带 BOM 处理），回填/直接导入同一 `parse_legado_json` 校验管线。
   - 支持 `file://` 或本地绝对路径文本输入并读取；文件不存在/无权限/超限/非 UTF-8 显示固定中文错误，不泄漏系统路径细节到日志之外的 UI。
3. 网络地址导入：
   - 对输入为 `http://`/`https://` 的内容走现有 `xy-reader-net` HTTP 请求（不新增依赖、不改 `Cargo.lock`），设置超时、重定向上限与响应大小上限，按响应 charset/UTF-8 解码后送入 `parse_legado_json`；仅允许 http(s)，拒绝其他 scheme。
   - 网络失败/HTTP 非 2xx/非 JSON/超限显示中文安全原因（如「下载书源失败：网络连接失败」「书源地址返回内容不是有效 JSON」），保留原 JSON 解析错误口径；加载中禁用重复提交并显示状态。
4. 保持导入校验口径：仍按 `LegadoBookSourceImport` 校验 `bookSourceUrl`/`bookSourceName`/规则并报告成功/失败数量，不自动启用未通过校验的书源，不写入部分坏源；弹窗失败保持打开，成功后关闭并刷新书源列表。
5. 验证：
   - 本地合法 JSON 文件（单对象/数组/bookSources 包装/带 BOM）导入成功；不存在/过大/非 UTF-8 文件中文报错；取消选择不改输入。
   - 本地 HTTP 测试源 URL 返回合法 JSON 导入成功；404/超时/断网/非 JSON/超限中文报错；`file://`/`ftp://` 等不支持 scheme 拒绝；粘贴 JSON 原行为不回归。
   - Windows 真机：选择文件、输入网络地址、粘贴 JSON 三条路径均可完成导入，书源列表刷新且计数正确，错误文案无英文前缀。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；网络请求仅通过既有 `xy-reader-net`/引擎 HTTP 基础设施，不直接引入新依赖、不改 `Cargo.lock`。
- 复用现有 `xy-reader-platform` 的 `windows-sys` 能力，仅按需启用 feature；schema v11、不改书源表结构、不重写历史。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-008（P2，书源管理布局）：右栏「规则校验/校验书源」区域应移到下方

**现象**

书源管理宽屏双栏右栏当前内容顺序为：书源标题/状态 → 「规则校验」（搜索/详情/目录/正文/发现 + 重新校验）→ 基本设置 → 发现分类 → 重置/保存修改。用户要求把「规则校验」这一块移到下面，避免校验区占用首屏、先展示基本设置与编辑操作。见截图 `win008_source_check_order.png`。

**根因（代码核查）**

- `apps/reader-desktop/ui/components/SourcePanels.slint::SourceDetailPane` 的 `VerticalLayout` 子项顺序将规则校验区放在基本设置之前，属于纯 UI 排布顺序，不涉及时序/接口逻辑。

**修复方案**

1. 调整 `SourceDetailPane` 中 `VerticalLayout` 子项顺序：标题/状态 → 基本设置字段 → 发现分类开关 → 重置/保存修改操作区 → 「规则校验」（含重新校验按钮与搜索/详情/目录/正文/发现状态胶囊）；即把规则校验区块整体移到右栏下方。
2. 保持组件内绑定、回调名（`recheck-requested` 等）、校验状态胶囊映射与样式/间距/圆角不变；仅移动区块，不改校验逻辑、书本规则与持久化。
3. 检查宽屏右栏与窄屏编辑 Sheet：若右栏内容超出可用高度需保持可滚动，移动后保存/重置按钮不被挤出或遮挡；窄屏底部弹层同步保持校验区在下方且可滚动可达。
4. 不新增依赖、不改 `Cargo.lock`、不改 schema/后端，不抬高 `app.slint`/`SourcePanels.slint` 行数门禁。
5. Windows 真机复验：进入书源管理，右栏首屏先显示书源名/基本设置/发现分类/保存操作，下方可见「规则校验」及重新校验按钮；点击重新校验状态胶囊正常刷新，保存/重置仍可用；窄屏编辑弹层同样可滚动到校验区。

**约束与边界**

- 遵守 `XY-DESIGN-005/006`、`XY-PLAN-016/017/021` 与最新整合原型；属用户确认的版式调整，不改校验能力与 UI 信息内容。
- schema v11、无新依赖、不改 `Cargo.lock`、不重写历史。

**状态**：已登记·待统一修复（2026-12-28）。

## WIN-009（P1，书源管理右栏规则编辑）：缺少「基本/搜索/发现/详情/目录/正文」分页签与规则字段表单

**现象/需求**

书源管理右栏目前只显示名称、分组、书源地址、备注、发现分类开关等少量基本字段，无法查看/编辑 Legado 书源各阶段规则。用户要求在右栏设置 6 个按钮/页签：**基本、搜索、发现、详情、目录、正文**，点击某页签后在下方显示对应字段输入框；当前没有的字段输入框以 `---` 占位。参考截图 `win009_source_rule_tabs_request.png`。

**字段清单（按用户要求）**

- **基本**：源URL、源书名、源分组、源注释、登录URL、登录UI、登录检查JS、封面解密、书籍URL正则、请求头、变量说明、并发率、jsLib。
- **搜索**：搜索地址（url）、书籍列表规则、作者规则、分类规则、字数规则、最新章节规则、封面规则、详情页URL规则。
- **发现**：发现地址规则、书籍列表规则、书名规则、作者规则、分类规则、字数规则、最新章节规则、简介规则、封面规则、目录URL规则、允许修改作者名、下载URL规则、关连书籍。
- **详情**：初始化规则、书名规则、作者规则、允许修改作者名（`canReName`）、分类规则、字数规则、最新章节规则、简介规则、封面规则、目录URL规则、下载URL规则（全部可编辑并保存；用户已明确补充「允许修改作者名」）。
- **目录**：更新之前JS、目录列表规则、章节名称规则、章节URL规则、格式化规则、Volume标识、更新时间、VIP标识、购买标识、目录下一页规则。
- **正文**：正文规则、副文规则、正文下一页URL规则、资源规则、替换规则、图片样式、图片解密、购买操作、callBackJs。

**根因（代码核查）**

- `apps/reader-desktop/ui/components/SourcePanels.slint::SourceDetailPane` 仅提供基本设置字段（名称/分组/书源地址/备注）和发现分类开关，没有按阶段分页签，也没有规则字段表单。
- 领域模型 `crates/xy-reader-model/src/source/book_source.rs` 已保存各阶段原始规则 JSON 与基础扩展字段：`rule_search_json`、`rule_explore_json`、`rule_book_info_json`、`rule_toc_json`、`rule_content_json`、`header_json`、`extra_json`、`js_lib`、`concurrent_rate`、`book_url_pattern`、`variable_comment` 等；当前 UI 未读写这些字段，仅保存 `name/source_url/comment/group_names/is_explore_enabled`。
- 因此本需求主要是 UI 表单 + 现有 raw JSON 字段的解析/回写，不需要 schema 变更；未在模型中独立建模/未识别的 Legado 字段先按 `---` 占位展示，不伪造数据。

**修复方案**

1. 在右栏（`SourceDetailPane`，可拆出独立 `SourceRuleForm.slint` 组件控制行数）增加 6 个页签按钮：基本 / 搜索 / 发现 / 详情 / 目录 / 正文；点击切换下方字段区，当前页签保持纸墨高亮风格；切换书源时默认回「基本」并重新载入该源字段。
2. 建立表单投影/回写层（desktop binding 中按 `BookSource` 读取/保存）：
   - 基本：`source_url`、`name`、分组、`comment` 绑定现有字段；`book_url_pattern`、`header_json`、`variable_comment`、`concurrent_rate`、`js_lib` 若模型有值/可编辑则绑定并回写；登录URL/登录UI/登录检查JS/封面解密等模型无独立字段者显示 `---` 占位（只读/禁用态，不写库）。`source_type`、`is_enabled`、`is_explore_enabled` 等开关保持现有能力。
   - 搜索：`search_url` + `rule_search_json` 拆出 bookList/name/author/kind/wordCount/lastChapter/coverUrl/bookUrl 子字段；JSON 读写用 `serde_json::Value` 合并，**保留未知键和未展示字段**，原值缺失或未映射项显示 `---`。
   - 发现：`explore_url` + `rule_explore_json` 拆出对应字段（bookList/name/author/kind/wordCount/lastChapter/intro/coverUrl/bookUrl/tocUrl/下载URL/允许修改作者名/关连书籍等），没有独立模型字段的项以 `---` 占位。
   - 详情：`rule_book_info_json` 对应字段全部可编辑，含 `canReName`（允许修改作者名，写布尔值；输入 true/false），JSON 用 `Value` 合并保留未知键。
   - 目录：`rule_toc_json` 拆出 preUpdateJs/chapterList/chapterName/chapterUrl/formatJs/isVolume/updateTime/isVip/isPay/nextTocUrl 等子字段。
   - 正文：`rule_content_json` 拆出 content/subContent/nextContentUrl/资源规则/replaceRegex/imageStyle/imageDecode/payAction/callBackJs 等子字段。
3. 「没有的输入框以 `---` 代替」统一实现为：字段存在值则正常展示实际值；字段不存在/模型未支持/只读占位时显示禁用输入框并呈现 `---`（或 placeholder `---`），不把 `---` 当作真实规则保存进后端。
4. 保存/重置语义：保存时将当前表单合并回 `BookSource` 原字段/原规则 JSON（保留未知键），沿用现有书源保存校验与中文错误提示，成功后刷新左侧列表与当前选中项；重置恢复当前源已保存值；切源/取消不污染其他书源。长表单在右栏内可滚动，6 个页签在窄屏可换行/横向滚动，不挤压保存/重置与（WIN-008 调整后的）规则校验区。
5. 验证：6 页签切换显示字段正确；已有真实 Legado 源（如「顶点小说」「台灣小說網 简体版」）能读出 `searchUrl/exploreUrl/ruleSearch/ruleExplore/ruleBookInfo/ruleToc/ruleContent/header/jsLib` 等 JSON 子字段；缺失/未支持字段显示 `---`；编辑保存后重新打开值保留且未知 JSON 键不丢失；坏 JSON/非法并发率有中文提示；窄屏 720×520 可滚动；不新增依赖、不改 `Cargo.lock`、schema v11 不变；Windows 真机逐页签复验。

**约束与边界**

- 遵守 `XY-DESIGN-005/006`、`XY-PLAN-016/017/021` 与最新整合原型；右栏保持纸墨风格，`SourceRuleForm.slint` 新文件 ≤400 行且不抬高 `app.slint` 行数门禁。
- 规则字段按 Legado JSON 原始键读写，不改变新引擎编译/执行语义；不新增依赖、不改 `Cargo.lock`、不新增 schema/迁移、不重写历史。
- 本次仅登记；「详情」页签具体字段待用户确认后再锁定映射。

**状态**：已实现·待 Windows 真机复核（2026-12-28；详情页签全部字段可编辑并保存，含 `canReName`；测试 `w_source_rules`/`source_rules_tests` 覆盖可编辑保存与未知键保留）。

## WIN-010（P1，字体下载）：内置字体下载失败，当前原因不明确

**现象**

在阅读设置字体页点击内置字体（思源宋体 / 霞鹜文楷 / 霞鹜文楷屏幕版）的「下载」，最终提示下载失败；用户侧无法看到具体失败阶段与原因，暂未知是网络、许可证还是校验问题。

**根因排查（代码核查，待真机日志进一步确认具体报错）**

- `crates/xy-reader-platform/src/fonts/spec.rs::official_builtin_specs` 中三款字体的 `download_url` 全部指向 `raw.githubusercontent.com` 或 `github.com/.../releases/download/...`，`license_url` 也全部是 `raw.githubusercontent.com`；在当前网络环境下 GitHub 域名常出现连接超时/被阻断，极易导致下载失败。
- 三款字体的 `mirrors` 当前均为空 `vec![]`，一旦主地址不可达没有任何备用源；与 `XY-PLAN-015` “支持应用内镜像源”的规划不一致。
- `apps/reader-desktop/src/bindings/fonts.rs::fetch_and_install_builtin` 会**单独再下载许可证**（`license_url`，raw.githubusercontent.com），即使字体主文件下载成功，许可证阶段失败也会使整个安装失败（错误前缀「许可证下载失败」）。
- 下载使用单线程顺序尝试，`FONT_FETCH_TIMEOUT_MS = 120_000`，主地址超时时用户长时间只能看到进度/等待；失败仅写入 `FontStatus::Failed` 与 stderr，UI 只显示 `下载失败：<message>`，缺少可诊断的阶段、URL、HTTP 状态/网络错误信息，导致用户侧“原因未知”。
- 可能的其他失败分支：响应非 2xx、超过 64 MiB 上限、SHA-256/字体包校验不匹配、下载目录不可写/磁盘空间不足；需真机日志区分。

**修复方案**

1. 镜像与许可证容错：
   - 为三款内置字体配置可用镜像列表（如 `cdn.jsdelivr.net/gh/...` / 镜像站等，落地前逐条实测可达性与 SHA-256），保持主地址 + 镜像按序回退；在设置/字体页提供「应用内镜像源」配置项（自定义镜像前缀或地址，留空用默认列表），符合 `XY-PLAN-015`。
   - 将三款字体的 OFL 许可证文本随应用资源内置（或在 spec 中内嵌文本），不再把 `raw.githubusercontent.com` 许可证下载作为安装必需网络步骤；若保留在线许可证则失败时回退内置文本并记录告警，不带崩字体安装。
2. 失败诊断与文案：
   - `FontTransport::fetch` / `fetch_and_install_builtin` 记录结构化失败阶段（初始化客户端/主地址请求/镜像尝试/HTTP 状态/超时/大小上限/许可证/哈希校验/落盘），stderr 输出不含敏感信息的技术细节；UI 展示中文安全原因（如「字体下载失败：网络连接失败，请检查网络或切换镜像源」「字体校验失败」），并在诊断页/日志中可查看最近字体下载失败详情。
   - 每个候选地址设置合理连接/总超时与单次大小上限，失败后继续尝试下一镜像；避免主地址长时间卡住无反馈，保留进度/重试状态并允许再次点击重试。
3. 下载正确性：保持现有 SHA-256 校验与 `.part` 原子落盘逻辑；校验镜像返回内容不匹配该字体哈希时自动换下一个镜像，不安装坏文件；不改变系统字体默认与用户已导入字体。
4. 验证：模拟主地址超时/404/非 2xx + 镜像可用时回退成功；许可证地址不可达时使用内置许可证安装成功；所有镜像失败时显示明确中文原因且可在诊断日志看到阶段；哈希不匹配拒绝安装并尝试下一镜像；取消/重试/进度状态正常；Windows 真机在本地网络下完成三款字体至少一款下载安装并重启后仍为 Ready；不新增依赖/不改 `Cargo.lock`/schema v11。

**约束与边界**

- 遵守 `XY-PLAN-015`（内置优先、按需下载、SHA-256 校验、应用内镜像源）、`XY-ARCH-005/007/008/011`、`XY-DESIGN-006`、`XY-PLAN-016/017/021` 与最新整合原型。
- 不内置字体文件本身（仅可内置许可证文本），不新增依赖/不改 `Cargo.lock`、不改 schema、不重写历史；镜像 URL 需实际验证后再固化，不伪造可用性。

**状态**：已登记·待统一修复（2026-12-28；具体报错待真机日志确认）。

## WIN-011（P2，Windows 平台/文件对话框）：导入书源等文件选择操作时弹出 PowerShell 控制台窗口

**现象（2026-12-30 Windows 真机）**

在书架页点击「导入书源」并打开本地文件选择对话框时，屏幕先出现一个标题为 `...\v1.0\powershell.exe` 的控制台窗口（深蓝底），文件对话框叠在其上；见截图 `win011_import_source_powershell.png`。关闭对话框后控制台窗口才退出。

**根因（代码核查）**

- Windows 文件对话框当前通过外部启动 PowerShell 脚本调用 `System.Windows.Forms.OpenFileDialog` 实现：`crates/xy-reader-platform/src/files_dialogs.rs` 的 `pick_files`、`pick_save_path`、`pick_directory` 三处均为 `Command::new("powershell").args(...).output()`。
- 字体选择器 `crates/xy-reader-platform/src/fonts/picker.rs::windows_pick` 同样通过 `powershell` 调用 `OpenFileDialog`。
- 主程序是 Windows GUI 子系统（`windows_subsystem = "windows"`），但创建子进程时未设置 `CREATE_NO_WINDOW` 创建标志，Windows 会为 `powershell.exe` 分配新的控制台窗口，导致所有走 PowerShell 的文件/目录/字体选择入口都会闪现控制台窗口；导入书源只是用户当前触发到的入口。

**修复方案**

1. 在 `xy-reader-platform` 增加 Windows 专用隐藏控制台命令构造辅助（例如 `windows_command(program)`），对 `create_flags` 设置 `CREATE_NO_WINDOW`（`0x0800_0000`，使用 `std::os::windows::process::CommandExt::creation_flags`），统一用于 `files_dialogs.rs` 的 `pick_files`/`pick_save_path`/`pick_directory` 与 `fonts/picker.rs` 的 `windows_pick`。
2. 不改 PowerShell 对话框的参数、STA 模式、UTF-8 输出与取消语义；保持现有返回路径、过滤器和错误映射不变。
3. 验证：Windows 真机触发导入书源文件选择、保存路径、目录选择、字体选择四个入口时均不再出现 `powershell.exe` 控制台窗口，文件对话框正常置前并可选择/取消；其余平台（Linux zenity/kdialog、macOS osascript）路径不受影响。
4. 自动化：Windows 代码路径需保证 `cfg(target_os = "windows")` 编译通过，并对隐藏命令构造的创建标志做单元测试（非 Windows 平台可只在条件编译下校验常量/封装函数，Linux/macOS 测试保持通过）。
5. 后续可选优化：若后续 Windows 真机发现 PowerShell 对话框启动慢/窗口样式不统一，再评估迁移到原生 `IFileOpenDialog`，本轮先做最小隐藏控制台修复。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-PLAN-016/017`；复用现有 `windows`/`windows-sys` 依赖，不新增依赖、不改根 `Cargo.lock`/桌面 `Cargo.lock`（字体选择器与文件对话框均不引新 crate）。
- 不改业务逻辑、schema、UI 组件与打包配置；本轮仅登记，待用户确认后统一修复。

**状态**：已实现（2026-12-30，方案见 [`XY-PLAN-028`](../../../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md)，实施记录见 [`XY-IMPL-085`](../../../engineering/XY-IMPL-085_Windows真机第二批问题修复与WebView组件构建实施记录_v1.0.md)）·待 Windows 构建与真机复核。

## WIN-012（P2，发现页布局/交互）：发现页书源分组收进「书源管理」菜单，右栏分类改为单行选择器 + 三行滚动悬浮面板

**现象/需求（2026-12-30 Windows 真机，用户确认）**

发现页当前布局见截图 `win012_discover_group_and_category_layout.png`：

1. 左侧卡片搜索框下方直接铺开大量书源分组圆角标签（「全部 / AI / API / R18 / TXT下载 / js失效 / pupa精选 / 下载书源 / 书廊 / 发现 / 发现失效 / 囧渊 …」等），占用左栏大量高度；右上角为独立的「管理书源」按钮。
2. 右侧「得奇小说」卡片内分类标签以多行网格展开，占满右栏首屏，分类下面看不到对应分类的书籍列表。

**用户要求**

1. 把发现页里的「书源管理」改成菜单入口：将左侧搜索框下方的全部分组放进该菜单，原位置的分组区域删除（不再在左栏平铺分组标签）。
2. 右栏分类区域高度改为一行；右侧提供下拉入口，点击后展开一个悬浮面板，面板约显示三行分类，超出部分可滚动查看。
3. 点击某个分类后，下拉框自动收起，下面显示该分类对应的书籍列表。

**初步根因（待实现阶段核对）**

- `apps/reader-desktop/ui/components/DiscoverPanels.slint::DiscoverSourcesPanel` 当前直接在 `ScrollView` 内平铺分组标签，作为左栏内容的一部分，没有收进菜单/浮层。
- `DiscoverPage` 右上角「管理书源」是独立触发入口，没有承载分组切换。
- 右栏分类标签当前直接铺在书籍列表上方（多行流式/网格布局），没有做单行选择器 + 悬浮下拉面板；分类区域占据首屏高度，导致书籍列表落到首屏以下。

**修复方案（待与用户确认细节后统一实现）**

1. 左栏清理：删除搜索框下方的分组标签区域；搜索框保留原输入/回车搜索行为。左栏聚焦书源列表/当前源卡片，滚动只服务于书源内容。
2. 书源管理菜单：右上角「管理书源」入口改为菜单/下拉浮层（保留原「管理书源」管理页跳转能力，同时菜单内承载原分组列表：全部+各分组，支持当前分组高亮、选择后切换/过滤左侧书源、点击外部/选择后关闭）。菜单高度限制并支持滚动，窄屏不溢出窗口；交互不遮挡主内容、不穿透点击。
3. 右栏分类选择器：
   - 分类区域固定为一行高度，显示当前选中分类 + 右侧下拉按钮（展开/收起指示）。
   - 点击下拉按钮/选择器展开悬浮面板，面板高度约 3 行分类标签，超出可滚动；支持滚轮/拖动滚动条，窄屏不超出窗口可用高度。
   - 点击某个分类后立即选中、收起悬浮面板，右栏下方加载/展示对应分类书籍列表；切分类时重置分页/滚动并展示加载/空/失败态。
   - 分类悬浮面板位于书籍列表之上但不推动列表布局（浮层定位），点击外部自动关闭、不穿透底层点击。
4. 不改变发现源抓取/解析后端逻辑、分类与书单数据结构、书源数据口径；仅调整发现页 UI 布局与交互接线。
5. 验证：
   - 左栏不再出现分组标签；搜索框正常。
   - 「管理书源」菜单可打开/关闭，原分组完整可见且可滚动，选择分组后左侧书源列表按分组刷新/过滤，原管理书源入口仍可进入管理页。
   - 右栏分类只占一行高度，首屏下方可见书籍列表；下拉悬浮面板约 3 行高度且可滚动；选择分类后下拉关闭并展示对应书籍；切分类、刷新、空/失败态正常；宽屏 1280×800 与窄屏 720×520 不溢出/不遮挡。
   - `ui_gate`/`engine_gate` 与现有桌面测试通过，不新增依赖、不改 `Cargo.lock`/schema，不抬高 `app.slint` 行数门禁。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-005/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；纸墨风格不变。
- 实施前需确认：原「管理书源」按钮是仅改成分组菜单、还是菜单内同时保留「管理书源」跳转项；以及分组选中后的确切过滤口径（按书源分组过滤左栏书源，是否保留「全部」）。
- 本轮仅登记，不改业务代码/UI/依赖/schema。

**状态**：已实现（2026-12-30，方案见 [`XY-PLAN-028`](../../../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md)，实施记录见 [`XY-IMPL-085`](../../../engineering/XY-IMPL-085_Windows真机第二批问题修复与WebView组件构建实施记录_v1.0.md)）·待 Windows 构建与真机复核。

## WIN-013（P1，四主页面顶部栏/首页错误区）：删除四页顶部「星阅 / 页面」面包屑，标题上移与「读」头像对齐，首页标题下大块错误文本删除

**现象/需求（2026-12-30 Windows 真机，用户确认）**

1. 书架、发现、订阅、首页四个主页面顶部都有一行面包屑「星阅 / 书架」「星阅 / 发现」「星阅 / 订阅」「星阅 / 首页」（`AppTopBar`），占用了顶部高度；用户要求四个页面的这组面包屑都删除。
2. 删除面包屑后，各页面标题（如「首页」「发现」）上移，标题上下位置与右上角圆形「读」头像图标垂直居中对齐。
3. 标题所在行右侧的元素（例如发现页标题行右侧的「管理书源」等页面操作控件）移到「读」头像图标的下一行。
4. 首页标题下方出现一大块连续错误文本，内容为大量「xxx：书源规则未匹配」拼接并自动换行，占满几乎整个首屏（见截图 `win013_topbar_breadcrumb_and_home_error_block.png`）；用户要求删去该大块区域。

**根因（代码核查）**

- `apps/reader-desktop/ui/components/AppTopBar.slint` 固定渲染面包屑「星阅 / {page-title}」+ 右侧「读」头像，四个主页面共用；页面自身又在内容区顶部再次显示大标题（如 `HomePage.slint` 的「首页」、`DiscoverPage.slint` 的「发现」），形成顶部两层标题/占用高度。
- 标题行右侧控件由各页面各自放在标题 `HorizontalLayout` 中（如 `DiscoverPage.slint` 的「管理书源」按钮），需要随新顶栏布局移到「读」图标下方一行。
- 首页的大块文本来自 `HomePage.slint` 的 `if root.error != ""` 错误横幅：`root.error` 被传入聚合后的多处失败原因，其中大量来源返回 `SourceErrorKind::Rule`（「书源规则未匹配」），整串文本在无高度上限的 `Rectangle`/`Text` 中 `word-wrap` 铺开，导致占满首屏；该横幅把诊断明细直接暴露在首页标题下方，既非用户可读摘要也破坏首页布局。

**修复方案（待统一实现）**

1. 顶部栏与四页标题：
   - 调整 `AppTopBar`，四个主页面不再渲染「星阅 / 页面」面包屑；保留右侧「读」头像按钮及其账户菜单交互（位置/尺寸不变）。
   - 将各主页面大标题上移到原顶部栏行，与「读」头像垂直居中对齐；标题字体/层级/纸墨配色保持现有设计规范。
   - 将原标题行右侧的页面操作控件（发现页「管理书源」等，实施时逐页核对书架/订阅/首页）统一移动到「读」头像下方一行，右对齐，不挤压标题；窄屏与宽屏均不溢出。
   - 阅读页沉浸模式、维护页/书源页/其他子页面是否保留面包屑或返回栏按原规范处理，仅调整四个主页面。
2. 首页错误大块：
   - 删除 `HomePage.slint` 标题下方直接展示 `root.error` 长文本的大块错误横幅，首页不再铺开「书源规则未匹配」明细。
   - 如需保留失败提示，改为非占位的轻量摘要/可跳转诊断入口或 toast（仅显示数量和简短中文提示，不泄漏/不铺开逐源代码明细），具体形态实施前确认；不改变首页卡片/统计/列表布局。
   - 保留诊断页/维护页现有的失败详情查看能力，避免误删诊断数据链路。
3. 不改业务逻辑、书源解析、发现/首页数据统计与 schema；不改依赖与 `Cargo.lock`；不新增字体/SVG 依赖；`app.slint` 行数门禁不抬高。
4. 验证：
   - 书架、发现、订阅、首页无「星阅 / xxx」面包屑；页面标题与右上角「读」头像上下居中；原标题右侧操作控件在「读」头像下方一行且可点击。
   - 首页标题下方不再出现大块错误文本/首屏不被占满，首页卡片列表正常显示；如保留摘要提示，其文案/入口清晰且不遮挡内容。
   - 宽屏 1280×800、窄屏 720×520 与高 DPI 下标题/操作区/头像不重叠、不截断。
   - `ui_gate`/`engine_gate`、桌面 `cargo check --tests` 与现有测试通过；Windows 真机复验四主页面与首页错误场景。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-004/005/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型；涉及原型与顶部栏规范时同步更新对应 UI 文档。
- 实施前待确认：首页错误摘要是否需要保留（保留时采用摘要/toast/诊断入口中的哪种形态）；各主页面标题行右侧操作控件清单以代码核对为准。
- 本轮仅登记，不改业务代码/UI/依赖/schema。

**状态**：已实现（2026-12-30，方案见 [`XY-PLAN-028`](../../../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md)，实施记录见 [`XY-IMPL-085`](../../../engineering/XY-IMPL-085_Windows真机第二批问题修复与WebView组件构建实施记录_v1.0.md)）·待 Windows 构建与真机复核。

## WIN-014（P2，搜索页/原型还原）：搜索页面结构与交互明显偏离最新整合原型

**现象（2026-12-30 Windows 真机，用户指出）**

当前搜索页见截图 `win014_search_page_mismatch.png`：顶部为返回 + 大标题「搜索」+ 副标题「发现 / 搜索」；搜索框内右侧追加「搜索」按钮；下方有固定说明文字、绿色「正在搜索...」状态条和一块大的空态面板；宽屏右侧还有「从左侧搜索结果选择一本书」占位详情面板。

**与原型逐项对比（`docs/design/ui-prototype-paper-ink-integrated-v1.html#view-search`）**

| 区域 | 整合原型 | 当前实现 | 偏差 |
|---|---|---|---|
| 顶栏 | 返回按钮 + 页面标题「搜索」；右侧「精确搜索」和「分组筛选」两个图标按钮 | 返回 + 标题「搜索」+ 副标题「发现 / 搜索」；无精确搜索、无分组筛选按钮 | 缺失精确搜索/分组筛选两个原型交互入口；多了原型的副标题 |
| 搜索区 | 大搜索框（图标、占位符「输入书名、作者或关键词…」、清空按钮）+ 下方搜索历史 chips 与「清空历史」 | 细长搜索框 + 右侧「搜索」按钮；无清空按钮、无搜索历史 | 缺少搜索历史和清空历史；清空按钮缺失；按钮形态与原型不一致 |
| 状态栏 | `stream-bar`：spinner + 状态文本 + 搜索范围提示 | 固定说明句 + 独立绿色圆角状态条 | 多了说明句；状态条样式与原型不一致 |
| 结果流 | 单栏结果列表面板；空态在列表内显示「没有找到相关书籍 / 换个关键词，或调整分组筛选 / 精确搜索。」 | 宽屏变为左结果列 + 右详情占位双栏；空态/加载态在不同位置重复显示「正在搜索…」和说明 | 多出右侧占位面板；加载/空态层级与文案不对齐原型 |
| 空态/加载态 | 状态由 stream-bar 承载，结果空态只显示无结果文案 | 大空态面板内重复显示「正在搜索…」「搜索需要已启用的在线书源；当前示例书源仅用于本地阅读验证。」 | 重复状态、文案与原型不一致，首屏被大空态块占据 |

**根因（代码核查）**

- `apps/reader-desktop/ui/pages/SearchPage.slint` 当前实现仅保留简化版搜索框 + 说明文字 + 状态条 + 单个结果/空态面板，未实现原型中的「精确搜索」「分组筛选」「搜索历史 / 清空历史」「清空输入」等交互；标题下硬编码了「发现 / 搜索」副标题。
- `apps/reader-desktop/ui/app.slint` 在路由 2 的宽屏布局中将 `SearchPage` 与右侧详情/`EmptyPane` 并排，增加原型中不存在的「从左侧搜索结果选择一本书」占位面板，导致搜索页整体比例与原型不一致。
- `SearchPage.slint` 的状态提示与错误/加载消息重复渲染（状态条 + 空态面板文案），且硬编码示例书源说明。
- 原型参考：`docs/design/ui-prototype-paper-ink-integrated-v1.html` 的 `#view-search`（约 2177 行）、搜索历史渲染（约 3714 行）、精确搜索/分组筛选逻辑（约 3726–3753 行）。

**修复方案（待统一实现，需确认设计口径）**

1. 按原型还原搜索页顶部行：返回按钮 + 标题「搜索」（删除「发现 / 搜索」副标题）；右侧补回「精确搜索」「分组筛选」两个图标按钮及各自浮层/状态高亮与无障碍标签。
2. 搜索输入区按原型改为大搜索框（左侧搜索图标、占位符、右侧清空按钮），支持回车搜索；确认是否保留单独的「搜索」按钮（原型无此按钮，若保留需作为明确产品改动记录并同步原型/UI 规范）。
3. 补回搜索历史：展示最近搜索 chips（最多 10 条），点击即搜索，提供「清空历史」；历史持久化口径与现有关闭/重进保留策略核对后接入，空历史显示「暂无搜索历史」。
4. 状态/结果区按原型收敛为单栏结果面板：状态条统一承载 spinner + 状态文案 + 搜索范围提示；空态在结果面板内显示原型文案「没有找到相关书籍 / 换个关键词，或调整分组筛选 / 精确搜索。」；加载态不要同时在状态条与面板重复大字「正在搜索…」，删除固定说明句和示例书源硬编码说明。
5. 宽屏右侧详情面板：需用户确认是保留桌面分栏增强还是严格按原型单栏；若保留，应将空态/选中态与原型搜索页视觉分隔清楚并在 UI 设计规范中登记；若严格还原原型，则搜索路由只保留单栏结果，详情按窄屏/路由进入或作为可选后续。
6. 不改搜索后端调度、书源请求、结果数据与缓存逻辑；不新增依赖/不改 `Cargo.lock`/schema；不抬高 `app.slint` 行数门禁。
7. 验证：1440×900/1280×800/720×520 下搜索页顶栏、搜索框、历史、状态条、结果列表/空态/加载态与原型逐项对齐；精确搜索与分组筛选可切换并影响搜索结果状态；清空输入、清空历史、回车搜索可用；Windows 真机复验并记录截图。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-005/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与最新整合原型。
- 实施前待确认：是否严格删除宽屏右侧详情分栏、是否保留搜索按钮、搜索历史的持久化范围。
- 本轮仅登记，不改业务代码/UI/依赖/schema。

**状态**：已实现（2026-12-30，方案见 [`XY-PLAN-028`](../../../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md)，实施记录见 [`XY-IMPL-085`](../../../engineering/XY-IMPL-085_Windows真机第二批问题修复与WebView组件构建实施记录_v1.0.md)）·待 Windows 构建与真机复核。

## WIN-015（P1，搜索体验/流式结果）：搜索「遮天」长时间停留在「正在搜索…」，应边搜索边逐步显示结果

**现象（2026-12-30 Windows 真机，用户反馈）**

在搜索页输入「遮天」发起搜索后，页面一直停留在「正在搜索…」状态和加载空态面板，迟迟不出现任何结果；见截图 `win015_search_streaming_results.png`（左侧搜索框、绿色「正在搜索...」状态条和下方大块加载空态）。用户期望多源搜索应一边搜索一边显示已返回的结果，而不是等所有源都结束后一次性展示。

**根因（代码核查）**

1. 底层引擎已实现流式批次能力：`crates/xy-reader-source/src/search_batch.rs::search_batch_with_updates` 通过 `mpsc::UnboundedSender<SearchBatchUpdate>` 在源完成或达到 `batch_window_ms`（100–200ms）/`batch_max_items` 时持续发出增量批次，最后一源完成时发 `final_batch`；`SearchBatchUpdate` 已包含新增 `items`、`completed_sources`、`total_sources`。
2. 但同步包装 `crates/xy-reader-source/src/sync.rs::search_batch` 调用的是无更新通道的 `self.engine.search_batch(...)`，只返回最终 `SearchBatchOutcome`；没有暴露 `search_batch_with_updates` 的流式回调/接收端。
3. 应用层 `crates/xy-reader-app/src/search/usecases/search_books.rs::SearchBooks::execute` 调用 `BookDiscoveryPort::search_books` 同步阻塞等待全部源结果；桌面 `apps/reader-desktop/src/composition/native_source/discovery.rs` 的 `search_books` 走 `SyncSource::search_batch`；`apps/reader-desktop/src/bindings/search.rs::run_search` 只在后台任务返回最终 `Ok(SearchBooksResult)` 后才调用 `apply_search_result` 并更新 `search_results`。
4. 因此搜索期间 UI 只有 `SearchState::Loading`；在启用大量书源且部分源超时/慢响应时，必须等待最慢源到达单源/批次超时才能结束，用户看到长时间「正在搜索…」，首个成功源的结果也无法及时展示。

**修复方案（待统一实现）**

1. 打通流式搜索链路：
   - 在 `xy-reader-source` 的同步端口/引擎适配层暴露流式搜索接口（如 `search_batch_streaming`，返回接收 `SearchBatchUpdate` 的通道或提供回调），内部调用 `search_batch_with_updates`；保留现有同步 `search_batch` 供 CLI/测试等不需要流式的调用方。
   - 在 `BookDiscoveryPort` / 原生书源适配器（`NativeBookDiscovery`）增加流式搜索入口，将每批 `SearchBatchUpdate`（新增结果、已完成源数/总源数、是否最后一批）上报给应用层；不改变既有书源编译、调度、去重与健康记录口径。
2. 应用层搜索状态增量合并：
   - `SearchBooks`/`BookSearchFeature` 增加增量结果合并接口：按当前 `query`/代次累积批次 items，按既有 `book_url` 去重（与引擎去重口径一致），记录总源数/已完成源数；每批到达时更新 `SearchState` 的可见结果（建议新增 `Streaming { items, completed, total, failures }` 或复用 `Partial` 并保留阶段信息）。
   - 首批结果到达时立即从 `Loading` 切为可展示结果；后续批次持续追加；全部完成后按既有聚合规则收敛为 `Ready` / `Partial { items, failures }` / `Empty` / `Error`，失败源不阻塞其他源结果展示。
3. 桌面绑定与 UI：
   - `apps/reader-desktop/src/bindings/search.rs::run_search` 发起后台搜索后接收流式批次，后台线程通过 UI 事件/通道把批次投递回主线程，按代次 token 丢弃过期搜索结果；结果列表实时追加（可加短暂 UI 合并/节流，如 100ms，避免每源一次重绑导致闪烁）。
   - 搜索状态区显示进度（如「搜索中 3/12 源」+ 已有结果数）；结果列表在搜索过程中即可浏览/选择（若详情加载依赖最终结果列表，至少先展示标题/作者/来源，完成后再更新完整性），新搜索/关闭页面时取消旧搜索并清理旧批次。
   - 搜索结束前已返回的结果不得被最终批次清空；最终批次同样按去重后一次合并，失败摘要沿用现有中文安全文案。
4. 超时与取消：
   - 保留单源超时与全局调度上限；新关键词/关闭搜索时通过取消令牌或代次丢弃后续批次，后台任务不得继续向新结果追加。
   - 若某源长时间无返回，其他源已返回的结果仍应及时可见，不等待最慢源。
5. 验证：
   - 单元/集成：多源夹具中源 A 立即成功、源 B 延迟 2s、源 C 失败时，UI 在源 A 完成后先看到其结果，源 B 完成后再追加，最终状态 `Partial` 保留 A/B 结果与 C 失败；新搜索触发后旧批次被丢弃；同 `book_url` 跨源只保留一条；全部失败/空结果/取消路径正确。
   - 桌面 `cargo check --tests --offline`、根 `cargo test --workspace --offline`；Windows 真机输入「遮天」：短时间内先出现已返回源的结果，状态显示进度，随后持续补齐；慢源或失败源不阻塞已返回结果；切换关键词无旧结果串入。
   - `engine_gate.py`/`ui_gate.py` 0/0；不新增依赖、不改 `Cargo.lock`/schema。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-005/006`、`XY-SPEC-001/003/004`、`XY-PLAN-016/017/021` 与 `XY-PLAN-023` 既有五段管线/调度/超时语义。
- 不改书源规则解析、HTTP 客户端、数据库 schema 与根/桌面 `Cargo.lock`；保留现有同步搜索 API 兼容测试与 CLI 使用。
- 与 WIN-014（搜索页原型对齐）联动实施：流式结果展示布局按最新整合原型/届时确认的搜索页方案落地。
- 本轮仅登记，不改业务代码/UI/依赖/schema。

**状态**：已实现（2026-12-30，方案见 [`XY-PLAN-028`](../../../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md)，实施记录见 [`XY-IMPL-085`](../../../engineering/XY-IMPL-085_Windows真机第二批问题修复与WebView组件构建实施记录_v1.0.md)）·待 Windows 构建与真机复核。

## WIN-016（P2，书架交互/右键菜单）：书架书籍项右击应弹出对应操作菜单

**现象/需求（2026-12-30 Windows 真机，用户反馈）**

书架页面书籍卡片右击时，需要出现对应上下文菜单选项，便于直接对目标书籍执行操作（不依赖顶部/悬浮按钮）。

**用户补充（2026-12-30）**：

- 真机右击书籍卡片实际没有出现菜单选项；
- 书籍卡片左键连续点击两次（双击）打开书籍，进入阅读页面；
- 右键菜单第一项增加「打开」选项，左键点击进入阅读页面。

**现状核查（代码核查）**

- `apps/reader-desktop/ui/pages/BookshelfPage.slint::ShelfBookCard`（约 157 行）已声明 `if !root.selection-mode : ContextMenuArea { Menu { ... } }`，菜单项为：
  - 「阅读」→ `open-book()`
  - 「查看详情」→ `open-detail()`
  - 「书籍信息」→ `open-info()`
  - 「置顶 / 取消置顶」→ `pin-book()`
  - 「删除」→ `delete-book()`
- 组件通过 `BookshelfPage`（约 541 行）实例化，回调已接到页面级 `open-book`/`open-detail`/`open-shelf-info`/`pin-book`/`delete-shelf-book`；选择模式（`selection-mode`）下有意不弹右键菜单。
- 因此菜单声明与回调接线已存在；若 Windows 真机右击无菜单，问题应在事件命中/层级遮挡或 Slint `ContextMenuArea` 与同卡片 `DragArea`/`TouchArea` 的事件冲突（`DragArea` 内 `TouchArea` 铺满卡片，`ContextMenuArea` 声明在其前，需核实 Slint 桌面后端右键事件路由与 z-order/命中），也可能是用户期望将部分当前菜单外的操作纳入菜单或菜单样式/位置需贴合纸墨风格。

**修复方案（待统一确认与实现）**

1. 在 Windows 真机复现右击书架卡片：确认是否无菜单、菜单被卡片内 `DragArea`/`TouchArea` 吞掉、或菜单出现但缺少期望操作项；据此修复事件路由（如把 `ContextMenuArea` 置于卡片顶层/调整命中顺序，或改为卡片根 `TouchArea` 的右键 `pointer-event` 手动弹出自定义菜单），保证左键单击阅读/拖拽、选择模式多选与右键菜单互不冲突。
2. 菜单操作项维持或补全对目标书籍的对应操作：阅读、查看详情、书籍信息、置顶/取消置顶、删除（删除继续走现有二次确认/确认弹窗，不直接删除）；如后续需要移分组/换源等，按架构与 UI 规范另确认，不擅自扩张。
3. 菜单使用应用统一纸墨菜单样式/中文文案、可键盘 Esc 关闭、点击外部关闭、不穿透点击底层卡片；横竖屏/窄屏边界不被裁切。
4. 不改书架数据模型、排序/置顶/删除业务语义与 schema；不新增依赖/不改 `Cargo.lock`；不抬高 `app.slint` 行数门禁。
5. 验证：Windows 真机右击任意书架书籍卡片弹出菜单，五项操作分别触发阅读/详情/信息/置顶切换/删除确认；右键空白区域不弹出或按现有设计处理；选择模式下不弹右键菜单且可正常多选；左键打开、拖拽排序/跨分组不受影响；`ui_gate`/`engine_gate` 与桌面检查通过。

**约束与边界**

- 遵守 `XY-ARCH-005/007/008/011`、`XY-DESIGN-005/006`、`XY-PLAN-016/017/021` 与最新整合原型；若原型未定义右键菜单，以现有菜单项为最小集合并在实现记录中说明。
- 实施前待确认：右击无菜单是 Windows 独立问题还是所有平台；菜单是否需要增加「移动分组/换源」等额外项。
- 本轮仅登记，不改代码/UI/依赖/schema。

**状态**：已实现（2026-12-30，方案见 [`XY-PLAN-028`](../../../plan/XY-PLAN-028_Windows真机第二批问题修复方案_v1.0.md)，实施记录见 [`XY-IMPL-085`](../../../engineering/XY-IMPL-085_Windows真机第二批问题修复与WebView组件构建实施记录_v1.0.md)）·待 Windows 构建与真机复核。

## WIN-017（P1，书源规则解析）：711 条真实书源解析不出来

**现象（2026-12-30 `build-win-002` 真机反馈）**：导入 `reader-book-sources-20261230-195109.json`（711 条，686 文本/25 非文本）后大量书源解析/搜索失败。

**根因**：`xy-reader-rule` 不支持 Legado 常用 CSS 索引伪类与别名、裸 JS 被当 CSS 报错、`||` 不允许 CSS+JS 兜底混用；样本中 199 条 `css_invalid`、31 条 `connector_disallows_js_regex`、23 条 `unsupported_field`、27 条 `xpath_unsupported` 等。

**修复方案**：扩展 `exec/css.rs`（`:eq/:gt/:lt/:first/:last`、`:containsOwn`/`:matchesWholeOwnText`）、`compile_parts.rs`（裸 JS 识别）、`connectors.rs`（`||` 允许非 JS+JS 兜底）；不支持字段保持真实失败。详见 [`XY-PLAN-029`](../../../plan/XY-PLAN-029_Windows真机第三批问题修复方案_v1.0.md)。

**状态**：已实现（Search 可编译 685/711）·待 `build-win-003` 真机复核。

## WIN-018（P1，WebView2 组件）：组件安装后不起作用

**现象**：WebView 验证组件不起作用，挑战页仍失败。

**根因**：官方发布物为 zip（exe+DLL），旧安装只复制 exe；求解后的 `cf_clearance` Cookie 与 WebView UA 未在重放/同域请求中保持。

**修复方案**：`install_component_bundle` 支持 zip 解压安装 exe+DLL；sidecar/ChallengePage 输出 `user_agent`；`NetClient` 按 origin 记录并重放求解 Cookie 与 UA。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-019（P1，性能）：UI 太卡顿

**现象**：发现/搜索操作明显卡顿，长耗时只显示少量书籍。

**根因**：发现页源/分类/书单加载在 UI 主线程同步网络；左栏一次渲染数百条源；搜索引擎 4 在途源、编译缓存 64。

**修复方案**：发现加载全部后台化+代次丢弃；发现源首屏 36 条可加载更多；引擎并发 32、每主机 32、缓存 1024、默认超时 15s；搜索单源 ≤8s、总 15s。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-020（P1，发现/UI）：分类区单行多胶囊+右侧展开面板

**需求**：分类区只占一行，多个分类排在这一行，排不下时右侧展开按钮唤出悬浮面板；面板随分类行数向下增高、最多约 5～6 行后滚动；默认分类为第一排第一个；点击分类后面板消失并加载对应书单。

**修复方案**：固定单行多 `DiscoverChip`+右侧 `⌄`；悬浮面板按宽度估算列数、`FlexboxLayout wrap` 多行、`min(5, rows)` 限高并内部滚动；`finish_categories` 自动选中首个分类并加载书单；`PaperIcon` 缺 `▾` 映射导致方框，改用 `⌄`。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-021（P1，发现/数据）：书单一次 20 本

**现象**：发现页耗时很长只显示两本书。

**根因**：`BOOK_PAGE_SIZE=2`。

**修复方案**：改为 20；保留分页与“加载更多”；`o_explore` 测试更新。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-022（P2，发现/UI）：书源卡片没有文字

**现象**：发现页书源卡片缺少文本类文字信息。

**修复方案**：发现源列表过滤非文本与空 `exploreUrl` 源；`SourceCompactRow` 明确宽度跟随布局显示名称、分组、类型两行文本；右栏书单卡继续显示书名/作者/类型。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-023（P2，订阅/UI）：订阅页有两个标题

**现象**：订阅页出现两个“订阅”标题。

**修复方案**：宽屏 `SubscriptionWorkspace` 删除页内大标题，仅保留顶栏标题与右对齐“添加订阅”按钮。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-024（P1，搜索/UI+性能）：搜索页布局不对、搜索很慢

**现象**：搜索页与原型不符；搜索书籍很慢。

**修复方案**：搜索路由隐藏 `AppTopBar` 且 `page-top=0`，`SearchPage` 自带返回/标题/精确搜索/分组按钮并去掉 idle 大空态；搜索总时限 15s 取消尾部慢源并保留流式已返回结果，桌面提高并发与缓存、缩短单源超时。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## WIN-025（P2，发现/UI）：右上菜单显示“书源管理”且图标成正方形

**现象**：发现页菜单显示为“书源管理”文字且图标变方框；应只有一个三点菜单图标。

**修复方案**：右上改为独立 `PaperIconButton(glyph="⋯", description="更多", size=34)`，配合 `PaperIcon` 已支持的三点路径；菜单内容保持“管理书源…”+分组。详见 `XY-PLAN-029`。

**状态**：已实现·待 `build-win-003` 真机复核。

## 修复进展（2026-12-28 第一批）

按 `XY-PLAN-022` 已实现 WIN-001、WIN-002、WIN-003、WIN-004、WIN-005、WIN-006、WIN-007、WIN-008、WIN-009、WIN-010（首版），均标“已实现·待 Windows 真机复核”，尚未关闭。WIN-009 已实现右栏六页签规则表单、规则 JSON 合并保留未知键、非法 JSON 页签只读保留原文、基础字段+规则字段单事务保存、草稿纳入未保存确认；详情页签全部字段可编辑并保存，含「允许修改作者名」（`canReName`）。

### 链路缺口进展（2026-12-28 第二批）

- `CHAIN-01`：已实现真实订阅文章正文抽取（feed 全文优先、无全文抓文章页并保守抽取；失败统一提示「无法提取正文，请打开原文」，不生成假段落；fixture 走夹具、真实失败不回落），桌面订阅打开改后台任务 + 加载/失败态。状态：**已实现·待真机复核**。
- `CHAIN-02`：已实现远程封面后台下载/校验/原子缓存/书架回填与失败/加载中纸墨占位；`CacheKind::Image` 统计与清理接入；失败记录诊断摘要。边界：详情/发现/订阅页面暂未新增图片封面控件。状态：**已实现·待真机复核**。
- `CHAIN-04`：已实现连接超时、http/https 代理（socks 显式 Unsupported）、deflate、DNS/TLS/连接超时/代理错误分类、最近网络失败摘要与维护页展示；zstd/multipart/WebView 未实现（按 `XY-ARCH-009` 1.0 保持占位/后续立项）。状态：**第一优先项已实现·待真机复核**。
- `CHAIN-05`：明确后置为独立阶段，不纳入当前批次（涉及排版核心内容模型、分页/缓存键与渲染层）。
