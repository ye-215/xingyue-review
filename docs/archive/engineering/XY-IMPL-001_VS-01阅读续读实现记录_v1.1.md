# XY-IMPL-001：VS-01「阅读续读」实现记录 v1.1

> 性质：垂直切片实现记录（与 `XY-ARCH-006 v1.0` 设计对应）
> 依据：`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ENG-001 v1.0`、`XY-SPEC-007 v2.0`、`XY-ARCH-006 v1.0`
> 切片：主路径 C「阅读续读」
> 日期：2026-12-24
> 相对 v1.0：补齐 `xy-text` 排版分页适配、页/字符偏移映射、Feature 翻页控制与只读 `ReaderUiState`

---

## 0. 本轮结论

VS-01 采用**重设新基线**方式，新建独立分层 crate 实现 Core → Data → Platform → Feature → Host 的完整可测试闭环，不修改现有 `xy-storage` 与 `apps/android` 旧壳，避免破坏 Alpha.12 现有功能。

已实现范围：

- 新数据基线迁移 `0001_reader_slice_baseline`；
- 书架只读列表、打开续读、章节正文缓存/回源、排版分页与页/字符偏移映射、进度保存与重启恢复；
- 锚点恢复优先级、偏移 clamp、旧时间戳防覆盖、失败不写坏进度、清缓存保留进度、删书级联；
- Feature 翻页/上一页、当前页文本切片、UI 只读快照；
- Host 端到端集成测试。

尚未接入：旧 Slint 壳与旧 `apps/android` 阅读页。当前 UI 契约已由 `ReaderUiState` 固定，但 Slint 组件与路由还没接线。

---

## 1. 分层落地

| 层 | Crate | 内容 |
|---|---|---|
| Core | `crates/xy-reader-core` | `Book`/`Chapter`/`ReadingAnchor`/`ReadingProgress`/`ChapterContent`；`BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`ChapterContentPort`、`ContentCacheRepository`、`Clock`；`LoadBookshelf`、`ResumeReading`、`LoadChapter`、`SaveReadingProgress`；锚点规则与偏移 clamp |
| Data | `crates/xy-reader-data` | `ReaderStore`/`BlobStore`/`ChapterSourceAdapter` 数据端口；三个仓储实现；`ChapterContentService`（缓存命中/回源/尽力写缓存）；`ContentCacheRepositoryImpl` |
| Platform | `crates/xy-reader-platform` | `SqliteReaderStore`（新基线迁移与 SQL）、`FileBlobStore`（缓存目录文件）、`SystemClock`、`TextChapterLayout`（基于 `xy-text` 的页/字符偏移映射） |
| Feature | `crates/xy-reader-feature` | `BookshelfFeature` 状态；`ReaderFeature` 状态机（打开、续读、翻页/切章、偏移、保存、后台 flush、清缓存、重试）；`ReaderUiState` 只读快照 |
| App Host | `crates/xy-reader-host` | `ReaderSliceHost` 统一装配；端到端测试 |

依赖方向：`Host → Feature/Platform/Data → Core`；Feature 不依赖 Data/Platform 具体实现，Core 不依赖任何持久化细节。

---

## 2. 数据基线决策

迁移版本：`0001_reader_slice_baseline`（`schema_migrations` 记录，新库自动执行，重复打开幂等）。

为满足 `books.source_id` / `books.series_id` 外键，同时保持 C 切片最小数据集，基线包含：

- `book_sources`（最小完整源表，供 FK 使用）；
- `book_series`（供 FK 使用）；
- `books`、`chapters`、`read_progress`、`content_cache_entries`。

未纳入：`app_settings`（C 不提供设置 UI，阅读默认值由代码常量给出）、`bookmarks`/`groups`/`reading_sessions` 等其它域表。

关键约束落地：

- 全部实体 `TEXT` 主键，UUIDv7；
- `chapters`：`UNIQUE(book_id, chapter_index)` + 部分唯一 `(book_id, url) WHERE url <> ''`；
- `read_progress.book_id` 主键，FK `books(id) ON DELETE CASCADE`；`chapter_id` FK `chapters(id) ON DELETE SET NULL`；
- `read_progress` 只存章节定位与 `chapter_offset`，不存页码；
- `content_cache_entries` 与正文文件独立于用户表，清理只作用 `kind = 'chapter'`；
- 保存进度单条 upsert；缓存写入与进度保存分离。

---

## 3. 关键行为

### 3.1 续读定位

`resolve_reading_anchor` 按以下顺序：

1. `chapter_id` 命中当前目录 → 使用；
2. 否则 `chapter_url` 非空且命中 → 使用（支持目录重排/插入）；
3. 否则 `chapter_index` clamp 到 `[0, chapter_count - 1]`；
4. 无进度 → 第一章、偏移 0；
5. 目录为空 → `EmptyBook` 空态，不写进度。

章节偏移加载正文后再次 clamp 到 `[0, chapter_chars]`。

### 3.2 保存与失败保护

- `ReadingProgressRepository::save_progress` 在存储事务里比较 `updated_at`：旧时间戳返回 `IgnoredStale`，不改旧值；
- 正文未加载成功时 `ReaderFeature::save_progress` 拒绝写入（`ContentUnavailable`），不会写空进度；
- 切章先加载成功再提交；加载失败保留原章节、原偏移；
- 保存失败只记录 `last_save_error`，数据库旧进度保持不变；
- 切入后台/退出通过 `on_app_background(now_ms)` 触发同一保存边界。

### 3.3 缓存

- 缓存 key：`chapter:{book_id}:{chapter_id}`；文件路径 `chapters/<safe_key>.txt`；
- 命中：读 `content_cache_entries` + 文件正文（`cached = true`）；
- 未命中：调用 `ChapterSourceAdapter`，正文做 CRLF→LF 规范化，尽力写文件与元数据（`cached = false`）；缓存写失败不影响本次展示；
- 清缓存只删 `kind = 'chapter'` 的元数据与文件，不动 `books`/`chapters`/`read_progress`。

### 3.4 排版分页与 UI 快照

- Core 定义 `ChapterLayoutPort`，Platform 用 `xy-text` + 内置测试字库实现 `TextChapterLayout`；
- 规范化正文与排版行模型统一：逐行 trim、去空行、跳过与标题重复的首行、以 `\n` 连接；
- 排版结果转换为 `PageSpan { page_index, start_offset, end_offset }`，覆盖完整正文字符范围；
- `LoadChapter` 返回正文、页范围、当前页与当前偏移；
- Feature 维护运行时 `page`，翻页时把目标页起始偏移写回 `offset`；持久化仍只保存 `chapter_offset`，不存页码；
- `ReaderFeature::snapshot()` 输出 `ReaderUiState`：状态、书名/章节名、当前页/总页数、当前页文本、可翻页/可切章标记、保存状态与错误；UI 层不接触内容与排版内部结构。

---

## 4. 验收对照

| XY-ARCH-006 验收点 | 实现/测试状态 |
|---|---|
| 1 书架列表展示、点击进入阅读 | 🟡 Feature/Host：`BookshelfFeature`、`ReaderFeature::open` 与 `ReaderUiState` 已就绪；Slint 组件接线未做 |
| 2 无进度从第 1 章 offset=0 打开 | ✅ `bookshelf_and_first_open_work`、Core 单测 |
| 3 翻页/切章后退出重进恢复 | ✅ 排版分页 + 翻页偏移 + 保存 + 重启恢复：`page_navigation_maps_to_offset_and_resumes_after_restart`、`chapter_load_failure_keeps_old_chapter_and_progress`；Slint 视图未接 |
| 4 目录重排/插入后按 URL 定位 | ✅ `reordered_catalog_resumes_by_chapter_url` |
| 5 正文失败/空目录明确状态且不写坏进度 | ✅ `initial_load_failure_does_not_write_progress`、`empty_catalog_is_empty_state_without_progress`、`chapter_load_failure_keeps_old_chapter_and_progress` |
| 6 清正文缓存后进度仍在、重新加载回到原偏移 | ✅ `clear_cache_keeps_progress_and_reloads_content`（书签不在 C 切片范围，已不检查） |
| 7 阅读页/书架不直接访问 SQLite/文件/渲染 | ✅ 分层依赖与 Host 装配满足；UI 只通过 `ReaderUiState` 消费 |
| 8 旧时间戳不覆盖新进度 | ✅ `stale_progress_is_ignored` |
| 9 删除书籍级联清理进度 | ✅ `deleting_book_cascades_without_cache_side_effects_errors` + Platform 单测 |

---

## 5. 测试证据

命令：

```bash
cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host
```

结果：**22 passed, 0 failed**

- `xy-reader-core`：8 passed（锚点优先级、偏移 clamp、参数校验、空目录等）；
- `xy-reader-platform`：4 passed（迁移幂等、删书级联、页范围覆盖完整正文、页/偏移边界）；
- `xy-reader-host`：10 passed（书架/首开、重启续读、目录重排、清缓存、旧时间戳忽略、加载失败保护、空目录、删书级联、分页翻页与重启恢复）；
- `xy-reader-data` / `xy-reader-feature`：由 Platform 与 Host 测试覆盖。

---

## 6. 后续建议

1. **UI 接线**：以 `ReaderSliceHost` 作为新 App Host 接缝，把 `BookshelfFeature`/`ReaderFeature` 收到 `ReaderUiState` 的快照接到 Slint 书架与阅读页；在此之前旧 `apps/android` 保持现状。
2. **视图渲染**：Slint 阅读页按 `ReaderUiState.page_text` 或后续 `xy-render` 页图消费；进度继续只存字符偏移。
3. **迁移旧数据**：旧 `xy-storage` 的 `books/chapters/read_progress` 通过一次性适配导入新基线，不长期双写。
4. **下一切片**：按审计修订顺序推进 `VS-02 E1 基础阅读设置`，再进入 A/B/D/E2/P1。

---

## 7. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 记录 VS-01 新基线代码落地、分层结构、关键行为、验收对照与 19 项测试结果 |
| v1.1 | 2026-12-24 | 补齐 `xy-text` 排版分页适配、Feature 翻页与 `ReaderUiState`；测试更新为 22 项 |