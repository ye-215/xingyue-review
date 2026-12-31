//! 应用层搜索会话（`XY-PLAN-030` Phase 2）：持有取消令牌、恢复状态、累计结果与快照，
//! 不依赖 UI 或线程实现；桌面壳只通过任务对象把一次运行提交到搜索 lane。

use crate::{
    BookSearchResult, ReadingError, SearchBooks, SearchEvent, SearchProgressSnapshot,
    SearchResumeState, SearchSessionOutcome, SearchSessionPhase, SourceCancel, SourceFailure,
    SourceRequestContext,
};

use super::SearchState;

/// 一次会话调用：携带端口、查询、可选恢复状态与取消令牌，可在搜索 lane 上同步执行。
pub struct SearchSessionTask {
    books: SearchBooks,
    query: String,
    resume: Option<SearchResumeState>,
    cancel: SourceCancel,
    /// 手动暂停信号（P6-03 §4）：仅本轮运行有效，继续时由会话重置。
    pause: SourceCancel,
}

impl SearchSessionTask {
    pub fn cancel_token(&self) -> SourceCancel {
        self.cancel.clone()
    }

    pub fn run(
        self,
        on_event: &(dyn Fn(SearchEvent) + Send + Sync),
    ) -> Result<SearchSessionOutcome, ReadingError> {
        let ctx = SourceRequestContext {
            cancel: self.cancel,
            timeout_ms: 0,
            pause: Some(self.pause),
        };
        self.books
            .execute_session(&self.query, &ctx, self.resume.as_ref(), on_event)
    }
}

/// 当前搜索会话的权威状态；队列剩余/deferred 以 `SearchResumeState` 形式持有。
pub struct SearchSession {
    query: String,
    phase: SearchSessionPhase,
    snapshot: SearchProgressSnapshot,
    items: Vec<BookSearchResult>,
    failures: Vec<SourceFailure>,
    resume: Option<SearchResumeState>,
    cancel: SourceCancel,
    pause: SourceCancel,
    paused_by_user: bool,
    discard_events: bool,
}

impl SearchSession {
    pub fn new(query: &str) -> Self {
        let mut snapshot = SearchProgressSnapshot::default();
        snapshot.phase = SearchSessionPhase::Running;
        Self {
            query: query.trim().to_string(),
            phase: SearchSessionPhase::Running,
            snapshot,
            items: Vec::new(),
            failures: Vec::new(),
            resume: None,
            cancel: SourceCancel::new(),
            pause: SourceCancel::new(),
            paused_by_user: false,
            discard_events: false,
        }
    }

    pub fn phase(&self) -> SearchSessionPhase {
        self.phase
    }

    pub fn snapshot(&self) -> &SearchProgressSnapshot {
        &self.snapshot
    }

    pub fn items(&self) -> &[BookSearchResult] {
        &self.items
    }

    pub fn resume(&self) -> Option<&SearchResumeState> {
        self.resume.as_ref()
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

    pub fn start_task(&self, books: SearchBooks) -> SearchSessionTask {
        self.task(books, None)
    }

    pub fn begin_continue(&mut self, books: SearchBooks) -> Option<SearchSessionTask> {
        if self.discard_events || !self.is_paused() {
            return None;
        }
        let resume = self.resume.take()?;
        // 继续搜索重置本轮手动暂停信号，避免沿用已触发的暂停令牌导致立即再次暂停。
        self.pause = SourceCancel::new();
        self.paused_by_user = false;
        self.phase = SearchSessionPhase::Running;
        self.snapshot.phase = SearchSessionPhase::Running;
        let query = if self.query.is_empty() {
            resume.query.clone()
        } else {
            self.query.clone()
        };
        Some(SearchSessionTask {
            books,
            query,
            resume: Some(resume),
            cancel: self.cancel.clone(),
            pause: self.pause.clone(),
        })
    }

    fn task(&self, books: SearchBooks, resume: Option<SearchResumeState>) -> SearchSessionTask {
        SearchSessionTask {
            books,
            query: self.query.clone(),
            resume,
            cancel: self.cancel.clone(),
            pause: self.pause.clone(),
        }
    }

    /// 手动暂停：停止派发新源、在途收尾进入 Draining，随后由引擎事件进入 Paused；不取消会话。
    /// 重复点击或非运行态返回 false，避免产生多个暂停提交。
    pub fn pause(&mut self) -> bool {
        if self.discard_events
            || !matches!(
                self.phase,
                SearchSessionPhase::Running | SearchSessionPhase::Draining
            )
            || self.pause.is_cancelled()
        {
            return false;
        }
        self.pause.cancel();
        self.paused_by_user = true;
        self.phase = SearchSessionPhase::Draining;
        self.snapshot.phase = SearchSessionPhase::Draining;
        true
    }

    /// 停止当前会话：立即取消令牌并进入终态；UI 无需等待后台 join。
    /// 当前暂停是否由用户主动点击触发（供 feature 投影文案）。
    pub(super) fn paused_by_user(&self) -> bool {
        self.paused_by_user
    }

    pub fn stop(&mut self) -> bool {
        if self.discard_events || matches!(self.phase, SearchSessionPhase::Completed) {
            return false;
        }
        self.cancel.cancel();
        self.discard_events = true;
        self.resume = None;
        self.phase = SearchSessionPhase::Stopped;
        self.snapshot.phase = SearchSessionPhase::Stopped;
        self.snapshot.active = 0;
        self.snapshot.cancelled += self.snapshot.pending;
        self.snapshot.pending = 0;
        true
    }

    /// 新搜索替换旧会话/关闭页面时调用：取消旧令牌并丢弃其后续事件。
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

    pub fn apply_event(&mut self, event: SearchEvent) {
        if self.discard_events || self.phase == SearchSessionPhase::Completed {
            return;
        }
        match event {
            SearchEvent::Result { item } => {
                if !self
                    .items
                    .iter()
                    .any(|existing| existing.detail_key == item.detail_key)
                {
                    self.items.push(item);
                }
            }
            SearchEvent::SourceFinished { failure, .. } => {
                if let Some(failure) = failure {
                    self.failures.push(failure);
                }
            }
            SearchEvent::Progress { snapshot } => {
                self.apply_snapshot(snapshot);
            }
            SearchEvent::PhaseChanged { phase, resume } => {
                self.phase = phase;
                self.snapshot.phase = phase;
                if phase == SearchSessionPhase::Paused {
                    self.resume = resume;
                } else if matches!(
                    phase,
                    SearchSessionPhase::Stopped | SearchSessionPhase::Completed
                ) {
                    self.resume = None;
                }
            }
            SearchEvent::Final {
                result,
                snapshot,
                resume,
            } => {
                self.items = dedupe_items(result.items);
                self.failures = result.failures;
                self.snapshot = snapshot;
                self.phase = snapshot_phase(&self.snapshot, self.phase);
                self.snapshot.phase = self.phase;
                self.resume = if self.phase == SearchSessionPhase::Paused {
                    resume
                } else {
                    None
                };
            }
        }
    }

    fn apply_snapshot(&mut self, mut snapshot: SearchProgressSnapshot) {
        if self.phase != SearchSessionPhase::Stopped {
            self.phase = snapshot.phase;
        }
        snapshot.phase = self.phase;
        self.snapshot = snapshot;
    }

    pub fn project_state(&self) -> SearchState {
        match self.phase {
            SearchSessionPhase::Running => {
                if self.items.is_empty() {
                    SearchState::Loading
                } else {
                    SearchState::Streaming {
                        items: self.items.clone(),
                        completed_sources: self.snapshot.scanned,
                        total_sources: self.snapshot.total_sources,
                    }
                }
            }
            SearchSessionPhase::Draining => SearchState::Draining {
                items: self.items.clone(),
                snapshot: self.snapshot.clone(),
            },
            SearchSessionPhase::Paused => SearchState::Paused {
                items: self.items.clone(),
                snapshot: self.snapshot.clone(),
            },
            SearchSessionPhase::Stopped => SearchState::Stopped {
                items: self.items.clone(),
                snapshot: self.snapshot.clone(),
            },
            SearchSessionPhase::Completed => {
                completed_state(self.items.clone(), self.failures.clone())
            }
        }
    }
}

fn snapshot_phase(
    snapshot: &SearchProgressSnapshot,
    fallback: SearchSessionPhase,
) -> SearchSessionPhase {
    match snapshot.phase {
        SearchSessionPhase::Running if snapshot.scanned == 0 && snapshot.total_sources == 0 => {
            fallback
        }
        phase => phase,
    }
}

fn dedupe_items(items: Vec<BookSearchResult>) -> Vec<BookSearchResult> {
    let mut unique = Vec::new();
    for item in items {
        if !unique
            .iter()
            .any(|existing: &BookSearchResult| existing.detail_key == item.detail_key)
        {
            unique.push(item);
        }
    }
    unique
}

pub(super) fn completed_state(
    items: Vec<BookSearchResult>,
    failures: Vec<SourceFailure>,
) -> SearchState {
    if items.is_empty() && !failures.is_empty() {
        let summary = failures
            .iter()
            .map(SourceFailure::user_message)
            .collect::<Vec<_>>()
            .join("；");
        SearchState::Error(format!("全部源失败：{summary}"))
    } else if items.is_empty() {
        SearchState::Empty
    } else if !failures.is_empty() {
        SearchState::Partial { items, failures }
    } else {
        SearchState::Ready(items)
    }
}
