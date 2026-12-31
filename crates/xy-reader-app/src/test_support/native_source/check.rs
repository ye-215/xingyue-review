//! 测试用 Native 书源校验端口：复用 `SyncSource` 与既有 runtime。

use std::sync::Arc;

use xy_reader_model::{
    BookSource, BookSourceCheckPort, ReadingError, SourceCheckEvent, SourceCheckOutcome,
    SourceCheckResumeState, SourceCheckSessionLimits, SourceRequestContext,
};
use xy_reader_source::SyncSource;

pub struct NativeSourceCheck {
    sync: Arc<SyncSource>,
}

impl NativeSourceCheck {
    pub fn new(sync: Arc<SyncSource>) -> Self {
        Self { sync }
    }
}

impl BookSourceCheckPort for NativeSourceCheck {
    fn check_sources_session(
        &self,
        sources: &[BookSource],
        ctx: &SourceRequestContext,
        resume: Option<&SourceCheckResumeState>,
        limits: &SourceCheckSessionLimits,
        on_event: &(dyn Fn(SourceCheckEvent) + Send + Sync),
    ) -> Result<SourceCheckOutcome, ReadingError> {
        Ok(self
            .sync
            .check_sources_session(sources, ctx, resume, limits, on_event))
    }
}
