//! 星阅应用层（`xy-reader-app`，XY-PLAN-014 M5-2）：合并原 `xy-reader-core` 用例、
//! `xy-reader-feature` 状态机与 `xy-reader-host` 应用门面/路由器。
//!
//! 默认正常依赖只允许 `xy-reader-model`；具体存储、平台、新引擎适配器由壳层/平台组合根注入。
//! `test-support` feature 仅用于端到端测试与过渡装配，不属于默认依赖面。

pub mod cache;
pub mod dictionary;
pub mod explore;
pub mod library;
pub mod reader;
pub mod search;
pub mod settings;
pub mod shared;
pub mod source;
pub mod subscription;
pub mod time;

mod assemble;
mod chapter_router;
mod composite_discovery;
mod error;
mod features;
mod feed_router;
mod host;
mod host_cache;

#[cfg(feature = "test-support")]
pub mod test_support;

#[cfg(feature = "test-support")]
pub use test_support::engine_adapters;

pub use assemble::ReaderAppParts;
pub use chapter_router::HostChapterSourceRouter;
pub use error::HostError;
pub use features::{
    AppearanceFeature, AppearanceState, AppearanceStatus, BookDetailActionState, BookDetailFeature,
    BookDetailState, BookImportFeature, BookImportState, BookSearchFeature, BookSourceFeature,
    BookSourceState, BookSourceStatus, BookSourceUiItem, BookSwitchCandidatesTask,
    BookSwitchConfirmTask, BookSwitchEnrichTask, BookSwitchEvent, BookSwitchFeature,
    BookSwitchProgress, BookSwitchRunLimits, BookSwitchSearchTask, BookSwitchSession,
    BookSwitchState, BookSwitchVerifyTask, BookmarkFeature, BookmarkState, BookshelfFeature,
    BookshelfState, BookshelfUiSnapshot, CacheSettingsFeature, CacheStatus, DetailCatalogTask,
    DetailLoadTask, DictionaryFeature, DictionaryLookupTask, DictionaryState, DictionaryStatus,
    ExploreBooksState, ExploreFeature, ExploreState, ExploreStatus, HomeFeature,
    HomeRecommendationTask, HomeRefreshContext, HomeSourceOption, HomeState, MaintenanceEntry,
    MaintenanceFeature, MaintenanceState, NetworkSettingsFeature, NetworkSettingsState,
    NetworkSettingsStatus, ReaderChapterOutcome, ReaderChapterTask, ReaderFeature,
    ReaderOpenAction, ReaderPrelayoutTask, ReaderSettingsFeature, ReaderState, ReaderStatus,
    RuleFeature, RuleState, SearchSession, SearchSessionTask, SearchState, SearchTask,
    ShelfGroupFilter, SourceCheckFeature, SourceCheckLimits, SourceCheckState, SourceCheckTask,
    SubscriptionArticlesState, SubscriptionFeature, SubscriptionOpenTask, SubscriptionReaderState,
    SubscriptionRefreshTask, SubscriptionSourcesState, SwitchCandidateEnrichment,
};
pub use host::{HostFixtureOptions, ReaderSliceHost, SummaryMaintenance};
pub use host_cache::ChapterCacheRangePreview;

pub use xy_reader_model::{
    select_cache_chapters, CacheConnectivityPort, CacheJobPriority, CacheRangeMode,
    CacheTaskSnapshot, CacheTaskState, ChapterImageRef, ChapterSourceAdapter, DataError,
    DecodedImage, FetchedChapterContent, ImageAssetError, ImageAssetPort, ImageAssetRequest,
    ReadingError, UnknownConnectivity,
};
pub use xy_reader_model::{
    BookSourceCheckPort, SourceCheckEvent, SourceCheckOutcome, SourceCheckProgressSnapshot,
    SourceCheckResult, SourceCheckResumeState, SourceCheckSessionLimits, SourceCheckStage,
    SourceCheckStatus,
};

pub use cache::{
    CacheClearResult, CacheKind, CacheKindSummary, CacheOverview, CacheRepository,
    ChapterCacheExists, ChapterCacheOptions, ChapterCacheService, ClearCache, LoadCacheOverview,
};
pub use dictionary::{
    DictionaryLookupResult, DictionaryMatch, DictionaryQuery, DictionaryRepository,
    DictionaryRuleFailure, LookupDictionary,
};
pub use explore::{
    ExploreBook, ExploreBookPage, ExploreCategory, ExploreEntry, ExploreRepository,
    ExploreSourceEdit, LoadExploreBooks, LoadExploreCategories, LoadExploreEntries,
    SetExploreSourcePinned, UpdateExploreSource, SOURCE_PIN_BASE,
};
pub use library::{
    parse_local_txt_chapter_url, validate_book_group_name, verify_source_with_check, AddBookResult,
    AddBookToShelf, AddBookmarkCommand, BatchDeleteBooks, Book, BookGroup, BookGroupRepository,
    BookGroupSummary, BookRepository, BookSummary, Bookmark, BookmarkRepository,
    BookmarkToggleOutcome, Chapter, ChapterContent, ChapterRepository, CheckBookSources,
    CreateBookGroup, DeleteBookGroup, DeleteShelfBook, FindBookSourceCandidates, FindBookmarkAt,
    ImportLocalTxtBook, ImportLocalTxtResult, ListBookGroupSummaries, ListBookGroups,
    ListBookmarks, LoadBookGroupBooks, LoadBookshelf, LoadShelfBookInfo, LocalBookFile,
    LocalBookFileRepository, LocalTxtChapterDraft, LocalTxtParserPort, MoveBooksToGroup,
    ParsedLocalTxt, ReadingAnchor, ReadingProgress, ReadingProgressRepository, RemoveBookmark,
    RenameBookGroup, ReorderBookGroups, ReorderShelfBooks, SaveProgressCommand,
    SaveProgressOutcome, SetBookPinned, ShelfBookInfo, SourceSwitchCandidate, SwitchBookSource,
    SwitchBookSourceResult, ToggleBookmark, UpdateCatalog, UpdateCatalogResult,
    VerifiedSourceCandidate, VerifyBookSourceCandidate, BOOK_PIN_BASE, DEFAULT_SWITCH_OPTIONS,
    LOCAL_TXT_BOOK_TYPE, LOCAL_TXT_SOURCE_KEY, LOCAL_TXT_SOURCE_NAME, MAX_BOOK_GROUP_NAME_CHARS,
    RESERVED_BOOK_GROUP_NAMES, SUPPORTED_SWITCH_OPTIONS, SWITCH_OPTION_AUTHOR,
    SWITCH_OPTION_DELETE_CACHE, SWITCH_OPTION_GROUP_ORDER, SWITCH_OPTION_PROGRESS,
};
pub use reader::{
    clamp_offset, normalize_font_family_id, resolve_reading_anchor, BackupInfo, BackupManifest,
    BackupPort, BackupRestoreOutcome, ChapterContentPort, ChapterLayout, ChapterLayoutPort,
    ChapterTextFilterPort, ClearChapterCache, ContentCacheRepository, CreateBackup,
    DailyReadingTotals, DiagnosticReport, DiagnosticSnapshot, DiagnosticsPort,
    ExportDiagnosticReport, FilteredChapterText, LatestBackup, LayoutSpec, LoadChapter,
    LoadChapterResult, LoadReaderSettings, LoadReadingHome, PageSpan, PageTurnMode, ReaderSettings,
    ReaderSettingsRepository, ReaderViewMode, ReadingBookTotal, ReadingHomeView, ReadingSession,
    ReadingSessionRepository, ReadingStart, ReadingStatsOverview, ReadingTheme, RecentReadingItem,
    RecordReadingSession, RestoreBackup, ResumeReading, SaveReaderSettings, SaveReadingProgress,
    ScriptMode, BACKUP_FORMAT_VERSION, DEFAULT_FIRST_LINE_INDENT_EM, DEFAULT_FONT_SIZE_PX,
    DEFAULT_HEADING_GAP_EM, DEFAULT_LETTER_SPACING_EM, DEFAULT_LINE_HEIGHT,
    DEFAULT_PARAGRAPH_SPACING_EM, FONT_FAMILY_DEFAULT, FONT_FAMILY_LXGW_WENKAI_GB,
    FONT_FAMILY_LXGW_WENKAI_GB_SCREEN, FONT_FAMILY_SERIF, FONT_FAMILY_SOURCE_HAN_SERIF_CN,
    FONT_FAMILY_SYSTEM_DEFAULT, HOME_RECENT_LIMIT, LEGACY_FONT_FAMILY_DEFAULT,
    LEGACY_FONT_FAMILY_SERIF, MAX_FIRST_LINE_INDENT_EM, MAX_FONT_SIZE_PX, MAX_HEADING_GAP_EM,
    MAX_LETTER_SPACING_EM, MAX_LINE_HEIGHT, MAX_PARAGRAPH_SPACING_EM, MIN_FIRST_LINE_INDENT_EM,
    MIN_FONT_SIZE_PX, MIN_HEADING_GAP_EM, MIN_LETTER_SPACING_EM, MIN_LINE_HEIGHT,
    MIN_PARAGRAPH_SPACING_EM,
};
pub use search::{
    truncate_snippet, AddBookByUrl, AddBookByUrlResult, BookDetail, BookDiscoveryPort,
    BookSearchResult, ChapterDraft, LoadBookDetail, LoadBookDetailForBook, SearchBooks,
    SearchBooksResult, SearchEvent, SearchProgressBatch, SearchProgressSnapshot, SearchResumeState,
    SearchRound, SearchSessionLimits, SearchSessionOutcome, SearchSessionPhase, SourceCancel,
    SourceErrorKind, SourceFailure, SourceRequestContext, MAX_SOURCE_SNIPPET_CHARS,
};
pub use settings::{
    resolve_dark_mode, AppearanceSettings, CacheSettings, FontScale, GoalProgress,
    LoadAppearanceSettings, LoadCacheSettings, LoadNetworkSettings, LoadReadingGoal,
    NetworkSettings, ProxyMode, ReadingGoal, SaveAppearanceSettings, SaveCacheSettings,
    SaveNetworkSettings, SaveReadingGoal, SettingsRepository, ShelfDensity, SystemTheme,
    SystemThemeSource, ThemeMode, APPEARANCE_SETTINGS_VERSION, CACHE_SETTINGS_VERSION,
    DEFAULT_CACHE_QUOTA_MIB, DEFAULT_CACHE_THRESHOLD_PERCENT, DEFAULT_PREFETCH_NEXT,
    DEFAULT_PREFETCH_PREV, FONT_SCALE_LARGE, FONT_SCALE_NORMAL, FONT_SCALE_SMALL,
    MAX_CACHE_QUOTA_MIB, MAX_CACHE_THRESHOLD_PERCENT, MAX_DAILY_MINUTES, MAX_DAILY_WORDS,
    MAX_PREFETCH_CHAPTERS, MIN_CACHE_QUOTA_MIB, MIN_CACHE_THRESHOLD_PERCENT, MIN_DAILY_MINUTES,
    MIN_DAILY_WORDS, NETWORK_SETTINGS_VERSION, READING_GOAL_VERSION,
};
pub use shared::{new_entity_id, safe_error_text, BookId, ChapterId, Clock};
pub use source::{
    parse_rule_sort_order, parse_rule_timeout_ms, BookSource, BookSourceDraft, BookSourceEdit,
    BookSourceImportBatch, BookSourceImportIssue, BookSourceImportPort, BookSourceImportSummary,
    BookSourceListItem, BookSourceRepository, BookSourceRuleEdit, BookSourceType,
    BookSourceWriteOutcome, DeleteRule, DictRule, DictRuleInput, ImportBookSources,
    ListBookSources, ListRules, ReplaceRule, ReplaceRuleInput, Rule, RuleKind, RuleRepository,
    RuleSaveRequest, SaveRule, SetRuleEnabled, TxtTocRule, TxtTocRuleInput, UpdateBookSource,
};
pub use subscription::{
    AddSubscriptionSource, ArticleContent, ArticleContentPort, ArticleImageRef, ArticleReadingView,
    CompositeArticleContent, FeedArticleDraft, FeedFetchPort, FetchedFeed,
    ListSubscriptionArticles, ListSubscriptionSources, LoadSubscriptionArticle,
    RefreshSubscription, SaveArticleProgress, SaveArticleProgressCommand, SubscriptionArticle,
    SubscriptionKind, SubscriptionRefreshOutcome, SubscriptionRepository, SubscriptionSource,
    SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};
pub use time::{FixedOffsetLocalDateProvider, LocalDateProvider};
