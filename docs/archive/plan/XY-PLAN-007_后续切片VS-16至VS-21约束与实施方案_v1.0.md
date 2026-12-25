# XY-PLAN-007：后续切片（VS-16～VS-21）约束与实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | `XY-PLAN-007` · v1.0 |
| 日期 / 状态 | 2026-12-25 · 方案生效，按切片顺序实施；实施前逐项复核 |
| 适用范围 | 新基线 `crates/xy-reader-*` + `apps/reader-slice` 的 VS-16～VS-21 |
| 上位计划 | `XY-PLAN-006 v1.1`（范围、优先级、主路径与切片边界） |
| 前置状态 | `XY-AUDIT-002` 的 `W1-R` 整改已完成（`XY-IMPL-020 §12`）；遗留 `R2-02` 根壳模型分组与订阅源卡片网格按本方案处理 |
| 配套依据 | `XY-ARCH-005/007/008/009/010/011 v1.x`、`XY-SPEC-003 v1.4`、`XY-SPEC-004 v0.1`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-004 v1.2`、`XY-DESIGN-005/006 v1.0`、`XY-ENG-001/002 v1.0` |

---

## 0. 口径说明

### 0.1 直接约束与间接约束

- **直接约束**：切片设计、代码落位与验收必须逐条满足的文档条款；冲突时以更具体/更上位者为准，并在实现记录说明。每个切片实施前必须按本表阅读对应章节，验收时逐项勾对。
- **间接约束**：提供总体架构原则、历史结论、背景与参考，不单独产生本切片的新增验收项，但不得违反；与直接约束冲突时以直接约束为准。
- **公共直接约束**（所有切片默认适用，下文各切片只列增量）：

| 文档 | 直接约束内容 |
|---|---|
| `XY-PLAN-006 v1.1 §4/§6` | 切片范围、不做事项、分层边界、验收与“每切片先设计→实现→测试→实现记录→同步索引”流程 |
| `XY-ARCH-005 v1.2 §3–§6` | Feature/Core/Data 职责边界、数据归属、依赖方向（Core 不依赖 Data/Platform；Feature 只依赖 Core；UI 只经 Host） |
| `XY-ARCH-007 v1.2 §2–§4` | 文件落位：`crates/xy-reader-core/src/<domain>/`、`data/src/<domain>/`、`feature/src/<domain>/`、`apps/reader-slice/ui/pages/`、`bindings/`、`shell/`；单文件拆分阈值 |
| `XY-ARCH-008 v1.0 §3–§6/§11.1` | 页面/状态建模、Route 与 `page_id` 登记、Binder 投影、断点归一化、Slint 不写业务；新增 Route 同步附表 |
| `XY-ARCH-011 v1.0 §3–§4/§7` | 结构化错误、状态与一致性、配置与开关兼容；禁止静默吞错与假成功 |
| `XY-SPEC-003 v1.4 §2/§4/§7` | 新增端口/命令必须登记契约；不把 Feature/Platform 类型穿透到 Core/UI |
| `XY-SPEC-004 v0.1 §1–§5` | 对应页面/浮层的界面验收项与横切验收（加载/空/错可区分、无死入口、键盘可达、窄屏不溢出） |
| `XY-DESIGN-004 v1.2` | 主路径边界与导流归属（发现/书架/首页/订阅/设置） |
| `XY-DESIGN-005 v1.0 §1–§3` | 720×520 起的断点、Rail/侧栏/窄屏单栏、桌面键鼠与焦点可达 |
| `XY-ENG-001 v1.0` | 命名、目录、类型、错误与反模式清单 |
| `XY-ENG-002 v1.0 §2–§5` | 分层依赖矩阵、代码纯度、Slint 边界、规模告警与 `tools/ui_gate.py` 切片门禁 |
| `XY-IMPL-020 §12` / `XY-AUDIT-002 §8` | 已整改的 UI 基线：路由投影、OverlayStack、`app.slint` 819 行冻结只降不升、`let _ =` 清零、切片须保持 `ui_gate.py` 通过 |

- **公共间接约束**（所有切片参考，不单独增验收项）：
  - `星阅跨平台阅读器-项目设计文档 v2.2`、`XY-OVERVIEW-001 v1.7`：产品定位、共享核心 + 平台壳总原则；
  - `XY-ARCH-001/002/003/004`：Rust 内核分层、模块边界与分档演进背景；
  - `XY-ARCH-006`：VS-01 垂直切片示例；
  - `XY-SPEC-001 v0.7`、`XY-SPEC-002 v0.2`、`XY-SPEC-005 v0.1`：领域数据、排版与 XY-IR 背景；
  - `XY-ADR-0001/0002/0005/0006/0008/0009/0010/0011`：已接受的架构决策；
  - `XY-IMPL-001`～`XY-IMPL-019`、`XY-AUDIT-001`：既有实现事实、遗留与修复依据；
  - `XY-DESIGN-003 v0.4`：仅作页面编号参考（不是新基线实现依据）；
  - `XY-PLAN-005` 与旧 `apps/android`：历史保留，仅作行为参考，不得作为新基线结构/验收依据。

### 0.2 实施总规则

1. **单切片闭环**：一次只推进一个 VS；完成 Core/Data/Feature/Host/UI/测试/实现记录/索引同步后才进入下一 VS。
2. **无新表优先**：VS-16～VS-21 均按 `XY-PLAN-006` 不新增权威表；派生内容只走 `content_cache_entries` 与现有缓存策略；设置与目标写入 `app_settings` 既有命名空间。
3. **失败不破坏旧状态**：刷新/加载失败保留旧快照并在页面显示可读错误；区分加载中/空/失败；无结果与执行错误分离。
4. **不伪造后端**：未接入真实网络/JS 源或规则执行器时，用明确的端口适配器/缺口提示，不返回假成功。
5. **UI 拆分只降不升**：新页面放 `ui/pages/`，新 Binder 放 `src/bindings/`；每切片完成后 `ui/app.slint` 行数不得超过进入该切片前的冻结值，新增根壳属性/回调优先抽取页面组件或承载在页面内。
6. **每切片必跑**：根与切片 `cargo fmt --check`、`cargo test --workspace`、新基线 5 crate 测试、`apps/reader-slice cargo check/test/build`、`python3 tools/ui_gate.py`，并写 `XY-IMPL-021`～`XY-IMPL-026` 对应实现记录。

---

## 1. VS-16 发现页（P0）

### 1.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-16`：范围 1–6、不做项、分层边界（新增 `feature/explore`；Core 端口 `ExploreRepository`；派生内容走 `cache_entries`；无新增权威表）。
- `XY-DESIGN-004 v1.2 §2`：发现页是导流页；源卡片/分类入口/书单→详情；分组筛选、刷新源、置顶/编辑源为 P1 项；不独立形成阅读闭环。
- `XY-SPEC-004 v0.1`：P2 发现验收（来源手风琴 + 分类 Chips + 空/错态；未导入发现源空态与「去管理书源」；返回保留展开/筛选）；S2 分类书单（列表/简介两行/到底/分页重试；点书进 S3；返回保留状态）。
- `XY-DESIGN-005 §1–§3`：Expanded+ 列表-详情双栏可复用；Medium 720×520 单栏无横向溢出。
- `XY-ARCH-008 §11.1`：新增 `Route::Discover`（`page_id = P2`，append code=13）与可能的 `Route::ExploreBooks`（`page_id = S2`，append code=14）；顶层导航第 1 项由「搜索（临时替代）」替换为「发现（P2）」；搜索由发现页搜索框进入 `Route::Search`（栈 `[Shelf, Discover, Search]`）。
- `XY-ARCH-010 v1.0 §3/§7`：发现源/分类/书单经书源能力执行，派生结果缓存只放缓存表，不写权威用户表；失败/超时/取消结构化。
- `XY-ENG-002`：新增 feature 目录与 Core 端口不得越层，UI 只消费 Feature 状态。

**间接约束**：`XY-ARCH-009`（网络/超时能力边界，当前夹具适配器不触网）、`XY-ARCH-011`（错误与缓存一致性）、`XY-SPEC-006/007`（缓存表复用，不建新表）、`XY-DESIGN-006`（阅读页只作为后续跳转目标，不改阅读页）。

### 1.2 现状与缺口

- `BookSource` 已有 `is_explore_enabled`、`explore_url`、`rule_explore_json`；`book_sources.manual_order` 可承载置顶排序；`BookSourceEdit` 已支持名称/URL/备注/启停/探索开关/分组编辑。
- 尚无 `explore` Core/Data/Feature，无发现 UI；`FixtureBookDiscovery` 只有搜索/详情夹具；顶层第 1 项当前是搜索。

### 1.3 具体实现方案

**Core（`crates/xy-reader-core/src/explore/`）**
1. `models.rs`：
   - `ExploreSource { source_id, name, source_type, is_explore_enabled, is_pinned, group_names, explore_url }`；
   - `ExploreEntry { source_id, entry_key, title, url }`；
   - `ExploreBook { detail_key, source_id, name, author, source_name, book_type, cover_url, intro }`；
   - `ExploreLoadStatus` 不需要 Core 状态机，仅错误类型 `ExploreError` 复用 `ReadingError` 结构化错误。
2. `ports/explore_repository.rs`：`ExploreRepository: Send + Sync`：
   - `list_explore_sources(&self) -> Result<Vec<ExploreSource>, ReadingError>`；
   - `load_entries(&self, source_id: &str, force_refresh: bool) -> Result<Vec<ExploreEntry>, ReadingError>`；
   - `load_books(&self, source_id: &str, entry_key: &str, force_refresh: bool) -> Result<Vec<ExploreBook>, ReadingError>`；
   - `set_source_pinned(&self, source_id: &str, pinned: bool, now_ms: i64) -> Result<(), ReadingError>`（`manual_order`：置顶取当前最小值-1，取消置顶回 0，不触碰 `updated_at` 以外用户字段）。
3. `usecases/`：`LoadExploreSources`、`LoadExploreEntries`、`LoadExploreBooks`、`SetExploreSourcePinned`；入口 `explore/mod.rs` 与 `lib.rs` re-export；校验未知 source_id/entry_key 返回 `ReadingError::InvalidInput` 或 `ContentUnavailable`。
4. 基础编辑复用现有 `UpdateBookSource`/`BookSourceEdit`，不重复造用例。

**Data（`crates/xy-reader-data/src/explore/`）**
1. `explore_repository.rs`：`DefaultExploreRepository` 注入 `Arc<dyn SourceStore>`（经 `DefaultSourceRepository` 取源/分组/改 `manual_order`）、`Arc<dyn CacheStore>`、`Arc<dyn BlobStore>`、`Arc<dyn Clock>`。
2. 缓存键：`explore:entries:<source_id>`、`explore:books:<source_id>:<entry_key>`；`kind = "explore"`；JSON 写 Blob，`CacheEntry` 记 `source_id/fetched_at/byte_size`；命中未过期直接读缓存，`force_refresh` 跳过读、失败时**回退旧缓存并返回可读错误**（数据层返回 `Err` 前保留旧条目，不删除）。
3. `FixtureExploreRepository` 先作为 `ExploreRepository` 实现：为示例书源提供 2–3 个分类入口与静态书单（书单条目映射到 `FixtureBookDiscovery` 的 `detail_key`），支持 `explore_url` 为空/无入口错误与可控失败注入（测试用 `fail_next_refresh` 原子开关），真实网络/JS 适配器后续按 `XY-ARCH-010` 替换。
4. 无新表；`CacheStore`/`BlobStore` 复用 `content_cache_entries` 与缓存文件目录。

**Feature（`crates/xy-reader-feature/src/explore/`）**
1. `ExploreFeature` 持有：`sources`、`sources_status`、`entries_by_source: BTreeMap<String, Vec<ExploreEntry>>`、`expanded_source_ids`、`group_filter: Option<String>`、`selected_source_id`、`selected_entry_key`、`books`、`books_status`、`message/error`、`refresh_failed: bool`。
2. 命令：`load()`（源列表失败保留旧快照）、`set_group_filter(Option<String>)`、`toggle_source(source_id)`（首次展开懒加载 entries）、`refresh_entries(source_id)`、`open_books(source_id, entry_key)`、`refresh_books()`、`set_pinned(source_id, bool)`、`update_source(BookSourceEdit)`。
3. 关键不变量：任何刷新失败只更新 `error`/`message` 与 `refresh_failed`，**不覆盖**已有 `sources/entries/books`；`sources` 只包含 `is_enabled && is_explore_enabled`；分组列表来自源 `group_names` 去重排序 + 「全部」。
4. 状态结构 `ExploreState` 字段全部公开给 Host/UI 映射。

**Host 装配（`crates/xy-reader-host`）**
- `bootstrap.rs` 构造 `Arc<dyn ExploreRepository>`（`FixtureExploreRepository` 上层可组合缓存默认仓库）并注入 `ExploreFeature`；`ReaderSliceHost` 加 `explore()`/`explore_mut()`；`DefaultExploreRepository` 构造需从 `store.clone()` 提供 `SourceStore`/`CacheStore`，`blobs`/`clock` 复用。
- 测试：Core 用例校验/置顶单测；Data 缓存命中/强制刷新失败保旧；Feature 刷新失败保旧、分组过滤、展开懒加载；Host 集成 `explore_loads_grouped_sources_and_keeps_old_on_refresh_failure`。

**UI（`apps/reader-slice`）**
1. `ui/pages/DiscoverPage.slint`：顶部标题「发现」+ 搜索框（Enter/按钮 `open-explore-search(query)` 跳搜索，复用 `SearchBooks` 与 `Route::Search` 并带入查询）；分组 Chips（全部/各 `group_names`）；源手风琴卡片（名称/类型/置顶标记/编辑/置顶/展开收起）；展开区展示分类 Chips；源列表空态「还没有可用的发现源」+「管理书源」按钮跳 `open-sources`；加载/失败条（刷新失败保留旧列表）。`layout-class` 驱动宽度：Expanded 及以上左源右书单可选；先实现单列稳健版本，宽屏将源/条目列与书单详情并排（`layout-class>=2`）。
2. `ui/pages/ExploreBooksPage.slint`：分类书单页，标题+来源名、书籍卡片（书名/作者/简介两行/来源）、空态/加载/失败/重试/到底提示（分页若夹具无分页，只显示“已加载全部”不伪造加载更多）。
3. 路由（`navigation.rs`）：`Discover`（page_id `P2`，code 13）、`ExploreBooks`（page_id `S2`，code 14）；`TopDestination::Discover`（原 `Search` 枚举改名或新增并让 Route::Search 归属 Discover）；`active_destination` 更新；`reconcile_layout_route` 不改订阅/搜索规则，仅登记 Discover/ExploreBooks 的返回语义。
4. Binder `src/bindings/explore.rs`：`open_discover_view`（清阅读会话若从阅读进入、load、投影）、`open_explore_books`、`close_discover`/`close_explore_books`（`routes.back()`，回 Shelf 刷新书架；保留展开/筛选在 `AppState`）、`apply_explore_state`（Model 映射）、搜索跳转 `open_search_from_discover(query)`（`routes.push(Search)`，把 query 写入窗口并调用搜索）、点书 `open_explore_book(detail_key)`（复用 `load_detail_key(..., DetailOrigin::Discover)`，`routes.push(BookDetail)`，宽屏可右栏或独立详情；关闭详情回 `ExploreBooks`）。
5. `AppState` 增加 `explore_group_filter: Option<String>`、`explore_expanded_ids: Vec<String>`、`explore_selected_entry: Option<(String,String)>`（最小持久 UI 状态），`DetailOrigin` 增加 `Discover`，`sync_route_projection` 回退标签「← 发现」/「← 书单」。
6. `app.slint`：接入 `DiscoverPage`/`ExploreBooksPage` 两分支；顶层导航第 1 项改「发现」（`AppNavigation.slint` icon「探」label「发现」，navigate(1) → `root.open-discover()`）；`SearchPage` 返回标签按来源显示（`search-back-label` 或由 route stack 决定投影）；`app.slint` 新增属性/回调通过 `uig` 门禁：行数不得超过 819 行，新增 UI 状态放入页面组件，若超限先把书籍详情/搜索块抽为 `RouteHost` 子组件或缩并根壳属性（把 `R2-02` 一起收口）。
7. 窗口关闭保存 `window-state.conf`：`route=13/14` 可恢复 Discover/ExploreBooks（`ExploreBooks` 需保存 `source_id/entry_key`，可在 `SavedNavigation` 扩展，恢复失败回落 Discover 并提示）；顶栏导航高亮由 `TopDestination` 负责。
8. Source 置顶/编辑：Discover 源卡片调 `explore.set_pinned`；编辑复用书源字段表单（名称/备注/分组/探索开关），保存后刷新 Explore 与 `sources()`，未保存返回沿用统一确认框（复用 `PendingConfirm` 新增 `DiscardExploreSource` 或复用 `DiscardSource` 携带回调，需在 `form_state` 登记）。

**验收与测试**
- Core/Data/Feature/Host 单测覆盖：分组过滤、只展示 enabled+explore 源、展开懒加载、强制刷新失败保留旧内容、置顶持久化与排序、书单点击→详情→加书架/开始阅读（复用 Host 现有详情用例）。
- UI 实测：720×520 发现空态与有源状态、展开/收起、分组筛选、书单进入详情、返回保留展开与筛选、搜索跳转带 query 出结果、失败提示不清空；960/1280 宽屏布局。
- 文档：`XY-IMPL-021`，更新 `XY-ARCH-008 §11.1`（Route 13/14 与顶层导航替换）、`XY-SPEC-003`（Explore 端口）、`XY-PLAN-006`、索引、README、`XY-IMPL-020` 行数变化。

---

## 2. VS-17 书架分组与编辑态（P1）

### 2.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-17`：6 项范围、不做项、分层边界（`BookGroupRepository` 写用例 + `BookRepository` 排序/批量端口扩展；沿用 `book_groups`/`book_group_members`/`books.manual_order`；无新表）。
- `XY-SPEC-004 v0.1`：P1 书架验收（无继续阅读卡/无右下 FAB/无书架管理；分组切换下划线并持久化；0 本空态「去发现」）；S17 书架状态与菜单（含删除确认语义）；M12 危险操作确认。
- `XY-DESIGN-005 §3.1`：桌面 hover/pressed/focus-visible 与书架右键菜单（查看详情/置顶/分组/删除）。
- `XY-DESIGN-004 v1.2 §1`：书架主路径分组/定位/编辑态；`XY-ARCH-008 §11.1`：Route 保持 Shelf，不新增顶层导航。
- `XY-ENG-002`：批量操作事务与 `let _ =` 清零；`XY-ARCH-011 §4`：一次事务原子性、失败不破坏原书架。
- `XY-AUDIT-001` 12-2/12-3 修复要求（同毫秒置顶并列、取消置顶 `updated_at` 测试锁定）。

**间接约束**：`XY-SPEC-006/007` 分组表结构与备份范围；`XY-DESIGN-006` 不涉及；`XY-ARCH-010` 不涉及网络（换源复用 `BookDiscoveryPort`）。

### 2.2 现状与缺口

- `BookGroupRepository` 只有 `list_groups/ensure_group/assign_book/list_books_in_group`；无改名/排序/删除/批量移动；`BookRepository` 有单本 `set_book_manual_order`、`delete_book`；`BookshelfFeature` 只有列表/筛选/置顶/单本两步删除。
- 现有分组 UI 只在书架顶部做筛选 Chips，没有 CRUD/多选/拖拽。

### 2.3 具体实现方案

**Core**
1. `BookGroupRepository` 扩展：
   - `create_group(name, now_ms) -> BookGroup`（空名/重名拒绝）；
   - `rename_group(group_id, name, now_ms) -> bool`；
   - `reorder_groups(group_ids: &[String], now_ms) -> bool`（校验集合一致）；
   - `delete_group(group_id) -> bool`（只删分组与成员关系，不删书）；
   - `move_books_to_group(book_ids: &[String], group_id: Option<&str>, now_ms) -> usize`（单事务；`None` 表示移出分组）；
   - `remove_group_books(book_ids, group_id)` 或由移动覆盖。
2. `BookRepository` 扩展：
   - `set_books_manual_order(ordered_book_ids: &[String], now_ms) -> bool`（单事务重排，`manual_order` 从 1..n；置顶=1 起，取消置顶=0 并保持 updated_at 语义按测试锁定）；
   - `delete_books(book_ids: &[String]) -> usize`（单事务级联清理目录/进度/书签/分组成员；失败回滚）。
3. 用例：`CreateBookGroup`、`RenameBookGroup`、`ReorderBookGroups`、`DeleteBookGroup`、`MoveBooksToGroup`、`BatchDeleteBooks`、`ReorderShelfBooks`；`AddBookToShelf` 保持现有按名称 ensure_group；全部在 Core 校验空名/重复/不存在/空选择。
4. 书架换源：复用 `FindBookSourceCandidates` + `SwitchBookSource`（已有 `book_switch`），书架入口传入 `book_id`，成功返回保留 `book_id`/进度/书签的既有语义，不新增换源算法。

**Data/Platform**
- `book_group_repository.rs` 实现新方法（事务；SQL 落平台 `book_group_store`/`book_store`）；`book_group_store` 增加 rename/reorder/delete/move 语句，`book_store` 增加批量 `manual_order` 更新与批量删除事务；沿用 `0004_create_book_groups.sql` 与 `books.manual_order`，无迁移新表。
- 同毫秒排序：`manual_order` 相同时用 `book_id`/`created_at` 稳定次序；置顶分配最小可用序号（或 `min-1`），测试锁定取消置顶不改 `updated_at` 的既有口径。
- 备份恢复继续包含 `book_groups/book_group_members/books`（已在 `DATASETS`）。

**Feature/Host**
- `BookshelfFeature` 状态增加 `groups`（含 book_count）、`editing: bool`、`selected_book_ids: Vec<String>`、`move_target_group_id`、`drag_source/target`；命令 `enter_edit/exit_edit/toggle_select/select_all/clear_selection/move_selected/delete_selected/request_delete/confirm_delete`；保留旧 `shelf_error` 并在失败时恢复旧快照。
- `BookshelfState` 暴露 UI 所需快照；`BookSwitchFeature` 复用但需给书架入口提供 `book_id` 参数，Host 增加 `bookshelf_switch_candidates(book_id)` 或 Binder 直接调 `book_switch`（不跨 Feature 引用：由 Host 提供组合方法）。
- Host 集成测试：分组 CRUD 后筛选一致；批量移动/删除失败回滚；拖拽后重启顺序保持；书架换源后进度/书签续读；同毫秒置顶稳定。

**UI**
- `BookshelfPage.slint`：顶部「编辑」入口与分组管理（新建/改名/排序上移下移/删除确认）；编辑态多选 Checkbox/全选/移动分组选择/批量删除确认；卡片/列表按 `manual_order` 渲染；拖拽使用 `TouchArea` pointer down/move/up 计算目标索引并调用 `reorder_shelf_books(index, target_index)`（失败回滚并按旧序渲染）；承接 VS-16 订阅源卡片网格之外的订阅源图标网格（若 VS-17 只做书架，按 `DESIGN-006 §7` 登记继续挂起需在计划中说明）。右键菜单增加分组移动到子菜单、书籍信息只读面板。
- 书籍信息弹层/面板显示书名、作者、来源、目录数、进度、加入时间（来自只读 `Book`/`BookSummary` 字段，不写库）。
- 本轮把 `BookshelfPage.slint` 的列表项抽成 `ShelfBookCard` 已有；新增分组/编辑组件留在同文件或拆 `ui/components/ShelfEditBar.slint`，保持 `app.slint` 不增长（新增回调通过根转发会增长，先抽 `RouteHost` 或通过 `ShelfPage` 内部状态减少根属性）。
- UI 验收：无分组时新建/改名/删除；删除分组不删书；多选移动/批量删除确认后数据一致；拖拽重启顺序保持；键盘可达（Checkbox/Tab/Enter）。

---

## 3. VS-18 缓存查看与维护补全（P1）

### 3.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-18`：`CacheRepository` 统计（总条目/总字节/按 kind：chapter/image/audio/video/article）；维护页概览+明细+按范围/全量清理；修复 06-2；只清缓存表与缓存文件。
- `XY-SPEC-006 §3/§7`：`content_cache_entries` 表与 Blob 目录；缓存不是用户权威数据，备份不包含缓存表。
- `XY-SPEC-004 v0.1`：E2 维护验收（清缓存不删书架/进度/书签；状态清晰可读）。
- `XY-ARCH-011 §5/§6`：诊断/可观测与资源预算；清理失败必须显式错误。
- `XY-DESIGN-005 §2/§3`：维护页 720×520 可滚动、宽屏居中、键盘按钮可达。

**间接约束**：`XY-SPEC-007` 数据基础（缓存归属）；`XY-ARCH-009` 平台文件系统能力；`XY-ARCH-010 §7` 缓存归属。

### 3.2 现状与缺口

- `ContentCacheRepository` 只有 `clear_chapter_cache`；`CacheStore` 有按 kind 列条目与删除单条，`BlobStore` 可读/写/删；平台 `cache_store.rs` 已实现表操作。
- 维护页只有「清空章节正文缓存」「导出诊断/备份」，无统计/明细/按 kind 清理，且恢复后清缓存失败处理需核对 06-2。

### 3.3 具体实现方案

**Core**
1. 新模型 `CacheKind`（`chapter/image/audio/video/article/other`，字符串映射固定）、`CacheKindSummary { kind, entry_count, byte_size }`、`CacheOverview { total_entries, total_bytes, by_kind: Vec<CacheKindSummary>, latest_accessed_at: Option<i64> }`。
2. 端口 `CacheRepository`（`crates/xy-reader-core/src/reader/ports/cache_repository.rs`）：
   - `overview(&self) -> Result<CacheOverview, ReadingError>`；
   - `clear_kind(&self, kind: Option<CacheKind>) -> Result<CacheClearResult, ReadingError>`（`None` 全量；返回删除条目数与释放字节；空 kind 返回 0 不报错）；
   - `clear_all(&self) -> Result<CacheClearResult, ReadingError>` 可由 `clear_kind(None)` 替代。
3. 用例 `LoadCacheOverview`、`ClearCache`（Core 校验与错误映射）；保留 `ClearChapterCache` 兼容旧入口并委托到 `CacheRepository::clear_kind(Some(Chapter))`，避免两套清理逻辑。
4. 不新增表；`content_cache_entries` 的 `kind` 枚举沿用现有字符串口径，未知 kind 归 `other` 不丢失统计。

**Data/Platform**
- `DefaultCacheRepository`（Data）注入 `Arc<dyn CacheStore>`、`Arc<dyn BlobStore>`：
  - `overview` 用 `list_cache_entries_by_kind` 遍历所有条目，按 `byte_size` 聚合；若 `byte_size` 为 0 可用 Blob 实际字节/缓存记录兜底，不修改表结构；
  - `clear_kind` 逐条删除 Blob（`remove`）并删除缓存表行；Blob 删除失败时记录错误并保留/报告不一致（不得静默成功）；返回实际删除数。
- Platform `CacheStore` 已提供 `list_cache_entries_by_kind/delete_cache_entry`，只需补 `list_all_cache_entries` 或在 Data 遍历已知 kinds + `other`（需加 `list_cache_entries` 方法到 Store trait，同步 Data/Platform 实现，属于端口扩展非新表）。

**Feature/Host**
- `MaintenanceFeature` 增加 `cache_overview: CacheOverview`、`cache_message`、`refresh_cache_overview()`、`clear_cache(kind: Option<CacheKind>)`、`clear_all_cache()`；保留 `clear_chapter_cache` 旧命令并委托；
- 修复 06-2：`RestoreBackup` 流程中若刷新/清缓存失败，把错误写入 `MaintenanceState.error` 并在 UI 显示；所有清理失败不改变用户表并保持旧概览（失败后重新 load 或保留旧值并提示）。
- Host 集成测试：写入 chapter/article 等缓存条目后统计总数/字节/分 kind 精确；仅清 chapter 不影响 article；清空后用户表计数不变；恢复后清缓存失败提示（可用注入失败 Store 测试）；空缓存全量清理成功。

**UI**
- `MaintenancePage.slint` 顶部/中间增加「缓存概览」卡片：总条目/总占用/按 kind 列表（每行 kind 名称、条目数、字节格式化、对应「清理」按钮）+「清理全部缓存」按钮（危险确认复用 `ConfirmDialog`）；刷新按钮；
- 保留既有章节缓存清理入口避免回退（或统一由新按 kind 清理替代并文案说明）；720×520 `ScrollView` 可滚到全部按钮；
- Binder `bindings/maintenance.rs` 增加投影/回调（清理确认用 `PendingConfirm::ClearCache` 扩展），保持 `app.slint` 行数不增长：缓存区块直接放 `MaintenancePage` 内的 props/callbacks，根仅转发必要回调；若根行数将超 819，先把维护页回调从根壳移到页面组件外部或缩并旧属性，完成 `R2-02` 本页部分。
- 验收：页面显示与数据库/Blob 实际一致；按 kind 清理无误差；失败显示可读错误；恢复后清理失败有提示；用户数据不变。

---

## 4. VS-19 应用外观基础设置（P1）

### 4.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-19`：主题模式（跟随系统/浅色/深色）、全局字体缩放、封面显示开关、网格/列表密度；持久化 `app_settings` 独立命名空间；与阅读页主题/字号互不覆盖；不做主题包/高级定制。
- `XY-SPEC-006 §2/§7`：`app_settings(key,value_json,updated_at)` 与备份包含 `app_settings`；`XY-ARCH-011 §7` 配置兼容与非法值拒绝。
- `XY-ARCH-008 §3/§5`：UI 只消费 Feature 状态；Theme token 统一，不在页面硬编码颜色（`ui_gate.py` 检查）。
- `XY-DESIGN-005 §1/§2`：浅/深/跟随系统下的断点布局不变，仅颜色 token 切换；`XY-SPEC-004` 设置页可读可操作。

**间接约束**：`XY-DESIGN-006 §1` 阅读主题独立（阅读页主题仍由 `ReaderSettings` 控制）；`XY-ENG-002` 门禁。

### 4.2 现状与缺口

- `app_settings` 现有 Key 为 `reader_settings`（阅读设置 JSON）；`ReaderSettingsStore` 提供通用 `get_setting/set_setting`，但无外观模型/Feature/UI；Theme 目前是静态全局 token，无浅/深切换；封面/密度未持久化。

### 4.3 具体实现方案

**Core**
1. 模型 `AppearanceSettings { theme_mode: ThemeMode, font_scale: FontScale, show_covers: bool, shelf_density: ShelfDensity }`：
   - `ThemeMode { System, Light, Dark }`；
   - `FontScale` 采用离散合法档位（如 `Small=0.9, Normal=1.0, Large=1.15, ExtraLarge=1.3`，避免任意浮点非法值）；
   - `ShelfDensity { Comfortable, Compact }`。
2. 端口 `AppearanceSettingsRepository`（或复用 `SettingsRepository` 新增 `load_appearance/save_appearance`；建议独立 `AppearanceRepository` 避免污染阅读设置端口）——存 `app_settings` key `appearance_settings`，JSON 带版本字段 `version: 1`。
3. 用例 `LoadAppearanceSettings`、`SaveAppearanceSettings`：校验合法档位/版本；未知/损坏 JSON 回退默认并返回可读提示或错误（不静默覆盖用户设置，首次默认系统/1.0/显示封面/舒适）。

**Data/Platform**
- `DefaultAppearanceRepository` 使用 `ReaderSettingsStore` 或新增 `AppearanceSettingsStore`（底层同 `app_settings` 表）；读写 key `appearance_settings`，与 `reader_settings` 完全隔离；备份 `DATASETS` 已整表导出 `app_settings`，无需改白名单；恢复后 Host 刷新外观并投影。
- 测试：读写往返、损坏 JSON 回退、与 reader_settings 互不覆盖、备份恢复包含。

**Feature/Host**
- `feature/src/settings` 增加 `AppearanceFeature`（或扩展 `ReaderSettingsFeature` 的独立子状态，建议独立以隔离语义）：`load/save/update`；`Host` 加 `appearance()`/`appearance_mut()`；启动时加载并在 `refresh_after_restore` 后刷新投影。
- 不把外观并入 `ReaderSettings`，阅读主题/字号仍走原设置。

**UI**
- 设置与维护页新增「应用外观」区块：主题模式三选一（跟随系统/浅色/深色）、字体缩放四档/加减、封面显示开关、书架密度（宽松/紧凑）；保存即时生效（写 Feature 后投影），非法状态不可选。
- Theme 改造：`ui/theme.slint` 的全局静态色改为可切换两套 token（light/dark），`app.slint` 根根据 `appearance.theme-mode` + 系统检测（Slint `Palette` 或平台回调，未接入前跟随系统按浅色并明确说明）写 `theme-dark`；各页面使用 Theme token 自动生效；`ui_gate.py` 继续禁止页面 `#F7F4EE` 等硬编码。
- 书架封面/密度：`ShelfBookItem` 增加 `cover-url`/`cover-visible`/`density`（或页面属性传入），`BookshelfPage` 控制封面占位（无真实封面 URL 时显示纸墨书名头，不伪造图片）；密度切换影响卡片高度/列数。全局字体缩放通过根字号 token 缩放（`Theme.font-body` 等按 root 缩放，注意避免覆盖阅读页字号——阅读页未开启自定义字号时由阅读设置单独控制，外观缩放只作用于应用壳页面，两者语义在实现记录明确）。
- 验收：修改即时生效并跨重启；与阅读主题/字号同时修改互不覆盖；非法值不可写入；备份恢复后外观保持；720/920/1280 无溢出。

---

## 5. VS-20 首页补缺（P1）

### 5.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-20`：今日目标（时长/字数，`app_settings` + `reading_daily_stats`，不新增表）；14-1 刷新失败保旧推荐与选中源；14-3 推荐源筛选用稳定 `source_key`；14-4 打开阅读失败提示且不进阅读页；07-3 最近阅读先去已删书再截断上限。
- `XY-DESIGN-004 v1.2 §5`：首页定位（最近阅读/统计/推荐入口），不承担模块管理/自定义集合。
- `XY-SPEC-004 v0.1`：P4 首页验收（概览/最近/推荐/记录；空/错可区分；返回/续读正确）。
- `XY-SPEC-006`：`reading_daily_stats` 主键 `(device_id, book_key, stat_date)`；`XY-ARCH-011 §4`：统计读模型不得写坏权威会话。

**间接约束**：`XY-SPEC-007` 统计域；`XY-DESIGN-006` 只负责点书后的阅读页；`XY-ARCH-010` 推荐源经发现端口（当前 Fixture）。

### 5.2 现状与缺口

- `HomeFeature::refresh` 在 `search.execute` 失败时清空 `all_recommendations/sources/recommendations`（14-1）；按 `source_name` 去重/过滤，同名源合并（14-3）；无目标设置与今日进度；`LoadReadingHome` 先 `list_book_totals(limit)` 再过滤已删书，导致上限内少书（07-3）；打开阅读失败路径在 Binder 需核对不跳转（14-4 已有部分但需测试锁定）。

### 5.3 具体实现方案

**Core**
1. `ReadingGoal { daily_minutes: Option<i64>, daily_words: Option<i64> }`（至少一项 >0，范围校验如 1..=1440 分钟、1..=1_000_000 字；0/空表示未设目标，不伪造进度）。持久化 `app_settings` key `reading_goal`，独立于阅读/外观设置；端口 `ReadingGoalRepository` 或用例 `LoadReadingGoal`/`SaveReadingGoal`。
2. `ReadingSessionRepository` 增 `load_daily_totals(device_id, at_ms) -> Result<DailyReadingTotals, ReadingError>`：
   - `DailyReadingTotals { stat_date, read_ms, read_words, book_count? }` 按 `reading_daily_stats` 聚合 `WHERE device_id=? AND stat_date = date(?/1000,'unixepoch')`；沿用现有 UTC date 口径（与写入一致），日期边界以 `at_ms` 为准，不新建表。
3. `ReadingHomeView` 增加 `daily: DailyReadingTotals`、`goal: ReadingGoal`（可选字段），`LoadReadingHome` 同时读取；`RecentReading` 修复 07-3：先按 `last_read_at` 读取所有 totals（或循环分页），过滤 `books.get_book(book_id)` 存在后再截断 `recent_limit`，确保达到上限时不被已删书挤占。
4. 修复 14-3：`BookSearchResult` / `FixtureBookDiscovery` 增加稳定 `source_key: String`（`FixtureBookDiscovery` 的 `source_key` 当前已有但搜索结果未带），与 `source_name` 分离；`HomeFeature` 用 `source_key` 作为分组键，展示名仍 `source_name`；同名源独立筛选。
5. 修复 14-1：`HomeFeature` 保存 `last_success_recommendations`/`last_success_sources`；刷新失败只写 `error` 和状态，不替换旧推荐/旧源/旧 active_source；首次加载失败才为空。
6. 修复 14-4：在 Binder 的首页打开阅读路径先调用 `open_reading`/`ReaderOpenTarget::Resume/Anchor` 成功后再 push `Route::Reader`；失败写 `home_error` 且停留首页（`open_reading` 已保证 Ready 才切路由，补 UI/单测锁定）。

**Data/Platform**
- `reading_session_store.rs` 新增 `load_daily_totals` SQL 聚合；`reading_session_repository.rs` 适配；`reading_goal` 用 `ReaderSettingsStore` 读写 `app_settings` 或独立 `ReadingGoalRepository`（底层 key `reading_goal`，版本字段）；复用备份整表 `app_settings`；无新表/迁移。

**Feature/Host/UI**
- `HomeFeature` 构造注入 goal repo 与 `LoadReadingHome`；`HomeState` 增加 `daily_read_ms/daily_read_words/goal_*`、`today_label`、`goal_progress_text`；`save_reading_goal(minutes, words)` 校验并刷新。
- `HomePage.slint` 新增「今日阅读目标」卡片（进度条/时长与字数、设置按钮打开目标表单：分钟/字数输入+保存/清除）；刷新失败条显示错误但保留旧推荐列表；推荐源按钮显示「全部/源名」，按稳定 key 过滤；最近阅读空态。`bindings/home.rs` 投影新字段与回调，错误写 `home_error` 不覆盖旧推荐。
- 验收：设置目标后今日进度与实际会话一致（Host 测试用固定 `at_ms` 跨日期验证）；刷新失败保旧（注入失败 `BookDiscoveryPort`/特征测试）；同名源筛选独立（两个 `source_key` 同名夹具）；打开失败不进入 Reader（Binder/Host 测试）；已删书占满上限后最近阅读仍达到 limit；重启保留目标与外观无冲突。

---

## 6. VS-21 词典查词应用（P1）

### 6.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-21`：先定选词入口（设计评审后再实现，本轮方案给评审候选）；按启用词典规则顺序匹配；无命中/规则失败可读；词典规则 CRUD 复用 VS-09，不重复造管理页；不做在线词典/AI/划词翻译朗读/规则编辑器增强；Core 定义查词端口/用例；Data 读取 `dict_rules` 执行匹配；Feature `reader` 或独立 `dictionary` 只持展示状态；无新表。
- `XY-SPEC-004 v0.1`：S4 纸墨阅读页交互（不破坏翻页/选中/目录/菜单）；横切验收（空/错区分、键盘可达、不影响进度/书签/缓存）。
- `XY-DESIGN-006 §1/§2/§4.7/§7`：阅读页面板层级与 OverlayStack 优先级；词典弹层作为阅读浮层登记，Esc 按关闭顺序；后端未接入时缺口提示。
- `XY-ARCH-010 v1.0 §4`：`dict_rules` 的 `url_rule/show_rule` 由规则执行器解释；当前无真实网络/JS 执行器时经端口返回结构化缺口错误，不假造释义。
- `XY-SPEC-006 §2`：`dict_rules(id,name,url_rule,show_rule,is_enabled,sort_order)` 既有表；无新表。
- `XY-ARCH-008 §4.7/§5`：Reader 浮层归 `OverlayStack`，新增 `Overlay::ReaderDictionary` 在「其他阅读浮层」层级；关闭/离开阅读清空。

**间接约束**：`XY-DESIGN-004 §6` 跨页面主路径（阅读辅助不独立形成阅读闭环）；`XY-ARCH-011` 取消/错误模型（查词超时不得阻塞翻页）。

### 6.2 现状与缺口

- `RuleRepository::list_rules(RuleKind::Dict)` 与 `DictRule { id,name,url_rule,show_rule,is_enabled,sort_order }` 已存在；规则中心可 CRUD；无查词端口/用例/Feature/UI；阅读页无长按选词（Slint `Text` 默认不支持文本选择，需自绘选区或提供「查词」入口方案）。

### 6.3 具体实现方案

**选词入口方案（实施前需评审确认，二选一，推荐 A）**
- **方案 A（推荐，风险低）**：阅读页底部工具条/三点菜单增加「查词」按钮，打开独立查词浮层，含输入框（可粘贴/输入词条）+ 最近查询；后续再叠加长按选区。满足 VS-21「选词→查词」最小闭环且不依赖 Slint 文本选择能力；规范若要求“长按选词”必须先评审更新 `XY-DESIGN-006`，本轮不擅自改规范。
- **方案 B**：在正文 `Text` 上自绘按字符命中选区（`TouchArea` 长按/拖动定位字符偏移并高亮），实现成本高、需验证分页/重排/不同字体命中的稳定性；若评审选择 B，先在原型确认选区与命中精度后再接查词。
- 推荐先按 A 落地查词端口/浮层/规则执行，B 的选区交互作为后续增强；将评审结论写入 `XY-DESIGN-006 §7` 与实现记录。

**Core（`crates/xy-reader-core/src/dictionary/` 或 `reader/` 子域）**
1. 模型：`DictionaryQuery { key: String }`（trim、空串 `InvalidInput`）；`DictionaryMatch { rule_id, rule_name, title, definition, source: String }`；`DictionaryLookupResult { query, matches: Vec<DictionaryMatch> }`；错误区分：`NoMatch`（无启用规则命中，0 结果）与 `RuleFailed`（规则执行器不可用/超时/解析失败）。
2. 端口 `DictionaryLookupPort: Send + Sync { fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError> }`；用例 `LookupDictionary` 负责校验 query 与错误归类，不直接访问 `dict_rules` 表（Data 负责读取规则顺序）。
3. 规则顺序：Data 读取 `RuleRepository::list_rules(RuleKind::Dict)` 过滤 `is_enabled`，按 `sort_order ASC, name ASC` 依次尝试；命中第一条返回（或返回所有命中但明确顺序；规范要求按启用顺序命中，优先首条命中并保留规则名）。
4. 无新表；复用 `dict_rules`。

**Data（`crates/xy-reader-data/src/dictionary/`）**
1. `DefaultDictionaryLookup` 注入 `Arc<dyn RuleRepository>` + 可选的规则执行端口（当前无网络/JS 执行器时使用 `FixtureDictionaryExecutor`）。
2. `FixtureDictionaryExecutor`：内置最小示例词典（用于 UI/集成测试，能命中「星阅」「剑」等示例词）；`url_rule` 为空或未接入执行器时返回结构化 `RuleFailed("词典规则执行器尚未接入网络/规则引擎")`，不返回假释义；若没有任何启用规则，返回空 `matches`（Feature 判为无命中）。
3. 测试：启用顺序（sort_order 小的优先、禁用跳过）、首条命中短路、空 query 拒绝、无规则空结果、执行器失败 `RuleFailed` 与无命中区分、规则 CRUD 后结果更新。

**Feature/Host/UI**
- 独立 `DictionaryFeature`（`feature/src/dictionary/`）持 `query/result/status/message`，命令 `lookup(key)`、`clear()`；Host 增加 `dictionary()`/`dictionary_mut()`，注入 Data lookup。
- 阅读页：`Overlay::ReaderDictionary`（优先级放在 `ReaderMoreMenu` 前、`ReaderToc` 前，与确认框/缓存/设置等规范顺序一致，具体插入到 `XY-DESIGN-006 §4.7` 的“其他阅读浮层”层）；`ReaderPage.slint` 增加「查词」入口（方案 A 按钮/菜单项）+ 底部弹层（输入框/查词按钮/结果列表/无命中/错误提示/关闭）；`bindings/reader.rs` 安装查词回调并投影；打开浮层不暂停阅读/不改变页码，Esc 关闭只关查词，`leave_reader_session`/`sync_reader_overlays` 清理。
- 键盘可达：输入框 Enter 提交，结果项可 Tab/Enter/读屏标签；闭包不持有窗口强引用；`app.slint` 不新增属性（复用页面 props/callbacks，若必须根转发先完成阅读页组件化以维持行数门禁）。
- 验收：选中/输入词条触发查词；按启用顺序命中；无命中显示“未找到释义”与规则失败显示可读错误；词典开关/规则编辑后下次查词生效；阅读进度、书签、缓存不变；Esc/Alt+Left 顺序正确。

---

## 7. 数据表与迁移总表

| 切片 | 新增表 | 复用/变更 | 备份 |
|---|---|---|---|
| VS-16 | 无 | `book_sources`（读写已有字段与 `manual_order`）、`content_cache_entries`（`kind=explore`） | 书源/分组随现有备份；缓存不进备份 |
| VS-17 | 无 | `book_groups`、`book_group_members`、`books.manual_order` | 已在 `DATASETS` |
| VS-18 | 无 | `content_cache_entries` + Blob 目录；新增 Store 查询方法 | 缓存不备份 |
| VS-19 | 无 | `app_settings` key `appearance_settings` | `app_settings` 整表已备份 |
| VS-20 | 无 | `app_settings` key `reading_goal`；`reading_daily_stats` 只读聚合 | 目标在 `app_settings`；日统计由会话重建 |
| VS-21 | 无 | `dict_rules`（只读执行） | `dict_rules` 已备份 |

---

## 8. 统一测试与文档交付清单

每个 VS 完成后必须产出并同步：

1. `XY-IMPL-021`（VS-16）～`XY-IMPL-026`（VS-21）实现记录：改动文件、接口新增、测试命令/数量、界面实测截图（Xvfb，720×520 / 960×700 / 1280×800）、已知边界与不做项。
2. 更新 `XY-SPEC-003` 新增的 Core 端口/数据结构；更新 `XY-ARCH-008 §11.1` 的新增 Route；更新 `XY-PLAN-006 §3` 状态为完成；`XY-IMPL-020` 记录 `app.slint` 行数变化；`00-项目文档总索引.md` 升版并登记 `XY-IMPL-02x`；`README.md` 状态与测试数字同步。
3. 门禁：`tools/ui_gate.py` 必须 0 errors；新增端口必须通过 `XY-ENG-002` 依赖方向人工核对（Core 不依赖 Data/Platform/UI）。
4. 每个切片的“不做”项不得提前实现；“依赖真实网络/JS 执行器”的能力用 `Fixture*`/结构化缺口错误接入，在实现记录登记后续接入点。

---

## 9. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-25 | v1.0 | 首次成文：定义 VS-16～VS-21 的直接/间接约束、现状缺口、Core/Data/Feature/Host/UI 分层实现方案、无新表口径、测试验收与文档同步清单 |
