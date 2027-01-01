# XY-ARCH-008：多平台 UI 架构规范 v1.2

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-008 |
| 版本 | v1.2 |
| 日期 | 2027-01-01 |
| 状态 | 生效 |
| 适用范围 | `apps/reader-desktop` 的 Shell、Binder、Slint 根壳与 `ui/**`；移动端共享模型与边界 |
| 上位依据 | `XY-DOC-000`、`XY-ADR-0022`、`XY-ADR-0023`、`XY-DESIGN-005` |
| 替代 | `XY-ARCH-008 v1.1`（已归档） |

---

## 0. 边界

1. **共享层**（`xy-reader-*`）提供领域模型、Feature/用例和宿主端口，不依赖 Slint；
2. **Binder**（`apps/reader-desktop/src/bindings`）把 Feature 状态投影为 Slint 属性/模型，并把用户意图转成用例调用；不直接做网络/文件 I/O（`ARCH-BINDER-001`）；
3. **Shell**（`src/shell`、`src/navigation.rs`、`src/composition`）拥有窗口、路由栈、Overlay、快捷键、启动装配、平台适配与 I/O 封装；
4. **Slint 壳**（`ui/app.slint` 与 `ui/**`）只做渲染、局部视图状态和 callback 发出，不做业务状态机、不访问数据库/网络/文件/Repository。

本规范只保留当前有效的架构约束；历史阶段的“不新增 Route/Overlay/global”“app.slint ≤760 行”等临时口径不再作为现行规则，已随 `XY-ARCH-008 v1.0` 归档。

---

## 1. 规则表

| 规则编号 | 等级 | 规则 | 检查方式 |
|---|---|---|---|
| `UI-STATE-001` | H | Slint 页面不得包含业务状态机、数据访问或业务计算；数据只来自 Binder 投影，意图只通过 callback 发出。根壳 `ui/app.slint` 的静态路由标题与页顶偏移属于壳层展示映射，允许保留 | 评审检查单 + 代码审查 |
| `UI-TOKEN-001` | H | 除 `ui/theme.slint` 外禁止硬编码 `#hex` 颜色与 `font-size: <N>px` 字面量，必须使用 `Theme.*` token。允许的展示默认值例外：`page-font-size: 17px` 作为 Binder 投影前的回退默认值；系统字体预览使用 `font-family: ""` 触发系统默认字体 | `ui_gate` |
| `UI-SHELL-001` | M | `ui/app.slint` 只做窗口根壳、主题投影、键盘作用域、路由宿主、浮层根节点与公共壳组件装配；不得塞入具体业务页面实现 | 评审检查单 |
| `UI-ROUTE-001` | M | 新增/删除 Route、Overlay、全局模型或页面 ID 必须登记在 `navigation.rs` / `shell/overlay.rs` / `XY-SPEC-003` 与页面 ID 表，Slint 不自行扩路由 | 评审 + `navigation.rs` 测试 |
| `SIZE-UI-001` | W | 任一 `ui/**/*.slint >800` 行告警、`>1200` 行进入拆分评审 | `ui_gate` `size_warnings` |
| `SIZE-SHELL-001` | W | `ui/app.slint >800` 行告警；同时按 `UI-SHELL-001` 检查根壳职责 | `ui_gate` `size_warnings` |

`UI-STATE-001` 例外说明：

1. `ui/app.slint` 的 `topbar-title` 按 `current-route` 映射静态标题、`page-top` 按路由/顶栏状态计算页顶偏移，是根壳装配的只读展示映射，不涉及业务数据或状态机；
2. 根壳允许读取 `layout-class`、`current-route`、主题/字号投影并转发布局与可见性；页面内仍不得自行计算列数、路由编号或业务状态。

`UI-TOKEN-001` 例外说明：

1. `ui/page_ui.slint` 与 `ui/pages/ReaderPage.slint` 的 `page-font-size: 17px` 是 Binder 投影前的默认回退值，必须被 Binder 投影覆盖；
2. `ui/components/ReaderFontDetail.slint` 系统字体预览的 `font-family: ""` 用于调用系统默认字体，不是绕开字体 token；
3. 除上述已有默认值与 `ui/theme.slint` 外，新增颜色/字号字面量仍需使用 `Theme.*`。

---

## 2. 路由与导航

### 2.1 主导航

- 桌面 `Expanded` 及以上使用 72px 图标轨侧栏，固定 4 个阅读目的地：书架、发现、订阅、首页（由 `TopDestination` 映射）；设置入口位于顶栏「读」头像菜单（`AppTopBar`），不在桌面侧栏底部；
- 窄屏 `Compact` 使用底部导航，保留 5 项：书架、发现、订阅、首页、我的；底部导航高度 64px；
- 阅读页沉浸式铺满，隐藏主导航；
- 72px 仅指桌面侧栏宽度；不得写成“桌面左侧/窄屏底部统一 72px”。具体页面参数以 `XY-DESIGN-005` / `XY-DESIGN-006` 为准。

### 2.2 页面路由

`navigation.rs::Route` 是平台页面路由的唯一枚举；当前 18 个路由及页面 ID：

| code | Route | 页面 ID | 说明 |
|---:|---|---|---|
| 0 | `Shelf` | P1 | 书架 |
| 1 | `Reader` | S4 | 阅读页（沉浸式，隐藏主导航） |
| 2 | `Search` | S1 | 搜索 |
| 3 | `BookDetail` | S3 | 书籍详情 |
| 4 | `Source` | S5/S6 | 书源管理 |
| 5 | `SubscriptionSources` | P3 | 订阅双栏 |
| 6 | `SubscriptionArticles` | S7 | 订阅文章列表 |
| 7 | `SubscriptionReader` | S8 | 文章阅读 |
| 8 | `Home` | P4 | 首页 |
| 9 | `Bookmarks` | M10 | 书签（临时独立页） |
| 10 | `Rules` | S11/S12/S13/S22 | 规则 |
| 11 | `Maintenance` | — | 设置与维护（E2 临时页） |
| 12 | `Import` | — | 导入临时页 |
| 13 | `Discover` | P2 | 发现双栏 |
| 14 | `ExploreBooks` | S2 | 发现书单（窄屏） |
| 15 | `BookGroups` | S10 | 分组管理 |
| 16 | `SubscriptionResource` | S7a | 订阅资源 |
| 17 | `SubscriptionStage` | S7b | 内容播放/舞台 |

规则：

- 路由编号、页面 ID、返回/前进语义和跨断点归一化只由 `navigation.rs` 定义并有单元测试覆盖；
- Slint 页面只接收 `current-route` / `layout-class` / 投影属性，不手写 `route == N` 以外的路由计算；根壳 `app.slint` 的静态标题/页顶偏移映射属于允许的展示装配；
- 新页面先登记 Route、页面 ID、窄/宽布局行为与测试，再新增 Slint 页面；不再用“当前阶段禁止新增”代替设计判断。

### 2.3 浮层

`shell/overlay.rs::Overlay` 是浮层枚举与关闭优先级的唯一来源。当前枚举包括：

`Confirm`、`ReaderCache`、`ReaderLog`、`ReaderSearch`、`BookSwitchTopMenu`、`BookSwitchOptions`、`BookSwitchGroups`、`BookSwitchMain`、`ReaderSettings`、`ReaderMargin`、`ReaderFont`、`ReaderDictionary`、`ReaderMoreMenu`、`ReaderToc`。

- 浮层关闭优先级由后端 `dismiss_priority()` 计算，Slint 不另写一套优先级；
- 同一时刻只允许一个主要浮层占据交互焦点；子菜单/确认框按优先级压栈；
- 新浮层必须能说明与现有浮层的关系、关闭顺序、焦点返回目标和 Esc 行为。

### 2.4 断点与布局类

`LayoutClass` 分为 `Compact (0)`、`Medium (1)`、`Expanded (2)`、`Large (3)`、`ExtraLarge (4)`。`>= Expanded (2)` 视为宽布局，用于双栏/侧栏与路由归一化；`Compact` 使用底部导航。具体页面参数见 `XY-DESIGN-005`，不在本规范复制像素值。

---

## 3. Slint 与 Binder 边界

### 3.1 允许在 Slint 中做的事

- 显示 Binder 投影的字符串、布尔值、模型项；
- 局部 UI 状态（悬停、按压、滚动位置、展开/收起、输入框临时焦点等）；
- 通过 callback 把用户意图发给 Binder（带索引/ID/值，不传隐式业务状态）；
- 使用 `Theme.*` token 和公共控件 `PaperIcon` / `PaperControls` / `ReaderText` 等。

### 3.2 禁止在 Slint 中做的事

- 查询/修改数据库、调用 HTTP、读写文件、调用 JS/规则引擎；
- 维护书源搜索/换源/订阅同步等业务状态机；
- 自行计算书籍列表列数、虚拟化范围或 Overlay 优先级；根壳静态路由标题/页顶偏移除外；
- 直接使用 `#hex` 或新增 `font-size` 字面量绕过主题 token（既有默认值例外见 §1）；
- 在 `app.slint` 里追加完整业务页面；页面应落 `ui/pages/`，由根壳按 Route 装配。

### 3.3 根壳和路由组件

- `ui/app.slint` 负责窗口属性、主题/字号投影、键盘作用域、根壳布局、侧栏/顶栏、RouteHost 与根浮层装配；
- 已拆出的路由组件放 `ui/routes/`，沿用当前 `DiscoverRoute`、`SourceRoute`、`SubscriptionRoutes`、`SubscriptionWorkspace` 模式；
- 阅读页等大页面先保留在 `ui/pages/`，按 `SIZE-UI-001` 评审线逐步拆分；拆分时优先按浮层/子页/正文区划分，不在治理批次里一次性重写；
- 页面组件不依赖 `app.slint` 的内部属性；依赖的方向是根壳向页面传值、页面向上发 callback。

---

## 4. 主题、控件与响应式

- **主题**：所有颜色、字体族、字号、行高、圆角、间距尽量使用 `ui/theme.slint` 的 token；换主题只改 token 投影，不在页面里散落条件颜色；
- **字体**：字体角色由 `Theme.font-*` 统一；字号缩放必须通过 `font-scale` 投影，不直接改页面固定 px；
- **图标**：优先使用 `PaperIcon` 与已定义路径；文本内嵌符号新增前先确认是否为可复用图标，避免继续扩散缺字符号；
- **响应式**：页面通过 `layout-class` 与 Binder 提供的列数/模型适配宽度；不在页面里按窗口像素做复杂分支；
- **主导航**：桌面侧栏宽度 72px（4 个目的地 + 顶栏账户菜单）；窄屏底部导航高度 64px（5 项，含「我的」）；阅读页隐藏主导航；具体页眉页脚参数以 `XY-DESIGN-005`/`XY-DESIGN-006` 为准。

---

## 5. 评审检查单

- [ ] 新页面/浮层是否登记在 `Route`/`Overlay`/`XY-SPEC-003`？
- [ ] Slint 是否只读投影、通过 callback 发出意图？有没有偷偷做业务计算？
- [ ] 是否全部使用 `Theme.*` token（颜色、字号、字体、圆角）？例外是否属于既有默认值？
- [ ] 是否使用 `layout-class`，窄/宽屏均有明确布局？
- [ ] `app.slint` 是否只增加根壳装配，没有塞入业务页面？
- [ ] Binder 是否经 composition 访问网络/文件，没有直接 I/O？
- [ ] 若文件超过 `SIZE-UI-001`/`SIZE-SHELL-001` 告警线，是否在实现记录说明拆分计划或保留理由？
- [ ] 是否更新对应设计/接口文档与实现记录？

---

## 6. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-30 | 初版多平台 UI 架构与历史补充（已归档）。 |
| v1.1 | 2027-01-01 | 按 `XY-DOC-000` / `XY-ADR-0022` 收敛：保留当前 Route/Overlay/断点/Slint 边界；移除永久冻结和 `≤760` 硬上限，改由 `SIZE-UI-001`/`SIZE-SHELL-001` 告警与人工评审；补当前 18 路由表和根壳/路由组件规则；历史补充随旧版归档。 |
| v1.2 | 2027-01-01 | 按 `XY-ADR-0023` 修正导航描述：桌面 72px 侧栏 4 项 + 顶栏账户菜单、窄屏底部 5 项；补充根壳静态路由标题/页顶偏移与 `UI-TOKEN-001` 默认值/系统字体预览例外；明确 Binder I/O 经 composition。 |
