use std::collections::HashMap;
use std::time::Duration;

use xy_reader_model::{CacheRangeMode, CacheSettings, CacheTaskState};

use super::test_support::{fixture, fixture_failing, wait_for, Gate};

#[test]
fn manual_batch_selects_readable_range_and_caches_all() {
    let (service, content, _book, _chapters) = fixture(CacheSettings::default(), Some(true), 2);
    let started = service
        .start_manual_batch("book-1", CacheRangeMode::FromCurrent, 0, 4)
        .unwrap();
    assert_eq!(started.total, 4); // 0,2,3,4；卷条 1 跳过
    let done = service.wait_until_manual_idle(2_000);
    assert_eq!(done.state, CacheTaskState::Idle);
    assert_eq!(done.cached, 4);
    assert_eq!(done.failed, 0);
    assert_eq!(done.missing, 0);
    let mut calls = content.calls();
    calls.sort();
    assert_eq!(calls, vec![0, 2, 3, 4]);
}

#[test]
fn repeated_batch_dedupes_already_cached_chapters() {
    let (service, content, _book, _chapters) = fixture(CacheSettings::default(), Some(true), 2);
    service
        .start_manual_batch("book-1", CacheRangeMode::FromCurrent, 0, 3)
        .unwrap();
    assert_eq!(service.wait_until_manual_idle(2_000).cached, 3);
    let before = content.calls().len();
    let again = service
        .start_manual_batch("book-1", CacheRangeMode::FromCurrent, 0, 3)
        .unwrap();
    assert_eq!(again.cached, 3);
    let done = service.wait_until_manual_idle(1_000);
    assert_eq!(done.cached, 3);
    assert_eq!(content.calls().len(), before);
}

#[test]
fn retry_limit_and_retry_failed_batch() {
    let mut fail_until = HashMap::new();
    fail_until.insert(0_i64, 2_usize); // 2 次自动重试后成功
    fail_until.insert(2_i64, 99_usize); // 自动重试耗尽后失败
    let (service, failing) = fixture_failing(fail_until);
    service
        .start_manual_batch("book-1", CacheRangeMode::FromCurrent, 0, 2)
        .unwrap();
    let done = service.wait_until_manual_idle(2_000);
    assert_eq!(done.cached, 2); // 0、1 成功
    assert_eq!(done.failed, 1); // 2 失败
    let count_two = failing.calls().iter().filter(|index| **index == 2).count();
    assert_eq!(count_two, 3); // 初次 + 2 次自动重试
    failing.clear_failures();
    let retried = service.retry_failed_batch();
    assert_eq!(retried.failed, 0);
    let done = service.wait_until_manual_idle(2_000);
    assert_eq!(done.cached, 3);
    assert_eq!(done.failed, 0);
}

#[test]
fn pause_completes_in_flight_then_resume_drains_queue() {
    let (service, content, _book, _chapters) = fixture(CacheSettings::default(), Some(true), 1);
    let gate = Gate::new();
    content.block_next_call(gate.clone());
    service
        .start_manual_batch("book-1", CacheRangeMode::FromCurrent, 0, 3)
        .unwrap();
    assert!(gate.wait_started(Duration::from_secs(1)));
    let pausing = service.pause_manual_batch();
    assert_eq!(pausing.state, CacheTaskState::Pausing);
    assert_eq!(pausing.downloading, 1);
    gate.release();
    assert!(wait_for(
        || service.snapshot().state == CacheTaskState::Paused,
        Duration::from_secs(1)
    ));
    let paused = service.snapshot();
    assert_eq!(paused.cached, 1);
    assert_eq!(paused.waiting, 2);
    service.resume_manual_batch();
    let done = service.wait_until_manual_idle(2_000);
    assert_eq!(done.cached, 3);
    assert_eq!(done.failed, 0);
}

#[test]
fn cancel_drops_waiting_jobs_and_keeps_in_flight_result() {
    let (service, content, _book, _chapters) = fixture(CacheSettings::default(), Some(true), 1);
    let gate = Gate::new();
    content.block_next_call(gate.clone());
    service
        .start_manual_batch("book-1", CacheRangeMode::FromCurrent, 0, 4)
        .unwrap();
    assert!(gate.wait_started(Duration::from_secs(1)));
    let cancelled = service.cancel_manual_batch();
    assert_eq!(cancelled.state, CacheTaskState::Idle);
    assert_eq!(cancelled.waiting, 0);
    gate.release();
    assert!(wait_for(
        || content.calls().len() == 1,
        Duration::from_secs(1)
    ));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(content.calls().len(), 1);
    assert_eq!(service.snapshot().state, CacheTaskState::Idle);
}

#[test]
fn auto_prefetch_respects_threshold_priority_and_wifi_only() {
    let mut settings = CacheSettings::default();
    settings.prefetch_next = 1;
    settings.prefetch_prev = 1;
    let (service, content, book, chapters) = fixture(settings, Some(true), 1);
    service.on_reading_progress(&book, &chapters[3], &chapters, 10, 100);
    std::thread::sleep(Duration::from_millis(50));
    assert!(content.calls().is_empty());
    service.on_reading_progress(&book, &chapters[3], &chapters, 80, 100);
    assert!(wait_for(
        || content.calls().len() == 2,
        Duration::from_secs(1)
    ));
    let calls = content.calls();
    // 下一章优先（P1）先于前文预取（P3）。
    assert_eq!(calls, vec![4, 2]);
    // 重复触发去重：同一章不再重复入队。
    service.on_reading_progress(&book, &chapters[3], &chapters, 90, 100);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(content.calls().len(), 2);

    let mut wifi = CacheSettings::default();
    wifi.wifi_only = true;
    let (wifi_service, wifi_content, wifi_book, wifi_chapters) = fixture(wifi, Some(false), 1);
    wifi_service.on_reading_progress(&wifi_book, &wifi_chapters[3], &wifi_chapters, 90, 100);
    std::thread::sleep(Duration::from_millis(50));
    assert!(wifi_content.calls().is_empty());
    assert!(wifi_service
        .start_manual_batch("book-1", CacheRangeMode::WholeBook, 0, 4)
        .is_err());
}
