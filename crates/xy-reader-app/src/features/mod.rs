//! Feature 层：把 Core 用例组织成可被 UI/宿主驱动的状态机。
//!
//! 本层不依赖 SQLite、文件系统或 Slint；宿主只需注入 Core 用例。
//! Feature 之间禁止直接互相引用，状态命名统一为 `XxxState`。

mod book_detail;
mod book_switch;
mod bookmark;
mod bookshelf;
mod dictionary;
mod explore;
mod home;
mod import_book;
mod reader;
mod rule;
mod search;
mod settings;
mod source;
mod subscription;

pub use book_detail::{
    BookDetailActionState, BookDetailFeature, BookDetailState, DetailCatalogTask, DetailLoadTask,
};
pub use book_switch::{
    BookSwitchCandidatesTask, BookSwitchConfirmTask, BookSwitchEnrichTask, BookSwitchEvent,
    BookSwitchFeature, BookSwitchProgress, BookSwitchRunLimits, BookSwitchSearchTask,
    BookSwitchSession, BookSwitchState, BookSwitchVerifyTask, SwitchCandidateEnrichment,
};
pub use bookmark::{BookmarkFeature, BookmarkState};
pub use bookshelf::{BookshelfFeature, BookshelfState, BookshelfUiSnapshot, ShelfGroupFilter};
pub use dictionary::{DictionaryFeature, DictionaryLookupTask, DictionaryState, DictionaryStatus};
pub use explore::{ExploreBooksState, ExploreFeature, ExploreState, ExploreStatus};
pub use home::{
    HomeFeature, HomeRecommendationTask, HomeRefreshContext, HomeSourceOption, HomeState,
};
pub use import_book::{BookImportFeature, BookImportState};
pub use reader::{
    ReaderChapterOutcome, ReaderChapterTask, ReaderFeature, ReaderOpenAction, ReaderPrelayoutTask,
    ReaderState, ReaderStatus,
};
pub use rule::{RuleFeature, RuleState};
pub use search::{BookSearchFeature, SearchSession, SearchSessionTask, SearchState, SearchTask};
pub use settings::{
    AppearanceFeature, AppearanceState, AppearanceStatus, CacheSettingsFeature, CacheStatus,
    MaintenanceEntry, MaintenanceFeature, MaintenanceState, NetworkSettingsFeature,
    NetworkSettingsState, NetworkSettingsStatus, ReaderSettingsFeature,
};
pub use source::{
    BookSourceFeature, BookSourceState, BookSourceStatus, BookSourceUiItem, SourceCheckFeature,
    SourceCheckLimits, SourceCheckState, SourceCheckTask,
};
pub use subscription::{
    SubscriptionArticlesState, SubscriptionFeature, SubscriptionOpenTask, SubscriptionReaderState,
    SubscriptionRefreshTask, SubscriptionSourcesState,
};
