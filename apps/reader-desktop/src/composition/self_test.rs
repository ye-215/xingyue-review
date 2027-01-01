//! 桌面应用自测入口（XY-PLAN-038 WP2）：仅显式 `--self-test` 参数启用。
//!
//! 参数解析、场景驱动与报告/日志写入都在组合根内完成；`bindings` 不直接做文件 I/O（ARCH-BINDER-001）。
//! 场景优先复用现有 Host/Feature/Binder 能力，不复制业务逻辑；报告不写入书源 URL、规则正文、
//! 凭据或完整本地用户路径。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use slint::ComponentHandle as _;
use xy_reader_app::{
    BookSourceStatus, BookshelfState, ExploreStatus, HostFixtureOptions, PageTurnMode,
    ReaderSliceHost, ReaderStatus, ReadingTheme, SearchState,
};

use crate::app_state::AppState;
use crate::fixtures::SampleSource;
use crate::layout::LayoutClass;

pub(crate) const SCENARIOS: [&str; 6] = [
    "startup",
    "reader",
    "discover-shelf",
    "search-switch",
    "import-source-cover",
    "low-memory",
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
            other => return Err(format!("unknown self-test argument: {other}")),
        }
    }
    let report_dir = report_dir.ok_or_else(|| "missing required --report-dir".to_string())?;
    Ok(CliOutcome::SelfTest(SelfTestOptions {
        scenario,
        report_dir,
        data_dir,
        perf,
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

fn na_metric(name: &str, note: &str) -> Value {
    json!({
        "name": name,
        "unit": "ms",
        "samples": [],
        "p50": null,
        "p95": null,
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

    fn add_na_metric(&mut self, name: &str, note: &str) {
        if self.perf {
            self.metrics.push(na_metric(name, note));
        }
    }

    fn result(&self) -> &'static str {
        if self.failed {
            "fail"
        } else {
            "pass"
        }
    }

    fn to_report(&self, run_id: &str) -> Value {
        json!({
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
            "steps": self.steps,
            "metrics": self.metrics,
            "artifacts": ["report.json", "logs/xingyue.log"],
            "manual_items": [],
        })
    }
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

fn apply_self_test_env(opts: &SelfTestOptions) {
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

fn scenario_search_switch(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    run.check("search_without_sources", || {
        let state = host.search_mut().search("星阅").clone();
        match state {
            SearchState::Empty | SearchState::Ready(_) => Ok(()),
            SearchState::Error(_) => Err("search_failed"),
            _ => Err("search_not_settled"),
        }
    })?;
    run.add_na_metric(
        "search_first_result",
        "N/A：WP2 无本地 HTTP 夹具，真实首条结果耗时由 WP3 夹具场景采集",
    );
    let book_id = run.check("switch_prepare", || {
        host.ensure_sample_book()
            .map_err(|_| "sample_book_failed")?;
        sample_book_id(host)
    })?;
    run.check("switch_candidates", || {
        let state = host.shelf_book_switch_candidates(&book_id);
        if state.error.is_some() {
            return Err("switch_candidates_failed");
        }
        // 仅示例本地书源时允许候选为空（不得崩溃、不得伪造候选）。
        Ok(())
    })?;
    run.add_na_metric(
        "switch_round",
        "N/A：WP2 无本地 HTTP 夹具，换源轮次由 WP3 夹具场景采集",
    );
    Ok(())
}

fn scenario_import_source_cover(
    host: &mut ReaderSliceHost,
    cache_dir: &std::path::Path,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    run.check("source_import", || {
        let json = r#"[{
            "bookSourceName": "星阅自测源",
            "bookSourceUrl": "https://selftest.invalid/source",
            "enabled": true,
            "enabledExplore": true,
            "ruleSearch": {"bookList": "//a"},
            "ruleContent": "//div"
        }]"#;
        let now = host.now_ms();
        let summary = host
            .sources_mut()
            .import_json(json, now)
            .map_err(|_| "source_import_failed")?;
        if summary.imported_count + summary.updated_count == 0 || summary.failed_count > 0 {
            return Err("source_import_empty");
        }
        if host.sources().items().is_empty() {
            return Err("source_list_missing");
        }
        Ok(())
    })?;
    run.check("source_state_ready", || match host.sources().status() {
        BookSourceStatus::Ready | BookSourceStatus::Idle => Ok(()),
        _ => Err("source_state_not_ready"),
    })?;
    run.check("cover_cache_record", || {
        let relative = "covers/selftest-cover.png";
        let path = cache_dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| "cover_dir_failed")?;
        }
        // 最小 1x1 PNG（固定字节），不依赖网络与外部素材。
        let bytes: [u8; 67] = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
            0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        std::fs::write(&path, bytes).map_err(|_| "cover_write_failed")?;
        host.record_image_cache("cover:selftest", relative, bytes.len() as u64)
            .map_err(|_| "cover_record_failed")?;
        let state = host.maintenance_mut().load();
        let overview = state.cache_overview.ok_or("cache_overview_missing")?;
        let has_image = overview
            .by_kind
            .iter()
            .any(|row| row.kind == xy_reader_app::CacheKind::Image && row.entry_count >= 1);
        if has_image {
            Ok(())
        } else {
            Err("cover_cache_not_listed")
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
    match opts.scenario.as_str() {
        "startup" => scenario_startup_headless(&mut host, run),
        "reader" => scenario_reader(&mut host, run),
        "discover-shelf" => scenario_discover_shelf(&mut host, run),
        "search-switch" => scenario_search_switch(&mut host, run),
        "import-source-cover" => scenario_import_source_cover(&mut host, cache_dir, run),
        "low-memory" => scenario_low_memory(&mut host, run),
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
            if result == "pass" {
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
    timer.start(
        slint::TimerMode::SingleShot,
        Duration::from_millis(120),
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
