# XY-IMPL-040：UI 架构审计整改实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-26 |
| 范围 | `apps/reader-slice/ui/**`、`apps/reader-slice/src/shell/overlay.rs`、`shell/window.rs`、`bindings/reader.rs`、`bindings/settings.rs`、`src/ui_model.rs` |
| 依据 | `XY-ARCH-008 v1.0` §3/§4/§5/§11.1、`XY-DESIGN-005 v1.0` §2/§3、`XY-DESIGN-006 v1.0` §1.1/§4.7/§5、`XY-ARCH-007 v2.0` |
| 原则 | 只修 UI 架构与交互，不接新后端业务；保留既有界面与主题 Token；不伪造字体下载/导入成功 |

## 1. 已修复项

### 1.1 桌面 Expanded+ 双栏与重复挂载

- **发现路由**：`app.slint` 的 route 13/14 改为挂载同一个 `DiscoverPage`，分别传 `books-mode: false/true` 与 `layout-class`。`DiscoverPage` 在 `layout-class >= 2` 时左侧源列表 + 1px 分隔线 + 右侧分类/内嵌书单；窄屏保持单列钻取。
- **发现面板拆分**：新增 `components/DiscoverPanels.slint`（`SourceCompactRow`、`DiscoverDetailPane`），并保持宽屏双栏与书单嵌入式 `ExploreBooksPage`。
- **订阅路由**：新增 `routes/SubscriptionWorkspace.slint` 作为装配层。Expanded+ 左栏源列表（`min(340px, max(280px, 30%))`）+ 右侧文章/阅读/空态；删除 `app.slint` 中 route5 两个同时成立的重复条件判断，修复宽屏重复挂载同一组 `SubscriptionUi` 的问题。
- **添加订阅弹窗**：抽出 `components/SubscriptionAddDialog.slint`；`SubscriptionUi` 新增 `sub-add-open`，任意断点由工作区全屏遮罩承载；route5 `navigate_back` 优先关闭添加弹窗。
- **书源管理**：`SourcePage` 在 `layout-class >= 2` 时左栏列表 + 右侧编辑面板/空态；窄屏保留单列 + 弹窗。宽屏紧凑行改为三段式（标题、URL/类型、状态 + 编辑），避免窄行挤压；顶部“导入/收起”保留。
- **书单页**：`ExploreBooksPage` 新增 `embedded` 属性，去掉 `height: parent.height - 170px` 固定滚动区，改 `vertical-stretch: 1`；书单卡片补 `FocusScope`/Enter/Space/焦点环。

### 1.2 统一浮层栈与 Esc 关闭顺序

- `Overlay` 新增 `ReaderFont`，与 `ReaderSettings/ReaderMargin` 同优先级 6；`OverlayStack::dismiss_top` 同优先级按压栈逆序（后压入先关闭）。
- `OverlayStack::remove(ReaderSettings)` 级联移除其 `ReaderFont` 子层；补单测覆盖“先关字体、再关设置”和“设置关闭时清理子层”。
- `ReaderUi` 新增 `reader-font-open`、`open-reader-font()`、`close-reader-font()`；`ReaderPage` 字体入口/关闭走统一回调，`bindings/reader.rs::sync_reader_overlays` 投影；`ui_model.rs` 补 trait 代理。
- 本地浮层改走统一返回语义：`ShelfUi.shelf-more-open`（书架“更多”菜单）、`ReaderUi.reader-source-pop-open`（阅读页书源浮层）、`SubscriptionUi.sub-add-open`；`window.rs::navigate_back` 分别优先关闭；根壳 Escape 捕获优先关闭账户菜单。
- 实测：桌面 1280×800 字体弹层覆盖设置 → Esc 一次只关闭字体、设置保留 → 再 Esc 关闭设置；订阅添加弹窗 Esc 一次回到原页（像素比对 AE=0）。

### 1.3 字体弹层与阅读设置

- `ReaderFontSettings` 重写：列表高度随 4 个字体项 + 导入项 + 间距计算（`list-content-height: 626px`），详情态封顶 560；宽/中/紧凑三档面板宽度、底距与最大高度保留；紧凑档 `compact-bleed` 向下延伸由外层裁切，实现贴底且仅上方圆角；`out property sheet-height` 供阅读页 toast 避让。
- `FontOptionCard`：补 FocusScope、Enter/Space、焦点环、按钮可访问性；未下载/已下载均保留简体+繁体两行预览；系统默认字体预览使用空字族，不再强制 `Theme.font-serif`。
- `ReaderFontDetail`：修正“霞鹜文楷”字重为 Regular 400；系统字体不指定字族；许可证/来源按钮补键盘焦点。
- 阅读设置：字距滑杆补 `accessible-role: slider`、`accessible-label/value` 与左右键/Home/End；主题色块、字号按钮、设置行、阅读菜单等补 FocusScope 与焦点环；`ReaderScriptSettings` 模式按钮/繁简开关补键盘与可访问性。
- 删除字体旧死链路：`font-family-text`、`toggle-font-family` 从 Slint/Rust UI 绑定移除；删除未使用 `any-panel-open` 与 `SearchPage` 未使用 `ExploreUi` import。

### 1.4 桌面可访问性与五项导航

- `PaperButton`/`PaperIconButton` 增加 FocusScope、Enter/Space、焦点环；`PaperIconButton` 新增可选 `description` 并映射 `accessible-label`。
- `AppTopBar` 头像/账户菜单项补焦点与可访问性；`AppNavigation` 侧栏与底栏新增第五项“我的”（`active-destination == 4`，调用 `MaintenanceUi.open-maintenance()`），主题切换按钮补焦点。
- 实测首屏/发现/订阅宽屏均可见 5 项导航：书架、发现、订阅、首页、我的。

## 2. 验证结果

| 项 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`app.slint=667 行；errors=0 warnings=0`（上限 760） |
| `cargo check` | 通过，零错误 |
| `cargo test` | 通过：**19 passed / 0 failed**（新增字体/设置级联单测） |
| `cargo build` | 通过 |
| 界面实测 | Xvfb `1920×1080`，窗口 1280×800 与 720×760：发现双栏/内嵌书单、订阅双栏/添加弹窗/Esc、书源双栏/紧凑行、阅读设置、字体弹层层级、Esc 分层关闭、窗口返回语义 |
| 截图证据 | `docs/test/evidence/ui-audit-fix-20261226/`（10 张） |

## 3. 未关闭与边界

- **页面直接访问全局投影（原 P1-3）未完全关闭（已由 `XY-IMPL-041` 关闭）**：`DiscoverPage`/`DiscoverPanels`/`ExploreBooksPage` 仍直接读写 `ExploreUi`；字体元数据（名称、版本、URL、SHA-256）仍硬编码于 `ReaderFontSettings/ReaderFontDetail`。本轮仅移除 `SearchPage` 未用导入并新增组件，不新增后端接口；建议单开一个“Island 页面数据边界”切片：把 Explore 投影与字体目录迁到 Binder 注入属性/callback，再移除全局直读。
- **紧凑断点（≤640）未实机验证（已由 `XY-IMPL-041` 补验：560×780，临时放宽最小宽度后恢复 720）**：桌面切片最小窗口宽度 720，只实测 Desktop Expanded+ 与 Medium 720×760；Compact 的字体贴底圆角、导航五项代码路径存在但需移动壳或缩小最小宽度后复验。
- **P2/P3 余项**：`MaintenancePage` 固定滚动/卡片高度、部分固定高度公式与尺寸/圆角字面量 Token 化未处理；`SubscriptionReaderPage`/`SubscriptionArticlesPage` 为解除 Slint 宽度循环，独立宽屏列宽上限已移除（当前由宿主面板宽度约束）。
- **文档口径**：`XY-ARCH-008 §11.1` 已规定顶层五项，本轮按架构文档补齐第五项；此前原型/旧记录中缺失第五项的表述不再作为实现依据。

## 4. 同步与后续

- 索引登记：`00-项目文档总索引.md` 与 `XY-OVERVIEW-001 v1.7` 追加本记录。
- 下一步建议：先跑移动壳/窄宽断点复验 Compact 与 720×520 最小桌面尺寸；再单开页面数据边界切片，不把本轮纯 UI 修复扩成后端重构。
- 后续进展：页面数据边界与字体元数据/Compact 复验已由 `XY-IMPL-041 v1.0` 关闭；720×520 最小桌面尺寸与其余 P2/P3 项仍保留。