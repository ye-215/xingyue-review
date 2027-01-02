//! 桌面应用自测入口（XY-PLAN-038 WP2）：仅显式 `--self-test` 参数启用。
//!
//! 参数解析、场景驱动与报告/日志写入都在组合根内完成；`bindings` 不直接做文件 I/O（ARCH-BINDER-001）。
//! 场景优先复用现有 Host/Feature/Binder 能力，不复制业务逻辑；报告不写入书源 URL、规则正文、
//! 凭据或完整本地用户路径。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use slint::ComponentHandle as _;
use slint::Model as _;
use xy_reader_app::{
    BookshelfState, ExploreStatus, HostFixtureOptions, PageTurnMode, ReaderSliceHost, ReaderStatus,
    ReadingTheme, SearchState,
};

use crate::app_state::AppState;
use crate::fixtures::SampleSource;
use crate::layout::LayoutClass;
use crate::navigation::Route;
use crate::ui_model::WindowUiExt;
use crate::{ExploreUi, MaintenanceUi, SearchUi, ShelfUi, Theme};

mod wp3;

pub(crate) const SCENARIOS: [&str; 10] = [
    "startup",
    "reader",
    "discover-shelf",
    "search-results",
    "search-switch",
    "import-source-cover",
    "webview2",
    "low-memory",
    "external-smoke",
    "external-stress",
];

pub(crate) const EXIT_PASS: i32 = 0;
pub(crate) const EXIT_FAIL: i32 = 1;
pub(crate) const EXIT_INVALID_ARGS: i32 = 2;

#[derive(Debug, Clone)]
pub(crate) struct SelfTestOptions {
    pub(crate) scenario: String,
    pub(crate) report_dir: std::path::PathBuf,
    pub(crate) data_dir: Option<std::path::PathBuf>,
    pub(crate) perf: bool,
    pub(crate) window: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum CliOutcome {
    Normal,
    SelfTest(SelfTestOptions),
}

/// 解析命令行；未出现 `--self-test` 时保持原有正常启动行为（忽略其他参数）。
pub(crate) fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<CliOutcome, String> {
    let args: Vec<String> = args.into_iter().collect();
    let Some(index) = args.iter().position(|arg| arg == "--self-test") else {
        return Ok(CliOutcome::Normal);
    };
    let scenario = args
        .get(index + 1)
        .filter(|value| !value.starts_with("--"))
        .cloned()
        .ok_or_else(|| "missing value for --self-test".to_string())?;
    if !SCENARIOS.contains(&scenario.as_str()) {
        return Err(format!("unsupported self-test scenario: {scenario}"));
    }
    let mut report_dir: Option<std::path::PathBuf> = None;
    let mut data_dir: Option<std::path::PathBuf> = None;
    let mut perf = false;
    let mut window = false;
    let mut cursor = 0usize;
    while cursor < args.len() {
        let arg = args[cursor].as_str();
        if arg == "--self-test" {
            cursor += 2;
            continue;
        }
        match arg {
            "--report-dir" => {
                let value = args
                    .get(cursor + 1)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or_else(|| "missing value for --report-dir".to_string())?;
                report_dir = Some(std::path::PathBuf::from(value));
                cursor += 2;
            }
            "--data-dir" => {
                let value = args
                    .get(cursor + 1)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or_else(|| "missing value for --data-dir".to_string())?;
                data_dir = Some(std::path::PathBuf::from(value));
                cursor += 2;
            }
            "--perf" => {
                perf = true;
                cursor += 1;
            }
            "--window" => {
                window = true;
                cursor += 1;
            }
            other => return Err(format!("unknown self-test argument: {other}")),
        }
    }
    let report_dir = report_dir.ok_or_else(|| "missing required --report-dir".to_string())?;
    Ok(CliOutcome::SelfTest(SelfTestOptions {
        scenario,
        report_dir,
        data_dir,
        perf,
        window,
    }))
}

fn checkpoint(scenario: &str, step: &str, result: &str, duration_ms: u64, error: Option<&str>) {
    let message = match error {
        Some(error) => format!(
            "[test] scenario={scenario} step={step} result={result} duration_ms={duration_ms} error={error}"
        ),
        None => format!(
            "[test] scenario={scenario} step={step} result={result} duration_ms={duration_ms}"
        ),
    };
    crate::composition::logging::info(message);
}

fn ms_u64(duration: Duration) -> u64 {
    duration.as_millis().min(u128::from(u64::MAX)) as u64
}

fn ms_f64(duration: Duration) -> f64 {
    (duration.as_secs_f64() * 1000.0 * 1000.0).round() / 1000.0
}

fn percentile(sorted: &[f64], percent: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = ((percent / 100.0) * sorted.len() as f64).ceil() as usize;
    let index = rank.saturating_sub(1).min(sorted.len() - 1);
    Some(sorted[index])
}

fn metric_json(name: &str, unit: &str, samples: Vec<f64>, note: &str) -> Value {
    let mut sorted = samples.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50 = percentile(&sorted, 50.0);
    let p95 = percentile(&sorted, 95.0);
    json!({
        "name": name,
        "unit": unit,
        "samples": samples,
        "p50": p50,
        "p95": p95,
        "note": note,
    })
}

fn platform_scale_percent() -> Value {
    match xy_reader_platform::primary_work_area() {
        Some(area) => json!((area.scale_factor * 100.0).round() as i64),
        None => Value::Null,
    }
}

fn webview2_runtime() -> &'static str {
    if xy_reader_platform::browser::assist::webview2_runtime_available() {
        "present"
    } else {
        "missing"
    }
}

fn windows_version() -> String {
    std::env::var("XINGYUE_TEST_WINDOWS_VERSION")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn new_run_id(scenario: &str) -> String {
    format!(
        "{}-{}-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S"),
        std::process::id(),
        scenario
    )
}

struct ScenarioRun {
    scenario: String,
    perf: bool,
    started: Instant,
    steps: Vec<Value>,
    metrics: Vec<Value>,
    last_duration_ms: f64,
    failed: bool,
    skipped: bool,
    theme: Option<String>,
    font_scale: Option<f64>,
    facts: Map<String, Value>,
}

impl ScenarioRun {
    fn new(opts: &SelfTestOptions) -> Self {
        Self::with_start(opts, Instant::now())
    }

    fn with_start(opts: &SelfTestOptions, started: Instant) -> Self {
        Self {
            scenario: opts.scenario.clone(),
            perf: opts.perf,
            started,
            steps: Vec::new(),
            metrics: Vec::new(),
            last_duration_ms: 0.0,
            failed: false,
            skipped: false,
            theme: None,
            font_scale: None,
            facts: Map::new(),
        }
    }

    fn elapsed_ms(&self) -> u64 {
        ms_u64(self.started.elapsed())
    }

    fn check<T, F>(&mut self, name: &str, f: F) -> Result<T, &'static str>
    where
        F: FnOnce() -> Result<T, &'static str>,
    {
        let step_start = Instant::now();
        let result = f();
        let duration = step_start.elapsed();
        let duration_ms = ms_u64(duration);
        let duration_f = ms_f64(duration);
        self.last_duration_ms = duration_f;
        match result {
            Ok(value) => {
                checkpoint(&self.scenario, name, "pass", duration_ms, None);
                self.steps.push(json!({
                    "name": name,
                    "result": "pass",
                    "duration_ms": duration_ms,
                    "error": null,
                }));
                Ok(value)
            }
            Err(error) => {
                checkpoint(&self.scenario, name, "fail", duration_ms, Some(error));
                self.steps.push(json!({
                    "name": name,
                    "result": "fail",
                    "duration_ms": duration_ms,
                    "error": error,
                }));
                self.failed = true;
                Err(error)
            }
        }
    }

    fn add_metric(&mut self, name: &str, note: &str) {
        if !self.perf {
            return;
        }
        let sample = self.last_duration_ms;
        self.metrics
            .push(metric_json(name, "ms", vec![sample], note));
    }

    fn add_metric_sample(&mut self, name: &str, sample: f64, note: &str) {
        if self.perf {
            self.metrics
                .push(metric_json(name, "ms", vec![sample], note));
        }
    }

    fn step(&mut self, name: &str, result: &str, duration_ms: u64, error: Option<&str>) {
        checkpoint(&self.scenario, name, result, duration_ms, error);
        self.steps.push(json!({
            "name": name,
            "result": result,
            "duration_ms": duration_ms,
            "error": error,
        }));
        if result == "fail" {
            self.failed = true;
        }
    }

    fn skip_step(&mut self, name: &str, error: &str) {
        self.step(name, "skip", 0, Some(error));
    }

    fn set_fact(&mut self, key: &str, value: Value) {
        self.facts.insert(key.to_string(), value);
    }

    fn result(&self) -> &'static str {
        if self.failed {
            "fail"
        } else if self.skipped {
            "skip"
        } else {
            "pass"
        }
    }

    fn to_report(&self, run_id: &str) -> Value {
        let mut report = json!({
            "schema_version": 1,
            "run_id": run_id,
            "app_version": env!("CARGO_PKG_VERSION"),
            "commit": env!("XINGYUE_BUILD_COMMIT"),
            "scenario": self.scenario,
            "windows_version": windows_version(),
            "arch": std::env::consts::ARCH,
            "scale_percent": platform_scale_percent(),
            "webview2_runtime": webview2_runtime(),
            "started_at": chrono::Local::now().to_rfc3339(),
            "duration_ms": self.elapsed_ms(),
            "result": self.result(),
            "repeat": 1,
            "performance": self.perf,
            "theme": self.theme,
            "font_scale": self.font_scale,
            "steps": self.steps,
            "metrics": self.metrics,
            "artifacts": ["report.json", "logs/xingyue.log"],
            "manual_items": [],
        });
        if let Some(obj) = report.as_object_mut() {
            for (key, value) in &self.facts {
                obj.insert(key.clone(), value.clone());
            }
        }
        report
    }
}

fn theme_label(theme: ReadingTheme) -> &'static str {
    match theme {
        ReadingTheme::Paper => "paper",
        ReadingTheme::EyeCare => "eyecare",
        ReadingTheme::Bean => "bean",
        ReadingTheme::Dark => "dark",
    }
}

fn capture_ui_context(host: &ReaderSliceHost, run: &mut ScenarioRun) {
    let current = host.settings().current().clone();
    let default_font = xy_reader_model::reader::DEFAULT_FONT_SIZE_PX;
    run.theme = Some(theme_label(current.reading_theme).to_string());
    run.font_scale = Some((((current.font_size_px / default_font) * 100.0).round() / 100.0) as f64);
}

fn write_report(report_dir: &std::path::Path, report: &Value) -> Result<(), String> {
    std::fs::create_dir_all(report_dir).map_err(|_| "report_dir_create_failed".to_string())?;
    let path = report_dir.join("report.json");
    let text =
        serde_json::to_string_pretty(report).map_err(|_| "report_encode_failed".to_string())?;
    std::fs::write(&path, format!("{text}\n")).map_err(|_| "report_write_failed".to_string())
}

/// 启动阶段错误（单实例/数据目录/窗口创建等）的脱敏失败报告；不含原始错误文本与路径。
pub(crate) fn write_early_failure(opts: &SelfTestOptions, category: &str) {
    let run = ScenarioRun::new(opts);
    let mut value = run.to_report(&new_run_id(&opts.scenario));
    if let Some(steps) = value.get_mut("steps").and_then(Value::as_array_mut) {
        steps.push(json!({
            "name": "process_ready",
            "result": "fail",
            "duration_ms": run.elapsed_ms(),
            "error": category,
        }));
    }
    if let Some(obj) = value.as_object_mut() {
        obj.insert("result".into(), json!("fail"));
    }
    let _ = write_report(&opts.report_dir, &value);
}

pub(crate) fn apply_self_test_env(opts: &SelfTestOptions) {
    if let Some(data_dir) = &opts.data_dir {
        std::env::set_var(xy_reader_platform::DATA_DIR_ENV, data_dir);
    }
    if opts.scenario == "low-memory" {
        std::env::set_var(crate::composition::tier::LOW_MEMORY_ENV, "1");
    }
    if opts.scenario == "discover-shelf" {
        std::env::set_var("XINGYUE_DESKTOP_SEED_SAMPLE", "1");
    }
}

type OpenedHost = (
    ReaderSliceHost,
    Arc<xy_reader_text::TextChapterLayout>,
    Arc<crate::composition::font_provider::RegistryFontProvider>,
    xy_reader_net::ProxyHandle,
    crate::composition::browser_assist::BrowserAssistHandle,
    Arc<dyn xy_reader_app::ImageAssetPort>,
);

fn open_host(
    data_dir: &std::path::Path,
    cache_dir: &std::path::Path,
    seed_sample_source: bool,
) -> Result<OpenedHost, xy_reader_app::HostError> {
    let source = Arc::new(SampleSource::new());
    crate::composition::open_with_viewport_and_fixture_options(
        data_dir.join("reader-desktop.db"),
        cache_dir,
        source,
        "reader-desktop-selftest",
        720.0,
        520.0,
        HostFixtureOptions { seed_sample_source },
    )
}

fn sample_book_id(host: &mut ReaderSliceHost) -> Result<String, &'static str> {
    let state = host.bookshelf_mut().load();
    match state {
        BookshelfState::Ready(items) => items
            .into_iter()
            .next()
            .map(|item| item.id.clone())
            .ok_or("shelf_empty"),
        BookshelfState::Empty => Err("shelf_empty"),
        _ => Err("shelf_not_ready"),
    }
}

fn scenario_startup_headless(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    run.check("settings_loaded", || {
        host.settings_mut()
            .load()
            .map(|_| ())
            .map_err(|_| "settings_load_failed")
    })?;
    run.check("sample_book_ready", || {
        host.ensure_sample_book()
            .map_err(|_| "sample_book_failed")?;
        let id = sample_book_id(host)?;
        if id.is_empty() {
            return Err("sample_book_missing");
        }
        Ok(())
    })?;
    run.check("shelf_projection", || {
        let state = host.bookshelf_mut().load();
        match state {
            BookshelfState::Ready(items) if !items.is_empty() => Ok(()),
            _ => Err("shelf_not_ready"),
        }
    })?;
    if run.perf {
        run.add_metric(
            "shelf_projection",
            "Host 书架加载投影（单样本，脚本 -Perf 汇总）",
        );
    }
    Ok(())
}

fn scenario_reader(host: &mut ReaderSliceHost, run: &mut ScenarioRun) -> Result<(), &'static str> {
    host.update_reader_viewport(720.0, 520.0);
    let book_id = run.check("reader_prepare", || {
        host.ensure_sample_book()
            .map_err(|_| "sample_book_failed")?;
        sample_book_id(host)
    })?;
    let status = run.check("reader_open", || {
        let status = host.reader_mut().open(&book_id);
        if status == ReaderStatus::Ready {
            Ok(status)
        } else {
            Err("reader_not_ready")
        }
    })?;
    let _ = status;
    run.check("reader_layout_ready", || {
        let reader = host.reader();
        let has_content = reader.content().is_some();
        let has_layout = reader.layout().is_some();
        let pages = reader.page_count();
        if has_content && has_layout && pages > 0 {
            Ok(())
        } else {
            Err("reader_layout_missing")
        }
    })?;
    run.check("reader_page_turn", || {
        let before_page = host.reader().page();
        let before_chapter = host.reader().snapshot().chapter_index;
        let moved = host.reader_mut().next_page();
        let after_page = host.reader().page();
        let after_chapter = host.reader().snapshot().chapter_index;
        if moved && (after_page != before_page || after_chapter != before_chapter) {
            Ok(())
        } else if !moved && host.reader().page_count() == 1 {
            // 单页场景退化为翻章检查；仍必须产生状态变化。
            if after_chapter != before_chapter {
                Ok(())
            } else {
                Err("page_turn_no_effect")
            }
        } else {
            Err("page_turn_failed")
        }
    })?;
    if run.perf {
        run.add_metric("reader_page_turn", "单页翻页耗时（单样本）");
    }
    run.check("reader_theme_apply", || {
        host.settings_mut()
            .set_reading_theme(ReadingTheme::Dark)
            .map_err(|_| "theme_set_failed")?;
        if !host.sync_reader_settings() {
            return Err("theme_apply_failed");
        }
        if host.settings().current().reading_theme != ReadingTheme::Dark {
            return Err("theme_not_applied");
        }
        Ok(())
    })?;
    if run.perf {
        run.add_metric("reader_theme_apply", "阅读主题应用并重排（单样本）");
    }
    run.check("reader_theme_restore", || {
        host.settings_mut()
            .set_reading_theme(ReadingTheme::Paper)
            .map_err(|_| "theme_set_failed")?;
        if host.sync_reader_settings() {
            Ok(())
        } else {
            Err("theme_restore_failed")
        }
    })?;
    run.check("reader_font_scale", || {
        host.settings_mut()
            .set_font_size(22.0)
            .map_err(|_| "font_set_failed")?;
        if !host.sync_reader_settings() {
            return Err("font_apply_failed");
        }
        if (host.settings().current().font_size_px - 22.0).abs() < f32::EPSILON {
            Ok(())
        } else {
            Err("font_not_applied")
        }
    })?;
    run.check("reader_resize", || {
        if host.update_reader_viewport(640.0, 480.0) {
            Ok(())
        } else {
            Err("viewport_apply_failed")
        }
    })?;
    run.check("reader_scroll_mode", || {
        host.settings_mut()
            .set_page_turn_mode(PageTurnMode::Scroll)
            .map_err(|_| "turn_mode_set_failed")?;
        if !host.sync_reader_settings() {
            return Err("scroll_apply_failed");
        }
        if host.settings().current().page_turn_mode == PageTurnMode::Scroll {
            Ok(())
        } else {
            Err("scroll_not_applied")
        }
    })?;
    Ok(())
}

fn scenario_discover_shelf(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    run.check("discover_load", || {
        let state = host.explore_mut().load();
        match state.entries_status {
            ExploreStatus::Ready | ExploreStatus::Empty => Ok(()),
            _ => Err("discover_load_failed"),
        }
    })?;
    if run.perf {
        run.add_metric("discover_load", "发现页源列表加载（单样本）");
    }
    run.check("discover_source_present", || {
        let state = host.explore().snapshot();
        if state.entries.is_empty() {
            Err("discover_fixture_source_missing")
        } else {
            Ok(())
        }
    })?;
    run.check("shelf_projection", || {
        host.ensure_sample_book()
            .map_err(|_| "sample_book_failed")?;
        let state = host.bookshelf_mut().load();
        match state {
            BookshelfState::Ready(items) if !items.is_empty() => Ok(()),
            _ => Err("shelf_not_ready"),
        }
    })?;
    if run.perf {
        run.add_metric("shelf_projection", "书架加载投影（单样本）");
    }
    run.check("shelf_columns_breakpoints", || {
        let compact = LayoutClass::from_width(520.0);
        let expanded = LayoutClass::from_width(1050.0);
        let compact_cards = crate::bindings::row_grid::shelf_columns(520.0, compact.code(), true);
        let compact_rows = crate::bindings::row_grid::shelf_columns(520.0, compact.code(), false);
        let wide_cards = crate::bindings::row_grid::shelf_columns(1440.0, expanded.code(), true);
        let wide_rows = crate::bindings::row_grid::shelf_columns(1440.0, expanded.code(), false);
        if compact_cards >= 1
            && compact_rows >= 1
            && wide_cards > compact_cards
            && wide_rows > compact_rows
        {
            Ok(())
        } else {
            Err("shelf_columns_breakpoint_failed")
        }
    })?;
    run.check("discover_columns_in_range", || {
        let compact = LayoutClass::from_width(520.0);
        let wide = LayoutClass::from_width(1440.0);
        let grid = crate::bindings::row_grid::explore_columns(
            1440.0,
            wide.code(),
            crate::navigation::Route::ExploreBooks,
            true,
        );
        let list = crate::bindings::row_grid::explore_columns(
            1440.0,
            wide.code(),
            crate::navigation::Route::ExploreBooks,
            false,
        );
        let narrow = crate::bindings::row_grid::explore_columns(
            520.0,
            compact.code(),
            crate::navigation::Route::ExploreBooks,
            false,
        );
        if grid >= 1 && list >= 1 && narrow == 1 {
            Ok(())
        } else {
            Err("discover_columns_failed")
        }
    })?;
    Ok(())
}

fn scenario_low_memory(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    run.check("low_memory_tier", || {
        if crate::composition::tier::low_memory_tier() {
            Ok(())
        } else {
            Err("low_memory_tier_inactive")
        }
    })?;
    let book_id = run.check("low_memory_shelf", || {
        host.ensure_sample_book()
            .map_err(|_| "sample_book_failed")?;
        let state = host.bookshelf_mut().load();
        match state {
            BookshelfState::Ready(items) if !items.is_empty() => sample_book_id(host),
            _ => Err("shelf_not_ready"),
        }
    })?;
    run.check("low_memory_reader", || {
        host.update_reader_viewport(720.0, 520.0);
        let status = host.reader_mut().open(&book_id);
        if status != ReaderStatus::Ready {
            return Err("reader_not_ready");
        }
        if host.reader().page_count() == 0 {
            return Err("reader_layout_missing");
        }
        Ok(())
    })?;
    run.check("low_memory_search", || {
        let state = host.search_mut().search("星阅").clone();
        match state {
            SearchState::Empty | SearchState::Ready(_) => Ok(()),
            _ => Err("search_not_settled"),
        }
    })?;
    Ok(())
}

fn run_headless_scenario(
    opts: &SelfTestOptions,
    cache_dir: &std::path::Path,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    let seed_sample_source = opts.scenario == "discover-shelf";
    let open_start = Instant::now();
    let opened = open_host(
        &opts
            .data_dir
            .clone()
            .unwrap_or_else(|| cache_dir.to_path_buf()),
        cache_dir,
        seed_sample_source,
    );
    let opened = match opened {
        Ok(opened) => {
            let duration_ms = ms_u64(open_start.elapsed());
            checkpoint(&run.scenario, "host_open", "pass", duration_ms, None);
            run.steps.push(json!({
                "name": "host_open",
                "result": "pass",
                "duration_ms": duration_ms,
                "error": null,
            }));
            opened
        }
        Err(_) => {
            let duration_ms = ms_u64(open_start.elapsed());
            checkpoint(
                &run.scenario,
                "host_open",
                "fail",
                duration_ms,
                Some("host_open_failed"),
            );
            run.steps.push(json!({
                "name": "host_open",
                "result": "fail",
                "duration_ms": duration_ms,
                "error": "host_open_failed",
            }));
            run.failed = true;
            return Err("host_open_failed");
        }
    };
    let (host, _page_layout, _font_provider, _proxy_handle, _browser_assist, _image_assets) =
        opened;
    let mut host = host.with_app_version(env!("CARGO_PKG_VERSION"));
    capture_ui_context(&host, run);
    match opts.scenario.as_str() {
        "startup" => scenario_startup_headless(&mut host, run),
        "reader" => scenario_reader(&mut host, run),
        "discover-shelf" => scenario_discover_shelf(&mut host, run),
        "search-switch" => wp3::scenario_search_switch(&mut host, run),
        "import-source-cover" => wp3::scenario_import_source_cover(&mut host, cache_dir, run),
        "webview2" => wp3::scenario_webview2(run),
        "low-memory" => scenario_low_memory(&mut host, run),
        "external-smoke" => wp3::scenario_external(&mut host, run, false),
        "external-stress" => wp3::scenario_external(&mut host, run, true),
        _ => Err("unsupported_scenario"),
    }
}

fn finish_and_write(opts: &SelfTestOptions, run: &ScenarioRun, extra_metric: Option<Value>) -> i32 {
    let mut report = run.to_report(&new_run_id(&opts.scenario));
    if let Some(metric) = extra_metric {
        if let Some(metrics) = report.get_mut("metrics").and_then(Value::as_array_mut) {
            metrics.push(metric);
        }
    }
    let result = report
        .get("result")
        .and_then(Value::as_str)
        .unwrap_or("fail")
        .to_string();
    let duration_ms = report
        .get("duration_ms")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    checkpoint(&run.scenario, "scenario_end", &result, duration_ms, None);
    if !crate::composition::logging::flush() {
        if let Some(obj) = report.as_object_mut() {
            obj.insert("result".into(), json!("fail"));
        }
    }
    match write_report(&opts.report_dir, &report) {
        Ok(()) => {
            if result == "pass" || result == "skip" {
                EXIT_PASS
            } else {
                EXIT_FAIL
            }
        }
        Err(_) => EXIT_FAIL,
    }
}

/// 无窗口场景入口；返回进程退出码。必须在主线程调用（Host 非 Send）。
pub(crate) fn run_headless(opts: SelfTestOptions) -> i32 {
    apply_self_test_env(&opts);
    let runtime = match crate::composition::prepare_process() {
        Ok(Some(runtime)) => runtime,
        Ok(None) => {
            write_early_failure(&opts, "single_instance_active");
            return EXIT_FAIL;
        }
        Err(_) => {
            write_early_failure(&opts, "runtime_prepare_failed");
            return EXIT_FAIL;
        }
    };
    let data_dir = runtime.data_dir.clone();
    let cache_dir = runtime.cache_dir.clone();
    crate::composition::logging::install(data_dir.clone());
    let run = ScenarioRun::new(&opts);
    checkpoint(&opts.scenario, "scenario_begin", "pass", 0, None);
    let mut run = run;
    let headless_opts = SelfTestOptions {
        data_dir: Some(data_dir),
        ..opts.clone()
    };
    let outcome = run_headless_scenario(&headless_opts, &cache_dir, &mut run);
    if outcome.is_err() {
        // 具体失败步骤已在 run.check/host_open 中记录日志与步骤条目。
    }
    let code = finish_and_write(&opts, &run, None);
    drop(runtime);
    code
}

/// 窗口启动场景：窗口初始化完成后由 Slint 定时器回调检查投影、写报告并退出。
pub(crate) fn schedule_window_startup_exit(
    opts: SelfTestOptions,
    state: Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    run_started: Instant,
    window_created_ms: f64,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    let hold_ms = std::env::var("XINGYUE_TEST_WINDOW_HOLD_MS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(120)
        .clamp(120, 15_000);
    timer.start(
        slint::TimerMode::SingleShot,
        Duration::from_millis(hold_ms),
        move || {
            let Some(window) = weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                std::process::exit(EXIT_FAIL);
            };
            let code =
                finish_window_startup(&opts, &state, &window, run_started, window_created_ms);
            std::process::exit(code);
        },
    );
    timer
}

fn finish_window_startup(
    opts: &SelfTestOptions,
    state: &Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    run_started: Instant,
    window_created_ms: f64,
) -> i32 {
    let mut run = ScenarioRun::with_start(opts, run_started);
    {
        let borrowed = state.borrow();
        capture_ui_context(&borrowed.host, &mut run);
    }
    checkpoint(&opts.scenario, "scenario_begin", "pass", 0, None);
    let created_ms = window_created_ms.round().max(0.0) as u64;
    if window_created_ms > 0.0 {
        checkpoint(&opts.scenario, "window_created", "pass", created_ms, None);
        run.steps.push(json!({
            "name": "window_created",
            "result": "pass",
            "duration_ms": created_ms,
            "error": null,
        }));
    } else {
        run.failed = true;
        checkpoint(
            &opts.scenario,
            "window_created",
            "fail",
            0,
            Some("window_not_created"),
        );
        run.steps.push(json!({
            "name": "window_created",
            "result": "fail",
            "duration_ms": 0,
            "error": "window_not_created",
        }));
    }
    run.check("shelf_projected", || {
        let count = window.global::<crate::ShelfUi>().get_shelf_book_count();
        let columns = window.global::<crate::ShelfUi>().get_shelf_book_columns();
        let has_shelf = {
            let borrowed = state.borrow();
            !borrowed.host.bookshelf().summaries().is_empty()
        };
        if has_shelf && count > 0 && columns >= 1 {
            Ok(())
        } else {
            Err("shelf_projection_missing")
        }
    })
    .ok();
    run.check("settings_projected", || {
        let borrowed = state.borrow();
        let current = borrowed.host.settings().current();
        if current.font_size_px.is_finite() && current.font_size_px > 0.0 {
            Ok(())
        } else {
            Err("settings_projection_invalid")
        }
    })
    .ok();
    // 场景尾部明确记录从进程启动到窗口创建完成的耗时。
    let total_ms = ms_u64(run_started.elapsed());
    let metric = if run.perf {
        Some(metric_json(
            "startup_to_window",
            "ms",
            vec![window_created_ms],
            "进程启动到 Slint 主窗口创建完成（单样本，脚本 -Perf 汇总）",
        ))
    } else {
        None
    };
    run.last_duration_ms = window_created_ms;
    let _ = total_ms;
    let code = finish_and_write(opts, &run, metric);
    crate::composition::logging::flush();
    code
}

/// 窗口 reader 自测驱动（`--self-test reader --window`）：等待 UI 打开示例书进入阅读页，
/// 断言路由/阅读状态、页眉页脚隐藏与恢复入口、720×520/640×480 视口重排；写报告后可按
/// `XINGYUE_TEST_WINDOW_HOLD_MS` 保持窗口供截图脚本采集。
pub(crate) fn schedule_window_reader_exit(
    opts: SelfTestOptions,
    state: Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    run_started: Instant,
    window_created_ms: f64,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    let state_weak = Rc::downgrade(&state);
    let poll_started = Instant::now();
    let progress: Rc<RefCell<(bool, Option<Instant>)>> = Rc::new(RefCell::new((false, None)));
    let progress_cb = progress.clone();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(100),
        move || {
            let Some(window) = weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                crate::composition::logging::flush();
                std::process::exit(EXIT_FAIL);
            };
            let (report_written, hold_deadline) = *progress_cb.borrow();
            if report_written {
                if let Some(deadline) = hold_deadline {
                    if Instant::now() >= deadline {
                        crate::composition::logging::flush();
                        std::process::exit(EXIT_PASS);
                    }
                }
                return;
            }
            let Some(state) = state_weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                crate::composition::logging::flush();
                std::process::exit(EXIT_FAIL);
            };
            let ready = {
                let borrowed = state.borrow();
                borrowed.routes.current() == Route::Reader
                    && *borrowed.host.reader().status() == ReaderStatus::Ready
                    && borrowed.host.reader().page_count() > 0
            };
            let timed_out = poll_started.elapsed() > Duration::from_secs(8);
            if !ready && !timed_out {
                return;
            }
            let mut run = ScenarioRun::with_start(&opts, run_started);
            {
                let borrowed = state.borrow();
                capture_ui_context(&borrowed.host, &mut run);
            }
            checkpoint(&opts.scenario, "scenario_begin", "pass", 0, None);
            let created_ms = window_created_ms.round().max(0.0) as u64;
            if window_created_ms > 0.0 {
                checkpoint(&opts.scenario, "window_created", "pass", created_ms, None);
                run.steps.push(json!({
                    "name": "window_created",
                    "result": "pass",
                    "duration_ms": created_ms,
                    "error": null,
                }));
            } else {
                run.failed = true;
                checkpoint(
                    &opts.scenario,
                    "window_created",
                    "fail",
                    0,
                    Some("window_not_created"),
                );
                run.steps.push(json!({
                    "name": "window_created",
                    "result": "fail",
                    "duration_ms": 0,
                    "error": "window_not_created",
                }));
            }
            if !ready {
                let _ = run.check("reader_window_open", || -> Result<(), &'static str> {
                    Err("reader_open_timeout")
                });
                let code = finish_and_write(&opts, &run, None);
                crate::composition::logging::flush();
                std::process::exit(code);
            }
            let saved_viewport = state.borrow().reader_layout_viewport;
            let _ = run.check("reader_window_open", || {
                let borrowed = state.borrow();
                let reader = borrowed.host.reader();
                if borrowed.routes.current() != Route::Reader
                    || window.get_current_route() != Route::Reader.code()
                {
                    return Err("reader_route_not_active");
                }
                if *reader.status() != ReaderStatus::Ready
                    || reader.content().is_none()
                    || reader.layout().is_none()
                    || reader.page_count() == 0
                {
                    return Err("reader_not_ready");
                }
                Ok(())
            });
            let _ = run.check("reader_chrome_restore", || {
                if window.get_reader_chrome_visible() || state.borrow().reader_chrome_visible {
                    return Err("chrome_initial_state_unexpected");
                }
                window.invoke_toggle_reader_chrome();
                if !window.get_reader_chrome_visible() || !state.borrow().reader_chrome_visible {
                    return Err("chrome_hide_failed");
                }
                window.invoke_toggle_reader_chrome();
                if window.get_reader_chrome_visible() || state.borrow().reader_chrome_visible {
                    return Err("chrome_restore_failed");
                }
                Ok(())
            });
            let _ = run.check("reader_viewport_720x520", || {
                let mut borrowed = state.borrow_mut();
                if !borrowed.host.update_reader_viewport(720.0, 520.0) {
                    return Err("viewport_apply_failed");
                }
                let reader = borrowed.host.reader();
                if reader.content().is_some()
                    && reader.layout().is_some()
                    && reader.page_count() > 0
                {
                    Ok(())
                } else {
                    Err("reader_layout_missing")
                }
            });
            let _ = run.check("reader_viewport_640x480", || {
                let mut borrowed = state.borrow_mut();
                if !borrowed.host.update_reader_viewport(640.0, 480.0) {
                    return Err("viewport_apply_failed");
                }
                let reader = borrowed.host.reader();
                if reader.content().is_some()
                    && reader.layout().is_some()
                    && reader.page_count() > 0
                {
                    Ok(())
                } else {
                    Err("reader_layout_missing")
                }
            });
            {
                let mut borrowed = state.borrow_mut();
                let _ = borrowed
                    .host
                    .update_reader_viewport(saved_viewport.0.max(1.0), saved_viewport.1.max(1.0));
            }
            let code = finish_and_write(&opts, &run, None);
            crate::composition::logging::flush();
            if code != EXIT_PASS {
                std::process::exit(code);
            }
            let hold_ms = std::env::var("XINGYUE_TEST_WINDOW_HOLD_MS")
                .ok()
                .and_then(|value| value.trim().parse::<u64>().ok())
                .unwrap_or(0)
                .min(15_000);
            if hold_ms == 0 {
                std::process::exit(EXIT_PASS);
            }
            *progress_cb.borrow_mut() =
                (true, Some(Instant::now() + Duration::from_millis(hold_ms)));
        },
    );
    timer
}

fn begin_window_discover_shelf_run(
    opts: &SelfTestOptions,
    state: &Rc<RefCell<AppState>>,
    run_started: Instant,
    window_created_ms: f64,
) -> ScenarioRun {
    let mut run = ScenarioRun::with_start(opts, run_started);
    {
        let borrowed = state.borrow();
        capture_ui_context(&borrowed.host, &mut run);
    }
    checkpoint(&opts.scenario, "scenario_begin", "pass", 0, None);
    if window_created_ms > 0.0 {
        let created_ms = window_created_ms.round().max(0.0) as u64;
        checkpoint(&opts.scenario, "window_created", "pass", created_ms, None);
        run.steps.push(json!({
            "name": "window_created",
            "result": "pass",
            "duration_ms": created_ms,
            "error": null,
        }));
    } else {
        run.failed = true;
        checkpoint(
            &opts.scenario,
            "window_created",
            "fail",
            0,
            Some("window_not_created"),
        );
        run.steps.push(json!({
            "name": "window_created",
            "result": "fail",
            "duration_ms": 0,
            "error": "window_not_created",
        }));
    }
    run
}

fn finish_window_discover_shelf_run(
    opts: &SelfTestOptions,
    run: &ScenarioRun,
    progress: &Rc<RefCell<(u8, Option<Instant>)>>,
) {
    let code = finish_and_write(opts, run, None);
    crate::composition::logging::flush();
    if code != EXIT_PASS {
        std::process::exit(code);
    }
    let hold_ms = std::env::var("XINGYUE_TEST_WINDOW_HOLD_MS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(0)
        .min(15_000);
    if hold_ms == 0 {
        std::process::exit(EXIT_PASS);
    }
    *progress.borrow_mut() = (2, Some(Instant::now() + Duration::from_millis(hold_ms)));
}

fn explore_rows_match(window: &crate::ReaderSliceWindow, count: i32, columns: i32) -> bool {
    if count <= 0 || columns <= 0 {
        return false;
    }
    let cols = columns as usize;
    let expected_rows = ((count as usize) + cols - 1) / cols;
    let rows = window.global::<ExploreUi>().get_book_rows();
    if rows.row_count() != expected_rows {
        return false;
    }
    let mut total = 0usize;
    for row_index in 0..rows.row_count() {
        let Some(row) = rows.row_data(row_index) else {
            return false;
        };
        let len = row.items.row_count();
        if len == 0 || len > cols {
            return false;
        }
        if row_index + 1 < rows.row_count() && len != cols {
            return false;
        }
        total += len;
    }
    total == count as usize
}

fn shelf_rows_match(window: &crate::ReaderSliceWindow, count: i32, columns: i32) -> bool {
    if count <= 0 || columns <= 0 {
        return false;
    }
    let cols = columns as usize;
    let expected_rows = ((count as usize) + cols - 1) / cols;
    let rows = window.global::<ShelfUi>().get_shelf_book_rows();
    if rows.row_count() != expected_rows {
        return false;
    }
    let mut total = 0usize;
    for row_index in 0..rows.row_count() {
        let Some(row) = rows.row_data(row_index) else {
            return false;
        };
        let len = row.items.row_count();
        if len == 0 || len > cols {
            return false;
        }
        if row_index + 1 < rows.row_count() && len != cols {
            return false;
        }
        total += len;
    }
    total == count as usize
}

fn expected_explore_columns(
    state: &Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    grid_view: bool,
) -> i32 {
    let (layout, width) = {
        let borrowed = state.borrow();
        (
            borrowed.layout_class.code(),
            crate::shell::logical_window_size(window).0,
        )
    };
    crate::bindings::row_grid::explore_columns(width, layout, Route::Discover, grid_view)
}

fn expected_shelf_columns(
    state: &Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    show_covers: bool,
) -> i32 {
    let (layout, width) = {
        let borrowed = state.borrow();
        (
            borrowed.layout_class.code(),
            crate::shell::logical_window_size(window).0,
        )
    };
    crate::bindings::row_grid::shelf_columns(width, layout, show_covers)
}

/// 窗口 discover-shelf 自测驱动（`--self-test discover-shelf --window`）：在可见窗口内通过
/// 现有 ExploreUi 回调选源加载书单并切换发现书单卡片/列表，再返回书架通过既有外观回调
/// 切换书架卡片/列表；断言路由、夹具书籍数量、视图状态、列数与行模型重分行。报告写出后
/// 可按 `XINGYUE_TEST_WINDOW_HOLD_MS` 保持窗口。
pub(crate) fn schedule_window_discover_shelf_exit(
    opts: SelfTestOptions,
    state: Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    run_started: Instant,
    window_created_ms: f64,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    let state_weak = Rc::downgrade(&state);
    let poll_started = Instant::now();
    // 阶段：0 等待发现源入口就绪；1 已触发选源等待书单；2 报告已写，等待保持窗口结束。
    let progress: Rc<RefCell<(u8, Option<Instant>)>> = Rc::new(RefCell::new((0, None)));
    let progress_cb = progress.clone();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(100),
        move || {
            let Some(window) = weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                crate::composition::logging::flush();
                std::process::exit(EXIT_FAIL);
            };
            let (stage, hold_deadline) = {
                let borrowed = progress_cb.borrow();
                (borrowed.0, borrowed.1)
            };
            if stage == 2 {
                if hold_deadline
                    .map(|deadline| Instant::now() >= deadline)
                    .unwrap_or(true)
                {
                    crate::composition::logging::flush();
                    std::process::exit(EXIT_PASS);
                }
                return;
            }
            let Some(state) = state_weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                crate::composition::logging::flush();
                std::process::exit(EXIT_FAIL);
            };
            if stage == 0 {
                let ui = window.global::<ExploreUi>();
                let entries = ui.get_entries();
                let entries_ready =
                    ui.get_entries_status().as_str() == "ready" && entries.row_count() > 0;
                if !entries_ready {
                    if poll_started.elapsed() > Duration::from_secs(8) {
                        let mut run = begin_window_discover_shelf_run(
                            &opts,
                            &state,
                            run_started,
                            window_created_ms,
                        );
                        let _ = run.check("discover_fixture_ready", || {
                            Err::<(), &'static str>("discover_fixture_source_timeout")
                        });
                        finish_window_discover_shelf_run(&opts, &run, &progress_cb);
                    }
                    return;
                }
                let source_id = entries
                    .row_data(0)
                    .map(|item| item.source_id.to_string())
                    .unwrap_or_default();
                if source_id.is_empty() {
                    let mut run = begin_window_discover_shelf_run(
                        &opts,
                        &state,
                        run_started,
                        window_created_ms,
                    );
                    let _ = run.check("discover_fixture_ready", || {
                        Err::<(), &'static str>("discover_fixture_source_missing")
                    });
                    finish_window_discover_shelf_run(&opts, &run, &progress_cb);
                    return;
                }
                ui.invoke_select_source(source_id.into());
                *progress_cb.borrow_mut() = (1, None);
                return;
            }
            // 阶段 1：等待选源后的分类/书单异步加载完成。
            let ui = window.global::<ExploreUi>();
            let books_status = ui.get_books_status().to_string();
            if books_status == "error" || poll_started.elapsed() > Duration::from_secs(8) {
                let mut run =
                    begin_window_discover_shelf_run(&opts, &state, run_started, window_created_ms);
                let error = if books_status == "error" {
                    "discover_books_load_failed"
                } else {
                    "discover_books_timeout"
                };
                let _ = run.check("discover_books_loaded", || Err::<(), &'static str>(error));
                finish_window_discover_shelf_run(&opts, &run, &progress_cb);
                return;
            }
            if books_status != "ready" || ui.get_books_count() <= 0 {
                return;
            }
            let mut run =
                begin_window_discover_shelf_run(&opts, &state, run_started, window_created_ms);
            let _ = run.check("discover_window_open", || {
                let borrowed = state.borrow();
                let ui = window.global::<ExploreUi>();
                if borrowed.routes.current() != Route::Discover
                    || window.get_current_route() != Route::Discover.code()
                {
                    return Err("discover_route_not_active");
                }
                if borrowed.host.explore().state().selected_source_id.is_none() {
                    return Err("discover_source_not_selected");
                }
                if ui.get_entries().row_count() == 0 || ui.get_entries_status().as_str() != "ready"
                {
                    return Err("discover_fixture_not_ready");
                }
                if ui.get_books_status().as_str() != "ready" || ui.get_books_count() != 3 {
                    return Err("discover_books_count_unexpected");
                }
                if !ui.get_entries_error().as_str().is_empty()
                    || !ui.get_books_message().as_str().is_empty()
                {
                    return Err("discover_error_present");
                }
                Ok(())
            });
            let _ = run.check("discover_list_layout", || {
                let ui = window.global::<ExploreUi>();
                let grid = state.borrow().explore_grid_view;
                let expected = expected_explore_columns(&state, &window, false);
                if grid || ui.get_grid_view() {
                    return Err("discover_list_view_not_active");
                }
                if ui.get_books_columns() != expected {
                    return Err("discover_list_columns_mismatch");
                }
                if !explore_rows_match(&window, ui.get_books_count(), expected) {
                    return Err("discover_list_rows_mismatch");
                }
                Ok(())
            });
            let _ = run.check("discover_toggle_grid", || {
                let ui = window.global::<ExploreUi>();
                ui.invoke_toggle_books_view();
                let grid = state.borrow().explore_grid_view;
                let expected = expected_explore_columns(&state, &window, true);
                let list_expected = expected_explore_columns(&state, &window, false);
                if !grid || !ui.get_grid_view() {
                    return Err("discover_grid_view_not_active");
                }
                if ui.get_books_columns() != expected {
                    return Err("discover_grid_columns_mismatch");
                }
                if expected <= list_expected {
                    return Err("discover_grid_columns_not_changed");
                }
                if !explore_rows_match(&window, ui.get_books_count(), expected) {
                    return Err("discover_grid_rows_mismatch");
                }
                Ok(())
            });
            let _ = run.check("discover_toggle_list", || {
                let ui = window.global::<ExploreUi>();
                ui.invoke_toggle_books_view();
                let grid = state.borrow().explore_grid_view;
                let expected = expected_explore_columns(&state, &window, false);
                if grid || ui.get_grid_view() {
                    return Err("discover_list_view_not_restored");
                }
                if ui.get_books_columns() != expected {
                    return Err("discover_list_columns_not_restored");
                }
                if !explore_rows_match(&window, ui.get_books_count(), expected) {
                    return Err("discover_list_rows_not_restored");
                }
                Ok(())
            });
            let _ = run.check("shelf_window_open", || {
                window.global::<ExploreUi>().invoke_close_discover();
                let borrowed = state.borrow();
                if borrowed.routes.current() != Route::Shelf
                    || window.get_current_route() != Route::Shelf.code()
                {
                    return Err("shelf_route_not_active");
                }
                let shelf = window.global::<ShelfUi>();
                let count = shelf.get_shelf_book_count();
                if count <= 0 {
                    return Err("shelf_book_missing");
                }
                if !shelf.get_shelf_show_covers() {
                    return Err("shelf_card_view_not_active");
                }
                let expected = expected_shelf_columns(&state, &window, true);
                if shelf.get_shelf_book_columns() != expected {
                    return Err("shelf_card_columns_mismatch");
                }
                if !shelf_rows_match(&window, count, expected) {
                    return Err("shelf_card_rows_mismatch");
                }
                if !window.get_shelf_error().as_str().is_empty() {
                    return Err("shelf_error_present");
                }
                Ok(())
            });
            let _ = run.check("shelf_toggle_list", || {
                window
                    .global::<MaintenanceUi>()
                    .invoke_set_maintenance_appearance_show_covers(false);
                let shelf = window.global::<ShelfUi>();
                let show_covers = state.borrow().host.appearance().show_covers();
                if show_covers || shelf.get_shelf_show_covers() {
                    return Err("shelf_list_view_not_applied");
                }
                let expected_list = expected_shelf_columns(&state, &window, false);
                let expected_cards = expected_shelf_columns(&state, &window, true);
                if expected_list >= expected_cards {
                    return Err("shelf_list_columns_not_changed");
                }
                if shelf.get_shelf_book_columns() != expected_list {
                    return Err("shelf_list_columns_mismatch");
                }
                if !shelf_rows_match(&window, shelf.get_shelf_book_count(), expected_list) {
                    return Err("shelf_list_rows_mismatch");
                }
                Ok(())
            });
            let _ = run.check("shelf_toggle_cards", || {
                window
                    .global::<MaintenanceUi>()
                    .invoke_set_maintenance_appearance_show_covers(true);
                let shelf = window.global::<ShelfUi>();
                let show_covers = state.borrow().host.appearance().show_covers();
                if !show_covers || !shelf.get_shelf_show_covers() {
                    return Err("shelf_card_view_not_restored");
                }
                let expected_cards = expected_shelf_columns(&state, &window, true);
                if shelf.get_shelf_book_columns() != expected_cards {
                    return Err("shelf_card_columns_not_restored");
                }
                if !shelf_rows_match(&window, shelf.get_shelf_book_count(), expected_cards) {
                    return Err("shelf_card_rows_not_restored");
                }
                Ok(())
            });
            finish_window_discover_shelf_run(&opts, &run, &progress_cb);
        },
    );
    timer
}

/// 窗口 search-results 自测驱动（`--self-test search-results --window`，仅内部验收入口）：
/// 在可见搜索页导入本地 HTTP 夹具书源并经既有 SearchUi 回调搜索“星阅”，等待结果投影收敛
/// 后断言搜索路由/状态/首条夹具结果与 Theme 搜索行高 token（78），写报告后可按
/// `XINGYUE_TEST_WINDOW_HOLD_MS` 保持窗口供专属结果截图采集。
pub(crate) fn schedule_window_search_results_exit(
    opts: SelfTestOptions,
    state: Rc<RefCell<AppState>>,
    window: &crate::ReaderSliceWindow,
    run_started: Instant,
    window_created_ms: f64,
) -> slint::Timer {
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    let state_weak = Rc::downgrade(&state);
    let poll_started = Instant::now();
    // 阶段：0 导入夹具并发起搜索；1 等待结果收敛并断言；2 报告已写，保持窗口。
    let progress: Rc<RefCell<(u8, Option<Instant>)>> = Rc::new(RefCell::new((0, None)));
    let progress_cb = progress.clone();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(100),
        move || {
            let Some(window) = weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                crate::composition::logging::flush();
                std::process::exit(EXIT_FAIL);
            };
            let (stage, hold_deadline) = {
                let borrowed = progress_cb.borrow();
                (borrowed.0, borrowed.1)
            };
            if stage == 2 {
                if hold_deadline
                    .map(|deadline| Instant::now() >= deadline)
                    .unwrap_or(true)
                {
                    crate::composition::logging::flush();
                    std::process::exit(EXIT_PASS);
                }
                return;
            }
            let Some(state) = state_weak.upgrade() else {
                write_early_failure(&opts, "window_lost");
                crate::composition::logging::flush();
                std::process::exit(EXIT_FAIL);
            };
            if stage == 0 {
                let mut run =
                    begin_window_discover_shelf_run(&opts, &state, run_started, window_created_ms);
                let fixture_ready =
                    run.check("search_fixture_import", || -> Result<(), &'static str> {
                        if state.borrow().routes.current() != Route::Search
                            || window.get_current_route() != Route::Search.code()
                        {
                            return Err("search_route_not_active");
                        }
                        let source_file = std::env::var("XINGYUE_TEST_FIXTURE_SOURCE_FILE")
                            .ok()
                            .map(|value| value.trim().to_string())
                            .filter(|value| !value.is_empty())
                            .ok_or("fixture_source_missing")?;
                        let json = std::fs::read_to_string(&source_file)
                            .map_err(|_| "fixture_source_read_failed")?;
                        let saved = state
                            .borrow_mut()
                            .host
                            .network_settings_mut()
                            .save(xy_reader_app::ProxyMode::Direct, None)
                            .map_err(|_| "fixture_proxy_failed")?;
                        crate::composition::apply_proxy_policy(&state.borrow().proxy, &saved);
                        let import = {
                            let mut borrowed = state.borrow_mut();
                            let now = borrowed.host.now_ms();
                            borrowed
                                .host
                                .sources_mut()
                                .import_json(&json, now)
                                .map_err(|_| "fixture_source_import_failed")?
                        };
                        if import.imported_count + import.updated_count == 0
                            || import.failed_count > 0
                        {
                            return Err("fixture_source_import_empty");
                        }
                        Ok(())
                    });
                if fixture_ready.is_err() {
                    finish_window_discover_shelf_run(&opts, &run, &progress_cb);
                    return;
                }
                window.global::<SearchUi>().set_search_query("星阅".into());
                window.invoke_run_search();
                *progress_cb.borrow_mut() = (1, None);
                return;
            }
            // 阶段 1：等待异步搜索收敛并断言结果列表与行高 token。
            let ui = window.global::<SearchUi>();
            let state_label = ui.get_search_state().to_string();
            let results = ui.get_search_results();
            let count = results.row_count();
            let terminal = matches!(
                state_label.as_str(),
                "ready" | "partial" | "empty" | "error"
            );
            if terminal && count > 0 {
                let mut run =
                    begin_window_discover_shelf_run(&opts, &state, run_started, window_created_ms);
                let _ = run.check("search_window_open", || {
                    let borrowed = state.borrow();
                    if borrowed.routes.current() != Route::Search
                        || window.get_current_route() != Route::Search.code()
                    {
                        return Err("search_route_not_active");
                    }
                    if ui.get_search_query().as_str() != "星阅" {
                        return Err("search_query_mismatch");
                    }
                    Ok(())
                });
                let _ = run.check("search_results_ready", || {
                    let ui = window.global::<SearchUi>();
                    let state = ui.get_search_state().to_string();
                    let message = ui.get_search_message().to_string();
                    if state != "ready" && state != "partial" {
                        return Err("search_state_not_ready");
                    }
                    if ui.get_search_results().row_count() <= 0 {
                        return Err("search_results_empty");
                    }
                    if message.trim().is_empty() {
                        return Err("search_message_empty");
                    }
                    Ok(())
                });
                let _ = run.check("search_result_row_height", || {
                    let row_height = window.global::<Theme>().get_search_result_row_height();
                    if (row_height - 78.0).abs() > f32::EPSILON {
                        return Err("search_result_row_height_mismatch");
                    }
                    Ok(())
                });
                let _ = run.check("search_result_present", || {
                    let ui = window.global::<SearchUi>();
                    let results = ui.get_search_results();
                    let Some(first) = results.row_data(0) else {
                        return Err("search_result_missing");
                    };
                    if first.title.as_str() != "星阅示例书" {
                        return Err("search_result_title_mismatch");
                    }
                    if first.author.as_str().is_empty() || first.subtitle.as_str().is_empty() {
                        return Err("search_result_meta_missing");
                    }
                    Ok(())
                });
                finish_window_discover_shelf_run(&opts, &run, &progress_cb);
                return;
            }
            if terminal || poll_started.elapsed() > Duration::from_secs(15) {
                let mut run =
                    begin_window_discover_shelf_run(&opts, &state, run_started, window_created_ms);
                let error = if terminal {
                    if state_label == "empty" {
                        "search_empty"
                    } else if state_label == "error" {
                        "search_failed"
                    } else {
                        "search_no_results"
                    }
                } else {
                    "search_results_timeout"
                };
                let _ = run.check("search_results_ready", || Err::<(), &'static str>(error));
                finish_window_discover_shelf_run(&opts, &run, &progress_cb);
            }
        },
    );
    timer
}
