//! 书源批量校验用例（`XY-PLAN-030` Phase 4）：对 App 层暴露可注入端口，不依赖源引擎实现 crate。

use std::sync::Arc;

use xy_reader_model::{
    BookSource, BookSourceCheckPort, ReadingError, SourceCheckEvent, SourceCheckOutcome,
    SourceCheckResumeState, SourceCheckSessionLimits, SourceRequestContext,
};

#[derive(Clone)]
pub struct CheckBookSources {
    port: Arc<dyn BookSourceCheckPort>,
}

impl CheckBookSources {
    pub fn new(port: Arc<dyn BookSourceCheckPort>) -> Self {
        Self { port }
    }

    pub fn check_session(
        &self,
        sources: &[BookSource],
        ctx: &SourceRequestContext,
        resume: Option<&SourceCheckResumeState>,
        limits: &SourceCheckSessionLimits,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> Result<SourceCheckOutcome, ReadingError> {
        self.port
            .check_sources_session(sources, ctx, resume, limits, on_event)
    }
}
