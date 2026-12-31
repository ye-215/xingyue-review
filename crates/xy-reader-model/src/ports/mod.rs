//! 端口集中入口（`xy-reader-model::ports`）：重导出各能力端口 + JS 求值端口。

mod challenge;
mod js_bridge;
mod js_evaluator;
mod source_cache;
mod web_page;

pub use crate::cache::ports::CacheRepository;
pub use crate::dictionary::ports::DictionaryRepository;
pub use crate::explore::ports::ExploreRepository;
pub use crate::library::ports::BookGroupRepository;
pub use crate::library::ports::BookRepository;
pub use crate::library::ports::BookmarkRepository;
pub use crate::library::ports::ChapterRepository;
pub use crate::library::ports::LocalBookFileRepository;
pub use crate::library::ports::LocalTxtParserPort;
pub use crate::library::ports::ReadingProgressRepository;
pub use crate::reader::ports::BackupPort;
pub use crate::reader::ports::ChapterContentPort;
pub use crate::reader::ports::ChapterLayoutPort;
pub use crate::reader::ports::ChapterTextFilterPort;
pub use crate::reader::ports::ContentCacheRepository;
pub use crate::reader::ports::DiagnosticsPort;
pub use crate::reader::ports::ReaderSettingsRepository;
pub use crate::reader::ports::ReadingSessionRepository;
pub use crate::search::ports::BookDiscoveryPort;
pub use crate::settings::ports::SettingsRepository;
pub use crate::settings::ports::SystemThemeSource;
pub use crate::source::ports::BookSourceImportPort;
pub use crate::source::ports::BookSourceRepository;
pub use crate::source::ports::RuleRepository;
pub use crate::subscription::ports::ArticleContentPort;
pub use crate::subscription::ports::FeedFetchPort;
pub use crate::subscription::ports::SubscriptionRepository;
pub use challenge::{ChallengePage, ChallengePageSolver, ChallengeSolveError};
pub use js_bridge::{
    CookieStore, HttpFailure, HttpFailureKind, HttpFetcher, JsHttpRequest, JsHttpResponse,
    RuleBridge, RuleContentKind, RuleEvalRequest, RuleItem,
};
pub use js_evaluator::{BoxFuture, JsEvalRequest, JsEvalResponse, JsEvaluator, JsRequestClass};
pub use source_cache::{MemorySourceCache, SourceCache};
pub use web_page::{WebPageError, WebPageFetcher, WebPageRequest, WebPageResponse};
