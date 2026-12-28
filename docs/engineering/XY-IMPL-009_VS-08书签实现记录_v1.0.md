# XY-IMPL-009：VS-08「书签」实现记录 v1.0

> 依据：`XY-SPEC-007` v2.0 §2.2 / §4.2 / §6 / §7 / §8、`XY-SPEC-006` v1.0 §bookmarks、`XY-ARCH-005` v1.1 §4.1 / §8.1、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0、`XY-DESIGN-004` v1.1 §7。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

按既定顺序落地 VS-08 书签：数据表 → Core → Data/Platform → Feature → Host → UI → 测试。

- 只建 `bookmarks` 表；`book_marks` 高亮表按约定暂不启用，不实现高亮样式、备注编辑器、全局搜索、云同步；
- 阅读页按当前 `(book_id, chapter_index, chapter_offset)` 锚点加入/移除书签，重复切换幂等；
- 书签列表页展示全部书签（按最近更新排序），支持点击跳转到对应章节与字符偏移、删除单条书签；
- E2 设置维护页「书签」入口接入真实书签列表；
- 清章节缓存不删除书签；删除书籍通过外键级联删除书签；备份恢复包含 `bookmarks`。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `library/bookmark.rs`（`Bookmark` / `AddBookmarkCommand` / `BookmarkToggleOutcome`）；`library/ports/bookmark_repository.rs`；`library/usecases/` 新增 `toggle_bookmark`、`list_bookmarks`、`remove_bookmark`、`find_bookmark_at`。 |
| Data | `library/source/bookmark_store.rs`（窄 Store trait）；`library/repository/bookmark_repository.rs`（`DefaultBookmarkRepository` 实现 `BookmarkRepository`）。 |
| Platform | 迁移 `0007_create_bookmarks.sql`；`database/stores/bookmark_store.rs` 实现按锚点查找、插入、按 id 删除、按书/全局列出；`backup_store.rs` 纳入 `bookmarks`；迁移版本升至 7。 |
| Feature | 新增 `bookmark/{state,feature}.rs`（`BookmarkState` / `BookmarkFeature`），提供 `load_for_book` / `load_all` / `refresh_current` / `toggle` / `remove`；`reader/feature.rs` 新增 `open_at(book_id, chapter_index, chapter_offset)` 供书签跳转。 |
| Host | 组装 `DefaultBookmarkRepository` 与 `BookmarkFeature`，提供 `bookmarks()` / `bookmarks_mut()`。 |
| UI | 阅读页新增「加入书签/移除书签」按钮；新增书签列表页；E2「书签」入口打开真实列表；`bindings/bookmark.rs` 统一映射与当前锚点刷新。 |

## 3. 数据与不变量

- `bookmarks` 字段：`id`、`book_id`（FK `books(id) ON DELETE CASCADE`）、`book_name`、`book_author`、`chapter_id`（FK `chapters(id) ON DELETE SET NULL`）、`chapter_index`、`chapter_offset`、`chapter_title`、`excerpt`、`note`、`created_at`、`updated_at`；
- 索引：`idx_bookmarks_book_chapter (book_id, chapter_index)`、`idx_bookmarks_name_author (book_name, book_author)`；
- 锚点唯一性语义由用例层保证：同 `(book_id, chapter_index, chapter_offset)` 已存在则切换为删除，否则新增；
- 书签不参与章节缓存，清缓存不丢书签；删除书籍时由外键级联清理该书书签；
- 备份格式数据集新增 `bookmarks`，恢复时随权威表一起恢复。

## 4. 校验结果

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 24（A 1 / B 1 / C 11 / D 1 / E2 4 / P1 3 / VS-08 3）= **40 passed**；
- 新增 `crates/xy-reader-host/tests/g_bookmarks.rs` 覆盖：切换幂等与锚点跳转、清缓存保留书签与备份往返、删书级联删除书签；
- 相关 schema_version 断言同步升至 7；
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 5. 边界与后续

- `book_marks` 高亮/笔记表、备注编辑与书签搜索留待后续切片；
- 书签跳转复用 `ReaderFeature::open_at`：先恢复该书进度，再定位章节与偏移；偏移按章节内容长度截断；
- 后续 P1 切片：VS-09 规则数据与管理入口 → VS-10 规则应用 → VS-11 换源 → VS-12 书架管理 → VS-13 本地导入与添加 URL → VS-14 首页补全。

## 第十批补充（2026-12-28，OBS-019 锚点恢复）

- 阅读加载新增带书签摘录的 `execute_with_anchor`：先按偏移命中，未命中时在偏移 ±200 字窗口按无空白差异摘录模糊查找；仍失败回退章节开头并通过阅读顶部警告条提示「未找到书签摘录，已定位到章节开头」。
- Binder 书签跳转（书签抽屉与阅读页书签入口）携带 `excerpt`，其余目录/搜索跳转保持无摘录行为；新增 `anchor_support.rs` 承载耗时任务与摘录打开方法，控制 `feature.rs` G5 行数基线，并补 3 项纯函数单测覆盖偏移命中、窗口模糊恢复、回退提示。
