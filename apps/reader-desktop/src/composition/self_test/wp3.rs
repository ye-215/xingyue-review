//! XY-PLAN-038 WP3：本地 HTTP 夹具搜索/换源、WebView2 本地页与外部 corpus 场景。

use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use xy_reader_app::{
    BookDetailActionState, BookDetailState, BookSourceStatus, ReaderOpenAction, ReaderSliceHost,
    ReaderStatus, SearchEvent, SearchState,
};
use xy_reader_model::ports::{WebPageError, WebPageRequest};
use xy_reader_platform::browser::web_page::SidecarPageExecutor;

use super::{metric_json, ms_f64, ms_u64, ScenarioRun};

fn env_path(name: &str) -> Option<std::path::PathBuf> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
}

fn env_text(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn pack_root() -> std::path::PathBuf {
    if let Some(root) = env_path("XINGYUE_TEST_PACK_ROOT") {
        return root;
    }
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

fn apply_fixture_proxy_direct(host: &mut ReaderSliceHost) {
    let _ = host
        .network_settings_mut()
        .save(xy_reader_app::ProxyMode::Direct, None);
}

fn import_source_file(
    host: &mut ReaderSliceHost,
    path: &std::path::Path,
) -> Result<(usize, usize), &'static str> {
    let json = std::fs::read_to_string(path).map_err(|_| "fixture_source_read_failed")?;
    let now = host.now_ms();
    let summary = host
        .sources_mut()
        .import_json(&json, now)
        .map_err(|_| "fixture_source_import_failed")?;
    Ok((
        summary.imported_count + summary.updated_count,
        summary.failed_count,
    ))
}

fn run_search_session_collect(
    host: &mut ReaderSliceHost,
    query: &str,
) -> Result<(SearchState, Option<f64>), &'static str> {
    let task = host.search_mut().prepare_search_session(query);
    let started = Instant::now();
    let events = Arc::new(Mutex::new(Vec::<SearchEvent>::new()));
    let events_cb = events.clone();
    let first = Arc::new(Mutex::new(None::<f64>));
    let first_cb = first.clone();
    let outcome = task
        .run(&move |event| {
            if matches!(event, SearchEvent::Result { .. }) {
                let mut slot = first_cb.lock().unwrap();
                if slot.is_none() {
                    *slot = Some(ms_f64(started.elapsed()));
                }
            }
            events_cb.lock().unwrap().push(event);
        })
        .map_err(|_| "fixture_search_failed")?;
    let collected = std::mem::take(&mut *events.lock().unwrap());
    for event in collected {
        host.search_mut().apply_search_event(event);
    }
    let state = host.search().state().clone();
    let _ = outcome;
    let first_value = *first.lock().unwrap();
    Ok((state, first_value))
}

fn spawn_session_thread(
    task: xy_reader_app::SearchSessionTask,
) -> (
    std::sync::mpsc::Receiver<SearchEvent>,
    std::thread::JoinHandle<Result<xy_reader_app::SearchSessionOutcome, String>>,
) {
    let (tx, rx) = mpsc::channel::<SearchEvent>();
    let sender = Arc::new(Mutex::new(tx));
    let sender_cb = sender.clone();
    let handle = std::thread::spawn(move || {
        task.run(&move |event| {
            let _ = sender_cb.lock().unwrap().send(event);
        })
        .map_err(|_| "fixture_search_failed".to_string())
    });
    (rx, handle)
}

fn pump_until(
    host: &mut ReaderSliceHost,
    rx: &mpsc::Receiver<SearchEvent>,
    timeout: Duration,
    predicate: impl Fn(&ReaderSliceHost) -> bool,
) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if predicate(host) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(event) => host.search_mut().apply_search_event(event),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                while let Ok(event) = rx.try_recv() {
                    host.search_mut().apply_search_event(event);
                }
                return predicate(host);
            }
        }
    }
}

fn session_phase_label(host: &ReaderSliceHost) -> String {
    match host.search().session() {
        Some(session) => format!("{:?}", session.phase()).to_ascii_lowercase(),
        None => "none".into(),
    }
}

fn scenario_search_pause_continue_stop(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    let pause_file = env_path("XINGYUE_TEST_FIXTURE_SOURCES_PAUSE_FILE")
        .ok_or("fixture_pause_sources_missing")?;
    let (inserted, failed) = import_source_file(host, &pause_file)?;
    run.check("search_pause_sources_import", || {
        if inserted >= 33 && failed == 0 {
            Ok(())
        } else {
            Err("fixture_pause_sources_incomplete")
        }
    })?;

    // 暂停：启动 34 个源（32 在途、2 待派发），在在途请求结束前暂停，等待进入 Paused。
    let task = host.search_mut().prepare_search_session("暂停测试");
    let (rx, handle) = spawn_session_thread(task);
    std::thread::sleep(Duration::from_millis(40));
    let pause_requested = run.check("search_pause_request", || {
        if host.search_mut().pause_search() {
            Ok(())
        } else {
            Err("search_pause_rejected")
        }
    })?;
    let _ = pause_requested;
    let paused = pump_until(host, &rx, Duration::from_secs(6), |h| {
        h.search().session().is_some_and(|s| s.is_paused())
    });
    let _ = handle.join();
    run.check("search_paused", || {
        if paused && host.search().session().is_some_and(|s| s.is_paused()) {
            Ok(())
        } else {
            Err("search_pause_timeout")
        }
    })?;
    run.set_fact(
        "search_session_paused_phase",
        json!(session_phase_label(host)),
    );

    // 继续：从恢复状态继续剩余待派发源，等待 Completed。
    let continue_task = run.check("search_continue_prepare", || {
        host.search_mut()
            .continue_search()
            .ok_or("search_continue_rejected")
    })?;
    let (rx2, handle2) = spawn_session_thread(continue_task);
    let completed = pump_until(host, &rx2, Duration::from_secs(8), |h| {
        h.search()
            .session()
            .is_some_and(|s| matches!(s.phase(), xy_reader_app::SearchSessionPhase::Completed))
    });
    let _ = handle2.join();
    run.check("search_continue_completed", || {
        if completed {
            Ok(())
        } else {
            Err("search_continue_timeout")
        }
    })?;
    let continued_items = host
        .search()
        .session()
        .map(|s| s.items().len())
        .unwrap_or(0);
    run.check("search_continue_has_result", || {
        if continued_items > 0 {
            Ok(())
        } else {
            Err("search_continue_empty")
        }
    })?;

    // 停止：新会话运行中立即停止，期望终态 Stopped 且不可继续。
    let stop_task = host.search_mut().prepare_search_session("停止测试");
    let (_rx3, handle3) = spawn_session_thread(stop_task);
    std::thread::sleep(Duration::from_millis(40));
    run.check("search_stop", || {
        if host.search_mut().stop_search()
            && matches!(host.search().state(), SearchState::Stopped { .. })
            && host.search_mut().continue_search().is_none()
        {
            Ok(())
        } else {
            Err("search_stop_failed")
        }
    })?;
    drop(handle3);
    Ok(())
}

pub(super) fn scenario_search_switch(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    // 先验证无源收敛（兼容 WP2）再导入本地 HTTP 夹具源。
    run.check("search_without_sources", || {
        let state = host.search_mut().search("星阅").clone();
        match state {
            SearchState::Empty | SearchState::Ready(_) => Ok(()),
            SearchState::Error(_) => Err("search_failed"),
            _ => Err("search_not_settled"),
        }
    })?;
    let source_file =
        env_path("XINGYUE_TEST_FIXTURE_SOURCE_FILE").ok_or("fixture_source_missing")?;
    apply_fixture_proxy_direct(host);
    let (inserted, failed) = import_source_file(host, &source_file)?;
    run.check("fixture_source_import", || {
        if inserted >= 1 && failed == 0 {
            Ok(())
        } else {
            Err("fixture_source_import_empty")
        }
    })?;

    // 真实搜索：经本地 HTTP 夹具，首结果时间由事件到达时记录。
    let result = run.check("fixture_search", || {
        let (state, first_ms) = run_search_session_collect(host, "星阅")?;
        match state {
            SearchState::Ready(items) | SearchState::Partial { items, .. } if !items.is_empty() => {
                if first_ms.is_none() {
                    return Err("search_first_result_missing");
                }
                Ok(first_ms)
            }
            SearchState::Empty => Err("search_empty"),
            SearchState::Error(_) => Err("search_failed"),
            _ => Err("search_not_settled"),
        }
    })?;
    if let Some(first_ms) = result {
        run.add_metric_sample(
            "search_first_result",
            first_ms,
            "本地 HTTP 夹具单源首条结果到达耗时（单样本，脚本 -Perf 汇总）",
        );
    }

    // 换源：候选加载与确认换源均走本地 HTTP 夹具。
    let book_id = run.check("switch_prepare", || {
        host.ensure_sample_book()
            .map_err(|_| "sample_book_failed")?;
        super::sample_book_id(host)
    })?;
    let switch_start = Instant::now();
    let candidates = run.check("switch_candidates", || {
        let state = host.shelf_book_switch_candidates(&book_id);
        if state.error.is_some() {
            return Err("switch_candidates_failed");
        }
        if state.candidates.is_empty() {
            return Err("switch_candidates_empty");
        }
        Ok(state.candidates.clone())
    })?;
    let switch_ms = ms_f64(switch_start.elapsed());
    run.add_metric_sample(
        "switch_round",
        switch_ms,
        "本地 HTTP 夹具换源候选轮次耗时（单样本，脚本 -Perf 汇总）",
    );
    if let Some(first) = candidates.first() {
        let detail_key = first.detail_key.clone();
        run.check("switch_confirm", || {
            let now = host.now_ms();
            host.shelf_book_switch_to(&book_id, &detail_key, now)
                .map(|_| ())
                .map_err(|_| "switch_confirm_failed")
        })?;
    }

    scenario_search_pause_continue_stop(host, run)
}

fn fetch_fixture_cover_http() -> Result<Vec<u8>, &'static str> {
    let base = env_text("XINGYUE_TEST_FIXTURE_BASE_URL").ok_or("fixture_base_url_missing")?;
    let url = format!("{}/cover.png", base.trim_end_matches('/'));
    let (client, _cookies) =
        xy_reader_net::NetClient::new_with_cookies(xy_reader_net::NetConfig::source_compat())
            .map_err(|_| "cover_http_client_failed")?;
    let fetcher =
        xy_reader_net::NetHttpFetcher::new(client).map_err(|_| "cover_http_fetcher_failed")?;
    let mut request = xy_reader_net::NetRequest::get(url);
    request.timeout_ms = 5_000;
    request.max_bytes = 2 * 1024 * 1024;
    request.enabled_cookie_jar = false;
    let response = fetcher
        .fetch_net(&request, &xy_reader_model::SourceCancel::new())
        .map_err(|_| "cover_http_fetch_failed")?;
    if !(200..300).contains(&response.status) || response.raw_bytes.is_empty() {
        return Err("cover_http_status");
    }
    Ok(response.raw_bytes)
}

pub(super) fn scenario_import_source_cover(
    host: &mut ReaderSliceHost,
    cache_dir: &std::path::Path,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    let source_file =
        env_path("XINGYUE_TEST_FIXTURE_SOURCE_FILE").ok_or("fixture_source_missing")?;
    let (inserted, failed) = import_source_file(host, &source_file)?;
    run.check("source_import", || {
        if inserted >= 1 && failed == 0 && !host.sources().items().is_empty() {
            Ok(())
        } else {
            Err("source_import_empty")
        }
    })?;
    run.check("source_state_ready", || match host.sources().status() {
        BookSourceStatus::Ready | BookSourceStatus::Idle => Ok(()),
        _ => Err("source_state_not_ready"),
    })?;
    let bytes = run.check("cover_http_fetch", fetch_fixture_cover_http)?;
    run.check("cover_fixture_valid", || {
        if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
            Ok(())
        } else {
            Err("fixture_cover_invalid")
        }
    })?;
    run.check("cover_cache_record", || {
        let relative = "covers/selftest-cover.png";
        let path = cache_dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| "cover_dir_failed")?;
        }
        std::fs::write(&path, &bytes).map_err(|_| "cover_write_failed")?;
        host.record_image_cache("cover:selftest", relative, bytes.len() as u64)
            .map_err(|_| "cover_record_failed")?;
        let on_disk = std::fs::metadata(&path).map_err(|_| "cover_stat_failed")?;
        if on_disk.len() != bytes.len() as u64 {
            return Err("cover_size_mismatch");
        }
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
    run.set_fact("cover_bytes", json!(bytes.len()));
    Ok(())
}

fn is_runtime_unavailable(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("runtime") || lower.contains("webview2")
}

pub(super) fn scenario_webview2(run: &mut ScenarioRun) -> Result<(), &'static str> {
    if !xy_reader_platform::browser::assist::webview2_runtime_available() {
        run.skip_step("webview2_runtime", "webview2_runtime_missing");
        run.skipped = true;
        return Ok(());
    }
    let url = match env_text("XINGYUE_TEST_WEBVIEW_URL") {
        Some(url) => url,
        None => {
            run.step(
                "webview2_fixture_env",
                "fail",
                0,
                Some("fixture_webview_url_missing"),
            );
            return Err("fixture_webview_url_missing");
        }
    };
    let binary = pack_root()
        .join("browser-assist")
        .join("browser-assist.exe");
    let version = run.check("webview2_sidecar_version", || {
        let output = std::process::Command::new(&binary)
            .arg("--version")
            .output()
            .map_err(|_| "browser_assist_missing")?;
        if !output.status.success() {
            return Err("browser_assist_version_failed");
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !text.starts_with("browser-assist ") {
            return Err("browser_assist_version_invalid");
        }
        Ok(text)
    })?;
    run.set_fact("sidecar_version", json!(version));
    let request = WebPageRequest {
        url,
        html: String::new(),
        wait_ms: 3000,
        script: "document.body.getAttribute('data-fixture') || ''".into(),
    };
    let started = Instant::now();
    let result =
        SidecarPageExecutor::new(binary).execute(&request, &xy_reader_model::SourceCancel::new());
    let duration_ms = ms_u64(started.elapsed());
    match result {
        Ok(response) if response.script_result.as_deref() == Some("XINGYUE_WEBVIEW2_OK") => {
            run.step("webview2_page", "pass", duration_ms, None);
            run.set_fact("webview2_script_result", json!("XINGYUE_WEBVIEW2_OK"));
            run.add_metric_sample(
                "webview_js_roundtrip",
                ms_f64(started.elapsed()),
                "WebView2 本地页加载与 JS 回传（单样本，脚本 -Perf 汇总）",
            );
            Ok(())
        }
        Ok(_) => {
            run.step(
                "webview2_page",
                "fail",
                duration_ms,
                Some("webview_script_result_mismatch"),
            );
            Err("webview_script_result_mismatch")
        }
        Err(WebPageError::Unavailable(message)) if is_runtime_unavailable(&message) => {
            run.skip_step("webview2_page", "webview2_runtime_missing");
            run.skipped = true;
            Ok(())
        }
        Err(WebPageError::Timeout) => {
            run.step(
                "webview2_page",
                "fail",
                duration_ms,
                Some("webview_page_timeout"),
            );
            Err("webview_page_timeout")
        }
        Err(WebPageError::Protocol(_)) => {
            run.step(
                "webview2_page",
                "fail",
                duration_ms,
                Some("webview_protocol_error"),
            );
            Err("webview_protocol_error")
        }
        Err(_) => {
            run.step(
                "webview2_page",
                "fail",
                duration_ms,
                Some("webview_page_failed"),
            );
            Err("webview_page_failed")
        }
    }
}

fn collect_json_files(dir: &std::path::Path, depth: usize, out: &mut Vec<std::path::PathBuf>) {
    if depth > 2 || out.len() >= 64 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    for path in paths {
        if out.len() >= 64 {
            break;
        }
        if path.is_dir() {
            collect_json_files(&path, depth + 1, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            out.push(path);
        }
    }
}

struct ExternalImport {
    imported_sources: usize,
    first_source_url: Option<String>,
}

fn import_external_corpus(
    host: &mut ReaderSliceHost,
    max_sources: usize,
) -> Result<ExternalImport, &'static str> {
    let dir = env_path("XINGYUE_TEST_EXTERNAL_CORPUS_DIR").ok_or("external_corpus_missing")?;
    if !dir.is_dir() {
        return Err("external_corpus_missing");
    }
    let mut files = Vec::new();
    collect_json_files(&dir, 0, &mut files);
    let mut imported = 0usize;
    let mut first_url: Option<String> = None;
    for file in files {
        if imported >= max_sources {
            break;
        }
        let Ok(meta) = std::fs::metadata(&file) else {
            continue;
        };
        if meta.len() > 64 * 1024 * 1024 {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let items: Vec<Value> = match value {
            Value::Array(items) => items,
            Value::Object(map) => vec![Value::Object(map)],
            _ => continue,
        };
        for item in items {
            if imported >= max_sources {
                break;
            }
            if first_url.is_none() {
                first_url = item
                    .get("bookSourceUrl")
                    .and_then(Value::as_str)
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty());
            }
            let Ok(single) = serde_json::to_string(&item) else {
                continue;
            };
            let now = host.now_ms();
            if let Ok(summary) = host.sources_mut().import_json(&single, now) {
                imported += summary.imported_count + summary.updated_count;
            }
        }
    }
    if imported == 0 {
        return Err("external_corpus_no_valid_sources");
    }
    Ok(ExternalImport {
        imported_sources: imported,
        first_source_url: first_url,
    })
}

fn external_binary() -> std::path::PathBuf {
    pack_root()
        .join("browser-assist")
        .join("browser-assist.exe")
}

fn run_external_webview(url: Option<&str>, run: &mut ScenarioRun) {
    let started = Instant::now();
    let Some(url) = url else {
        run.skip_step("external_webview", "external_url_missing");
        return;
    };
    if !xy_reader_platform::browser::assist::webview2_runtime_available() {
        run.skip_step("external_webview", "webview2_runtime_missing");
        return;
    }
    let binary = external_binary();
    if !binary.is_file() {
        run.skip_step("external_webview", "browser_assist_missing");
        return;
    }
    let request = WebPageRequest {
        url: url.to_string(),
        html: String::new(),
        wait_ms: 1500,
        script: "document.title".into(),
    };
    match SidecarPageExecutor::new(binary).execute(&request, &xy_reader_model::SourceCancel::new())
    {
        Ok(_) => run.step("external_webview", "pass", ms_u64(started.elapsed()), None),
        Err(WebPageError::Timeout) => run.step(
            "external_webview",
            "skip",
            ms_u64(started.elapsed()),
            Some("external_webview_timeout"),
        ),
        Err(_) => run.step(
            "external_webview",
            "skip",
            ms_u64(started.elapsed()),
            Some("external_webview_failed"),
        ),
    }
}

fn run_external_detail_content(
    host: &mut ReaderSliceHost,
    key: &str,
    run: &mut ScenarioRun,
) -> (bool, bool) {
    let started = Instant::now();
    let detail = match host.detail_mut().load(key) {
        BookDetailState::Ready(detail) if !detail.chapters.is_empty() => detail.clone(),
        _ => {
            run.step(
                "external_detail",
                "skip",
                ms_u64(started.elapsed()),
                Some("external_detail_failed"),
            );
            return (false, false);
        }
    };
    let _ = detail;
    run.step("external_detail", "pass", ms_u64(started.elapsed()), None);
    let content_started = Instant::now();
    let now = host.now_ms();
    let Some(book_id) = (match host.detail_mut().add_to_shelf(now) {
        BookDetailActionState::Added(added) => Some(added.book_id.clone()),
        _ => None,
    }) else {
        run.step(
            "external_content",
            "skip",
            ms_u64(content_started.elapsed()),
            Some("external_shelf_add_failed"),
        );
        return (true, false);
    };
    let task = match host.reader_mut().begin_open(&book_id) {
        ReaderOpenAction::Load(task) => task,
        _ => {
            run.step(
                "external_content",
                "skip",
                ms_u64(content_started.elapsed()),
                Some("external_reader_open_failed"),
            );
            return (true, false);
        }
    };
    let outcome = task.run();
    if host.reader_mut().finish_chapter_load(outcome)
        && *host.reader().status() == ReaderStatus::Ready
        && host.reader().content().is_some()
    {
        run.step(
            "external_content",
            "pass",
            ms_u64(content_started.elapsed()),
            None,
        );
        (true, true)
    } else {
        run.step(
            "external_content",
            "skip",
            ms_u64(content_started.elapsed()),
            Some("external_content_failed"),
        );
        (true, false)
    }
}

fn scenario_external_smoke(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    let imported = run.check("external_corpus_import", || {
        import_external_corpus(host, 3).map_err(|_| "external_corpus_import_failed")
    })?;
    let query = env_text("XINGYUE_EXTERNAL_QUERY").unwrap_or_else(|| "剑来".into());
    let search_started = Instant::now();
    let state = host.search_mut().search(&query).clone();
    let mut detail_key: Option<String> = None;
    let mut search_result = "empty_results";
    let mut result_count = 0usize;
    match state {
        SearchState::Ready(items) | SearchState::Partial { items, .. } if !items.is_empty() => {
            search_result = "pass";
            result_count = items.len();
            detail_key = items.first().map(|item| item.detail_key.clone());
            run.step(
                "external_search",
                "pass",
                ms_u64(search_started.elapsed()),
                None,
            );
        }
        SearchState::Empty => {
            run.step(
                "external_search",
                "skip",
                ms_u64(search_started.elapsed()),
                Some("empty_results"),
            );
        }
        SearchState::Error(_) => {
            search_result = "search_failed";
            run.step(
                "external_search",
                "skip",
                ms_u64(search_started.elapsed()),
                Some("search_failed"),
            );
        }
        _ => {
            search_result = "search_unsettled";
            run.step(
                "external_search",
                "skip",
                ms_u64(search_started.elapsed()),
                Some("search_unsettled"),
            );
        }
    }
    let (detail_ok, content_ok) = if let Some(key) = detail_key.as_deref() {
        run_external_detail_content(host, key, run)
    } else {
        run.skip_step("external_detail", "no_search_result");
        run.skip_step("external_content", "no_search_result");
        (false, false)
    };
    run_external_webview(imported.first_source_url.as_deref(), run);
    let summary = json!({
        "mode": "smoke",
        "corpus_sources_imported": imported.imported_sources,
        "search_result": search_result,
        "search_items": result_count,
        "detail_ok": detail_ok,
        "content_ok": content_ok,
        "note": "真实站点失败仅分类记录，不代表本地功能失败；不自动宣称真实外网兼容完整通过",
    });
    run.set_fact("external", summary);
    run.add_metric_sample(
        "external_search_round",
        ms_f64(search_started.elapsed()),
        "external-smoke 单次真实站点搜索轮次（单样本）",
    );
    Ok(())
}

fn scenario_external_stress(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
) -> Result<(), &'static str> {
    let duration_seconds = env_text("XINGYUE_TEST_DURATION_SECONDS")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(30)
        .clamp(1, 3600);
    let concurrency = env_text("XINGYUE_TEST_CONCURRENCY")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(4)
        .clamp(1, 64);
    let imported = run.check("external_corpus_import", || {
        import_external_corpus(host, concurrency).map_err(|_| "external_corpus_import_failed")
    })?;
    // 取消路径：启动会话后立即停止，期望 Stopped；不阻塞等待后台 join（取消令牌会终止请求）。
    let task = host.search_mut().prepare_search_session("压力取消");
    let (_rx, handle) = spawn_session_thread(task);
    std::thread::sleep(Duration::from_millis(30));
    let stopped = host.search_mut().stop_search();
    if stopped && matches!(host.search().state(), SearchState::Stopped { .. }) {
        run.step("external_cancel", "pass", 30, None);
    } else {
        run.step("external_cancel", "skip", 30, Some("cancel_not_exercised"));
    }
    drop(handle);

    let query = env_text("XINGYUE_EXTERNAL_QUERY").unwrap_or_else(|| "剑来".into());
    let started = Instant::now();
    let mut iterations = 0usize;
    let mut successes = 0usize;
    let mut empties = 0usize;
    let mut errors = 0usize;
    let mut samples: Vec<f64> = Vec::new();
    let deadline = Duration::from_secs(duration_seconds);
    while started.elapsed() < deadline || iterations == 0 {
        let round_start = Instant::now();
        let state = host.search_mut().search(&query).clone();
        let elapsed = ms_f64(round_start.elapsed());
        iterations += 1;
        if samples.len() < 500 {
            samples.push(elapsed);
        }
        match state {
            SearchState::Ready(items) | SearchState::Partial { items, .. } if !items.is_empty() => {
                successes += 1;
            }
            SearchState::Empty => empties += 1,
            _ => errors += 1,
        }
        if iterations >= 5000 {
            break;
        }
    }
    let total_ms = ms_f64(started.elapsed());
    run.check("external_stress_rounds", || {
        if iterations > 0 && !samples.is_empty() {
            Ok(())
        } else {
            Err("external_stress_no_rounds")
        }
    })?;
    run.metrics.push(metric_json(
        "external_search_round",
        "ms",
        samples,
        "external-stress 搜索轮次耗时样本（最多保留 500 条；不自动宣称阈值达标）",
    ));
    let summary = json!({
        "mode": "stress",
        "corpus_sources_imported": imported.imported_sources,
        "duration_seconds_requested": duration_seconds,
        "duration_ms_actual": total_ms,
        "concurrency_requested": concurrency,
        "iterations": iterations,
        "search_success": successes,
        "search_empty": empties,
        "search_error": errors,
        "cancel_exercised": stopped,
        "note": "真实站点失败仅分类记录；阈值冻结由 XY-PLAN-030/032 评审，不由本报告代替",
    });
    run.set_fact("external", summary);
    Ok(())
}

pub(super) fn scenario_external(
    host: &mut ReaderSliceHost,
    run: &mut ScenarioRun,
    stress: bool,
) -> Result<(), &'static str> {
    if stress {
        scenario_external_stress(host, run)
    } else {
        scenario_external_smoke(host, run)
    }
}
