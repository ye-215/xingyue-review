//! 星阅内核（Core）：纯业务模型、端口（trait）与用例。
//!
//! 本 crate 不依赖 SQLite、Slint 或具体网络实现；下游通过业务域 re-export 使用公开类型。

pub mod cache;
pub mod dictionary;
mod error;
pub mod explore;
pub mod library;
pub mod reader;
pub mod search;
pub mod settings;
pub mod shared;
pub mod source;
pub mod subscription;
pub mod time;

pub use cache::{
    CacheClearResult, CacheKind, CacheKindSummary, CacheOverview, CacheRepository, ClearCache,
    LoadCacheOverview,
};
pub use dictionary::{
    DictionaryLookupResult, DictionaryMatch, DictionaryQuery, DictionaryRepository,
    DictionaryRuleFailure, LookupDictionary,
};
pub use error::ReadingError;
pub use explore::{
    ExploreBook, ExploreBookPage, ExploreCategory, ExploreEntry, ExploreRepository,
    ExploreSourceEdit, LoadExploreBooks, LoadExploreCategories, LoadExploreEntries,
    SetExploreSourcePinned, UpdateExploreSource, SOURCE_PIN_BASE,
};
pub use library::{
    parse_local_txt_chapter_url, validate_book_group_name, AddBookResult, AddBookToShelf,
    AddBookmarkCommand, BatchDeleteBooks, Book, BookGroup, BookGroupRepository, BookGroupSummary,
    BookRepository, BookSummary, Bookmark, BookmarkRepository, BookmarkToggleOutcome, Chapter,
    ChapterContent, ChapterRepository, CreateBookGroup, DeleteBookGroup, DeleteShelfBook,
    FindBookSourceCandidates, FindBookmarkAt, ImportLocalTxtBook, ImportLocalTxtResult,
    ListBookGroupSummaries, ListBookGroups, ListBookmarks, LoadBookGroupBooks, LoadBookshelf,
    LoadShelfBookInfo, LocalBookFile, LocalBookFileRepository, LocalTxtChapterDraft,
    LocalTxtParserPort, MoveBooksToGroup, ParsedLocalTxt, ReadingAnchor, ReadingProgress,
    ReadingProgressRepository, RemoveBookmark, RenameBookGroup, ReorderBookGroups,
    ReorderShelfBooks, SaveProgressCommand, SaveProgressOutcome, SetBookPinned, ShelfBookInfo,
    SourceSwitchCandidate, SwitchBookSource, SwitchBookSourceResult, ToggleBookmark, UpdateCatalog,
    UpdateCatalogResult, BOOK_PIN_BASE, LOCAL_TXT_BOOK_TYPE, LOCAL_TXT_SOURCE_KEY,
    LOCAL_TXT_SOURCE_NAME, MAX_BOOK_GROUP_NAME_CHARS, RESERVED_BOOK_GROUP_NAMES,
};
pub use reader::{
    clamp_offset, resolve_reading_anchor, BackupInfo, BackupManifest, BackupPort,
    BackupRestoreOutcome, ChapterContentPort, ChapterLayout, ChapterLayoutPort,
    ChapterTextFilterPort, ClearChapterCache, ContentCacheRepository, CreateBackup,
    DailyReadingTotals, DiagnosticReport, DiagnosticSnapshot, DiagnosticsPort,
    ExportDiagnosticReport, FilteredChapterText, LatestBackup, LayoutSpec, LoadChapter,
    LoadChapterResult, LoadReaderSettings, LoadReadingHome, PageSpan, PageTurnMode, ReaderSettings,
    ReaderSettingsRepository, ReadingBookTotal, ReadingHomeView, ReadingSession,
    ReadingSessionRepository, ReadingStart, ReadingStatsOverview, ReadingTheme, RecentReadingItem,
    RecordReadingSession, RestoreBackup, ResumeReading, SaveReaderSettings, SaveReadingProgress,
    BACKUP_FORMAT_VERSION, DEFAULT_FIRST_LINE_INDENT_EM, FONT_FAMILY_DEFAULT, FONT_FAMILY_SERIF,
    HOME_RECENT_LIMIT, MAX_FIRST_LINE_INDENT_EM, MAX_FONT_SIZE_PX, MAX_PARAGRAPH_SPACING_EM,
    MIN_FIRST_LINE_INDENT_EM, MIN_FONT_SIZE_PX, MIN_PARAGRAPH_SPACING_EM,
};
pub use search::{
    truncate_snippet, AddBookByUrl, AddBookByUrlResult, BookDetail, BookDiscoveryPort,
    BookSearchResult, ChapterDraft, LoadBookDetail, LoadBookDetailForBook, SearchBooks,
    SearchBooksResult, SourceCancel, SourceErrorKind, SourceFailure, SourceRequestContext,
    MAX_SOURCE_SNIPPET_CHARS,
};
pub use settings::{
    resolve_dark_mode, AppearanceSettings, FontScale, GoalProgress, LoadAppearanceSettings,
    LoadReadingGoal, ReadingGoal, SaveAppearanceSettings, SaveReadingGoal, SettingsRepository,
    ShelfDensity, SystemTheme, SystemThemeSource, ThemeMode, APPEARANCE_SETTINGS_VERSION,
    FONT_SCALE_LARGE, FONT_SCALE_NORMAL, FONT_SCALE_SMALL, MAX_DAILY_MINUTES, MAX_DAILY_WORDS,
    MIN_DAILY_MINUTES, MIN_DAILY_WORDS, READING_GOAL_VERSION,
};
pub use shared::{new_entity_id, BookId, ChapterId, Clock};
pub use source::{
    parse_rule_sort_order, parse_rule_timeout_ms, BookSource, BookSourceDraft, BookSourceEdit,
    BookSourceImportBatch, BookSourceImportIssue, BookSourceImportPort, BookSourceImportSummary,
    BookSourceListItem, BookSourceRepository, BookSourceType, BookSourceWriteOutcome, DeleteRule,
    DictRule, DictRuleInput, ImportBookSources, ListBookSources, ListRules, ReplaceRule,
    ReplaceRuleInput, Rule, RuleKind, RuleRepository, RuleSaveRequest, SaveRule, SetRuleEnabled,
    TxtTocRule, TxtTocRuleInput, UpdateBookSource,
};
pub use subscription::{
    AddSubscriptionSource, ArticleContentPort, ArticleReadingView, FeedArticleDraft, FeedFetchPort,
    ListSubscriptionArticles, ListSubscriptionSources, LoadSubscriptionArticle,
    RefreshSubscription, SaveArticleProgress, SaveArticleProgressCommand, SubscriptionArticle,
    SubscriptionKind, SubscriptionRefreshOutcome, SubscriptionRepository, SubscriptionSource,
    SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};
pub use time::{FixedOffsetLocalDateProvider, LocalDateProvider};
