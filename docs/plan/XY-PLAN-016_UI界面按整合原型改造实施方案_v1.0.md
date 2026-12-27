# XY-PLAN-016：UI 界面按整合原型改造实施方案 v1.0（补充 12）

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-PLAN-016 |
| 版本 | v1.0（补充 12） |
| 日期 | 2026-12-26 |
| 状态 | 已确认并分阶段实施；补充 2 记录换源完整交互已先落地（`XY-IMPL-044`，2026-12-26）；补充 3 已把整合原型同步到最新换源交互并重新发布；补充 4 记录 Phase 0–1 已完成（`XY-IMPL-045`，2026-12-26）；补充 5 记录 Phase 2 已完成（`XY-IMPL-046`，2026-12-26）并回填 720×520 列数口径；补充 6 记录 Phase 3 已完成（`XY-IMPL-047`，2026-12-26）；补充 7 记录 Phase 4 已完成（`XY-IMPL-048`，2026-12-26）；补充 8 记录 Phase 5 已完成（`XY-IMPL-049`，2026-12-26）；补充 9 记录 Phase 6A 阅读设置拆分子页与排版控件已完成（`XY-IMPL-050`，2026-12-26）；补充 10 记录 Phase 6B 阅读搜索/离线缓存/阅读日志浮层已完成（`XY-IMPL-051`，2026-12-26）；补充 11 记录 Phase 7 全量回归、证据归档与文档收口已完成（`XY-IMPL-052`，2026-12-26），XY-PLAN-016 Phase 0–7 全部完成；**补充 12（2026-12-27）**：VS-03 书源就绪排查判 A、GAP-005～007 已由 `XY-IMPL-059` 修复并复核关闭（`XY-PLAN-017/018`），当前 UI 基线 `app.slint=741`、`SourcePage.slint=276`；OBS-003/OBS-004②/GAP-004 经用户确认三项一起暂停 |
| 适用基线 | `apps/reader-slice/ui/**`、`apps/reader-slice/src/bindings/**`、`apps/reader-slice/src/shell/**`、`apps/reader-slice/src/navigation.rs` 规划时基线（M5-6 后现行路径为 `apps/reader-desktop`；当前 `main 092bac2`、`app.slint=741`） |
| 直接依据 | `XY-ARCH-008`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-IMPL-043`、`XY-IMPL-044` |
| 目标原型 | `docs/design/ui-prototype-paper-ink-integrated-v1.html`（线上 `app_17mpnd4hd1c`，release `7723474089730559198`，2026-12-26 更新） |
| 关联计划 | `XY-PLAN-015`（排版/字体；Phase 0–5 已完成，待 Phase 6/7/8，实际接线边界以该文档为准）、`XY-PLAN-014`（引擎切片收口，避免并发改 UI） |

---

## 1. 目标、范围与原则

### 1.1 目标

**最终 UI 必须与最新纸墨整合原型一致，同时严格符合 `XY-ARCH-008` + `XY-DESIGN-005/006` 等 UI/架构文档规范。**

具体含义：

1. **原型是 UI 验收标准**：整合原型中出现的页面、区块、控件、浮层、弹窗、布局比例、文案层级与交互状态，全部按原型落地；不得以“后端暂无能力”为由删减原型区块、入口或浮层。
2. **文档是架构与实现约束**：分层、路由/返回栈/浮层栈、Binder 投影、token 单一来源、目录组织、文件职责、无硬编码色值/字号、门禁与测试全部按现行文档执行；原型与文档在实现方式上冲突时，按文档确定实现结构，但保留原型的视觉与交互结果。
3. **真实数据优先，缺数据不伪造**：
   - 已有真实模型字段的模块必须接真实投影，不得写死原型演示数据。已核对：**订阅文章已有 `group_name`（内容分类）、`content_type`（文章/图片/音频/视频/漫画）、`cover_url`、`media_url`、`summary`、`content`、`read_progress`**；**书源已有 `rule_search_json`/`rule_explore_json`/`rule_book_info_json`/`rule_toc_json`/`rule_content_json`、`comment`、分组、启停与发现开关**；**发现已有 ExploreUi 分类/书单/分页投影**。这些模块不再按“数据未具备”降级实现。
   - 仍缺真实数据源或后端能力的区域（如阅读日志持久化、全文检索结果、缓存明细统计等），**界面结构、控件与交互仍按原型完整实现**，以明确的空态/加载态/错误态/“暂未接入后端能力”提示呈现，**不把演示数据写死为真实结果**。
   - 验收“与原型一致的填充态”时，可使用**仅测试环境的 seed/fixture** 注入真实模型数据（沿用 `XINGYUE_SLICE_SEED_SAMPLE=1` 一类显式开关思路），生产默认数据路径保持真实空态；测试夹具不得混入生产数据库或伪装成真实书源/订阅结果。

### 1.2 工作分类

| 类别 | 定义 | 本轮处理 |
|---|---|---|
| **A 类：原型 UI 全量还原** | 页面结构、布局、视觉 token、控件、弹窗、浮层、列表/网格、子页切换、页面本地视图状态（列表/网格、当前设置子页、limit 分批展示等） | **全部纳入本轮**；按阶段实施与验收 |
| **B 类：真实投影接线（不改 Core/Data 语义）** | 把现有模型字段经 Binder 投影到 UI（订阅分类/类型/封面/媒体、书源规则配置校验、发现选分类加载、阅读设置已接线参数），以及新增 Route/Overlay 登记 | **纳入本轮**；只改 Slice 的 Binder/Navigation/Shell/UI 层，不改 Core/Data/schema v11；新增 Route/Overlay 前先同步架构/规格文档 |
| **C 类：后端能力补齐** | 需要新增领域接口或外部能力的部分（如真实视频/音频解码播放、全文搜索索引、阅读日志持久化、实际缓存明细统计、真实网络规则校验执行） | **不阻塞原型 UI 壳落地**：UI 按原型完成，能力缺失处显示诚实空态/不可用提示；真实能力接入另立数据/后端切片（如触发则同步 `XY-SPEC-003` 等文档） |

### 1.3 硬约束

- **不得越层**：页面只读 `UiState`/投影模型、只发 callback；路由、返回栈、浮层栈归 App Shell / Route 装配层；页面不直接 import Feature/Host；`app.slint` 只做根壳与 RouteHost。
- **Token 单一来源**：颜色、字号、间距、圆角只使用 `theme.slint` 的语义 token；页面不写硬编码 `#hex` 与字号字面量。
- **路由/浮层先登记后新增**：订阅资源详情、内容舞台、阅读搜索/日志/缓存浮层等如涉及新增 Route 或 Overlay，先更新 `XY-ARCH-008` 的路由/浮层表与 `XY-SPEC-003` 对应条目，再改代码；不得在页面内私自维护全局返回栈。
- **原型区块不删减**：不得因为某区块暂无后端数据而隐藏整个模块；保持原型布局，用诚实状态填充。
- **不伪造结果**：生产态不得写死原型中的“示例书源 5 个”“已启用 4”“分类 漫画”“阅读日志条目”等演示数据；填充态验收只用测试夹具。
- **阅读页以当前实现为准并与原型一致**：整合原型中的阅读页正文/chrome 以当前实现为准；换源弹层按用户确认完整恢复 §4.1–§4.6（`XY-IMPL-044`，选项/分组筛选为会话级 UI 状态、缺失字段不伪造）；保留现行 6 项菜单、目录/书签、词典、字体详情，同时补齐原型其余浮层与设置子页。
- **不混入未确认 WIP**：当前工作区有未提交 UI 改动；每个阶段开工前先核对 `git status`，以独立提交/分支推进，阶段验收只覆盖本阶段变更。
- **不改数据库 schema v11、不改 Core/Data 业务语义**：本轮全部落在 `apps/reader-slice` 的 UI/Binder/Shell/Navigation 与 `ui_model.rs` 投影字段；字体元数据继续从 Rust `font_catalog` 投影。

---

## 2. 文档依据核对

### 2.1 直接约束

| 文档 | 本方案中必须遵守的条款 |
|---|---|
| `XY-ARCH-008` 多平台 UI 架构规范 | 共享无头核心 + 平台薄 Binder + Slint 壳；页面只读模型、只发 callback；路由/返回栈/浮层栈归 App Shell；页面不直读 Feature/Host；token 只放 `theme.slint`；组件仅跨页面复用时抽取；页面私有子视图留页面内；`app.slint` 行数门禁 ≤ 760；新增 Route/Overlay 须更新路由/浮层表。 |
| `XY-DESIGN-005` 桌面自适应界面设计 | 桌面左导航 4 项（书架/发现/订阅/首页），“我的”走顶栏头像账户菜单；窄屏保留 5 项底栏；三页双栏（发现/订阅/书源管理）已确认；断点按 `layout.rs`：Compact <600、Medium 600–839、Expanded 840–1199、Large 1200–1599、ExtraLarge ≥1600；窗口最小 720×520，默认 1280×800；宽屏 `layout-class >= 2`（≥840）双栏，窄屏单栏。 |
| `XY-DESIGN-006` 纸墨阅读界面设计规范 | 阅读主题与阅读 token 口径；§1.1 字体三层来源（系统默认 + 三款按需下载 + 导入）；§1.3 章首标题与翻页模式；§4.9 换源弹层完整交互落地口径与会话级边界（补充 4）；§7 整合原型边界。阅读设置改造不得与 `XY-PLAN-015` 的 D1–D6/F1 冲突。 |
| `XY-IMPL-043` 纸墨 UI 整合原型迭代与当前实现对齐记录 | 整合原型已登记的页面与浮层范围、当前实现换源对齐情况、原型演示数据与“仅目标态”内容的边界。 |
| `XY-IMPL-042` 首页与导航壳改版记录 | 首页/4 项侧栏/9 项账户菜单已落地内容，本方案只做回归与视觉校准，不重复改版。 |

### 2.2 间接约束

| 文档 | 约束点 |
|---|---|
| `XY-ARCH-007` 目录与模块组织规范 | 新增/拆分 Slint 文件位置；`components/` 仅跨页面复用；页面私有组件按既有阅读页组件惯例放在页面专属组件内，不随意上浮为公共组件；不在 UI 阶段改 Core/Data。 |
| `XY-SPEC-003` UI 规格 / `XY-SPEC-004` 交互规格 | 页面模型字段、命令与验收口径；新增组件属性/回调、新 Route、新 Overlay、`ui_model.rs` 投影字段必须与模型语义一致并登记。 |
| `XY-PLAN-015` 排版与字体方案 | 阅读设置中的字体名称/三款字体/字距范围/标题间距/繁简转换默认关闭/滚动模式独立 Phase 7 等已确认决定；本方案只按此设计设置 UI，不新增字体或恢复合规提示；已接线的字号/主题/简繁等保持真实生效。 |
| `XY-PLAN-014` 引擎切片与 `XY-PLAN-010` 平台验收 | 不触碰引擎/数据库 schema v11；若与 M5-4/M5-5 并发，先核对文件冲突；Android 新壳与真机验收仍归 `XY-PLAN-010`。 |
| `XY-IMPL-041` 页面数据边界专项 | `DiscoverRoute` 装配方式、字体元数据由 Rust `font_catalog` 投影；继续沿用，不把元数据硬编码回页面。 |

### 2.3 关键口径与冲突裁定

| # | 口径/冲突 | 本方案裁定 |
|---|---|---|
| 1 | 整合原型换源弹层与当前实现 | 用户已确认按旧完整原型与 `XY-DESIGN-006 §4.1–§4.6` 完整恢复换源弹层（补充 2，`XY-IMPL-044`）：顶部 4 项可勾选菜单 + 书源管理、8 项换源选项二级弹层、选择书源分组二级弹层、逐条校验/暂停/进度条、初始前 3 条与筛选/分组过滤；选项与分组筛选为**会话级 UI 本地状态**，缺失后端字段（最新章节/匹配章节/字数/失败原因）不伪造，校验以真实 `chapter_count > 0` 判可用。 |
| 2 | 整合原型阅读搜索/日志/离线缓存浮层带演示数据，当前实现为不可用提示/说明弹窗 | **完整实现原型浮层 UI 壳、控件与交互**；有真实能力接真实（缓存可先用现有统计/清理能力）；无真实数据的搜索/日志用诚实空态/提示，不写死假结果；验收可用测试夹具展示填充态。接真实全文检索/日志持久化另列后续能力切片。 |
| 3 | 整合原型订阅分类/资源/资源详情/舞台使用演示数据，是否也要完整实现 | **完整实现**。已核对现有模型具备 `group_name`（分类）、`content_type`（文章/图片/音频/视频/漫画）、`cover_url`、`media_url`、`summary`、`content`、`read_progress`，无需改 Core/Data/schema：在 Binder 投影中提供真实分类、资源列表与资源详情字段；分类按当前订阅源已加载文章动态聚合（「全部」+ 实际分类 + 未分类如有）；媒体舞台按真实类型渲染对应界面，无播放内核时按现有能力显示媒体占位进度（不得伪装已解码播放）。新增资源详情/舞台 Route 先同步 `XY-ARCH-008`/`XY-SPEC-003`。 |
| 4 | 整合原型书源管理「规则校验」为演示状态 | **按真实书源配置计算五项配置校验**：搜索/详情/目录/正文/发现，依据 `BookSource` 对应规则字段/URL/开关是否有值判断 `✓` / `部分` / `—`（例如发现关闭或规则缺失为 `—`，开启但缺 URL/规则为 `部分`）；「重新校验」重新读取已保存配置并刷新结果，不声称执行了网络请求/真实搜索测试。 |
| 5 | 整合原型书架功能较少，当前实现有多选、分组、移动/信息/换源等 | **外观按原型**（卡片尺寸、3:4 封面、背景层次、圆角/间距/字体），**保留全部现有功能入口**；原型未展示的辅助功能保持可用，不借改造删除。 |
| 6 | 整合原型首页已固定，当前首页已有独立实现记录 | 首页不做结构改版，只做 Phase 1 回归与 token 校准。 |
| 7 | 整合原型新增资源详情页与媒体舞台 | 属于原型页面，必须落地；实现为新增 Route 并登记：`Route::SubscriptionResource`、`Route::SubscriptionStage`（命名可按现有 Navigation 风格微调），返回栈为 订阅 → 资源详情 → 内容舞台，返回按栈回退；先同步 `XY-ARCH-008`/`XY-SPEC-003`。 |
| 8 | 原型中的说明弹窗/统计数字/占位文案 | 与真实业务结果无关的说明/空态文案可按需简洁化，但不得改变原型布局层级与核心文案含义；凡计数/状态结果必须来自真实数据或明确空态。 |

---

## 3. 当前实现与最新原型差距盘点

> 盘点时间：2026-12-26；基于当前工作区文件与 `XY-IMPL-043`。行数为粗计数，仅用于判断拆分与门禁风险。

| 模块 | 当前实现（文件与事实） | 最新整合原型目标 | 差距/处理 | 归属阶段 |
|---|---|---|---|---|
| 根壳/导航/顶栏 | `app.slint` 669 行；`AppNavigation.slint` 302 行；桌面 4 项 + 窄屏 5 项；`AppTopBar.slint` 含头像账户菜单 9 项。 | 与 `XY-IMPL-042` 一致；圆角卡片、纸墨底、悬浮 nav、标题居中、图标按钮。 | 视觉校准 + 回归 | Phase 1 |
| 书架 | `BookshelfPage.slint` 699 行；`ShelfBookCard` 封面 4:3、卡片最大宽 210px、固定「纸墨馆藏」小字、卡片高 cover+88px；已有分组 chips、多选、移动/信息/换源。 | grid `auto-fill minmax(168px,1fr)` gap 14；card padding 10 radius 14；封面 3:4 radius 10；title 14px；页面/卡片/封面层次清楚。 | 视觉/尺寸/层次；功能全保留（已由 `XY-IMPL-046` 完成，见 Phase 2 状态） | Phase 2 已完成 |
| 发现 | `DiscoverPage.slint` 501、`DiscoverPanels.slint` 145、`ExploreBooksPage.slint` 199；宽屏已双栏，但右栏仅分类 chip（固定 132×40）+说明/编辑/刷新按钮，点分类跳 route 14 整页书单。 | 左搜索框 36 高 + 分组 chips + 列表；右栏：书源名 19px 衬线 → 分类 chips（自适应宽、高 34、padding 0 14、radius 10、wrap gap 8，无「分类」标签/说明）→ 阴影分隔线 → 书单区右上 30×30 列表/网格切换 → 书单（列表/网格）→ 加载更多；宽屏右栏内直接加载书单。 | 结构/交互重排；Binder 区分宽/窄选分类 | Phase 3 |
| 订阅 | `SubscriptionWorkspace.slint` 108；宽屏左 `SubscriptionSourcesPage`（150）+ 右 `SubscriptionArticlesPage`/`SubscriptionReaderPage`；添加订阅弹窗；数据模型已有 `group_name` 分类、`content_type` 类型（Article/Image/Audio/Video/Comic）、`cover_url`/`media_url`/`summary`/`content`/`read_progress`。 | 左：label + 更多图标、全部/未读/失败 chips、源列表；右：源图标+名称+刷新/更多 → 「分类」区（按所选源动态分类）→ 分隔线 → 视图切换 → 资源列表/网格 → 加载更多 → 点击资源进资源详情 → 按资源类型进视频/漫画/歌曲/文章舞台。 | UI 全量重排；Binder 补投影字段（不改 Core/Data）；新增资源详情/舞台 Route（先登记文档） | Phase 4 |
| 书源管理 | `SourcePage.slint` 367；宽屏左列表 + 右编辑表单/EmptyPane；页内常驻 JSON 导入区；表单单列；`BookSource` 已有规则字段与 `comment`/分组/启停/发现开关，但未投影为校验结果。 | 页头返回发现 + 标题「书源」+ 顶部「导入书源」弹窗；左搜索+全部/已启用/已停用 chips+列表；右详情头（图标/名称/状态 pill/更多）→ 规则校验 5 状态胶囊+重新校验 → 两列基本设置（名称/分组/地址/备注）→ 发现分类开关 → 底部重置/保存修改。 | 结构/视觉重排；规则校验由真实配置字段推导；导入弹窗化 | Phase 5 |
| 首页 | `HomePage.slint` 601；已按 `XY-IMPL-042` 改版。 | 沿用纸墨 v9 首页。 | 回归校准 | Phase 1 |
| 阅读页正文/chrome/菜单/换源 | `ReaderPage.slint` 1476；6 项三点菜单、目录/书签、词典、字体详情、缓存说明、换源当前实现；搜索/日志/重新分段为不可用提示。 | 正文/chrome/换源按当前实现（已与原型对齐）；6 项菜单与原型一致；目录/书签/搜索/缓存/日志/查词/字体详情/换源浮层齐全。 | 保留主体；补齐搜索/缓存/日志浮层 UI 壳与交互，接现有真实能力；不回归换源/菜单 | Phase 6 |
| 阅读设置 | 单页 360px 抽屉：主题色块、文字与排版（字体行、字号、字距 0–0.5 步进 0.1em 本地状态、行距/段距/首行缩进文本行）、`ReaderScriptSettings`、翻页模式；底部说明。 | 首页 5 入口（阅读主题/字体/排版/简繁设置/翻页模式）+ 重置；子页返回；排版含字号、字间距/行间距/段间距（三行：名称 56px + 滑块 flex + 数值 56px 右对齐，无小字）、对齐、缩进、段间距、页眉/页脚/正文四边边距；字体沿用四来源+导入详情；简繁默认关闭；翻页含覆盖/左右滑动/上下滚动（滚动后续阶段提示）与自动翻页。 | 结构/控件/本地状态改造；已接线项真实保持，未接线项本地预览并诚实说明 | Phase 6 |
| 弹窗/共享控件 | `PaperControls.slint`（`PaperButton`/`PaperIconButton`/`PaperPill`/`PaperPanel`）、各页弹窗；账户菜单 9 项部分入口 toast。 | 纸墨圆角卡片、soft/ghost 按钮、开关/表单栅格、模态标题与底栏按钮组统一。 | 共享视觉校准 | Phase 1 + 各页面阶段 |

---

## 4. 实施原则与文件组织

### 4.1 改动分层

1. **Slint 页面/组件**：布局、样式、控件、弹窗、浮层、页面本地视图状态（列表/网格、设置子页、分批展示 limit、弹窗开关）全部走 UI 层。
2. **Binder/投影最小改动**：
   - 发现：区分宽屏选分类（右栏内加载，不改 Route）与窄屏选分类（进 route 14）；改 `explore_ui.slint`/`DiscoverRoute.slint`/`bindings/explore.rs`。
   - 订阅：在 `SubscriptionArticleItem` / `SubscriptionUi` 投影中补齐已有字段（`group_name`、`content_type`、`cover_url`、`media_url`、`summary`、`content`、`read_progress`、`published_at` 等）及当前选中资源/分类/视图状态；新增资源详情与舞台路由及返回栈。
   - 书源：在 `SourceItem`/`SourceEditor` 投影中补齐已有字段的规则配置状态与 `comment`/分组（字段模型已存在，不改 Core 查询语义；按需在 Binder 从 `BookSourceListItem.source` 读取）。
   - 阅读：设置项优先复用 `ReaderUi` 现有字段；搜索/日志/缓存浮层所需字段优先复用现有投影，缺字段只在 Binder 补投影/命令，不改 Core 语义。
3. **不跨页面直读**：继续通过 `page_ui.slint`、`explore_ui.slint`、`routes/*` 装配层向页面传模型；页面不 import 其他页面。
4. **组件抽取**：
   - 发现与订阅共用的「列表/网格切换按钮」「书单/资源列表行」「书单/资源网格卡」「加载更多按钮」抽到 `ui/components/`（跨页面复用，符合 `XY-ARCH-007`）。
   - 阅读设置新组件沿用现有 `ReaderFontSettings`/`ReaderScriptSettings` 放在 `ui/components/` 的既有做法；页面专属子视图（如资源详情/舞台）放 `ui/pages/` 对应文件内或页面专属组件文件。

### 4.2 预计文件变动

| 类型 | 文件 | 说明 |
|---|---|---|
| 修改 | `ui/app.slint`、`ui/components/AppNavigation.slint`、`AppTopBar.slint`、`PaperControls.slint` | 根壳/导航/顶栏/共享控件视觉校准；`app.slint` 保持 ≤760 行并登记新 Route 分发 |
| 修改 | `ui/pages/BookshelfPage.slint` | 书架卡片尺寸、3:4 封面、背景层次；保留全部功能 |
| 修改/新增 | `ui/pages/DiscoverPage.slint`、`ui/components/DiscoverPanels.slint`、`ui/routes/DiscoverRoute.slint`、`ui/explore_ui.slint`、`bindings/explore.rs`、`ui/components/ExploreBooksPage.slint`（或抽出的列表/网格组件）、新增 `ui/components/ContentCards.slint`（共享列表/网格切换与卡片） | 发现双栏定型 |
| 修改/新增 | `ui/pages/SubscriptionSourcesPage.slint`、`SubscriptionArticlesPage.slint`、`SubscriptionWorkspace.slint`、新增 `ui/pages/SubscriptionResourcePage.slint`、`SubscriptionStagePage.slint`、`ui/routes/SubscriptionWorkspace.slint`、`bindings/subscription.rs`、`navigation.rs`、`shell/routing` 相关 | 订阅完整双栏 + 分类/资源 + 资源详情 + 四类内容舞台；新增 Route 前先更新 `XY-ARCH-008`/`XY-SPEC-003` |
| 修改 | `ui/pages/SourcePage.slint`、`SourceEditorForm`/导入弹窗子组件、`bindings/source.rs`、`ui_model.rs`（投影字段） | 书源管理双栏、配置校验、表单、导入弹窗；保留现有编辑/导入行为 |
| 修改/新增 | `ui/pages/ReaderPage.slint`、`ui/components/ReaderFontSettings.slint`、`ReaderScriptSettings.slint`、`ReaderFontDetail.slint`；新增 `ReaderSettingsSheet.slint`、`ReaderLayoutSettings.slint`、`ReaderSearchSheet.slint`、`ReaderLogSheet.slint`、`ReaderCacheSheet.slint`（名称可按实现落地）；`shell/overlay.rs`、`bindings/reader.rs`、`page_ui.slint` | 阅读设置首页/子页 + 搜索/缓存/日志浮层；新增 Overlay 先更新文档；`ReaderPage` 只留宿主/接线/挂载 |
| 修改 | `ui/theme.slint` | 仅补原型需要且现有缺失的语义 token；不复制页面私色值 |
| 文档 | `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md`、`XY-SPEC-003`（路由/浮层/投影字段）、`README.md`、`00-项目文档总索引.md`、必要时 `XY-OVERVIEW-001...` | 路由/浮层登记 + 阶段完成同步 |

### 4.3 拆分与代码规模原则

- `ReaderPage.slint`（1476 行）不再堆积新 UI：设置子页与搜索/日志/缓存浮层全部落独立组件，`ReaderPage` 仅保留宿主、状态接线与挂载；阶段验收要求 `ReaderPage` 行数较改造前下降或持平。
- `app.slint` 只保留根壳、Theme/Reveal 绑定与 RouteHost 分发；路由分支继续在 `routes/*`。
- 一个组件不同时承担页面布局与业务投影；纯展示组件只接收属性与回调。

---

## 5. 分阶段实施方案

> 建议实施顺序：**Phase 0 → 1 → 2 → 3 → 4 → 5 → 6A → 6B → 7**；其中 Phase 6A（阅读设置）与 Phase 6B（阅读浮层）可交换，所有阶段均为“与原型一致 + 符合规范”的必做范围，不再有“默认不做”的原型页面。

### Phase 0：基线冻结与验收夹具（0.5 天）

**目标**：动手前确认基线、门禁、验收方法，防止 WIP 混杂与回归不可比。

**步骤**：

1. 核对 `git status --short`，记录未提交文件；确认无运行中的引擎/UI 并发改动；如需要，按提交边界保留当前 UI WIP 快照，不覆盖用户改动。
2. 运行现有门禁并记录基线：`python3 tools/ui_gate.py`、`cargo test -p xingyue-reader-slice`、`cargo build -p xingyue-reader-slice`（按实际 cargo 工作区）；记录 `app.slint` 行数（当前 669）。
3. 用现有截图/启动方式采集 1280×800、880×640、720×520 当前页面基准图，存 `docs/test/evidence/ui-redesign-20261226/baseline/`。
4. 明确测试夹具方案：生产默认真实空态；验证填充态时用仅测试环境的 seed/fixture（书源、分类、资源、日志等）并标识 `fixture` 模式；不写死进生产路径。
5. 建立《原型区块对照清单》：按整合原型逐页列出区块/控件/状态，作为各阶段验收勾选项与 Phase 7 对照表。

**验收**：工作区状态与基线清楚；三尺寸基准截图齐全；门禁/测试基线已记录；没有生产代码改动。

---

### Phase 1：根壳、共享控件与首页回归校准（1 天）

**目标**：先校准全局骨架与共享视觉，后续各页只做局部改造。

**涉及文件**：`ui/theme.slint`、`ui/components/PaperControls.slint`、`AppNavigation.slint`、`AppTopBar.slint`、`HomePage.slint`（回归）、`app.slint`。

**具体步骤**：

1. **Token 审计**：检查 `theme.slint` 是否覆盖原型页面底、卡面、柔和面、描边、阴影、强调色、字号、圆角、间距；只补确认缺失的语义 token，不把 `#hex` 写进页面。
2. **导航与顶栏**：桌面 4 项导航（书架/发现/订阅/首页）+ 窄屏 5 项；核对图标/标题间距、圆角卡片底、当前项强调色；顶栏按 `XY-DESIGN-005` 与整合原型为「面包屑左对齐 + 右上头像」，不是标题居中；头像账户菜单 9 项与原型一致。
3. **共享控件**：核对 `PaperButton`（主/柔和/幽灵/危险，compact）、`PaperIconButton`（38×38、tonal/active）、`PaperPill`、`PaperPanel` 及页面内开关/输入框/下拉/模态遮罩；按原型补齐需要的变体，不新增未使用控件。
4. **页面标题与空态规范**：统一页面 head 边距、标题字号（原型桌面 26px、≤900px 响应式 22px；本次统一 26px）、简洁空态；去掉与原型冲突的多余说明。
5. **首页回归**：确认现有首页结构（继续阅读、三统计卡、最近阅读、本地读者、今日一句、编辑推荐）无回归；只做 token/间距微调。

**验收**：1280×800/720×520 根壳、导航、顶栏、账户菜单截图与原型无明显结构偏差；交互/返回栈不变；`app.slint` ≤760 行，`ui_gate.py`、`cargo test`、`cargo build` 通过；页面无硬编码色值/字号。

**实施状态（2026-12-26，已完成）**：`XY-IMPL-045`；证据 `docs/test/evidence/ui-redesign-20261226/phase1_shell.md` 与 `phase1-shell/`（12 张三尺寸页面 + 2 张账户菜单）；`ui_gate` 通过（`app.slint=715`，0 error/0 warning）、切片 22 passed/2 ignored、`cargo build` 通过。已修正本处两处表述歧义（顶栏不是标题居中；标题按原型桌面 26px）。

---

### Phase 2：书架卡片与背景层次改造（1–1.5 天）

**目标**：按原型修正卡片偏大、封面比例与背景层次，同时保留全部现有功能。

**涉及文件**：`ui/pages/BookshelfPage.slint`（`ShelfBookCard` 及页面布局）、`theme.slint` 中书架相关 token（如确需）。

**具体步骤**：

1. **页面与网格**：桌面 padding 按原型换算约 `14px 30px 44px`，窄屏约 `12px 16px 36px`；grid 对齐原型 `repeat(auto-fill, minmax(168px, 1fr))`、gap 14px，窄屏 2 列 gap 10px；去掉固定最大宽 210px 造成的过大观感。
2. **封面与卡片**：`ShelfBookCard` 封面改 **3:4**，圆角约 10px、封面内边距约 10/9/9；卡片 padding 约 10px、圆角 14px；标题 14px、作者 10px；封面高按新宽与 padding 以 3:4 计算，移除旧 4:3 公式。
3. **背景层次**：页底用 `paper-bg`（#F2EFE7），卡片底用原型卡面色对应语义 token，封面托底/描边/阴影独立 token，保证「页面底 < 卡片 < 封面」层次清晰但不突兀；深色模式用 `theme-dark` 对应 token；不在页面写死色值。
4. **保留交互与功能**：多选、分组筛选 chips、移动分组、书籍信息、换源、卡片菜单等入口全部保留并统一样式；选中/悬停态与原型一致。
5. **占位封面文案**：按原型保留封面装饰性小标签；若原型对应状态已无该文案，则按原型去掉，仅保留真实书名/作者信息。

**验收**：1280×800 书架一屏卡片数量/尺寸接近原型；封面 3:4 无拉伸；卡片/页面/封面层次明显；720×520 两列不溢出；多选/分组/菜单逐项可用；截图存 `docs/test/evidence/ui-redesign-20261226/phase2-shelf/`；`ui_gate` 通过。

---

**实施状态（2026-12-26，已完成）**：`XY-IMPL-046`；证据 `docs/test/evidence/ui-redesign-20261226/phase2_shelf.md` 与 `phase2-shelf/`（1280×800/880×640/720×520）；`ui_gate` 通过（`app.slint=715`，0 error/0 warning）、切片 22 passed/2 ignored、`cargo build` 通过。验证中确认 720×520 按原型 auto-fill + `XY-DESIGN-005` Rail 为 3 列（原“两列不溢出”口径修正并登记，Compact <600 才 2 列）；占位封面保留现有色板，仅调尺寸/圆角/层次。

---

### Phase 3：发现双栏定稿（2 天）

**目标**：把发现页改为整合原型定稿的「左列表 + 右书源名/分类/书单」闭环，去掉多余说明，宽屏右栏内加载书单。

**涉及文件**：`ui/pages/DiscoverPage.slint`、`ui/components/DiscoverPanels.slint`、`ui/routes/DiscoverRoute.slint`、`ui/explore_ui.slint`、`bindings/explore.rs`、`ui/components/ExploreBooksPage.slint`、共享 `ContentCards.slint`（与订阅共用）。

**具体步骤**：

1. **左栏**：
   - 页头标题「发现」+ 右上「管理书源」按钮，去掉标题下多余副标题/说明。
   - 搜索框高约 36px，含图标与占位“搜索书名或作者，回车搜索”；下方分组 chips：「全部」+ 真实书源分组（模型无分组时只显示「全部」，不使用原型假分组名）。
   - 源列表项按原型 `.row-card`：小图标/首字、名称、辅助信息（真实字段有则保留）；选中项 `accent-soft` 底；点击切源后右栏回到该书源首态。
2. **右栏结构（严格按原型顺序）**：
   - 顶部仅当前书源名（19px 衬线、600），删除“当前书源分类 · 共 N 个”等说明；刷新/编辑入口保留在左栏列表项操作或右上「管理书源」，不占右栏。
   - 分类区**无「分类」标题**；分类 chip 自适应宽度、高约 34px、左右 padding 14px、圆角 10px、flex wrap、gap 8px；不要固定 132px 宽。
   - 分类区/书单区之间使用原型 `.discover-divider` 阴影分隔线。
   - 书单区右上角 30×30 图标按钮切换列表/网格，仅图标，无文字；下方直接显示书单，不出现“分类书单”等字。
3. **书单列表/网格与加载更多**：
   - 列表行：约 38×52 3:4 小封面、书名、作者/状态/标签行；网格卡：3:4 封面、书名、作者、标签；样式用 `surface`/`border`/radius token。
   - 默认每批条数沿用现有 `ExploreUi` 分页大小；底部「加载更多」仅在 `books-has-more` 时显示，点击调用现有 `load-more`；加载中禁用/显示加载中文案；空/错状态与原型 `empty-tip` 风格一致。
   - 列表/网格切换为本地视图状态：默认列表；切分类保留当前视图模式；切书源回默认列表（与原型 JS 行为一致）。
4. **选择分类**：
   - 宽屏（`layout-class >= 2`，≥840）：点分类在右栏内加载书单并高亮选中，不跳转 Route。
   - 窄屏（<840）：保留现有 `open-category` → route 14 整页书单路径。
   - 在 Binder/Route 装配层区分宽屏选择与窄屏跳转（最小改 `ExploreUi` 投影与 `DiscoverRoute` 绑定），不改 Core/Data。
5. **文案/状态对齐**：无书源、无分类、分类无书单、加载中、加载失败等状态使用原型同等布局与简洁文案；不得写死原型样例源/书单。

**验收**：1280×800/880×640 发现页右栏顺序、无多余说明、分类 chip 自适应换行、分隔线、视图切换、加载更多均与原型一致；切分类右栏内刷新且选中态正确；720×520 仍能进入书单页；截图存 `docs/test/evidence/ui-redesign-20261226/phase3-discover/`；`ui_gate`、`cargo test`、`cargo build` 通过。

**实施结果（2026-12-26，已完成）**：见 `XY-IMPL-047`；共享 `ui/components/ContentCards.slint`，重写 `DiscoverPanels.slint`/`DiscoverPage.slint`/`ExploreBooksPage.slint`，`bindings/explore.rs` 宽/窄分类路由区分，`navigation.rs` 宽屏 `ExploreBooks => Discover` 归一与测试；`ui_gate` 通过（`app.slint=715`）、切片 23 passed/2 ignored、`cargo build` 通过；三尺寸与交互证据 `phase3_discover.md`、`phase3-discover/`。补充：右栏源名/分类/分隔线/视图切换固定，仅书单区滚动；网格列宽按 ScrollView 12px 视口预留计算，840×520 滚动与 1280×800 回归已验证。

---

### Phase 4：订阅双栏、分类、资源、资源详情与四类舞台（3–4 天，真实投影优先）

**目标**：**完整还原整合原型订阅流程**：左源列表 + 右源头部/「分类」/资源列表网格/加载更多 + 点击进资源详情 + 按资源类型进视频/漫画/歌曲/文章舞台；全部基于现有真实模型字段投影，不写死原型数据。

**前置文档动作**：新增 `Route::SubscriptionResource`、`Route::SubscriptionStage`（最终命名按 `navigation.rs` 现有风格）前，先更新 `XY-ARCH-008` 路由表与 `XY-SPEC-003` 页面/投影字段；返回栈由 App Shell/Router 维护。

**涉及文件**：`ui/pages/SubscriptionSourcesPage.slint`、`SubscriptionArticlesPage.slint`、`SubscriptionWorkspace.slint`、`ui/routes/SubscriptionWorkspace.slint`、现有 `SubscriptionAddDialog.slint`、新增 `ui/pages/SubscriptionResourcePage.slint`、`SubscriptionStagePage.slint`、`bindings/subscription.rs`、`navigation.rs`、`ui_model.rs`、`app.slint`、共享 `ContentCards.slint`。

**数据映射（现有模型，不改 Core/Data/schema）**：

| 原型字段/行为 | 真实数据来源 |
|---|---|
| 订阅源列表、名称、图标首字、刷新状态 | `SubscriptionSource`（name、kind、source_url、group_names、last_update_status/error、is_enabled） |
| 左栏 chips：全部/未读/失败 | 计数由当前源列表真实状态推导（失败 = `last_update_status == "error"`；未读按已加载文章 `is_read == false` 统计，无法准确覆盖未加载数据时标注/不显示假数字，按现有 Feature 能力） |
| 当前源分类「全部」+ 动态分类 | 当前源已加载 `SubscriptionArticle.group_name` 去重聚合；无 `group_name` 的归「未分类」或只在「全部」出现（按原型「全部」始终存在）；不写死原型分类 |
| 资源类型标签/舞台路由 | `SubscriptionArticle.content_type`：Article=文章、Video=视频、Audio=音频/歌曲、Comic=漫画、Image=图片（图片按漫画/图片查看舞台） |
| 资源标题/摘要/封面/时间/时长信息 | `title`、`summary`、`cover_url`、`pub_date`/`published_at`、`content`、`media_url`；缺失时以首字/标题占位，不造假封面 |
| 阅读/查看进度 | `is_read`、`read_progress`，沿用现有阅读页保存/标记已读命令 |
| 列表/网格切换、分类筛选、加载更多 limit | UI 本地状态：分类/源切换重置 limit；每批数量按原型当前演示 4 条（可按列表密度核对调整并写入记录）；数据超限显示「加载更多」，不足显示禁用/「已全部加载」 |

**具体步骤**：

1. **Binder 投影**：扩展 `SubscriptionArticleItem` 或新增 `SubscriptionResourceItem`：`index/title/summary/group/category/kind/kind_key/cover_url/media_url/content/time_text/is_read/read_progress/source_name` 等；`SubscriptionUi` 投影当前选中源、选中分类、视图模式、limit/已展示资源、当前资源详情、当前舞台类型/进度；命令沿用/扩展现有订阅打开、刷新、进度保存、标记已读。仅 Binder/Navigation/UI 层改动，不新增数据库字段。
2. **左栏**：
   - 顶部 label「订阅源」+ 更多图标按钮（无真实更多操作则明确暂不可用提示）；chips「全部 N / 未读 N / 失败 N」按能取得的真实计数展示，取不到整源未读总数时不写死假数，可仅显示可用筛选并如实标记；列表项按原型：圆角图标（首字/真实图标 URL）、订阅名、真实副标题/状态、选中态。
   - 页头右上「添加订阅」按钮打开现有添加订阅弹窗（按共享模态样式统一）。
3. **右栏**：
   - 头部：图标 + 源标题（19px 衬线）+ 刷新/更多图标按钮；刷新接现有真实刷新命令。
   - 「分类」标题 + 分类 chips（自适应换行，与发现 chip 同风格）；动态聚合自当前源文章；点击筛选资源列表并重置 limit。
   - 分隔线 + 右上视图切换按钮（30×30 图标）；资源列表行（小封面/首字、标题、meta、右侧类型标签/时间）与网格卡（封面 3:4、封面内或角落类型标签、标题、meta）；默认列表视图；空态按原型 `empty-tip`（如「这个分类下暂无资源 / 切换其他分类，或稍后刷新订阅。」）。
   - 「加载更多」：按 UI limit 分批展示真实资源；全部展示后按钮禁用并显示「已全部加载」；无数据时隐藏/禁用按原型。
   - 点击资源：记录选中资源 id，push `Route::SubscriptionResource` 进入资源详情。
4. **资源详情页**（`SubscriptionResourcePage.slint`）：按原型 `resource-detail-panel`：左大封面占位（真实封面或首字，沿用原型色块/渐变风格由 token 管理，不写死 hex 于页面）+ 右侧标题、两个 pill（「内容分类：X」「资源类型：Y」，用真实值）、来源 · 时间/元信息、简介描述（真实 summary/content）、主按钮（文案按类型：播放视频 / 阅读漫画 / 播放歌曲 / 阅读文章 / 查看图片）。主按钮 push `Route::SubscriptionStage`；返回回订阅双栏（不重置原分类/视图/limit）。
5. **内容舞台页**（`SubscriptionStagePage.slint`）：按原型 `#view-int-resource-stage`：
   - 顶栏返回资源详情 + 标题（视频播放/漫画阅读/歌曲播放/文章阅读/图片查看，按真实 `content_type`）。
   - 视频：舞台屏幕占位 + 进度条 + 时间 + 文案“视频播放占位 · 标题”；现有后端为媒体进度占位（`SubscriptionReaderPage` 现有 `is-media`/`step` 逻辑），接入真实播放内核前不得伪装已解码播放；进度映射现有保存命令。
   - 漫画/图片：漫画页/图片查看占位区（页头标题、分镜/图片占位、页脚页码与“漫画阅读占位”），页码/进度来自真实 `read_progress`，保存/标记已读沿用现有命令；有 `media_url`/`content` 时可显示真实图片/文本。
   - 歌曲/音频：唱片/封面占位 + 标题/来源 + 进度条与播放控制；同样标明占位播放，不伪造音频解码。
   - 文章：文章阅读舞台（复用 `SubscriptionReaderPage` 现有文章分页/正文/进度保存/标记已读，按原型舞台样式排布）。
   - 舞台内“返回”回资源详情；系统返回按 Router 返回栈逐级回退；窄屏保持单栏可滚动。
6. **路由与返回栈**：`navigation.rs` 新增上述 Route 枚举与 code/label 映射、返回父级与路由恢复；`app.slint` 路由分发；返回按钮统一走现有返回命令；深链/恢复默认回订阅；不新增页面内私有返回栈。
7. **测试夹具**：如现有测试数据无法覆盖四类资源与分类，在测试/演示 seed 中提供真实模型结构的 fixture（仅显式开关启用）用于截图验收；生产默认不注入。

**验收**：

- 1280×800/880×640 全流程截图与原型逐区块一致：订阅双栏（左源列表 + 右头部/「分类」/分隔线/视图切换/资源列表或网格/加载更多）→ 点击资源 → 资源详情（大封面/标题/分类 pill/类型 pill/来源/简介/主按钮）→ 对应视频/漫画/歌曲/文章舞台 → 逐级返回保留之前筛选与视图状态。
- 所有显示的分类、类型、标题、数量、状态均来自真实数据或明确空态；无写死原型样例数据；四类资源路由按真实 `content_type` 正确分发。
- 720×520 单栏/可滚动不溢出，添加订阅弹窗正常；`ui_gate`、`cargo test`、`cargo build` 通过；证据 `docs/test/evidence/ui-redesign-20261226/phase4-subscription/`。

---

### Phase 5：书源管理双栏、配置校验与导入弹窗（2 天，已完成）

**目标**：按原型定稿书源管理页；规则校验由真实书源配置推导；保留全部现有编辑/启停/导入功能。

**涉及文件**：`ui/pages/SourcePage.slint`、`SourceEditorForm`/导入弹窗子组件、`bindings/source.rs`、`ui_model.rs`（书源投影字段）、`theme.slint`（如缺 token）。

**数据映射（现有 `BookSource` 字段）**：

| 原型字段/行为 | 真实数据来源与判定 |
|---|---|
| 左列表名称/地址/分组/启停 | `BookSource.name`、`source_url`、分组名、`is_enabled` |
| 详情头状态 pill | `is_enabled` → 已启用/已停用 |
| 五项规则校验 | 配置完整性判定：**搜索**=搜索 URL 或 `rule_search_json` 有值；**详情**=`rule_book_info_json` 有值；**目录**=`rule_toc_json` 有值；**正文**=`rule_content_json` 有值；**发现**=`is_explore_enabled` 且（`explore_url` 或 `rule_explore_json` 有值）。源停用或对应规则为空 → `—`；发现开启但缺 URL/规则等部分缺项 → `部分`；完整 → `✓`。**「重新校验」重新读取已保存配置并重算**，不声称执行网络请求。 |
| 基本设置字段 | 名称=`name`；分组=`group_names`；书源地址=`source_url`；备注=`comment`；发现分类开关=`is_explore_enabled` |
| 左栏 chips 全部/已启用/已停用 | 由当前书源列表真实计数 |
| 导入书源弹窗 | 复用现有 `import-sources` 回调与 Legado JSON 解析校验，仅把页面内常驻文本区迁入模态弹窗 |

**具体步骤**：

1. **页头**：返回按钮（回发现）+ 标题「书源」+ 右侧「导入书源」按钮；点击打开模态弹窗（textarea + 取消/导入按钮），保留 JSON 数组/单对象导入与错误反馈。
2. **左列表**：搜索框（占位“搜索书源名称、分组或地址…”，本地过滤或真实查询按现有能力）；chips 全部/已启用/已停用；列表项按原型 `.row-card`（图标、名称、副标题、右侧启停开关/状态），启停操作保留二次/即时行为与原有确认逻辑（若现有直接切换则保持现有语义，不新增确认弹窗）。
3. **右详情**：
   - 头部：书源图标 + 名称 + 状态 pill + 更多菜单图标（无真实菜单项时点击提示暂不可用或保留现有操作入口，不造假菜单动作）。
   - 规则校验区：如数据映射表推导 5 个 check-pill（`check-pill`/`warn`/`neutral` 样式按原型），右侧「重新校验」按钮重算并 toast「已重新校验」；不得写死固定结果。
   - 基本设置：两列表单栅格（名称/分组；书源地址/备注整行），label 上置、输入框圆角 10；发现分类开关映射 `edit_explore`，保存时沿用现有提交字段。
   - 底部操作：重置（恢复当前编辑对象已保存值）+ 保存修改（沿用现有 `save-source` 命令、未保存提示/校验错误、成功后刷新列表与详情）。
4. **空态/响应式**：未选书源右栏显示原型简洁空态；无书源左栏空态 + 导入引导；720×520 双栏可保持可用或按现有响应式规则折叠，弹窗内滚动。
5. **保存后校验刷新**：保存规则/地址/发现开关后重新投影该校验结果，保证「重新校验」与保存后立即显示一致。

**验收**：1280×800/880×640 与原型结构一致（页头、双栏、搜索/chips、详情头、5 项校验 pill、两列表单、发现开关、底部操作）；修改 URL/启用状态/发现开关后校验状态真实变化；导入弹窗、编辑保存、重置、未保存确认不回归；720×520 不溢出；截图存 `docs/test/evidence/ui-redesign-20261226/phase5-sources/`；`ui_gate`、`cargo test`、`cargo build` 通过。

---

### Phase 6A：阅读设置拆分子页与排版控件（2–2.5 天，UI-first；已完成 2026-12-26）

**目标**：按原型把阅读设置从单页 360px 抽屉拆为「首页 + 阅读主题 / 字体 / 排版 / 简繁设置 / 翻页模式」子页；控件、布局、文案、默认值与原型一致；已接线设置真实生效，未接线设置诚实预览。

**涉及文件**：`ui/pages/ReaderPage.slint`、`ui/components/ReaderFontSettings.slint`、`ReaderScriptSettings.slint`、`ReaderFontDetail.slint`；新增 `ui/components/ReaderSettingsSheet.slint`（首页 + 子页框架）、`ReaderLayoutSettings.slint`（排版子页）；必要时 `theme.slint` 补开关/滑杆 token。

**具体步骤**：

1. **抽屉结构**：保持右侧 360px 抽屉（桌面）与现有遮罩/点击外部关闭；首页标题「阅读设置」+ 关闭按钮；进入子页显示返回箭头 + 子页标题 + 关闭按钮；打开设置时回首页；Esc 先返回首页再关抽屉（与现有浮层关闭顺序规范一致，若影响现有 Esc 栈则按 Shell Overlay 顺序统一处理）。
2. **设置首页**：5 个入口行（图标 + 标题 + 当前值摘要/右箭头）：阅读主题、字体、排版、简繁设置、翻页模式；底部「重置阅读设置」按钮（推荐范围：只重置本面板中可恢复的本地/已接线项，不静默删除导入字体/书签等用户数据）。
3. **阅读主题子页**：4 个主题卡（米白默认、护眼、墨夜、豆沙），色值与文字色从 `theme.slint` 的 reader 主题映射取（原型 default #EFE8DC/fg #2B2620/card #FBF9F4；eye #E7E1CE；night #151916；bean #F0E2DC，以现行 `theme.slint` 映射为准）；显示名称/选中描边或勾选；点击切换真实 `theme-index`。
4. **字体子页**：复用现有 `ReaderFontSettings`（系统默认 + 三款按需下载字体：思源宋体 SC 地区子集、霞鹜文楷 GB、霞鹜文楷屏幕版 GB + 导入字体/字体详情）；不新增苹方/思源黑体；字体元数据仍走 Binder `font_catalog`；下载/导入现有行为不回归。
5. **排版子页**：
   - 顶部「字体大小」：按原型减号/数值/加号或滑块（与现有字号接线字段一致）。
   - 三行滑杆统一结构：**左侧名称固定约 56px + 中间滑块 flex 铺满 + 右侧数值固定约 56px 右对齐**，无小字说明；三行左右列严格对齐：
     - 字间距：范围 0–0.50em，步进 0.01em，默认 0，显示两位小数（如 `0.00`）；滑块内部 0–50 对应 `em = value / 100`。
     - 行间距：范围 1.00–3.00，步进 0.05，默认 1.60，显示两位小数。
     - 段间距：范围 0.00–3.00em，步进 0.10，默认 0.50，显示两位小数。
   - 对齐方式：左对齐/两端对齐/居中/右对齐（按原型控件）；缩进：首行缩进开关/参数（0–2em，按原型）；页边距：页眉、页脚、正文四边边距参数行（范围/默认按 `XY-DESIGN-006` 与现有设置模型核对；无后端字段的用本地状态）。
   - **接线边界**：已由 `ReaderUi` 接入的参数（如字号/主题/字体/简繁/翻页现有项）必须真实生效；尚未由 `XY-PLAN-015` 排版接线消费的参数为本地 UI 预览，底部以统一说明标注“部分排版参数为界面预览，实际排版接线见 XY-PLAN-015 Phase 6+”，不宣称已作用于正文。
6. **简繁设置子页**：复用 `ReaderScriptSettings`：简体/繁体 + 繁简转换开关，默认关闭；不恢复已去掉的合规提示。
7. **翻页模式子页**：覆盖/左右滑动/上下滚动（滚动模式按 `XY-PLAN-015` 独立 Phase 7：点击显示 toast“上下滚动将在后续阶段提供”，不伪装可用）+ 自动翻页开关（已有接线则真实，否则本地预览并说明）。（2026-12-27 后注：滚动模式已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现并接入 UI，`XY-DESIGN-006` 补充 7；本条为 Phase 6A 历史要求）
8. **ReaderPage 瘦身**：原单页设置内联块移除，仅挂载 `ReaderSettingsSheet` 并转发现有回调；正文排版、chrome、目录/书签、词典、字体详情、换源弹层现有行为不回归。

**验收**：1280×800/720×520 逐项核对：首页 5 入口、子页返回、主题 4 卡、字体四来源+导入详情、排版三滑杆左右列对齐且无小字、对齐/缩进/边距齐全、简繁默认关闭、翻页滚动项明确提示；三滑杆数值/格式/默认值正确；Esc/关闭顺序正确；已接线项真实生效，未接线项不伪装；截图存 `docs/test/evidence/ui-redesign-20261226/phase6a-reader-settings/`；`ui_gate`、`cargo test`、`cargo build` 通过；`ReaderPage` 行数下降或持平。（后注：其中“翻页滚动项提示”已被滚动模式真实落地取代，见 `XY-PLAN-015` Phase 7 / `XY-IMPL-053`）

**实施状态（2026-12-26，已完成）**：`XY-IMPL-050`；新增 `ReaderSettingsSheet.slint`（首页 + 5 子页框架）与 `ReaderLayoutSettings.slint`（三滑杆/缩进/对齐/页边距预览），重构 `ReaderFontSettings.slint` 抽出可复用 `ReaderFontPage`，`ReaderScriptSettings.slint` 增 `show-title`，`theme.slint`/`xy-reader-model`/`xy-render` 接通豆沙主题；`ReaderPage.slint` 1686→**1389 行**（移除旧设置内联块）、`app.slint=705`；`ReaderUi` 新增 `reader-settings-page` 属性与 `set-reader-settings-page` 回调，Esc 子页先回首页；字号/字距/行距/段距/缩进/主题/字体/简繁/翻页模式真实生效，对齐/页边距/自动翻页为本地预览并标注，上下滚动 toast 提示；`ui_gate` 通过（705 行，0 error/0 warning）、单核 `cargo build` 通过（4m00s）、切片 `23 passed / 2 ignored`、模型/渲染相关定向测试 5+12+5 passed；三尺寸截图 21 张归档 `docs/test/evidence/ui-redesign-20261226/phase6a-reader-settings/`，说明见 `phase6a_readersettings.md`。下一步 Phase 6B 阅读搜索/缓存/日志浮层。

---

### Phase 6B：阅读搜索、离线缓存与阅读日志浮层（1.5–2 天，原型 UI 完整 + 真实能力优先）

**目标**：补齐整合原型中阅读页的搜索/离线缓存/阅读日志浮层，使阅读页菜单与原型 6 项操作及浮层全部可用；UI 结构、控件与交互与原型一致，不写死假数据。

**前置文档动作**：如新增 `Overlay::ReaderSearch`/`Overlay::ReaderCache`/`Overlay::ReaderLog`（按 `shell/overlay.rs` 现有命名风格），先同步 `XY-ARCH-008` 浮层表与 `XY-SPEC-003`；Overlay 开关仍归 Shell，页面只发回调；Esc/遮罩逐层关闭顺序纳入现有 overlay 栈。

**涉及文件**：`ui/pages/ReaderPage.slint`、新增 `ui/components/ReaderSearchSheet.slint`、`ReaderCacheSheet.slint`、`ReaderLogSheet.slint`（命名可落地调整）、`shell/overlay.rs`、`bindings/reader.rs`、`page_ui.slint`。

**具体行为（按原型结构）**：

1. **阅读搜索浮层**（原型 `#irSearchLayer`，宽约 580px 底部/浮层结构）：标题「阅读搜索」+ 关闭按钮；输入框占位“输入关键词，搜索本书内容”；搜索按钮/回车触发；提示词 chips（原型“星阅/章节/阅读进度”可替换为当前书名/章节相关真实词，或按原型保留静态提示）；结果计数区 + 结果列表（章节/页码/片段）或空态/未输入态。
   - 真实能力：优先使用读者模型/Binder 可得的本章/本书文本或目录做本地匹配；若当前投影没有可检索文本，输入搜索后显示诚实状态「暂未接入全书检索能力」/空态，不生成假结果。
   - 测试夹具：可注入少量真实结构匹配结果用于验收填充态（仅测试模式）。
2. **离线缓存浮层**（原型 `#irCacheLayer`）：标题「离线缓存」+ 副标题“本章已缓存 1 章 · 约 42 KB”类统计（使用现有缓存统计/清理能力，若 Reader Binder 尚未暴露缓存字段则从现有缓存 Feature/Host 投影补充只读统计，不改 Core）；内容区：缓存统计/缓存章节列表或空态、清理按钮（接现有真实清理命令）、关闭。
   - 无章节级缓存明细能力时显示总缓存统计与当前章缓存状态（可取得则显示，否则诚实“缓存明细暂未提供”），不写死“42 KB”。
3. **阅读日志浮层**（原型 `#irLogLayer`，居中卡片宽约 440px）：标题「阅读日志」+ 副标题“加载、换源、刷新、缓存与书签操作记录”；日志列表（时间/操作/内容，倒序）或空态；「清空日志」「关闭」按钮。
   - 真实能力：如现有运行态有可捕获的阅读事件，可在 Binder/Reader 层记录**会话内**真实操作（加载章节/换源/缓存/书签/撤销等）；无持久化则标明“日志仅保留本次会话”或空态「暂无阅读日志」，不写死演示条目。
   - 长期持久化另列后端切片（`XY-PLAN-012` 候选），本轮不伪造持久化。
4. **阅读菜单与现有浮层回归**：三点菜单 6 项（换源/刷新/离线缓存/添加或移除书签/重新分段/日志）中「离线缓存」「日志」「搜索」入口打开新浮层；「重新分段」维持暂不可用提示（需后端排版）；目录/书签抽屉、词典选词浮层、字体详情、换源弹层现有行为按回归清单验证，不改变 `§4.9`。
5. **遮挡/尺寸**：宽 720/1280 自适应；窄高窗口内部滚动；Esc/点击遮罩关闭不误关下层；与现有 Overlay 栈顺序一致。

**验收**：6 项菜单逐项打开对应浮层/行为；搜索/缓存/日志浮层布局、标题、按钮、空态与原型一致；有真实数据时显示真实内容，无真实数据时显示说明/空态不造假；填充态使用仅测试夹具截图与原型对照；回归目录/书签/词典/换源/字体详情；截图存 `docs/test/evidence/ui-redesign-20261226/phase6b-reader-layers/`；`ui_gate`、`cargo test`、`cargo build` 通过。

**实施状态（2026-12-26，已完成）**：`XY-IMPL-051`；新增 `ui/components/ReaderSearchSheet.slint`（388 行；实际标题按原型「搜索本书」）、`ReaderCacheSheet.slint`（335 行）、`ReaderLogSheet.slint`（256 行）；`ReaderPage.slint` 挂载三浮层并移除旧占位缓存弹窗（1429 行），`app.slint=727`（≤760）；新增 `Overlay::ReaderSearch`（priority 1，与 `ReaderCache`/`ReaderLog` 同层），`ReaderUi` 增三浮层投影/回调，`AppState` 增会话级搜索/日志字段（不落库）；搜索真实匹配当前章原文、最多显示 6 条并按 Anchor 跳转；缓存取真实 `CacheOverview` 章节汇总 + 当前章门控状态，清理沿用二次确认并写日志；日志倒序记录本次会话真实操作（最多 30 条，不持久化）；修复搜索面板高度与 chips 对齐、缓存说明截断、清理后当前章仍显示已缓存、禁用按钮弱视觉、toast 遮挡弹层、日志空态孤字、720×520 窄高 toast 遮挡与菜单打开后 Esc 焦点丢失；`ui_gate` 通过（727 行，0 error/0 warning）、低内存 `cargo rustc` 构建通过（3m27s）、切片 `cargo test` 23 passed / 2 ignored；三尺寸 30 张截图归档 `docs/test/evidence/ui-redesign-20261226/phase6b-reader-layers/`，说明见 `phase6b_reader_layers.md`；边界：仅当前章搜索（原文匹配）、无逐章缓存明细/缓存全部章节、日志不持久化。Phase 7 全量回归与文档收口见补充 11（任务 #75，`XY-IMPL-052`）。

---

### Phase 7：全量回归、证据归档与文档收口（1 天）

**目标**：确认全量合并无回归、与原型逐页对照通过、文档一致。

**步骤**：

1. 三尺寸（1280×800、880×640、720×520）全页面回归：书架、发现（含书单列表/网格/加载更多）、订阅（分类/资源列表网格/资源详情/四类舞台）、书源管理（校验/编辑/导入弹窗）、阅读页（无 chrome/chrome/6 项菜单/搜索/缓存/日志/目录/书签/词典/字体详情/各设置子页/换源）、首页、搜索、书籍详情、规则、设置维护、导入、账户菜单。
2. 重点交互回归：桌面 4 项导航与 9 项账户菜单、返回栈（尤其新增订阅详情/舞台返回路径）、Esc 逐层关闭顺序、宽/窄断点切换（≥840 双栏 / <840 单栏）、加载更多、列表/网格切换、导入/添加订阅弹窗、阅读设置子页返回与三滑杆对齐/数值格式。
3. 对照《原型区块对照清单》逐项勾验；生产空态截图 + 夹具填充态截图均归档，说明数据来源。
4. 运行门禁与测试：`python3 tools/ui_gate.py`、`cargo test -p xingyue-reader-slice`、`cargo build -p xingyue-reader-slice`；确认 `app.slint` ≤760 行、无硬编码色值/字号、无页面直读 Feature/Host。
5. 归档截图到 `docs/test/evidence/ui-redesign-20261226/` 对应阶段目录；更新新增 Route/Overlay/投影到 `XY-ARCH-008`/`XY-SPEC-003`（若 Phase 4/6B 未单独更新则此处补全）。
6. 新增实现记录 `XY-IMPL-044`（或实际下一编号），同步 `README.md`、`00-项目文档总索引.md`（版本递增）；按实际落地更新 `XY-DESIGN-005/006` 落地状态与 `XY-OVERVIEW-001`。

**验收**：原型对照清单全部通过；三尺寸截图/控制台零错误；生产数据路径无写死原型样例；门禁、测试、构建通过；文档索引/版本/链接校验通过；后续后端能力缺口以清单形式保留在实现记录中。

**实施状态（2026-12-26，已完成）**：`XY-IMPL-052`；在最终构建二进制上完成三尺寸主路径与关键交互回归（1280×800 14 张、880×640 9 张、720×520 10 张，共 33 张，归档 `docs/test/evidence/ui-redesign-20261226/phase7-regression/`，说明见 `phase7_regression.md`）；覆盖书架/发现/订阅空态/首页/账户菜单/书源管理及详情/设置与维护/阅读 chrome/三点菜单/换源空态/目录抽屉/阅读设置首页，以及空数据目录默认态（发现/订阅空态、首页与示例书来自既有 `ensure_sample_book()` 内置示例）。前序阶段 125 张证据（`phase1-shell/`、`phase2-shelf/`、`phase3-discover/`、`phase4-subscription/`、`phase5-sources/`、`phase6a-reader-settings/`、`phase6b-reader-layers/`）继续有效；最终构建上未逐项重放订阅四类舞台/书源导入/账户菜单其他子页/词典六态等细交互，回归依据同一路由/组件的既有归档证据（详见 `XY-IMPL-052 §2/§5`）。`ui_gate` 通过（`app.slint=727` 行，errors=0 warnings=0）；低内存 `cargo rustc` 最终构建 EXIT 0；`cargo test` 23 passed / 2 ignored；控制台无 panic/崩溃。文档收口：新增 `XY-IMPL-052`，更新 `XY-DESIGN-006 补充 6`、`XY-PLAN-016 补充 10/11`、`XY-SPEC-003` Phase 6B 投影/回调签名、`README.md`、`00-项目文档总索引.md`（v4.75）与 `XY-OVERVIEW-001` 补记；剩余边界：仅当前章搜索、无逐章缓存明细/缓存全部、日志不持久化、对齐/页边距/自动翻页仅预览、滚动模式归 `XY-PLAN-015` Phase 7、字体 live 下载为 ignored 手动项、全空书架需另立启动切片。

---

## 6. 验收矩阵（全阶段累计）

| 维度 | 检查项 | 期望 |
|---|---|---|
| 原型一致性 | 原型所有页面/区块/弹窗/浮层/状态模式 | 全部存在且布局、层级、控件、文案含义与原型一致；不得删减区块 |
| 发现 | 双栏结构与文案 | 左搜索+chips+源列表；右书源名→无「分类」标题的分类 chips→分隔线→30×30 列表/网格切换→书单→加载更多；无多余说明；宽屏右栏内加载，窄屏保留书单页 |
| 订阅 | 双栏→分类→资源→详情→舞台 | 左源列表；右源头部/「分类」动态分类/分隔线/视图切换/资源列表网格/加载更多；点资源进详情；按真实类型进视频/漫画/歌曲/文章舞台；返回栈与筛选状态保留正确 |
| 书源 | 规则校验/表单/导入 | 5 项校验由真实配置字段推导（✓/部分/—），「重新校验」重算真实配置；导入弹窗与保存/重置可用 |
| 阅读设置 | 首页 5 入口 + 子页 + 滑杆 | 子页返回正确；字距 0–0.50 默认 0.00、行距 1.00–3.00 默认 1.60、段距 0.00–3.00 默认 0.50；三行名称/滑块/数值左右列对齐且无小字；简繁默认关闭；滚动模式提示后续阶段（后注：滚动模式已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现，不再仅提示后续） |
| 阅读浮层 | 搜索/缓存/日志 + 既有浮层 | 结构与原型一致；6 项菜单入口全部可用；有真实数据接真实，无数据诚实空态/提示，不伪造；目录/书签/词典/字体/换源不回归 |
| 数据真实性 | 生产路径计数/列表/状态 | 全部来自真实数据或明确空态；原型演示数据不写死；填充态截图仅来自显式测试夹具 |
| Token/架构 | 硬编码/分层/门禁/路由浮层 | 页面无硬编码 `#hex` 与字号（token 定义除外）；无页面直读 Feature/Host；不 import 其他页面；新增 Route/Overlay 已登记；`app.slint` ≤760 行 |
| 响应式 | 1280×800 / 880×640 / 720×520 | 无溢出、无遮挡、窄高窗口可滚动、关键按钮可点击 |
| 文档 | 索引/README/实现记录/证据 | 版本递增、链接有效、状态与代码一致 |

---

## 7. 风险与应对

| 风险 | 影响 | 应对 |
|---|---|---|
| 工作区未提交 UI WIP 混杂 | 难追溯回归来源、可能覆盖用户改动 | Phase 0 记录并拆出基线；每阶段独立提交/验收；只改本阶段文件 |
| 为追求“像原型”而写死演示数据 | 违反数据真实性与文档规范 | 已有模型字段必须真实投影；缺数据用空态/提示；填充态仅测试夹具；评审检查所有数字/列表数据来源 |
| 新增 Route/Overlay 破坏导航/返回栈/Esc | 返回错乱、浮层叠关错误 | 先登记 `XY-ARCH-008`/`XY-SPEC-003`；路由走 Router 栈，浮层走 overlay 栈；Phase 4/6B 加返回/关闭专项测试 |
| `ReaderPage.slint` 继续膨胀 | 维护困难、冲突概率高 | 设置/浮层拆独立组件；`ReaderPage` 仅宿主；验收检查行数下降或持平 |
| 订阅分类/资源投影改动影响现有阅读/刷新 | 现有订阅功能回归 | Binder 只增加投影字段，不改 Core/Data 查询与命令语义；保留现有刷新/保存进度/标记已读测试并补 UI 交互测试 |
| 阅读搜索/日志/缓存无真实后端数据 | 可能被误解为功能缺失或假数据 | 原型 UI 壳完整落地；空态与提示明确；真实能力列后续切片；验收用真实空态 + 夹具填充态两套证据 |
| 与 `XY-PLAN-014` M5-4/M5-5 并发 | 文件/语义冲突 | 开工前核对计划状态；本轮不碰 Core/Data/schema v11；如 M5-4 启动则按约定串行或限定只读现有投影 |

---

## 8. 待用户确认项

| # | 问题 | 推荐方案 | 备选 |
|---|---|---|---|
| Q1 | 首轮先做哪些阶段？ | 先做 **Phase 0 → 1 → 2 → 3 → 4 → 5 → 6A → 6B → 7** 全量原型还原（所有原型区块必做）；可按页面先验收再推进，但范围不缩水 | 也可先做发现/订阅/书源三页（0→1→3→4→5）再读书架/阅读设置/浮层 |
| Q2 | 订阅资源详情与四类舞台是否新增独立 Route？ | **是，按原型新增 `Route::SubscriptionResource` / `Route::SubscriptionStage`**，先更新 `XY-ARCH-008`/`XY-SPEC-003` 路由表再实现；返回栈归 Router | 复用现有 `SubscriptionArticles` 路由配页内状态（不推荐，违背路由归 Shell 的架构口径） |
| Q3 | 阅读搜索/日志/缓存浮层真实能力缺口如何验收？ | **UI 壳与交互全部按原型落地**；真实数据/能力优先（缓存可接现有统计清理，日志可接会话内真实操作）；缺的显示诚实空态/提示；填充态用仅测试夹具截图对比原型 | 等待后端检索/日志持久化就绪后再做该浮层（不满足“与原型一致”的 UI 完整性，不推荐） |
| Q4 | 书架封面占位上的「纸墨馆藏」小字如何处理？ | 按整合原型当前视觉保留为封面装饰标签；若原型对应区块已无此字则同步去掉 | 无 |
| Q5 | 阅读设置排版子页中尚未接线的参数（字距/行距/段距/对齐/缩进/四边距）如何标注？ | 控件与默认值按原型全部做；已接线参数真实生效；未接线参数本地预览 + 统一说明“实际排版接线见 XY-PLAN-015 Phase 6+”（不显示为已作用于正文） | 只做已接线参数（不满足原型完整界面，不推荐） |

---

## 9. 文档同步与变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-26 | v1.0 | 初版：依据 `XY-ARCH-008` + `XY-DESIGN-005/006` + `XY-IMPL-043` 与整合原型，盘点现状差距，拆分 Phase 0–7，明确 A/B/C 分类、数据依赖边界、验收矩阵与待确认项；同步登记索引与 README。 |
| 2026-12-26 | v1.0（补充 1） | 按“**与最新整合原型一致 + 符合 UI/架构文档规范**”修订：① 明确原型为 UI 验收标准，所有原型页面/区块/浮层/弹窗/状态全部纳入本轮，不删减、不设默认不做项；② 核对现有真实模型后修正数据判断：订阅已有 `group_name`/`content_type`/`cover_url`/`media_url` 等字段、书源已有五项规则字段，分别在 Binder 投影层接真实数据，原 Phase 4B 依赖拆分取消，合并为 Phase 4 完整订阅流程；③ 书源规则校验改为由真实配置推导（✓/部分/—）；④ 阅读搜索/缓存/日志纳入 Phase 6B 必做 UI 浮层，缺后端处用诚实空态/提示，填充态仅测试夹具；⑤ 新增订阅资源详情/舞台 Route 与阅读浮层 Overlay 前先更新架构/规格文档；⑥ 待确认项与验收矩阵同步修订。 |
| 2026-12-26 | v1.0（补充 3） | 整合原型 `ui-prototype-paper-ink-integrated-v1.html` 同步换源最新交互：候选卡逐条校验实时显示「校验中…」→「可用/校验失败」，进度同步；明确 `⋮` 菜单归属换源页且点击面板/标题/进度区与菜单空白不误关换源页；Playwright 验证通过并重新发布 `app_17mpnd4hd1c`（release `7723474089730559198`）；新增证据目录与 §11 记录。 |
| 2026-12-26 | v1.0（补充 4） | Phase 0–1 实施完成（`XY-IMPL-045`）：Phase 1 根壳侧栏/Rail、顶栏账户菜单、共享图标按钮、页面标题 26px、首页页头与回归校准；证据 `docs/test/evidence/ui-redesign-20261226/phase1-shell/` 与 `phase1_shell.md`；修正 Phase 1 顶栏“标题居中”歧义（实际为面包屑左对齐 + 头像右）与标题字号说明（桌面 26px / ≤900 22px，本次统一 26px）；§12 根壳/共享控件/首页状态回填为已完成。 |
| 2026-12-26 | v1.0（补充 5） | Phase 2 实施完成（`XY-IMPL-046`）：书架按整合原型 v10 完成页面 padding、auto-fill 网格、3:4 封面/14px 圆角卡片、去纸托并重建「页面底→卡面→封面」层次、下划线式分组页签、primary 更多按钮、缩短空态；`PaperIconButton` 新增 `primary` 变体、`theme.slint` 调整 `shelf-card(-hover)` 并删 `cover-mat`；720×520 口径按 auto-fill + DESIGN-005 Rail 落 3 列（Compact <600 为 2 列）；证据 `docs/test/evidence/ui-redesign-20261226/phase2_shelf.md` 与 `phase2-shelf/`；§12 书架状态回填已完成。 |
| 2026-12-26 | v1.0（补充 6） | Phase 3 实施完成（`XY-IMPL-047`）：发现页完成双栏定稿——共享 `ContentCards.slint`（列表行 38×52 封面/3:4 网格卡/居中空态/30×30 视图切换）；左栏搜索框回车搜索、真实分组与 56px 源行（行内置顶/编辑/刷新）、窄屏折叠卡分类胶囊；右栏仅源名 19px（28px 高）→ 自适应分类胶囊 → 阴影分隔线 → 书单区视图切换 → 列表/网格 → 仅 `books-has-more` 显示加载更多；宽屏选分类右栏内加载不推路由、窄屏保留 route 14 整页书单，`navigation.rs` 宽屏 `ExploreBooks=>Discover` 归一；修复空态偏左/源名拉伸/容器竖向空白/窄屏双重页头；`ui_gate` 通过（`app.slint=715`）、切片 23 passed/2 ignored、`cargo build` 通过；三尺寸交互截图证据 `docs/test/evidence/ui-redesign-20261226/phase3_discover.md` 与 `phase3-discover/`；§12 发现状态回填已完成。 |
| 2026-12-26 | v1.0（补充 9） | Phase 6A 实施完成（`XY-IMPL-050`）：阅读设置拆分为首页 + 阅读主题/字体/排版/简繁设置/翻页模式五子页，新增 `ReaderSettingsSheet.slint`（含首页/子页框架/返回与 Esc 回首页）与 `ReaderLayoutSettings.slint`（三滑杆 56px/flex/56px 无小字、字号、缩进、对齐、页眉/页脚/正文四边距预览），抽出 `ReaderFontPage` 并修复详情返回裁剪；`ReaderPage.slint` 1686→1389 行、`app.slint=705`；新增豆沙主题（`ReadingTheme::Bean` + `RenderTheme::bean()` + 主题卡/token）；字号/字距（0–0.50em 步进 0.01 两位小数）/行距（1.00–3.00 步进 0.05）/段距（0.00–3.00em 步进 0.10）/缩进/主题/字体/简繁/翻页模式真实生效，对齐/页边距/自动翻页仅本地预览并在界面说明，上下滚动 toast 提示；`ui_gate` 通过（705 行 0 error/0 warning）、单核构建通过、切片 23 passed/2 ignored；三尺寸 21 张截图归档 `docs/test/evidence/ui-redesign-20261226/phase6a-reader-settings/`；§12 阅读设置状态回填已完成；下一步 Phase 6B。 |
| 2026-12-26 | v1.0（补充 10） | Phase 6B 实施完成（`XY-IMPL-051`）：新增 `ReaderSearchSheet`/`ReaderCacheSheet`/`ReaderLogSheet` 三浮层与 `Overlay::ReaderSearch`（priority 1）；搜索真实匹配当前章并 Anchor 跳转（标题「搜索本书」），缓存真实汇总+当前章门控+二次确认清理，日志会话内真实操作不持久化；修复 10 项实测问题（面板高度/chips 对齐/说明截断/当前章状态/禁用样式/toast 遮挡/空态孤字/720 窄高遮挡与顶部间距/Esc 焦点锚点）；`ReaderPage=1429`、`app.slint=727`，`ui_gate` 通过、低内存构建通过、`cargo test` 23 passed/2 ignored；三尺寸 30 张证据归档；§12 回填；下一步 Phase 7 |
| 2026-12-27 | v1.0（补充 12） | **VS-03 排查与 GAP-005～007 修复关闭**（`XY-PLAN-017/018`、`XY-IMPL-059`）：书源管理保存/再导入/行内启停改为稳定 `source_id` 重定位与写前捕获 toast 名称；Store/Feature 输出动作级安全中文错误、技术细节仅进日志并统一清错；`SourcePage.slint` toast 按模态/右栏操作行避让并移除点击拦截（对齐整合原型 `pointer-events:none`），保留 4s Timer；`SourcePage.slint=276`、`app.slint=741`、`source.rs=677`、新增 `source_projection.rs`/`source_selection.rs`；主机 A 轻量验证 + 主机 B 复核（桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项有效 411/0、build exit 0、真实 UI 25 张截图通过），合并入 `main 092bac2`；VS-03 判 A；OBS-003/OBS-004②/GAP-004 经用户确认暂停；当前下一片 VS-04 找书加书架 |

---

## 10. 补充 2：换源弹层完整交互先行落地（2026-12-26）

- 依据用户确认，原第 2.3 节冲突表第 1 项与 Phase 6A 中“换源保持 §4.9 简化边界”的口径**作废**，改为按 `XY-DESIGN-006 §4.1–§4.6` 完整恢复；详见 `XY-DESIGN-006 v1.0（补充 4）`、`XY-IMPL-044`。
- 已落地：顶部 `⋮` 为**换源页自身菜单**，4 项可勾选（校验作者/加载详情/加载目录/显示更多信息，默认 `11`）+ 书源管理；`⚙` 换源选项 8 项（默认 `95`、草稿/取消/确定）；`☰` 选择书源分组（全部书源、分组/书源页签、筛选、多选、✓、空态）；`↻` 逐条校验/暂停/进度条/完成汇总（520ms/条），**边校验边实时更新候选卡**：当前项「校验中…」→ 完成后立即「可用/校验失败」，进度与 `已完成 / 总数 · 可用` 同步刷新；候选初始前 3 条、校验逐条显露，筛选/分组过滤时全量过滤；`Esc` 逐层关闭；候选卡元信息按真实字段投影。
- 交互修复：换源主弹层、顶部菜单、换源选项、选择书源分组四个面板空白/进度区域加点击拦截，点击弹层留白不再穿透遮罩误关（修复前会漏到遮罩关闭换源页露出阅读页）。
- 边界：换源选项/分组筛选/校验状态均为 `AppState` 会话字段，不落库，不改 Core 切换合并语义；缺失后端字段不伪造；空候选示例覆盖菜单/选项/分组/Esc；真实 2 候选夹具（《苍穹剑录》→「星阅示例源」「星阅备用源」）覆盖 0/2→1/2→2/2 实时校验与点击留白不误关；>3 条候选、筛选、分组多选与失败候选（`chapter_count == 0`）尚未实机覆盖，待补更多候选或回环夹具。
- 验证：`ui_gate` 通过（`app.slint=715`，0 error/0 warning），`cargo test --manifest-path apps/reader-slice/Cargo.toml` 22 passed / 1 ignored（含 `source_line_shows_live_verify_states`），`cargo build` 通过；证据 `docs/test/evidence/ui-source-full-20261226/`（含真实 2 候选 `source-candidates-2.png`、`source-verify-0of2.png`、`source-verify-1of2.png`、`source-verify-2of2.png`）。
- 遗留（线上原型一项已由补充 3 关闭）：`ReaderPage.slint` 1686 行，超出“行数不增长”验收项，后续可抽取换源主弹层组件回落。

---

## 11. 补充 3：整合原型同步换源实时校验与菜单归属（2026-12-26）

- **原型改动**（`docs/design/ui-prototype-paper-ink-integrated-v1.html`）：
  - 候选卡实时校验：新增 `.ir-source-tag.checking` 脉冲标签；`irRenderSourceList()` 按 `verifyRunning ? IR_SOURCE_SHEET_CANDIDATES[verifyDone] : null` 计算当前待校验候选，卡片按顺序显示「当前 / 校验中…」→「可用」或「校验失败」，不再只在 520ms tick 后才更新文案。
  - 逐条推进：点击 `↻` 后首条立即显示「校验中…」，进度区 `已完成 / 总数 · 可用` 与进度条随 tick 同步刷新，初始前 3 条按完成数逐步显露，全部完成后恢复 `↻` 并 toast 汇总可用数量。
  - 菜单归属换源页：`#irSourceTopMenu` 位于 `#irSourceLayer` 的换源弹层内（`role="menu"`、`aria-label="换源页更多选项"`），含校验作者/加载详情/加载目录/显示更多信息 4 项默认勾选 `11` 与书源管理；点击弹层标题、筛选框或进度留白在菜单展开时仅关闭菜单，**不关闭换源层、不露出阅读页**；遮罩点击先关闭菜单/二级层；换源选项与选择书源分组二级层保持内层 `stopPropagation()` 与独立关闭逻辑。
  - 边界不变：原型只使用固定样例候选、本地 `irSourceState` 会话状态，不发起网络请求、不写后端；生产换源行为仍以 `XY-DESIGN-006 §4.9` 与 `XY-IMPL-044` 为准。
- **实测**：Playwright + Chromium（1280×800）打开本地 HTML，模拟 `openReader()` → `irOpenLayer('irSourceLayer')`，无 `pageerror`：
  - 0/8 · 0 时「本地示例」显示「当前 校验中…」→ 进行到 3/8 · 3 时「旧雨楼」显示「校验中…」→ 完成 8/8 · 7，7 项可用、驿站书阁显示「校验失败」。
  - `⋮` 菜单在换源层内展开；点击标题（弹层空白）仅关闭菜单，`#irSourceLayer.open` 保持为 `true`；点击进度区空白不误关；`⚙` 选项与 `☰` 分组二级层可打开，`Esc` 关闭选项层后换源层保留。
  - 证据：`docs/test/evidence/ui-source-prototype-sync-20261226/`（`checking-0of8.png`、`checking-3of8.png`、`complete-8of8.png`、`topmenu-clean.png`）。
- **发布与文档同步**：同一 `app_id` `app_17mpnd4hd1c` 重新发布，`release_id` `7723474089730559198` 已到 `finished`，`online_url` 不变；`XY-DESIGN-006` 的整合原型证据引用同步追加本目录；`00-项目文档总索引.md` 与 `README.md` 的 `XY-PLAN-016` 行升级为补充 3 并更新 release 信息。
- **后续**：§10 所列生产遗留（`ReaderPage.slint` 行数回落、>3 候选/筛选/分组多选/失败候选实机覆盖）继续保留；UI 改造 Phase 其余任务不变。

---

## 13. 补充 4（Phase 4 实施结果，2026-12-26）

- 按 `XY-IMPL-048` 完成订阅完整流程：新增平台路由 16 `SubscriptionResource` / 17 `SubscriptionStage`（已先登记 `XY-ARCH-008` §11.1 与 `XY-SPEC-003` VS-22），实现宽屏双栏、窄屏路由 5→6→16→17、动态分类、列表/网格、每批 4 条加载更多、资源详情、文章/视频/音频/漫画/图片舞台、逐级返回保留筛选/分类/视图/limit 与恢复分支。
- 修复实测缺陷：资源详情右栏宽度坍缩、漫画第三分镜与图片占位超宽、视频舞台 840px 导致按钮裁切（上限改 760px）、舞台消息条误用错误色、订阅消息条被纵向拉伸（固定 34px + 单行省略）；演示 seed 失败源地址改为含 `fail`，真实刷新路径可返回失败。
- 验证：`ui_gate` 通过（`app.slint=720`）；单核单任务 `taskset -c 0 cargo build -j 1` 通过、`cargo test` 23 passed / 2 ignored；Xvfb 1280×800 / 880×640 / 720×520 关键路径截图与失败刷新提示条、文章详情/舞台截图共 18 张归档 `docs/test/evidence/ui-redesign-20261226/phase4-subscription/`。
- 边界：跨源未读总数取不到时显示「未读 —」且未读筛选禁用；媒体/图片舞台保持占位与进度，不伪装解码；演示 seed 仅在 `XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO=1` 启用，生产默认不注入。

---

## 12. 附录：原型区块对照清单（Phase 0 建立，Phase 7 勾验）

> 依据：`docs/design/ui-prototype-paper-ink-integrated-v1.html`（release `7723474089730559198`）+ `XY-ARCH-008` + `XY-DESIGN-005/006`。各阶段完成时回填状态与证据。

### 12.1 页面与浮层范围

- 主导航：书架、发现、订阅、首页（桌面 4 项；窄屏 5 项）+ 顶栏头像账户菜单（9 项）。
- 页面：书架、发现（双栏）、订阅（双栏）、首页、书源管理（双栏）、搜索、书籍详情、分类书单（ExploreBooks）、规则、维护/设置、导入、书源分组、资源详情、内容舞台（文章/漫画/音乐/视频）、阅读页（当前实现为准）。
- 阅读浮层/子页：目录与书签抽屉、三点阅读菜单（6 项）、阅读设置首页 + 阅读主题/字体/排版/简繁设置/翻页模式、字体详情、词典选词浮层、换源主弹层 + 顶部菜单 + 换源选项 + 选择书源分组、阅读搜索、离线缓存、阅读日志。
- 页面/弹窗：添加订阅弹窗、导入书源弹窗（弹窗化/现有导入页按计划处理）、删除/未保存确认。

### 12.2 逐页验收项

| 页面/浮层 | 必查区块与交互 | 对应 Phase | 状态 |
|---|---|---|---|
| 根壳/导航/顶栏 | 桌面 4 项导航 + 窄屏 5 项；导航间距/图标/选中强调；顶栏面包屑左对齐 + 头像右、账户菜单 9 项；断点与返回栈 | Phase 1 | 已完成（`XY-IMPL-045`，`phase1-shell/`） |
| 共享控件 | `PaperButton`（主/柔和/幽灵/危险/compact）、`PaperIconButton`（tonal/active）、`PaperPill`、`PaperPanel`、开关/输入/下拉/模态遮罩；无硬编码色值/字号 | Phase 1 | 已完成（`XY-IMPL-045`） |
| 首页 | 继续阅读、三统计卡（今日阅读/阅读目标/数据概览）、最近阅读、本地读者、今日一句、编辑推荐；间距/token 与原型一致；不伪造缺失指标 | Phase 1 | 已完成（`XY-IMPL-045`，`phase1-shell/home-*`） |
| 书架 | 页面 head、分组页签、3:4 封面、卡面/描边/阴影层次、卡片尺寸与 5 列/窄屏 auto-fill（3 尺寸见证据）、多选/分组/菜单/信息/换源入口、占位文案 | Phase 2 | 已完成（`XY-IMPL-046`，`phase2-shelf/`） |
| 发现 | 双栏；左栏导航/源列表/无说明文字；右栏源名、分类胶囊区域、分区线、书单列表/网格按钮、分批加载更多、空/错态；窄屏可切换书单页 | Phase 3 | 已完成（`XY-IMPL-047`，`phase3-discover/`） |
| 订阅 | 双栏；源列表头部/更多、chips（全部/未读/失败）；右栏源名、动态内容分类、分区线、视图切换、资源列表/网格、加载更多；点击资源 → 资源详情（封面/标题/分类与类型 pill/来源/简介/主按钮）→ 按真实类型进视频/漫画/歌曲/文章舞台；逐级返回保留筛选与视图 | Phase 4 | 已完成（`XY-IMPL-048`，`phase4-subscription/`） |
| 书源管理 | 页头返回/标题/导入书源按钮；左搜索 + 全部/已启用/已停用 chips + 列表/启停；右详情头（图标/名称/状态/更多）→ 五项规则校验胶囊 + 重新校验 → 两列表单（名称/分组/地址/备注）→ 发现开关 → 重置/保存；导入弹窗化；Expanded+（`layout-class>=2`，≥840）双栏，Medium/Compact 单列 + 详情模态；后续 VS-03 排查由 `XY-IMPL-059` 修复 GAP-005～007 并关闭（见 §19） | Phase 5 | 已完成（`XY-IMPL-049`，`phase5-sources/`；`XY-IMPL-059` 复核关闭） |
| 阅读设置 | 首页 5 入口（主题/字体/排版/简繁设置/翻页模式）+ 重置；子页返回；排版含字号、字距/行距/段距三行（左名称+中滑块+右数值、无小字）、对齐、缩进、段间距、页眉/页脚/四边距；字体四来源 + 导入/详情；简繁默认关闭；翻页含覆盖/左右滑动/上下滚动（滚动后续阶段提示）/自动翻页 | Phase 6A | 已完成（`XY-IMPL-050`，`phase6a-reader-settings/`）（后注：翻页模式中的上下滚动已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现） |
| 阅读搜索/缓存/日志 | 搜索浮层（输入/提示词/计数/结果/空态；真实当前章匹配，最多 6 条，标题「搜索本书」）；离线缓存浮层（真实章节汇总/当前章状态/二次确认清理/空缓存禁用；无逐章明细与缓存全部，界面说明）；日志浮层（真实会话日志倒序最多 30 条/清空/空态/不持久化）；三浮层窄高滚动与焦点/Esc 正常 | Phase 6B | 已完成（`XY-IMPL-051`，`phase6b-reader-layers/` 30 张） |
| 目录/书签抽屉 | 左抽屉、目录/书签双页签、章节定位、书签列表/增删、关闭返回 | 回归 | 已完成回归（`XY-IMPL-052`：1280×800 实测目录抽屉正常；前序同路径证据有效） |
| 三点阅读菜单 | 6 项：换源/刷新/离线缓存/添加或移除书签/重新分段/日志；入口与浮层对应 | 回归 | 已完成回归（`XY-IMPL-052`：三尺寸实测菜单 6 项完整） |
| 换源弹层 | 主弹层 5 入口、`⋮` 4 项菜单 + 书源管理、`⚙` 8 项选项、`☰` 选择分组、`↻` 520ms 逐条校验「校验中…→可用/失败」、筛选/初始 3 条/分组过滤、点击留白不误关、Esc 逐层关闭 | 回归 | 已完成（`XY-IMPL-044` 落地；`XY-IMPL-052` 最终构建 1280×800 实测单源空态提示，完整菜单见前序证据） |
| 词典/字体详情 | 长按选词 + 就近操作条（复制/查词）、词典六态；字体来源/下载/导入/详情 | 回归 | 已完成（`XY-IMPL-026` 词典六态、`XY-IMPL-050` 字体详情；`XY-IMPL-052` 未逐项重放，同路径证据有效） |
| 全量三尺寸回归 | 1280×800 / 880×640 / 720×520 全部页面、弹窗与浮层；生产空态 + 夹具填充态截图；控制台/崩溃零异常；门禁/测试/构建/文档一致 | Phase 7 | 已完成（`XY-IMPL-052`，`phase7-regression/` 33 张 + 前序 125 张；覆盖三尺寸主路径/阅读浮层/空态，未逐项重放清单见 `XY-IMPL-052 §5`） |

### 12.3 验收留证约定

- 每阶段截图存 `docs/test/evidence/ui-redesign-20261226/phaseN-*/`；
- 填充态必须使用隔离临时数据目录/显式 `XINGYUE_SLICE_SEED_SAMPLE=1`，截图/记录标注 `fixture`；
- 每阶段完成须运行 `python3 tools/ui_gate.py`、`cargo test --manifest-path apps/reader-slice/Cargo.toml`、`cargo build --manifest-path apps/reader-slice/Cargo.toml`；
- 阶段完成同步更新本清单状态、`XY-PLAN-016` 实施记录/变更记录、对应 `XY-IMPL-*` 与索引/README。

---

## 14. 补充 8（Phase 5 实施结果，2026-12-26）

- 按 `XY-IMPL-049` 完成书源管理双栏与导入弹窗：新增 `ui/components/SourcePanels.slint`（`SourceItem`、`SourceListPane`/`SourceDetailPane`/`SourceImportDialog`）与 `ui/routes/SourceRoute.slint`（路由 4 装配），重写 `ui/pages/SourcePage.slint`；`SearchUi` 增 10 个书源投影属性与 9 个书源管理回调；`SourceNavAction` 增 `ToggleEnabled(usize)`；`SourcesFeature::clear_error()` 清理陈旧错误。
- 断点口径：`layout-class >= 2`（Expanded 及以上，≥840）双栏；Medium/Compact（含 720×520）改为单列全宽列表 + 详情模态（带返回、内部滚动、底部按钮可达），导入弹窗各尺寸不溢出。
- 规则校验：五项胶囊仅按已保存书源配置推导（停用/缺项 `—`、发现开启缺入口「部分」、其余有值 `✓`），「重新校验」只重读已保存配置并 toast，不发起网络请求、不声称书源可用。
- 修复实测缺陷：详情头/行卡片/开关垂直居中；筛选或搜索移出当前编辑书源时自动收起详情并清基准；导入错误文案中文化（`InvalidInput` 直接展示 detail）；关闭弹窗/切源/重校验清除旧错误；宽/窄屏双栏判断统一为 `>= 2`。
- 演示夹具仅在 `XINGYUE_SLICE_SEED_SOURCES_DEMO=1` 且库内无书源时写入 5 条演示源，生产默认空态。
- 验证：`ui_gate` 通过（`app.slint=703` 行，errors=0 warnings=0）；单核单任务 `taskset -c 0 cargo build -j 1` 通过、`cargo test` 23 passed / 2 ignored；Xvfb 1280×800 / 880×640 / 720×520 实测与 22 张截图归档 `docs/test/evidence/ui-redesign-20261226/phase5-sources/`，说明见 `phase5_sources.md`。
- 边界：校验为本地配置完整性而非真实可用性；「更多」仅 toast 提示；导入仅支持 Legado JSON 文本/数组，文件与网络入口未接入；左栏搜索/状态筛选为本地过滤已加载列表。
- 下一步：Phase 6A 阅读设置拆分子页与排版控件（任务 #73）。


---

## 15. 补充 9（Phase 6A 实施结果，2026-12-26）

- 按 `XY-IMPL-050` 完成阅读设置拆分：`apps/reader-slice/ui/components/ReaderSettingsSheet.slint`（首页 + 5 子页、返回/关闭/Esc 顺序、ScrollView）、`ReaderLayoutSettings.slint`（字号、字距/行距/段距三行统一滑杆、缩进、对齐 4 段、正文/页眉/页脚四边距预览、底部说明）；`ReaderFontSettings.slint` 抽出可复用 `ReaderFontPage`（原底部弹层兼容保留）；`ReaderScriptSettings.slint` 增 `show-title`；`ReaderPage.slint` 仅挂载设置抽屉，1686→**1389 行**；`app.slint=705`（≤760）。
- 主题与接线：`theme.slint` 新增豆沙四主题色板/token，`xy-reader-model` 增 `ReadingTheme::Bean`，`xy-render` 增 `RenderTheme::bean()`，`bindings/settings.rs`/`reader.rs` 接通主题映射、字距内部 0–50（em=step/100，显示两位小数）、行距 0–40、段距 0–30；`ReaderUi` 增 `reader-settings-page` / `set-reader-settings-page`，新增 `reader_settings_page` 会话状态与 `shell/overlay.rs::top_dismiss_target()` 支持子页 Esc 先回首页。
- 真实生效 vs 预览：主题（含豆沙）/字体/字号/字距/行距/段距/首行缩进/简繁模式与转换/翻页模式已接入既有 `ReaderSettings` 并真实重排持久化；对齐方式、页边距、自动翻页为本地面板预览并在界面底部与说明中明确标注；上下滚动为 `XY-PLAN-015` Phase 7 独立阶段，当前点击仅 toast「上下滚动将在后续阶段提供」。（2026-12-27 后注：上下滚动已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现并接入，`XY-DESIGN-006` 补充 7；不再仅 toast）
- 修复实测缺陷：`VerticalLayout` 内文字未设高度被拉长（首页/主题/排版/字体/翻页说明与标题统一补显式高度）；横向布局 `alignment: center` 导致弹性子项坍缩（移除后图标左/箭头右、滑杆三列对齐、页边距步进分散）；翻页子页「翻页方式」大空白；字体详情返回按钮 70→90px 修复裁剪；页边距说明改为「当前为界面预览，暂不改变实际排版」。
- 验证：`ui_gate` 通过（`app.slint=705`，errors=0 warnings=0）；单核单任务 `taskset -c 0 cargo build -j 1` 通过（4m00s）；切片 `cargo test` 23 passed / 2 ignored；定向 `xy-reader-model` 5 passed、`xy-render` 12 passed、`xy-reader-app r_appearance` 5 passed；Xvfb 1280×800 / 880×640 / 720×520 实测（含豆沙真实切换、三滑杆重排、缩进开关、简繁转换、翻页提示、字体详情返回、排版子页两档高度内滚动），21 张截图归档 `docs/test/evidence/ui-redesign-20261226/phase6a-reader-settings/`，说明见 `phase6a_readersettings.md`。
- 边界：对齐/页边距/自动翻页的排版消费与自动翻页真实执行留 `XY-PLAN-015` 后续 Phase；字体下载 live 测试仍为手动 ignored；未新增 Route/Overlay，未改 Core/Data/schema；下一步 Phase 6B 阅读搜索/离线缓存/阅读日志浮层（任务 #76），随后 Phase 7 全量回归收口。（后注：滚动模式已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现；自动翻页真实定时器仍未实现，留后续）


---

## 16. 补充 10（Phase 6B 实施结果，2026-12-26）

- 按 `XY-IMPL-051` 完成阅读搜索、离线缓存、阅读日志三个浮层：新增 `apps/reader-slice/ui/components/ReaderSearchSheet.slint`（388 行）、`ReaderCacheSheet.slint`（335 行）、`ReaderLogSheet.slint`（256 行）；`ReaderPage.slint` 挂载并转发投影/回调、移除旧占位缓存弹窗（1429 行）；`app.slint=727`（≤760）。
- 契约与状态：`Overlay::ReaderSearch`（dismiss priority 1，与 `ReaderCache`/`ReaderLog` 同层）；`ReaderUi` 增三浮层属性与回调；`AppState` 增 `ReaderSearchHit`/`ReaderLogEntry` 与会话字段 `reader_search_query`/`reader_search_results`/`reader_log_entries`（不落库）；`sync_reader_overlays` 投影开闭状态与缓存/日志数据。
- 真实能力与口径：搜索按原文当前章本地匹配、大小写无关、最多显示 6 条、页码取 `ChapterLayout::page_for_offset`、点击走 `ReaderOpenTarget::Anchor` 跳转并写日志/toast；标题按原型「搜索本书」（与计划「阅读搜索」差异已登记）；缓存取 `MaintenanceFeature` `CacheOverview` 中 `CacheKind::Chapter` 汇总与当前章 `cached && entries>0` 状态，清理走既有 `PendingConfirm::ClearCache { kind: Some(CacheKind::Chapter) }` 二次确认，界面诚实说明无逐章明细/「缓存全部章节」；日志记录加载/切换章节、刷新成功失败、书签、换源、缓存清理、搜索跳转，HH:MM 倒序最多 30 条，不持久化。
- 修复实测缺陷：搜索面板动态高度（无查询 152 / 无结果 224 / 有结果按条数且不超过 `0.76×height`）与 chips 左对齐；缓存说明 34px 完整显示；`project_reader_cache` 加 `chapter_cache_entries > 0` 门控使清理后当前章显示「未缓存」；禁用按钮 opacity 0.45；toast 移出弹层内容；日志空态说明单行；720×520 窄高面板增加 `height - 108px` 上限、toast 在 6–48px 不遮挡 54px 顶边的弹层；三浮层加 `focus-anchor` 使菜单打开后 Esc 立即关闭；`ScrollView` 720 窄高实测可滚到第 5–6 条。
- 验证：`ui_gate` 通过（`app.slint=727`，errors=0 warnings=0）；低内存 `cargo rustc` 构建 EXIT 0（3m27s）；`cargo test` 23 passed / 2 ignored；Xvfb 1280×800 / 880×640 / 720×520 实测，30 张截图归档 `docs/test/evidence/ui-redesign-20261226/phase6b-reader-layers/`，说明见 `phase6b_reader_layers.md`。
- 边界：搜索仅当前章且按原文（繁体转换开启时搜显示繁体字可能不命中）；缓存无逐章列表/缓存全部；日志无持久化；浮层打开时焦点在面板锚点而非搜索输入框。
- 下一步：Phase 7 全量回归、证据归档与文档收口（任务 #75）。


---

## 17. 补充 11（Phase 7 全量回归与文档收口，2026-12-26）

- 按 `XY-IMPL-052` 完成最终构建三尺寸回归：1280×800（14 张）、880×640（9 张）、720×520（10 张）共 33 张截图归档 `docs/test/evidence/ui-redesign-20261226/phase7-regression/`，说明见 `phase7_regression.md`；前序阶段 125 张证据保持有效。
- 覆盖结果：三尺寸主路径（书架/发现/订阅空态/首页/账户菜单 9 项/书源管理及详情/设置与维护/阅读 chrome/三点菜单/换源空态/目录抽屉/阅读设置首页）无溢出或遮挡；空数据目录验证生产默认空态（无发现源、无订阅源；首页编辑推荐来自既有内置示例源，书架示例书来自 `main.rs::ensure_sample_book()`）；fixture 首页旧提示条 `JsonSource (search)：搜索词为空` 为复制夹具演示书源历史状态，非本轮回归，已登记。
- 门禁/构建/测试：`ui_gate` 通过（`app.slint=727` 行，errors=0 warnings=0）；最终低内存 `cargo rustc` 构建 EXIT 0；`cargo test` 23 passed / 2 ignored；控制台无 panic/崩溃。
- 文档收口：`XY-IMPL-051`/`XY-IMPL-052`、`XY-DESIGN-006 补充 6`、`XY-PLAN-016 补充 10/11`、`XY-SPEC-003` 投影/回调签名修正、`README.md` 与 `00-项目文档总索引.md`（v4.75）、`XY-OVERVIEW-001` 补记均已完成；`XY-ARCH-008`/`XY-IMPL-044` 已具备前序登记。
- 边界与后续：最终构建未逐项重放订阅四类舞台、发现分类书单分页、书源导入弹窗、账户菜单全部子页、词典六态等细交互，依据前序阶段同一代码路径归档证据与现有测试；建议在 `XY-PLAN-010` Windows/Android 真机验收补充一轮最终构建全交互走查。阅读搜索仅当前章原文、缓存无逐章明细/全部、日志不持久化、对齐/页边距/自动翻页仅预览、滚动模式归 `XY-PLAN-015` Phase 7；全空书架需另立启动切片。**`XY-PLAN-016` Phase 0–7 全部完成，本计划收口。**（2026-12-27 后注：滚动模式已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现并接入 UI；当前基线为根 484 / 切片 24 passed + 2 ignored / `app.slint=741` / `engine_gate` 22 members；上述 Phase 6A/7 中的旧滚动提示口径均以本后注为准）

---

## 18. 后注（2026-12-27：滚动模式落地与基线同步）

- `XY-PLAN-015` Phase 7（`XY-IMPL-053`，`dfb7c46`）已完成整章连续滚动模式并接入阅读页：512px 瓦片 48MiB 缓存、锚点与跨视口选区、滚轮/拖动/滚动条/键盘、模式切换重锚、失败回退分页；`scroll_y` 统一以整章布局顶边为 0。
- Phase 8（`XY-IMPL-054`，`332ebb4`）已同步 `XY-SPEC-002 v0.3`、`XY-ADR-0016`、`XY-SPEC-003 v1.5` 滚动投影与 `XY-DESIGN-006` 补充 7；本计划 `Phase 0–7` 仍为已完成并收口，上文 Phase 6A/7 中的“上下滚动后续提示/滚动模式归 Phase 7”均为历史记录，不再表示未实现。
- 当前基线：根 workspace 484 passed（106 测试目标，`--exclude xy-local`；`xy-local` 独立通过）、切片 24 passed + 2 ignored、`app.slint=741`（`ui_gate` 0/0）、`engine_gate` 22 members（6 个引擎 crate）0/0；人工 UI 视觉/手感与 Android 真机帧率待 `XY-PLAN-010` 复核。


---

## 19. 补充 12（VS-03 书源就绪排查与 GAP-005～007 修复关闭，2026-12-27）

- `XY-PLAN-017` 阶段 2 首片 VS-03 书源就绪初检发现 GAP-005/006/007（均 P2）；按 `XY-PLAN-018` 由 `XY-IMPL-059` 修复，主机 A 轻量验证（`a_source_error_messages` 2/0、`a_source_ready` 3/0、app lib 25/0、`xy-doctor` 7/0、根 fmt/两门禁 0/0）与主机 B 复核（桌面壳 **28 passed / 0 failed / 2 ignored**、根 **410 passed / 1 failed** 既有 root 权限项、`nobody` 7/7 有效 **411/0**、桌面 build exit 0、根 fmt/`ui_gate` 741 0/0/`engine_gate` v1.6 0/0、真实 UI 25 张截图全部通过）通过；初检桌面壳 `cargo fmt -- --check` 3 处空白差异由主机 A `9f9ad46` 修正。
- 当前实现基线：书源管理稳定 `source_id` 定位（保存/再导入/行内启停，toast 用写前捕获名称）；Store/Feature 动作级安全中文错误映射、技术细节仅日志、Binder 统一清错；`SourcePage.slint` toast 按模态/右栏操作行避让并移除点击拦截（对齐整合原型 `pointer-events:none`），保留 4s Timer。`app.slint=741`、`SourcePage.slint=276`、`source.rs=677`、`source_projection.rs=128`、`source_selection.rs=70`；schema v11/依赖/迁移/`ReadingError` 枚举未变。
- 证据：`docs/test/evidence/vs03-gap-fix-20261227/`（`host-a/`、`remote-b.md`、25 张截图）；实施记录 `XY-IMPL-059`；集成提交 `092bac2`（合并 `5278e42`），VS-03 最终判定 A。
- 未纳入并暂停项（用户 2026-12-27 确认）：`OBS-003`（返回/导入占位文案）、`OBS-004②`（导入成功前未保存编辑确认）、`GAP-004`（历史文档旧路径/旧环境变量名注记）三项一起暂停，保留登记，不影响本计划 Phase 0–7 完成口径。
- 下一片：按 `XY-PLAN-017` 推进 **VS-04 找书加书架**；本计划不新增 UI 改造范围，后续仅按审计发现的缺口另立修复批次。
