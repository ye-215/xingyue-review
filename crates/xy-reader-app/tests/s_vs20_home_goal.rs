mod support;

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderStatus;
use xy_reader_app::{
    BookDetail, BookDiscoveryPort, BookSearchResult, Clock, FixedOffsetLocalDateProvider,
    LocalDateProvider, ReadingError, SearchBooksResult, SourceRequestContext, ThemeMode,
};
use xy_reader_app::{HostFixtureOptions, ReaderSliceHost};
use xy_reader_store::{BookStore, ReaderSettingsStore, STATS_LOCAL_DATE_OFFSET_MIN_KEY};

const T_2026_12_25_1550Z: i64 = 1_798_213_800_000;
const T_2026_12_25_1555Z: i64 = 1_798_214_100_000;
const T_2026_12_25_1605Z: i64 = 1_798_214_700_000;
const T_2026_12_25_1606Z: i64 = 1_798_214_760_000;
const T_2026_12_25_1630Z: i64 = 1_798_216_200_000;

struct FixedClock(i64);

impl Clock for FixedClock {
    fn now_ms(&self) -> i64 {
        self.0
    }
}

struct SwitchableLocalDate {
    offset_minutes: AtomicI32,
}

impl SwitchableLocalDate {
    fn new(offset_minutes: i32) -> Self {
        Self {
            offset_minutes: AtomicI32::new(offset_minutes),
        }
    }

    fn set_offset(&self, offset_minutes: i32) {
        self.offset_minutes.store(offset_minutes, Ordering::SeqCst);
    }
}

impl LocalDateProvider for SwitchableLocalDate {
    fn local_date(&self, at_ms: i64) -> String {
        FixedOffsetLocalDateProvider::new(self.offset_minutes.load(Ordering::SeqCst))
            .local_date(at_ms)
    }

    fn current_offset_minutes(&self) -> i32 {
        self.offset_minutes.load(Ordering::SeqCst)
    }
}

fn read_once(host: &mut ReaderSliceHost, book_id: &str, offset: i64, start: i64, end: i64) {
    assert_eq!(host.reader_mut().open(book_id), ReaderStatus::Ready);
    host.reader_mut().begin_session(start);
    host.reader_mut().set_offset(offset);
    host.reader_mut().save_progress(start + 1).unwrap();
    host.reader_mut().finish_session(end).unwrap();
}

fn result(detail_key: &str, source_key: &str, name: &str, source_name: &str) -> BookSearchResult {
    BookSearchResult {
        detail_key: detail_key.into(),
        source_key: source_key.into(),
        name: name.into(),
        author: "作者".into(),
        source_name: source_name.into(),
        book_type: "text".into(),
        cover_url: None,
        intro: None,
        latest_chapter_title: None,
    }
}
struct ScriptedDiscovery {
    results: Vec<BookSearchResult>,
    fail_search: bool,
}

impl ScriptedDiscovery {
    fn ok(results: Vec<BookSearchResult>) -> Self {
        Self {
            results,
            fail_search: false,
        }
    }

    fn failing() -> Self {
        Self {
            results: Vec::new(),
            fail_search: true,
        }
    }
}

impl BookDiscoveryPort for ScriptedDiscovery {
    fn search_books(
        &self,
        _query: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        if self.fail_search {
            return Err(ReadingError::Storage("network down".into()));
        }
        Ok(SearchBooksResult {
            items: self.results.clone(),
            failures: Vec::new(),
        })
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        Err(ReadingError::ContentUnavailable(detail_key.to_string()))
    }

    fn fetch_chapters(
        &self,
        _source_key: &str,
        book_url: &str,
        _toc_url: Option<&str>,
        _ctx: &SourceRequestContext,
    ) -> Result<Vec<xy_reader_app::ChapterDraft>, ReadingError> {
        Err(ReadingError::ContentUnavailable(book_url.to_string()))
    }

    fn resolve_book_url(
        &self,
        url: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        Err(ReadingError::ContentUnavailable(url.to_string()))
    }
}

#[test]
fn goal_progress_matches_real_sessions_and_clear_removes_goal() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(T_2026_12_25_1630Z));
    let local_date: Arc<dyn LocalDateProvider> = Arc::new(SwitchableLocalDate::new(480));
    let mut host = ReaderSliceHost::open_in_memory_with_time(
        dir.path().join("cache"),
        source.clone(),
        "goal-device",
        clock,
        local_date.clone(),
        HostFixtureOptions::default(),
    )
    .unwrap();
    let (first, _) = seed_book(&host, &source, "目标书甲", &[("g1", "第一章")], 100);
    let (second, _) = seed_book(&host, &source, "目标书乙", &[("g2", "第一章")], 120);

    // 2026-12-25T16:30Z → 东八区 12-26 00:30；下面两段均在本地 12-26（16:05Z～16:06Z / 16:10Z～16:20Z）。
    read_once(
        &mut host,
        &first.id,
        12,
        T_2026_12_25_1605Z,
        T_2026_12_25_1606Z,
    );
    read_once(
        &mut host,
        &second.id,
        5,
        1_798_214_900_000,
        1_798_215_500_000,
    );

    let state = host.home_mut().load();
    assert_eq!((state.today_read_ms, state.today_read_words), (660_000, 17));
    assert_eq!(state.goal_minutes, None);
    assert_eq!(state.goal_progress, None);

    let saved = host.home_mut().save_reading_goal("30", "100");
    assert_eq!(saved.error, None);
    assert_eq!(saved.goal_minutes, Some(30));
    assert_eq!(saved.goal_words, Some(100));
    let progress = saved.goal_progress.expect("goal progress");
    // 时长 floor(660000*100 / 1800000)=36；字数 floor(17*100/100)=17。
    assert_eq!(progress.minutes_percent, Some(36));
    assert_eq!(progress.words_percent, Some(17));

    let editing = host.home_mut().open_goal_editor();
    assert!(editing.goal_editing);
    assert_eq!(editing.goal_input_minutes, "30");
    assert_eq!(editing.goal_input_words, "100");
    let invalid = host.home_mut().save_reading_goal("0", "100");
    assert!(invalid.error.unwrap().contains("每日阅读时长"));
    assert_eq!(invalid.goal_minutes, Some(30));

    let cleared = host.home_mut().clear_reading_goal();
    assert_eq!(cleared.error, None);
    assert_eq!(cleared.goal_minutes, None);
    assert_eq!(cleared.goal_words, None);
    assert!(cleared.goal_progress.is_none());
    assert!(!cleared.goal_editing);
}

#[test]
fn goal_persists_across_restart_without_overwriting_appearance_or_reader_settings() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    {
        let mut host =
            ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "goal-a").unwrap();
        let state = host.home_mut().save_reading_goal("45", "5000");
        assert_eq!(state.error, None);
        host.settings_mut().set_font_size(20.0).unwrap();
        host.appearance_mut()
            .set_theme_mode(ThemeMode::Dark)
            .unwrap();
    }
    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source, "goal-b").unwrap();
    let state = host.home_mut().load();
    assert_eq!(state.goal_minutes, Some(45));
    assert_eq!(state.goal_words, Some(5000));
    assert!(state.goal_progress.is_some());
    assert_eq!(state.error, None);
    assert_eq!(host.settings().current().font_size_px, 20.0);
    assert_eq!(host.appearance().settings().theme_mode, ThemeMode::Dark);
}

#[test]
fn local_date_cross_midnight_and_offset_change_rebuilds_today_totals() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(T_2026_12_25_1630Z));
    let switchable = Arc::new(SwitchableLocalDate::new(480));
    let local_date: Arc<dyn LocalDateProvider> = switchable.clone();
    let mut host = ReaderSliceHost::open_in_memory_with_time(
        dir.path().join("cache"),
        source.clone(),
        "tz-device",
        clock,
        local_date,
        HostFixtureOptions::default(),
    )
    .unwrap();
    // 启动已写入当前偏移标记；重复校验不再重算。
    assert_eq!(
        host.store()
            .get_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY)
            .unwrap()
            .as_deref(),
        Some("480")
    );
    assert_eq!(host.ensure_local_date_summaries().unwrap(), false);
    // 损坏标记按缺失处理：触发全量重算并覆盖为当前偏移，不永久阻塞启动。
    host.store()
        .set_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY, "not-json", 1)
        .unwrap();
    assert_eq!(host.ensure_local_date_summaries().unwrap(), true);
    assert_eq!(
        host.store()
            .get_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY)
            .unwrap()
            .as_deref(),
        Some("480")
    );

    let (book, _) = seed_book(&host, &source, "跨午夜", &[("m1", "第一章")], 100);
    // A：UTC 15:50～15:55 = 东八区 12-25 23:50～23:55（5 分钟）。
    read_once(
        &mut host,
        &book.id,
        10,
        T_2026_12_25_1550Z,
        T_2026_12_25_1555Z,
    );
    // B：UTC 16:05～16:06 = 东八区 12-26 00:05～00:06（1 分钟）。
    read_once(
        &mut host,
        &book.id,
        13,
        T_2026_12_25_1605Z,
        T_2026_12_25_1606Z,
    );

    let utc8 = host.home_mut().load();
    assert_eq!(utc8.overview.total_read_ms, 360_000);
    assert_eq!(utc8.today_read_ms, 60_000, "东八区今日只归 12-26 的 B 段");
    assert_eq!(utc8.today_read_words, 3);

    // 系统时区切到 UTC：先模拟重算失败，旧标记 480 保留，下次重试成功后写 0。
    switchable.set_offset(0);
    host.set_summary_rebuild_failure(true);
    assert!(host.ensure_local_date_summaries().is_err());
    assert_eq!(
        host.store()
            .get_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY)
            .unwrap()
            .as_deref(),
        Some("480")
    );
    host.set_summary_rebuild_failure(false);
    assert_eq!(host.ensure_local_date_summaries().unwrap(), true);
    assert_eq!(
        host.store()
            .get_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY)
            .unwrap()
            .as_deref(),
        Some("0")
    );
    let utc = host.home_mut().load();
    assert_eq!(utc.today_read_ms, 360_000);
    assert_eq!(utc.today_read_words, 13);
    assert_eq!(utc.overview.total_read_ms, 360_000);
    assert_eq!(host.ensure_local_date_summaries().unwrap(), false);
}

#[test]
fn backup_restore_rebuilds_summaries_and_rechecks_offset_marker() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(T_2026_12_25_1630Z));
    let switchable = Arc::new(SwitchableLocalDate::new(480));
    let local_date: Arc<dyn LocalDateProvider> = switchable.clone();
    let mut host = ReaderSliceHost::open_in_memory_with_time(
        dir.path().join("cache"),
        source.clone(),
        "backup-device",
        clock,
        local_date,
        HostFixtureOptions::default(),
    )
    .unwrap();
    let (book, _) = seed_book(&host, &source, "备份归日", &[("b1", "第一章")], 100);
    read_once(
        &mut host,
        &book.id,
        4,
        T_2026_12_25_1605Z,
        T_2026_12_25_1606Z,
    );
    let backup = host
        .maintenance_mut()
        .export_backup(5_000, "0.1.0")
        .unwrap();
    assert!(backup
        .manifest
        .datasets
        .contains(&"reader_settings".to_string()));

    // 备份后时区改为 UTC，再恢复备份：备份中的标记是 480，当前 provider 为 0，应触发重算并写 0。
    switchable.set_offset(0);
    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap();
    assert!(host.refresh_after_restore());
    assert_eq!(
        host.store()
            .get_setting(STATS_LOCAL_DATE_OFFSET_MIN_KEY)
            .unwrap()
            .as_deref(),
        Some("0")
    );
    let state = host.home_mut().load();
    assert_eq!(state.overview.total_read_ms, 60_000);
    // 恢复后的会话 start_at=16:05Z 在 UTC 为 12-25，今日仍为 1 分钟；但标记必须与当前 provider 对齐。
    assert_eq!(state.today_read_ms, 60_000);
    assert!(!host.ensure_local_date_summaries().unwrap());

    // 切回东八区后回到前台/加载首页：按新偏移重算，12-26 今日恢复 1 分钟。
    switchable.set_offset(480);
    assert!(host.ensure_local_date_summaries().unwrap());
    assert_eq!(host.home_mut().load().today_read_ms, 60_000);
}

#[test]
fn refresh_failure_keeps_old_recommendations_sources_and_active_key() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "home-device").unwrap();
    let initial = host.home_mut().load();
    assert_eq!(initial.recommendations.len(), 3);
    assert_eq!(initial.sources.len(), 2);
    let selected = host.home_mut().cycle_source();
    let active_key = selected.active_source_key.clone().unwrap();
    let selected_recommendations = selected.recommendations.clone();
    let selected_sources = selected.sources.clone();
    assert_eq!(selected_recommendations.len(), 2);

    host.replace_home_discovery(Arc::new(ScriptedDiscovery::failing()));
    let failed = host.home_mut().refresh();
    assert!(failed.stale);
    assert!(failed.error.unwrap().contains("加载推荐内容失败"));
    assert_eq!(failed.recommendations, selected_recommendations);
    assert_eq!(failed.sources, selected_sources);
    assert_eq!(
        failed.active_source_key.as_deref(),
        Some(active_key.as_str())
    );

    host.replace_home_discovery(Arc::new(xy_reader_store::FixtureBookDiscovery::new()));
    let recovered = host.home_mut().refresh();
    assert!(!recovered.stale);
    assert_eq!(recovered.error, None);
    assert_eq!(
        recovered.active_source_key.as_deref(),
        Some(active_key.as_str())
    );
    assert_eq!(recovered.recommendations.len(), 2);

    // 首次加载即失败：空态 + 错误 + 非加载完成，不伪造成保旧。
    let dir2 = tempdir().unwrap();
    let source2 = Arc::new(FixtureSource::new());
    let mut empty =
        ReaderSliceHost::open_in_memory(dir2.path().join("cache"), source2, "d").unwrap();
    empty.replace_home_discovery(Arc::new(ScriptedDiscovery::failing()));
    let first_failure = empty.home_mut().load();
    assert!(!first_failure.stale);
    assert!(first_failure.recommendations.is_empty());
    assert!(first_failure.sources.is_empty());
    assert!(first_failure.error.is_some());
}

#[test]
fn same_source_name_with_different_keys_filters_independently() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "home-device").unwrap();
    host.replace_home_discovery(Arc::new(ScriptedDiscovery::ok(vec![
        result("d1", "k1", "甲书", "同名源"),
        result("d2", "k2", "乙书", "同名源"),
        result("d3", "", "丙书", "同名源"),
        result("d4", "k1", "丁书", "同名源"),
    ])));
    let loaded = host.home_mut().load();
    let keys: Vec<&str> = loaded
        .sources
        .iter()
        .map(|option| option.source_key.as_str())
        .collect();
    assert_eq!(keys, vec!["k1", "k2", "legacy-name:同名源"]);
    assert!(loaded
        .sources
        .iter()
        .all(|option| option.source_name == "同名源"));
    assert_eq!(loaded.recommendations.len(), 4);

    let first = host.home_mut().cycle_source();
    assert_eq!(first.active_source_key.as_deref(), Some("k1"));
    let names: Vec<&str> = first
        .recommendations
        .iter()
        .map(|item| item.name.as_str())
        .collect();
    assert_eq!(names, vec!["甲书", "丁书"]);

    let second = host.home_mut().cycle_source();
    assert_eq!(second.active_source_key.as_deref(), Some("k2"));
    assert_eq!(second.recommendations.len(), 1);
    assert_eq!(second.recommendations[0].name, "乙书");

    let legacy = host.home_mut().cycle_source();
    assert_eq!(
        legacy.active_source_key.as_deref(),
        Some("legacy-name:同名源")
    );
    assert_eq!(legacy.recommendations.len(), 1);
    assert_eq!(legacy.recommendations[0].name, "丙书");

    let all = host.home_mut().cycle_source();
    assert_eq!(all.active_source_key, None);
    assert_eq!(all.recommendations.len(), 4);
}

#[test]
fn recent_reads_filter_deleted_books_before_truncating_to_three() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let mut books = Vec::new();
    for index in 0..5 {
        let (book, _) = seed_book(
            &host,
            &source,
            &format!("最近书{index}"),
            &[(&format!("r{index}"), "第一章")],
            100 + index as i64,
        );
        books.push(book);
    }
    for (index, book) in books.iter().enumerate() {
        let start = 1_000 + index as i64 * 1_000;
        read_once(&mut host, &book.id, 1, start, start + 100);
    }
    assert_eq!(host.home_mut().load().recent.len(), 3);

    // 删掉最近阅读中更新的两本（b4、b5），仍应返回剩下三本。
    host.store().delete_book(&books[3].id).unwrap();
    host.store().delete_book(&books[4].id).unwrap();
    let state = host.home_mut().load();
    let recent_ids: Vec<String> = state
        .recent
        .iter()
        .map(|item| item.book_id.clone())
        .collect();
    assert_eq!(recent_ids.len(), 3);
    assert_eq!(
        recent_ids,
        vec![
            books[2].id.clone(),
            books[1].id.clone(),
            books[0].id.clone()
        ]
    );
}
