# XY-PLAN-036：发现书单与书架列表虚拟化文档修订核对清单 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-036 |
| 版本 | v1.2（2027-01-01 实施与 Linux 实测记录后更新；文件名沿用 v1.0 不改名） |
| 日期 | 2027-01-01（v1.0 核对；v1.1 决策确认与修订记录；v1.2 实施与实测） |
| 状态 | **已实施 · GitHub CI 与 Linux GUI 实测通过；2027-01-02 WP4 核对 Windows 真机自动部分通过（`partial`；性能阈值待实测冻结）**（`XY-SPEC-003 v2.3`、`XY-ARCH-008`、`XY-DESIGN-005`、`XY-PLAN-035` 已改；代码提交 `ad80af3`/`c7b0ecb`，见 `XY-IMPL-101`；Windows 10 真机 `build-win-wp3-20270102c` 的 `discover-shelf` 投影/列数断点与 `-Perf -Repeat 5` 通过，但可见窗口卡片/列表切换交互断言、520×480 最小宽度口径偏差、真实外网/封面行级更新截图与性能阈值冻结保留，见 `XY-IMPL-106 §8`） |
| 关联 | `XY-PLAN-035`（P2 剩余项）、`XY-SPEC-003 v2.3`（旧 `v2.2（补充 1）` 归档）、`XY-ARCH-008 v1.0`、`XY-ARCH-011 v1.2`、`XY-DESIGN-005 v1.0`、`XY-PLAN-034 v1.0`、`XY-IMPL-099`、`XY-IMPL-100` |
| 目的 | 实施“发现页书单网格/列表 + 书架卡片/列表”按行虚拟化前，逐份核对需要修改的文档、位置、原文、改法与目标，作为后续契约升版与实施记录的依据 |

> 说明：v1.0 为只读核查；v1.1 依据用户 2027-01-01 拍板完成规范/设计/计划文档修订登记（未改 Slint/Rust 代码）。本清单不替代 `XY-SPEC-003` 契约正文。清单中“原文摘录”为 2027-01-01 工作区 `c865f9b` 之后的实际内容（节选），实施时以当日最新文件为准。

---

## 1. 结论摘要

1. 发现书单与书架当前均为“单层平铺模型 + Slint 内按索引绝对定位/换行”的多列布局：`ExploreUi.books: [ExploreBookItem]`（`ui/explore_ui.slint:58`）、`ShelfUi.books: [ShelfBookItem]`（`ui/page_ui.slint:24`）；`DiscoverPanels.slint` 用 `grid-columns/list-columns` 计算列数后在 `for` 中按 `Math.mod/floor` 绝对定位（`DiscoverPanels.slint:521-542、704-727`）；`BookshelfPage.slint` 用 `FlexboxLayout`（卡片，614-619 行）与多列绝对定位/`list-columns`（列表，467-488、667-669 行）铺开。
2. 要实现 Slint `ListView` 虚拟化，每个 `ListView` 项必须是一“行”（含当前列数本书）；因此需要 **行模型**。这会新增 Slint global 属性/结构，按 `XY-ARCH-008 §11` 与 `XY-SPEC-003` 约定属于 UI 契约变更：**先升版 `XY-SPEC-003` 并归档旧版，再改实现**。
3. 视觉参数必须保持 `XY-DESIGN-005 §10.3/§12.4` 及 `XY-PLAN-034` 已实施基线不变：虚拟化只改变实例化数量与行模型形状，不改列数、行高、卡片尺寸、间距与交互回调。
4. 涉及文档共 9 份：**改代码前必须修改 4 份**（`XY-SPEC-003`、`XY-ARCH-008`、`XY-DESIGN-005`、`XY-PLAN-035`）；**实施后必须新建/更新 3 份**（`XY-IMPL-101`、`00-项目文档总索引.md`，以及按需的测试/证据文档）；**按条件修改 2 份**（`XY-ARCH-011` 仅在实测冻结阈值时；`XY-PLAN-034` 仅在视觉/文件范围变化时）。
5. 4 个契约决策点已拍板（见 §4）：列数计算归 Binder；行模型采用嵌套数组 `{row-index, items:[...]}`；旧 `books` **直接替换**（不保留兼容期/不双写）；行模型增量与 `ExploreProjectionCache` 对齐并抽出共用行分块逻辑，以性能更优为准。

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

> 执行口径（2027-01-01）：本节拟文中“旧 `books` 保留兼容期”的建议已被 §4 决策 3“直接替换”覆盖；最终契约采用 `book-rows`（发现）与 `shelf-book-rows`（书架），实际修改见 `XY-SPEC-003 v2.3 §2.13.4 补充` 与 §7。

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

## 4. 契约决策点（2027-01-01 用户已拍板）

> 结论：**决策 3 直接替换；其余按建议；性能优先**。以下为最终口径，已写入 `XY-SPEC-003 v2.3 §2.13.4 补充` 与 `XY-DESIGN-005 §10.4/§12.6`。

1. **列数计算归属（已确认 A）**：窗口逻辑宽度由 Binder 读取，按现有断点/公式计算列数并投影行模型；Slint 只按 `books-columns`/`shelf-book-columns` 均分宽高并用 `ListView` 渲染可见行，不在 Slint 计算列数，不回调触发重建。
2. **行模型形状（已确认）**：采用嵌套数组 `ExploreBookRow { row-index: int, items: [ExploreBookItem] }`、`ShelfBookRow { row-index: int, items: [ShelfBookItem] }`，行内保留完整 item（含 `cover-image`）；不采用仅传 `book-indices` 的方案（避免回查/索引耦合）。
3. **旧 `books` 模型保留策略（用户确认：直接替换）**：移除 `ExploreUi.books`/`ShelfUi.books`，不保留兼容期、不双写；全部调用点一次性迁移到 `ExploreUi.book-rows`/`ShelfUi.shelf-book-rows`；`books-count`/`shelf-book-count` 替代 `books.length`；发现 `grid-view`/`toggle-books-view()` 迁入 Binder。
4. **行模型生成与增量更新（已确认按建议）**：抽出共用行分块/签名辅助逻辑（放既有 `bindings/explore/` 与 `bindings/bookshelf/` 相关模块，不新增目录）；行键发现取首项 `detail-key`、书架取书 id/`index` + 行内键列表；内容/封面变化只 `set_row_data` 变化行，追加只 `push` 新行，仅列数变化、切网格/列表、筛选/删除/加载更多等结构变化才重建；与 `ExploreProjectionCache`、`refresh_shelf_view`、封面行级刷新对齐；窗口宽度跨断点用逻辑宽度触发重算。

## 5. 执行顺序与完成状态

| 步骤 | 内容 | 状态 |
|---|---|---|
| 1 | 确认 §4 四个决策点 | 已完成（2027-01-01 用户拍板） |
| 2 | 修订 `XY-SPEC-003` 升版 v2.3（旧 v2.2 归档保留）→ `XY-ARCH-008 §11.1` 注记 → `XY-DESIGN-005 §10.4/§12.6` → `XY-PLAN-035` 状态/§4.3/§5.2/§6/§7/§8/§10 → 本清单更新 | 已完成（仅文档，未改 Slint/Rust） |
| 3 | 实施代码（平铺 `books` 直接替换为行模型；Binder 投影/列数；Slint `ListView`；封面行级更新；跨断点重算），按 400 行拆分，跑 `cargo fmt`、`engine_gate`、`ui_gate`、桌面 `cargo check --tests`，提交后触发 GitHub CI；`build-linux-*` 做 Xvfb GUI 截图 | **已完成（2027-01-01）**：`ad80af3` 实施；`c7b0ecb` 修正 `row_grid` 单测；CI #127（run `53112540829`）success；`linux-build` run `53113826795`（标签 `build-linux-xy035-20270101`）success；Linux GUI 14 张截图见 `docs/test/evidence/linux-gui-20270101-xy035-virt/` |
| 4 | 新建 `XY-IMPL-101`、更新总索引（文档修订记 v6.44，实施完成另记新版本）、归档 GUI 证据；Windows 真机与性能阈值未验则保持“未验” | **已完成（2027-01-01）**：新建 `XY-IMPL-101`；`XY-PLAN-035` §10 追加实施记录；总索引追加 v6.46；GUI 证据归档；Windows 真机、性能阈值、真实封面到达行级更新保留未验 |

## 6. 核对边界

- 本清单为只读核对结果，未改动任何规范/计划文件、Slint 文件或 Rust 代码（仅新增本文件并登记索引）。
- 行号与文件内容基于 2027-01-01 工作区；并行会话可能继续改动 `DiscoverPanels.slint`/`BookshelfPage.slint`/`XY-DESIGN-005`/`XY-PLAN-034`，实施前需再次核对最新行号与版本。

---

## 7. 本次文档修订记录（2027-01-01，仅文档）

| 文档 | 修改内容 | 目的/依据 |
|---|---|---|
| `docs/spec/XY-SPEC-003_内部接口契约_v2.3.md`（新建，v2.2 归档保留） | 标题/头部版本日期升 v2.3；在 §2.14 前新增 `§2.13.4 补充：发现书单与书架按行虚拟化模型`：`ExploreBookRow`/`ShelfBookRow` 行结构、`ExploreUi.book-rows/books-count/books-columns/grid-view/toggle-books-view()`、`ShelfUi.shelf-book-rows/shelf-book-count/shelf-book-columns`、移除 `ExploreUi.books`/`ShelfUi.books`、列数归 Binder、行距留白、增量 `set_row_data`/`push`/重建规则、不改项；文末追加 v2.3 变更记录 | 使行模型成为正式 UI 契约，避免 Binder/Slint 私改字段；旧版不回溯修改 |
| `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md` | §11.1 增补“发现书单/书架列表按行虚拟化补充”注记；§13 修订表追加 2027-01-01 行 | 固定“窗口宽度→列数/分行”归 Binder、Slint 仅渲染可见行的边界；行数门禁不抬高 |
| `docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md` | 头部版本/日期/状态补记；新增 `§10.4 书架列表按行虚拟化`、`§12.6 发现书单按行虚拟化`（视觉参数不变，行项高=内容高+行距，列数由 Binder 计算，更新时机与验收）；§7 变更记录追加一行 | 把行模型与 §10.3/§12.4 视觉参数绑定，防止顺手改列数/行高/间距，并给截图对比明确基准 |
| `docs/plan/XY-PLAN-035_搜索发现与桌面UI交互流畅度优化方案_v1.0.md` | 状态行追加 P2 契约与文档修订完成；重写 §4.3 为最终行模型方案；§5.2 封面验收口径改为 `book-rows` 行级、门禁 `app.slint ≤760`；§6 P2 文件行更正 `ShelfPanels.slint`→`ui/pages/BookshelfPage.slint` 并补 Binder 文件；§7 UI 契约条目更新为已升版 `XY-SPEC-003 v2.3`；§8 范围确认标记已确认、风险补窗口/模型时序；§10 追加“P2 契约与文档修订记录” | 总方案从“待升版契约”推进到“契约已升版、代码待实施”，修正文件名不一致 |
| `docs/plan/XY-PLAN-036_发现书单与书架列表虚拟化文档修订核对清单_v1.0.md`（本文件） | v1.1：状态改“决策已确认·文档修订完成”；§1 结论 5 更新；§3.1 追加执行口径注（兼容期建议被直接替换覆盖）；§4 改为“已拍板”并写入 4 项最终结论；§5 改执行状态表；新增 §7 本修订记录 | 记录用户决策与本次改了哪些文档/改什么/目的，便于追溯与实施 |
| `00-项目文档总索引.md` | 追加 v6.44 条目（`XY-SPEC-003 v2.3`、`XY-ARCH-008`/`XY-DESIGN-005`/`XY-PLAN-035`/`XY-PLAN-036` 修订） | 统一入口可检索 |

- **未修改（按边界）**：`XY-PLAN-034`（虚拟化不改其 §3/§4/§5 视觉参数与文件范围）、`XY-ARCH-011`（无新实测阈值，继续“先测后冻结”）、`XY-ADR-0020/0021`、`XY-SPEC-006`、门禁脚本/阈值、原型、任何 Slint/Rust 代码与依赖。
- **未验证/待办**：代码实施、`engine_gate`/`ui_gate`/`cargo check`、GitHub CI、Linux GUI 截图对比、Windows 真机、性能阈值实测冻结、`XY-IMPL-101`。

## 8. 实施与实测记录（2027-01-01，v1.2）

| 项目 | 结果 |
|---|---|
| 代码提交 | `ad80af3 feat(desktop): virtualize discover book lists and bookshelf rows`（22 文件，+665/-286，新增 3 个 Rust 文件均 ≤400 行）；`c7b0ecb test(desktop): fix discover list columns expectation in row_grid test` |
| 首轮 CI | `ci` #126（run `53111379893`）失败：`bindings::row_grid::tests::explore_columns_respect_route_and_view_mode` 将 1050 宽发现列表 `630px` 误期望 1 列（实际断点 `≥426` 为 2 列）；修正期望后 #127 通过。属测试期望错误，不改生产列数规则 |
| CI #127 | commit `c7b0ecb`，run `53112540829`，success（根 workspace fmt/test、独立桌面 fmt/build/test、xy-doctor、UI 门禁、引擎门禁、200 源夹具/基准/合成压测步骤全部通过） |
| 门禁 | `python3 tools/engine_gate.py` 0 errors/0 warnings；`python3 tools/ui_gate.py` `app.slint=760` errors=0 warnings=1（上限提示） |
| Linux 构建 | `linux-build` run `53113826795`，标签 `build-linux-xy035-20270101`，success；二进制 54 MB，SHA-256 `8fe187b8792fda4b9658b5da2bcdf4e8771e5729caa4591ed9c915db04ec7ba7`；tar.gz 21 MB，SHA-256 `e9702ed11aede4a1a6058c10cd022c6509b6fee3f8ebff53540cdc4da5b2c9cc`；`VERSION.txt` 指向 commit `c7b0ecb3a2e668b7641be6e878cd6c53db3f7631` |
| 实测环境 | Xvfb `:99` 1920×1080，应用窗口 `1050×660`（最小宽 720），`SLINT_BACKEND=winit-software`，隔离数据根；书架 122 本（示例书+121 合成书）；发现本地回环 HTTP 源 120 条、每页 20 条（合成夹具，不提交真实书源） |
| 书架 | 卡片 6 列滚动到顶/中/底，末行 001 与示例书共 122 本可达；外观关闭封面后列表 3 列底部可达；窗口 `720×660` 重投影 2 列且滚动位置保持，恢复 1050 回 3 列 |
| 发现 | 宽屏列表 2 列→加载更多 20→40 条追加（滚动可见 029～040，无重复）→切网格 4 列滚到底部 037～040→重选源复位列表；窄屏整页 `720×660` 列表 1 列、网格 4 列滚到底部 037～040；日志无 panic/崩溃 |
| 证据 | `docs/test/evidence/linux-gui-20270101-xy035-virt/`（14 张截图 + `00-测试说明.md`）；实施细节见 [`XY-IMPL-101`](../engineering/XY-IMPL-101_发现书单与书架列表虚拟化实施记录_v1.0.md) |
| 未验 | Windows 真机；性能阈值/帧耗时实测冻结；真实网络书源与封面到达行级更新截图；`520×660` 以下窗口 GUI（列数函数单测覆盖）；均不得写成达标 |

- 文档同步：`XY-PLAN-035` 头部状态、§4.3（待实施→已实施）、§10 追加 P2 实施记录；`XY-PLAN-036` 升 v1.2 并更新 §5/§8；总索引追加 v6.46；`XY-PLAN-034` 与 `XY-ARCH-011` 按原边界不改（视觉参数未变、性能阈值未实测）。

## 9. WP4 收口核对（2027-01-02，`XY-IMPL-106 §8`）

- **Windows 真机自动部分（`partial`）**：Windows 10 真机默认 `all` 与 `-Perf -Repeat 5` 通过，`discover-shelf` 覆盖发现加载/源存在/书架投影与 520/1440 列数断点；`shelf`/`discover` 页面壳截图候选包含 520×480 等 4 尺寸并全部采集成功；`discover_load`、`shelf_projection` 指标各 5 个样本。
- 未验/缺口：可见窗口卡片/列表切换交互驱动未实现；520×480 低于 `app.slint` 声明最小宽度 720，为口径偏差待评审；真实外网书源与封面到达行级更新截图未验；性能阈值未冻结，不宣称达标。上述项保留在本计划/`XY-PLAN-035`，不因 WP4 收口改为通过。
