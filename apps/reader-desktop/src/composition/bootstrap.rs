//! 生产壳层装配：把 data/platform/新引擎实现注入 `ReaderSliceHost`（组合根）。
use crate::composition::browser_assist::BrowserAssistHandle;
use crate::composition::dictionary_router::{
    build_real_dictionary_executor, CompositeDictionaryExecutor,
};
use crate::composition::native_source::{
    build_native_engine_with_cache_and_scope, NativeBookDiscovery, NativeChapterSource,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xy_reader_app::EngineBackend;
use xy_reader_app::{
    BackupPort, BookDiscoveryPort, BookRepository, BookSourceDraft, BookSourceImportPort,
    BookSourceRepository, BookSourceType, ChapterLayoutPort, ChapterRepository,
    ChapterSourceAdapter, ChapterTextFilterPort, Clock, ContentCacheRepository, FeedArticleDraft,
    HostChapterSourceRouter, HostError, HostFixtureOptions, LocalDateProvider, LocalTxtParserPort,
    ReaderAppParts, ReaderSettingsRepository, ReaderSliceHost, ReadingProgressRepository,
    RuleRepository, SettingsRepository, SubscriptionKind, SubscriptionSourceDraft,
    SummaryMaintenance, SystemThemeSource,
};
use xy_reader_local::{LocalTxtFileSource, LocalTxtParser};
use xy_reader_net::ProxyHandle;
use xy_reader_platform::{
    BrowserAssistControl, DefaultLocalDateProvider, DesktopSystemThemeSource, Lifecycle,
    SystemClock,
};
use xy_reader_store::{
    BackupStore, BlobStore, BookGroupStore, BookStore, BookmarkStore, CacheStore,
    ChapterContentService, ChapterStore, DefaultBackupRepository, DefaultBookGroupRepository,
    DefaultBookRepository, DefaultBookmarkRepository, DefaultCacheRepository,
    DefaultChapterRepository, DefaultContentCacheRepository, DefaultDictionaryRepository,
    DefaultExploreRepository, DefaultReaderSettingsRepository, DefaultReadingProgressRepository,
    DefaultReadingSessionRepository, DefaultRuleRepository, DefaultSettingsRepository,
    DefaultSourceRepository, DefaultSubscriptionRepository, DictionaryRuleExecutor,
    ExploreCacheStore, FixtureBookDiscovery, FixtureDictionaryExecutor, LegadoBookSourceImport,
    LocalBookStore, ReaderSettingsStore, ReadingProgressStore, ReadingSessionStore,
    ReplaceRuleTextFilter, RuleStore, SourceStore, SubscriptionStore,
};
use xy_reader_store::{DiagnosticService, FileBackupArchive, FileBlobStore, SqliteReaderStore};
use xy_reader_text::{LayoutOptions, TextChapterLayout};

/// 将底层 SQLite Store 的汇总重建暴露为应用层端口。
struct StoreSummary {
    store: Arc<SqliteReaderStore>,
}

impl SummaryMaintenance for StoreSummary {
    fn rebuild_all_summaries(&self) -> Result<(), xy_reader_app::DataError> {
        self.store.rebuild_all_summaries()
    }
}

type OpenSliceResult = (
    ReaderSliceHost,
    Arc<TextChapterLayout>,
    Arc<crate::composition::font_provider::RegistryFontProvider>,
    ProxyHandle,
    BrowserAssistHandle,
    Arc<dyn xy_reader_app::ImageAssetPort>,
);

fn assemble_from_path_with_fixture_options(
    db_path: &Path,
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
    fixture_options: HostFixtureOptions,
) -> Result<OpenSliceResult, HostError> {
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

#[allow(clippy::too_many_arguments)]
fn assemble_from_path_with_backend(
    db_path: &Path,
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
    fixture_options: HostFixtureOptions,
    backend: EngineBackend,
) -> Result<OpenSliceResult, HostError> {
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
    let data_dir = db_path.parent().unwrap_or(cache_dir).to_path_buf();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
    assemble(
        store,
        blobs,
        archive,
        diagnostics_dir,
        data_dir,
        source,
        device_id,
        layout_options,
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
    data_dir: PathBuf,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
    layout_options: Option<LayoutOptions>,
    fixture_options: HostFixtureOptions,
    clock: Arc<dyn Clock>,
    local_date: Arc<dyn LocalDateProvider>,
    _backend: EngineBackend,
) -> Result<OpenSliceResult, HostError> {
    super::seed::seed_sample_source_if_enabled(&store, &clock, fixture_options)?;
    super::seed::seed_source_demo_if_enabled(&store, &clock)?;
    super::seed_subscription::seed_subscription_demo_if_enabled(&store, &clock)?;
    let book_store: Arc<dyn BookStore> = store.clone();
    let chapter_store: Arc<dyn ChapterStore> = store.clone();
    let progress_store: Arc<dyn ReadingProgressStore> = store.clone();
    let group_store: Arc<dyn BookGroupStore> = store.clone();
    let cache_store: Arc<dyn CacheStore> = store.clone();
    let explore_cache_store: Arc<dyn ExploreCacheStore> = store.clone();
    let settings_store: Arc<dyn ReaderSettingsStore> = store.clone();
    let proxy_handle =
        super::network_bootstrap::initial_proxy_handle(settings_store.clone(), clock.clone());
    let browser_assist = BrowserAssistControl::new(
        data_dir.clone(),
        super::network_bootstrap::initial_browser_assist_enabled(
            settings_store.clone(),
            clock.clone(),
        ),
    );
    let source_store: Arc<dyn SourceStore> = store.clone();
    let rule_store: Arc<dyn RuleStore> = store.clone();
    let subscription_store: Arc<dyn SubscriptionStore> = store.clone();
    let session_store: Arc<dyn ReadingSessionStore> = store.clone();
    let bookmark_store: Arc<dyn BookmarkStore> = store.clone();
    let local_book_store: Arc<dyn LocalBookStore> = store.clone();
    let fixture_source = source;
    let local_source = Arc::new(LocalTxtFileSource::new(local_book_store));
    let source_repo = Arc::new(DefaultSourceRepository::new(source_store.clone()));
    let source_repo_port: Arc<dyn BookSourceRepository> = source_repo.clone();
    let blob_port: Arc<dyn BlobStore> = blobs;
    let image_assets = super::image_assets::build_image_asset_service(
        &proxy_handle,
        &browser_assist,
        blob_port.clone(),
        cache_store.clone(),
        clock.clone(),
    )?;
    // 在线书源后端：M5-5 起仅装配 Native（新源引擎）；Legacy 回退已在 pre-e6-m5 tag 归档。
    let explore_source;
    let (real_discovery, online_source): (
        Arc<dyn BookDiscoveryPort>,
        Arc<dyn ChapterSourceAdapter>,
    ) = {
        // 平台生命周期控制器生成共享 AppScope；后续窗口前后台/退出切换通过同一 scope 传播取消。
        let lifecycle = Lifecycle::new();
        let (engine, sync) = build_native_engine_with_cache_and_scope(
            cache_store.clone(),
            blob_port.clone(),
            clock.clone(),
            lifecycle.scope(),
            proxy_handle.clone(),
            browser_assist.clone(),
        )
        .map_err(HostError::Source)?;
        explore_source = crate::composition::native_source::composite_explore_source(
            engine.clone(),
            sync.clone(),
        );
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
    };
    let source_router: Arc<dyn ChapterSourceAdapter> = Arc::new(HostChapterSourceRouter::new(
        local_source,
        fixture_source,
        online_source,
    ));
    let base_options = layout_options.unwrap_or_default();
    let font_provider =
        Arc::new(crate::composition::font_provider::RegistryFontProvider::open(data_dir));
    // Phase 8 起排版只走 Parley 单一链路；系统默认字体缺失时由字体注册表返回明确错误，
    // 不再保留 `XY_LEGACY_LAYOUT` 或旧兼容排版引擎回退。
    let layout = Arc::new(
        TextChapterLayout::with_font_provider(
            base_options,
            font_provider.clone(),
            xy_reader_app::shared::OPENCC_VERSION,
        )
        .map_err(|error| HostError::Layout(error.to_string()))?,
    );
    let layout_port: Arc<dyn ChapterLayoutPort> = layout.clone();

    let books: Arc<dyn BookRepository> = Arc::new(DefaultBookRepository::new(book_store));
    let chapters: Arc<dyn ChapterRepository> =
        Arc::new(DefaultChapterRepository::new(chapter_store));
    let progress: Arc<dyn ReadingProgressRepository> =
        Arc::new(DefaultReadingProgressRepository::new(progress_store));
    let groups = Arc::new(DefaultBookGroupRepository::new(group_store));
    let local_parser: Arc<dyn LocalTxtParserPort> = Arc::new(LocalTxtParser);
    let app_settings: Arc<dyn SettingsRepository> = Arc::new(DefaultSettingsRepository::new(
        settings_store.clone(),
        clock.clone(),
    ));
    let content = Arc::new(
        ChapterContentService::new(
            cache_store.clone(),
            blob_port.clone(),
            source_router,
            clock.clone(),
        )
        .with_settings(app_settings.clone()),
    );
    // 启动后台轻量对账 + 配额降到 80% 水位；不阻塞 UI 主线程。
    let background_content = content.clone();
    std::thread::spawn(move || {
        if let Err(error) = background_content.maintain_background() {
            eprintln!("章节缓存后台维护失败：{error}");
        }
    });
    let reader_settings: Arc<dyn ReaderSettingsRepository> = Arc::new(
        DefaultReaderSettingsRepository::new(settings_store.clone(), clock.clone()),
    );
    let system_theme: Arc<dyn SystemThemeSource> = Arc::new(DesktopSystemThemeSource::new());
    let explore: Arc<dyn xy_reader_app::ExploreRepository> =
        Arc::new(DefaultExploreRepository::new(
            source_store,
            explore_source,
            explore_cache_store,
            clock.clone(),
        ));
    let rules: Arc<dyn RuleRepository> = Arc::new(DefaultRuleRepository::new(rule_store.clone()));
    let source_import: Arc<dyn BookSourceImportPort> = Arc::new(LegadoBookSourceImport);
    let content_cache: Arc<dyn ContentCacheRepository> = Arc::new(
        DefaultContentCacheRepository::new(cache_store.clone(), blob_port.clone()),
    );
    let cache: Arc<dyn xy_reader_app::CacheRepository> =
        Arc::new(DefaultCacheRepository::new(cache_store, blob_port));
    let backup_store: Arc<dyn BackupStore> = store.clone();
    let backup: Arc<dyn BackupPort> = Arc::new(DefaultBackupRepository::new(backup_store, archive));
    let diagnostics: Arc<dyn xy_reader_app::DiagnosticsPort> =
        Arc::new(DiagnosticService::new(store.clone(), diagnostics_dir));
    let bookmarks: Arc<dyn xy_reader_app::BookmarkRepository> =
        Arc::new(DefaultBookmarkRepository::new(bookmark_store));
    let sessions: Arc<dyn xy_reader_app::ReadingSessionRepository> =
        Arc::new(DefaultReadingSessionRepository::new(session_store));
    let text_filter: Arc<dyn ChapterTextFilterPort> =
        Arc::new(ReplaceRuleTextFilter::new(rule_store.clone()));
    let real_dictionary = build_real_dictionary_executor(&proxy_handle, &browser_assist)?;
    let dictionary_executor: Arc<dyn DictionaryRuleExecutor> = Arc::new(
        CompositeDictionaryExecutor::new(real_dictionary, Arc::new(FixtureDictionaryExecutor)),
    );
    let dictionary: Arc<dyn xy_reader_app::DictionaryRepository> = Arc::new(
        DefaultDictionaryRepository::new(rules.clone(), dictionary_executor),
    );
    let subscriptions: Arc<dyn xy_reader_app::SubscriptionRepository> =
        Arc::new(DefaultSubscriptionRepository::new(subscription_store));
    // CHAIN-01：真实 feed/正文抓取 + fixture 路由；真实失败不回落假段落。
    let (real_feed, fixture_feed, article_content) =
        super::subscription_ports::build(&proxy_handle, &browser_assist)?;
    let fixture_discovery: Arc<dyn BookDiscoveryPort> = Arc::new(FixtureBookDiscovery::new());
    let summary: Arc<dyn SummaryMaintenance> = Arc::new(StoreSummary {
        store: store.clone(),
    });

    let parts = ReaderAppParts {
        clock,
        local_date,
        books,
        chapters,
        progress,
        groups,
        bookmarks,
        sessions,
        sources: source_repo,
        source_import,
        rules,
        explore,
        subscriptions,
        reader_settings,
        app_settings,
        system_theme,
        cache,
        content_cache,
        backup,
        diagnostics,
        dictionary,
        local_parser,
        content,
        layout: layout_port,
        text_filter,
        real_discovery,
        fixture_discovery,
        real_feed,
        fixture_feed,
        article_content,
        summary,
        device_id,
        fixture_options,
    };
    let host = ReaderSliceHost::from_parts(parts);
    Ok((
        host,
        layout,
        font_provider,
        proxy_handle,
        BrowserAssistHandle::new(browser_assist),
        image_assets,
    ))
}

/// 带显式夹具选项与视口打开文件 Host。
pub fn open_with_viewport_and_fixture_options(
    db_path: impl AsRef<Path>,
    cache_dir: impl AsRef<Path>,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: impl Into<String>,
    viewport_width: f32,
    viewport_height: f32,
    fixture_options: HostFixtureOptions,
) -> Result<OpenSliceResult, HostError> {
    let layout_options = LayoutOptions {
        viewport: (viewport_width.max(1.0), viewport_height.max(1.0)),
        margins: xy_reader_text::EdgeInsets {
            top: 16.0,
            right: 24.0,
            bottom: 16.0,
            left: 24.0,
        },
        font_size_px: 17.0,
        line_height: 1.6,
        ..LayoutOptions::default()
    };
    assemble_from_path_with_fixture_options(
        db_path.as_ref(),
        cache_dir.as_ref(),
        source,
        device_id.into(),
        Some(layout_options),
        fixture_options,
    )
}
