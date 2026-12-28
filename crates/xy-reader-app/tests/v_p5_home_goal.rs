mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_store::ReaderSettingsStore;

#[test]
fn corrupt_goal_does_not_block_home_aggregates_and_clear_recovers() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let (book, _) = seed_book(&host, &source, "损坏目标书", &[("g1", "第一章 目标")], 100);
    let now = host.now_ms();
    host.reader_mut().open(&book.id);
    host.reader_mut().begin_session(now - 2_000);
    host.reader_mut().set_offset(5);
    host.reader_mut().save_progress(now - 1_900).unwrap();
    host.reader_mut().finish_session(now).unwrap();
    host.store()
        .set_setting("reading.goal", "not-json", 1)
        .unwrap();

    let state = host.home_mut().load();
    assert!(state.loaded);
    assert_eq!(state.overview.total_books, 1);
    assert_eq!(state.today_read_ms, 2_000);
    assert_eq!(state.recent.len(), 1);
    assert_eq!(state.records.len(), 1);
    assert_eq!(state.record_book_ids, vec![Some(book.id.clone())]);
    assert_eq!(state.goal_minutes, None);
    let error = state.error.unwrap();
    assert!(error.contains("每日阅读目标"));
    assert!(!error.contains("expected ident"));
    assert!(!error.contains("invalid input"));

    let cleared = host.home_mut().clear_reading_goal();
    assert_eq!(cleared.error, None);
    let recovered = host.home_mut().load();
    assert_eq!(recovered.error, None);
    assert_eq!(recovered.overview.total_books, 1);
    assert_eq!(recovered.recent.len(), 1);
}
