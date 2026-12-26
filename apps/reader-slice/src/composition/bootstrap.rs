//! 生产壳层装配：把 data/platform/新引擎实现注入 `ReaderSliceHost`（组合根）。

use std::path::{Path, PathBuf};
use std::sync::Arc;

use xy_reader_app::{
    ArticleContentPort, BackupPort, BookDiscoveryPort, BookRepository, BookSourceDraft,
    BookSourceImportPort, BookSourceRepository, BookSourceType, ChapterLayoutPort,
    ChapterRepository, ChapterSourceAdapter, ChapterTextFilterPort, Clock, ContentCacheRepository,
    FeedArticleDraft, FeedFetchPort, HostChapterSourceRouter, HostError, HostFixtureOptions,
    LocalDateProvider, LocalTxtParserPort, ReaderAppParts, ReaderSettingsRepository,
    ReaderSliceHost, ReadingProgressRepository, RuleRepository, SettingsRepository,
    SubscriptionKind, SubscriptionSourceDraft, SummaryMaintenance, SystemThemeSource,
};
use xy_reader_net::feed::RealFeedFetch;
use xy_reader_platform::{
    DefaultLocalDateProvider, DesktopSystemThemeSource, Lifecycle, SystemClock,
};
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
use xy_reader_store::{
    DiagnosticService, FileBackupArchive, FileBlobStore, LayoutOptions, LocalTxtFileSource,
    LocalTxtParser, SqliteReaderStore, TextChapterLayout,
};

use crate::composition::dictionary_router::{
    build_real_dictionary_executor, CompositeDictionaryExecutor,
};
use crate::composition::native_source::{
    build_native_engine_with_cache_and_scope, NativeBookDiscovery, NativeChapterSource,
};
use xy_reader_app::EngineBackend;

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
    backend: EngineBackend,
) -> Result<OpenSliceResult, HostError> {
    seed_sample_source_if_enabled(&store, &clock, fixture_options)?;
    seed_source_demo_if_enabled(&store, &clock)?;
    seed_subscription_demo_if_enabled(&store, &clock)?;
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
        // M5-3：生产组合根只装配 Native；Legacy 仅留在 app test-support 作回退对照，M5-5 清除。
        EngineBackend::Legacy => {
            return Err(HostError::Source(
                "Legacy 引擎仅用于 test-support 回退对照，生产壳层仅支持 Native".to_string(),
            ));
        }
        EngineBackend::Native => {
            // 平台生命周期控制器生成共享 AppScope；后续窗口前后台/退出切换通过同一 scope 传播取消。
            let lifecycle = Lifecycle::new();
            let (engine, sync) = build_native_engine_with_cache_and_scope(
                cache_store.clone(),
                blob_port.clone(),
                clock.clone(),
                lifecycle.scope(),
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
    let base_options = layout_options.unwrap_or_default();
    let font_provider =
        Arc::new(crate::composition::font_provider::RegistryFontProvider::open(data_dir));
    // 验收前保留旧兼容排版开关：设 XY_LEGACY_LAYOUT=1 可强制回退旧引擎；系统字体缺失也自动回退。
    let force_legacy = std::env::var("XY_LEGACY_LAYOUT").ok().as_deref() == Some("1");
    let layout = Arc::new(
        if !force_legacy && font_provider.system_default_ready() {
            TextChapterLayout::with_font_provider(
                base_options,
                font_provider.clone(),
                xy_reader_app::shared::OPENCC_VERSION,
            )
        } else {
            // 系统默认中文字体缺失：保留旧兼容排版路径，保证离线启动仍可用。
            TextChapterLayout::with_options(base_options)
        }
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
    let explore: Arc<dyn xy_reader_app::ExploreRepository> =
        Arc::new(DefaultExploreRepository::new(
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
    let real_dictionary = build_real_dictionary_executor()?;
    let dictionary_executor: Arc<dyn DictionaryRuleExecutor> = Arc::new(
        CompositeDictionaryExecutor::new(real_dictionary, Arc::new(FixtureDictionaryExecutor)),
    );
    let dictionary: Arc<dyn xy_reader_app::DictionaryRepository> = Arc::new(
        DefaultDictionaryRepository::new(rules.clone(), dictionary_executor),
    );
    let subscriptions: Arc<dyn xy_reader_app::SubscriptionRepository> =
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
    let host = ReaderSliceHost::from_parts(parts);
    Ok((host, layout, font_provider))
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

/// Phase 5 显式夹具：仅在 `XINGYUE_SLICE_SEED_SOURCES_DEMO=1` 时写入多书源演示数据，
/// 覆盖启用/停用、完整/缺失/部分规则与分组，生产默认不注入。
fn seed_source_demo_if_enabled(
    store: &Arc<SqliteReaderStore>,
    clock: &Arc<dyn Clock>,
) -> Result<(), HostError> {
    if std::env::var("XINGYUE_SLICE_SEED_SOURCES_DEMO")
        .ok()
        .as_deref()
        != Some("1")
    {
        return Ok(());
    }
    const SEEDED_KEY: &str = "bootstrap.source_demo_seeded";
    if store.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    let now_ms = clock.now_ms();
    if !store.list_book_sources()?.is_empty() {
        store.set_setting(SEEDED_KEY, "true", now_ms)?;
        return Ok(());
    }
    let rule = |url: &str| Some(format!("{{\"url\":\"{url}\"}}"));
    let make = |slug: &str,
                name: &str,
                group: &str,
                enabled: bool,
                explore_enabled: bool,
                search_url: &str,
                explore_url: &str,
                detail_rule: Option<String>,
                toc_rule: Option<String>,
                content_rule: Option<String>,
                comment: &str,
                order: i64| BookSourceDraft {
        source_url: format!("fixture://source-demo/{slug}"),
        name: name.to_string(),
        source_type: BookSourceType::Text,
        is_enabled: enabled,
        is_explore_enabled: explore_enabled,
        manual_order: order,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: now_ms,
        book_url_pattern: String::new(),
        explore_url: explore_url.to_string(),
        search_url: search_url.to_string(),
        rule_search_json: rule("https://example.com/search"),
        rule_explore_json: None,
        rule_book_info_json: detail_rule,
        rule_toc_json: toc_rule,
        rule_content_json: content_rule,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: comment.to_string(),
        variable_comment: String::new(),
        group_names: vec![group.to_string()],
    };
    let detail = || rule("https://example.com/book");
    let toc = || rule("https://example.com/toc");
    let content = || rule("https://example.com/content");
    let drafts = vec![
        make(
            "example",
            "示例书源",
            "默认书源",
            true,
            true,
            "https://example.com/api/search",
            "",
            detail(),
            toc(),
            content(),
            "正常 · 用于界面与离线验证示例",
            0,
        ),
        make(
            "local",
            "本地测试源",
            "默认书源",
            true,
            true,
            "http://127.0.0.1:8080/search",
            "http://127.0.0.1:8080/explore",
            detail(),
            toc(),
            content(),
            "本地调试 · 离线可用",
            1,
        ),
        make(
            "moxiang",
            "墨香书阁",
            "备用书源",
            true,
            true,
            "https://moxiang.example/search",
            "https://moxiang.example/explore",
            detail(),
            toc(),
            None,
            "发现分类需手动校验",
            2,
        ),
        make(
            "old",
            "旧站快照",
            "备用书源",
            false,
            false,
            "https://old.example/search",
            "https://old.example/explore",
            detail(),
            toc(),
            content(),
            "已停用 · 仅保留规则",
            3,
        ),
        make(
            "backup",
            "备用书源",
            "备用书源",
            true,
            false,
            "https://backup.example/search",
            "",
            detail(),
            toc(),
            content(),
            "低频备用源",
            4,
        ),
    ];
    for draft in &drafts {
        store.upsert_book_source_draft(draft, now_ms)?;
    }
    store.set_setting(SEEDED_KEY, "true", now_ms)?;
    Ok(())
}

/// Phase 4 显式夹具：仅在 `XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO=1` 时写入多源/多分类/多类型订阅演示数据。
/// 生产默认不注入；写入后设置标记避免重复覆盖用户后续修改。
fn seed_subscription_demo_if_enabled(
    store: &Arc<SqliteReaderStore>,
    clock: &Arc<dyn Clock>,
) -> Result<(), HostError> {
    if std::env::var("XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO")
        .ok()
        .as_deref()
        != Some("1")
    {
        return Ok(());
    }
    const SEEDED_KEY: &str = "bootstrap.subscription_demo_seeded";
    if store.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    let now_ms = clock.now_ms();
    let draft = |key: &str,
                 title: &str,
                 summary: &str,
                 kind: SubscriptionKind,
                 group: &str,
                 index: i64,
                 content: &str| FeedArticleDraft {
        article_key: format!("fixture://subscription-demo/{key}"),
        link: format!("fixture://subscription-demo/{key}"),
        sort_key: format!("{:04}", 100 - index),
        title: title.to_string(),
        summary: summary.to_string(),
        content: Some(content.to_string()),
        content_key: None,
        content_type: kind,
        cover_url: None,
        media_url: None,
        pub_date: Some("12-26".to_string()),
        published_at: Some(now_ms - index * 3_600_000),
        group_name: Some(group.to_string()),
    };
    let paragraph = "清晨的城市还没有完全醒来，窗外的光沿着屋檐慢慢落下来。案头的书翻到昨夜停下的那一页，纸面带着一点温度，也带着一点安静。\n\n把一天的开头留给阅读，是很多读者一直保持的小习惯。先读一段文章，再听一段电台，或者看几页漫画，节奏不必很快，重要的是让注意力重新回到自己身上。\n\n这份演示内容用于验证订阅双栏、动态分类、列表/网格切换、资源详情与不同内容类型的舞台占位，不代表真实订阅源数据。";

    let main_url = "fixture://subscription-demo/morning";
    store.upsert_subscription_source(
        &SubscriptionSourceDraft {
            source_url: main_url.to_string(),
            name: "晨读电台".to_string(),
            kind: SubscriptionKind::Article,
            group_names: vec![
                "推荐".to_string(),
                "视频".to_string(),
                "漫画".to_string(),
                "播客".to_string(),
            ],
        },
        now_ms,
    )?;
    if let Some(source) = store.find_subscription_source_by_url(main_url)? {
        let drafts = vec![
            draft(
                "tea",
                "清晨的第一杯茶",
                "把阅读放在一天的开头，让纸页与茶香一起慢慢展开。",
                SubscriptionKind::Article,
                "推荐",
                0,
                paragraph,
            ),
            draft(
                "video-typeset",
                "十分钟看懂纸墨排版",
                "用一段短视频的思路拆解标题、正文与留白之间的关系。",
                SubscriptionKind::Video,
                "视频",
                1,
                "视频演示条目：真实媒体播放能力尚未接入，当前仅展示占位与进度。",
            ),
            draft(
                "podcast-night",
                "夜读电台：微风与灯火",
                "睡前二十分钟，听一段关于阅读与生活的轻声讲述。",
                SubscriptionKind::Audio,
                "播客",
                2,
                "音频演示条目：真实音频播放能力尚未接入，当前仅展示封面占位与进度。",
            ),
            draft(
                "comic-cat",
                "窗边的小猫 · 第 6 话",
                "小猫在午后跳上窗台，故事从一束斜照进来的阳光开始。",
                SubscriptionKind::Comic,
                "漫画",
                3,
                "漫画演示条目：真实页图尚未接入，当前仅展示分镜占位与页进度。",
            ),
            draft(
                "winter-notes",
                "冬日读书笔记",
                "记录这个冬天读过的三本旧书，以及书页里留下的批注。",
                SubscriptionKind::Article,
                "推荐",
                4,
                paragraph,
            ),
            draft(
                "city-walk",
                "城市漫步指南",
                "从旧书店出发，沿着河岸走到傍晚亮灯的街角。",
                SubscriptionKind::Article,
                "推荐",
                5,
                paragraph,
            ),
            draft(
                "video-mountain",
                "山间慢行纪录短片",
                "雾气散开之后的山路、溪流与屋檐，构成了周末的片刻。",
                SubscriptionKind::Video,
                "视频",
                6,
                "视频演示条目：真实媒体播放能力尚未接入，当前仅展示占位与进度。",
            ),
            draft(
                "podcast-focus",
                "播客：如何整理一天的思绪",
                "把纷乱的念头写下来，再慢慢分出轻重缓急。",
                SubscriptionKind::Audio,
                "播客",
                7,
                "音频演示条目：真实音频播放能力尚未接入，当前仅展示封面占位与进度。",
            ),
            draft(
                "photo-snow",
                "雪后屋檐摄影集",
                "落雪之后的屋檐与院墙，安静得像一页没有写字的纸。",
                SubscriptionKind::Image,
                "推荐",
                8,
                "图片演示条目：真实图片资源尚未接入，当前仅展示单页占位。",
            ),
        ];
        store.apply_subscription_refresh(&source.id, &drafts, now_ms)?;
        if let Some(read_article) = store
            .list_subscription_articles(&source.id)?
            .into_iter()
            .find(|article| article.article_key == "fixture://subscription-demo/tea")
        {
            store.save_subscription_article_progress(&read_article.id, 0, true, now_ms)?;
        }
    }

    let city_url = "fixture://subscription-demo/city";
    store.upsert_subscription_source(
        &SubscriptionSourceDraft {
            source_url: city_url.to_string(),
            name: "城市漫游".to_string(),
            kind: SubscriptionKind::Article,
            group_names: vec!["城市".to_string(), "阅读".to_string()],
        },
        now_ms,
    )?;
    if let Some(source) = store.find_subscription_source_by_url(city_url)? {
        let drafts = vec![
            draft(
                "bookstore",
                "巷口的老书店",
                "推开木门，旧书的气味与窗边的光一起迎上来。",
                SubscriptionKind::Article,
                "城市",
                0,
                paragraph,
            ),
            draft(
                "weekend-list",
                "周末散步清单",
                "三处适合慢慢走的小路，以及沿途可以停下来的地方。",
                SubscriptionKind::Article,
                "阅读",
                1,
                paragraph,
            ),
            draft(
                "street-light",
                "街角光影",
                "傍晚的街道被路灯分成明暗两半，行人从中间穿过。",
                SubscriptionKind::Image,
                "城市",
                2,
                "图片演示条目：真实图片资源尚未接入，当前仅展示单页占位。",
            ),
        ];
        store.apply_subscription_refresh(&source.id, &drafts, now_ms)?;
    }

    let failed_url = "fixture://subscription-demo/fail";
    store.upsert_subscription_source(
        &SubscriptionSourceDraft {
            source_url: failed_url.to_string(),
            name: "失效订阅".to_string(),
            kind: SubscriptionKind::Article,
            group_names: vec!["旧刊".to_string()],
        },
        now_ms,
    )?;
    if let Some(source) = store.find_subscription_source_by_url(failed_url)? {
        store.record_subscription_refresh_failure(
            &source.id,
            "模拟拉取失败：源站暂时无法连接",
            now_ms,
        )?;
    }
    store.set_setting(SEEDED_KEY, "true", now_ms)?;
    Ok(())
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
        margins: xy_reader_store::EdgeInsets {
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
