# XY-IMPL-047：UI 改造 Phase 3 发现双栏定稿实现记录 v1.0

- **日期**：2026-12-26
- **状态**：已完成（Phase 3；待开始 Phase 4）
- **依据**：`XY-PLAN-016 v1.0（补充 6）`、`XY-ARCH-008`、`XY-DESIGN-005`、`XY-DESIGN-006`、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- **证据**：`docs/test/evidence/ui-redesign-20261226/phase3_discover.md`、`docs/test/evidence/ui-redesign-20261226/phase3-discover/`

## 1. 目标与范围

把发现页改为整合原型定稿的「左栏源列表 + 右栏书源名/分类/书单」闭环：宽屏在右栏内加载书单、不推独立页；窄屏保留 route 14 整页书单；去掉说明文字与固定宽度分类 chip；提供列表/网格本地视图切换和真实分页“加载更多”。

只改 UI/Slint 与最小 Binder/Route 装配，不改 Core/Data/持久化业务逻辑；不写死原型样例源/书单，不伪造数据。

## 2. 变更文件

| 类型 | 文件 | 说明 |
|---|---|---|
| 新增 | `apps/reader-slice/ui/components/ContentCards.slint` | 共享内容展示组件：`ContentBookRow`、`ContentBookGridCard`、`ContentEmptyTip`、`ContentViewToggle`，供发现书单与后续订阅复用 |
| 修改 | `apps/reader-slice/ui/components/DiscoverPanels.slint` | 重写发现左/右栏组件：`DiscoverChip`、`DiscoverSourcesPanel`、`DiscoverDetailPane` 及内部搜索框/折叠源卡/右栏书单区；右栏源名/分类/分隔线/视图切换固定，仅书单区域滚动 |
| 修改 | `apps/reader-slice/ui/pages/DiscoverPage.slint` | 双栏页布局、宽/窄切换、视图本地状态、宽屏选分类与切源重置；保留 `SourceEditorOverlay` |
| 修改 | `apps/reader-slice/ui/pages/ExploreBooksPage.slint` | 窄屏 route 14 整页书单改用共享内容组件，列表/网格/加载更多/空错态与双栏一致 |
| 修改 | `apps/reader-slice/ui/theme.slint` | 新增 `content-cover-ink`（深色内容封面的反白书名） |
| 修改 | `apps/reader-slice/src/bindings/explore.rs` | 宽屏选分类只更新 `ExploreUi` 并归一 `Route::Discover`；窄屏保留 route 14；宽屏进书籍详情路由栈为 `[Shelf, Discover, BookDetail]` |
| 修改 | `apps/reader-slice/src/navigation.rs` | 宽屏布局归一新增 `Route::ExploreBooks => Route::Discover`；新增单元测试 `discover_explore_books_reconciles_to_wide_pane` |

## 3. 实现内容

### 3.1 共享内容卡片与控件（`ContentCards.slint`）

- **ContentBookRow**：68px 行高，38×52（3:4）小封面；书名 16px 衬线粗体；副行“作者 · 来源”；尾部真实 `book-type-label` 类型胶囊。
- **ContentBookGridCard**：3:4 封面卡片，宽自适应、圆角 14；标题 13px（单行省略）、作者/类型 10px；高度 `cover + 60px`。
- **ContentEmptyTip**：居中图标 + 标题 + 说明 + 可选动作/重试按钮；用居中 `HorizontalLayout` 包裹避免偏左。
- **ContentViewToggle**：30×30 图标按钮，`☰`/`▦` 切换列表与网格，仅图标无文字。
- 占位封面使用 `Theme.cover-spine-color(index)` 深纸色 + `Theme.overlay-soft` 书脊条 + 真实书名反白，不伪造封面图。

### 3.2 发现左栏（`DiscoverSourcesPanel`）

- 页头“发现”26px + 右上“管理书源”按钮；去掉副标题说明。
- 搜索框：36px 高、圆角 11、`Surface-soft`、⌕ 图标、占位“搜索书名或作者，回车搜索”，回车提交搜索并跳转搜索页。
- 分组胶囊：真实书源分组（无分组仅“全部”）+ 搜索。
- 源列表：56px 紧凑行，名称 14px，副行仅展示真实“已置顶 · 分组 · 类型”字段；宽屏行尾保留 ⇧/⇩/✎/↻ 轻量操作（置顶/编辑/刷新），避免下拉菜单溢出层级；选中项浅主色底 + 主色描边。窄屏使用单列折叠卡，展开后显示自适应分类胶囊与相同操作。
- 不自动选中书源；无书源/无匹配时显示简洁空态。

### 3.3 发现右栏（`DiscoverDetailPane`）

- 卡片式容器（`surface`/边框/圆角/阴影）；无源选中时居中 `ContentEmptyTip`。
- 顶部仅当前书源名（19px 衬线、固定 28px 高垂直居中），无“当前书源分类 · 共 N 个”等说明。
- 分类区无“分类”标题：分类胶囊自适应宽度、高 34px（窄屏折叠卡 28px）、左右 padding 14px、圆角 10px、wrap gap 8px；按实际可用宽度推算行列并显式设置容器高度，避免竖向拉伸空白；选中态浅主色底 + 主色描边。不伪造“全部”分类。
- 分类区与书单区之间使用阴影分隔线；书单区右上角 30×30 视图切换按钮。
- 书单区状态：未选分类“选择一个分类”；加载中/空/错误/加载更多提示；仅当 `books-has-more` 显示“加载更多”，loading 时禁用并显示“加载中…”，全量加载后隐藏。
- 列表使用 `ContentBookRow`；网格使用 `ContentBookGridCard`，按右栏宽度阈值分列（≥852→6、≥708→5、≥564→4、≥420→3、≥276→2，否则 1），并显式设置 `grid-height` 使“加载更多”紧邻卡片区域。
- 切分类在当前右栏加载并保留当前视图；点击左栏某书源时先把视图重置为列表再选源（回默认列表）。

### 3.4 宽/窄屏路由装配

- **宽屏（`layout-class >= 2`，≥840）**：`open_explore_books` 不推 `Route::ExploreBooks`，只调用 `select_category` 并保持/归一 `Route::Discover`；书单行/卡片进入 `BookDetail`，返回回到 `Discover` 并保留右栏状态。
- **窄屏（<840）**：保留 `open-category` → `Route::ExploreBooks`（route 14）整页书单；进入 `BookDetail` 后返回 route 14。
- **断点回落**：宽屏布局归一 `Route::ExploreBooks => Route::Discover`（导航栈 `[Shelf, Discover]`）；`ExploreBooksPage` 自身包含“← 发现”返回、22px 书名标题、↻ 刷新、源名、分隔线、视图切换、列表/网格与加载更多。
- 窄屏 `DiscoverPage` 在 `books-mode` 下切为 `full-page-books`（padding 0、隐藏自身页头），由 `ExploreBooksPage` 接管整页，避免双重页头/双重内边距。

## 4. 验证与证据

- `python3 tools/ui_gate.py`：通过，`app.slint=715 行；errors=0 warnings=0`。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：通过（仅既有 `ReaderPage.slint ReaderAction` 未使用警告）。
- `cargo test --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`（新增宽屏 route 归一测试）。
- Xvfb 实测（1280×800 / 880×640 / 720×520）：初始空态、选源、分类胶囊、列表/网格切换、加载更多（2→3 本后隐藏）、切分类保留视图、切源回默认列表、详情返回保留右栏、行内编辑浮层不误触、搜索回车跳页、720 route 14 无重复页头、720→880 自动并回双栏保留书单。
- 截图与步骤详见 `docs/test/evidence/ui-redesign-20261226/phase3_discover.md`、`phase3-discover/`；夹具数据目录 `/tmp/ui-p3-data`（`XINGYUE_SLICE_SEED_SAMPLE=1`）。

## 5. 取舍与已知边界

- 列表/网格为页面本地状态：切分类保留、点源重置、跨断点组件重新挂载回到默认列表，符合 Phase 3 方案“本地视图状态”口径，不落库。
- **右栏滚动（补充修订）**：`DiscoverDetailPane` 原为整个右栏共用一个 `ScrollView`（源名/分类会随书单滚走）；改为外层 `VerticalLayout` 固定源名、分类胶囊、阴影分隔线与视图切换，仅下方书单区使用 `ScrollView`（含书单错误 banner、空/加载/错误提示、列表/网格、加载更多）。同时按 `ScrollView` 固定预留的 12px 视口宽度（8px 滚动条 + 4px 间距）计算 `books-width` 与网格列宽/卡宽，修复右侧卡片被滚动条裁切。
- 不自动选中首个书源、不伪造“全部”分类；未选分类显示“选择一个分类”空态，由用户点击真实分类加载书单（不伪造数据）。
- 右栏源名固定 28px 高，分类容器与网格容器显式算高，规避 Flexbox 纵向拉伸；这些约束在窄/宽屏尺寸下已实测无裁剪。
- 置顶/刷新按钮、编辑保存只完成接线与打开验证，未在 Phase 3 逐项回归；失败/离线错误态沿用现有错误 banner 与空态组件，未单独覆盖真实网络错误场景（留待 Phase 7 全量回归）。
- 本次未改原型 HTML（原型已是 Phase 3 验收标准）、未改架构/设计规范正文；仅同步 `XY-PLAN-016`、索引与 README。

## 6. 后续

下一步 **Phase 4：订阅双栏、分类、资源、资源详情与四类舞台**（任务 #72）；可复用 `ContentCards.slint` 的列表行/网格卡/空态/视图切换与 `DiscoverChip` 胶囊风格。

## 7. 滚动验证补充（2026-12-26）

- 840×520（Expanded 最窄口径）网格视图：书单溢出时右栏出现纵向滚动条，滚动后源名、分类、分隔线与视图切换按钮保持固定，仅书单滚至底部显示「加载更多」；右侧卡片与滚动条间距正常无裁切。
- 840×520 列表视图：加载第 3 本后 3 行完整可滚，滚动后头部固定；切回 1280×800 列表无布局回归。
- 截图：`phase3-discover/discover-840x520-grid-top.png`、`discover-840x520-grid-scrolled.png`、`discover-840x520-list-loaded.png`、`discover-1280x800-list-fixed-header.png`。
- 门禁：`ui_gate` 通过（`app.slint=715`）、切片 23 passed/2 ignored、`cargo build` 通过。