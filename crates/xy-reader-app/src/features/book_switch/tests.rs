//! Phase 3：换源分轮/deferred/即时候选/补齐合并纯 App 测试（不触网）。

use std::sync::{Arc, Mutex};

use crate::{
    BookDetail, BookDiscoveryPort, BookSearchResult, BookSwitchEvent, BookSwitchRunLimits,
    BookSwitchSession, ChapterDraft, ReadingError, SearchBooks, SearchBooksResult, SearchEvent,
    SearchProgressSnapshot, SearchResumeState, SearchRound, SearchSessionLimits,
    SearchSessionOutcome, SearchSessionPhase, SourceErrorKind, SourceFailure, SourceRequestContext,
    SwitchCandidateEnrichment,
};

struct FakeDiscovery {
    calls: Mutex<Vec<SearchSessionLimits>>,
}

impl FakeDiscovery {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
        })
    }
    fn calls(&self) -> Vec<SearchSessionLimits> {
        self.calls.lock().unwrap().clone()
    }
    fn detail(key: &str) -> BookDetail {
        let (source, url, name) = match key {
            "d_empty" => ("s1", "u_empty", "空源"),
            "d_current" => ("s0", "u0", "当前源"),
            "d_ok" => ("s2", "u2", "新源二"),
            "d_slow" => ("s_slow", "u_slow", "慢源"),
            _ => ("s1", "u1", "新源一"),
        };
        BookDetail {
            detail_key: key.to_string(),
            source_id: None,
            source_key: source.to_string(),
            source_name: name.to_string(),
            book_url: url.to_string(),
            toc_url: String::new(),
            name: "测试书".to_string(),
            author: "作者".to_string(),
            book_type: "玄幻".to_string(),
            cover_url: None,
            intro: None,
            chapters: vec![
                ChapterDraft::new(format!("{url}/1"), "第一章"),
                ChapterDraft {
                    url: format!("{url}/v"),
                    title: "第一卷".into(),
                    is_volume: true,
                },
            ],
        }
    }
}

impl BookDiscoveryPort for FakeDiscovery {
    fn search_books(
        &self,
        _query: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        Ok(SearchBooksResult {
            items: vec![],
            failures: vec![],
        })
    }

    fn search_books_session_with_limits(
        &self,
        _query: &str,
        _ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        limits: &SearchSessionLimits,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        self.calls.lock().unwrap().push(limits.clone());
        if limits.round == SearchRound::First {
            let fast = result("d_fast", "s_fast");
            let timeout =
                SourceFailure::new(SourceErrorKind::Timeout, "search", "s_slow", "慢源", "超时");
            on_event(SearchEvent::Result { item: fast.clone() });
            on_event(SearchEvent::SourceFinished {
                source_key: "s_slow".into(),
                succeeded: false,
                result_count: 0,
                failure: Some(timeout.clone()),
            });
            let result = SearchBooksResult {
                items: vec![fast],
                failures: vec![timeout],
            };
            let snapshot = SearchProgressSnapshot {
                phase: SearchSessionPhase::Completed,
                scanned: 2,
                total_sources: 2,
                timeout: 1,
                ..Default::default()
            };
            on_event(SearchEvent::Final {
                result: result.clone(),
                snapshot: snapshot.clone(),
                resume: None,
            });
            Ok(SearchSessionOutcome {
                result,
                snapshot,
                resume: None,
            })
        } else {
            assert_eq!(limits.deferred_source_keys, vec!["s_slow".to_string()]);
            assert_eq!(
                resume.map(|r| r.deferred_source_keys.clone()),
                Some(vec!["s_slow".to_string()])
            );
            let slow = result("d_slow", "s_slow");
            on_event(SearchEvent::Result { item: slow.clone() });
            let result = SearchBooksResult {
                items: vec![slow],
                failures: vec![],
            };
            let snapshot = SearchProgressSnapshot {
                phase: SearchSessionPhase::Completed,
                scanned: 1,
                total_sources: 1,
                round2_scanned: 1,
                round2_total: 1,
                ..Default::default()
            };
            on_event(SearchEvent::Final {
                result: result.clone(),
                snapshot: snapshot.clone(),
                resume: None,
            });
            Ok(SearchSessionOutcome {
                result,
                snapshot,
                resume: None,
            })
        }
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        if detail_key == "d_fail" {
            return Err(ReadingError::InvalidInput("详情失败".into()));
        }
        if detail_key == "d_empty" {
            let mut detail = Self::detail(detail_key);
            detail.chapters.clear();
            return Ok(detail);
        }
        Ok(Self::detail(detail_key))
    }

    fn fetch_chapters(
        &self,
        _source_key: &str,
        book_url: &str,
        _toc_url: Option<&str>,
        _ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError> {
        if book_url == "u_empty" {
            return Ok(vec![ChapterDraft {
                url: "vol".into(),
                title: "卷".into(),
                is_volume: true,
            }]);
        }
        Ok(vec![ChapterDraft::new(format!("{book_url}/1"), "第一章")])
    }

    fn resolve_book_url(
        &self,
        _url: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        Err(ReadingError::InvalidInput("不支持解析".into()))
    }
}

fn result(detail_key: &str, source_key: &str) -> BookSearchResult {
    BookSearchResult {
        detail_key: detail_key.to_string(),
        source_key: source_key.to_string(),
        name: "测试书".to_string(),
        author: "作者".to_string(),
        source_name: "源".to_string(),
        book_type: "玄幻".to_string(),
        cover_url: None,
        intro: None,
        latest_chapter_title: None,
    }
}

fn search_event(round: SearchRound, event: SearchEvent) -> BookSwitchEvent {
    BookSwitchEvent::Search { round, event }
}

#[test]
fn immediate_candidate_deferred_and_progress_do_not_mix() {
    let mut session = BookSwitchSession::new("书", "s0", "u0", BookSwitchRunLimits::default());
    session.apply_event(search_event(
        SearchRound::First,
        SearchEvent::Result {
            item: result("d1", "s1"),
        },
    ));
    assert_eq!(session.candidates().len(), 1);
    assert!(session.candidates()[0].detail_pending);
    session.apply_event(search_event(
        SearchRound::First,
        SearchEvent::SourceFinished {
            source_key: "s2".into(),
            succeeded: false,
            result_count: 0,
            failure: Some(SourceFailure::new(
                SourceErrorKind::Timeout,
                "search",
                "s2",
                "源二",
                "超时",
            )),
        },
    ));
    let mut snapshot = SearchProgressSnapshot::default();
    snapshot.phase = SearchSessionPhase::Running;
    snapshot.scanned = 1;
    snapshot.total_sources = 3;
    session.apply_event(search_event(
        SearchRound::First,
        SearchEvent::Progress { snapshot },
    ));
    let progress = session.progress();
    assert_eq!(progress.snapshot.scanned, 1);
    assert_eq!(progress.deferred, 1);
    assert_eq!(progress.enrichment_pending, 1);
    assert_eq!(session.candidates().len(), 1);
}

#[test]
fn pause_continue_only_from_paused_and_stop_cancels() {
    let discovery = FakeDiscovery::new();
    let books = SearchBooks::new(discovery.clone());
    let mut session = BookSwitchSession::new("书", "s0", "u0", BookSwitchRunLimits::default());
    let resume = SearchResumeState {
        remaining_source_keys: vec!["s2".into()],
        deferred_source_keys: vec![],
        round: SearchRound::First,
        query: "书".into(),
    };
    session.apply_event(search_event(
        SearchRound::First,
        SearchEvent::PhaseChanged {
            phase: SearchSessionPhase::Paused,
            resume: Some(resume),
        },
    ));
    assert!(session.is_paused());
    let task = session.begin_continue(books.clone()).expect("continue");
    assert_eq!(task.cancel_token().is_cancelled(), false);
    assert!(
        session.begin_continue(books.clone()).is_none(),
        "防连点：继续后不可重复提交"
    );
    assert!(session.stop());
    assert_eq!(session.phase(), SearchSessionPhase::Stopped);
    assert!(session.begin_continue(books).is_none(), "停止后不可继续");
    assert!(session.cancel_token().is_cancelled());
}

#[test]
fn first_round_timeout_auto_second_round_and_resume_order() {
    let discovery = FakeDiscovery::new();
    let books = SearchBooks::new(discovery.clone());
    let session = BookSwitchSession::new("书", "s0", "u0", BookSwitchRunLimits::default());
    let task = session.start_task(books);
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    task.run(&move |event| sink.lock().unwrap().push(event))
        .expect("run");
    let calls = discovery.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].round, SearchRound::First);
    assert_eq!(calls[0].timeout_ms, Some(15_000));
    assert_eq!(calls[0].soft_deadline_ms, Some(60_000));
    assert_eq!(calls[1].round, SearchRound::Second);
    assert_eq!(calls[1].timeout_ms, Some(25_000));
    assert_eq!(calls[1].soft_deadline_ms, Some(30_000));
    let events = events.lock().unwrap();
    assert!(events.iter().any(|event| matches!(
        event,
        BookSwitchEvent::RoundChanged { round: SearchRound::Second, deferred_source_keys }
            if deferred_source_keys == &vec!["s_slow".to_string()]
    )));
    let first_pos = events
        .iter()
        .position(|event| matches!(event, BookSwitchEvent::RoundChanged { .. }))
        .unwrap();
    let second_after = events[first_pos..].iter().any(|event| matches!(
        event,
        BookSwitchEvent::Search { round: SearchRound::Second, event: SearchEvent::Result { item } }
            if item.detail_key == "d_slow"
    ));
    assert!(
        second_after,
        "第二轮必须在 RoundChanged 之后运行 deferred 源"
    );
}

#[test]
fn enrichment_merges_removes_current_and_failures_not_retried() {
    let discovery = FakeDiscovery::new();
    let mut session = BookSwitchSession::new("书", "s0", "u0", BookSwitchRunLimits::default());
    for key in ["d_ok", "d_fail", "d_current"] {
        session.apply_event(search_event(
            SearchRound::First,
            SearchEvent::Result {
                item: result(key, ""),
            },
        ));
    }
    let task = session
        .peek_enrichment_task(discovery.clone())
        .expect("peek");
    assert_eq!(task.detail_key(), "d_ok");
    let outcome = task.run().expect("enrich ok");
    session.apply_enrichment("d_ok", Ok(outcome));
    let candidate = session
        .candidates()
        .iter()
        .find(|c| c.detail_key == "d_ok")
        .unwrap();
    assert!(!candidate.detail_pending);
    assert_eq!(candidate.book_url, "u2");
    assert_eq!(candidate.chapter_count, 1, "卷不算可阅读章节");

    session.apply_enrichment("d_fail", Err(ReadingError::InvalidInput("失败".into())));
    let failed = session
        .candidates()
        .iter()
        .find(|c| c.detail_key == "d_fail")
        .unwrap();
    assert!(failed.detail_pending, "失败保留待补齐标注且不重试");
    let next = session
        .peek_enrichment_task(discovery.clone())
        .expect("next");
    assert_eq!(next.detail_key(), "d_current", "失败任务跳过、不重复派发");
    let current = next.run().expect("current");
    session.apply_enrichment("d_current", Ok(current));
    assert!(session
        .candidates()
        .iter()
        .all(|c| c.detail_key != "d_current"));
    assert_eq!(session.progress().enrichment_failed, 1);
}

#[test]
fn enrichment_zero_readable_chapters_is_failure() {
    let discovery = FakeDiscovery::new();
    let outcome = SwitchCandidateEnrichment {
        detail_key: "d_empty".into(),
        source_key: "s1".into(),
        source_name: "源".into(),
        book_url: "u_empty".into(),
        name: "测试书".into(),
        author: "作者".into(),
        chapter_count: 0,
    };
    assert_eq!(outcome.chapter_count, 0);
    let mut session = BookSwitchSession::new("书", "s0", "u0", BookSwitchRunLimits::default());
    session.apply_event(search_event(
        SearchRound::First,
        SearchEvent::Result {
            item: result("d_empty", ""),
        },
    ));
    let task = session.peek_enrichment_task(discovery).expect("task");
    assert!(task.run().is_err(), "无正文章节不可作为可切换候选");
}

#[test]
fn enrichment_task_observes_session_cancel() {
    let discovery = FakeDiscovery::new();
    let mut session = BookSwitchSession::new("书", "s0", "u0", BookSwitchRunLimits::default());
    session.apply_event(search_event(
        SearchRound::First,
        SearchEvent::Result {
            item: result("d_ok", "s1"),
        },
    ));
    let task = session.peek_enrichment_task(discovery).expect("task");
    assert!(session.stop());
    let error = task.run().expect_err("取消后补齐任务必须中止");
    assert!(format!("{:?}", error).contains("Cancelled") || format!("{}", error).contains("取消"));
}
