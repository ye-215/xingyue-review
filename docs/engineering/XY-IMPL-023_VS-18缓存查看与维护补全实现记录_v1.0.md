# XY-IMPL-023：VS-18 缓存查看与维护补全实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-023 v1.0 |
| 日期 | 2026-12-25 |
| 切片 | VS-18 缓存查看与维护补全（P1，主路径 E2） |
| 依据 | `XY-PLAN-006 v1.1 §4 VS-18`、`XY-PLAN-007 v1.3 §3`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-011 v1.0`、`XY-SPEC-003 v1.4`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-004 v1.2 §4.2`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`XY-AUDIT-001 §8`、`XY-IMPL-019` |
| 结论 | `CacheRepository` 统计/清理、维护页缓存概览/分 kind 明细/按范围清理/全量清理/二次确认、06-2 回归保留全部闭环；无新表、无新迁移（schema 仍 v11）；自动化测试 89/227/12 通过，`ui_gate.py` 通过（`app.slint=630`，上限 760）；Xvfb 720×520 / 960×640 / 1280×800 实测通过，证据 `docs/test/evidence/vs-18/` 共 13 张 |

## 1. 范围与交付

- **Core 缓存域**：新增 `crates/xy-reader-core/src/cache/`，一文件一模型/端口/用例：`CacheKind`（Chapter/Image/Audio/Video/Article/Other）、`CacheKindSummary`、`CacheOverview`、`CacheClearResult`、`CacheRepository` 端口、`LoadCacheOverview` / `ClearCache` 用例；`ClearChapterCache` 改为持有 `Arc<dyn CacheRepository>` 并委托 `clear(Some(Chapter))`，不维护第二套清理逻辑。
- **统计口径**：`overview()` 遍历 `CacheStore::list_all_cache_entries()` 聚合 `total_entries` / `total_bytes` / 固定顺序 6 行 `by_kind` / `latest_accessed_at`；`byte_size` 聚合前 `max(0)` 再转 `u64` 并饱和累加；未知 `kind` 归 `Other`；不读取 Blob 文件内容、不写库。
- **清理口径**：`clear(None)` 清全部条目；`clear(Some(kind))` 按 kind 清理，`Some(Other)` 返回 `InvalidInput("未知缓存类型仅展示，不能单独清理")`；逐条**先删 Blob 文件（NotFound 视为成功）→ 再删 `content_cache_entries` 行**；任一步失败立即停止并保留该行，返回 `ReadingError::Storage`（含阶段与 `cache_key`），成功才累计 `cleared_entries/freed_bytes`。
- **只清缓存**：统计/清理仅操作 `content_cache_entries` 与缓存 Blob 目录，不触碰 `cache_entries`（Explore KV）及书架、进度、书签、书源、规则、会话、设置等用户表。
- **Feature/Host**：`MaintenanceFeature` 新增 `cache_overview/cache_status/cache_message/cache_error` 与 `refresh_cache_overview()` / `clear_cache(kind)` / `clear_chapter_cache()`（兼容委托）；`confirm_restore` 保留 06-2 降级逻辑并在恢复后重载概览；Host `bootstrap.rs` 装配 `DefaultCacheRepository::new(cache_store, blob_port)` 并注入维护功能。
- **维护页 UI**：`MaintenancePage.slint` 新增「缓存概览」卡（总条目/总占用/最近访问、说明、空态/错误/成功消息、刷新概览、清理全部缓存）与分 kind 明细行（名称、条数、占用、最近访问本地时间；5 类可清理，`Other` 行显示「仅展示」）；清理前统一走 `PendingConfirm::ClearCache { kind }` + 全局 `ConfirmDialog`；阅读页离线缓存弹层说明引导至「设置与维护 → 缓存概览」，其章节快速清理改为复用同一确认框与 `ClearCache`。
- **06-2 复核**：`XY-AUDIT-001 §8`/`XY-IMPL-019` 已关闭；本轮未重复“修复”，保持 `confirm_restore` 恢复成功后若清缓存失败则写 `backup_message` 降级提示与 `last_error`，并重跑回归测试 `restore_succeeds_with_warning_when_cache_clear_fails` 通过。

## 2. 改动文件

**Core**（`crates/xy-reader-core/src/`）
- 新增 `cache/{mod.rs,cache_kind.rs,cache_kind_summary.rs,cache_overview.rs,cache_clear_result.rs}`、`cache/ports/{mod.rs,cache_repository.rs}`、`cache/usecases/{mod.rs,load_cache_overview.rs,clear_cache.rs}`；
- 修改 `reader/usecases/clear_chapter_cache.rs`（委托 `CacheRepository::clear(Some(Chapter))`）；`lib.rs` 导出新模型、端口与用例。

**Data**（`crates/xy-reader-data/src/`）
- 新增 `cache/{mod.rs,cache_repository.rs}`：`DefaultCacheRepository { store: Arc<dyn CacheStore>, blobs: Arc<dyn BlobStore> }`；`overview` 聚合、`clear` 两阶段清理与显式错误映射（`DataError::Blob/Storage/Source` → `ReadingError::Storage`，`Invalid` → `InvalidInput`，清理路径不复用 `into_reading_error`）；
- 修改 `reader/source/cache_store.rs`（`CacheStore` 新增 `list_all_cache_entries`）、`reader/repository/content_cache_repository.rs`（`clear_chapter_cache` 委托 `DefaultCacheRepository::clear(Some(Chapter))`）；`lib.rs` 导出。

**Platform**（`crates/xy-reader-platform/src/database/stores/cache_store.rs`）
- `SqliteReaderStore` 实现 `list_all_cache_entries`（`SELECT ... FROM content_cache_entries ORDER BY kind, cache_key`）；无迁移、无 schema 变更。

**Feature**（`crates/xy-reader-feature/src/`）
- `settings/maintenance.rs`：新增 `CacheStatus { Idle, Ready, Empty, Error }`（从 feature 根导出）；`MaintenanceState` 增 `cache_overview/cache_status/cache_message/cache_error`；`load()` 顺带刷新概览；`refresh_cache_overview()` 失败保留旧概览并设 `cache_error`；`clear_cache()` 成功设成功消息并重新加载概览，失败清成功消息、设可读错误、尽力重载真实剩余概览且不写 `last_error`；`format_bytes` 输出 B/KB/MB/GB；
- `settings/mod.rs`、`src/lib.rs` 导出同步。

**Host**
- `src/bootstrap.rs`：新增 `cache_repo = Arc::new(DefaultCacheRepository::new(cache_store.clone(), blob_port.clone()))`；`MaintenanceFeature::new(LoadCacheOverview, ClearCache, CreateBackup, RestoreBackup, LatestBackup, ExportDiagnosticReport)`；
- 新增 `tests/q_cache_maintenance.rs`（3 项）；`cache_repository.rs` 内置单测 2 项。

**App（`apps/reader-slice`）**
- UI：`ui/pages/MaintenancePage.slint`（缓存概览与分 kind 行、`CacheKindRow` 结构体、条件布局避免空态占位）、`ui/page_ui.slint`（`MaintenanceUi` 属性 7→12、回调 8→11，新增均在现有 global 内）、`ui/app.slint`（623→**630 行**，仅接线新属性/回调）、`ui/pages/ReaderPage.slint`（离线缓存弹层文案引导 + 说明）；
- Rust：`Cargo.toml` 增 `chrono = "0.4"`（本地时间格式化）；`src/form_state.rs`（`PendingConfirm::ClearCache { kind: Option<CacheKind> }`）、`src/bindings/confirm.rs`（`confirm_clear_cache`）、`src/bindings/maintenance.rs`（概览/明细投影、刷新、分类/全量确认、失败与成功反馈、阅读页章节清理确认）、`src/ui_model.rs`（`MaintenanceUi` 新属性/回调转发）。

## 3. 接口登记

- **模型**：`CacheKind`（`ALL` 固定 6 类、`PERSISTED` 5 类；`as_str()` 对 `Other` 返回 `None`；`from_stored()` 未知归 `Other`；`from_code()` 解析 6 码；`label()` 中文名；`is_clearable()`）；`CacheKindSummary { kind, entry_count, byte_size, last_accessed_at }`；`CacheOverview { total_entries, total_bytes, by_kind, latest_accessed_at }`；`CacheClearResult { cleared_entries, freed_bytes }`。
- **端口**：`CacheRepository::overview()`、`CacheRepository::clear(Option<CacheKind>)`；Data 内部 `CacheStore::list_all_cache_entries()`（仅新增查询方法）；`ContentCacheRepository` 保持内容缓存读写与 `clear_chapter_cache` 兼容入口。
- **用例**：`LoadCacheOverview::execute()`、`ClearCache::execute(Option<CacheKind>)`、`ClearChapterCache::execute()`（委托章节清理）。
- **Host/Feature 命令**：`MaintenanceFeature::refresh_cache_overview()`、`clear_cache(Option<CacheKind>)`、`clear_chapter_cache()`；`MaintenanceState` 字段见 §2。
- **数据/迁移**：无新表、无新迁移，schema 最新仍 **v11**；`content_cache_entries` 与缓存 Blob 目录不进备份；`cache_entries` 不统计/不清理。
- **文档同步**：`XY-SPEC-003 §2.12`、`XY-ARCH-005 §2.6/§3/§4.1/§4.2/§5/§7`、`XY-SPEC-006 §2.6`、`XY-ARCH-007` 域目录表、`XY-ARCH-008 §11.1`、`XY-DESIGN-006 §7`、`XY-AUDIT-002 §8`、`XY-IMPL-020 §13`、`XY-ENG-002`、`XY-PLAN-006`、`XY-PLAN-007`、`XY-OVERVIEW-001`、索引升 v4.32、`README.md`。

## 4. 测试与构建证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`（根）与 `apps/reader-slice` `cargo fmt --all --check` | 通过 |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host` | **89 passed / 0 failed**（较 VS-17 的 84 新增 5 项：Host `q_cache_maintenance` 3 项 + Data 单测 2 项） |
| `cargo test --workspace` | **227 passed / 0 failed**（与五 crate 增量一致） |
| `cd apps/reader-slice && cargo test` | **12 passed / 0 failed** |
| `cargo build`（根）与 `cd apps/reader-slice && cargo build` | 通过（根构建仅既有 `s3-render` 未处理警告，与本切片无关） |
| `python3 tools/ui_gate.py` | 通过：`app.slint=630 行；errors=0 warnings=0`（上限 760） |

新增/更新的自动化覆盖：
- Host `cache_overview_and_category_clear_only_touch_target`：chapter/article/image/未知 `mystery` 混合，验证总条数/总字节、6 行固定顺序、`Article` 与 `Other` 精确值、最近访问取最大值、清理 image 只影响 image 且反馈含“未受影响”；
- Host `clear_all_cache_keeps_user_tables_and_explore_cache`：seed 书架/进度/书签/替换规则/阅读会话与 `cache_entries` KV；`Some(Other)` 报错且不清；全量清理后 `content_cache_entries` 与缓存 Blob 清空，用户表与 `cache_entries` 行数/内容不变；空缓存再清返回 0 条；
- Host `clear_cache_failure_keeps_row_and_reports_readable_stage`：两条音频按 `fetched_at` 先删成功项再遇 `relative_path` 指向目录的失败项；断言错误含 key 与「删除缓存文件阶段」、前项已删、失败行保留、`cache_message=None`、`cache_error` 可读、概览剩 1 条/10 字节；
- Data 单测 `overview_aggregates_negative_sizes_to_zero_and_unknown_to_other`、`clear_maps_blob_failure_to_storage_and_keeps_row`；
- 既有 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（06-2）随全量测试复跑通过；`MaintenanceFeature::confirm_restore` 恢复成功后重载缓存概览。

## 5. 界面实测（Xvfb `:100` + Openbox，`docs/test/evidence/vs-18/`）

> 环境：独立 `Xvfb :100 -screen 0 1920x1080x24 -nolisten tcp` + `openbox`，数据目录 `/tmp/vs18-demo`，`import -window <id>` 截图；容器系统时区为 UTC，`chrono::Local` 按系统本地时区显示的最近访问时间在截图中为 05:xx（东八区用户环境会显示本地时间）。测试数据：`content_cache_entries` 6 类条目（chapter/article/image/audio/video/未知 kind）与 1 条 `cache_entries` KV，以及后续注入的失败音频条目。

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 1280×800 空缓存 | 概览「共 0 条 · 占用 0 B · 暂无缓存」，空态提示紧凑，「清理全部缓存」禁用，无占位空白 | `01_maintenance_1280_empty.png` |
| 720×520 空态与滚动 | 空态卡片紧凑、无横向溢出；向下滚动可达诊断/备份/功能入口底部 | `02_maintenance_720_empty.png`、`03_maintenance_720_scrolled.png` |
| 720×520 带数据 | 概览「共 6 条 · 占用 18.2 KB · 最近访问 …」，分 kind 行按章节/图片/音频/视频/文章/其他顺序；`其他` 行显示「仅展示」；滚动可见视频/文章/其他与诊断 | `04_maintenance_720_rows.png`、`05_maintenance_720_rows_scrolled.png` |
| 1280×800 分类清理确认 | 点章节「清理」弹出 `ConfirmDialog`「确认清理缓存？」，说明「仅清缓存文件与记录，不影响用户数据且不可恢复」；取消后数据不变 | `06_confirm_chapter_1280.png`、`07_cancel_1280.png` |
| 1280×800 分类清理成功 | 章节变为 0 条/0 B/从未访问，概览剩 5 条，绿色成功消息含清理条数/释放字节/「书架、进度、书源、订阅与设置均未受影响」 | `08_chapter_cleared_1280.png` |
| 1280×800 全量清理确认 | 确认框文案切换为「将清理全部缓存文件与缓存记录…」 | `09_confirm_all_1280.png` |
| 960×640 带数据 | 内容区宽屏居中、概览与多行明细完整，滚动可达底部 | `10_maintenance_960_rows.png` |
| 1280×800 带数据 | 7 条数据（含 2 条音频与 1 条未知 kind）、6 行全部可见，字节/条数/最近访问与 DB 一致 | `11_maintenance_1280_rows.png` |
| 720×520 音频清理确认 | 点音频「清理」弹出同一确认框，分类文案为「该类」 | `12_confirm_audio_720.png` |
| 720×520 清理失败 | 注入 `audio:blocked`（`relative_path` 指向目录）后确认清理：显示红色错误「清理音频缓存失败：…（删除缓存文件阶段，key=audio:blocked）…」，无成功消息；概览仍 7 条/19.2 KB、音频仍 2 条/5.0 KB，失败行保留 | `13_clear_audio_failed_720.png` |
| 空态修复复测 | 实测曾发现 `visible:false` 的分 kind 行仍占位导致空态后大段空白，改为 `if root.cache-has-overview && !root.cache-empty : VerticalLayout` 条件布局后重测空态紧凑（`01`/`02`） | `01`、`02` |
| 刷新概览 | 外部写入/删除缓存后点「刷新概览」，条数与音频字节即时更新，错误提示在下次刷新成功后清除 | 由 `04`→`11` 与失败重测过程佐证（未单列截图） |

> 证据目录 `docs/test/evidence/vs-18/` 共 13 张；`audio:blocked` 失败场景与 `clear_cache_failure_keeps_row_and_reports_readable_stage` 的注入语义一致。

## 6. 自查与复核

- **边界**：`core/cache/` 一文件一模型/端口/用例（`XY-ARCH-007`）；`feature/settings` 仅依赖 Core 用例/端口，未直连 SQL/Platform；UI 仅经 Host/Feature 与 Binder 调用；无新增 Platform/`xy-text` 直连；无 `let _ =` 吞错；`MaintenanceUi` 新字段归并到既有 global，`app.slint` 630 行低于 760。
- **数据**：无新表/迁移，schema v11；仅操作 `content_cache_entries` + Blob；`cache_entries` 与用户表不受影响；备份清单未变。
- **行为**：概览统计/固定行序/未知 kind 兜底/负字节归零、单类只影响目标、全量清空、`Some(Other)` 拒绝、空缓存全量返回 0、失败保留行并带阶段/key、Feature 失败不假成功并重载真实概览、二次确认与取消、06-2 恢复降级提示均有自动化或界面实测覆盖。
- **文档**：上位架构/接口/数据库/计划/设计与索引 README 已同步；未新增 Route 或页面编号，`Maintenance` 仍为 11。

## 7. 已知边界与不做项

1. **统计范围**：只统计 `content_cache_entries` + Blob 大小（取 DB `byte_size`，负值按 0 计），不扫描文件系统实际占用；`cache_entries`（Explore KV）不统计、不清理，是否并入另议。
2. **`Other` 未知类型**：仅聚合展示，不能单独清理（`Some(Other)` → `InvalidInput`）；全量清理会随全部条目一并处理未知 kind 行。
3. **失败语义**：清理按 `fetched_at DESC`（单类）或 `kind, cache_key`（全量）逐条执行，失败即停；此前已删条目不可回滚、不计入失败结果；UI 重载真实剩余概览，不显示成功消息。错误条为单行省略显示（保留前缀、阶段与 key，窄宽度尾部截断）。
4. **时间显示**：最近访问按系统本地时区 `YYYY-MM-DD HH:MM` 格式化；无记录显示「从未访问」；不是跨时区统一东八区。
5. **不做**：缓存配额/自动淘汰（LRU/TTL 后台清理）、离线整书下载管理、文件管理页面、`cache_entries` 清理（P2/另议）；S20 仅覆盖「清理缓存需二次确认」子集，不宣称 S20 全量。
6. **阅读页入口**：离线缓存弹层仍提供「清理全部章节缓存」快捷入口（复用统一确认框与 `ClearCache`）；完整分类统计/清理统一在维护页。

## 8. 复核结论

- **VS-18 单切片闭环完成，可进入 VS-19「应用外观基础设置」**；已知边界与不做项见 §7。

## 9. 后续口径同步（2026-12-28，`XY-PLAN-021 §9`，GAP-068/081/082）

- **清理按钮禁用**：`CacheKindRow` 增加 `enabled`，按 `is_clearable && entry_count > 0` 投影；分 kind 行为 0 条时「清理」按钮禁用，`Other` 仍显示「仅展示」；概览加载失败/刷新中保留旧 rows，不清空。投影逻辑迁入 `bindings/maintenance_cache_rows.rs` 并补单测。
- **诊断卡高度**：诊断卡由 104px 调整为 128px（有 `diagnostics-message` 时再 +28px），确保标题、说明、消息与 38px「导出诊断」按钮在卡内不越界。
- **当前章缓存状态**：阅读缓存浮层当前章不再使用 `ChapterContent.cached && chapter_cache_entries > 0` 门控，改由 `CacheRepository::chapter_cached(book_id, chapter_id)` 按真实章节缓存键查询；清理成功/失败后均按当前键投影，区分已缓存/未缓存/状态暂不可用/未加载。
- **安全错误口径**：§7 第 3 条所述 UI 错误条保留 key/阶段为 VS-18 当时口径；经第二批 GAP-011 起 UI 仅显示动作级安全中文，内部 `ReadingError` 仍保留 key/阶段用于诊断日志，`q_cache_maintenance` 断言已同步。

## 10. 后续口径同步（2026-12-28，`XY-PLAN-021 §10`，GAP-069）

- 维护页缓存概览/清理、阅读缓存浮层刷新改后台任务 + `cache_busy` + `cache/cache_clear` 代次，`MaintenanceUi`/`MaintenancePage` 增 busy 禁用与“正在读取缓存概览…”空态；`features/settings/maintenance.rs` 拆出 `maintenance_tasks.rs`（≤400）保留旧同步测试入口；`confirm_restore` 内部缓存清理保留同步语义；真实 UI/大缓存待复核。

## 第十批补充（2026-12-28，OBS-040/042）

- 维护页顶部错误条/入口提示条改为固定 44px 高度 + `word-wrap` 两行展示，去除 `overflow: elide` 单行截断；缓存卡错误/成功条改为 40px 换行并随内容增高卡片。
- 缓存清理部分失败语义与 `XY-IMPL-007` 一致：`failed_entries > 0` 时保持旧缓存概览不误判成功，显示已清理/剩余失败条数；补集成测试覆盖部分失败统计与安全文案。
