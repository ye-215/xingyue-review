mod book_detail;
mod book_search_result;
mod session;
mod source_check;
mod source_failure;
mod source_request;

pub mod ports;

pub use book_detail::{BookDetail, ChapterDraft};
pub use book_search_result::BookSearchResult;
pub use ports::{BookDiscoveryPort, BookSourceCheckPort};
pub use session::{
    SearchEvent, SearchProgressSnapshot, SearchResumeState, SearchRound, SearchSessionLimits,
    SearchSessionOutcome, SearchSessionPhase, SearchTimeoutStage,
};
pub use source_check::{
    SourceCheckEvent, SourceCheckOutcome, SourceCheckProgressSnapshot, SourceCheckResult,
    SourceCheckResumeState, SourceCheckSessionLimits, SourceCheckStage, SourceCheckStageResult,
    SourceCheckStatus,
};
pub use source_failure::{
    truncate_snippet, SearchBooksResult, SearchProgressBatch, SourceErrorKind, SourceFailure,
    MAX_SOURCE_SNIPPET_CHARS,
};
pub use source_request::{CancelListenerHandle, SourceCancel, SourceRequestContext};
