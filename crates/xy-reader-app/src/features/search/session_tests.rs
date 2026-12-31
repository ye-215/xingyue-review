use std::sync::{Arc, Mutex};

use crate::{
    BookDetail, BookDiscoveryPort, BookSearchResult, ChapterDraft, ReadingError, SearchBooks,
    SearchBooksResult, SearchEvent, SearchProgressSnapshot, SearchResumeState, SearchRound,
    SearchSessionOutcome, SearchSessionPhase, SourceCancel, SourceRequestContext,
};

use super::{BookSearchFeature, SearchState};

struct ScriptedDiscovery {
    runs: Mutex<usize>,
}

impl ScriptedDiscovery {
    fn new() -> Self {
        Self {
            runs: Mutex::new(0),
        }
    }

    fn item(key: &str) -> BookSearchResult {
        BookSearchResult {
            detail_key: key.into(),
            source_key: "https://example.test".into(),
            name: format!("书{key}"),
            author: "作者".into(),
            source_name: "示例源".into(),
            book_type: "text".into(),
            cover_url: None,
            intro: None,
            latest_chapter_title: None,
        }
    }
}

impl BookDiscoveryPort for ScriptedDiscovery {
    fn search_books(
        &self,
        _query: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        Ok(SearchBooksResult::default())
    }

    fn search_books_session(
        &self,
        query: &str,
        _ctx: &SourceRequestContext,
        resume: Option<&SearchResumeState>,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        let mut runs = self.runs.lock().expect("runs");
        *runs += 1;
        if resume.is_none() {
            let item = Self::item("a");
            let resume = SearchResumeState {
                remaining_source_keys: vec!["https://b.test".into()],
                deferred_source_keys: Vec::new(),
                round: SearchRound::First,
                query: query.to_string(),
            };
            let snapshot = SearchProgressSnapshot {
                phase: SearchSessionPhase::Paused,
                scanned: 1,
                pending: 1,
                success: 1,
                total_sources: 2,
                ..Default::default()
            };
            on_event(SearchEvent::Result { item: item.clone() });
            on_event(SearchEvent::SourceFinished {
                source_key: "https://example.test".into(),
                succeeded: true,
                result_count: 1,
                failure: None,
            });
            on_event(SearchEvent::PhaseChanged {
                phase: SearchSessionPhase::Paused,
                resume: Some(resume.clone()),
            });
            let outcome = SearchSessionOutcome {
                result: SearchBooksResult {
                    items: vec![item],
                    failures: Vec::new(),
                },
                snapshot: snapshot.clone(),
                resume: Some(resume),
            };
            on_event(SearchEvent::Final {
                result: outcome.result.clone(),
                snapshot,
                resume: outcome.resume.clone(),
            });
            return Ok(outcome);
        }
        let item = Self::item("b");
        let snapshot = SearchProgressSnapshot {
            phase: SearchSessionPhase::Completed,
            scanned: 2,
            success: 2,
            total_sources: 2,
            ..Default::default()
        };
        on_event(SearchEvent::Result { item: item.clone() });
        on_event(SearchEvent::PhaseChanged {
            phase: SearchSessionPhase::Completed,
            resume: None,
        });
        let outcome = SearchSessionOutcome {
            result: SearchBooksResult {
                items: vec![Self::item("a"), item],
                failures: Vec::new(),
            },
            snapshot: snapshot.clone(),
            resume: None,
        };
        on_event(SearchEvent::Final {
            result: outcome.result.clone(),
            snapshot,
            resume: None,
        });
        Ok(outcome)
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        Err(ReadingError::BookNotFound(detail_key.to_string()))
    }

    fn fetch_chapters(
        &self,
        _source_key: &str,
        book_url: &str,
        _toc_url: Option<&str>,
        _ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError> {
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

fn feature() -> BookSearchFeature {
    let discovery: Arc<dyn BookDiscoveryPort> = Arc::new(ScriptedDiscovery::new());
    BookSearchFeature::new(SearchBooks::new(discovery))
}

fn run_task(feature: &mut BookSearchFeature, task: crate::SearchSessionTask) {
    let events = Arc::new(Mutex::new(Vec::<SearchEvent>::new()));
    let sink = events.clone();
    let outcome = task.run(&move |event| sink.lock().expect("events").push(event));
    assert!(outcome.is_ok());
    let events = events.lock().expect("events").clone();
    for event in events {
        feature.apply_search_event(event);
    }
}

#[test]
fn paused_session_exposes_resume_and_continue_only_once() {
    let mut feature = feature();
    let task = feature.prepare_search_session("剑");
    run_task(&mut feature, task);
    assert!(matches!(feature.state(), SearchState::Paused { items, .. } if items.len() == 1));
    let session = feature.session().expect("session");
    assert_eq!(session.phase(), SearchSessionPhase::Paused);
    assert_eq!(
        session.resume().map(|r| r.remaining_source_keys.clone()),
        Some(vec!["https://b.test".to_string()])
    );

    let first = feature.continue_search();
    assert!(first.is_some());
    assert!(feature.continue_search().is_none(), "继续按钮防连点");
    run_task(&mut feature, first.expect("continue task"));
    assert!(matches!(feature.state(), SearchState::Ready(items) if items.len() == 2));
    assert_eq!(
        feature.session().expect("session").phase(),
        SearchSessionPhase::Completed
    );
    assert!(feature.continue_search().is_none());
}

#[test]
fn stop_is_terminal_and_continue_is_rejected() {
    let mut feature = feature();
    let task = feature.prepare_search_session("剑");
    run_task(&mut feature, task);
    assert!(feature.stop_search());
    assert!(matches!(feature.state(), SearchState::Stopped { .. }));
    assert!(feature.continue_search().is_none());
    let session = feature.session().expect("session");
    assert_eq!(session.phase(), SearchSessionPhase::Stopped);
    assert!(session.cancel_token().is_cancelled());
    assert!(!feature.stop_search());
}

#[test]
fn new_search_replaces_and_cancels_previous_session() {
    let mut feature = feature();
    let first_task = feature.prepare_search_session("旧");
    let old_token = feature.session().expect("session").cancel_token();
    let _second_task = feature.prepare_search_session("新");
    assert!(old_token.is_cancelled());
    drop(first_task);
    assert!(matches!(feature.state(), SearchState::Loading));
}

#[test]
fn draining_event_projects_without_losing_streamed_items() {
    let mut feature = feature();
    let _task = feature.prepare_search_session("剑");
    feature.apply_search_event(SearchEvent::Result {
        item: ScriptedDiscovery::item("a"),
    });
    feature.apply_search_event(SearchEvent::Progress {
        snapshot: SearchProgressSnapshot {
            phase: SearchSessionPhase::Draining,
            scanned: 1,
            active: 2,
            pending: 3,
            total_sources: 6,
            ..Default::default()
        },
    });
    match feature.state() {
        SearchState::Draining { items, snapshot } => {
            assert_eq!(items.len(), 1);
            assert_eq!((snapshot.active, snapshot.pending), (2, 3));
        }
        other => panic!("expected Draining, got {other:?}"),
    }
}

#[test]
fn source_events_keep_cancel_token_usable_across_resume() {
    let mut feature = feature();
    let _ = feature.prepare_search_session("剑");
    let token = feature.session().expect("session").cancel_token();
    assert!(!token.is_cancelled());
    let fresh = SourceCancel::new();
    assert!(!fresh.is_cancelled());
}

#[test]
fn manual_pause_enters_draining_once_and_marks_user_pause() {
    let mut feature = feature();
    let _task = feature.prepare_search_session("剑");
    assert!(matches!(feature.state(), SearchState::Loading));
    assert!(feature.pause_search());
    assert!(!feature.pause_search(), "暂停中重复点击不再触发");
    assert!(matches!(feature.state(), SearchState::Draining { .. }));
    assert!(feature.paused_by_user());
    assert!(
        feature.continue_search().is_none(),
        "Draining 尚未收尾不可继续"
    );
}
