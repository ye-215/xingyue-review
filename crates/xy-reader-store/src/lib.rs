//! 存储层：承接原 `xy-reader-data` 的仓储编排与原 `xy-reader-platform` 的
//! SQLite、文件 blob、备份归档与诊断实现（`XY-PLAN-014` E6-M5-3）。
//!
//! 默认只依赖 `xy-reader-model` 与存储实现所需第三方库；`compat-ports` feature 仅用于
//! 过渡期承接原排版/本地 TXT 端口适配（M5-4 迁出）。

mod backup;
mod blob;
pub mod cache;
mod database;
mod diagnostics;
pub mod dictionary;
pub mod error;
pub mod explore;
pub mod library;
mod local_date;
pub mod reader;
pub mod search;
pub mod settings;
pub mod source;
pub mod subscription;

#[cfg(feature = "compat-ports")]
pub mod compat;

pub use backup::FileBackupArchive;
pub use blob::FileBlobStore;
pub use cache::DefaultCacheRepository;
pub use database::SqliteReaderStore;
pub use diagnostics::DiagnosticService;
pub use dictionary::{
    DefaultDictionaryRepository, DictionaryRuleExecutor, FixtureDictionaryExecutor,
};
pub use error::DataError;
pub use explore::{
    DefaultExploreRepository, ExploreCacheEntry, ExploreCacheStore, ExploreSourcePort,
    FixtureExploreSource, EXPLORE_CACHE_TTL_MS,
};
pub use library::{
    BookGroupStore, BookStore, BookmarkStore, ChapterStore, DefaultBookGroupRepository,
    DefaultBookRepository, DefaultBookmarkRepository, DefaultChapterRepository,
    DefaultLocalBookFileRepository, DefaultReadingProgressRepository, LocalBookStore,
    ReadingProgressStore,
};
pub use local_date::DefaultLocalDateProvider;
pub use reader::{
    chapter_cache_key, normalize_chapter_text, normalize_text, BackupArchive, BackupSnapshot,
    BackupStore, ChapterContentService, DefaultBackupRepository, DefaultContentCacheRepository,
    DefaultReaderSettingsRepository, DefaultReadingSessionRepository, ReplaceRuleTextFilter,
};
pub use reader::{
    BlobStore, CacheEntry, CacheStore, ChapterSourceAdapter, ReaderSettingsStore,
    ReadingSessionStore, RoutingChapterSourceAdapter,
};
pub use search::FixtureBookDiscovery;
pub use settings::{
    DefaultSettingsRepository, APPEARANCE_SETTINGS_KEY, READING_GOAL_KEY,
    STATS_LOCAL_DATE_OFFSET_MIN_KEY,
};
pub use source::{
    DefaultRuleRepository, DefaultSourceRepository, LegadoBookSourceImport, RuleStore, SourceStore,
};

pub use subscription::{
    DefaultSubscriptionRepository, FixtureArticleContent, FixtureFeedFetch, SubscriptionStore,
};

#[cfg(feature = "compat-ports")]
pub use compat::{
    EdgeInsets, FixedFontStackProvider, FontFace, FontSource, FontStack, FontStackProvider,
    LayoutOptions, LocalTxtFileSource, LocalTxtParser, PageRenderSnapshot, ParleyChapterAdapter,
    TextChapterLayout, SYSTEM_DEFAULT_FONT_ID,
};
