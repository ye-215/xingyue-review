//! 书源校验会话契约（`XY-ADR-0020 §3.6`、`XY-PLAN-030` Phase 4）。
//!
//! 只放可序列化的只读结果/进度/事件与恢复状态；调度与阶段探测在 `xy-reader-source::check_batch`，
//! 会话生命周期在 `xy-reader-app`。

use serde::{Deserialize, Serialize};

use crate::search::{SearchSessionPhase, SearchTimeoutStage};

/// 校验阶段：静态编译/规则诊断后，按源能力依次执行搜索/发现及详情→目录→正文探测。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceCheckStage {
    Static,
    Search,
    Explore,
    Detail,
    Toc,
    Content,
}

impl SourceCheckStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Static => "static",
            Self::Search => "search",
            Self::Explore => "explore",
            Self::Detail => "detail",
            Self::Toc => "toc",
            Self::Content => "content",
        }
    }
}

impl std::fmt::Display for SourceCheckStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceCheckStatus {
    Passed,
    Failed,
    Cancelled,
}

/// 单阶段结果（用于定位失败阶段与超时阶段，不保存规则原文/正文）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCheckStageResult {
    pub stage: SourceCheckStage,
    pub passed: bool,
    pub skipped: bool,
    pub elapsed_ms: u64,
    #[serde(default)]
    pub timeout_stage: Option<SearchTimeoutStage>,
    #[serde(default)]
    pub message: Option<String>,
}

/// 单源真实校验结果；`status == Passed` 才表示搜索/发现入口与详情→目录→正文链路均探测通过。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCheckResult {
    pub source_key: String,
    #[serde(default)]
    pub source_id: String,
    #[serde(default)]
    pub name: String,
    pub status: SourceCheckStatus,
    #[serde(default)]
    pub failed_stage: Option<SourceCheckStage>,
    #[serde(default)]
    pub timeout_stage: Option<SearchTimeoutStage>,
    pub elapsed_ms: u64,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub rule_fragment: Option<String>,
    pub chapters_checked: usize,
    #[serde(default)]
    pub stages: Vec<SourceCheckStageResult>,
}

impl SourceCheckResult {
    pub fn passed(&self) -> bool {
        self.status == SourceCheckStatus::Passed
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SourceCheckProgressSnapshot {
    #[serde(default)]
    pub phase: SearchSessionPhase,
    #[serde(default)]
    pub scanned: usize,
    #[serde(default)]
    pub passed: usize,
    #[serde(default)]
    pub failed: usize,
    #[serde(default)]
    pub cancelled: usize,
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub pending: usize,
    #[serde(default)]
    pub total: usize,
}

/// 软截止暂停后的恢复状态：由 App 会话持有并回传端口；不暴露 `BookSource`。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SourceCheckResumeState {
    #[serde(default)]
    pub remaining_source_keys: Vec<String>,
    #[serde(default)]
    pub scanned: usize,
    #[serde(default)]
    pub passed: usize,
    #[serde(default)]
    pub failed: usize,
    #[serde(default)]
    pub cancelled: usize,
    #[serde(default)]
    pub total: usize,
}

/// 校验会话限制；`None` 使用端口默认（单源 180s、软截止 600s、并发按档位 8/4/最大 16）。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SourceCheckSessionLimits {
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub soft_deadline_ms: Option<u64>,
    #[serde(default)]
    pub max_concurrency: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCheckOutcome {
    pub results: Vec<SourceCheckResult>,
    pub snapshot: SourceCheckProgressSnapshot,
    #[serde(default)]
    pub resume: Option<SourceCheckResumeState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceCheckEvent {
    Progress {
        snapshot: SourceCheckProgressSnapshot,
    },
    Result {
        result: SourceCheckResult,
    },
    PhaseChanged {
        phase: SearchSessionPhase,
        resume: Option<SourceCheckResumeState>,
    },
    Final {
        outcome: SourceCheckOutcome,
    },
}
