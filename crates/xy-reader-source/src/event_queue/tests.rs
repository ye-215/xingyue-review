use super::*;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread;
use xy_reader_model::{SourceErrorKind, SourceFailure};

fn result(source: &str, detail: &str, name: &str) -> BookSearchResult {
    BookSearchResult {
        name: name.into(),
        book_type: String::new(),
        author: String::new(),
        cover_url: None,
        intro: None,
        latest_chapter_title: None,
        detail_key: detail.into(),
        source_key: source.into(),
        source_name: source.into(),
    }
}

fn failure(key: &str) -> SourceFailure {
    SourceFailure::new(SourceErrorKind::Timeout, "search", key, key, "timeout")
}

#[test]
fn queue_caps_results_evicts_oldest_and_merges_same_source() {
    let queue = SearchEventQueue::new(2);
    queue.push(SearchEvent::Result {
        item: result("s1", "d1", "A"),
    });
    queue.push(SearchEvent::Progress {
        snapshot: SearchProgressSnapshot::default(),
    });
    queue.push(SearchEvent::Result {
        item: result("s2", "d2", "B"),
    });
    assert_eq!(queue.result_len(), 2);
    let push = queue.push(SearchEvent::Result {
        item: result("s1", "d1", "A2"),
    });
    assert!(push.merged);
    assert_eq!(queue.merged_count(), 1);
    assert_eq!(queue.result_len(), 2);
    let push = queue.push(SearchEvent::Result {
        item: result("s3", "d3", "C"),
    });
    assert!(push.accepted && !push.merged);
    assert_eq!(queue.evicted_count(), 1);
    let events = queue.drain();
    assert!(events
        .iter()
        .any(|e| matches!(e, SearchEvent::Progress { .. })));
    let names: Vec<String> = events
        .iter()
        .filter_map(|e| match e {
            SearchEvent::Result { item } => Some(item.name.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(names, vec!["B", "C"]);
    assert!(queue.is_empty());
}

#[test]
fn queue_merges_by_detail_key_when_source_key_empty() {
    let queue = SearchEventQueue::new(1);
    queue.push(SearchEvent::Result {
        item: result("", "same", "old"),
    });
    let push = queue.push(SearchEvent::Result {
        item: result("", "same", "new"),
    });
    assert!(push.merged);
    let events = queue.drain();
    assert!(matches!(&events[0], SearchEvent::Result { item } if item.name == "new"));
}

#[test]
fn failure_ring_keeps_newest_and_counts_drops() {
    let ring = FailureRing::new(2);
    ring.push(failure("a"));
    ring.push(failure("b"));
    ring.push(failure("c"));
    let keys: Vec<String> = ring.snapshot().into_iter().map(|f| f.source_key).collect();
    assert_eq!(keys, vec!["b", "c"]);
    assert_eq!(ring.dropped(), 1);
}

#[test]
fn counters_survive_queue_backpressure_and_stop_conserves_total() {
    let counters = SessionCounters::new(4, 1);
    counters.mark_started();
    counters.mark_finished(FinishKind::Success);
    counters.mark_started();
    counters.mark_finished(FinishKind::Timeout);
    counters.mark_started();
    counters.mark_finished(FinishKind::Failed);
    let snapshot = counters.snapshot();
    assert_eq!(snapshot.scanned, 3);
    assert_eq!(
        (snapshot.success, snapshot.failed, snapshot.timeout),
        (1, 1, 1)
    );
    assert_eq!(snapshot.pending, 1);
    assert_eq!(snapshot.active, 0);
    counters.cancel_pending();
    let snapshot = counters.snapshot();
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.cancelled, 1);
    assert_eq!(
        snapshot.scanned + snapshot.active + snapshot.pending + snapshot.cancelled,
        snapshot.total_sources
    );
}

#[test]
fn cancelled_finish_does_not_increase_scanned() {
    let counters = SessionCounters::new(2, 0);
    counters.mark_started();
    counters.mark_finished(FinishKind::Cancelled);
    let snapshot = counters.snapshot();
    assert_eq!(snapshot.scanned, 0);
    assert_eq!(snapshot.cancelled, 1);
    assert_eq!(snapshot.active, 0);
    assert_eq!(snapshot.pending, 1);
}

#[test]
fn concurrent_snapshots_stay_consistent_while_counters_update() {
    let total = 2048usize;
    let counters = Arc::new(SessionCounters::new(total, 0));
    let writing = Arc::new(AtomicBool::new(true));
    let writer_counters = counters.clone();
    let writer_writing = writing.clone();
    let writer = thread::spawn(move || {
        for index in 0..total {
            writer_counters.mark_started();
            let kind = match index % 3 {
                0 => FinishKind::Success,
                1 => FinishKind::Failed,
                _ => FinishKind::Timeout,
            };
            writer_counters.mark_finished(kind);
        }
        writer_writing.store(false, Ordering::SeqCst);
    });
    while writing.load(Ordering::SeqCst) {
        let snapshot = counters.snapshot();
        assert_eq!(
            snapshot.scanned,
            snapshot.success + snapshot.failed + snapshot.timeout
        );
        assert_eq!(
            snapshot.scanned + snapshot.active + snapshot.pending + snapshot.cancelled,
            total
        );
    }
    writer.join().expect("writer thread");
    let snapshot = counters.snapshot();
    assert_eq!(snapshot.scanned, total);
    assert_eq!(snapshot.active, 0);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.cancelled, 0);
}
