//! 书源校验端口（`XY-PLAN-030` Phase 4）：同步桥会话入口，具体调度在实现 crate。

use crate::search::{
    SourceCheckEvent, SourceCheckOutcome, SourceCheckResumeState, SourceCheckSessionLimits,
    SourceRequestContext,
};
use crate::source::BookSource;
use crate::ReadingError;

pub trait BookSourceCheckPort: Send + Sync {
    /// 运行到完成、软截止暂停或父取消停止；每源完成经 `on_event` 立即上报。
    fn check_sources_session(
        &self,
        sources: &[BookSource],
        ctx: &SourceRequestContext,
        resume: Option<&SourceCheckResumeState>,
        limits: &SourceCheckSessionLimits,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> Result<SourceCheckOutcome, ReadingError>;
}
