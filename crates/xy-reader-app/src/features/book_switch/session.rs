//! 换源候选会话（`XY-PLAN-030` Phase 3）：权威持有分轮搜索状态、deferred 源、候选即时列表与补齐去重。
//! 首轮单源 15s/软截止 60s；首轮超时进 deferred，清空后自动第二轮 25s/软截止 30s（最多重试一次）。

use std::collections::HashSet;

use crate::{
    BookSearchResult, ReadingError, SearchBooks, SearchEvent, SearchProgressSnapshot,
    SearchResumeState, SearchRound, SearchSessionPhase, SourceCancel, SourceErrorKind,
    SourceSwitchCandidate,
};

use super::enrich::{BookSwitchEnrichTask, SwitchCandidateEnrichment};
use super::task::*;
pub struct BookSwitchSession {
    query: String,
    current_source_key: String,
    current_book_url: String,
    round: SearchRound,
    phase: SearchSessionPhase,
    resume: Option<SearchResumeState>,
    cancel: SourceCancel,
    discard_events: bool,
    candidates: Vec<SourceSwitchCandidate>,
    dispatched_enrichment: HashSet<String>,
    failed_enrichment: HashSet<String>,
    first_snapshot: SearchProgressSnapshot,
    current_snapshot: SearchProgressSnapshot,
    second_snapshot: Option<SearchProgressSnapshot>,
    deferred_keys: Vec<String>,
    first_completed: bool,
    limits: BookSwitchRunLimits,
}

impl BookSwitchSession {
    pub(crate) fn new(
        query: &str,
        current_source_key: &str,
        current_book_url: &str,
        limits: BookSwitchRunLimits,
    ) -> Self {
        let mut snapshot = SearchProgressSnapshot::default();
        snapshot.phase = SearchSessionPhase::Running;
        Self {
            query: query.trim().to_string(),
            current_source_key: current_source_key.to_string(),
            current_book_url: current_book_url.to_string(),
            round: SearchRound::First,
            phase: SearchSessionPhase::Running,
            resume: None,
            cancel: SourceCancel::new(),
            discard_events: false,
            candidates: Vec::new(),
            dispatched_enrichment: HashSet::new(),
            failed_enrichment: HashSet::new(),
            first_snapshot: snapshot.clone(),
            current_snapshot: snapshot,
            second_snapshot: None,
            deferred_keys: Vec::new(),
            first_completed: false,
            limits,
        }
    }
    pub fn phase(&self) -> SearchSessionPhase {
        self.phase
    }
    pub fn round(&self) -> SearchRound {
        self.round
    }
    pub fn cancel_token(&self) -> SourceCancel {
        self.cancel.clone()
    }
    pub fn is_paused(&self) -> bool {
        self.phase == SearchSessionPhase::Paused && self.resume.is_some()
    }
    pub fn is_active(&self) -> bool {
        matches!(
            self.phase,
            SearchSessionPhase::Running | SearchSessionPhase::Draining
        )
    }
    pub fn candidates(&self) -> &[SourceSwitchCandidate] {
        &self.candidates
    }
    pub fn start_task(&self, books: SearchBooks) -> BookSwitchSearchTask {
        BookSwitchSearchTask::new(
            books,
            self.query.clone(),
            SearchRound::First,
            None,
            Vec::new(),
            self.cancel.clone(),
            self.limits,
        )
    }
    pub fn begin_continue(&mut self, books: SearchBooks) -> Option<BookSwitchSearchTask> {
        if self.discard_events || !self.is_paused() {
            return None;
        }
        let resume = self.resume.take()?;
        self.round = resume.round;
        self.phase = SearchSessionPhase::Running;
        self.current_snapshot.phase = SearchSessionPhase::Running;
        let query = if self.query.is_empty() {
            resume.query.clone()
        } else {
            self.query.clone()
        };
        Some(BookSwitchSearchTask::new(
            books,
            query,
            resume.round,
            Some(resume),
            self.deferred_keys.clone(),
            self.cancel.clone(),
            self.limits,
        ))
    }
    pub fn stop(&mut self) -> bool {
        if self.discard_events || self.phase == SearchSessionPhase::Completed {
            return false;
        }
        self.cancel.cancel();
        self.discard_events = true;
        self.resume = None;
        self.phase = SearchSessionPhase::Stopped;
        self.current_snapshot.phase = SearchSessionPhase::Stopped;
        self.current_snapshot.active = 0;
        self.current_snapshot.cancelled += self.current_snapshot.pending;
        self.current_snapshot.pending = 0;
        true
    }
    pub fn cancel_for_replace(&mut self) {
        if !matches!(
            self.phase,
            SearchSessionPhase::Completed | SearchSessionPhase::Stopped
        ) {
            self.cancel.cancel();
        }
        self.discard_events = true;
        self.resume = None;
    }
    pub fn apply_event(&mut self, event: BookSwitchEvent) {
        if self.discard_events {
            return;
        }
        match event {
            BookSwitchEvent::Search { round, event } => self.apply_search_event(round, event),
            BookSwitchEvent::RoundChanged {
                round,
                deferred_source_keys,
            } => {
                self.round = round;
                self.deferred_keys = deferred_source_keys;
                self.first_completed = true;
                self.phase = SearchSessionPhase::Running;
                self.resume = None;
                let mut snapshot = SearchProgressSnapshot::default();
                snapshot.phase = SearchSessionPhase::Running;
                snapshot.round2_total = self.deferred_keys.len();
                snapshot.total_sources = self.deferred_keys.len();
                self.current_snapshot = snapshot.clone();
                self.second_snapshot = Some(snapshot);
            }
        }
    }

    fn apply_search_event(&mut self, round: SearchRound, event: SearchEvent) {
        match event {
            SearchEvent::Result { item } => {
                self.add_candidate(item);
                self.sync_round_phase(round, self.current_snapshot.phase);
            }
            SearchEvent::SourceFinished {
                source_key,
                failure,
                ..
            } => {
                if round == SearchRound::First {
                    if let Some(failure) = failure {
                        if (failure.timed_out || failure.kind == SourceErrorKind::Timeout)
                            && !source_key.is_empty()
                            && !self.deferred_keys.contains(&source_key)
                        {
                            self.deferred_keys.push(source_key);
                        }
                    }
                }
            }
            SearchEvent::Progress { snapshot } => {
                self.apply_snapshot(round, snapshot);
            }
            SearchEvent::PhaseChanged { phase, resume } => {
                self.phase = phase;
                self.sync_round_phase(round, phase);
                if phase == SearchSessionPhase::Paused {
                    self.resume = resume;
                } else if matches!(
                    phase,
                    SearchSessionPhase::Stopped | SearchSessionPhase::Completed
                ) {
                    self.resume = None;
                    if round == SearchRound::First && phase == SearchSessionPhase::Completed {
                        self.first_completed = true;
                    }
                }
            }
            SearchEvent::Final {
                result,
                snapshot,
                resume,
            } => {
                for item in result.items {
                    self.add_candidate(item);
                }
                if round == SearchRound::First {
                    for failure in &result.failures {
                        if (failure.timed_out || failure.kind == SourceErrorKind::Timeout)
                            && !failure.source_key.is_empty()
                            && !self.deferred_keys.contains(&failure.source_key)
                        {
                            self.deferred_keys.push(failure.source_key.clone());
                        }
                    }
                }
                self.apply_snapshot(round, snapshot);
                self.phase = snapshot_phase(&self.current_snapshot, self.phase);
                self.sync_round_phase(round, self.phase);
                self.resume = if self.phase == SearchSessionPhase::Paused {
                    resume
                } else {
                    None
                };
                if round == SearchRound::First && self.phase == SearchSessionPhase::Completed {
                    self.first_completed = true;
                }
            }
        }
    }

    fn sync_round_phase(&mut self, round: SearchRound, phase: SearchSessionPhase) {
        if self.round != round {
            self.round = round;
        }
        self.phase = phase;
        let target = if round == SearchRound::First {
            &mut self.first_snapshot
        } else {
            self.second_snapshot.get_or_insert_with(Default::default)
        };
        target.phase = phase;
        self.current_snapshot.phase = phase;
    }

    fn apply_snapshot(&mut self, round: SearchRound, mut snapshot: SearchProgressSnapshot) {
        if self.phase == SearchSessionPhase::Stopped {
            snapshot.phase = SearchSessionPhase::Stopped;
        }
        self.phase = snapshot.phase;
        if round == SearchRound::First {
            self.first_snapshot = snapshot.clone();
        } else {
            self.second_snapshot = Some(snapshot.clone());
        }
        self.current_snapshot = snapshot;
    }

    fn add_candidate(&mut self, item: BookSearchResult) {
        if self
            .candidates
            .iter()
            .any(|existing| existing.detail_key == item.detail_key)
        {
            return;
        }
        self.candidates.push(SourceSwitchCandidate {
            detail_key: item.detail_key,
            source_key: item.source_key,
            source_name: item.source_name,
            book_url: String::new(),
            name: item.name,
            author: item.author,
            chapter_count: 0,
            detail_pending: true,
        });
    }

    /// 按候选列表顺序查看下一个未派发的补齐任务（前部/可见候选优先），不标记派发。
    pub fn peek_enrichment_task(
        &self,
        discovery: std::sync::Arc<dyn crate::BookDiscoveryPort>,
    ) -> Option<BookSwitchEnrichTask> {
        if self.discard_events || self.cancel.is_cancelled() {
            return None;
        }
        let candidate = self.candidates.iter().find(|candidate| {
            candidate.detail_pending
                && !self.dispatched_enrichment.contains(&candidate.detail_key)
                && !self.failed_enrichment.contains(&candidate.detail_key)
        })?;
        Some(BookSwitchEnrichTask::new(
            discovery,
            candidate.detail_key.clone(),
            candidate.source_key.clone(),
            candidate.source_name.clone(),
            self.cancel.clone(),
            self.limits.enrich_timeout_ms,
        ))
    }
    /// 提交补齐任务成功后标记已派发，避免重复入池；失败不重试由 `apply_enrichment` 记录。
    pub fn mark_enrichment_dispatched(&mut self, detail_key: &str) {
        self.dispatched_enrichment.insert(detail_key.to_string());
    }
    /// 合并补齐结果：成功按 `detail_key` 更新行并剔除当前书；失败保留“详情待补齐”不重试。
    pub fn apply_enrichment(
        &mut self,
        detail_key: &str,
        result: Result<SwitchCandidateEnrichment, ReadingError>,
    ) {
        if self.discard_events {
            return;
        }
        match result {
            Ok(enrichment) => {
                let Some(index) = self
                    .candidates
                    .iter()
                    .position(|candidate| candidate.detail_key == detail_key)
                else {
                    return;
                };
                if enrichment.source_key == self.current_source_key
                    && enrichment.book_url == self.current_book_url
                {
                    self.candidates.remove(index);
                    return;
                }
                let candidate = &mut self.candidates[index];
                candidate.source_key = enrichment.source_key;
                candidate.source_name = if enrichment.source_name.trim().is_empty() {
                    candidate.source_name.clone()
                } else {
                    enrichment.source_name
                };
                candidate.book_url = enrichment.book_url;
                candidate.name = if enrichment.name.trim().is_empty() {
                    candidate.name.clone()
                } else {
                    enrichment.name
                };
                candidate.author = if enrichment.author.trim().is_empty() {
                    candidate.author.clone()
                } else {
                    enrichment.author
                };
                candidate.chapter_count = enrichment.chapter_count;
                candidate.detail_pending = false;
            }
            Err(_) => {
                self.failed_enrichment.insert(detail_key.to_string());
            }
        }
    }
    pub fn progress(&self) -> BookSwitchProgress {
        let mut snapshot = if self.round == SearchRound::First {
            self.first_snapshot.clone()
        } else {
            self.second_snapshot
                .clone()
                .unwrap_or_else(|| self.current_snapshot.clone())
        };
        let deferred = snapshot.deferred.max(self.deferred_keys.len());
        snapshot.deferred = deferred;
        BookSwitchProgress {
            round: self.round,
            phase: self.phase,
            snapshot,
            first_snapshot: self.first_snapshot.clone(),
            second_snapshot: self.second_snapshot.clone(),
            deferred,
            enrichment_pending: self
                .candidates
                .iter()
                .filter(|candidate| candidate.detail_pending)
                .count(),
            enrichment_failed: self.failed_enrichment.len(),
            resume_available: self.is_paused(),
        }
    }
}
