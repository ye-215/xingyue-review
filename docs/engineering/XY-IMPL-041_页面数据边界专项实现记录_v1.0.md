# XY-IMPL-041：页面数据边界专项实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-26 |
| 范围 | `apps/reader-slice/ui/`（发现页、书源面板、书单页、阅读页字体弹层/详情、字体目录结构、发现路由）、`apps/reader-slice/src/bindings/font_catalog.rs`、`src/main.rs`、`src/bindings/mod.rs` |
| 依据 | `XY-ARCH-008 v1.0` §3.1（Screen 只渲染 PageUiState、只发意图）、§5.2（Slint 属性/模型只由 Rust 注入，`.slint` 不写业务/数据访问）、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`XY-ARCH-007 v2.0` |
| 原则 | 只做页面数据边界与元数据投影，不新增后端业务、不改持久化与 schema；保留现有界面与主题 Token |
| 关联 | 关闭 `XY-IMPL-040 §3` 遗留项“页面直接访问全局投影（原 P1-3）”“紧凑断点（≤640）未实机验证” |

## 1. 背景与目标

`XY-IMPL-040` 完成 UI 架构审计整改后留下两项边界：`DiscoverPage`/`DiscoverPanels`/`ExploreBooksPage` 直接读写全局 `ExploreUi`；字体名称、版本、URL、SHA-256 等元数据硬编码在 Slint。本轮将二者分别收口为“Rust 注入属性/回调 + 路由装配层”和“Rust 唯一字体目录投影”，并补 Compact 断点实机复验。

## 2. 已实施项

### 2.1 Explore 页面边界收口

- **纯视图化 `components/DiscoverPanels.slint`**：移除 `ExploreUi` 导入。`SourceCompactRow` 新增 `callback activated()`；`DiscoverDetailPane` 新增 `selected-source-id/name`、`selected-categories`、`selected-categories-status/message` 入参及 `edit-source(string)`、`refresh-source(string)`、`open-category(string,string)` 回调，全部替换全局直读。
- **纯视图化 `pages/ExploreBooksPage.slint`**：移除 `ExploreUi` 导入。书单标题、来源名、书籍模型 `[ExploreBookItem]`、状态、消息、页码、是否可加载更多、加载中全部改为入参；`close-explore-books()`、`refresh-books()`、`retry-books()`、`load-more()`、`open-book(string)` 改为回调；保留 `embedded` 布局参数。
- **纯视图化 `pages/DiscoverPage.slint`**：重写为纯视图，移除 `ExploreUi` 导入。私有组件 `SourceEntryRow`、`GroupFilterRow`、`SourceEditorOverlay`、`DiscoverSourcesPanel` 全部改为 props/callbacks；导出 `DiscoverPage` 暴露发现源/分组/选中源/分类/书单/编辑态等注入属性与 18 个意图回调，宽屏双栏、窄屏单列、书单/编辑浮层的既有结构不变。
- **新增 `routes/DiscoverRoute.slint`**：作为发现路由装配层，仅在装配层绑定 `ExploreUi` 的 PageUiState（`entries`/`groups`/`books`/选中源/编辑态等）与全部回调，再传给纯组件 `DiscoverPage`；`app.slint` 的 route 13/14 改为挂载 `DiscoverRoute`（传 `layout-class`、`books-mode`）。
- **边界结果**：`ui/pages/DiscoverPage.slint`、`ui/pages/ExploreBooksPage.slint`、`ui/components/DiscoverPanels.slint` 中已无 `ExploreUi` 直读；`ExploreUi` 只在路由装配层接线。

### 2.2 字体目录元数据投影

- **新增 `ui/font_catalog.slint`**：定义 `ReaderFontItem`（index/name/meta/note/is-system/full-name/version/weight/size/coverage/license/license-url/source-url/download-url/sha256/detail-note），`ReaderUi` 新增 `reader-fonts: [ReaderFontItem]`。
- **新增 `src/bindings/font_catalog.rs`**：`reader_font_catalog()` 作为唯一字体目录（系统默认、思源宋体 2.003R、霞鹜文楷 1.530、霞鹜文楷屏幕版 1.530，含完整名/字重/大小/覆盖/许可证/来源链接/下载链接/SHA-256）；`install_font_catalog(&window)` 写入 `ReaderUi.reader-fonts`，`main.rs` 启动时注入；补单测校验顺序、内置字体版本/下载链接非空及 SHA-256 为 64 位。
- **Slint 侧切换为投影读取**：`app.slint` 把 `reader-fonts` 传入 `ReaderPage`；`ReaderPage` 的 `current-font-name` 由字体目录推导；`ReaderFontSettings` 由手写 4 项改为 `for font in fonts` 渲染，列表高度按 `fonts.length` 计算，系统字体按钮区分“使用/下载”，详情传 `fonts[detail-index]`；`ReaderFontDetail` 改为接收 `ReaderFontItem`，删除全部三元硬编码，预览与“下载直链/来源”判断改用 `font.is-system`。
- **边界结果**：字体名称、版本、URL、SHA-256 只存在于 Rust 字体目录；Slint 字体列表与详情不再保存业务元数据。

## 3. 验证结果

| 项 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=668 行；errors=0 warnings=0`（上限 760） |
| 静态边界检查 | `ui/pages/DiscoverPage.slint`、`ui/pages/ExploreBooksPage.slint`、`ui/components/DiscoverPanels.slint` 无 `ExploreUi` 引用 |
| `cargo check` | 通过，零错误 |
| `cargo test` | 通过：**20 passed / 0 failed**（新增 `bindings::font_catalog` 单测） |
| `cargo build` | 通过 |
| 桌面实测 1280×800 | 发现页宽屏空态 → 选择源显示分类 → 点分类进入内嵌书单 → 返回分类 → 打开“编辑发现源”弹窗正常 |
| Compact 实测 560×780 | 底栏五项导航；发现页单列 → 展开发现源内联分类 → 点分类进入整页书单；阅读设置 → 字体弹层显示 4 项（系统默认/思源宋体/霞鹜文楷/霞鹜文楷屏幕版/导入入口）→ 思源宋体详情完整显示名称/完整名/版本/字重/大小/覆盖/授权；字体弹层与详情正常 |
| 截图证据 | `docs/test/evidence/ui-data-boundary-20261226/`（9 张：宽屏发现 4 张、Compact 发现 3 张、Compact 字体 2 张） |

> Compact 复验说明：桌面切片常规最小窗口宽度为 720（`src/layout.rs` 与 `ui/app.slint`）。复验时临时将最小宽度放宽至 480 以触发 ≤640 Compact 断点，验证完成已恢复为 720；最终门禁与构建在恢复后的代码上重跑通过。

## 4. 未关闭与边界

- 本轮范围仅覆盖发现/分类书单/字体目录；其它页面的全局直读若仍存在，不属于本专项，另按架构边界切片处理。
- 字体按需下载、导入、系统字体枚举与缺字回退仍为 UI 表现层，不因本轮元数据投影而视为后端功能完成；按 `XY-PLAN-015` 后续 Phase 落地。
- 桌面 720×520 最小尺寸、`MaintenancePage` 固定滚动/卡片高度与尺寸/圆角字面量 Token 化等 `XY-IMPL-040 §3` 的 P2/P3 余项保持未处理。
- 未改数据库 schema、未改共享 Feature 端口、未新增网络与持久化行为。

## 5. 文档同步

- 新增本记录 `XY-IMPL-041`；`XY-IMPL-040 §3` 两项遗留标注“已由 XY-IMPL-041 关闭”。
- 更新 `00-项目文档总索引.md`（v4.61 与实现记录行）及 `docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.7.md` 补充行。
- 证据目录：`docs/test/evidence/ui-data-boundary-20261226/`。