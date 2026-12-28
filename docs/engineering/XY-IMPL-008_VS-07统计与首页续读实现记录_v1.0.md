# XY-IMPL-008：VS-07「P1 统计与首页续读」实现记录 v1.0

> 依据：`XY-ARCH-005` v1.1 §2.7 / §8.1、`XY-SPEC-007` v2.0 §4.5 / §6 / §7、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

按已定切片顺序 `reading_sessions → 最近阅读 → 首页续读` 落地 P1 统计切片：

- 新增 `reading_sessions` 权威会话表与 `reading_book_totals`、`reading_daily_stats` 两张可重建汇总表；
- 阅读页打开书籍后开始会话，返回书架/进入后台时结束会话并写入明细；会话写入与汇总重建在同一事务内完成；
- 首页展示阅读统计（已读本数/累计时长/字数）、最近阅读/继续阅读（点击打开书并恢复进度）与最近阅读记录；
- E2 设置维护页的「阅读记录」入口接入真实首页会话数据，不再停留在占位提示；
- 备份包含 `reading_sessions`，排除派生汇总表；恢复后从权威会话全量重建汇总。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `reader/reading_session.rs`（`ReadingSession` / `ReadingBookTotal` / `ReadingStatsOverview` / `RecentReadingItem` / `ReadingHomeView`）；`reader/ports/reading_session_repository.rs`；`reader/usecases/record_reading_session.rs`、`load_reading_home.rs`。 |
| Data | `reader/source/reading_session_store.rs`（窄 Store trait）；`reader/repository/reading_session_repository.rs`（`DefaultReadingSessionRepository` 实现 `ReadingSessionRepository`）。 |
| Platform | 迁移 `0006_create_reading_stats.sql`；`database/stores/reading_session_store.rs` 实现会话写入、单设备/全量汇总重建、统计概览、最近阅读汇总与会话查询；`backup_store.rs` 纳入 `reading_sessions` 并在恢复事务内重建汇总。 |
| Feature | `reader/feature.rs` 新增 `begin_session` / `finish_session`、`with_session_recorder`、后台保存并结束会话；新增 `home/{state,feature}.rs`（`HomeFeature` / `HomeState`）。 |
| Host | 组装 `DefaultReadingSessionRepository`、`RecordReadingSession`、`LoadReadingHome`、`HomeFeature`；提供 `home()` / `home_mut()`。 |
| UI | `app.slint` 新增「首页 · 最近阅读」页与书架入口，展示统计、继续阅读与最近会话记录；`bindings/home.rs` 统一映射；打开书架/首页书籍后开始会话，返回书架时结束会话；E2「阅读记录」跳转首页真实数据。 |

## 3. 数据与不变量

- `reading_sessions` 字段按 `XY-SPEC-007` v2.0：`id`、`device_id`、`book_id`（可空）、`book_key`、`book_name`、`book_author`、`chapter_index`、`start_at`、`end_at`、`word_count`、`created_at`；
- 索引：`(device_id, start_at)`、`(book_key, start_at)`；
- `reading_book_totals`：PK `(device_id, book_key)`，保存最近书名/作者/进度关联 `book_id`、累计时长、最近阅读时间；
- `reading_daily_stats`：PK `(device_id, book_key, stat_date)`，按 UTC 日期聚合 `read_ms` / `read_words` / 首末阅读时间；
- `book_key` 使用作品级 `source_key::book_url`，删书后 `book_id` 保留为历史值，会话与统计不删除；首页最近阅读只展示仍存在的书籍；
- 汇总表为派生数据，可由 `reading_sessions` 全量重建；删除书籍后统计概览仍保留历史，继续阅读链接不再指向已删除书；
- 会话写入与汇总重建在单事务内完成，任一步失败回滚。

## 4. 校验结果

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 21（A 1 / B 1 / C 11 / D 1 / E2 4 / P1 3）= **37 passed**；
- 新增 `crates/xy-reader-host/tests/f_home_statistics.rs` 覆盖：会话汇总到首页概览/最近阅读/记录、汇总重建一致性、删书保留历史、备份恢复会话并重建汇总；
- 迁移版本升至 6，相关测试断言同步更新；
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 5. 边界与后续

- 首页仍按 `XY-DESIGN-003 v0.4` 作为可隐藏 P1 页面，书架保持默认首屏；
- `word_count` 当前按同一章节内的偏移增量统计；跨章节时以当前章节文本字数估算，后续可细化为按页/按字精确统计；
- 本次统计只覆盖书籍阅读会话，不含订阅文章阅读会话；
- 书签、替换净化/TXT/词典规则仍保持 E2 入口占位；换源、分组管理等其余 P1 能力按后续切片推进。

## 后续口径同步（2026-12-28，P5-A，`XY-PLAN-021 §11`）

- GAP-018/021：`ReadingHomeView/HomeState` 增 `record_book_ids`（已删书 None）与 `goal_error`，损坏 `reading.goal` 不阻断统计/最近/记录并显示固定安全中文提示；刷新按 `had_local`/推荐结果修正 `stale`；清除目标成功后触发异步刷新；首页记录按真实书 id 打开，查看书架与系统返回拆分。
