mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::HomeState;
use xy_reader_app::ReaderSliceHost;
use xy_reader_store::{BookStore, ReadingSessionStore};

fn read_once(host: &mut ReaderSliceHost, book_id: &str, offset: i64, start: i64, end: i64) {
    assert_eq!(
        host.reader_mut().open(book_id),
        xy_reader_app::ReaderStatus::Ready
    );
    host.reader_mut().begin_session(start);
    host.reader_mut().set_offset(offset);
    host.reader_mut().save_progress(start + 1).unwrap();
    let session = host.reader_mut().finish_session(end).unwrap().unwrap();
    assert_eq!(session.start_at, start);
    assert_eq!(session.end_at, end);
}

#[test]
fn sessions_roll_up_to_home_overview_recent_and_records() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let (first, _) = seed_book(
        &host,
        &source,
        "第一本",
        &[("a1", "第一章 起"), ("a2", "第二章 承")],
        100,
    );
    let (second, _) = seed_book(&host, &source, "第二本", &[("b1", "第一章 转")], 100);

    read_once(&mut host, &first.id, 12, 1_000, 4_000);
    read_once(&mut host, &second.id, 5, 5_000, 7_000);

    let state = host.home_mut().load();
    assert_eq!(state.error, None);
    assert!(state.loaded);
    assert_eq!(state.overview.total_books, 2);
    assert_eq!(state.overview.total_read_ms, 5_000);
    assert_eq!(state.overview.total_read_words, 17);
    assert_eq!(state.recent.len(), 2);
    assert_eq!(state.recent[0].book_id, second.id);
    assert_eq!(state.recent[0].book_name, "第二本");
    assert_eq!(state.recent[0].chapter_title.as_deref(), Some("第一章 转"));
    assert_eq!(state.recent[1].book_id, first.id);
    assert_eq!(state.recent[1].total_read_ms, 3_000);
    assert_eq!(state.records.len(), 2);
    assert_eq!(state.records[0].book_name, "第二本");
    assert_eq!(state.records[0].word_count, 5);
    assert_eq!(state.records[1].word_count, 12);

    // 汇总可从权威会话重建，结果保持一致。
    host.store().rebuild_summaries("home-device").unwrap();
    let rebuilt = host.home_mut().load();
    assert_eq!(rebuilt.overview, state.overview);
    assert_eq!(rebuilt.recent.len(), 2);
}

#[test]
fn deleted_book_history_remains_in_stats_but_not_in_recent_links() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let (book, _) = seed_book(&host, &source, "将删除", &[("u1", "第一章")], 100);
    read_once(&mut host, &book.id, 3, 1_000, 2_000);

    host.store().delete_book(&book.id).unwrap();
    let state = host.home_mut().load();
    assert_eq!(state.overview.total_books, 1);
    assert_eq!(state.overview.total_read_ms, 1_000);
    assert!(state.recent.is_empty());
    assert_eq!(state.records.len(), 1);
    assert_eq!(state.records[0].book_name, "将删除");
    assert!(state.records[0].book_id.is_some());
    // GAP-018：已删除书的阅读记录仍保留历史文本，但不可作为可打开详情链接。
    assert_eq!(state.record_book_ids, vec![None]);
}

#[test]
fn backup_restore_roundtrips_sessions_and_rebuilds_summaries() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let (book, _) = seed_book(&host, &source, "统计往返", &[("u1", "第一章")], 100);
    read_once(&mut host, &book.id, 2, 1_000, 3_000);
    let backup = host
        .maintenance_mut()
        .export_backup(5_000, "0.1.0")
        .unwrap();

    read_once(&mut host, &book.id, 4, 6_000, 9_000);
    assert_eq!(host.home_mut().load().overview.total_read_ms, 5_000);

    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap();
    let state = host.home_mut().load();
    assert_eq!(state.overview.total_books, 1);
    assert_eq!(state.overview.total_read_ms, 2_000);
    assert_eq!(state.overview.total_read_words, 2);
    assert_eq!(state.records.len(), 1);
    assert_eq!(state.records[0].start_at, 1_000);

    let HomeState { records, .. } = state;
    assert_eq!(records[0].end_at, 3_000);
    assert!(backup
        .manifest
        .datasets
        .contains(&"reading_sessions".to_string()));
}

#[test]
fn leaving_reader_on_app_background_ends_session_before_idle_time() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let (book, _) = seed_book(&host, &source, "离开收尾", &[("c1", "第一章")], 100);

    // 阅读 2 秒后在离开阅读页时保存并结束会话（on_app_background）。
    assert_eq!(
        host.reader_mut().open(&book.id),
        xy_reader_app::ReaderStatus::Ready
    );
    host.reader_mut().begin_session(1_000);
    host.reader_mut().set_offset(5);
    host.reader_mut().on_app_background(3_000).unwrap();

    // 停留在其它页面 8 秒后再次打开同书：新会话只累计真实阅读 2 秒，不含停留时间。
    assert_eq!(
        host.reader_mut().open(&book.id),
        xy_reader_app::ReaderStatus::Ready
    );
    host.reader_mut().begin_session(11_000);
    host.reader_mut().finish_session(13_000).unwrap();

    let state = host.home_mut().load();
    assert_eq!(state.overview.total_read_ms, 4_000);
    let spans: Vec<(i64, i64)> = state
        .records
        .iter()
        .map(|record| (record.start_at, record.end_at))
        .collect();
    assert!(spans.contains(&(1_000, 3_000)));
    assert!(spans.contains(&(11_000, 13_000)));
}
