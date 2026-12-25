# XY-IMPL-001：VS-01「阅读续读」实现记录 v1.0

> 性质：垂直切片实现记录（与 `XY-ARCH-006 v1.0` 设计对应）
> 依据：`XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0`、`XY-ENG-001 v1.0`、`XY-SPEC-007 v2.0`、`XY-ARCH-006 v1.0`
> 切片：主路径 C「阅读续读」
> 日期：2026-12-24

---

## 0. 本轮结论

VS-01 采用**重设新基线**方式，新建独立分层 crate 实现 Core → Data → Platform → Feature → Host 的完整可测试闭环，不修改现有 `xy-storage` 与 `apps/android` 旧壳，避免破坏 Alpha.12 现有功能。

已实现范围：

- 新数据基线迁移 `0001_reader_slice_baseline`；
- 书架只读列表、打开续读、章节正文缓存/回源、进度保存与重启恢复；
- 锚点恢复优先级、偏移 clamp、旧时间戳防覆盖、失败不写坏进度、清缓存保留进度、删书级联；
- Host 端到端集成测试。

尚未接入：旧 Slint 壳与旧 `apps/android` 阅读页（属于旧实现迁移/UI 适配，不在“重设新基线”内直接覆盖）。

---

## 1. 分层落地

| 层 | Crate | 内容 |
|---|---|---|
| Core | `crates/xy-reader-core` | `Book`/`Chapter`/`ReadingAnchor`/`ReadingProgress`/`ChapterContent`；`BookRepository`、`ChapterRepository`、`ReadingProgressRepository`、`ChapterContentPort`、`ContentCacheRepository`、`Clock`；`LoadBookshelf`、`ResumeReading`、`LoadChapter`、`SaveReadingProgress`；锚点规则与偏移 clamp |
| Data | `crates/xy-reader-data` | `ReaderStore`/`BlobStore`/`ChapterSourceAdapter` 数据端口；三个仓储实现；`ChapterContentService`（缓存命中/回源/尽力写缓存）；`ContentCacheRepositoryImpl` |
| Platform | `crates/xy-reader-platform` | `SqliteReaderStore`（新基线迁移与 SQL）、`FileBlobStore`（缓存目录文件）、`SystemClock` |
| Feature | `crates/xy-reader-feature` | `BookshelfFeature` 状态；`ReaderFeature` 状态机（打开、续读、切章、偏移、保存、后台 flush、清缓存、重试） |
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

---

## 4. 验收对照

| XY-ARCH-006 验收点 | 实现/测试状态 |
|---|---|
| 1 书架列表展示、点击进入阅读 | ✅ Feature/Host：`BookshelfFeature`、`ReaderFeature::open`；Slint 页面接线待旧壳迁移 |
| 2 无进度从第 1 章 offset=0 打开 | ✅ `bookshelf_and_first_open_work`、Core 单测 |
| 3 翻页/切章后退出重进恢复 | ✅ 偏移切换 + 保存 + 重启恢复：`save_and_resume_across_restart`、`chapter_load_failure_keeps_old_chapter_and_progress`；真实分页 UI 待排版适配 |
| 4 目录重排/插入后按 URL 定位 | ✅ `reordered_catalog_resumes_by_chapter_url` |
| 5 正文失败/空目录明确状态且不写坏进度 | ✅ `initial_load_failure_does_not_write_progress`、`empty_catalog_is_empty_state_without_progress`、`chapter_load_failure_keeps_old_chapter_and_progress` |
| 6 清正文缓存后进度仍在、重新加载回到原偏移 | ✅ `clear_cache_keeps_progress_and_reloads_content`（书签不在 C 切片范围，已不检查） |
| 7 阅读页/书架不直接访问 SQLite/文件/渲染 | ✅ 分层依赖与 Host 装配满足；UI 尚未接入 |
| 8 旧时间戳不覆盖新进度 | ✅ `stale_progress_is_ignored` |
| 9 删除书籍级联清理进度 | ✅ `deleting_book_cascades_without_cache_side_effects_errors` + Platform 单测 |

---

## 5. 测试证据

命令：

```bash
cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host
```

结果：**19 passed, 0 failed**

- `xy-reader-core`：8 passed（锚点优先级、偏移 clamp、参数校验、空目录等）；
- `xy-reader-platform`：2 passed（迁移幂等、删书级联）；
- `xy-reader-host`：9 passed（书架/首开、重启续读、目录重排、清缓存、旧时间戳忽略、加载失败保护、空目录、删书级联）；
- `xy-reader-data` / `xy-reader-feature`：由 Host 集成测试覆盖。

---

## 6. 后续建议

1. **UI 接线**：以 `ReaderSliceHost` 作为新 App Host 接缝，把 `BookshelfFeature`/`ReaderFeature` 状态机接到 Slint 书架与阅读页；在此之前旧 `apps/android` 保持现状。
2. **排版分页适配**：把 `xy-text` 分页结果通过 Core/Data 端口适配为页范围，再由 Feature 将当前页映射为字符偏移；进度继续只存字符偏移。
3. **迁移旧数据**：旧 `xy-storage` 的 `books/chapters/read_progress` 通过一次性适配导入新基线，不长期双写。
4. **下一切片**：按审计修订顺序推进 `VS-02 E1 基础阅读设置`，再进入 A/B/D/E2/P1。

---

## 7. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 记录 VS-01 新基线代码落地、分层结构、关键行为、验收对照与 19 项测试结果 |