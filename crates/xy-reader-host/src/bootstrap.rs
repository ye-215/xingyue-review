use std::path::{Path, PathBuf};
use std::sync::Arc;

use xy_reader_core::{
    AddBookByUrl, AddBookToShelf, AddSubscriptionSource, ArticleContentPort, BackupPort,
    BatchDeleteBooks, Book, BookDiscoveryPort, BookRepository, BookSourceDraft, BookSourceType,
    BookmarkRepository, CacheRepository, Chapter, ChapterLayoutPort, ChapterRepository,
    ChapterTextFilterPort, ClearCache, Clock, ContentCacheRepository, CreateBackup,
    CreateBookGroup, DeleteBookGroup, DeleteRule, DeleteShelfBook, ExportDiagnosticReport,
    FeedFetchPort, FindBookSourceCandidates, FindBookmarkAt, ImportBookSources, ImportLocalTxtBook,
    LatestBackup, ListBookGroupSummaries, ListBookGroups, ListBookSources, ListBookmarks,
    ListRules, ListSubscriptionArticles, ListSubscriptionSources, LoadAppearanceSettings,
    LoadBookDetail, LoadBookDetailForBook, LoadBookGroupBooks, LoadBookshelf, LoadCacheOverview,
    LoadChapter, LoadExploreBooks, LoadExploreCategories, LoadExploreEntries, LoadReaderSettings,
    LoadReadingHome, LoadShelfBookInfo, LoadSubscriptionArticle, LocalDateProvider,
    LookupDictionary, MoveBooksToGroup, ReadingProgressRepository, RecordReadingSession,
    RefreshSubscription, RemoveBookmark, RenameBookGroup, ReorderBookGroups, ReorderShelfBooks,
    RestoreBackup, ResumeReading, SaveAppearanceSettings, SaveArticleProgress, SaveReaderSettings,
    SaveReadingGoal, SaveReadingProgress, SaveRule, SearchBooks, SetBookPinned,
    SetExploreSourcePinned, SetRuleEnabled, SettingsRepository, SwitchBookSource,
    SystemThemeSource, ToggleBookmark, UpdateBookSource, UpdateCatalog, UpdateExploreSource,
};
use xy_reader_data::{
    BackupStore, BlobStore, BookGroupStore, BookStore, BookmarkStore, CacheStore,
    ChapterContentService, ChapterSourceAdapter, ChapterStore, DefaultBackupRepository,
    DefaultBookGroupRepository, DefaultBookRepository, DefaultBookmarkRepository,
    DefaultCacheRepository, DefaultChapterRepository, DefaultContentCacheRepository,
    DefaultDictionaryRepository, DefaultExploreRepository, DefaultReaderSettingsRepository,
    DefaultReadingProgressRepository, DefaultReadingSessionRepository, DefaultRuleRepository,
    DefaultSettingsRepository, DefaultSourceRepository, DefaultSubscriptionRepository,
    DictionaryRuleExecutor, ExploreCacheStore, FixtureArticleContent, FixtureBookDiscovery,
    FixtureDictionaryExecutor, FixtureExploreSource, FixtureFeedFetch, LegadoBookSourceImport,
    LocalBookStore, ReaderSettingsStore, ReadingProgressStore, ReadingSessionStore,
    ReplaceRuleTextFilter, RuleStore, SourceStore, SubscriptionStore,
};
use xy_reader_feature::{
    AppearanceFeature, BookDetailFeature, BookImportFeature, BookSearchFeature, BookSourceFeature,
    BookSwitchFeature, BookmarkFeature, BookshelfFeature, DictionaryFeature, ExploreFeature,
    HomeFeature, MaintenanceFeature, ReaderFeature, ReaderSettingsFeature, RuleFeature,
    SubscriptionFeature,
};
use xy_reader_platform::source_bridge::{
    LegacyChapterSource, LegacySourceDiscovery, RealDictionaryExecutor, RealFeedFetch,
};
use xy_reader_platform::{
    DefaultLocalDateProvider, DesktopSystemThemeSource, DiagnosticService, FileBackupArchive,
    FileBlobStore, LayoutOptions, LocalTxtFileSource, LocalTxtParser, SqliteReaderStore,
    SystemClock, TextChapterLayout,
};

use crate::chapter_router::HostChapterSourceRouter;
use crate::composite_discovery::CompositeBookDiscovery;
use crate::dictionary_router::CompositeDictionaryExecutor;
use crate::engine_backend::EngineBackend;
use crate::feed_router::CompositeFeedFetch;
use crate::native_source::{
    build_native_engine_with_cache, NativeBookDiscovery, NativeChapterSource,
};
use crate::{HostError, HostFixtureOptions, ReaderSliceHost};

pub(crate) fn assemble_from_path(
    db_path: &Path,
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
) -> Result<ReaderSliceHost, HostError> {
    assemble_from_path_with_backend(
        db_path,
        cache_dir,
        source,
        device_id,
        layout_options,
        HostFixtureOptions::default(),
        EngineBackend::Native,
    )
}

pub(crate) fn assemble_from_path_with_fixture_options(
    db_path: &Path,
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
    fixture_options: HostFixtureOptions,
) -> Result<ReaderSliceHost, HostError> {
    assemble_from_path_with_backend(
        db_path,
        cache_dir,
        source,
        device_id,
        layout_options,
        fixture_options,
        EngineBackend::Native,
    )
}

pub(crate) fn assemble_from_path_with_backend(
    db_path: &Path,
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
    fixture_options: HostFixtureOptions,
    backend: EngineBackend,
) -> Result<ReaderSliceHost, HostError> {
    let local_date: Arc<dyn LocalDateProvider> = Arc::new(DefaultLocalDateProvider::new());
    let store = Arc::new(SqliteReaderStore::open_with_local_date_provider(
        db_path,
        local_date.clone(),
    )?);
    let blobs = Arc::new(FileBlobStore::new(cache_dir)?);
    let backup_dir = db_path
        .parent()
        .map(|parent| parent.join("backups"))
        .unwrap_or_else(|| cache_dir.join("backups"));
    let archive = Arc::new(FileBackupArchive::new(backup_dir)?);
    let diagnostics_dir = cache_dir.join("diagnostics");
    let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
    assemble(
        store,
        blobs,
        archive,
        diagnostics_dir,
        source,
        device_id,
        layout_options,
        fixture_options,
        clock,
        local_date,
        backend,
    )
}

pub(crate) fn assemble_in_memory(
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
) -> Result<ReaderSliceHost, HostError> {
    assemble_in_memory_with_backend(cache_dir, source, device_id, EngineBackend::Native)
}

pub(crate) fn assemble_in_memory_with_backend(
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    backend: EngineBackend,
) -> Result<ReaderSliceHost, HostError> {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
    let local_date: Arc<dyn LocalDateProvider> = Arc::new(DefaultLocalDateProvider::new());
    assemble_in_memory_with_time_and_backend(
        cache_dir,
        source,
        device_id,
        HostFixtureOptions::default(),
        clock,
        local_date,
        backend,
    )
}

pub(crate) fn assemble_in_memory_with_fixture_options(
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    fixture_options: HostFixtureOptions,
) -> Result<ReaderSliceHost, HostError> {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
    let local_date: Arc<dyn LocalDateProvider> = Arc::new(DefaultLocalDateProvider::new());
    assemble_in_memory_with_time(
        cache_dir,
        source,
        device_id,
        fixture_options,
        clock,
        local_date,
    )
}

/// 以显式时钟与本地日期端口组装内存 Host（测试可注入固定时钟/固定偏移）。
pub(crate) fn assemble_in_memory_with_time(
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    fixture_options: HostFixtureOptions,
    clock: Arc<dyn Clock>,
    local_date: Arc<dyn LocalDateProvider>,
) -> Result<ReaderSliceHost, HostError> {
    assemble_in_memory_with_time_and_backend(
        cache_dir,
        source,
        device_id,
        fixture_options,
        clock,
        local_date,
        EngineBackend::Native,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn assemble_in_memory_with_time_and_backend(
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    fixture_options: HostFixtureOptions,
    clock: Arc<dyn Clock>,
    local_date: Arc<dyn LocalDateProvider>,
    backend: EngineBackend,
) -> Result<ReaderSliceHost, HostError> {
    let store = Arc::new(SqliteReaderStore::open_in_memory_with_local_date_provider(
        local_date.clone(),
    )?);
    let blobs = Arc::new(FileBlobStore::new(cache_dir)?);
    let archive = Arc::new(FileBackupArchive::new(cache_dir.join("backups"))?);
    let diagnostics_dir = cache_dir.join("diagnostics");
    assemble(
        store,
        blobs,
        archive,
        diagnostics_dir,
        source,
        device_id,
        None,
        fixture_options,
        clock,
        local_date,
        backend,
    )
}

#[allow(clippy::too_many_arguments)]
fn assemble(
    store: Arc<SqliteReaderStore>,
    blobs: Arc<FileBlobStore>,
    archive: Arc<FileBackupArchive>,
    diagnostics_dir: PathBuf,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
    fixture_options: HostFixtureOptions,
    clock: Arc<dyn Clock>,
    local_date: Arc<dyn LocalDateProvider>,
    backend: EngineBackend,
) -> Result<ReaderSliceHost, HostError> {
    seed_sample_source_if_enabled(&store, &clock, fixture_options)?;
    let book_store: Arc<dyn BookStore> = store.clone();
    let chapter_store: Arc<dyn ChapterStore> = store.clone();
    let progress_store: Arc<dyn ReadingProgressStore> = store.clone();
    let group_store: Arc<dyn BookGroupStore> = store.clone();
    let cache_store: Arc<dyn CacheStore> = store.clone();
    let explore_cache_store: Arc<dyn ExploreCacheStore> = store.clone();
    let settings_store: Arc<dyn ReaderSettingsStore> = store.clone();
    let source_store: Arc<dyn SourceStore> = store.clone();
    let rule_store: Arc<dyn RuleStore> = store.clone();
    let subscription_store: Arc<dyn SubscriptionStore> = store.clone();
    let session_store: Arc<dyn ReadingSessionStore> = store.clone();
    let bookmark_store: Arc<dyn BookmarkStore> = store.clone();
    let local_book_store: Arc<dyn LocalBookStore> = store.clone();
    let fixture_source = source;
    let local_source = Arc::new(LocalTxtFileSource::new(local_book_store.clone()));
    let source_repo = Arc::new(DefaultSourceRepository::new(source_store.clone()));
    let source_repo_port: Arc<dyn xy_reader_core::BookSourceRepository> = source_repo.clone();
    let blob_port: Arc<dyn BlobStore> = blobs;
    // 在线书源后端：默认 Native（新源引擎）；Legacy 保留旧 source_bridge 便于回退演练。
    let (real_discovery, online_source): (
        Arc<dyn BookDiscoveryPort>,
        Arc<dyn ChapterSourceAdapter>,
    ) = match backend {
        EngineBackend::Legacy => (
            Arc::new(
                LegacySourceDiscovery::with_default_http(source_repo_port.clone())
                    .map_err(|error| HostError::Source(error.user_message()))?,
            ),
            Arc::new(
                LegacyChapterSource::with_default_http(source_repo_port.clone())
                    .map_err(|error| HostError::Source(error.to_string()))?,
            ),
        ),
        EngineBackend::Native => {
            let (engine, sync) = build_native_engine_with_cache(
                cache_store.clone(),
                blob_port.clone(),
                clock.clone(),
            )
            .map_err(HostError::Source)?;
            (
                Arc::new(NativeBookDiscovery::new(
                    source_repo_port.clone(),
                    engine.clone(),
                    sync.clone(),
                )),
                Arc::new(NativeChapterSource::new(
                    source_repo_port.clone(),
                    engine,
                    sync,
                )),
            )
        }
    };
    let source: Arc<dyn ChapterSourceAdapter> = Arc::new(HostChapterSourceRouter::new(
        local_source,
        fixture_source,
        online_source,
    ));
    let layout = match layout_options {
        Some(options) => TextChapterLayout::with_options(options),
        None => TextChapterLayout::new(),
    }
    .map_err(|error| HostError::Layout(error.to_string()))?;
    let layout_port: Arc<dyn ChapterLayoutPort> = Arc::new(layout);

    let books: Arc<dyn BookRepository> = Arc::new(DefaultBookRepository::new(book_store));
    let chapters: Arc<dyn ChapterRepository> =
        Arc::new(DefaultChapterRepository::new(chapter_store));
    let progress = Arc::new(DefaultReadingProgressRepository::new(progress_store));
    let groups = Arc::new(DefaultBookGroupRepository::new(group_store));
    let local_parser: Arc<dyn xy_reader_core::LocalTxtParserPort> = Arc::new(LocalTxtParser);
    let content = Arc::new(ChapterContentService::new(
        cache_store.clone(),
        blob_port.clone(),
        source,
        clock.clone(),
    ));
    let settings_repo = Arc::new(DefaultReaderSettingsRepository::new(
        settings_store.clone(),
        clock.clone(),
    ));
    let appearance_repo: Arc<dyn SettingsRepository> = Arc::new(DefaultSettingsRepository::new(
        settings_store,
        clock.clone(),
    ));
    let app_settings_repo: Arc<dyn SettingsRepository> = appearance_repo.clone();
    let system_theme_source: Arc<dyn SystemThemeSource> = Arc::new(DesktopSystemThemeSource::new());
    let explore_repo: Arc<dyn xy_reader_core::ExploreRepository> =
        Arc::new(DefaultExploreRepository::new(
            source_store,
            Arc::new(FixtureExploreSource::new()),
            explore_cache_store,
            clock.clone(),
        ));
    let rule_repo = Arc::new(DefaultRuleRepository::new(rule_store.clone()));
    let source_import: Arc<dyn xy_reader_core::BookSourceImportPort> =
        Arc::new(LegadoBookSourceImport);
    let content_cache: Arc<dyn ContentCacheRepository> = Arc::new(
        DefaultContentCacheRepository::new(cache_store.clone(), blob_port.clone()),
    );
    let cache_repo: Arc<dyn CacheRepository> = Arc::new(DefaultCacheRepository::new(
        cache_store.clone(),
        blob_port.clone(),
    ));
    let backup_store: Arc<dyn BackupStore> = store.clone();
    let backup_port: Arc<dyn BackupPort> =
        Arc::new(DefaultBackupRepository::new(backup_store, archive));
    let diagnostics_port: Arc<dyn xy_reader_core::DiagnosticsPort> =
        Arc::new(DiagnosticService::new(store.clone(), diagnostics_dir));

    let bookmark_repo: Arc<dyn BookmarkRepository> =
        Arc::new(DefaultBookmarkRepository::new(bookmark_store));
    let bookmarks = BookmarkFeature::new(
        ToggleBookmark::new(bookmark_repo.clone()),
        RemoveBookmark::new(bookmark_repo.clone()),
        ListBookmarks::new(bookmark_repo.clone()),
        FindBookmarkAt::new(bookmark_repo.clone()),
    );
    let session_repo = Arc::new(DefaultReadingSessionRepository::new(session_store));
    let reader_session_recorder = RecordReadingSession::new(session_repo.clone());
    let home_books = books.clone();
    let home_progress = progress.clone();
    let load_bookshelf = LoadBookshelf::new(books.clone());
    let discovery: Arc<dyn BookDiscoveryPort> = Arc::new(CompositeBookDiscovery::new(
        source_repo_port,
        real_discovery,
        Arc::new(FixtureBookDiscovery::new()),
    ));
    let resume = ResumeReading::new(books.clone(), chapters.clone(), progress.clone());
    let progress_port: Arc<dyn ReadingProgressRepository> = progress.clone();
    let progress_for_import = progress.clone();
    let book_switch = BookSwitchFeature::new(
        FindBookSourceCandidates::new(books.clone(), discovery.clone()),
        SwitchBookSource::new(
            books.clone(),
            progress_port,
            bookmark_repo.clone(),
            discovery.clone(),
        ),
    );
    let text_filter: Arc<dyn ChapterTextFilterPort> =
        Arc::new(ReplaceRuleTextFilter::new(rule_store.clone()));
    let load_chapter = LoadChapter::new(content, layout_port.clone()).with_text_filter(text_filter);
    let save_progress = SaveReadingProgress::new(progress.clone());

    let bookshelf = BookshelfFeature::new(
        load_bookshelf,
        ListBookGroups::new(groups.clone()),
        ListBookGroupSummaries::new(groups.clone()),
        LoadBookGroupBooks::new(groups.clone()),
        SetBookPinned::new(books.clone()),
        DeleteShelfBook::new(books.clone()),
        CreateBookGroup::new(groups.clone()),
        RenameBookGroup::new(groups.clone()),
        ReorderBookGroups::new(groups.clone()),
        DeleteBookGroup::new(groups.clone()),
        MoveBooksToGroup::new(groups.clone()),
        BatchDeleteBooks::new(books.clone()),
        ReorderShelfBooks::new(books.clone()),
        LoadShelfBookInfo::new(books.clone(), chapters.clone(), progress.clone()),
    );
    let mut settings = ReaderSettingsFeature::new(
        LoadReaderSettings::new(settings_repo.clone()),
        SaveReaderSettings::new(settings_repo),
    );
    let mut appearance = AppearanceFeature::new(
        LoadAppearanceSettings::new(appearance_repo.clone()),
        SaveAppearanceSettings::new(appearance_repo.clone()),
        system_theme_source,
    );
    if appearance.load().is_err() {
        // 加载失败时保留内置默认与可读错误；不把默认写回存储，避免覆盖损坏/非法原值。
    }
    let mut maintenance = MaintenanceFeature::new(
        LoadCacheOverview::new(cache_repo.clone()),
        ClearCache::new(cache_repo.clone()),
        CreateBackup::new(backup_port.clone()),
        RestoreBackup::new(backup_port.clone()),
        LatestBackup::new(backup_port.clone()),
        ExportDiagnosticReport::new(diagnostics_port, backup_port),
    );
    maintenance.load();
    let initial_settings = settings.load().unwrap_or_default();
    let mut reader = ReaderFeature::new(
        resume,
        load_chapter,
        save_progress,
        content_cache,
        device_id.clone(),
    )
    .with_session_recorder(reader_session_recorder);
    reader.apply_settings(initial_settings);
    let home = HomeFeature::new(
        LoadReadingHome::new(
            session_repo,
            home_books,
            home_progress,
            clock.clone(),
            local_date.clone(),
            app_settings_repo.clone(),
        ),
        SearchBooks::new(discovery.clone()),
        SaveReadingGoal::new(app_settings_repo.clone()),
        device_id,
    );
    let sources = BookSourceFeature::new(
        ListBookSources::new(source_repo.clone()),
        ImportBookSources::new(source_import, source_repo.clone()),
        UpdateBookSource::new(source_repo.clone()),
    );
    let explore = ExploreFeature::new(
        LoadExploreEntries::new(explore_repo.clone()),
        LoadExploreCategories::new(explore_repo.clone()),
        LoadExploreBooks::new(explore_repo.clone()),
        SetExploreSourcePinned::new(source_repo.clone()),
        UpdateExploreSource::new(source_repo),
    );
    let real_dictionary = Arc::new(
        RealDictionaryExecutor::with_default_http()
            .map_err(|error| HostError::Source(error.user_message()))?,
    );
    let dictionary_executor: Arc<dyn DictionaryRuleExecutor> = Arc::new(
        CompositeDictionaryExecutor::new(real_dictionary, Arc::new(FixtureDictionaryExecutor)),
    );
    let dictionary_repo: Arc<dyn xy_reader_core::DictionaryRepository> = Arc::new(
        DefaultDictionaryRepository::new(rule_repo.clone(), dictionary_executor),
    );
    let dictionary = DictionaryFeature::new(LookupDictionary::new(dictionary_repo));
    let rules = RuleFeature::new(
        ListRules::new(rule_repo.clone()),
        SaveRule::new(rule_repo.clone()),
        DeleteRule::new(rule_repo.clone()),
        SetRuleEnabled::new(rule_repo),
    );
    let search = BookSearchFeature::new(SearchBooks::new(discovery.clone()));
    let detail = BookDetailFeature::new(
        LoadBookDetail::new(discovery.clone()),
        LoadBookDetailForBook::new(books.clone(), chapters.clone()),
        AddBookToShelf::new(books.clone(), groups.clone()),
        UpdateCatalog::new(books.clone(), chapters.clone(), discovery.clone()),
    );
    let import = BookImportFeature::new(
        ImportLocalTxtBook::new(
            local_parser,
            Arc::new(DefaultRuleRepository::new(rule_store.clone())),
            books.clone(),
            progress_for_import,
            bookmark_repo,
        ),
        AddBookByUrl::new(discovery, AddBookToShelf::new(books, groups)),
    );
    let subscription_repo = Arc::new(DefaultSubscriptionRepository::new(subscription_store));
    let real_feed = Arc::new(
        RealFeedFetch::with_default_http()
            .map_err(|error| HostError::Source(error.user_message()))?,
    );
    let feed: Arc<dyn FeedFetchPort> = Arc::new(CompositeFeedFetch::new(
        real_feed,
        Arc::new(FixtureFeedFetch::new()),
    ));
    let article_content: Arc<dyn ArticleContentPort> = Arc::new(FixtureArticleContent::new());
    let subscription = SubscriptionFeature::new(
        ListSubscriptionSources::new(subscription_repo.clone()),
        AddSubscriptionSource::new(subscription_repo.clone()),
        RefreshSubscription::new(subscription_repo.clone(), feed),
        ListSubscriptionArticles::new(subscription_repo.clone()),
        LoadSubscriptionArticle::new(subscription_repo.clone(), article_content, layout_port),
        SaveArticleProgress::new(subscription_repo),
    );

    let host = ReaderSliceHost {
        store,
        clock,
        local_date,
        app_settings_repo,
        bookshelf,
        reader,
        home,
        bookmarks,
        book_switch,
        dictionary,
        settings,
        appearance,
        maintenance,
        sources,
        rules,
        search,
        detail,
        import,
        subscription,
        explore,
        fixture_options,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        #[cfg(feature = "test-support")]
        fail_summary_rebuild: std::sync::atomic::AtomicBool::new(false),
    };
    if let Err(error) = host.ensure_local_date_summaries() {
        eprintln!("启动时按本地日期校验阅读汇总失败：{error}");
    }
    Ok(host)
}

/// 仅在显式开启夹具开关且尚未标记时写入示例源；已有任何书源或已标记删除则不写回。
fn seed_sample_source_if_enabled(
    store: &Arc<SqliteReaderStore>,
    clock: &Arc<dyn Clock>,
    fixture_options: HostFixtureOptions,
) -> Result<(), HostError> {
    if !fixture_options.seed_sample_source {
        return Ok(());
    }
    const SEEDED_KEY: &str = "bootstrap.sample_source_seeded";
    if store.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    let now_ms = clock.now_ms();
    if !store.list_book_sources()?.is_empty() {
        store.set_setting(SEEDED_KEY, "true", now_ms)?;
        return Ok(());
    }
    let draft = BookSourceDraft {
        source_url: "fixture://xingyue".into(),
        name: "星阅示例源".into(),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: true,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: now_ms,
        book_url_pattern: String::new(),
        explore_url: "fixture://xingyue".into(),
        search_url: String::new(),
        rule_search_json: None,
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: None,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: "开发/测试夹具示例源".into(),
        variable_comment: String::new(),
        group_names: vec!["示例".into()],
    };
    store.upsert_book_source_draft(&draft, now_ms)?;
    store.set_setting(SEEDED_KEY, "true", now_ms)?;
    Ok(())
}

impl ReaderSliceHost {
    /// 本地示例书：仅在书架为空时写入，供桌面壳首次启动可直接验收阅读链路。
    pub fn ensure_sample_book(&mut self) -> Result<(), HostError> {
        if !self.store.list_books()?.is_empty() {
            return Ok(());
        }
        let now = self.clock.now_ms();
        let mut book = Book::new(
            "星阅示例书",
            "星阅",
            "sample",
            "本地示例",
            "sample://xingyue",
            "sample://xingyue/toc",
            now,
        );
        let titles = ["第一章 初见星阅", "第二章 翻页与续读", "第三章 回到书架"];
        let chapters: Vec<Chapter> = titles
            .iter()
            .enumerate()
            .map(|(index, title)| {
                Chapter::new(
                    book.id.clone(),
                    index as i64,
                    format!("sample://ch/{index}"),
                    *title,
                )
            })
            .collect();
        book.total_chapter_count = chapters.len() as i64;
        book.latest_chapter_title = chapters.last().map(|chapter| chapter.title.clone());
        self.store.upsert_book(&book)?;
        self.store.replace_chapters(&book.id, &chapters)?;
        Ok(())
    }
}
