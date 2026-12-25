# XY-PLAN-007：后续切片（VS-16～VS-21）约束与实施方案 v1.2

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | `XY-PLAN-007` · v1.2 |
| 日期 / 状态 | 2026-12-25 · 生效；已在 v1.1 基础上完成二次复核（修正端口/字段、设计约束与上位文档冲突） |
| 适用范围 | 新基线 `crates/xy-reader-*` + `apps/reader-slice` 的 VS-16～VS-21 |
| 上位计划 | `XY-PLAN-006 v1.1`（范围、优先级、主路径与切片边界） |
| 前置状态 | `XY-AUDIT-002` 的 `W1-R` 已完成（`XY-IMPL-020 §12`）；`R2-02` 根壳页面模型分组、订阅源图标卡片网格按本方案处理 |
| 配套依据 | `XY-ARCH-005/007/008/009/010/011 v1.x`、`XY-SPEC-003 v1.4`、`XY-SPEC-004 v0.1`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-004 v1.2`、`XY-DESIGN-005/006 v1.0`、`XY-ENG-001/002 v1.0` |

---

## 0. 口径说明

### 0.1 直接约束与间接约束

- **直接约束**：切片设计、代码落位与验收必须逐条满足的条款；冲突时以更具体/更上位者为准，并在实现记录说明。每个切片实施前按本表阅读对应章节，验收时逐项勾对。
- **间接约束**：提供总体架构原则、历史结论、背景与参考，不单独产生本切片新增验收项，但不得违反。
- **公共直接约束**（所有切片默认适用，下文各切片只列增量）：

| 文档 | 精确条款与直接约束内容 |
|---|---|
| `XY-PLAN-006 v1.1 §4/§5/§6` | 切片范围、不做事项、分层边界、验收与“每切片先设计→实现→测试→实现记录→同步索引”流程 |
| `XY-ARCH-005 v1.2 §2/§3/§4.2/§5/§6` | Feature/Core/Data 职责边界、各 Feature 允许依赖、端口与数据归属；Core 不依赖 Data/Platform，Feature 只依赖 Core，UI 只经 Host |
| `XY-ARCH-007 v1.2 §2.1/§2.2/§2.4/§2.6` | 一个主模型一个文件、一个端口 trait 一个文件、一个 UseCase 一个文件；`mod.rs` 只声明与重导出；不得新增 `models.rs`/`ports.rs`/`usecases.rs` 聚合文件 |
| `XY-ARCH-008 v1.0 §3/§4.1–§4.4/§5/§6/§11.1` | 页面/状态建模、顶层导航 5 项顺序（书架/发现/订阅/首页/我的）、Route 与 `page_id` 登记、Binder 投影、断点与浮层/Root 约束；新增 Route 同步 §11.1 |
| `XY-ARCH-011 v1.0 §3.2/§4/§5/§6` | 结构化错误、状态与一致性、失败不假成功、空/错可区分；禁止静默吞错 |
| `XY-SPEC-003 v1.4 §2.12/§2.13/§4/§7` | §2.12 新基线端口/用例契约、§2.13 新基线 UI 契约；新增端口/命令/Route 描述必须登记，不把 Feature/Platform 类型穿透 Core/UI |
| `XY-SPEC-004 v0.1 §1–§5` | 页面/浮层验收项与横切验收（加载/空/错可区分、无死入口、键盘可达、窄屏不溢出）；本方案显式标注未覆盖项，不宣称页面全量通过 |
| `XY-DESIGN-004 v1.2 §1.2/§2.2/§2.3/§4.2/§5.2/§5.3/§7.4` | 书架/发现/设置/首页主路径边界与导流归属；P1/P2 分层 |
| `XY-DESIGN-005 v1.0 §1/§2/§3` | 720×520 起断点、Rail/侧栏/窄屏单栏、桌面键鼠与焦点可达 |
| `XY-ENG-001 v1.0` | 命名、目录、类型、错误与反模式清单 |
| `XY-ENG-002 v1.0 §2–§5` | 分层依赖矩阵、代码纯度、Slint 边界、`tools/ui_gate.py` 门禁 |
| `XY-IMPL-020 §12` / `XY-AUDIT-002 §4.3/§8` | 已整改 UI 基线：路由投影、OverlayStack、`app.slint` 819 行冻结只降不升、`let _ =` 清零；`R2-02` 为后续页面新增根属性的前置项 |

- **公共间接约束**：`星阅跨平台阅读器-项目设计文档 v2.2`、`XY-OVERVIEW-001 v1.7`；`XY-ARCH-001/002/003/004/006`；`XY-SPEC-001/002/005`（`XY-SPEC-005` XY-IR 仅作方向参考，不影响 VS-21 现状验收）；`XY-ADR-0001/0002/0005/0006/0008/0009/0010/0011`；`XY-IMPL-001`～`XY-IMPL-020`、`XY-AUDIT-001`；`XY-DESIGN-003 v0.4`（仅页面编号参考）；`XY-PLAN-005` 与旧 `apps/android`（仅行为参考）。

### 0.3 上位文档已核实的滞后条款（按本方案修正口径执行，切片实现记录须同步）

二次复核核对源码与现行设计文档后，确认 `XY-ARCH-005 v1.2` 有 3 处仍保留旧边界表述，与本方案采用的 `XY-PLAN-006 v1.1` 范围及 `XY-DESIGN-004 v1.2 §1.2/§2.2/§5.2` 的 P1 裁决冲突。按“上位新裁决 + 本方案”执行，实施对应切片时同步修订 `XY-ARCH-005`（升版并在实现记录登记）：

| 条款 | 现文（滞后） | 实际应执行口径 |
|---|---|---|
| `XY-ARCH-005 v1.2 §2.1` | 书架“不包含：…拖拽排序…” | `XY-DESIGN-004 v1.2 §1.2`、`XY-ARCH-005 §8.1/§8.3` 与 `XY-PLAN-006` 已裁定拖拽排序为 P1/VS-17；VS-17 应执行并同步 §2.1（移出“不包含”，补入负责项） |
| `XY-ARCH-005 v1.2 §2.2` | 发现“不包含：源置顶/删除/登录…” | `XY-PLAN-006` VS-16 范围第 6 项与 `XY-ARCH-005 §8.3` 已把“源置顶与基础信息编辑”纳入 VS-16；仅源删除/禁用/登录留在书源管理；同步 §2.2 |
| `XY-ARCH-005 v1.2 §3` | `feature/bookshelf` 允许依赖缺 `ReadingProgressRepository`；`feature/home` 允许依赖缺 `ReadingSessionRepository/SettingsRepository/BookDiscoveryPort`；`feature/settings` 缺 `SystemThemeSource` | 分别与 §2.1/§2.7 的“对外依赖”对齐；VS-17/VS-19/VS-20 开工前同步 §3 依赖表（与对应端口登记同提交） |

### 0.2 实施总规则

1. **单切片闭环**：一次只推进一个 VS；完成 Core/Data/Feature/Host/UI/测试/实现记录/索引同步后才进入下一 VS。
2. **无新权威表**：VS-16～VS-21 不新增权威业务表。VS-16 按 `XY-SPEC-006 §2.6` / `XY-SPEC-007 §4.3` 补建**非权威派生表** `cache_entries`（迁移 `0010`）；`content_cache_entries` 供 VS-18 使用；设置/目标写入 `app_settings` 点分 key；阅读统计由会话重建，不新建表。
3. **失败不破坏旧状态**：刷新/加载/清理失败保留旧快照并显示可读错误；加载中/空/失败分离；无结果与执行错误分离。
4. **不伪造后端**：未接入真实网络/JS 源或规则执行器时，用明确端口适配器/结构化缺口错误；示例数据只用于夹具与开发验收，不冒充真实释义。
5. **根壳只降不升**：`app.slint` 行数不得超过 819（只降不升）。VS-16 新增页面须同时完成本页相关 `R2-02` 拆分；VS-17 新增 `BookGroupsPage`/选择模式属性前必须先完成 `R2-02` 根壳页面模型分组，否则不得继续加根属性/回调。
6. **每切片必跑**：根与切片 `cargo fmt --check`、`cargo test --workspace`、新基线 5 crate 测试、`apps/reader-slice cargo check/test/build`、`python3 tools/ui_gate.py`，并写 `XY-IMPL-021`～`XY-IMPL-026` 对应实现记录。

---

## 1. VS-16 发现页（P0）

### 1.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-16`：范围 1–6、不做项、分层边界（新增 `feature/explore`；Core 端口 `ExploreRepository`；派生缓存走 `cache_entries`；不新增权威表）。
- `XY-DESIGN-004 v1.2 §2.2/§2.3`：发现为导流页；源入口分组筛选、分类入口、书单→详情、发现搜索、刷新/置顶/编辑；不独立形成阅读闭环。
- `XY-SPEC-004 v0.1 P2/S2/§5`：P2 仅覆盖本切片范围（**不做**右上 M3 8 项筛选与当前筛选副标题，不宣称 P2 全量通过）；S2 分类书单（列表/简介两行/到底/分页重试/返回保留状态）；P2 空态（未导入发现源「去管理书源」）、错误态、返回保留展开/筛选。
- `XY-DESIGN-005 §1–§3`（尤其 §2.1/§2.3）：Rail/窄屏布局、720×520 无横向溢出、键盘焦点可达；Expanded+ 的 P2 发现必须为“来源栏 + 分类内容”双栏，Compact/Medium 单栏。
- `XY-ARCH-008 §3/§4.2/§4.3/§4.4/§5/§6/§11.1`：新增 `Route::Discover`（append code 13，`page_id = P2`）与 `Route::ExploreBooks`（append code 14，`page_id = S2`）；**顶层导航 5 项中 destination code 1（第二项，书架之后）由「搜索（临时替代）」替换为「发现」**；`Route::Search` 归入 Discover 目的地；`DetailOrigin` 增加 `Discover`；`SavedNavigation`/`restore.rs` 同步扩展。
- `XY-ARCH-010 v1.0 §3/§4.1/§5.1/§7`：发现源/分类/书单经源能力与夹具端口提供；派生结果只进缓存表；失败/超时/缺口结构化。
- `XY-SPEC-006 §2.6` / `XY-SPEC-007 §4.3/§4.6/§7`：`cache_entries(key, value, expires_at, created_at, last_accessed_at)` 为 Explore 缓存归属；`content_cache_entries` 只容纳 `chapter/image/audio/video/article`，不得用作 Explore 缓存。

**间接约束**：`XY-ARCH-009`（网络/超时能力边界，夹具不触网）、`XY-ARCH-011 §4`（缓存一致性）、`XY-DESIGN-006`（阅读页仅作后续跳转目标，不改阅读页）。

### 1.2 现状与缺口

- `BookSource` 已有 `is_enabled/is_explore_enabled/explore_url/rule_explore_json/manual_order/group_names`；`BookSourceRepository`（`crates/xy-reader-core/src/source/ports/book_source_repository.rs`）现有 `list_sources/get_source/upsert_import_draft/update_source`，`UpdateBookSource` 更新 name/source_url/comment/is_enabled/is_explore_enabled/分组及 `updated_at`，不更新 `manual_order`；`SourceStore`（`crates/xy-reader-data/src/source/source/source_store.rs`）与 `BookSourceRepository` 尚无 `set_manual_order`。Legado 导入把 `customOrder` 写入 `manual_order`（可能为负数），不能以简单 `<0` 作为源置顶判定。
- 迁移只有 `0001`–`0009`，`0001_reader_slice_baseline.sql` 只有 `content_cache_entries`，**没有 `cache_entries` 表与 Store**；`CacheStore`/`CacheEntry` 是 Data 内部内容缓存窄端口/结构（Platform `SqliteReaderStore` 实现），不含 `source_id/article_id`，不能直接承担 Explore KV 缓存。
- 无 `explore` Core/Data/Feature/UI；`FixtureBookDiscovery` 只有搜索/详情夹具；`bootstrap.rs` 只装 `FixtureBookDiscovery`，`ensure_sample_book` 只写示例书（`source_key="sample"`），空库不预置任何 BookSource。
- 当前 `navigation.rs` 13 个 Route（code 0–12），`TopDestination` 5 项中 code 1 为 Search 临时替代；`DetailOrigin` 只有 Search/Home/Bookshelf/Other；`window-state.conf`（`shell/window.rs`）与 `restore.rs` 已存在。

### 1.3 具体实现方案

**Core（`crates/xy-reader-core/src/explore/`，严格按 `XY-ARCH-007` 一文件一模型/端口/用例）**
1. 复用 `XY-ARCH-005 §4.1` 已定义的名称：
   - `explore_entry.rs`：`ExploreEntry { source_id, name, source_type, source_url, explore_url, group_names, is_pinned, is_enabled, is_explore_enabled }`（源入口）；
   - `explore_category.rs`：`ExploreCategory { source_id, category_key, title, order }`；
   - `explore_book.rs`：`ExploreBook { detail_key, source_key, name, author, source_name, book_type, cover_url, intro }`；
   - `explore_book_page.rs`：`ExploreBookPage { items: Vec<ExploreBook>, page: u32, page_size: u32, has_more: bool }`。
2. `ports/explore_repository.rs`：`ExploreRepository: Send + Sync`：
   - `list_entries(&self) -> Result<Vec<ExploreEntry>, ReadingError>`（只返回 `is_enabled && is_explore_enabled`，按 `manual_order ASC, updated_at DESC, name ASC`）；
   - `load_categories(&self, source_id: &str, force_refresh: bool) -> Result<Vec<ExploreCategory>, ReadingError>`；
   - `load_books(&self, source_id: &str, category_key: &str, page: u32, page_size: u32, force_refresh: bool) -> Result<ExploreBookPage, ReadingError>`。
3. 用例（每个一文件）：`load_explore_entries.rs`、`load_explore_categories.rs`、`load_explore_books.rs`、`set_explore_source_pinned.rs`、`update_explore_source.rs`。
   - `UpdateExploreSource { source_id, name, comment, group_names, is_explore_enabled }`：先读取原 `BookSource`，构造 `BookSourceEdit` 保持 `source_url/is_enabled` 不变，复用 `UpdateBookSource` 的校验与仓储写入；`source_url/is_enabled` 不暴露给发现页编辑（删除/禁用/登录仍归书源管理）。
   - `SetExploreSourcePinned`：调用 `BookSourceRepository::set_manual_order(source_id, new_order)`；约定常量 `SOURCE_PIN_BASE = -1_000_000_000_000`，**默认 `manual_order = 0`；置顶判定 `manual_order <= SOURCE_PIN_BASE`（避开 Legado `customOrder` 的普通负数）；新置顶 = `min(SOURCE_PIN_BASE, 当前所有源 manual_order 最小值) - 1`（后置顶排更前，源列表按 `manual_order ASC`）；取消置顶 = 0；只更新 `manual_order`，不改 `updated_at`**；未知 id 返回 `InvalidInput`；取消置顶不恢复原 `customOrder`，在文档与测试中锁定该口径。
   - 在 `source` 域的 `BookSourceRepository`（已有 `get_source`，无需新增 `get_book_source`）与 Data 窄端口 `SourceStore` 新增 `set_manual_order(&self, source_id: &str, manual_order: i64) -> Result<bool, DataError>`（`BookSourceRepository` 对应方法返回 `ReadingError`）；`DefaultSourceRepository` 与 Platform `SqliteReaderStore`（`database/stores/source_store.rs`）实现 SQL 只更新 `book_sources.manual_order`（不改 `updated_at`），同步 `XY-SPEC-003 §2.12` 与 `XY-ARCH-005 §4.2`。

**Platform/Data**
1. 新迁移 `0010_create_cache_entries.sql`（`key TEXT PK, value TEXT, expires_at INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL, last_accessed_at INTEGER NOT NULL`，按 `XY-SPEC-006 §2.6`/`XY-SPEC-007 §4.3`），注册 `migrations/mod.rs`；`cache_entries` 属非权威缓存，不进备份 `DATASETS`。新增 Data 内部窄端口 `ExploreCacheStore`（`crates/xy-reader-data/src/explore/explore_cache_store.rs`：`get/put/touch/delete`，只面向 `cache_entries`），由 Platform `SqliteReaderStore` 在 `database/stores/explore_cache_store.rs` 实现；同步登记 `XY-ARCH-005 §4.2` 的 Data 内部 Store 清单（不另设 `CacheEntriesRepository`/`CacheEntriesStore`）。
2. Data 内部定义 `ExploreSourcePort`（`data/src/explore/explore_source_port.rs`）：`fetch_categories(&BookSource)`、`fetch_books(&BookSource, category_key, page, page_size)`。`FixtureExploreSource`（测试/开发夹具）按 `BookSource.explore_url` 以 `fixture://` 开头识别，提供 2–3 个分类与**多页**书单（至少 3 本，支持 `page_size=2` 切页），书单条目映射 `FixtureBookDiscovery` 的 `detail_key` 与 `source_key`；无 `explore_url` 返回 `ContentUnavailable("该源未配置发现入口")`，非夹具 scheme 返回 `ContentUnavailable("发现源适配器尚未接入")`，不假造数据。
3. `DefaultExploreRepository`（Data 实现 `ExploreRepository`）：注入 `Arc<dyn SourceStore>`、`Arc<dyn ExploreSourcePort>`、`Arc<dyn ExploreCacheStore>`、`Arc<dyn Clock>`。
   - `list_entries` 读取书源，过滤 `is_enabled && is_explore_enabled`，映射 `is_pinned = manual_order <= SOURCE_PIN_BASE`。
   - 缓存 key：`explore:categories:<source_id>`、`explore:books:<source_id>:<category_key>:<page>:<page_size>`；`value` 为 JSON；TTL 用 Data 常量 `EXPLORE_CACHE_TTL_MS`（过期视为未命中，测试用固定 `Clock` 控制）；`force_refresh` 跳过读；刷新失败时**保留旧条目**并返回可读错误；命中时更新 `last_accessed_at`。
   - 不新增权威表，不写 `content_cache_entries`。

**Host 装配**
- `bootstrap.rs` 构造 `Arc<dyn ExploreRepository>`（`DefaultExploreRepository` + `FixtureExploreSource`）注入 `ExploreFeature`；`ReaderSliceHost` 增 `explore()`/`explore_mut()`。
- 空库仍应正确显示发现空态；为 UI 验收提供开发夹具：Host 首次初始化空库时可通过 `ensure_sample_source`（以 `app_settings` 标记 `bootstrap.sample_source_seeded` 一次性写入 `星阅示例源`：`source_url="fixture://xingyue"`、`explore_url="fixture://xingyue"`、`is_enabled=1`、`is_explore_enabled=1`、`group_names=["示例"]`）；用户删除后不得在下次启动重新写回；测试直接构造多源夹具（启用+发现、启用+非发现、禁用+发现、同名不同 `source_id`）。
- 新增 `FixtureBookDiscovery` 搜索书单的 `source_key` 透传要求与 VS-20 14-3 共用（见 §5.3）。

**Feature（`feature/src/explore/`：`mod.rs`、`feature.rs`、`state.rs`）**
1. `ExploreState`：`entries`、`entries_status`、`categories_by_source`、`expanded_source_ids`、`group_filter: Option<String>`、`books_by_category`（含 `page/has_more`）、`books_status`、`selected_source_id/category_key`、`message/error`、`stale: bool`。
2. 命令：`load()`（失败保留旧快照）、`set_group_filter(Option<String>)`、`toggle_source(source_id)`（首次展开懒加载分类）、`refresh_source(source_id)`、`refresh_books()`、`load_more_books()`、`retry_books()`、`set_pinned(source_id, bool)`、`update_source(UpdateExploreSource)`、`open_search(query)`（仅交给 Host 路由导航，不直接调 Search Feature）。
3. 不变量：只展示 `is_enabled && is_explore_enabled`；任何刷新失败只更新 `error/stale`，不覆盖已有 `entries/categories/books`；分组来自可见源 `group_names` 去重排序 + 「全部」；保留展开/筛选状态跨路由返回。
4. Feature 不直接调用 `UpdateBookSource`/书源编辑内部逻辑，只调用 Core `UpdateExploreSource`/`SetExploreSourcePinned`/读端口（`XY-ARCH-005 §3` 禁止 `feature/explore` 依赖书源编辑内部逻辑）。

**UI（`apps/reader-slice`）**
1. `ui/pages/DiscoverPage.slint`：标题「发现」+ 搜索框（Enter/按钮触发 `open-explore-search(query)`，空串不跳）；分组 Chips（全部/各分组）；源手风琴卡片（名称/类型/置顶标记/编辑/置顶/展开收起）；展开区为分类 Chips；空态「还没有可用的发现源」+「管理书源」→ `open-sources`；加载/错误条与重试保留旧列表。布局按 `XY-DESIGN-005 §2.1/§2.3`：Compact/Medium 单栏手风琴；**Expanded+ 左「来源栏」（搜索/分组/源列表）+ 右「分类内容栏」**（选中源的分类 Chips/状态；未选源显示引导空态；切换源只更新右栏不压路由；点分类进入 `ExploreBooks`）；Large 可选第三栏不做；跨断点保留选中源/展开/筛选。不写 P2 M3 筛选/副标题。
2. `ui/pages/ExploreBooksPage.slint`：标题+来源名；书籍卡片（书名/作者/简介两行/来源）；加载中/空/错误重试；分页「加载更多」（`has_more`）与到底提示；点书 `open_explore_book(detail_key)`。
3. 导航：`navigation.rs` 新增 `Route::Discover`（code 13，`page_id = P2`）、`Route::ExploreBooks`（code 14，`page_id = S2`），`Route::page_id` 单测更新；`TopDestination::Search` 替换为 `TopDestination::Discover`（保持 5 项顺序：Shelf=0、Discover=1、Subscriptions=2、Home=3、Settings=4）；`active_destination` 将 `Discover/ExploreBooks/Search` 归 Discover；`DetailOrigin` 增加 `Discover` 并更新 `sync_route_projection`/`reconcile_layout_route`；`AppNavigation.slint` 第二项 label「发现」、icon「探」、`navigate(1)` → `open-discover`。
4. Binder `bindings/explore.rs`：`open_discover_view`（如有阅读会话先结束、load、投影）、`open_explore_books(source_id, category_key)`、`back_from_explore`、`apply_explore_state`、`open_search_from_discover(query)`（push Search、把 query 写入搜索窗口并启动搜索；Search 返回标签按来源显示「← 发现」）、`open_explore_book(detail_key)`（复用 Host 已有 `load_detail_key(..., DetailOrigin::Discover)`，push `BookDetail`，返回回书单/发现；不新增宽屏右栏逻辑）、`open_manage_sources`。
5. `AppState` 保存 `explore_group_filter`、`explore_expanded_ids`、`explore_selected_entry`（返回后保留）；`SavedNavigation` 增加 `explore_source_id`、`explore_category_key` 并按需扩展 `window-state.conf` 序列化；`restore.rs` 支持 code 13/14 恢复（缺字段/源不存在回落 Discover 并提示；遗留 code 逻辑不变）。
6. 源编辑：复用现有编辑表单字段（名称/备注/分组/探索开关），保存调 `update_source(UpdateExploreSource)` 后刷新 Explore 与 `sources()`；丢弃确认复用 `PendingConfirm` 并新增 `DiscardExploreSource`（`form_state.rs` 登记）。
7. 根壳：`DiscoverPage`/`ExploreBooksPage` 属性/回调并入本页相关 `R2-02` 拆分；`app.slint` 不超过 819 行（目标低于原值）。

**验收与测试**
- Core/Data：置顶/取消置顶排序与 `updated_at` 不变；未知 source/category 校验；`cache_entries` 命中/过期/强制刷新；刷新失败保留旧缓存并返回错误；夹具分页（page_size=2 两页/末页）与空 `explore_url`/未接入 adapter 的 `ContentUnavailable`。
- Feature/Host：仅 enabled+explore 源；分组过滤、懒加载、刷新失败保旧；`UpdateExploreSource` 保持 `source_url/is_enabled` 不变；示例源一次性写入且删除后不复活；空源库空态。
- UI/集成：720×520 空态/有源/展开收起/分组筛选/书单分页/详情加书架/返回保留展开筛选/搜索带 query 出结果/刷新失败保留列表/窗口恢复；960×700 与 1280×800 Expanded+ 来源栏+分类内容双栏及跨断点状态保留；`ui_gate.py` 通过；`XY-IMPL-021` 记录行数变化。
- 文档同步：`XY-SPEC-003 §2.12/§2.13`（ExploreRepository/新增端口/Route 描述）、`XY-ARCH-005 §3/§4.2`（ExploreRepository、`set_manual_order`、`feature/explore` 边界）、`XY-ARCH-008 §4.2/§4.3/§11.1`（TopDestination、Route 13/14、DetailOrigin）、`XY-SPEC-007 §7`（迁移 0010 登记）、`XY-PLAN-006` VS-16 状态。

---

## 2. VS-17 书架分组与编辑态（P1）

### 2.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-17` 第 1–6 项，以及本方案同步补充的**第 7 项**：承接 W1-R 遗留的订阅源图标卡片网格视觉收口（`XY-DESIGN-006 §7`、`XY-PLAN-006` W1-R 状态行），不改订阅业务/数据。
- `XY-SPEC-004 v0.1 P1/S10/S17/M1/M12/§5`：
  - P1：无继续阅读卡、无右下 FAB、无书架管理；分组 Tabs 下划线切换并持久化；0 本空态「去发现」；0 本 → 发现依赖 VS-16；`S10` 分组管理为独立二级页（书架 ⋮ → 分组管理 → 书架）：分组列表、新建 ≤12 字并判重、内置「全部/默认」不可删、删除当前分组回退「全部」、返回刷新 Tabs；`S17` 选择模式顶栏为「取消 / 已选 N 项 / 全选」、项有复选框、返回先退出选择、批量操作有确认与结果；`M1` 更多菜单（本切片至少承接「分组管理」「选择模式」，其余保留/后续项按页面现状不冒充全量）；`M12` 批量删除二次确认。
  - P1 其余布局设置（`M2` 5 项：视图模式/网格列数/封面比例/排序/未读角标）不在本切片范围，归 P2 后置；本切片不宣称 P1/M1/S17 全量通过。
- `XY-DESIGN-004 v1.2 §1.2`：书架主路径定位/分组/整理与拖拽排序为 P1；基础布局设置归 P2。
- `XY-DESIGN-005 §2.1/§3.1/§3.2`：桌面鼠标 hover/pressed/focus-visible、右键菜单（对齐 §3.1 书架右键项：查看详情/置顶/删除；分组移动走选择模式，不向右键菜单加未登记项）与键盘可达。
- `XY-ARCH-005 v1.2 §2.1/§3/§4.1/§4.2/§5`：`feature/bookshelf` 仅依赖 `BookRepository`/`BookGroupRepository`/`ChapterRepository` 与 Core 用例、导航；不直连 SQL/Platform；写事务在 Data/Platform。
- `XY-ARCH-007 v1.2 §2–§4`：新增用例/模型按一文件一职责落位，禁止聚合 `models.rs`/`usecases.rs`。
- `XY-ARCH-008 v1.0 §3/§4.3/§4.4/§6/§11.1`：新增 `Route::BookGroups`（建议 append code 15，`page_id = S10`），顶层导航仍归 Shelf，不新增顶层目的地；登记 §11.1、`Route::page_id` 单测与 `restore.rs`。
- `XY-ARCH-011 §4`：批量移动/批量删除/重排须单事务，失败回滚不破坏原书架。
- `XY-SPEC-006 §1.1/§2.1/§2.2/§7.3`、`XY-SPEC-007 §4.2/§6`：沿用 `book_groups`（`is_builtin/sort_order/group_code`）、`book_group_members`、`books.manual_order`；`app_settings`/备份范围不变。
- `XY-AUDIT-001 §4` 12-2/12-3：同毫秒置顶并列、取消置顶不改 `updated_at` 的测试锁定。

**间接约束**：`XY-ARCH-010` 换源复用 `BookDiscoveryPort`（不新建网络逻辑）；`XY-DESIGN-006 §7`（订阅源图标卡片网格）；`XY-ENG-002` 门禁。

### 2.2 现状与缺口

- `BookGroupRepository` 仅 `list_groups/ensure_group/assign_book/list_books_in_group`；`BookGroupStore` 同 4 方法；无改名/排序/删除/批量移动。`book_groups` 未 seed 任何内置行，UI「全部」为虚拟 Tab；「默认」口径未实现；`book_groups` 排序 `sort_order ASC, created_at ASC`，`list_books_in_group` 排序 `b.manual_order DESC, m.sort_order ASC, b.created_at ASC`。
- `BookRepository` 有单本 `set_book_manual_order`（只改 `manual_order`，不改 `updated_at`）、`delete_book`；`SetBookPinned` 置顶写 `max(now_ms, manual_order+1).max(1)`，取消写 0；`books` 排序 `manual_order DESC, updated_at DESC, name ASC`；Binder/UI 以 `manual_order > 0` 判定已置顶（12-2 同毫秒并列风险）。
- `BookshelfPage.slint` 现有 `ShelfBookItem {index,title,author,subtitle,pinned}`、`ShelfBookCard` 组件、`GroupItem {index,name}`；顶部有「书源管理/规则中心/导入 URL」临时入口与查询框/分组 Chips；无分组 CRUD、无多选、无拖拽、无 S17 顶栏、无 M1 菜单、无 `BookGroupsPage`。`BookSummary` 无 `cover_url`（VS-19 需补），无加入时间/进度字段（VS-17 书籍信息需新增读模型）。
- 源码 `app.slint` 819 行，达门禁上限；`R2-02` 根壳页面模型分组仍未拆。
- 订阅源页仍为临时列表（`XY-DESIGN-006 §7`、W1-R 遗留），未改图标卡片网格。

### 2.3 具体实现方案

**前置：R2-02 根壳拆分（VS-17 第一个提交）**
- 先验证 Slint 1.19 根导出属性/回调的分组承载方式，把当前 `app.slint` 页面属性/回调按页拆为子代理组件/host 分组，保持 Rust 只访问根导出属性；拆分后 `app.slint` 必须 ≤819（建议 ≤760）并保持 `ui_gate.py` 通过，再新增 `BookGroupsPage`/选择模式根属性；在 `XY-IMPL-022` 记录拆分前后行数与属性表。

**Core**
1. `BookGroupRepository` 扩展（`book_group_repository.rs`；写操作全部单事务）：
   - `create_group(name, now_ms) -> BookGroup`：trim 后非空、字符数 ≤12（按 Unicode 标量计）、与「全部」「默认」及现有自定义组重名拒绝；
   - `rename_group(group_id, name, now_ms) -> bool`：同校验，不可改名内置；
   - `reorder_groups(ordered_group_ids, now_ms) -> bool`：传入集合必须与当前自定义分组集合完全一致，按顺序写 `sort_order = 0..n`；
   - `delete_group(group_id) -> bool`：仅删自定义组与成员关系，不删书；不存在/内置返回 `false`/`InvalidInput`；
   - `move_books_to_group(book_ids, target_group_id: Option<&str>, now_ms) -> usize`：先删除每本旧自定义成员关系，再按目标写入（`None` 表示移入「默认」= 不保留任何自定义成员）；校验书与目标存在，任一失败整体回滚；
   - 内置「全部/默认」为虚拟只读项（不 seed DB 行）；现有 `assign_book` 供 `AddBookToShelf` 的兼容语义保持不变。
2. `BookRepository` 扩展：
   - `set_book_pinned(book_id, pinned, now_ms) -> Result<bool, ReadingError>`（Data/Platform 单事务内读取当前最大 `manual_order` 并写置顶值/取消写 0；供 `SetBookPinned` 调用，保证同事务递增、修复 12-2）；现有 `set_book_manual_order` 保留用于兼容/测试锁定，不用于置顶并发计算；
   - `set_books_manual_order(ordered_book_ids, now_ms) -> bool`（单事务；仅写 `manual_order`，不改 `updated_at`）；`delete_books(book_ids) -> usize`（单事务级联清理目录/进度/书签/分组成员，失败回滚）。
   - **置顶与拖拽排序方案（修正 v1.0 与当前 DESC 排序的冲突）**：引入常量 `PIN_BASE = 1_000_000_000_000`（大于既有毫秒时间戳量级，兼容现有已置顶数据 `manual_order >= PIN_BASE`）：
     - 置顶判定统一为 `manual_order >= PIN_BASE`（SQL 排序 `manual_order DESC, updated_at DESC, name ASC, id ASC`，增加 id 稳定兜底）；普通手动排序值在 `1..=PIN_BASE-1`；`0` 为未手动排序；
     - `SetBookPinned` 改用新端口 `set_book_pinned`：`true` 在同事务内取 `max(manual_order)` 后写 `max(PIN_BASE, max + 1)`（修复 12-2 同毫秒并列）；`false` 写 `0` 且不改 `updated_at`（12-3）；UI/Binder 的 `pinned` 判定改用 `>= PIN_BASE`；
     - 拖拽排序**仅在「全部」分组、非选择模式可用**、置顶区固定顶部不可跨区拖动：对全部非置顶书按当前显示顺序赋唯一值 `PIN_BASE - 1 - index`（`1..=PIN_BASE-1`），单事务更新；对部分分组不提供拖拽，避免局部排序污染全局顺序；
     - 取消置顶语义：写 0 后若从未发生拖拽，按 `updated_at` 回到未手动排序区原相对顺序；已发生拖拽时，0 排在手动排序值之后（按 `updated_at DESC`），不承诺恢复置顶前位置；测试锁定该口径。
3. 用例（每文件一个）：`create_book_group.rs`、`rename_book_group.rs`、`reorder_book_groups.rs`、`delete_book_group.rs`、`move_books_to_group.rs`、`batch_delete_books.rs`、`reorder_shelf_books.rs`、`unpin/reorder` 复用；书籍信息新增 `load_shelf_book_info.rs` 返回 `ShelfBookInfo { book_id, name, author, source_name, chapter_count, progress_chapter_title, progress_percent: Option<u8>, added_at }`（读 `Book` 的 `created_at`、`ReadingProgressRepository` 与目录数，不写库；无进度显示「—」，不伪造）。
4. 书架换源复用现有 `FindBookSourceCandidates` + `SwitchBookSource`；Host 提供带 `book_id` 的组合调用，不改换源算法。

**Data/Platform**
- `book_group_store.rs` 补改名/排序/删除/批量移动/删除成员事务 SQL；`book_store.rs` 补批量 `manual_order`（仅更新该列，不更新 `updated_at`）、`pin` 最大值查询与批量删除事务（级联表按现有 schema 的外键/约束处理，测试覆盖）；保持 `book_groups/book_group_members/books` 在备份 `DATASETS`；无迁移、无新表。

**Feature/Host**
- `BookshelfFeature` 状态增：`groups: Vec<BookGroupSummary>`（`全部`/`默认`/自定义 + 当前分组）、`selection_mode: bool`、`selected_book_ids: BTreeSet<String>`、`shelf_info: Option<ShelfBookInfo>`（由 Core `LoadShelfBookInfo` 用例注入，Feature 不直接拼装进度/目录数据；同步 `XY-ARCH-005 §3` 允许依赖 `ReadingProgressRepository`）、`drag_enabled`、`operations_status/error`；命令 `enter_selection/exit_selection/toggle_select/select_all/clear_selection/move_selected/delete_selected/request_delete/confirm_delete/drag_reorder(source_id, target_id)`；失败恢复旧快照并显示错误。
- `BookGroupsFeature`（或放 `feature/bookshelf` 子模块，不新增跨 Feature 依赖）管理 S10 列表与 CRUD 状态；Host 暴露命令；`BookSwitchFeature` 通过 Host 组合给书架入口传 `book_id`。
- 保留临时入口说明：P5「我的」未落地前，书源管理/规则中心入口不可删除，可收进 M1 菜单或保留顶部次级按钮。

**UI**
1. `ui/pages/BookGroupsPage.slint`（新页面）：虚拟只读「全部」「默认」+ 自定义分组列表（书目数）；新建/改名输入校验（≤12 字、空/重名内联错误）、上移/下移、删除二次确认；删除当前分组后回「全部」；返回书架刷新 Tabs。
2. `BookshelfPage.slint`：按现有 `ShelfBookCard`/`GroupItem` 改造，顶部「⋮」打开 M1 菜单（至少「分组管理」→ `open-book-groups`、「选择模式」→ enter_selection；保留已有入口）；选择模式顶栏「取消 / 已选 N 项 / 全选」，卡片出现复选框，底部「移动到分组」「删除」；返回/Esc 优先退出选择。0 本空态「去发现」→ `open-discover`（VS-16 已提供）。拖拽排序用 Pointer 事件 + 失败回滚（仅「全部」非选择态）；右键菜单仅查看详情/置顶/删除（对齐 `XY-DESIGN-005 §3.1`）；书籍信息面板展示只读 `ShelfBookInfo`。分组 Tab 下划线样式与持久化保留；不加入 M2 布局设置。
3. 订阅源图标卡片网格：`SubscriptionSourcesPage.slint` 仅视觉改造为图标卡片网格（源图标或占位首字、名称、未读数，不含网络图片伪造；按 `layout-class` 2/3 列，窄屏可滚动），状态/命令不变；`XY-IMPL-022` 与 `XY-DESIGN-006 §7` 登记闭环。

**验收与测试**
- Core/Data：分组空名/超 12 字/重名/内置名拒绝；重名校验含内置；删除当前分组不删书且回退全部；批量移动单事务（含 `None` 默认）失败回滚；批量删除级联/回滚；置顶阈值与取消不改 `updated_at`；同毫秒连续置顶顺序稳定；重启后顺序保持；`ShelfBookInfo` 字段正确；换源后进度/书签保留。
- UI/Host：S10 全流程；S17 选择/全选/返回退出/确认与结果；拖拽仅在「全部」非选择态；订阅源网格 720/960/1280 无溢出；桌面键盘焦点可达；`R2-02` 拆分记录与 `ui_gate.py` 通过。
- 文档同步：`XY-ARCH-005 §3/§4.2`（BookGroupRepository/BookRepository 扩展、`feature/bookshelf`）、`XY-SPEC-003 §2.12`（新方法/用例）、`XY-ARCH-008 §4.3/§11.1`（Route 15/`BookGroups`/`page_id=S10`）、`XY-PLAN-006 §4 VS-17`（补第 7 项订阅源网格）、`XY-DESIGN-006 §7`（标记订阅源网格已在 VS-17 收口）、`XY-AUDIT-002 §4.3/§8`（R2-02 状态）。

---

## 3. VS-18 缓存查看与维护补全（P1）

### 3.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-18`：统计（总条目/总字节/按 kind： chapter/image/audio/video/article）、维护页概览+明细+按范围/全量清理；**06-2 已由 `XY-AUDIT-001 §8`/`XY-IMPL-019` 关闭（`confirm_restore` 失败写 `backup_message` 降级提示 + `last_error`），本切片改为复核保留并补缓存维护页联动/回归测试**，不重复“修复 06-2”。
- `XY-ARCH-005 §2.6/§3/§4.2`：`feature/settings`（当前已有 `ReaderSettingsFeature` 与 `settings/maintenance.rs` `MaintenanceFeature`，E2 临时页）只依赖 Core；`CacheRepository` 为端口；`ContentCacheRepository` 负责内容缓存读写。
- `XY-SPEC-006 §1.1/§2.6/§7.3`：`content_cache_entries` 列（含 `cache_key/kind/book_id/chapter_id/source_id/article_id/relative_path/content_hash/etag/byte_size/fetched_at/last_accessed_at/expires_at`）与缓存文件目录；缓存不进备份。
- `XY-SPEC-007 §4.6/§5/§6/§8.1`：`content_cache_entries` + Blob 的缓存隔离与清理规则；`cache_entries` 是另一张 KV 缓存，**本切片不统计/不清理 `cache_entries`**。
- `XY-SPEC-004 v0.1 S20/§5`：缓存维护属 `S20 高级` 的「清理缓存需二次确认」子集，不宣称 S20 全量；空/错可区分、无死入口、不删用户数据。
- `XY-ARCH-011 §3.2/§4/§5/§6`：结构化错误、清理失败显式报错不假成功；`XY-ARCH-009 §2–§3`：文件/Blob 能力与失败降级。
- `XY-DESIGN-005 §2.2/§3.1`：维护页 720×520 可滚动、宽屏居中、键盘按钮可达。

**间接约束**：`XY-DESIGN-004 §4.2`（缓存管理 P1）；`XY-AUDIT-001 §8`（06-2 已关闭）；`XY-SPEC-004 S20` 其余高级项不在本切片。

### 3.2 现状与缺口

- `ContentCacheRepository::clear_chapter_cache` 由 `ClearChapterCache` 用例调用；`CacheStore` 有 `get_cache_entry/upsert_cache_entry/list_cache_entries_by_kind/delete_cache_entry`，无 `list_all`，无 `CacheRepository` 统计/分 kind 清理实现；`CacheEntry` 结构无 `source_id/article_id`（DB 列存在但结构/SQL 未映射，本切片不依赖这两个字段）。
- `MaintenanceFeature` 在 `feature/src/settings/maintenance.rs`，维护页 `MaintenancePage.slint` 已有备份/恢复/诊断/清章节缓存入口；06-2 已在 `confirm_restore` 实现降级提示与测试。
- 维护页无缓存概览/明细/按 kind 清理；无每个 kind 最近访问时间。

### 3.3 具体实现方案

**Core（`crates/xy-reader-core/src/cache/`，按一文件一模型/端口/用例）**
1. 模型（一文件一模型）：`cache_kind.rs`：`CacheKind { Chapter, Image, Audio, Video, Article, Other }`（持久化字符串仅 5 类；`Other` 仅用于概览/全量聚合未知 kind 的只读兜底，`as_str()` 不支持 `Other`，UI 的 `Other` 行只展示、不提供单类清理按钮）；`cache_kind_summary.rs`：`CacheKindSummary { kind: CacheKind, entry_count: u64, byte_size: u64, last_accessed_at: Option<i64> }`；`cache_overview.rs`：`CacheOverview { total_entries: u64, total_bytes: u64, by_kind: Vec<CacheKindSummary>, latest_accessed_at: Option<i64> }`（`by_kind` 固定顺序 Chapter/Image/Audio/Video/Article/Other）；`cache_clear_result.rs`：`CacheClearResult { cleared_entries: u64, freed_bytes: u64 }`（仅在全部成功时返回；失败见下）。
2. `ports/cache_repository.rs`：`CacheRepository: Send + Sync`：
   - `overview(&self) -> Result<CacheOverview, ReadingError>`；
   - `clear(&self, kind: Option<CacheKind>) -> Result<CacheClearResult, ReadingError>`（`Some(Other)` 返回 `InvalidInput`；`None` 全量清理）。
3. 用例：`load_cache_overview.rs`、`clear_cache.rs`；`ClearChapterCache` 保留为兼容入口，改为委托 `CacheRepository::clear(Some(CacheKind::Chapter))` 或共用同一清理实现，禁止两套逻辑；`ReadingError` 使用现有 `Storage`/`InvalidInput` 等结构化变体，不新增无上下文字符串错误。
4. 清理规则：逐条先删 Blob 文件（`FileBlobStore::remove` 对 NotFound 已返回 Ok），成功后再删 `content_cache_entries` 行；单条 Blob/Store 删除失败时**保留该 DB 行**并停止后续条目（此前已删条目不可回滚、不会在失败结果中虚报成功数），返回 `ReadingError::Storage` 带可读上下文（含失败 key 与失败阶段）；`DefaultCacheRepository` 必须将清理路径的 `DataError::Blob`/`Storage` 显式映射为 `ReadingError::Storage`，不要复用把 Blob 映射成 `ContentUnavailable` 的通用 `into_reading_error`。UI 收到错误后重新加载概览并显示错误，不得显示成功。清空用户表不受影响。

**Data**
- 复用 Data 内部窄端口 `CacheStore`（`crates/xy-reader-data/src/reader/source/cache_store.rs`，Platform `SqliteReaderStore` 在 `database/stores/cache_store.rs` 实现）：给 `CacheStore` 与 Platform 实现、所有测试替身（`Empty*` 等）补 `list_all_cache_entries(&self) -> Result<Vec<CacheEntry>, DataError>`（仅新增查询方法，无新表/迁移）。
- `DefaultCacheRepository`（`data/src/cache/cache_repository.rs`）注入 `Arc<dyn CacheStore>`、`Arc<dyn BlobStore>`：`overview` 遍历所有条目聚合 `COUNT/SUM(byte_size)/MAX(last_accessed_at)`（按 `kind` 分组，未知 kind 归 `Other`；`byte_size` 用记录值，不额外全量读盘）；`clear` 按上述规则执行。
- `ContentCacheRepository` 保持内容缓存读写/旧 `clear_chapter_cache` 兼容；Host 维护功能改注入 `CacheRepository`。

**Feature/Host**
- `MaintenanceFeature` 增加 `cache_overview: Option<CacheOverview>`、`cache_status`、`cache_message/error`；命令 `refresh_cache_overview()`、`clear_cache(kind: Option<CacheKind>)`、`clear_chapter_cache()`（兼容命令委托 `Some(Chapter)`）；任何清理失败保留旧概览并设置可读错误；成功后重新加载概览。`confirm_restore` 现行 06-2 逻辑与测试保留。
- Host 测试：生成 chapter/article 等 `content_cache_entries` 与 Blob 后统计总数/字节/分 kind/最近访问精确；仅清 chapter 不影响 article；全量清空后用户表（书架/进度/书签/规则/统计）计数不变；Blob 删除失败（注入失败 `BlobStore`）时 DB 行保留、错误可读、UI 不显示成功；空缓存全量清理成功；恢复后清缓存失败降级提示回归测试保留。

**UI**
- `MaintenancePage.slint` 增「缓存概览」区块：总条目/总占用/总最近访问 + 分 kind 行（名称、条目数、字节格式化、最近访问本地时间；5 类给「清理」按钮，`Other` 行只展示）+「清理全部缓存」；刷新按钮；清理前用 `PendingConfirm::ClearCache { kind }`（`form_state.rs` 扩展）+ `ConfirmDialog` 二次确认；加载/空/错误与清理结果提示；保留 06-2 备份恢复提示。
- `bindings/maintenance.rs` 投影并处理确认/结果；本页根属性优先并入 VS-17 的 `R2-02` 页面模型分组，`app.slint` 不增长。

**验收与测试**
- 统计值与 DB/Blob 一致；按 kind 清理仅影响目标；失败有可读错误且不假成功；`content_cache_entries` 与 Blob 一致；`cache_entries` 不受影响；二次确认不可绕过；06-2 复核回归；720×520 滚动可达。
- 文档同步：`XY-SPEC-003 §2.12`（`CacheRepository`/`ClearCache`）、`XY-ARCH-005 §4.2`（端口职责）、`XY-PLAN-006 §4 VS-18`（06-2 已关闭口径注记）、`XY-IMPL-023`。

---

## 4. VS-19 应用外观基础设置（P1）

### 4.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-19`：主题模式（跟随系统/浅色/深色）、全局字体缩放基础档、封面显示开关、网格/列表展示密度基础项；持久化 `app_settings` 独立命名空间；与阅读页主题/字号互不覆盖；不做主题包/高级定制。
- `XY-DESIGN-004 v1.2 §4.2`：设置（E1/E2）P1 基础外观/封面书架设置；`XY-SPEC-004 v0.1 S14/S21/§5`：**仅覆盖本切片列出的基础子集**，S14/S21 全量（预览、恢复默认、动态取色、6 强色、对比度等）不在 VS-19，不宣称全量通过。
- `XY-SPEC-006 §1.1/§2.6/§7.3`、`XY-SPEC-007 §5/§6`：`app_settings(key,value_json,updated_at)` 与 `SettingsRepository` 端口；备份整表包含 `app_settings`。
- `XY-ARCH-005 §3/§4.2`：`feature/settings` 只依赖 Core；`SettingsRepository` 为设置端口（不另造 `AppearanceSettingsRepository`）；`XY-ARCH-007 §2–§4` 文件规范。
- `XY-ARCH-009 §2–§3`：系统主题属平台能力，需有端口/降级（无法检测按浅色）；`XY-ARCH-008 §3/§5/§6`：UI 只消费 Feature 状态；颜色/字号统一 Theme token，页面不得硬编码颜色/字号。
- `XY-ARCH-011 §4/§7`：配置版本兼容、非法值拒绝、损坏不静默覆盖。
- `XY-DESIGN-005 §1/§2`：浅/深/跟随切换不改变断点布局；720×520 无溢出。
- `XY-SPEC-004 §5`：阅读正文颜色/字号由 `ReaderSettings` 控制，不受应用深浅色/全局缩放影响。

**间接约束**：`XY-DESIGN-006 §1/§4`（阅读页主题独立）；`XY-ENG-002` 门禁；`XY-DESIGN-004 §7.4`。

### 4.2 现状与缺口

- `app_settings` 迁移 `0002_create_app_settings.sql` 仅 `key TEXT PK, value_json TEXT NOT NULL, updated_at INTEGER NOT NULL`；现有 `ReaderSettingsStore`（`get_setting/set_setting`）唯一业务 key 为 **`"reader.settings"`**（不是 `reader_settings`）；备份 `DATASETS` 中 `("reader_settings","app_settings",&[])` 为整表导出，新 key 自动进入备份。
- `ui/theme.slint` 是静态 `export global Theme`（`out property <color>` + 纯函数）；无浅/深切换、无系统主题、无缩放；多处页面/组件存在字号字面量（如 `MaintenancePage.slint` 22px、`AppNavigation.slint` 16/17/11/10/15px）。
- 尚无 P5/S14 外观页；新基线只有 `MaintenancePage.slint`（显示名「设置与维护」，Route code 11，临时 E2 页），外观基础区块放此页，不新增独立设置页。
- `ShelfBookItem` 是 Slint struct，`ShelfBookCard` 是渲染组件；当前 `Book` 有 `cover_url: Option<String>`，但 `BookSummary` 无 `cover_url`，无法直接显示封面；无密度参数。

### 4.3 具体实现方案

**Core（`crates/xy-reader-core/src/settings/`）**
1. 模型：`theme_mode.rs`：`ThemeMode { System, Light, Dark }`；`font_scale.rs`：`FontScale { Small, Normal, Large }`（数值 0.90/1.00/1.15，限制为合法档位避免任意浮点）；`shelf_density.rs`：`ShelfDensity { Comfortable, Compact }`；`appearance_settings.rs`：`AppearanceSettings { theme_mode, font_scale, show_covers: bool, shelf_density }` + `Default`（System/Normal/true/Comfortable）；JSON 带 `version: 1`，兼容缺失字段用默认值、未知版本/非法档位/类型错误返回 `InvalidInput`（不静默覆盖）。
2. 端口 `ports/settings_repository.rs`：`SettingsRepository: Send + Sync`：
   - `load_appearance(&self) -> Result<AppearanceSettings, ReadingError>`（不存在返回默认；损坏/非法返回错误）；
   - `save_appearance(&self, settings: &AppearanceSettings, now_ms: i64) -> Result<(), ReadingError>`；
   - `load_reading_goal/save_reading_goal`（VS-20 使用，见 §5）。`ReaderSettingsStore` 保留为 Platform/Data 的 `app_settings` 存取接口，不新造外观专用 Repository。
3. 端口 `ports/system_theme_source.rs`：`SystemTheme { Light, Dark, Unknown }`；`SystemThemeSource::current_theme(&self) -> SystemTheme`；`Unknown` 一律按浅色（不猜）。
4. 用例（各一文件）：`load_appearance_settings.rs`、`save_appearance_settings.rs`（校验并写 key **`"appearance.settings"`**，与 `"reader.settings"` 隔离）。阅读设置仍走原 `ReaderSettingsFeature`/key；不合并模型。

**Data/Platform**
- `DefaultSettingsRepository`（Data）注入 `Arc<dyn ReaderSettingsStore>`（`crates/xy-reader-data/src/reader/source/reader_settings_store.rs` 的既有 `get_setting/set_setting` 窄接口，Platform `SqliteReaderStore` 实现）+ Clock：`app_settings` 读写 `"appearance.settings"`（VS-20 读写 `"reading.goal"`）；与 `"reader.settings"` 互不覆盖；备份恢复整表已包含，恢复后 Host 重载外观并重投影；无迁移/新表。
- 平台主题检测：`DesktopSystemThemeSource` 放 `crates/xy-reader-platform`（`XY-ARCH-009` 平台能力），Windows 读取注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`（读取失败/非 Windows 返回 `Unknown`）或实现时验证的等价系统 API；测试用 `FixedSystemThemeSource`。不依赖任何未验证的 Slint `Palette` API；若实现期发现 Slint 1.19 有稳定系统主题接口，可替换 Adapter 但保持端口与 `Unknown` 降级不变。
- `BookSummary` 补充 `cover_url: Option<String>`：Platform `book_mapper.rs` 的 `BOOK_COLUMNS` 已含 `cover_url`（`map_book` 已映射），更新 `From<&Book>` 与相关测试夹具即可透传到 `BookSummary`；供封面开关渲染，不伪造封面 URL。

**Feature/Host**
- `feature/src/settings/appearance.rs` 新增 `AppearanceFeature`（与 `ReaderSettingsFeature` 并列）：状态 `settings/status/error/system_theme`；命令 `load()`、`update(ThemeMode/FontScale/ShowCovers/ShelfDensity)`（保存成功才更新状态；失败保留旧值 + 可读错误）、`refresh_system_theme()`（跟随系统时在启动/设置页打开时刷新）；`reader.settings` 模型与命令不变。
- Host 启动时加载外观（失败用内置默认并记录可读错误，不静默覆盖存储）；`save` 后即时投影到 UI；恢复备份后重载；暴露 `appearance()`/`appearance_mut()`。

**UI**
1. `bookshelf` 投影：`ShelfBookItem` struct 增 `cover-url: string`（空串=无封面）；`BookshelfPage` 增 `show-covers: bool`、`density` 属性；`ShelfBookCard` 有 `cover-url` 时用 `Image`（`image-fit: cover`），无/空时显示纸墨首字/书名占位，不伪造图片；密度影响卡片高度/高度间距与列表行高，不改变数据。
2. 主题运行时：`ui/theme.slint` 改为可由根注入的全局主题：`export global Theme { in-out property <bool> theme-dark; in-out property <float> font-scale: 1.0; out property <color> ... }`，浅色沿用现有 token，新增暖墨暗色 token（背景 `#171412`、表面 `#221E1A`、文字 `#EDE4D3`、次文字 `#B8AC99`、主色 `#D7B377`，正文对比度按 ≥4.5:1 人工核对，细节在实现记录列 token 表）；颜色属性绑定 `theme-dark`。Root 暴露设置入口 `theme-dark`/`font-scale`，由 Binder 按 `AppearanceFeature` 状态 + 系统主题投影（System 时 `Dark→true`、`Light/Unknown→false`）。
   - **实现前置 spike**：先验证 Slint 1.19 根导出属性写入全局 `Theme` 的可靠方式（绑定/回调），验证通过再全量替换；不得凭假设使用未验证 API。
   - 全局字体缩放：把页面/组件字号字面量统一改为 `Theme.font-*`（或 `Theme.fs-* × Theme.font-scale` 派生属性），覆盖 `AppNavigation`、`MaintenancePage` 及各页；`ui_gate.py` 增/维持硬编码色值检查并补充禁止页面/组件新增 `font-size: <number>px` 的规则（`theme.slint` 例外）。
   - 阅读正文/阅读主题：`ReaderPage` 正文颜色、字号、行距继续只由 `ReaderSettings` 投影，不绑定 `Theme.theme-dark`/`Theme.font-scale`；阅读页壳层 chrome 可跟随应用主题但不得覆盖正文 token。
3. `MaintenancePage.slint` 增「应用外观」基础区块（临时 E2）：主题模式三选一、字体缩放三档、封面显示开关、书架密度二选一；修改即时生效并写库；保存失败保留旧值显示错误；重启保留。不实现 S14/S21 预览/恢复默认/动态取色/6 强色/对比度设置。

**验收与测试**
- Core/Data：默认值；JSON 往返；缺字段兼容；未知版本/非法档位拒绝；`"appearance.settings"` 与 `"reader.settings"` 互不覆盖；备份恢复包含；加载损坏不覆盖原值。
- Feature/Host：修改即生效/重启保留；System+Dark/Light/Unknown 映射；保存失败保留旧状态；恢复备份重载外观；`ReaderSettings` 不变。
- UI：浅/深/跟随三态全页面（含维护、书架、首页、阅读壳）无硬编码颜色；字号三档下无溢出/文本截断（720×520、960×700、1280×800）；封面开关/密度即时生效；阅读正文主题与字号不受影响；`ui_gate.py` 通过；`XY-IMPL-024` 记录 token 表与门禁变化。
- 文档同步：`XY-SPEC-003 §2.12`（`SettingsRepository` 增补、`SystemThemeSource`）、`XY-ARCH-005 §3/§4.2`（feature/settings 端口依赖）、`XY-ARCH-009 §2`（系统主题能力）、`XY-PLAN-006 §3`、索引与 README。

---

## 5. VS-20 首页补缺（P1）

### 5.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-20`：今日目标（时长/字数，`app_settings` + `reading_daily_stats`，不新增表）；14-1 刷新失败保旧推荐与选中源；14-3 推荐源筛选稳定 `source_key`；14-4 打开阅读失败提示且不进阅读页；07-3 最近阅读先过滤已删除/不存在书籍再截断上限。
- `XY-DESIGN-004 v1.2 §5.2/§5.3`：首页定位（最近阅读/统计/推荐入口）；不做模块管理/自定义集合/头部样式。
- `XY-SPEC-004 v0.1 P4/§5`：P4 今日阅读+连续天数卡片归 S9 另属；**P4 最近阅读 ≤3 本**、0 本空态、数据 0 分钟/0 天展示、点最近阅读直达阅读、点击失败提示不跳转。VS-20 只覆盖 PLAN-006 列出的目标/进度、保旧、source_key、14-4、07-3 与最近阅读上限；连续天数与「关闭显示首页」开关未在 PLAN-006 范围，列 §9 待确认，不宣称 P4 全量。
- `XY-SPEC-006 §1.1/§2.5/§2.6/§7.3`：`stat_date` 为**本地日期 `YYYY-MM-DD`**；`reading_daily_stats` 按本地日期汇总，表 `(device_id, book_key, stat_date)`；`app_settings` 备份；`XY-SPEC-007 §2.1/§4.5/§6`：会话明细权威、汇总可重建。
- `XY-ARCH-005 §2.7/§3/§4.2`：`HomeFeature` 依赖 `ReadingSessionRepository`（统计读）、`SettingsRepository`（目标）、`BookDiscoveryPort`（§3 依赖表滞后处以 §0.3 修正口径为准）；Core 不依赖 Data/Platform；`XY-ARCH-007 §2–§4` 文件规范。
- `XY-ARCH-011 §4/§7`：统计读模型不写坏权威会话；配置非法值拒绝；`XY-DESIGN-005 §2–§3`：首页 720×520 可滚动/无溢出。
- `XY-ARCH-010 §5.1/§7`：推荐源经发现端口（当前 Fixture），同名源不合并。

**间接约束**：`XY-DESIGN-006`（点书后阅读页，不改）；`XY-AUDIT-001` 07-3/14-1/14-3/14-4 修复依据。

### 5.2 现状与缺口

- `reading_session_store.rs` 的 `rebuild_device_summaries_tx` 与备份恢复用 `rebuild_all_summaries_tx` 的 SQL 均用 `date(s.start_at / 1000, 'unixepoch')`（**UTC**），与 SPEC-006 §1.1/§2.5 本地日期要求冲突；`reading_daily_stats` 现有重建已写 `read_words=SUM(word_count)`、`first_read_at=MIN(start_at)`、`last_read_at=MAX(end_at)`、`updated_at=MAX(created_at)`，改为本地日期时须保留这些列语义；`load_stats_overview` 仅总览，无今日 daily 查询；`ReadingSessionRepository` 当前仅 `insert_session/rebuild_summaries/load_overview/list_book_totals/list_recent_sessions`。
- `LoadReadingHome` 先 `list_book_totals(limit)` 再循环 `get_book` 过滤已删书（07-3）；`HomeFeature::load` 当前传 `recent_limit=8`，与 SPEC-004 P4 ≤3 不一致；`HomeFeature::refresh` 搜索失败清空 `all_recommendations/sources/active_source/recommendations`（14-1）；按 `source_name` 去重（14-3）；14-4 已有 `open_reading` helper 但需覆盖首页/记录入口测试。
- `reading_daily_stats` 的 `read_words` 来自会话 `word_count`（不是 `read_words`），且 `book_count` 需由 `COUNT(DISTINCT book_key)` 聚合得到，模型/测试不得写错列名。
- `BookSearchResult` 结构无 `source_key`，`FixtureBookDiscovery::to_search_result` 丢掉 `BookDetail.source_key`；`ensure_sample_book` 示例书 `source_key="sample"`。
- 无阅读目标模型/端口/Feature/UI；`HomePage` 仅概览/最近/推荐/记录，无今日进度与目标表单。

### 5.3 具体实现方案

**Core**
1. 目标模型：`settings/reading_goal.rs`：`ReadingGoal { daily_minutes: Option<u32>, daily_words: Option<u32> }`（至少一项为 `Some(>0)` 或两项均 `None` 表示清除目标；范围 1..=1440 分钟、1..=1_000_000 字；JSON `{version:1,...}`）；用 `SettingsRepository` 的 `load_reading_goal/save_reading_goal` 存 `app_settings` key **`"reading.goal"`**；用例 `load_reading_goal.rs`、`save_reading_goal.rs`。
2. 本地日期端口：`time/local_date_provider.rs`（Core port）`LocalDateProvider { fn local_date(&self, at_ms: i64) -> String; fn current_offset_minutes(&self) -> i32 }`（`YYYY-MM-DD` 本地日期与当前本地时区偏移）；Platform 实现 `chrono::Local` 或等价系统本地时区 API；测试用 `FixedLocalDateProvider { date, offset_minutes }`。`insert_session`/`rebuild_summaries`/今日查询共用该口径：会话 `stat_date` 以 `start_at` 的本地日期归属（跨午夜按开始时刻；在实现记录与测试锁定）；时区/偏移变化采用 SPEC-006 §2.5 允许的“按重算策略”，不新增 `timezone_offset_min` 列。
3. `ReadingSessionRepository` 扩展（同步 `XY-SPEC-003 §2.12`）：
   - `load_daily_totals(&self, device_id: &str, stat_date: &str) -> Result<DailyReadingTotals, ReadingError>`，`DailyReadingTotals { stat_date, read_ms, read_words, book_count }`（`reading_daily_stats` 聚合；无记录返回全 0，不伪造）；
   - `list_existing_book_totals(&self, device_id: &str, limit: i64) -> Result<Vec<ReadingBookTotal>, ReadingError>`：SQL 在 `reading_book_totals` 上 `JOIN/EXISTS books` 且 `book_id IS NOT NULL`，在截断前过滤已删/不存在书（修复 07-3 根因；保留 `list_book_totals` 原义供其他场景）；
   - Platform 重写 `rebuild_device_summaries_tx` 与 `rebuild_all_summaries_tx`：注入/传入 `LocalDateProvider`，为每条会话按 `start_at` 计算 `stat_date`，按 `(device_id, book_key, stat_date)` 聚合写 `reading_daily_stats`（`read_ms = SUM(MAX(end_at-start_at,0))`、`read_words = SUM(word_count)`、`first_read_at = MIN(start_at)`、`last_read_at = MAX(end_at)`、`updated_at = MAX(created_at)`），并重建 `reading_book_totals`；`insert_session` 写会话后使用同一重建函数。今日聚合 `book_count = COUNT(DISTINCT book_key)`。
4. `ReadingHomeView` 增加 `today: DailyReadingTotals`、`goal: Option<ReadingGoal>`、`goal_progress`（由 Core 计算：`today_read_ms/goal_minutes*60000`、`read_words/goal_words`，未设目标为 `None`，百分比向下取整并封顶 100，不伪造）；`LoadReadingHome` 注入 `Clock`、`LocalDateProvider`、`SettingsRepository`；同步更新 `ReadingHomeView` 所有构造/测试夹具；最近阅读固定使用常量 `HOME_RECENT_LIMIT = 3`（对齐 SPEC-004 P4；如要 8 本须先修 SPEC，不由实现擅改）。
5. 14-3：`BookSearchResult` 增加 `source_key: String`（`#[serde(default)]` 兼容旧序列化/缓存，更新所有构造与测试）；`FixtureBookDiscovery::to_search_result` 填入 `BookDetail.source_key`；`HomeFeature` 以 `source_key` 分组/筛选，展示 `source_name`；`source_key` 为空/遗留数据按 `source_name` 仅作兜底展示分组但不与已有 key 合并。
6. 14-4：核查并统一所有首页/记录/推荐打开阅读入口走 `open_reading`（`ReaderOpenTarget` 准备成功且返回 `Ready` 后才 `routes.push(Reader)`）；失败设置 `home_error` 且不改变当前路由，补 Binder/Feature 单测。

**Data/Platform**
- `reading_session_store.rs` 改写日期计算（`rebuild_device_summaries_tx` 与 `rebuild_all_summaries_tx`）与 `load_daily_totals`/`list_existing_book_totals` SQL；`DefaultReadingSessionRepository` 注入 `LocalDateProvider`（Platform 适配 `DefaultLocalDateProvider`）；不新增表/迁移。
- 既有 UTC 汇总修复（按 SPEC-006 §2.5 采用重算策略）：`app_settings` 保存 `"stats.local_date_offset_min"`（当前用于重算的本地时区偏移，分钟）。Host 启动/恢复备份/回到前台时比较 `provider.current_offset_minutes()` 与该标记：缺失或不一致 → 调用全量 `rebuild_all_summaries`（或覆盖所有 device_id 的等价重建）成功后写入当前偏移；失败保留旧标记/不写新标记并记录可读错误，下次重试。这样新旧备份与系统时区变更都能触发重算；运行中写入的新会话按当前 `LocalDateProvider` 归日（跨午夜/偏移切换时以 `start_at` 本地日期为准），在实现记录说明未收事件时的边界并测试覆盖跨午夜、偏移变更、备份恢复与旧 UTC 汇总迁移。
- 目标读写用 `DefaultSettingsRepository` 走 `app_settings` `"reading.goal"`（整表备份，无迁移）；`"stats.local_date_offset_min"` 仅作本地日期重算标记，不进入业务读模型。

**Feature/Host/UI**
- `HomeFeature` 注入目标 usecase + `LoadReadingHome`；状态加 `today_read_ms/today_read_words/goal_minutes/goal_words/goal_progress`、`last_success_recommendations/sources/active_source_key`、`goal_editing/goal_input_minutes/goal_input_words`；`refresh` 失败保留旧推荐/源/选中 key 只写 `error/stale`，首次失败显示空态+重试；`save_reading_goal(minutes, words)` 校验/保存/刷新，`clear_reading_goal()`；`load` 使用 `HOME_RECENT_LIMIT=3`。
- `HomePage.slint` 增今日目标卡片（今日阅读分钟/字数、进度、设置按钮展开内联表单：分钟/字数输入+保存+清除；未设目标显示「未设置目标」与设置入口，数字 0 正常显示）；最近阅读最多 3 本（空态「去发现」）；刷新失败顶部提示但保留旧推荐/源筛选；推荐源筛选按 `source_key` 稳定独立；`bindings/home.rs` 投影与回调，打开阅读失败提示且不切路由。
- 通知/Host 测试：固定时钟与固定本地日期跨午夜/时区；目标保存后进度与真实会话一致；清除目标；刷新失败保旧（注入失败 `BookDiscoveryPort`）；同名源不同 `source_key` 独立筛选；已删书排在最近阅读之前时仍返回 3 本；打开失败不 push Reader；重启保留目标且不与 appearance/reader.settings 覆盖。

**验收与测试**
- `reading_daily_stats` 写入/重建（device 与 all）/查询三处均为本地日期，`read_words=SUM(word_count)`、`first_read_at/last_read_at/updated_at` 正确；`"stats.local_date_offset_min"` 缺失/变更/失败重试流程；目标校验/保存/清除/备份恢复；07-3；14-1/14-3/14-4；P4 最近 ≤3；空/错/加载状态；720×520 滚动。
- 文档同步：`XY-SPEC-003 §2.12`（`LocalDateProvider`、`load_daily_totals`、`list_existing_book_totals`、SettingsRepository 目标方法）、`XY-ARCH-005 §2.7/§3/§4.2`（Home 依赖，见 §0.3）、`XY-SPEC-006 §1.1/§2.5`（实现口径、偏移重算策略与 `word_count`→`read_words` 说明）、`XY-SPEC-007 §4.5/§6`（如需补说明）、`XY-PLAN-006 §4 VS-20`、`XY-IMPL-025`。

---

## 6. VS-21 词典查词应用（P1）

### 6.1 约束

**直接约束**
- `XY-PLAN-006 §4 VS-21`：先定选词入口（设计评审后再实现）；按启用词典规则顺序匹配，展示命中规则释义/结果；无命中/规则失败可读、不阻断阅读；规则 CRUD 复用 VS-09；不做在线词典/AI/划词翻译/朗读/规则编辑器增强；Core 定义查词端口/用例；Data 读 `dict_rules` 执行匹配；Feature `reader` 或独立 `dictionary` 只持展示状态；无新表。
- `XY-SPEC-004 v0.1 S4/M7/§5`：不破坏翻页/选中/目录/菜单；**M7 阅读底部工具栏固定 5 工具（目录/书签笔记/搜索/刷新换源/Aa），不得在工具条擅自增加第 6 项**；空/错区分、键盘可达、不影响进度/书签/缓存。
- `XY-DESIGN-006 v1.0 §1/§3/§4.7/§7`：三点菜单固定 6 项、阅读浮层层级与关闭顺序；词典浮层登记为「其他阅读浮层」；选词交互变更须先做原型与设计评审并更新 §1/§3/§7（必要时同步 `XY-SPEC-004 S4/M7`）。
- `XY-ARCH-008 §3/§4.3/§4.4/§5/§6`：`Overlay::ReaderDictionary` 归 `OverlayStack`，`dismiss_priority` 占**优先级 7**（位于 Settings/Margin 的 6 与 More 的 8 之间，补齐当前缺的 7）；关闭/离开阅读清空并补单测。
- `XY-ARCH-010 v1.0 §4.1/§4.2/§5.1/§7`：`dict_rules` 的 `url_rule/show_rule` 由规则执行器解释；XY-IR 为方向已接受、实施待定，**`XY-SPEC-005` 不列为直接约束**；当前无真实网络/JS 执行器时经端口返回结构化缺口错误，不伪造释义。
- `XY-SPEC-006 §2.2`：`dict_rules(id,name,url_rule,show_rule,is_enabled,sort_order)` 既有表（迁移 `0008_create_rules.sql`），无新表。
- `XY-ARCH-005 §3/§4.2`、`XY-ARCH-007 §2.1/§2.4`：若选择独立 `feature/dictionary`，同步登记 Feature 依赖与 Core 端口；不新建聚合文件。
- `XY-SPEC-003 §2.12/§2.13`：新增端口/用例/错误变体/浮层描述登记；`XY-ARCH-011 §3.2/§4`：结构化错误与取消/超时不得阻塞阅读。

**间接约束**：`XY-DESIGN-004 §6`（阅读辅助不独立形成阅读闭环）；`XY-SPEC-005`（XY-IR 方向参考）。

### 6.2 现状与缺口

- `RuleRepository::list_rules(RuleKind::Dict)` 与 `DictRule { id, name, url_rule, show_rule, is_enabled, sort_order }` 已存在；规则中心可 CRUD；`dict_rules` 在迁移 `0008_create_rules.sql`，默认按 `sort_order` 排序、`is_enabled` 过滤需在 Data 侧显式保证 `sort_order ASC, name ASC`。
- `ReadingError` 当前无 `RuleFailed` 变体（仅 BookNotFound/ChapterNotFound/EmptyBook/ContentUnavailable/LayoutFailed/InvalidInput/Storage/SubscriptionSourceNotFound/SubscriptionArticleNotFound）；阅读页无长按选词能力（Slint `Text` 默认不支持文本选择，需自绘选区或扩展排版命中测试）；无查词端口/用例/Feature/UI。
- `OverlayStack::dismiss_priority` 现有 Confirm=0、Cache/Log=1、SwitchTop=2、Options=3、Groups=4、Main=5、Settings/Margin=6、More=8、Toc=9（缺 7）。

### 6.3 具体实现方案

**第一步：选词入口设计评审（代码前阻塞项）**
- v1.0 的「在工具条/三点菜单加查词按钮 + 输入框」**不符合 PLAN-006 与 SPEC-004 M7 / DESIGN-006 §3**，撤回。改为两个均满足「选中文本可触发查词」的候选，先出交互原型并请用户确认，确认后更新 `XY-DESIGN-006 §1/§3/§7`（及必要的 `XY-SPEC-004 S4/M7`）再开发：
  - **候选 A（长按选词 + 就近操作条）**：正文长按进入词选区（默认选中一个词，可拖动扩选），选区旁弹操作条含「查词」（可含复制），点「查词」打开词典浮层并带入选中文本；
  - **候选 B（长按选词 + 上下文菜单）**：正文长按/拖选任意文本后弹上下文菜单（复制、查词…），点「查词」打开浮层；
  - 两者共用底层：排版层/阅读页需提供字符偏移命中测试与选区绘制能力（扩展排版命中测试或页内选区模型），先在原型/spike 验证分页、字体缩放、重排、暗色下选区与命中精度；**不新增 M7 工具条项、不新增三点菜单固定项**。普通输入框仅可作为后续非验收辅助，不替代「选中文本触发查词」验收，不得擅自作为主方案。
- 建议将选词选区纳入 `ReaderPage`/排版层子任务，分两步交付：先交付选区/操作入口原型（用户确认），再实现查词端口/浮层；实现记录登记确认结论。

**Core（`crates/xy-reader-core/src/dictionary/` 或 `reader/` 子域，按一文件一规则）**
1. 模型（一文件一模型）：`dictionary_query.rs`：`DictionaryQuery { text: String }`（trim 非空，空串 `InvalidInput`）；`dictionary_match.rs`：`DictionaryMatch { rule_id, rule_name, title, definition: String, source: String }`；`dictionary_rule_failure.rs`：`DictionaryRuleFailure { rule_id, rule_name, message }`；`dictionary_lookup_result.rs`：`DictionaryLookupResult { query: String, matched: Option<DictionaryMatch>, attempted_rules: u32 }`（`matched=None` 且 `attempted_rules>0` = `NoMatch` 正常结果态；`attempted_rules=0` 表示无启用词典规则，UI 显示「未配置启用的词典规则」，不是错误）。
2. 错误：在 `ReadingError` 新增结构化变体 `RuleFailed { failures: Vec<DictionaryRuleFailure> }`（同步 `XY-SPEC-003 §2.12`），仅当无任一规则命中且至少一条规则执行失败时返回；`NoMatch` 不走错误通道；`DictionaryRuleFailure` 派生 `Debug/Clone/PartialEq/Eq/Serialize/Deserialize`，并同步所有 `ReadingError` 穷尽匹配/错误文案映射与测试（Core/Feature/Host/UI 不遗漏）。
3. 端口 `ports/dictionary_repository.rs`：`DictionaryRepository: Send + Sync { fn lookup(&self, query: &str) -> Result<DictionaryLookupResult, ReadingError> }`；用例 `lookup_dictionary.rs` 校验 query、调用端口、归并错误，不直接访问表。
4. 匹配语义：读取 `RuleRepository::list_rules(RuleKind::Dict)`，过滤 `is_enabled`，按 `sort_order ASC, name ASC` 依次执行；首条命中即返回 `matched=Some(...), attempted_rules>=1`（保留命中规则名）；禁用跳过；单条执行失败收集 `DictionaryRuleFailure` 并继续后续规则；全部无命中且 failures 为空 → `Ok(matched=None, attempted_rules=已尝试启用规则数)`；全部无命中且 failures 非空 → `Err(RuleFailed { failures })`；无启用规则 → `Ok(matched=None, attempted_rules=0)`，UI 显示「未配置启用的词典规则」，不报异常错误。
5. 无新表；复用 `dict_rules`。

**Data（`crates/xy-reader-data/src/dictionary/`）**
1. `DefaultDictionaryRepository` 注入 `Arc<dyn RuleRepository>` + `Arc<dyn DictionaryRuleExecutor>`（Data 内部窄端口：`execute(rule, query) -> Result<Option<DictionaryMatch>, String>`）；读取规则、排序、过滤与短路在 Data 实现，不绕过 Core 校验。
2. `FixtureDictionaryExecutor`：仅识别测试/演示规则（如 `url_rule = "fixture://dict"`）并对固定示例词返回固定结果（如「星阅」「剑」）；其他规则一律返回 `Err("词典规则执行器尚未接入网络/规则引擎")` → 汇总为 `RuleFailed`，**不伪造释义**。不向用户库自动写入词典规则；演示/验收通过规则中心新建 `fixture://dict` 示例规则（实现记录给出步骤）。
3. 测试：启用顺序（`sort_order` 小优先、`name` 次序）、禁用跳过、首条命中短路、空 query 拒绝、无规则（`attempted_rules=0`）/无命中（`attempted_rules>0`）与 `RuleFailed` 三态区分、未知规则执行器不返回假释义、规则 CRUD 后下次查词生效、备份含 `dict_rules`。

**Feature/Host/UI**
- 选择独立 `DictionaryFeature`（`feature/src/dictionary/`，`mod.rs/feature.rs/state.rs`）并同步登记 `XY-ARCH-005 §3/§4.2` 与 `XY-ARCH-007 §2.4`（只依赖 Core 用例与导航/Reader 浮层状态，不直接访问数据）；状态 `query/result: Option<DictionaryLookupResult>/error/status`，命令 `lookup(text)`、`clear()`；Host 增 `dictionary()`/`dictionary_mut()`，`bindings/reader.rs` 把选词事件 → 调用 → 投影到 Reader 浮层（打开浮层不暂停阅读会话/不改变页码）。
- `Overlay::ReaderDictionary`：`dismiss_priority` = **7**；`dismiss_top_overlay`/Esc 先关词典；`leave_reader_session`/`sync_reader_overlays` 清空 query/result/error；单元测试锁定优先级与清空行为；`XY-DESIGN-006 §4.7` 登记。
- `ReaderPage.slint` 选词交互按评审确认的候选实现（选区高亮 + 操作条/上下文菜单）；`ReaderDictionary` 底部浮层（选中文本、加载中、命中释义/规则名/来源、无命中「未找到释义」、错误提示含失败规则名、重试/关闭）；键盘可达（操作条可键盘触发、浮层可 Esc 关、结果可读屏标签）；`app.slint` 不增根属性，先按 `R2-02` 承载 reader 浮层属性。
- 验收：选中文本可打开查词并得到结果；工具条保持 5 项、菜单保持 6 项；按启用顺序命中且禁用不生效；无命中与规则失败状态分离且可读；非法/未知规则不返回假释义；阅读进度、书签、缓存不变；Esc 关闭顺序与离开阅读清理正确；720×520 与桌面键盘可达。
- 文档同步：`XY-DESIGN-006 §1/§3/§4.7/§7`（待评审确认的选词入口与浮层）；`XY-SPEC-004 S4/M7` 如交互需调整则同步；`XY-SPEC-003 §2.12/§2.13`（DictionaryRepository、RuleFailed、浮层）；`XY-ARCH-005 §3/§4.2`、`XY-ARCH-007 §2.4`（独立 feature 登记）；`XY-IMPL-026`。

---

## 7. 数据表与迁移总表

| 切片 | 表/迁移变更 | 性质 | 备份 |
|---|---|---|---|
| VS-16 | 迁移 `0010_create_cache_entries.sql` 创建 `cache_entries(key,value,expires_at,created_at,last_accessed_at)`；`book_sources.manual_order` 按 `SOURCE_PIN_BASE` 读写；不改 `content_cache_entries` | 新表为**非权威派生缓存**（按 SPEC-006 §2.6/SPEC-007 §4.3）；源与分组为权威表 | 书源/分组随现有备份；`cache_entries` 不进备份 |
| VS-17 | 无新表/迁移；`book_groups`、`book_group_members`、`books.manual_order`、`app_settings`（`bootstrap.sample_source_seeded` 归 VS-16） | 权威表沿用 | `books/book_groups/book_group_members/app_settings` 已整表备份 |
| VS-18 | 无新表/迁移；`content_cache_entries` + Blob 目录查询/清理；不触碰 `cache_entries` | 派生缓存 | 不备份 |
| VS-19 | 无新表/迁移；`app_settings` key `"appearance.settings"`；`books.cover_url` 只读映射 | 用户设置 | `app_settings` 整表已备份 |
| VS-20 | 无新表/迁移；`app_settings` key `"reading.goal"`、`"stats.local_date_offset_min"`；`reading_daily_stats` 本地日期重写与重建；不触碰 `reading_sessions` 权威明细语义 | 用户设置 + 可重建汇总 | `app_settings` 整表已备份；恢复备份后触发重建 |
| VS-21 | 无新表/迁移；`dict_rules` 只读执行（CRUD 仍归 VS-09） | 权威表只读 | `dict_rules` 已备份 |

> 迁移登记与 `XY-SPEC-007 §7` 已发布迁移序列同步；`0010` 仅由 VS-16 引入，实施前先在 SPEC/实现记录登记编号与建表 SQL。

---

## 8. 统一测试与文档交付清单

每个 VS 完成后必须产出并同步：
1. `XY-IMPL-021`（VS-16）～`XY-IMPL-026`（VS-21）实现记录：改动文件、接口新增、迁移编号、测试命令/数量、界面实测截图（Xvfb，720×520 / 960×700 / 1280×800）、已知边界与不做项、复核结论。
2. 同步更新：`XY-SPEC-003 §2.12/§2.13` 新增端口/错误/Route 描述；`XY-ARCH-005 §3/§4.2` 新增/扩展端口与依赖（并同步 §0.3 的 §2.1/§2.2/§3 滞后条款）；`XY-ARCH-008 §11.1` 新增 Route（VS-16：Discover/ExploreBooks；VS-17：BookGroups）；`XY-PLAN-006 §3/§4` 状态与范围补充（VS-17 第 7 项、VS-18 06-2 已关闭注记）；`XY-DESIGN-006 §7`（VS-17 订阅源网格、VS-21 选词入口）；`XY-IMPL-020` 记录 `app.slint` 行数；`00-项目文档总索引.md` 升版并登记 `XY-IMPL-02x`；`README.md` 状态与测试数字同步。
3. 门禁：`tools/ui_gate.py` 必须 0 errors；新增端口必须通过 `XY-ENG-002` 依赖方向人工核对（Core 不依赖 Data/Platform/UI，Feature 不越层）；`let _ =` 清零。
4. 每个切片“不做”项不得提前实现；依赖真实网络/JS 执行器的能力用 `Fixture*`/结构化缺口错误接入，并在实现记录登记后续接入点。

---

## 9. 未覆盖 / 待确认清单（实施与验收时不得默默当作已完成）

1. **VS-16 / P2**：`XY-SPEC-004 P2` 的右上 M3 8 项筛选与当前筛选副标题不在 VS-16；Expanded+ 按 `XY-DESIGN-005 §2.1/§2.3` **必须**实现「来源栏 + 分类内容」双栏（Large 可选第三栏不做）；`DiscoverPage`/书单真实网络/JS 源未接入（Fixture 适配）；空库示例源只作开发夹具一次性初始化；源取消置顶写 0 不恢复原 `customOrder`。
2. **VS-17**：`M2` 5 项书目布局设置（视图模式/网格列数/封面比例/排序/未读角标）归 P2，不在 VS-17；`M1` 只要求本切片至少「分组管理」「选择模式」，其余菜单项按现有入口保留/后续补齐；拖拽排序仅「全部」非选择态、置顶区不可拖；取消置顶在已手动排序库中落 0 归未手动排序区，不承诺恢复置顶前位置；P5 未落地前书源管理/规则中心临时入口不删除；订阅源图标网格纳入 VS-17 需同步 PLAN-006 第 7 项。
3. **VS-18**：只统计/清理 `content_cache_entries` + Blob，不含 `cache_entries`（Explore KV 清理是否并入待用户确认）；06-2 已关闭，仅复核保留与回归；不宣称 S20 全量。
4. **VS-19**：不覆盖 S14/S21 全量（预览、恢复默认、动态取色、6 强色、对比度设置等）；系统主题检测的最终平台实现与 Slint 根注入机制需先完成 spike；Linux/检测失败按浅色。
5. **VS-20**：P4「连续天数」卡片与「关闭显示首页」开关未在 PLAN-006 VS-20 范围，待确认是否补入 VS-20 或另立切片；最近阅读上限按 SPEC-004 P4 ≤3（当前代码 8 需改），若保留 8 必须先修订 SPEC；旧 UTC 汇总需按 `"stats.local_date_offset_min"` 标记重算（启动/恢复备份/时区偏移变更时），运行中未监听系统时区事件属已知边界；`HOME_RECENT_LIMIT` 修改需同步测试与文档。
6. **VS-21**：选词入口采用候选 A 或 B 必须先原型评审并更新 `XY-DESIGN-006`（及必要 `XY-SPEC-004`）后再写实现；未经评审不得在 M7/菜单加项或改用输入框作为主验收；词典执行器未接入真实网络/JS，仅夹具演示；独立 `feature/dictionary` 需同步登记架构文档（若不想改架构可并入 reader 子域，需在实施前定稿）。
7. **公共**：`R2-02` 根壳页面模型分组必须在 VS-17 新增页面前完成；VS-16 本页拆分若留尾巴，VS-17 开始前清零；真实网络/JS 执行器、Windows 实机 DPR/多显示器验收仍按既有计划后置；`XY-ARCH-005 v1.2` 的 3 处滞后条款（§0.3）须随 VS-16/17/19/20 开工同步修订，不得用旧条款否定已裁定 P1 范围。

---

## 10. 复核问题与修订记录（v1.0 → v1.1 → v1.2，2026-12-25）

| 类别 | v1.0 问题 | v1.1 修订 |
|---|---|---|
| 二次复核·设计约束 | VS-16 原写“首期单列、不承诺 Expanded+ 双栏”，与 `XY-DESIGN-005 §2.1/§2.3` P2 发现 Expanded 双栏冲突 | 改为 Compact/Medium 单栏、Expanded+ 左来源栏+右分类内容双栏；测试加 960/1280 与跨断点状态保留 |
| 二次复核·源码事实 | 把 `BookSourceRepository` 写在 `library` 域并提到不存在的 `get_book_source`；`SourceStore` 归 Platform；源置顶以 `<0` 判定会误伤 Legado `customOrder` | 改为 `source` 域 `BookSourceRepository`（已有 `get_source`）与 Data `SourceStore`；新增 `set_manual_order`；源置顶改 `SOURCE_PIN_BASE` 阈值；Data 窄端口统一为 `ExploreCacheStore`（Platform `SqliteReaderStore` 实现） |
| 二次复核·VS-17 | `SetBookPinned` 只写“同事务取 max”，未定义事务端口；右键菜单多出未登记的「分组」 | 增加 `BookRepository::set_book_pinned` 事务端口；右键菜单对齐 `DESIGN-005 §3.1` 仅查看详情/置顶/删除；补 `LoadShelfBookInfo` 依赖说明 |
| 二次复核·VS-20 | 会话列名写成 `reading_sessions.read_words`；未覆盖 `rebuild_all_summaries_tx` 与 `reading_daily_stats` 的 `first_read_at/last_read_at/updated_at`；本轮重算标记不处理时区偏移变化 | 改为 `word_count -> read_words`、补全重建列；两套 rebuild 统一 `LocalDateProvider`；按 `stats.local_date_offset_min` 偏移变化重算，满足 SPEC-006 §2.5 |
| 二次复核·VS-18/21 | `CacheClearResult.failed_entries` 引用未定义模型；清理失败错误映射与 Blob 通用映射冲突；`NoMatch` 无法区分无启用规则与查询无命中 | 精简 `CacheClearResult`，失败统一 `ReadingError::Storage` 并显式映射；`DictionaryLookupResult.attempted_rules` 三态区分并补全 `ReadingError` 匹配同步 |
| 二次复核·上位文档冲突 | `XY-ARCH-005 v1.2 §2.1` 仍把拖拽排序列为不做、§2.2 仍把源置顶列为不做、§3 依赖表缺若干已裁定依赖 | 已在 §0.3 明确修正口径与切片同步要求；`ARCH-005` 对应条款按 `PLAN-006`/`DESIGN-004` 最新裁决执行并随切片补版 |
| 章节引用 | 引用不存在的 `XY-ARCH-008 §4.7`；`SPEC-003`/`SPEC-006`/`SPEC-007`/`SPEC-004`/`ARCH-011` 等章节号不精确或误用（如 `E2`、`S20`、`P2` 范围） | 全部改为精确条款（§4.3/§5、§2.12/§2.13、§2.6/§2.5/§7.3、§3.2/§4/§6 等），并写明页面验收子集与未覆盖项 |
| 缓存与迁移 | 让 VS-16 复用 `content_cache_entries(kind="explore")`，与 SPEC-006/007 冲突；迁移缺 `cache_entries`；误称 `CacheEntry` 可记 `source_id` | 明确按 SPEC 补迁移 `0010_create_cache_entries` 与 `ExploreCacheStore`；VS-18 只处理 `content_cache_entries` + Blob；剔除 `source_id` 误述 |
| 代码现状 | 设置 key 误写 `reader_settings`；`06-2` 仍写“修复”；`TopDestination` 写“第 1 项”；`HomeFeature` 最近上限未对齐 P4；`BookSearchResult` 缺 `source_key` 未提前说明 | 改为 `"reader.settings"`；06-2 标已关闭仅回归；改为 destination code 1（五项中第二项）；补充 `source_key`、`HOME_RECENT_LIMIT=3` 与 07-3 SQL 方案 |
| 本地日期 | VS-20 沿用 UTC `date(...,'unixepoch')`，违反 SPEC-006 §1.1 本地日期 | 引入 `LocalDateProvider` 统一写入/重建/今日查询，并设计旧汇总一次性重建标记 |
| 边界冲突 | VS-16 `ExploreFeature` 直接调 `UpdateBookSource`；自造 `AppearanceSettingsRepository`/`ReadingGoalRepository`；VS-17 排序方案 `1..n` 与 DESC/置顶判定冲突；VS-21 输入框方案违反 M7/菜单固定项 | 改为 Core 用例 + `BookSourceRepository` 扩展；统一 `SettingsRepository`；引入 `PIN_BASE` 阈值与仅「全部」拖拽；撤回输入框主方案，改为合规范选词候选待评审 |
| 页面拆分与范围 | `S10` 被塞进书架顶部内联；缺 `BookGroups` Route 与 `S17` 选择模式、≤12 字/内置保护/回退全部；`R2-02` 前置含糊；订阅源网格摇摆 | 新增 `Route::BookGroups`(code 15)/`BookGroupsPage`、`S17` 顶栏/选择/确认、`M1` 入口；明确 `R2-02` 先拆分；订阅源网格列为 VS-17 第 7 项 |
| 外观与词典 | 写未验证的 Slint `Palette`；`ShelfBookItem` 被当成渲染组件；`BookSummary` 无 cover_url；VS-21 无 `RuleFailed`/Overlay 优先级不明确 | 设计主题 spike 与根注入方案；区分 struct 与 `ShelfBookCard`；明确补 `BookSummary.cover_url`；新增 `RuleFailed`、`Overlay::ReaderDictionary` priority 7、显式首命中断路与失败收集规则 |
| 范围透明 | 未明示 VS-16 M3、VS-17 M2、VS-19 S14/S21、VS-20 连续天数等未覆盖项 | 新增 §9 未覆盖/待确认清单，验收时不得当作已完成 |

---

## 11. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-25 | v1.0 | 首次成文：VS-16～VS-21 直接/间接约束、现状缺口、分层方案、测试与文档同步 |
| 2026-12-25 | v1.1 | 按文档/代码复核修订：更正章节引用、缓存表与迁移方案、代码现状、置顶排序/分页/置顶编辑、R2-02 前置、页面与范围缺口、本地日期口径、外观主题方案与选词入口方案；新增未覆盖清单与复核记录 |
| 2026-12-25 | v1.2 | 二次复核：修正 VS-16 双栏布局约束、源域仓储/Store 落位与源置顶阈值、ExploreCacheStore 端口；补 VS-17 `set_book_pinned` 事务端口与右键菜单对齐；修正 VS-18 清理结果/错误映射；补 VS-19 `cover_url` 映射与设置存储；修正 VS-20 `word_count`/重建列/两套 rebuild 与本地时区偏移重算；补 VS-21 三态结果与错误变体同步；登记 ARCH-005 滞后条款与二次复核记录 |