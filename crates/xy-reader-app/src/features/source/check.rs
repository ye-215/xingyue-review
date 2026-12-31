//! 书源校验会话 Feature（`XY-PLAN-030` Phase 4）：单会话状态机、暂停/继续/停止与失败重试。
//!
//! 只持有结果映射与会话状态；实际调度经 `CheckBookSources` 端口在后台 lane 完成，
//! 事件经壳层回投后按 source_key 合并，不整表重绘。

use std::collections::HashMap;

use xy_reader_model::{
    BookSource, ReadingError, SearchSessionPhase, SourceCancel, SourceCheckEvent,
    SourceCheckOutcome, SourceCheckProgressSnapshot, SourceCheckResult, SourceCheckResumeState,
    SourceCheckSessionLimits, SourceCheckStatus, SourceRequestContext,
};

use crate::library::CheckBookSources;

pub const DEFAULT_SOURCE_CHECK_TIMEOUT_MS: u64 = 180_000;
pub const DEFAULT_SOURCE_CHECK_SOFT_DEADLINE_MS: u64 = 600_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCheckLimits {
    pub timeout_ms: u64,
    pub soft_deadline_ms: u64,
    pub max_concurrency: Option<usize>,
}

impl Default for SourceCheckLimits {
    fn default() -> Self {
        Self {
            timeout_ms: DEFAULT_SOURCE_CHECK_TIMEOUT_MS,
            soft_deadline_ms: DEFAULT_SOURCE_CHECK_SOFT_DEADLINE_MS,
            max_concurrency: None,
        }
    }
}

impl SourceCheckLimits {
    pub fn to_session_limits(&self) -> SourceCheckSessionLimits {
        SourceCheckSessionLimits {
            timeout_ms: Some(self.timeout_ms),
            soft_deadline_ms: Some(self.soft_deadline_ms),
            max_concurrency: self.max_concurrency,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCheckState {
    pub phase: SearchSessionPhase,
    pub progress: SourceCheckProgressSnapshot,
    pub result_count: usize,
    pub last_error: Option<String>,
}

pub struct SourceCheckTask {
    check: CheckBookSources,
    sources: Vec<BookSource>,
    ctx: SourceRequestContext,
    resume: Option<SourceCheckResumeState>,
    limits: SourceCheckSessionLimits,
}

impl SourceCheckTask {
    pub fn run(
        self,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> Result<SourceCheckOutcome, ReadingError> {
        self.check.check_session(
            &self.sources,
            &self.ctx,
            self.resume.as_ref(),
            &self.limits,
            on_event,
        )
    }
}

struct SourceCheckSession {
    sources: Vec<BookSource>,
    cancel: SourceCancel,
    phase: SearchSessionPhase,
    snapshot: SourceCheckProgressSnapshot,
    resume: Option<SourceCheckResumeState>,
    limits: SourceCheckSessionLimits,
}

impl SourceCheckSession {
    fn new(sources: Vec<BookSource>, limits: SourceCheckSessionLimits) -> Self {
        let total = sources.len();
        Self {
            sources,
            cancel: SourceCancel::new(),
            phase: SearchSessionPhase::Running,
            snapshot: SourceCheckProgressSnapshot {
                phase: SearchSessionPhase::Running,
                pending: total,
                total,
                ..Default::default()
            },
            resume: None,
            limits,
        }
    }
}

pub struct SourceCheckFeature {
    check: CheckBookSources,
    session: Option<SourceCheckSession>,
    results: HashMap<String, SourceCheckResult>,
    last_error: Option<String>,
}

impl SourceCheckFeature {
    pub fn new(check: CheckBookSources) -> Self {
        Self {
            check,
            session: None,
            results: HashMap::new(),
            last_error: None,
        }
    }

    pub fn phase(&self) -> SearchSessionPhase {
        self.session
            .as_ref()
            .map(|session| session.phase)
            .unwrap_or(SearchSessionPhase::Completed)
    }

    pub fn has_results(&self) -> bool {
        !self.results.is_empty()
    }

    pub fn result_for(&self, source_key: &str) -> Option<&SourceCheckResult> {
        self.results.get(source_key)
    }

    pub fn snapshot(&self) -> SourceCheckState {
        let (phase, progress) = match &self.session {
            Some(session) => (session.phase, session.snapshot.clone()),
            None => (
                SearchSessionPhase::Completed,
                SourceCheckProgressSnapshot::default(),
            ),
        };
        SourceCheckState {
            phase,
            progress,
            result_count: self.results.len(),
            last_error: self.last_error.clone(),
        }
    }

    fn cancel_active(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.cancel.cancel();
        }
    }

    /// 启动整批或单源校验：覆盖旧会话与旧结果，立即进入 Running 并返回后台任务。
    pub fn start(
        &mut self,
        sources: Vec<BookSource>,
        limits: SourceCheckLimits,
    ) -> SourceCheckTask {
        self.cancel_active();
        self.results.clear();
        self.last_error = None;
        let session_limits = limits.to_session_limits();
        let session = SourceCheckSession::new(sources, session_limits.clone());
        let task = SourceCheckTask {
            check: self.check.clone(),
            sources: session.sources.clone(),
            ctx: SourceRequestContext::with_cancel(session.cancel.clone(), 0),
            resume: None,
            limits: session_limits,
        };
        self.session = Some(session);
        task
    }

    /// 仅 Paused 可继续；调用后立即进入 Running，重复点击返回 `None`（防连点破坏单会话）。
    pub fn continue_check(&mut self) -> Option<SourceCheckTask> {
        let session = self.session.as_mut()?;
        if session.phase != SearchSessionPhase::Paused {
            return None;
        }
        let resume = session.resume.take()?;
        session.phase = SearchSessionPhase::Running;
        session.snapshot.phase = SearchSessionPhase::Running;
        session.snapshot.pending = resume.remaining_source_keys.len();
        let task = SourceCheckTask {
            check: self.check.clone(),
            sources: session.sources.clone(),
            ctx: SourceRequestContext::with_cancel(session.cancel.clone(), 0),
            resume: Some(resume),
            limits: session.limits.clone(),
        };
        Some(task)
    }

    /// 停止当前会话：取消令牌并丢弃剩余队列；停止后不能继续，只能重新发起。
    pub fn stop(&mut self) -> bool {
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        if matches!(
            session.phase,
            SearchSessionPhase::Completed | SearchSessionPhase::Stopped
        ) {
            return false;
        }
        session.cancel.cancel();
        session.phase = SearchSessionPhase::Stopped;
        session.snapshot.phase = SearchSessionPhase::Stopped;
        session.snapshot.active = 0;
        session.snapshot.pending = 0;
        session.resume = None;
        true
    }

    /// 仅保留失败项重试：运行中返回 `None`；已通过/取消项保持原结果不变。
    pub fn retry_failed(&mut self) -> Option<SourceCheckTask> {
        if matches!(
            self.phase(),
            SearchSessionPhase::Running | SearchSessionPhase::Draining
        ) {
            return None;
        }
        let failed_keys: Vec<String> = self
            .results
            .values()
            .filter(|result| result.status == SourceCheckStatus::Failed)
            .map(|result| result.source_key.clone())
            .collect();
        if failed_keys.is_empty() {
            return None;
        }
        let (sources, session_limits) = {
            let Some(previous) = self.session.as_ref() else {
                return None;
            };
            let sources: Vec<BookSource> = previous
                .sources
                .iter()
                .filter(|source| failed_keys.contains(&source.source_url))
                .cloned()
                .collect();
            (sources, previous.limits.clone())
        };
        if sources.is_empty() {
            return None;
        }
        for key in &failed_keys {
            self.results.remove(key);
        }
        self.cancel_active();
        self.last_error = None;
        let session = SourceCheckSession::new(sources, session_limits.clone());
        let task = SourceCheckTask {
            check: self.check.clone(),
            sources: session.sources.clone(),
            ctx: SourceRequestContext::with_cancel(session.cancel.clone(), 0),
            resume: None,
            limits: session_limits,
        };
        self.session = Some(session);
        Some(task)
    }

    pub fn apply_event(&mut self, event: SourceCheckEvent) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        match event {
            SourceCheckEvent::Result { result } => {
                self.results.insert(result.source_key.clone(), result);
            }
            SourceCheckEvent::Progress { snapshot } => {
                session.snapshot = snapshot;
                session.snapshot.phase = session.phase;
            }
            SourceCheckEvent::PhaseChanged { phase, resume } => {
                session.phase = phase;
                session.snapshot.phase = phase;
                session.resume = resume.clone();
                if phase == SearchSessionPhase::Stopped {
                    session.cancel.cancel();
                    session.resume = None;
                    session.snapshot.active = 0;
                    session.snapshot.pending = 0;
                }
            }
            SourceCheckEvent::Final { outcome } => {
                session.phase = outcome.snapshot.phase;
                session.snapshot = outcome.snapshot;
                session.resume = outcome.resume;
            }
        }
    }

    pub fn apply_error(&mut self, error: &ReadingError) {
        if let Some(session) = self.session.as_mut() {
            session.phase = SearchSessionPhase::Stopped;
            session.snapshot.phase = SearchSessionPhase::Stopped;
            session.snapshot.active = 0;
            session.snapshot.pending = 0;
            session.resume = None;
            session.cancel.cancel();
        }
        self.last_error = Some(format!(
            "书源校验失败：{}",
            crate::safe_error_text(error, "请稍后重试")
        ));
    }

    pub fn task_rejected(&mut self, message: &str) {
        if let Some(session) = self.session.as_mut() {
            session.phase = SearchSessionPhase::Stopped;
            session.snapshot.phase = SearchSessionPhase::Stopped;
            session.snapshot.active = 0;
            session.snapshot.pending = 0;
            session.resume = None;
        }
        self.last_error = Some(message.chars().take(120).collect());
    }
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;

impl crate::host::ReaderSliceHost {
    pub fn source_check(&self) -> &SourceCheckFeature {
        &self.source_check
    }

    pub fn source_check_mut(&mut self) -> &mut SourceCheckFeature {
        &mut self.source_check
    }
}
