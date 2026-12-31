//! 搜索/换源/书源校验会话契约（`XY-ADR-0020`、`XY-PLAN-030` Phase 0）。
//!
//! 本模块只放可序列化的只读数据与状态枚举；调度、队列与线程归属在
//! `xy-reader-source`，会话生命周期在 `xy-reader-app`。

use serde::{Deserialize, Serialize};

use crate::search::{BookSearchResult, SearchBooksResult, SourceFailure};

/// 搜索/换源/校验会话状态机阶段；合法迁移见 `XY-ADR-0020 §3.4`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchSessionPhase {
    #[default]
    Running,
    Draining,
    Paused,
    Stopped,
    Completed,
}

/// 换源轮次：首轮全量源，第二轮只重试 deferred 源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchRound {
    #[default]
    First,
    Second,
}

/// 超时发生或预算耗尽所在的诊断阶段（`XY-ADR-0020 §3.11`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchTimeoutStage {
    Connect,
    Read,
    Call,
    SourceBudget,
    Js,
    Webview,
}

impl SearchTimeoutStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Read => "read",
            Self::Call => "call",
            Self::SourceBudget => "source_budget",
            Self::Js => "js",
            Self::Webview => "webview",
        }
    }
}

impl std::fmt::Display for SearchTimeoutStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 单次会话运行的调度限制（普通搜索/换源分轮使用）；旧端口实现可忽略。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchSessionLimits {
    /// 单源预算毫秒；`None` 使用端口策略默认。
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    /// 软截止毫秒；`None` 表示不设软截止（仅有旧默认路径由端口填充）。
    #[serde(default)]
    pub soft_deadline_ms: Option<u64>,
    #[serde(default)]
    pub round: SearchRound,
    #[serde(default)]
    pub deferred_source_keys: Vec<String>,
    #[serde(default)]
    pub round2_scanned: usize,
    #[serde(default)]
    pub round2_total: usize,
}

/// 会话进度快照：由独立原子计数生成，不依赖结果队列是否已满。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchProgressSnapshot {
    #[serde(default)]
    pub phase: SearchSessionPhase,
    #[serde(default)]
    pub scanned: usize,
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub pending: usize,
    #[serde(default)]
    pub success: usize,
    #[serde(default)]
    pub failed: usize,
    #[serde(default)]
    pub timeout: usize,
    #[serde(default)]
    pub cancelled: usize,
    #[serde(default)]
    pub deferred: usize,
    #[serde(default)]
    pub round2_scanned: usize,
    #[serde(default)]
    pub round2_total: usize,
    #[serde(default)]
    pub total_sources: usize,
}

/// 暂停后继续所需的最小恢复状态；由 App 会话持有并回传端口，不暴露 `BookSource`。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchResumeState {
    #[serde(default)]
    pub remaining_source_keys: Vec<String>,
    #[serde(default)]
    pub deferred_source_keys: Vec<String>,
    #[serde(default)]
    pub round: SearchRound,
    #[serde(default)]
    pub query: String,
}

/// 引擎向应用层/UI 增量上报的会话事件；结果事件立即上报，不再等待固定合批窗口。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SearchEvent {
    Result {
        item: BookSearchResult,
    },
    SourceFinished {
        source_key: String,
        succeeded: bool,
        result_count: usize,
        failure: Option<SourceFailure>,
    },
    Progress {
        snapshot: SearchProgressSnapshot,
    },
    PhaseChanged {
        phase: SearchSessionPhase,
        resume: Option<SearchResumeState>,
    },
    Final {
        result: SearchBooksResult,
        snapshot: SearchProgressSnapshot,
        resume: Option<SearchResumeState>,
    },
}

/// 端口一次会话调用（运行到完成、暂停或停止）的聚合返回值。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchSessionOutcome {
    #[serde(default)]
    pub result: SearchBooksResult,
    #[serde(default)]
    pub snapshot: SearchProgressSnapshot,
    #[serde(default)]
    pub resume: Option<SearchResumeState>,
}

impl SearchSessionOutcome {
    pub fn completed(result: SearchBooksResult, total_sources: usize) -> Self {
        let scanned = total_sources;
        Self {
            result,
            snapshot: SearchProgressSnapshot {
                phase: SearchSessionPhase::Completed,
                scanned,
                total_sources,
                ..SearchProgressSnapshot::default()
            },
            resume: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_stage_and_phase_serde_use_snake_case() {
        let stage: SearchTimeoutStage =
            serde_json::from_str("\"source_budget\"").expect("timeout stage");
        assert_eq!(stage, SearchTimeoutStage::SourceBudget);
        assert_eq!(stage.as_str(), "source_budget");
        let phase: SearchSessionPhase =
            serde_json::from_str("\"draining\"").expect("session phase");
        assert_eq!(phase, SearchSessionPhase::Draining);
    }

    #[test]
    fn progress_snapshot_defaults_are_compatible() {
        let snapshot: SearchProgressSnapshot =
            serde_json::from_str("{\"scanned\":3,\"total_sources\":9}").expect("snapshot");
        assert_eq!(snapshot.phase, SearchSessionPhase::Running);
        assert_eq!(snapshot.scanned, 3);
        assert_eq!(snapshot.total_sources, 9);
        assert_eq!(snapshot.active, 0);
    }

    #[test]
    fn resumed_round_and_keys_round_trip() {
        let resume = SearchResumeState {
            remaining_source_keys: vec!["https://a.test".into()],
            deferred_source_keys: vec!["https://b.test".into()],
            round: SearchRound::Second,
            query: "剑来".into(),
        };
        let encoded = serde_json::to_string(&resume).expect("encode");
        let decoded: SearchResumeState = serde_json::from_str(&encoded).expect("decode");
        assert_eq!(decoded, resume);
    }
}
