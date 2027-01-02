//! 星阅桌面 UI 入口（新基线 `apps/reader-desktop`，M5-6 由 `apps/reader-slice` 改名）。
//!
//! 只保留数据目录准备、Host 装配、Shell 启动与按业务域注册 Binder；
//! 页面回调、路由与视图投影均在 `bindings/`、`navigation.rs`、`layout.rs`、`shell/` 中。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use slint::ComponentHandle as _;

use xy_reader_app::HostFixtureOptions;
use xy_reader_app::{
    AddBookmarkCommand, BookSourceEdit, LayoutSpec, PageTurnMode, ReaderSettings, ReadingError,
    ReadingTheme, SubscriptionKind, SubscriptionSourceDraft,
};
use xy_reader_app::{
    BookDetailActionState, BookDetailState, BookSourceState, BookmarkState, DictionaryState,
    DictionaryStatus, HomeState, MaintenanceState, ReaderSettingsFeature, ReaderState,
    SubscriptionArticlesState, SubscriptionReaderState, SubscriptionSourcesState,
};

mod app_state;
use app_state::{ExploreProjectionCache, SearchProjectionCache};
mod async_tasks;
mod bindings;
mod composition;
mod fixtures;
mod form_state;
mod layout;
mod log_macro;
mod navigation;
mod reader_images;
mod reader_page;
mod reader_page_prelayout;
mod reader_page_upgrade;
mod reader_render;
mod search_lane;
mod shell;
mod source_check_lane;
mod switch_enrich;
mod ui_model;

use bindings::*;

use fixtures::SampleSource;

slint::include_modules!();

use layout::LayoutClass;
use reader_page::ReaderPageGeometry;
use reader_render::ReaderPageRenderer;

use app_state::AppState;
use ui_model::WindowUiExt;

const SUB_KINDS: [SubscriptionKind; 4] = [
    SubscriptionKind::Article,
    SubscriptionKind::Audio,
    SubscriptionKind::Video,
    SubscriptionKind::Comic,
];

fn run(self_test: Option<composition::self_test::SelfTestOptions>) -> Result<(), String> {
    let run_started = std::time::Instant::now();
    // 全局单实例 + 数据根解析 + 目录锁由组合根统一处理；guard 持有到进程退出。
    let Some(runtime) = composition::prepare_process()? else {
        crate::log_warn!("星阅已在运行，已切换到现有窗口");
        return Ok(());
    };
    let dir = runtime.data_dir.clone();
    composition::logging::install(dir.clone());
    let cache_dir = runtime.cache_dir.clone();
    let storage_env_locked = runtime.env_locked;
    let storage_is_default = runtime.is_default_location;
    let _runtime = runtime;

    let window_memory = shell::load_window_memory(&dir);
    let (viewport_width, viewport_height) =
        layout::reader_viewport_size(window_memory.width(), window_memory.height());
    let source = Arc::new(SampleSource::new());
    // 仅在显式开发/验收开关下写入一次示例发现源；默认启动保持空源库空态。
    let fixture_options = HostFixtureOptions {
        seed_sample_source: std::env::var("XINGYUE_DESKTOP_SEED_SAMPLE").ok().as_deref()
            == Some("1"),
    };
    let (host, page_layout, font_provider, proxy_handle, browser_assist, image_assets) =
        composition::open_with_viewport_and_fixture_options(
            dir.join("reader-desktop.db"),
            &cache_dir,
            source.clone(),
            "reader-desktop-ui",
            viewport_width,
            viewport_height,
            fixture_options,
        )
        .map_err(|error| format!("打开阅读切片存储失败：{error}"))?;
    let mut host = host.with_app_version(env!("CARGO_PKG_VERSION"));
    // 视图模式来自已加载设置：启动即按实际视图（含双页/窄宽回退/滚动）同步排版视口。
    let (viewport_width, viewport_height) = {
        let settings = host.settings().current();
        layout::reader_viewport_for_settings(
            window_memory.width(),
            window_memory.height(),
            settings.view_mode,
            settings.page_turn_mode,
        )
        .0
    };
    host.update_reader_viewport(viewport_width, viewport_height);
    host.ensure_sample_book()
        .map_err(|error| format!("初始化示例书失败：{error}"))?;
    let reader_test_book_id = match host.bookshelf_mut().load() {
        xy_reader_app::BookshelfState::Ready(items) => items.first().map(|item| item.id.clone()),
        _ => None,
    };
    // CHAIN-02：远程封面下载共用一个网络适配器，实际请求在 AsyncTasks 后台线程执行。
    let cover_client = xy_reader_net::NetClient::new_with_proxy(
        xy_reader_net::NetConfig::source_compat(),
        Arc::new(xy_reader_net::MemoryCookieStore::new()),
        proxy_handle.clone(),
    )
    .map_err(|error| format!("初始化封面网络客户端失败：{error}"))?
    .with_challenge_solver(browser_assist.solver());
    let cover_http = Arc::new(
        xy_reader_net::NetHttpFetcher::new(cover_client)
            .map_err(|error| format!("初始化封面网络适配器失败：{error}"))?,
    );

    let layout_class = LayoutClass::from_width(window_memory.width());
    let window = shell::create_window(layout_class, &window_memory)?;
    let window_created_ms = run_started.elapsed().as_secs_f64() * 1000.0;
    let (font_event_tx, font_event_rx) = std::sync::mpsc::channel();
    let downloads = Arc::new(
        composition::downloads::DownloadCoordinator::new(composition::tier::low_memory_tier())
            .map_err(|error| format!("初始化下载协调线程失败：{error}"))?,
    );
    let (search_lane, search_events) = search_lane::SearchLane::new()?;
    let (source_check_lane, source_check_events) = source_check_lane::SourceCheckLane::new()?;
    let (switch_enrich_pool, switch_enrich_events) = switch_enrich::SwitchEnrichPool::new()?;
    let state = Rc::new(RefCell::new(AppState {
        host,
        tasks: async_tasks::AsyncTasks::new(),
        downloads,
        generations: Default::default(),
        import_busy: false,
        source_import_busy: false,
        source_import_status: String::new(),
        source_import_selected_file: String::new(),
        cover_cache: Default::default(),
        cover_versions: Default::default(),
        cover_cache_dir: cache_dir.clone(),
        cover_inflight: 0,
        cover_http,
        image_assets,
        reader_images: Default::default(),
        reader_image_chapter: None,
        reader_image_cancel: xy_reader_app::SourceCancel::new(),
        reader_image_generation: 0,
        reader_image_errors: Vec::new(),
        proxy: proxy_handle,
        browser_assist,
        reader_search_text: None,
        shelf_ids: Vec::new(),
        shelf_pinned: Vec::new(),
        search_detail_keys: Vec::new(),
        search_all_results: Vec::new(),
        explore_projection: ExploreProjectionCache::new(),
        search_projection: None,
        search_group_map_cache: None,
        search_history_sig: None,
        search_groups_sig: None,
        search_history: Vec::new(),
        search_exact: false,
        search_group: "全部".to_string(),
        search_lane,
        search_events,
        source_check_lane,
        source_check_events,
        source_check_generation: 0,
        source_model: None,
        switch_enrich_pool,
        switch_enrich_events,
        search_started_at: None,
        layout_class,
        explore_grid_view: false,
        detail_key: None,
        detail_book_id: None,
        detail_from_home: false,
        detail_origin: None,
        search_detail: false,
        sub_has_articles: false,
        sub_has_reader: false,
        shelf_groups: Vec::new(),
        active_group_code: "all".to_string(),
        shelf_info_book_id: None,
        shelf_switch_keys: Vec::new(),
        book_switch_menu_options: 11,
        switch_candidate_model: None,
        book_switch_options: 163,
        book_switch_verify_running: false,
        book_switch_verify_inflight: false,
        book_switch_verify_done: 0,
        book_switch_verify_ok: 0,
        book_switch_verify_status: std::collections::HashMap::new(),
        book_switch_group_draft: None,
        book_switch_group_filter: Default::default(),
        sub_source_ids: Vec::new(),
        sub_article_ids: Vec::new(),
        sub_active_source_name: String::new(),
        sub_active_article_id: None,
        sub_images: Default::default(),
        sub_source_filter: 0,
        sub_source_query: String::new(),
        sub_active_category: "全部".to_string(),
        sub_grid_view: false,
        sub_resource_limit: 4,
        home_book_ids: Vec::new(),
        home_record_book_ids: Vec::new(),
        home_recommendation_keys: Vec::new(),
        routes: Default::default(),
        overlays: Default::default(),
        toc_reversed: false,
        reader_page_renderer: ReaderPageRenderer::new(page_layout),
        reader_page_upgrade_timer: None,
        prelayout_key: None,
        reader_page_geometry: ReaderPageGeometry::default(),
        reader_page_geometry_right: ReaderPageGeometry::default(),
        reader_selection: None,
        reader_selection_anchor: 0,
        reader_selection_side: 0,
        reader_layout_viewport: (viewport_width, viewport_height),
        reader_scroll_y: 0.0,
        reader_scroll_max: 0.0,
        reader_scroll_total_height: 0.0,
        reader_scroll_viewport_height: 0.0,
        reader_scroll_active: false,
        reader_scroll_chapter: None,
        reader_scroll_chapter_index: None,
        reader_scroll_layout_fp: 0,
        reader_scroll_synced_offset: 0,
        reader_scroll_last_save_ms: 0,
        reader_scroll_render_timer: None,
        reader_scroll_render_pending: false,
        font_provider,
        font_progress: std::collections::HashMap::new(),
        font_event_tx,
        font_event_rx,
        reader_chrome_visible: false,
        reader_settings_page: 0,
        reader_search_query: String::new(),
        reader_search_results: Vec::new(),
        reader_log_entries: Vec::new(),
        reader_cache_book_id: None,
        reader_cache_range_mode: 0,
        reader_cache_start_index: None,
        reader_cache_end_index: None,
        reader_cache_task_error: None,
        reader_cache_task_was_busy: false,
        maintenance_category: 0,
        storage_location: dir.clone(),
        storage_env_locked,
        storage_is_default,
        storage_error: None,
        storage_message: None,
        reader_exit_armed_until: None,
        last_reader_book_id: None,
        source_baseline: None,
        source_rules: None,
        rule_baseline: None,
        explore_form_baseline: None,
        explore_editing_source_id: None,
        pending_confirm: None,
    }));
    let initial_books = shelf_items(&mut state.borrow_mut())?;
    // 首次启动也按窗口宽度/布局/封面模式计算列数，写入书架行模型（XY-SPEC-003 v2.3）。
    let (initial_width, initial_show_covers) = {
        let borrowed = state.borrow();
        (
            crate::shell::logical_window_size(&window).0,
            borrowed.host.appearance().show_covers(),
        )
    };
    let initial_columns = crate::bindings::row_grid::shelf_columns(
        initial_width,
        layout_class.code(),
        initial_show_covers,
    );
    crate::bindings::set_shelf_rows(&window, initial_books, initial_columns);
    if let Some(group_error) = refresh_groups_view(&state, &window) {
        window.set_shelf_error(group_error.into());
    }
    sync_font_catalog(&state, &window);
    install_font_callbacks(&state, &window);
    install_appearance_callbacks(&state, &window);
    install_bookshelf_callbacks(&state, &window);
    install_reader_callbacks(&state, &window);
    install_settings_callbacks(&state, &window);
    install_reader_cache_settings_callbacks(&state, &window);
    install_reader_cache_task_callbacks(&state, &window);
    install_storage_settings_callbacks(&state, &window);
    install_bookmark_callbacks(&state, &window);
    install_book_switch_callbacks(&state, &window);
    install_search_callbacks(&state, &window);
    install_book_detail_callbacks(&state, &window);
    install_source_callbacks(&state, &window);
    install_source_check_callbacks(&state, &window);
    install_import_book_callbacks(&state, &window);
    install_subscription_callbacks(&state, &window);
    install_home_callbacks(&state, &window);
    install_rule_callbacks(&state, &window);
    install_maintenance_callbacks(&state, &window);
    install_network_settings_callbacks(&state, &window);
    install_confirm_callbacks(&state, &window);
    install_explore_callbacks(&state, &window);

    // UI 主线程轮询后台在线任务完成回调；定时器由本函数栈帧持有直到窗口退出。
    let _task_timer = async_tasks::install_task_polling(state.clone(), &window);
    // 字体下载/导入后台事件回到 UI 线程刷新目录与应用字体；定时器同样持有到窗口退出。
    let _font_event_timer = install_font_event_poll(state.clone(), &window);
    let _reader_cache_timer = install_reader_cache_task_poll(state.clone(), &window);

    // 平台 Shell 接管关窗前的进度保存、窗口尺寸记忆、快捷键与尺寸观察。
    shell::install_shortcut_handlers(state.clone(), &window);
    shell::install_close_handler(state.clone(), &window, window_memory.clone(), dir.clone());
    let _window_observer = shell::install_window_observer(state.clone(), &window, &window_memory);

    // 启动时把持久化设置同步到窗口，保证重启后主题/字号/行距/翻页模式一致。
    {
        let borrowed = state.borrow();
        apply_settings_to_window(&window, borrowed.host.settings().current());
    }
    // 启动时把持久化外观投影到根主题与设置控件（与阅读设置互不覆盖）。
    apply_appearance_to_window(&state, &window);
    refresh_network_settings_surface(&state, &window);
    // 重启恢复上次路由与最小上下文（无效目标回落书架并提示）。
    restore_navigation(&state, &window, &window_memory.saved_navigation());
    sync_route_projection(&state, &window);
    sync_reader_overlays(&state, &window);
    crate::bindings::shelf_covers::schedule_pending_covers(&state, &window);

    // 显式 --self-test startup：窗口首帧就绪后写报告并退出；未传参数时保持正常行为。
    // 显式 --self-test reader --window：通过现有阅读打开链路进入示例书并执行窗口断言。
    let window_reader_selftest =
        matches!(&self_test, Some(opts) if opts.scenario == "reader" && opts.window);
    if window_reader_selftest {
        let book_id = reader_test_book_id
            .clone()
            .ok_or_else(|| "初始化示例书失败：sample_book_missing".to_string())?;
        bindings::open_reading_async(
            &state,
            &window,
            bindings::ReaderOpenTarget::Resume(&book_id),
            false,
            move |result, _state, window| {
                if let Err(error) = result {
                    window.set_shelf_error(format!("打开书籍失败：{error}").into());
                }
            },
        );
    }
    let window_discover_shelf_selftest =
        matches!(&self_test, Some(opts) if opts.scenario == "discover-shelf" && opts.window);
    if window_discover_shelf_selftest {
        // 可见窗口 discover-shelf 自测：先经既有 UI 回调进入发现页，由定时器驱动选源与视图切换。
        window.global::<ExploreUi>().invoke_navigate_discover();
    }
    let _self_test_timer = match &self_test {
        Some(opts) if opts.scenario == "startup" => {
            Some(composition::self_test::schedule_window_startup_exit(
                opts.clone(),
                state.clone(),
                &window,
                run_started,
                window_created_ms,
            ))
        }
        Some(opts) if opts.scenario == "reader" && opts.window => {
            Some(composition::self_test::schedule_window_reader_exit(
                opts.clone(),
                state.clone(),
                &window,
                run_started,
                window_created_ms,
            ))
        }
        Some(opts) if opts.scenario == "discover-shelf" && opts.window => {
            Some(composition::self_test::schedule_window_discover_shelf_exit(
                opts.clone(),
                state.clone(),
                &window,
                run_started,
                window_created_ms,
            ))
        }
        Some(opts) if opts.scenario == "search-results" && opts.window => {
            Some(composition::self_test::schedule_window_search_results_exit(
                opts.clone(),
                state.clone(),
                &window,
                run_started,
                window_created_ms,
            ))
        }
        _ => None,
    };

    window.run().map_err(|error| error.to_string())
}

fn main() {
    let self_test = match composition::self_test::parse_args(std::env::args().skip(1)) {
        Ok(composition::self_test::CliOutcome::Normal) => None,
        Ok(composition::self_test::CliOutcome::SelfTest(opts)) => Some(opts),
        Err(_) => std::process::exit(composition::self_test::EXIT_INVALID_ARGS),
    };
    if let Some(opts) = self_test {
        let window_selftest = opts.window
            && matches!(
                opts.scenario.as_str(),
                "reader" | "discover-shelf" | "search-results"
            );
        if window_selftest {
            // 窗口自测需在 run() 装配 Host/读取种子开关前生效数据目录与夹具开关。
            composition::self_test::apply_self_test_env(&opts);
        }
        if opts.scenario != "startup" && !window_selftest {
            let code = composition::self_test::run_headless(opts);
            std::process::exit(code);
        }
        let opts_for_error = opts.clone();
        if run(Some(opts)).is_err() {
            composition::self_test::write_early_failure(&opts_for_error, "startup_failed");
            composition::logging::flush();
            std::process::exit(composition::self_test::EXIT_FAIL);
        }
        // 定时器回调正常会直接退出；若事件循环提前返回且报告未落盘，按失败处理。
        if !opts_for_error.report_dir.join("report.json").is_file() {
            composition::self_test::write_early_failure(&opts_for_error, "startup_exited_early");
            composition::logging::flush();
            std::process::exit(composition::self_test::EXIT_FAIL);
        }
        std::process::exit(composition::self_test::EXIT_PASS);
    }
    if let Err(error) = run(None) {
        crate::log_warn!("星阅阅读切片启动失败：{error}");
    }
}
