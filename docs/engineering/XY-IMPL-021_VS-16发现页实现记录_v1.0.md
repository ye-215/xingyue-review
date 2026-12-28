# XY-IMPL-021：VS-16 发现页实现记录 v1.0

> **当前实现注记（2026-12-28，OBS-034）**：本文旧路径 `crates/xy-reader-core/data/feature/host`、`apps/reader-slice`、schema 10、`app.slint=819`、78 passed 等为当时记录；当前为 `xy-reader-app`/`xy-reader-store`/`apps/reader-desktop`、schema v11，行数与测试数以最新 `README`/证据为准；新增缓存指纹键、分组筛选校正与失败传播见 `XY-PLAN-021 §13`。


| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-021 v1.0 |
| 日期 | 2026-12-25 |
| 切片 | VS-16 发现页（P0，主路径 B） |
| 依据 | `XY-PLAN-006 v1.1 §4 VS-16`、`XY-PLAN-007 v1.3 §1/§10/§11`、`XY-ARCH-005 v1.2`、`XY-ARCH-008 v1.0`、`XY-SPEC-003 v1.4`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-005 v1.0` |
| 结论 | Core/Data/Platform/Feature/Host/UI 闭环完成；自动化测试、构建、`ui_gate.py` 与 720/960/1280 虚拟显示器实测通过；真实网络/JS 发现源未接入（按计划夹具适配） |

## 1. 范围与交付

- 发现入口仅展示 `is_enabled && is_explore_enabled` 书源，按 `manual_order ASC, updated_at DESC, name ASC` 排序；置顶判定 `manual_order <= SOURCE_PIN_BASE`（`-1_000_000_000_000`）。
- 源手风琴/宽屏来源栏：分组 Chips（全部+可见源分组去重排序）、展开分类懒加载、源置顶/取消置顶、源基础信息编辑（名称/备注/分组/探索开关）、刷新保留旧状态、失败 `error/stale` 不覆盖已有数据。
- 分类书单：`page_size=2` 夹具分页（3 本书两页），加载更多/到底提示/空错重试/点书进详情；详情来源 `DetailOrigin::Discover`，返回栈回 `ExploreBooks` 再回 `Discover`，保留展开与筛选。
- 发现搜索复用 Search 链路，`close_search` 回发现页时重载 Explore；Search 返回标签按来源显示「← 发现」。
- 示例发现源仅开发夹具开关：`HostFixtureOptions { seed_sample_source }` 默认关闭；`apps/reader-slice` 用 `XINGYUE_SLICE_SEED_SAMPLE=1` 开启；写入一次并记 `app_settings.bootstrap.sample_source_seeded`，已有源或已有标记不再写入。
- 新迁移 `0010_create_cache_entries.sql` 建非权威派生表 `cache_entries`（`expires_at=0` 不过期，Explore TTL 30 分钟，不进备份）。

## 2. 改动文件

**Core**（`crates/xy-reader-core/src/explore/`，一模型/端口/用例一文件）
- 模型：`explore_entry.rs`、`explore_category.rs`、`explore_book.rs`、`explore_book_page.rs`、`explore_source_edit.rs`；
- 端口：`ports/explore_repository.rs`；
- 用例：`usecases/load_explore_entries.rs`、`load_explore_categories.rs`、`load_explore_books.rs`、`set_explore_source_pinned.rs`、`update_explore_source.rs`；
- 修改：`src/lib.rs`、`src/source/ports/book_source_repository.rs`（`set_manual_order`/`set_source_pinned`）、`src/search/book_search_result.rs`（`source_key` 透传预留 VS-20）。

**Data**（`crates/xy-reader-data/src/explore/`）
- 新增 `explore_cache_store.rs`、`explore_source_port.rs`、`fixture_explore_source.rs`、`repository.rs`（含 3 个单元测试）、`mod.rs`；`src/lib.rs` 导出；
- 修改 `src/source/source/source_store.rs`、`src/source/repository/source_repository.rs`、`src/search/discovery_fixture.rs`。

**Platform**（`crates/xy-reader-platform/src/database/`）
- 新增 `migrations/0010_create_cache_entries.sql`、`stores/explore_cache_store.rs`；`migrations/mod.rs` 注册 version 10；`stores/mod.rs`、`stores/source_store.rs` 单事务置顶；`tests.rs` 及 Host 既有测试 schema 断言同步为 10。

**Feature**（`crates/xy-reader-feature/src/explore/`）
- 新增 `mod.rs`、`feature.rs`、`state.rs`；`src/lib.rs` 导出 `ExploreFeature`/`ExploreState`/`ExploreBooksState`/`ExploreStatus`；`BOOK_PAGE_SIZE=2` 对齐夹具分页验收。

**Host**
- `src/bootstrap.rs`：装配 `DefaultExploreRepository(SourceStore+FixtureExploreSource+ExploreCacheStore+Clock)`、`ExploreFeature`、`HostFixtureOptions`、示例源一次性 seed；
- `src/lib.rs`：`HostFixtureOptions`、`open_in_memory_with_fixture_options`、`open_with_viewport_and_fixture_options`、`explore()/explore_mut()/fixture_options()`；
- 新增集成测试 `tests/o_explore.rs`（6 项）。

**App（`apps/reader-slice`）**
- UI：新增 `ui/explore_ui.slint`、`ui/pages/DiscoverPage.slint`、`ui/pages/ExploreBooksPage.slint`；修改 `ui/app.slint`（导入并显式导出 `ExploreUi`/模型类型，新增路由 13/14 两行并删除空行保持 **819 行**）、`ui/components/AppNavigation.slint`（第二项「发现/探」）、`ui/pages/SearchPage.slint`（返回标签绑定）；
- Rust：`src/navigation.rs`（`Route::Discover=13/P2`、`Route::ExploreBooks=14/S2`、`TopDestination::Discover=1`、`DetailOrigin::Discover`）、`src/app_state.rs`、`src/form_state.rs`（`DiscardExploreSource`）、`src/main.rs`（Binder 注册、夹具开关）、`src/shell/window.rs`（`SavedNavigation`/`window-state.conf` 增 `explore_source_id/explore_category_key`，`DetailOrigin::Discover=4`，返回/前进与关闭采集）、`src/bindings/{mod.rs,explore.rs,restore.rs,search.rs,source.rs,confirm.rs}`；
- `bindings/restore.rs` 支持 code 13/14 与 `DetailOrigin::Discover`：详情栈恢复为 `[Shelf, Discover, ExploreBooks, BookDetail]`，缺字段/缺源/缺分类回落 Discover 并显示错误提示；`window.rs` 快捷键 13 返回处理编辑弹层/回书架，14 关闭书单。
- `tools/ui_gate.py` 上限 819 已对齐（无改动）。

## 3. 接口与迁移登记

- Core 新增：`ExploreEntry { source_id, name, source_type, source_url, explore_url, comment, group_names, is_pinned, is_enabled, is_explore_enabled }`、`ExploreCategory`、`ExploreBook`、`ExploreBookPage`、`ExploreSourceEdit`、`ExploreRepository`、`LoadExploreEntries`、`LoadExploreCategories`、`LoadExploreBooks`、`SetExploreSourcePinned`、`UpdateExploreSource`；
- `BookSourceRepository` / `SourceStore` 新增 `set_manual_order(source_id, manual_order)` 与 `set_source_pinned(source_id, pinned) -> i64`；Platform 单事务取全表 `MIN(manual_order)` 与 `SOURCE_PIN_BASE` 比较后减一，取消写 0，只改 `manual_order` 不改 `updated_at`，未知 id 返回 `InvalidInput`；
- Data 内部新增 `ExploreSourcePort`（`FixtureExploreSource` 只接受 `fixture://`；空 URL→「该源未配置发现入口」，其他 scheme→「发现源适配器尚未接入」）、`ExploreCacheStore`（get/put/touch/delete）；
- 迁移：`0010_create_cache_entries.sql`，`cache_entries(key TEXT PRIMARY KEY NOT NULL, value TEXT, expires_at INTEGER DEFAULT 0, created_at INTEGER NOT NULL, last_accessed_at INTEGER NOT NULL)`；未加入备份 `DATASETS`；
- 字段扩展说明：`ExploreEntry` 增加 `comment` 以支撑发现页编辑表单四字段（名称/备注/分组/探索开关）；`BookSearchResult` 增加 `source_key` 为 VS-20 共用预留；均在规范同步中登记。
- 文档同步：`XY-ARCH-005`（§2.1/2.2/3/4.1/4.2/5）、`XY-ARCH-008`（§4.3/11.1）、`XY-SPEC-003`（§2.12/2.13）、`XY-SPEC-006`（§2.6）、`XY-SPEC-007`（§7.2）、`XY-PLAN-006`（§2/3/4 状态）、`XY-IMPL-020`（行数补充）。

## 4. 测试与构建证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` / `cargo fmt --manifest-path apps/reader-slice/Cargo.toml -- --check` | 通过 |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --no-fail-fast` | 通过（25 个 test target，**78 passed / 0 failed**；含新增 Data 3 项、Host `o_explore` 6 项） |
| `cargo test --manifest-path apps/reader-slice/Cargo.toml` | 通过（**12 passed / 0 failed**） |
| `cargo check --manifest-path apps/reader-slice/Cargo.toml` / `cargo build` | 通过 |
| `python3 tools/ui_gate.py` | 通过：`app.slint=819 行; errors=0 warnings=1`（警告为 819 行已达冻结上限） |

新增自动化覆盖：
- Data `explore::repository::tests`：缓存命中/touch/过期/强制刷新；刷新失败保留旧缓存并报错；夹具 `page_size=2` 两页/末页、未知源/分类 `InvalidInput`、空 `explore_url`/未接入 adapter `ContentUnavailable`；
- Host `o_explore`：默认空态；示例源一次性 seed 与重启不重复；seed 标记存在且空源库不复活；仅 enabled+explore 源、分组筛选/选项；置顶/取消置顶排序与 `updated_at` 不变（`SOURCE_PIN_BASE-1`/0）、未知源 `InvalidInput`；`UpdateExploreSource` 保持 `source_url/is_enabled`、同步分组并重载入口；空入口/未接入/未知分类错误；源禁用后刷新书单/分类失败保留旧数据并标 stale；
- App 既有 12 项单测（导航 15 Route/0..=14 连续、`active_destination` 发现归属包含 Discover/ExploreBooks/Search 及发现详情）。

## 5. 界面实测（Xvfb，`docs/test/evidence/vs-16/`）

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 720×520 空态 | 默认不 seed；显示搜索框/分组「全部」/空态「还没有可用的发现源」+「管理书源」，无横向溢出 | `xy_empty_720.png` |
| 720×520 有源 | seed 开关写入「星阅示例源」，来源/分组「示例」/操作按钮完整 | `xy_seed_720.png` |
| 720×520 展开分类 | 手风琴展开加载 3 个分类 Chips，边框高亮，无溢出 | `xy_seed_expanded_720.png` |
| 720×520 书单第一页 | 2 本书卡片（书名/作者/两行简介/来源/类型），页脚「加载更多 第 1 页 · 已加载 2 本 · 可加载更多」 | `xy_books_720.png` |
| 720×520 加载更多 | 3 本书，页脚「已到底 第 2 页 · 已加载 3 本」，不再显示加载更多 | `xy_books_more_720.png` |
| 720×520 详情与返回 | 点书进详情返回标签「← 发现」；返回回书单保留 2 本分页状态；再返回发现保留源展开与分类 | `xy_detail_720.png`、`xy_back_books_720.png`、`xy_back_discover_720.png` |
| 720×520 书单路由恢复 | `window-state.conf` `route=14 + explore_source_id + explore_category_key` 重启恢复至书单第一页 | `xy_restore_books_720.png` |
| 960×700 Expanded | 左侧 320px 来源栏（标题/搜索/分组/源卡片）+ 右侧分类内容栏（源名/刷新分类/分类 Chips/说明），顶部对齐无大段留白 | `xy_wide_960.png` |
| 1280×800 Large | Rail 展开侧栏；发现仍为来源栏 + 分类内容双栏 | `xy_wide_1280.png` |
| 跨断点状态保留 | 1280×800 缩至 720×520 后源仍选中并展开显示分类 Chips | `xy_resize_720.png` |

> 其余交互验证方式：源置顶/编辑、搜索返回、刷新失败保旧由 Host `o_explore` 与既有 Search Binder 复用路径覆盖；未逐项保留点击截图。`DiscoverPage` 右栏初版因 `VerticalLayout` 默认分布出现大段留白，已加 `alignment: start` 修复并重截 `xy_wide_960/1280.png`。

## 6. 已知边界与不做项

1. 发现源只提供 `fixture://` 夹具适配；真实网络/JS 规则发现源、超时/取消/并发去重留给源适配阶段（`XY-ARCH-010`），不伪造数据。
2. 源删除/禁用/登录、规则调试、P2 右上 M3 8 项筛选与当前筛选副标题不在 VS-16；发现页编辑仅暴露名称/备注/分组/探索开关。
3. 示例源一次性写入依赖 `HostFixtureOptions.seed_sample_source`（UI 壳仅 `XINGYUE_SLICE_SEED_SAMPLE=1` 开启）；默认启动空源库显示空态。VS-16 无书源删除用例，删除后不复活由 `bootstrap.sample_source_seeded` 标记分支与空源库+已标记测试锁定。
4. `cache_entries` 不进备份；`content_cache_entries` 与 `CacheRepository` 本切片未改动。
5. `R2-02` 根壳页面模型分组仍未完成（`app.slint` 819 行冻结）；后续 VS-17 新增页面前必须先完成拆壳，否则不得继续加根属性/回调。
6. `ExploreEntry.comment` 与 `BookSearchResult.source_key` 为跨切片/表单支撑的字段扩展，已写入规范同步；`source_key` 目前仅透传，VS-20 搜索链路再消费。

## 7. 复核结论

- 边界：Core/Data/Feature/UI 分层与 `XY-ARCH-005/007/008` 一致；Feature 未直接调用 `UpdateBookSource` 内部逻辑；UI 未引入 Platform/`xy-text` 直接依赖（`ui_gate.py` 0 error）；
- 数据：迁移仅追加 `0010`，表为非权威派生缓存，列/默认值/TTL/失败保留与 `XY-SPEC-006/007` 同步；权威表与备份边界未变；
- 行为：空态可达、失败保留旧数据、一次性 seed 防复活、置顶事务原子且不改 `updated_at`、分页 `page_size=2` 两页可实测、宽屏双栏与跨断点保留均满足 VS-16 验收；
- 结论：**VS-16 单切片闭环完成，可进入 VS-17 前置 `R2-02` 根壳拆分**；遗留项见 §6。

## 第十批补充（2026-12-28，OBS-036）

- `SourceStore` 新增 `list_book_source_group_names_all` 批量分组查询，SQLite 实现单次 JOIN 聚合，发现/书源仓储列表消除逐源 N+1 分组查询。
- 发现分类/书单拉取成功但派生缓存写入失败时不再拖垮操作，返回实时结果并记录诊断日志；追加下一页按 `detail_key` 去重，辅助逻辑拆入 `paging.rs` 控制旧文件行数。
- 置顶/更新发现源写库成功后若列表重载失败，保留旧列表、标 stale 并提示「已保存…但刷新发现源列表失败」，不再把已成功写库的操作谎报为失败；重载反馈封装拆入 `write_feedback.rs`。
