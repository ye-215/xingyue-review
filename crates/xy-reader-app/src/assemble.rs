//! 应用层装配：只在端口集合上组装 Feature 状态机与路由器（XY-PLAN-014 M5-2）。

use std::sync::Arc;

use xy_reader_model::{
    ArticleContentPort, BackupPort, BookDiscoveryPort, BookGroupRepository, BookRepository,
    BookSourceCheckPort, BookSourceImportPort, BookSourceRepository, BookmarkRepository,
    CacheRepository, ChapterContentPort, ChapterLayoutPort, ChapterRepository,
    ChapterTextFilterPort, Clock, ContentCacheRepository, DiagnosticsPort, DictionaryRepository,
    ExploreRepository, FeedFetchPort, LocalDateProvider, LocalTxtParserPort,
    ReaderSettingsRepository, ReadingProgressRepository, ReadingSessionRepository, RuleRepository,
    SettingsRepository, SubscriptionRepository, SystemThemeSource, UnknownConnectivity,
};

use crate::composite_discovery::CompositeBookDiscovery;
use crate::feed_router::CompositeFeedFetch;
use crate::{
    AddBookByUrl, AddBookToShelf, AddSubscriptionSource, AppearanceFeature, BatchDeleteBooks,
    BookDetailFeature, BookImportFeature, BookSearchFeature, BookSourceFeature, BookSwitchFeature,
    BookmarkFeature, BookshelfFeature, CacheSettingsFeature, ChapterCacheExists, CheckBookSources,
    ClearCache, CreateBackup, CreateBookGroup, DeleteBookGroup, DeleteRule, DeleteShelfBook,
    DictionaryFeature, ExploreFeature, ExportDiagnosticReport, FindBookSourceCandidates,
    FindBookmarkAt, HomeFeature, HostFixtureOptions, ImportBookSources, ImportLocalTxtBook,
    LatestBackup, ListBookGroupSummaries, ListBookGroups, ListBookSources, ListBookmarks,
    ListRules, ListSubscriptionArticles, ListSubscriptionSources, LoadAppearanceSettings,
    LoadBookDetail, LoadBookDetailForBook, LoadBookGroupBooks, LoadBookshelf, LoadCacheOverview,
    LoadCacheSettings, LoadChapter, LoadExploreBooks, LoadExploreCategories, LoadExploreEntries,
    LoadNetworkSettings, LoadReaderSettings, LoadReadingHome, LoadShelfBookInfo,
    LoadSubscriptionArticle, LookupDictionary, MaintenanceFeature, MoveBooksToGroup,
    NetworkSettingsFeature, ReaderFeature, ReaderSettingsFeature, ReaderSliceHost,
    RecordReadingSession, RefreshSubscription, RemoveBookmark, RenameBookGroup, ReorderBookGroups,
    ReorderShelfBooks, RestoreBackup, ResumeReading, RuleFeature, SaveAppearanceSettings,
    SaveArticleProgress, SaveCacheSettings, SaveNetworkSettings, SaveReaderSettings,
    SaveReadingGoal, SaveReadingProgress, SaveRule, SearchBooks, SetBookPinned,
    SetExploreSourcePinned, SetRuleEnabled, SourceCheckFeature, SubscriptionFeature,
    SwitchBookSource, ToggleBookmark, UpdateBookSource, UpdateCatalog, UpdateExploreSource,
    VerifyBookSourceCandidate,
};

/// 组合根注入应用层的全部端口（实现 crate 由壳层/平台装配，应用层不感知其类型）。
pub struct ReaderAppParts {
    pub clock: Arc<dyn Clock>,
    pub local_date: Arc<dyn LocalDateProvider>,
    pub books: Arc<dyn BookRepository>,
    pub chapters: Arc<dyn ChapterRepository>,
    pub progress: Arc<dyn ReadingProgressRepository>,
    pub groups: Arc<dyn BookGroupRepository>,
    pub bookmarks: Arc<dyn BookmarkRepository>,
    pub sessions: Arc<dyn ReadingSessionRepository>,
    pub sources: Arc<dyn BookSourceRepository>,
    pub source_import: Arc<dyn BookSourceImportPort>,
    pub source_check: Arc<dyn BookSourceCheckPort>,
    pub rules: Arc<dyn RuleRepository>,
    pub explore: Arc<dyn ExploreRepository>,
    pub subscriptions: Arc<dyn SubscriptionRepository>,
    pub reader_settings: Arc<dyn ReaderSettingsRepository>,
    pub app_settings: Arc<dyn SettingsRepository>,
    pub system_theme: Arc<dyn SystemThemeSource>,
    pub cache: Arc<dyn CacheRepository>,
    pub content_cache: Arc<dyn ContentCacheRepository>,
    pub backup: Arc<dyn BackupPort>,
    pub diagnostics: Arc<dyn DiagnosticsPort>,
    pub dictionary: Arc<dyn DictionaryRepository>,
    pub local_parser: Arc<dyn LocalTxtParserPort>,
    pub content: Arc<dyn ChapterContentPort>,
    pub layout: Arc<dyn ChapterLayoutPort>,
    pub text_filter: Arc<dyn ChapterTextFilterPort>,
    pub real_discovery: Arc<dyn BookDiscoveryPort>,
    pub fixture_discovery: Arc<dyn BookDiscoveryPort>,
    pub real_feed: Arc<dyn FeedFetchPort>,
    pub fixture_feed: Arc<dyn FeedFetchPort>,
    pub article_content: Arc<dyn ArticleContentPort>,
    pub summary: Arc<dyn crate::SummaryMaintenance>,
    pub device_id: String,
    pub fixture_options: HostFixtureOptions,
}

pub(crate) fn assemble(parts: ReaderAppParts) -> ReaderSliceHost {
    let discovery: Arc<dyn BookDiscoveryPort> = Arc::new(CompositeBookDiscovery::new(
        parts.sources.clone(),
        parts.real_discovery.clone(),
        parts.fixture_discovery.clone(),
    ));
    let feed: Arc<dyn FeedFetchPort> = Arc::new(CompositeFeedFetch::new(
        parts.real_feed.clone(),
        parts.fixture_feed.clone(),
    ));
    build_host(parts, discovery, feed)
}

fn build_host(
    p: ReaderAppParts,
    discovery: Arc<dyn BookDiscoveryPort>,
    feed: Arc<dyn FeedFetchPort>,
) -> ReaderSliceHost {
    let bookmarks = BookmarkFeature::new(
        ToggleBookmark::new(p.bookmarks.clone()),
        RemoveBookmark::new(p.bookmarks.clone()),
        ListBookmarks::new(p.bookmarks.clone()),
        FindBookmarkAt::new(p.bookmarks.clone()),
    );
    let reader_session_recorder = RecordReadingSession::new(p.sessions.clone());
    let home_books = p.books.clone();
    let home_progress = p.progress.clone();
    let load_bookshelf = LoadBookshelf::new(p.books.clone());
    let resume = ResumeReading::new(p.books.clone(), p.chapters.clone(), p.progress.clone());
    let progress_port: Arc<dyn ReadingProgressRepository> = p.progress.clone();
    let progress_for_import = p.progress.clone();
    let book_switch = BookSwitchFeature::new(
        FindBookSourceCandidates::new(p.books.clone(), discovery.clone()),
        SwitchBookSource::new(
            p.books.clone(),
            progress_port,
            p.bookmarks.clone(),
            p.cache.clone(),
            discovery.clone(),
        ),
        VerifyBookSourceCandidate::new(discovery.clone()),
        SearchBooks::new(discovery.clone()),
        discovery.clone(),
        p.books.clone(),
    );
    let cache_service = Arc::new(crate::cache::ChapterCacheService::new(
        p.content.clone(),
        p.books.clone(),
        p.chapters.clone(),
        p.app_settings.clone(),
        Arc::new(UnknownConnectivity),
    ));
    let load_chapter =
        LoadChapter::new(p.content, p.layout.clone()).with_text_filter(p.text_filter);
    let save_progress = SaveReadingProgress::new(p.progress.clone());

    let bookshelf = BookshelfFeature::new(
        load_bookshelf,
        ListBookGroups::new(p.groups.clone()),
        ListBookGroupSummaries::new(p.groups.clone()),
        LoadBookGroupBooks::new(p.groups.clone()),
        SetBookPinned::new(p.books.clone()),
        DeleteShelfBook::new(p.books.clone(), p.cache.clone()),
        CreateBookGroup::new(p.groups.clone()),
        RenameBookGroup::new(p.groups.clone()),
        ReorderBookGroups::new(p.groups.clone()),
        DeleteBookGroup::new(p.groups.clone()),
        MoveBooksToGroup::new(p.groups.clone()),
        BatchDeleteBooks::new(p.books.clone(), p.cache.clone()),
        ReorderShelfBooks::new(p.books.clone()),
        LoadShelfBookInfo::new(p.books.clone(), p.chapters.clone(), p.progress.clone()),
    );
    let mut settings = ReaderSettingsFeature::new(
        LoadReaderSettings::new(p.reader_settings.clone()),
        SaveReaderSettings::new(p.reader_settings),
    );
    let mut appearance = AppearanceFeature::new(
        LoadAppearanceSettings::new(p.app_settings.clone()),
        SaveAppearanceSettings::new(p.app_settings.clone()),
        p.system_theme,
    );
    if appearance.load().is_err() {
        // 加载失败时保留内置默认与可读错误；不把默认写回存储，避免覆盖损坏/非法原值。
    }
    let mut network = NetworkSettingsFeature::new(
        LoadNetworkSettings::new(p.app_settings.clone()),
        SaveNetworkSettings::new(p.app_settings.clone()),
    );
    if network.load().is_err() {
        // 网络设置损坏时保留默认 System 并展示错误，不静默写回覆盖原值。
    }
    let mut cache_settings = CacheSettingsFeature::new(
        LoadCacheSettings::new(p.app_settings.clone()),
        SaveCacheSettings::new(p.app_settings.clone()),
    );
    if cache_settings.load().is_err() {
        // 损坏设置保留默认并展示错误，不写回覆盖原值。
    }
    let chapter_cache_exists = ChapterCacheExists::new(p.cache.clone(), p.chapters.clone());
    let mut maintenance = MaintenanceFeature::new(
        LoadCacheOverview::new(p.cache.clone()),
        ClearCache::new(p.cache.clone()),
        CreateBackup::new(p.backup.clone()),
        RestoreBackup::new(p.backup.clone()),
        LatestBackup::new(p.backup.clone()),
        ExportDiagnosticReport::new(p.diagnostics, p.backup),
    );
    maintenance.load();
    let initial_settings = settings.load().unwrap_or_default();
    let mut reader = ReaderFeature::new(
        resume,
        load_chapter,
        save_progress,
        p.content_cache,
        p.device_id.clone(),
    )
    .with_session_recorder(reader_session_recorder)
    .with_cache_scheduler(cache_service.clone());
    reader.apply_settings(initial_settings);
    let home = HomeFeature::new(
        LoadReadingHome::new(
            p.sessions,
            home_books,
            home_progress,
            p.clock.clone(),
            p.local_date.clone(),
            p.app_settings.clone(),
        ),
        SearchBooks::new(discovery.clone()),
        SaveReadingGoal::new(p.app_settings.clone()),
        p.device_id,
    );
    let sources = BookSourceFeature::new(
        ListBookSources::new(p.sources.clone()),
        ImportBookSources::new(p.source_import, p.sources.clone()),
        UpdateBookSource::new(p.sources.clone()),
    );
    let source_check = SourceCheckFeature::new(CheckBookSources::new(p.source_check));
    let explore = ExploreFeature::new(
        p.explore.clone(),
        LoadExploreEntries::new(p.explore.clone()),
        LoadExploreCategories::new(p.explore.clone()),
        LoadExploreBooks::new(p.explore.clone()),
        SetExploreSourcePinned::new(p.sources.clone()),
        UpdateExploreSource::new(p.sources),
    );
    let dictionary = DictionaryFeature::new(LookupDictionary::new(p.dictionary));
    let rules = RuleFeature::new(
        ListRules::new(p.rules.clone()),
        SaveRule::new(p.rules.clone()),
        DeleteRule::new(p.rules.clone()),
        SetRuleEnabled::new(p.rules.clone()),
    );
    let search = BookSearchFeature::new(SearchBooks::new(discovery.clone()));
    let detail = BookDetailFeature::new(
        LoadBookDetail::new(discovery.clone()),
        LoadBookDetailForBook::new(p.books.clone(), p.chapters.clone()),
        AddBookToShelf::new(
            p.books.clone(),
            p.groups.clone(),
            p.progress.clone(),
            p.bookmarks.clone(),
        ),
        UpdateCatalog::new(
            p.books.clone(),
            p.chapters.clone(),
            p.cache.clone(),
            discovery.clone(),
        ),
    );
    let import = BookImportFeature::new(
        ImportLocalTxtBook::new(
            p.local_parser,
            p.rules.clone(),
            p.books.clone(),
            progress_for_import,
            p.bookmarks.clone(),
            p.groups.clone(),
        ),
        AddBookByUrl::new(
            discovery,
            AddBookToShelf::new(
                p.books.clone(),
                p.groups.clone(),
                p.progress.clone(),
                p.bookmarks.clone(),
            ),
        ),
    );
    let subscription = SubscriptionFeature::new(
        ListSubscriptionSources::new(p.subscriptions.clone()),
        AddSubscriptionSource::new(p.subscriptions.clone()),
        RefreshSubscription::new(p.subscriptions.clone(), feed),
        ListSubscriptionArticles::new(p.subscriptions.clone()),
        LoadSubscriptionArticle::new(p.subscriptions.clone(), p.article_content, p.layout),
        SaveArticleProgress::new(p.subscriptions),
    );

    let cache_registry = p.cache.clone();
    let host = ReaderSliceHost {
        clock: p.clock,
        local_date: p.local_date,
        app_settings_repo: p.app_settings,
        books: p.books,
        chapters: p.chapters,
        summary: p.summary,
        cache_registry,
        bookshelf,
        reader,
        home,
        bookmarks,
        book_switch,
        dictionary,
        settings,
        appearance,
        network,
        cache_settings,
        maintenance,
        chapter_cache_exists,
        cache_service,
        sources,
        source_check,
        rules,
        search,
        detail,
        import,
        subscription,
        explore,
        fixture_options: p.fixture_options,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        #[cfg(feature = "test-support")]
        fail_summary_rebuild: std::sync::atomic::AtomicBool::new(false),
        #[cfg(feature = "test-support")]
        test_store: None,
    };
    if let Err(error) = host.ensure_local_date_summaries() {
        eprintln!("启动时按本地日期校验阅读汇总失败：{error}");
    }
    host
}
