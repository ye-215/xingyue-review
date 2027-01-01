# XY-PLAN-036：发现书单与书架列表虚拟化文档修订核对清单 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-036 |
| 版本 | v1.0 |
| 日期 | 2027-01-01 |
| 状态 | 核对完成·待确认（仅核对与记录；**未修改**任何规范、计划正文或代码） |
| 关联 | `XY-PLAN-035`（P2 剩余项）、`XY-SPEC-003 v2.2（补充 1）`、`XY-ARCH-008 v1.0`、`XY-ARCH-011 v1.2`、`XY-DESIGN-005 v1.0`、`XY-PLAN-034 v1.0`、`XY-IMPL-099`、`XY-IMPL-100` |
| 目的 | 实施“发现页书单网格/列表 + 书架卡片/列表”按行虚拟化前，逐份核对需要修改的文档、位置、原文、改法与目标，作为后续契约升版与实施记录的依据 |

> 说明：本轮只做只读核查并登记结果；本清单不替代 `XY-SPEC-003` 契约正文。清单中“原文摘录”为 2027-01-01 工作区 `c865f9b` 之后的实际内容（节选），实施时以当日最新文件为准。

---

## 1. 结论摘要

1. 发现书单与书架当前均为“单层平铺模型 + Slint 内按索引绝对定位/换行”的多列布局：`ExploreUi.books: [ExploreBookItem]`（`ui/explore_ui.slint:58`）、`ShelfUi.books: [ShelfBookItem]`（`ui/page_ui.slint:24`）；`DiscoverPanels.slint` 用 `grid-columns/list-columns` 计算列数后在 `for` 中按 `Math.mod/floor` 绝对定位（`DiscoverPanels.slint:521-542、704-727`）；`BookshelfPage.slint` 用 `FlexboxLayout`（卡片，614-619 行）与多列绝对定位/`list-columns`（列表，467-488、667-669 行）铺开。
2. 要实现 Slint `ListView` 虚拟化，每个 `ListView` 项必须是一“行”（含当前列数本书）；因此需要 **行模型**。这会新增 Slint global 属性/结构，按 `XY-ARCH-008 §11` 与 `XY-SPEC-003` 约定属于 UI 契约变更：**先升版 `XY-SPEC-003` 并归档旧版，再改实现**。
3. 视觉参数必须保持 `XY-DESIGN-005 §10.3/§12.4` 及 `XY-PLAN-034` 已实施基线不变：虚拟化只改变实例化数量与行模型形状，不改列数、行高、卡片尺寸、间距与交互回调。
4. 涉及文档共 9 份：**改代码前必须修改 4 份**（`XY-SPEC-003`、`XY-ARCH-008`、`XY-DESIGN-005`、`XY-PLAN-035`）；**实施后必须新建/更新 3 份**（`XY-IMPL-101`、`00-项目文档总索引.md`，以及按需的测试/证据文档）；**按条件修改 2 份**（`XY-ARCH-011` 仅在实测冻结阈值时；`XY-PLAN-034` 仅在视觉/文件范围变化时）。
5. 有 4 个契约决策点需要先拍板（见 §4）：列数计算归属、行模型形状、旧 `books` 模型保留策略、是否共用一套行模型生成逻辑；未拍板前不建议直接升版。

---

## 2. 核对基准（现状源码与文档，只读）

| 项 | 现状 | 位置 |
|---|---|---|
| 发现书单模型 | `ExploreUi.books: [ExploreBookItem]`，扁平书单；`ExploreBookItem` 含 `detail-key/cover-url/cover-image/name/author/source-name/book-type-label/latest-chapter/intro` | `ui/explore_ui.slint:25-63` |
| 发现书单渲染 | `ScrollView` 内 `VerticalLayout`；网格/列表用 `Rectangle` 设 `height: grid-height/list-height`，`for book[book-index] in root.books` 绝对定位 | `ui/components/DiscoverPanels.slint:521-542、704-727` |
| 发现列数计算 | `grid-columns` 按 `books-width` 分 10 档（220/373/527/…/1451px）；`list-columns` 分 5 档（426/718/1010/1302px）；行高/行距含 `Theme.font-scale` 与 12px/8px 间距 | `ui/components/DiscoverPanels.slint:521-542` |
| 书架模型 | `ShelfUi.books: [ShelfBookItem]`；`ShelfBookItem` 含 `index/title/author/subtitle/current-chapter/latest-chapter/update-count/cover-url/cover-image/pinned/selected`（7-19 行） | `ui/page_ui.slint:23-24`、`ui/pages/BookshelfPage.slint:7-19` |
| 书架渲染 | 卡片：`ScrollView` 内 `FlexboxLayout` 换行 `for book in root.books : ShelfBookCard`；列表：多列定位 `for book in root.books : ShelfBookListItem` | `ui/pages/BookshelfPage.slint:467-488、614-619、667-669` |
| 已实施设计基线 | `§10.3` 书架三行紧凑卡片+多列列表、`§12.4` 发现三行卡片+多列列表均标记“已确认·已实施，Linux 实测通过”，`XY-PLAN-034` 状态“已实施” | `XY-DESIGN-005`、`XY-PLAN-034`、`XY-IMPL-100` |
| 搜索页虚拟化先例 | `SearchPage.slint` 已改 `ListView`（固定行高 78px、仅可见行、不改模型/回调；行距 2px→0 为已知视觉差异） | `XY-IMPL-099 §7` |
| 规范约束 | UI 契约字段/回调变更须先升版 `XY-SPEC-003` 并归档旧版；`app.slint ≤760`；单文件 ≤400 行（Slint 组件拆分按既有文件组织）；不改 Route/Overlay/global 新增；Binder 负责投影、Slint 不做业务判断 | `XY-ARCH-008 §5.2/§11`、`XY-PLAN-035 §7`、`XY-ENG-002` |

---

## 3. 逐份文档核对与拟修改内容

### 3.1 `docs/spec/XY-SPEC-003_内部接口契约_v2.2.md`（必须·改代码前）

| 项 | 内容 |
|---|---|
| 现版本/位置 | 标题 `v2.2（补充 1）`（WebView 端口补充）；UI 契约记录位于 `§2.13.4 状态与调用流` 及其补充段落；文末修订记录表 |
| 原有内容（摘录） | ① 头部版本行仅记录到 `v2.2（补充 1：2027-01-01 新增 §2.18 WebView 页面执行端口…）`；② `§2.13.4` 既有补充记录 `SearchUi`/`ReaderUi`/`SourceUi`/`MaintenanceUi`/`SubscriptionUi` 等投影与回调，**未登记** `ExploreUi.books`/`ShelfUi.books` 当前扁平模型字段清单，也无虚拟化行模型；③ 文档约定“Phase 4 需要新增书源管理投影与回调时，先按本节契约更新 `XY-SPEC-003 §2.13/§2.14` 与 `XY-IMPL-*`，再改桌面 Binder”（约第 848 行） |
| 改哪里 | 标题与头部版本行改为 `v2.3`（或将 `v2.2（补充 2）` 作为新版本号，二选一并同步索引）；在 `§2.13.4` 之后新增 `§2.13.4 补充：发现书单与书架按行虚拟化模型（XY-PLAN-035 P2 / XY-IMPL-101）`；文末修订记录表追加一行 |
| 怎么改 | ① 登记新增契约：`ExploreUi` 新增 `books-rows: [ExploreBookRow]`，`ExploreBookRow` 字段（`row-index: int`、`book-indices: [int]`、`items: [ExploreBookItem]` 或按 §4 决策等价结构）；`ShelfUi` 新增 `shelf-book-rows: [ShelfBookRow]`，`ShelfBookRow` 类似；写明行数、每行最多列数、列数由 Binder 按窗口宽度按 `§10.3/§12.4` 规则计算并投影；② 写明旧 `books` 字段保留/兼容期与移除条件（建议保留并继续投影，旧页面/其他 Binder 调用不破坏）；③ 写明行键稳定规则（发现按 `detail-key`、书架按 `book.id`/`ShelfBookItem.index`），封面到达只 `set_row_data` 变化行；④ 写明属性/结构数量变化前后的精确计数（以实施时 `explore_ui.slint`/`page_ui.slint` 实际统计为准）；⑤ 写明不改 Route/Overlay/global、不改 schema、不改回调签名；⑥ 同步归档旧版 `v2.2` 副本（按既有 `docs/spec/` 保留旧版本惯例，保留 v1.8/v2.2 文件不覆盖） |
| 目的 | 让“行模型”成为正式 UI 契约，避免 Binder/Slint 私改字段导致契约与实现漂移；满足 `XY-ARCH-008 §5.2`“属性/模型只由 Rust 向下注入”与契约升版门禁 |

### 3.2 `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md`（必须·改代码前）

| 项 | 内容 |
|---|---|
| 原位置/内容（摘录） | `§5.2 Slint ↔ Rust 边界`：属性/模型只从 Rust 向下注入、列表模型由 Binder 更新并避免无意义全量重建；`§11.1` 有 VS-19/VS-23/VS-21/Phase 6B 等“X 补充”注记段落（约 371～411 行），**没有**发现/书架列表虚拟化注记；文末 `v1.0（补充）` 修订表 |
| 改哪里 | `§5.2`/`§11.1` 增补一条注记；文末修订记录表追加一行；如涉及行数上限，不改 `ui_gate` 配置，仅记录 `app.slint ≤760` 现状 |
| 怎么改 | 新增注记拟文：`发现书单/书架列表虚拟化补充（2027-01-01，XY-PLAN-035 P2 / XY-IMPL-101）`：`ExploreUi`/`ShelfUi` 新增按行模型，行数/列数由 Binder 按窗口宽度与既有断点计算（或按 §4 决策），Slint 只用 `ListView` 实例化可见行；不改业务状态与回调；组件如拆分至 `ui/components/` 子文件，新文件 ≤400 行、`app.slint` 保持 ≤760 行；`ui_gate` 规则不抬高 |
| 目的 | 在 UI 架构层固定“窗口宽度→行数/列数”的归属边界，防止把布局计算塞进 Slint 或 Binder 复制业务状态；为后续审阅提供依据 |

### 3.3 `docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md`（必须·改代码前/同步）

| 项 | 内容 |
|---|---|
| 原位置/内容（摘录） | `§10.3`（约 309 行起）“用户确认方案：三行紧凑卡片 + 多列列表（2027-01-01，已确认·已实施，Linux 实测通过）”：卡片按 `C = 窗口宽 - 72 - 60`、列数 `round((C+12)/(148+12))`、卡高 `封面高 + 78px`；列表 `2–6` 列、行高 `68px`、列距 `12px`/行距 `8px`；`§12.4`（约 444 行起）发现页卡片/列表：`V = 窗口宽 - 420px`、网格 `列数 = round((V+12)/154)`、卡高 `(卡宽-16)×4/3+73px`、列表 `2–5` 列、行高 `64px`、列距 `12px`/行距 `8px`；两节均未描述“虚拟化行模型/列表只实例化可见行” |
| 改哪里 | `§10.3` 末尾新增 `§10.4 列表虚拟化行模型（视觉不变）`；`§12.4` 末尾新增 `§12.6 列表虚拟化行模型（视觉不变）`（或并入 §12.4 末尾小条，编号按文档现有最大节号顺延）；头部版本/日期/状态行与文末修订记录表追加说明 |
| 怎么改 | ① 明确“虚拟化不改变 §10.3/§12.4 的列数、卡片尺寸、行高、列距/行距、字号与圆角”；② 写出每行项高 = 行高 + 行距（如发现列表 `list-row-height + 8px`、网格 `card-height + 12px`；书架列表 `list-item-height + 8px`、卡片行高按当前 `card-height + grid-gap`），行内列宽按既有公式，`Theme.font-scale` 放大时的行高增量沿用现状；③ 写明网格/列表切换、窗口缩放跨断点时按当前列数重新分行（重新投影行模型），不改变视觉；④ 若实施选择与搜索页一样把行距放进 `ListView` 项内（而非 Slint 的 `spacing`，因 `ListView` 无 spacing），需明确该行距由项内透明边距保留，视觉与现稿一致；⑤ 不改视觉 token |
| 目的 | 把“行模型”与既有视觉参数绑定，避免虚拟化时顺手改列数/行高/间距；同时给 GUI 截图对比一个明确验收基准（`1050×660`、`1280×800`、`1440×900`、`1920×1080`） |

### 3.4 `docs/plan/XY-PLAN-035_搜索发现与桌面UI交互流畅度优化方案_v1.0.md`（必须·改代码前/完成后更新）

| 项 | 内容 |
|---|---|
| 原有内容（摘录） | 状态行：`P2 搜索页结果列表已改 Slint ListView（发现/书架多列虚拟化待升版契约后实施），性能阈值实测未冻结；Linux GUI/Windows 待验`；`§4.3` 已写“发现页书单网格/列表：列表模式固定行高 ListView；网格模式按整行作为 ListView 项；书架长列表同理；若需要新增 SearchUi/ExploreUi 模型属性，先升版 XY-SPEC-003”；`§6` P2 行涉及 `SearchPage.slint`、`DiscoverPanels.slint`、`ShelfPanels.slint`（现实际为 `BookshelfPage.slint`）等；`§8` 待确认项/风险；`§10` 实施记录止于搜索页 ListView（commit `4c2a880`/`8923e79`，CI #125） |
| 改哪里 | 头部状态行；`§4.3` P2 第 1 条；`§6` P2 行；`§8` 第 1/2/5 条（按已确认结论更新）；`§10` 追加本轮实施记录；`§9` 文件行数/现状如变化同步 |
| 怎么改 | ① 状态改为“P2 发现/书架虚拟化已实施（或进行中）”，写明契约版本 `XY-SPEC-003 v2.3` 与实施编号；② `§4.3` 补具体方案：行模型字段、列数归属、分块投影/`ListView`、封面行级更新如何过渡到行模型（`ExploreBookItem.cover-image` 与 `ShelfBookItem.cover-image` 仍在行内模型元素上，封面到达用行 `set_row_data`）；③ `§6` 把 `ShelfPanels.slint` 更正为实际文件并列出拆分后的新文件/行数；④ `§8` 记录 4 个已拍板决策（见 §4）；⑤ `§10` 写实施结果、门禁/CI、GUI 证据与未验项（Windows 真机、性能阈值等仍不得写成达标） |
| 目的 | 让总方案从“待升版契约”推进为“已落地”，并修正文档与当前文件名不一致处，保证后续追溯 |

### 3.5 实施后必建/必改

| 文档 | 原状态 | 拟修改/新建 | 目的 |
|---|---|---|---|
| `docs/engineering/XY-IMPL-101_发现书单与书架列表虚拟化实施记录_v1.0.md` | 不存在（`XY-IMPL-100` 已被页面改版占用） | **新建**：记录契约版本、Binder 行模型投影实现（`bindings/explore/book_models.rs`、`bindings/bookshelf.rs` 等）、`DiscoverPanels.slint`/`BookshelfPage.slint` 拆分文件与行数、`app.slint` 行数、封面到达行级更新、测试/门禁/CI、Linux GUI 截图证据路径、Windows 真机未验项 | 实施留痕与审计 |
| `00-项目文档总索引.md` | 最新条目 `v6.42`（XY-IMPL-100 页面改版实施） | 顶部新增 `v6.43` 条目：`XY-PLAN-036` 核对清单、`XY-SPEC-003` 新版本、`XY-PLAN-035` P2 状态、`XY-IMPL-101` 与 CI/证据位置；同步相关设计/架构文档修订记录 | 统一入口可检索 |
| `docs/test/XY-TEST-005_GitHub_Linux构建桌面GUI实测记录_v1.0.md` 或 `docs/test/evidence/linux-gui-*/` | 已有 2027-01-01 页面改版 Linux GUI 记录/证据目录（`XY-IMPL-100` 相关） | **条件新增**：发现书单网格/列表、书架卡片/列表在 4 个窗口尺寸的滚动与截图对比记录；仅用本地/合成夹具，不提交真实书源；Windows 真机结论单列“未验” | 视觉基线回归证据 |

### 3.6 按条件修改

| 文档 | 触发条件 | 原内容 | 拟修改 | 目的 |
|---|---|---|---|---|
| `docs/design/XY-ARCH-011_横切与非功能架构规范_v1.2.md` | 只有本轮实测得到搜索/发现/书架帧耗时基线并冻结阈值时 | `§6` 性能参考给“主线程单次事件处理目标 ≤16ms；列表分页/增量；图片封面缓存；阈值先测再冻结”，未含虚拟化后实测值 | `§6` 补发现/书架虚拟化后的实测指标口径；`§10` 现状补充本轮验证；未实测则不改正文，只在 `XY-IMPL-101` 记未验 | 防止未测先宣称达标 |
| `docs/plan/XY-PLAN-034_已登记页面改版整合方案_v1.0.md` | 仅当虚拟化改动已登记的视觉参数（列数/行高/卡片尺寸/间距）或文件边界需要说明时 | 状态“已实施 · Linux 构建与实测通过（Windows 真机待验）”；§3/§4/§5 为已实施页面参数与文件范围 | 追加“列表虚拟化不改变 §4/§5 视觉参数；涉及文件 `DiscoverPanels.slint`/`BookshelfPage.slint` 的组件拆分/行模型由 `XY-PLAN-035` P2 承接”；若改视觉参数则同步对应 §4/§5 并更新状态/修订记录 | 避免页面改版基线与流畅度优化口径冲突 |
| `docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.0.md` | 仅当新增子目录/新文件归类规则需要登记时 | 未涉及行模型/虚拟化组件 | 一般不需要；若拆分新组件放既有 `ui/components/`、`bindings/explore/`、`bindings/bookshelf/` 不新增目录，则不改 | 避免无意义修订 |

### 3.7 明确不需要修改

- `XY-ADR-0020`/`XY-ADR-0021`：不涉及搜索/换源会话与 WebView 边界。
- `XY-SPEC-006` 数据库设计：不改 schema/表/字段。
- `XY-ENG-002`/`tools/ui_gate.py`/`tools/engine_gate.py`：不抬高 `app.slint ≤760`、不新吞错规则、不放宽门禁；组件拆分后行数下降只作为验证结果记录，不改门禁阈值。
- `XY-SPEC-003` §2.18/WebView、`XY-PLAN-033`：无关。
- 原型文件：本轮不改原型；如需新增视觉验收图，放 `docs/test/evidence/` 而不是改现行原型。

---

## 4. 需先拍板的契约决策点（影响文档写法）

1. **列数计算归属**：`DiscoverPanels.slint` 现用 Slint 属性按 `books-width` 计算 `grid-columns/list-columns`；`BookshelfPage.slint` 同样在 Slint 计算 `grid-columns/list-columns`。若 Binder 投影行模型，需决定：(A) 推荐——窗口宽度由 Binder 读取并按现有断点公式计算列数/行数（Slint 只渲染行，符合 `XY-ARCH-008 §5.2`）；(B) Slint 算列数后回调 Binder 重建行模型（事件回环，不推荐）。选 A 时 `XY-SPEC-003` 需写明列数规则与 `books-width`/`shelf-content-width` 的取值口径。
2. **行模型形状**：Slint 结构体支持嵌套数组（已有 `ExploreEntryItem.categories: [ExploreCategoryItem]` 先例），可采用 `ExploreBookRow { row-index: int, items: [ExploreBookItem] }`（行内保留完整 `ExploreBookItem`，封面/字段更新只替换该行）；或仅传 `book-indices: [int]` 由页面按索引回查原 `books`（少拷贝但索引/模型耦合更强）。需选定并写入 `XY-SPEC-003`。
3. **旧 `books` 模型保留策略**：若保留 `ExploreUi.books`/`ShelfUi.books` 并新增 `*-rows`，Binder 需双写（内存/额外字符串克隆）或页面/其他消费方迁移后再删；需确认“新增行模型 + 旧模型保留一个版本兼容期”，还是“直接替换并迁移全部调用点”（破坏性变更，规格需写明废弃期）。
4. **行模型生成与增量更新策略**：窗口宽度跨断点、加载更多、封面到达、CRUD 删除/筛选/分组切换时，行模型按“行签名 + 行键”增量 `set_row_data`/`push`/重建的规则需与既有 `ExploreProjectionCache`（`books_keys/books_row_sigs/books_model`）和书架 `refresh_shelf_view` 对齐；需确认是否抽出共用的行分块逻辑，避免两处各写一套。

---

## 5. 建议执行顺序

1. 确认 §4 四个决策点；
2. 修订 `XY-SPEC-003`（新版本号 + 归档旧版）→ `XY-ARCH-008` 注记 → `XY-DESIGN-005 §10.4/§12.6` → `XY-PLAN-035` 状态/§4.3/§6/§8；
3. 实施代码并按 400 行拆分，跑 `cargo fmt`、`engine_gate`、`ui_gate`、桌面 `cargo check --tests`，提交后触发 GitHub CI；再按需 `build-linux-*` 做 Xvfb GUI 截图；
4. 新建 `XY-IMPL-101`、更新总索引 `v6.43`、归档 GUI 证据；未实测的 Windows 真机与性能阈值保持“未验”。

---

## 6. 核对边界

- 本清单为只读核对结果，未改动任何规范/计划文件、Slint 文件或 Rust 代码（仅新增本文件并登记索引）。
- 行号与文件内容基于 2027-01-01 工作区；并行会话可能继续改动 `DiscoverPanels.slint`/`BookshelfPage.slint`/`XY-DESIGN-005`/`XY-PLAN-034`，实施前需再次核对最新行号与版本。
