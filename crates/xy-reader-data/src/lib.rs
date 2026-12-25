//! Data 层：把 Core 端口落到数据源抽象上。
//!
//! 这里不出现 SQLite 或具体文件系统调用；这些由 Platform 层实现各业务域的 Store /
//! `BlobStore` / `ChapterSourceAdapter` 后注入。

pub mod cache;
pub mod dictionary;
pub mod error;
pub mod explore;
pub mod library;
pub mod reader;
pub mod search;
pub mod settings;
pub mod source;
pub mod subscription;

pub use cache::DefaultCacheRepository;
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
