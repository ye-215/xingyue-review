//! 测试支撑装配：把 data/platform/新引擎实现注入 `ReaderSliceHost`（仅 test-support）。

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::test_support::legacy_bridge::{LegacyChapterSource, LegacySourceDiscovery};
use crate::{
    ArticleContentPort, BackupPort, BookDiscoveryPort, BookRepository, BookSourceDraft,
    BookSourceImportPort, BookSourceRepository, BookSourceType, ChapterLayoutPort,
    ChapterRepository, ChapterSourceAdapter, ChapterTextFilterPort, Clock, ContentCacheRepository,
    FeedFetchPort, HostChapterSourceRouter, HostError, HostFixtureOptions, LocalDateProvider,
    LocalTxtParserPort, ReaderAppParts, ReaderSettingsRepository, ReaderSliceHost,
    ReadingProgressRepository, RuleRepository, SettingsRepository, SummaryMaintenance,
    SystemThemeSource,
};
use xy_reader_local::{LocalTxtFileSource, LocalTxtParser};
use xy_reader_model::{FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT};
use xy_reader_net::feed::RealFeedFetch;
use xy_reader_platform::{DefaultLocalDateProvider, DesktopSystemThemeSource, SystemClock};
use xy_reader_store::{
    BackupStore, BlobStore, BookGroupStore, BookStore, BookmarkStore, CacheStore,
    ChapterContentService, ChapterStore, DefaultBackupRepository, DefaultBookGroupRepository,
    DefaultBookRepository, DefaultBookmarkRepository, DefaultCacheRepository,
    DefaultChapterRepository, DefaultContentCacheRepository, DefaultDictionaryRepository,
    DefaultExploreRepository, DefaultReaderSettingsRepository, DefaultReadingProgressRepository,
    DefaultReadingSessionRepository, DefaultRuleRepository, DefaultSettingsRepository,
    DefaultSourceRepository, DefaultSubscriptionRepository, DictionaryRuleExecutor,
    ExploreCacheStore, FixtureArticleContent, FixtureBookDiscovery, FixtureDictionaryExecutor,
    FixtureExploreSource, FixtureFeedFetch, LegadoBookSourceImport, LocalBookStore,
    ReaderSettingsStore, ReadingProgressStore, ReadingSessionStore, ReplaceRuleTextFilter,
    RuleStore, SourceStore, SubscriptionStore,
};
use xy_reader_store::{DiagnosticService, FileBackupArchive, FileBlobStore, SqliteReaderStore};
use xy_reader_text::{
    FontFace, FontSource, FontStack, FontStackProvider, LayoutOptions, TextChapterLayout,
    SYSTEM_DEFAULT_FONT_ID,
};

use crate::test_support::dictionary_router::{
    build_real_dictionary_executor, CompositeDictionaryExecutor,
};
use crate::test_support::native_source::{
    build_native_engine_with_cache, NativeBookDiscovery, NativeChapterSource,
};
use crate::EngineBackend;

const TEST_SANS: &[u8] = include_bytes!("../../../../assets/fonts/XingYueTestSans.otf");
const TEST_SERIF: &[u8] = include_bytes!("../../../../assets/fonts/XingYueSerif.otf");

/// 测试装配专用字体栈：用仓库测试字体模拟“系统默认 + 思源宋体”两类逻辑字体，
/// 替代 Phase 8 删除的旧兼容内嵌字体排版路径；不参与生产装配。
struct EmbeddedTestFontProvider {
    system: FontStack,
    serif: FontStack,
}

impl EmbeddedTestFontProvider {
    fn new() -> Self {
        let system_face = FontFace::new(
            SYSTEM_DEFAULT_FONT_ID,
            "",
            FontSource::System,
            TEST_SANS.to_vec(),
            0,
        )
        .expect("embedded test sans font must load");
        let serif_face = FontFace::new(
            FONT_FAMILY_SOURCE_HAN_SERIF_CN,
            "",
            FontSource::Builtin,
            TEST_SERIF.to_vec(),
            0,
        )
        .expect("embedded test serif font must load");
        let system = FontStack::system_default_only(system_face.clone())
            .expect("system default face must form a stack");
        let serif = FontStack::new(serif_face, Some(system_face));
        Self { system, serif }
    }
}

impl FontStackProvider for EmbeddedTestFontProvider {
    fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, String> {
        match logical_id.trim().to_ascii_lowercase().as_str() {
            FONT_FAMILY_SYSTEM_DEFAULT | "default" => Ok(self.system.clone()),
            FONT_FAMILY_SOURCE_HAN_SERIF_CN | "serif" => Ok(self.serif.clone()),
            "" => Err("字体逻辑 ID 不能为空".to_string()),
            id if id.starts_with("builtin:") || id.starts_with("imported:") => {
                Err(format!("测试字体装配未安装字体：{id}"))
            }
            other => Err(format!("未知字体逻辑 ID：{other}")),
        }
    }
}

/// 将底层 SQLite Store 的汇总重建暴露为应用层端口（仅测试支撑）。
struct StoreSummary {
    store: Arc<SqliteReaderStore>,
}

impl SummaryMaintenance for StoreSummary {
    fn rebuild_all_summaries(&self) -> Result<(), crate::DataError> {
        self.store.rebuild_all_summaries()
    }
}

fn assemble_from_path(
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

fn assemble_from_path_with_fixture_options(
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

#[allow(clippy::too_many_arguments)]
fn assemble_from_path_with_backend(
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

fn assemble_in_memory(
    cache_dir: &Path,
    source: Arc<dyn ChapterSourceAdapter>,
    device_id: String,
) -> Result<ReaderSliceHost, HostError> {
    assemble_in_memory_with_backend(cache_dir, source, device_id, EngineBackend::Native)
}

fn assemble_in_memory_with_backend(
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

fn assemble_in_memory_with_fixture_options(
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
fn assemble_in_memory_with_time(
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
fn assemble_in_memory_with_time_and_backend(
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
    let local_source = Arc::new(LocalTxtFileSource::new(local_book_store));
    let source_repo = Arc::new(DefaultSourceRepository::new(source_store.clone()));
    let source_repo_port: Arc<dyn BookSourceRepository> = source_repo.clone();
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
    let source_router: Arc<dyn ChapterSourceAdapter> = Arc::new(HostChapterSourceRouter::new(
        local_source,
        fixture_source,
        online_source,
    ));
    let layout = TextChapterLayout::with_font_provider(
        layout_options.unwrap_or_default(),
        Arc::new(EmbeddedTestFontProvider::new()),
        crate::shared::OPENCC_VERSION,
    )
    .map_err(|error| HostError::Layout(error.to_string()))?;
    let layout_port: Arc<dyn ChapterLayoutPort> = Arc::new(layout);

    let books: Arc<dyn BookRepository> = Arc::new(DefaultBookRepository::new(book_store));
    let chapters: Arc<dyn ChapterRepository> =
        Arc::new(DefaultChapterRepository::new(chapter_store));
    let progress: Arc<dyn ReadingProgressRepository> =
        Arc::new(DefaultReadingProgressRepository::new(progress_store));
    let groups = Arc::new(DefaultBookGroupRepository::new(group_store));
    let local_parser: Arc<dyn LocalTxtParserPort> = Arc::new(LocalTxtParser);
    let content = Arc::new(ChapterContentService::new(
        cache_store.clone(),
        blob_port.clone(),
        source_router,
        clock.clone(),
    ));
    let reader_settings: Arc<dyn ReaderSettingsRepository> = Arc::new(
        DefaultReaderSettingsRepository::new(settings_store.clone(), clock.clone()),
    );
    let app_settings: Arc<dyn SettingsRepository> = Arc::new(DefaultSettingsRepository::new(
        settings_store,
        clock.clone(),
    ));
    let system_theme: Arc<dyn SystemThemeSource> = Arc::new(DesktopSystemThemeSource::new());
    let explore: Arc<dyn crate::ExploreRepository> = Arc::new(DefaultExploreRepository::new(
        source_store,
        Arc::new(FixtureExploreSource::new()),
        explore_cache_store,
        clock.clone(),
    ));
    let rules: Arc<dyn RuleRepository> = Arc::new(DefaultRuleRepository::new(rule_store.clone()));
    let source_import: Arc<dyn BookSourceImportPort> = Arc::new(LegadoBookSourceImport);
    let content_cache: Arc<dyn ContentCacheRepository> = Arc::new(
        DefaultContentCacheRepository::new(cache_store.clone(), blob_port.clone()),
    );
    let cache: Arc<dyn crate::CacheRepository> =
        Arc::new(DefaultCacheRepository::new(cache_store, blob_port));
    let backup_store: Arc<dyn BackupStore> = store.clone();
    let backup: Arc<dyn BackupPort> = Arc::new(DefaultBackupRepository::new(backup_store, archive));
    let diagnostics: Arc<dyn crate::DiagnosticsPort> =
        Arc::new(DiagnosticService::new(store.clone(), diagnostics_dir));
    let bookmarks: Arc<dyn crate::BookmarkRepository> =
        Arc::new(DefaultBookmarkRepository::new(bookmark_store));
    let sessions: Arc<dyn crate::ReadingSessionRepository> =
        Arc::new(DefaultReadingSessionRepository::new(session_store));
    let text_filter: Arc<dyn ChapterTextFilterPort> =
        Arc::new(ReplaceRuleTextFilter::new(rule_store.clone()));
    let real_dictionary = build_real_dictionary_executor()?;
    let dictionary_executor: Arc<dyn DictionaryRuleExecutor> = Arc::new(
        CompositeDictionaryExecutor::new(real_dictionary, Arc::new(FixtureDictionaryExecutor)),
    );
    let dictionary: Arc<dyn crate::DictionaryRepository> = Arc::new(
        DefaultDictionaryRepository::new(rules.clone(), dictionary_executor),
    );
    let subscriptions: Arc<dyn crate::SubscriptionRepository> =
        Arc::new(DefaultSubscriptionRepository::new(subscription_store));
    let real_feed = Arc::new(
        RealFeedFetch::with_default_http()
            .map_err(|error| HostError::Source(error.user_message()))?,
    );
    let fixture_feed: Arc<dyn FeedFetchPort> = Arc::new(FixtureFeedFetch::new());
    let article_content: Arc<dyn ArticleContentPort> = Arc::new(FixtureArticleContent::new());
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
    let mut host = ReaderSliceHost::from_parts(parts);
    host.test_store = Some(store);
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
    pub fn open(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
    ) -> Result<Self, HostError> {
        assemble_from_path(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            None,
        )
    }

    pub fn open_with_layout_options(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        layout_options: LayoutOptions,
    ) -> Result<Self, HostError> {
        assemble_from_path(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            Some(layout_options),
        )
    }

    /// 以数值视口尺寸打开 Host（平台 Shell 不接触排版类型，由 Host 构造 LayoutOptions）。
    pub fn open_with_viewport(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        viewport_width: f32,
        viewport_height: f32,
    ) -> Result<Self, HostError> {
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
        Self::open_with_layout_options(db_path, cache_dir, source, device_id, layout_options)
    }

    pub fn open_in_memory(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
    ) -> Result<Self, HostError> {
        assemble_in_memory(cache_dir.as_ref(), source, device_id.into())
    }

    /// 以显式在线引擎后端打开文件 Host：默认 `Native`；传 `Legacy` 用于回退演练。
    pub fn open_with_engine_backend(
        db_path: impl AsRef<Path>,
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        backend: EngineBackend,
    ) -> Result<Self, HostError> {
        assemble_from_path_with_backend(
            db_path.as_ref(),
            cache_dir.as_ref(),
            source,
            device_id.into(),
            None,
            HostFixtureOptions::default(),
            backend,
        )
    }

    /// 以显式在线引擎后端打开内存 Host（回退演练/对比测试用）。
    pub fn open_in_memory_with_engine_backend(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        backend: EngineBackend,
    ) -> Result<Self, HostError> {
        assemble_in_memory_with_backend(cache_dir.as_ref(), source, device_id.into(), backend)
    }

    /// 带显式夹具选项打开内存 Host；仅供测试/开发验收，默认选项不写示例数据。
    pub fn open_in_memory_with_fixture_options(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        fixture_options: HostFixtureOptions,
    ) -> Result<Self, HostError> {
        assemble_in_memory_with_fixture_options(
            cache_dir.as_ref(),
            source,
            device_id.into(),
            fixture_options,
        )
    }

    /// 以显式时钟、本地日期端口与夹具选项打开内存 Host；仅供测试注入确定性时间。
    #[doc(hidden)]
    pub fn open_in_memory_with_time(
        cache_dir: impl AsRef<Path>,
        source: Arc<dyn ChapterSourceAdapter>,
        device_id: impl Into<String>,
        clock: Arc<dyn Clock>,
        local_date: Arc<dyn LocalDateProvider>,
        fixture_options: HostFixtureOptions,
    ) -> Result<Self, HostError> {
        assemble_in_memory_with_time(
            cache_dir.as_ref(),
            source,
            device_id.into(),
            fixture_options,
            clock,
            local_date,
        )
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
    ) -> Result<Self, HostError> {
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
}
