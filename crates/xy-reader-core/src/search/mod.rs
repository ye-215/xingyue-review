mod book_detail;
mod book_search_result;
mod source_failure;
mod source_request;

pub mod ports;
pub mod usecases;

pub use book_detail::{BookDetail, ChapterDraft};
pub use book_search_result::BookSearchResult;
pub use ports::BookDiscoveryPort;
pub use source_failure::{
    truncate_snippet, SearchBooksResult, SourceErrorKind, SourceFailure, MAX_SOURCE_SNIPPET_CHARS,
};
pub use source_request::{SourceCancel, SourceRequestContext};
pub use usecases::{
    AddBookByUrl, AddBookByUrlResult, LoadBookDetail, LoadBookDetailForBook, SearchBooks,
};
