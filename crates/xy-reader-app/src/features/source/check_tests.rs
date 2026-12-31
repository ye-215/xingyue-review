use std::sync::{Arc, Mutex};

use xy_reader_model::{
    BookSource, BookSourceCheckPort, BookSourceType, ReadingError, SearchSessionPhase,
    SourceCheckEvent, SourceCheckOutcome, SourceCheckProgressSnapshot, SourceCheckResult,
    SourceCheckResumeState, SourceCheckSessionLimits, SourceCheckStage, SourceCheckStatus,
    SourceRequestContext,
};

use super::{SourceCheckFeature, SourceCheckLimits, SourceCheckState};
use crate::library::CheckBookSources;

struct FakePort {
    calls: Mutex<Vec<Vec<String>>>,
}

impl FakePort {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
        })
    }

    fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().unwrap().clone()
    }
}

impl BookSourceCheckPort for FakePort {
    fn check_sources_session(
        &self,
        sources: &[BookSource],
        _ctx: &SourceRequestContext,
        _resume: Option<&SourceCheckResumeState>,
        _limits: &SourceCheckSessionLimits,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> Result<SourceCheckOutcome, ReadingError> {
        self.calls
            .lock()
            .unwrap()
            .push(sources.iter().map(|s| s.source_url.clone()).collect());
        let outcome = SourceCheckOutcome {
            results: Vec::new(),
            snapshot: SourceCheckProgressSnapshot {
                phase: SearchSessionPhase::Completed,
                scanned: sources.len(),
                passed: sources.len(),
                total: sources.len(),
                ..Default::default()
            },
            resume: None,
        };
        on_event(SourceCheckEvent::Final {
            outcome: outcome.clone(),
        });
        Ok(outcome)
    }
}

fn source(url: &str) -> BookSource {
    BookSource {
        id: String::new(),
        source_url: url.to_string(),
        name: url.to_string(),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: false,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 0,
        book_url_pattern: String::new(),
        explore_url: String::new(),
        search_url: format!("{url}/s?q={{{{key}}}}"),
        rule_search_json: None,
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: None,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: String::new(),
        variable_comment: String::new(),
        created_at: 0,
        updated_at: 0,
    }
}

fn result(key: &str, status: SourceCheckStatus) -> SourceCheckResult {
    SourceCheckResult {
        source_key: key.to_string(),
        source_id: String::new(),
        name: key.to_string(),
        status,
        failed_stage: if status == SourceCheckStatus::Failed {
            Some(SourceCheckStage::Search)
        } else {
            None
        },
        timeout_stage: None,
        elapsed_ms: 1,
        message: None,
        rule_fragment: None,
        chapters_checked: 0,
        stages: Vec::new(),
    }
}

fn feature(port: Arc<FakePort>) -> SourceCheckFeature {
    SourceCheckFeature::new(CheckBookSources::new(port))
}

fn resume_state(keys: Vec<String>, total: usize) -> SourceCheckResumeState {
    SourceCheckResumeState {
        remaining_source_keys: keys,
        scanned: 0,
        passed: 0,
        failed: 0,
        cancelled: 0,
        total,
    }
}

#[test]
fn default_limits_match_policy() {
    let limits = SourceCheckLimits::default();
    assert_eq!(limits.timeout_ms, 180_000);
    assert_eq!(limits.soft_deadline_ms, 600_000);
}

#[test]
fn continue_only_from_paused_and_stop_invalidates_continue() {
    let port = FakePort::new();
    let mut feature = feature(port.clone());
    let task = feature.start(vec![source("http://a.local")], SourceCheckLimits::default());
    let keys = port.calls();
    assert!(keys.is_empty());
    let _ = task;
    feature.apply_event(SourceCheckEvent::PhaseChanged {
        phase: SearchSessionPhase::Paused,
        resume: Some(resume_state(vec!["http://a.local".to_string()], 1)),
    });
    assert_eq!(feature.phase(), SearchSessionPhase::Paused);
    let task = feature.continue_check().expect("paused can continue");
    assert!(
        feature.continue_check().is_none(),
        "double continue must be rejected"
    );
    assert_eq!(feature.phase(), SearchSessionPhase::Running);
    task.run(&|_| {}).unwrap();
    assert_eq!(port.calls().len(), 1);
    assert!(feature.stop());
    assert!(!feature.stop());
    assert_eq!(feature.phase(), SearchSessionPhase::Stopped);
    assert!(
        feature.continue_check().is_none(),
        "stopped cannot continue"
    );
}

#[test]
fn results_merge_by_key_and_retry_only_failed_sources() {
    let port = FakePort::new();
    let mut feature = feature(port.clone());
    let sources = vec![
        source("http://a.local"),
        source("http://b.local"),
        source("http://c.local"),
    ];
    let _task = feature.start(sources, SourceCheckLimits::default());
    feature.apply_event(SourceCheckEvent::Result {
        result: result("http://a.local", SourceCheckStatus::Passed),
    });
    feature.apply_event(SourceCheckEvent::Result {
        result: result("http://b.local", SourceCheckStatus::Failed),
    });
    feature.apply_event(SourceCheckEvent::Result {
        result: result("http://c.local", SourceCheckStatus::Cancelled),
    });
    feature.apply_event(SourceCheckEvent::Final {
        outcome: SourceCheckOutcome {
            results: Vec::new(),
            snapshot: SourceCheckProgressSnapshot {
                phase: SearchSessionPhase::Completed,
                scanned: 3,
                passed: 1,
                failed: 1,
                cancelled: 1,
                total: 3,
                ..Default::default()
            },
            resume: None,
        },
    });
    assert_eq!(feature.snapshot().result_count, 3);
    assert_eq!(
        feature.result_for("http://a.local").unwrap().status,
        SourceCheckStatus::Passed
    );
    let retry = feature.retry_failed().expect("failed result can retry");
    retry.run(&|_| {}).unwrap();
    assert_eq!(port.calls(), vec![vec!["http://b.local".to_string()]]);
    // 通过项与取消项保留，不被重试清除。
    assert_eq!(feature.snapshot().result_count, 2);
    assert!(feature.result_for("http://a.local").is_some());
    assert!(feature.result_for("http://c.local").is_some());
}

#[test]
fn retry_rejected_while_running_and_error_stops_session() {
    let port = FakePort::new();
    let mut feature = feature(port);
    let _task = feature.start(vec![source("http://a.local")], SourceCheckLimits::default());
    assert!(feature.retry_failed().is_none());
    feature.apply_event(SourceCheckEvent::Result {
        result: result("http://a.local", SourceCheckStatus::Failed),
    });
    assert!(
        feature.retry_failed().is_none(),
        "running session cannot start retry"
    );
    feature.apply_error(&ReadingError::InvalidInput("boom".into()));
    assert_eq!(feature.phase(), SearchSessionPhase::Stopped);
    let state: SourceCheckState = feature.snapshot();
    assert!(state.last_error.is_some());
    assert!(feature.retry_failed().is_some());
}

#[test]
fn task_rejected_marks_stopped_without_panicking() {
    let port = FakePort::new();
    let mut feature = feature(port);
    let _task = feature.start(vec![source("http://a.local")], SourceCheckLimits::default());
    feature.task_rejected("队列已满");
    let state = feature.snapshot();
    assert_eq!(state.phase, SearchSessionPhase::Stopped);
    assert!(state.last_error.unwrap().contains("队列已满"));
}

struct OutcomePort {
    status: SourceCheckStatus,
    chapters: usize,
}

impl BookSourceCheckPort for OutcomePort {
    fn check_sources_session(
        &self,
        sources: &[BookSource],
        _ctx: &SourceRequestContext,
        _resume: Option<&SourceCheckResumeState>,
        _limits: &SourceCheckSessionLimits,
        _on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> Result<SourceCheckOutcome, ReadingError> {
        let key = sources[0].source_url.clone();
        Ok(SourceCheckOutcome {
            results: vec![SourceCheckResult {
                source_key: key.clone(),
                source_id: String::new(),
                name: key,
                status: self.status,
                failed_stage: if self.status == SourceCheckStatus::Failed {
                    Some(SourceCheckStage::Search)
                } else {
                    None
                },
                timeout_stage: None,
                elapsed_ms: 1,
                message: None,
                rule_fragment: None,
                chapters_checked: self.chapters,
                stages: Vec::new(),
            }],
            snapshot: SourceCheckProgressSnapshot {
                phase: SearchSessionPhase::Completed,
                scanned: 1,
                passed: usize::from(self.status == SourceCheckStatus::Passed),
                failed: usize::from(self.status == SourceCheckStatus::Failed),
                total: 1,
                ..Default::default()
            },
            resume: None,
        })
    }
}

#[test]
fn verify_source_with_check_maps_pass_and_stage_failure_safely() {
    let limits = SourceCheckLimits::default().to_session_limits();
    let source = source("http://a.local");
    let ok_port: Arc<dyn BookSourceCheckPort> = Arc::new(OutcomePort {
        status: SourceCheckStatus::Passed,
        chapters: 12,
    });
    let verified = crate::verify_source_with_check(ok_port, &source, &limits).unwrap();
    assert_eq!(verified.chapter_count, 12);
    let fail_port: Arc<dyn BookSourceCheckPort> = Arc::new(OutcomePort {
        status: SourceCheckStatus::Failed,
        chapters: 0,
    });
    let error = crate::verify_source_with_check(fail_port, &source, &limits).unwrap_err();
    let text = error.to_string();
    assert!(text.contains("搜索"), "message={text}");
}
