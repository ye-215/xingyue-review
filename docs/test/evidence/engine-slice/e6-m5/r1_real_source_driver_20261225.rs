//! R-1 真实外网书源验收驱动（XY-PLAN-014 M5-1 / XY-PLAN-009 R-1）。
//!
//! 用两条真实公网书源跑通：导入 → 搜索 → 详情 → 加书架 → 更新目录 → 正文
//! → 换源（候选搜索 + 切换）→ 缓存清理。真实 HTTP(S) 由 Host 生产路径发起，
//! 本地 `ChapterSourceAdapter` 始终拒绝取正文，确保没有夹具回退。

use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_SEARCH_ATTEMPTS: usize = 4;

use serde_json::{json, Value};
use xy_reader_core::{Book, Chapter};
use xy_reader_data::{BookStore, CacheStore, ChapterSourceAdapter, DataError};
use xy_reader_feature::{BookDetailActionState, BookDetailState, ReaderStatus, SearchState};
use xy_reader_host::{EngineBackend, ReaderSliceHost};

struct EmptyFixture {
    fetches: AtomicUsize,
}

impl ChapterSourceAdapter for EmptyFixture {
    fn fetch_text(&self, _book: &Book, _chapter: &Chapter) -> Result<String, DataError> {
        self.fetches.fetch_add(1, Ordering::SeqCst);
        Err(DataError::Source("R-1 禁止夹具正文回退".into()))
    }
}

struct StepLog {
    steps: Vec<Value>,
}

impl StepLog {
    fn record(&mut self, name: &str, started: Instant, detail: Value) {
        let mut value = json!({
            "step": name,
            "ok": true,
            "duration_ms": started.elapsed().as_millis() as u64,
        });
        if let (Some(obj), Some(extra)) = (value.as_object_mut(), detail.as_object()) {
            for (k, v) in extra {
                obj.insert(k.clone(), v.clone());
            }
        }
        self.steps.push(value);
    }

    fn fail(&mut self, name: &str, started: Instant, message: &str, classification: &str) {
        self.steps.push(json!({
            "step": name,
            "ok": false,
            "duration_ms": started.elapsed().as_millis() as u64,
            "error": message,
            "failure_class": classification,
        }));
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn arg(args: &[String], key: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == key)
        .map(|w| w[1].clone())
}

fn classify(message: &str) -> &'static str {
    if message.contains("网络") || message.contains("超时") || message.contains("连接") {
        "network"
    } else if message.contains("规则") || message.contains("解析") || message.contains("详情") {
        "rule"
    } else if message.contains("源") {
        "source"
    } else {
        "unknown"
    }
}

fn run(backend_label: &str, backend: EngineBackend, sources_json: &str, query: &str, author_pref: &str, max_attempts: usize) -> Value {
    let started_at = now_ms();
    let mut log = StepLog { steps: Vec::new() };
    let sources: Vec<Value> = serde_json::from_str(sources_json).unwrap_or_default();
    let source_meta: Vec<Value> = sources
        .iter()
        .map(|s| {
            json!({
                "name": s.get("bookSourceName").and_then(Value::as_str).unwrap_or(""),
                "url": s.get("bookSourceUrl").and_then(Value::as_str).unwrap_or(""),
            })
        })
        .collect();
    let fixture = Arc::new(EmptyFixture {
        fetches: AtomicUsize::new(0),
    });
    let cache_dir = env::temp_dir().join(format!("xy-r1-{backend_label}-{}", now_ms()));
    let mut host = match ReaderSliceHost::open_in_memory_with_engine_backend(
        &cache_dir,
        fixture.clone(),
        "r1-real-device",
        backend,
    ) {
        Ok(h) => h,
        Err(error) => {
            return json!({
                "backend": backend_label, "query": query, "passed": false,
                "error": format!("host_open: {error:?}"), "steps": log.steps,
            });
        }
    };

    let t = Instant::now();
    match host.sources_mut().import_json(sources_json, now_ms()) {
        Ok(summary) => log.record(
            "import",
            t,
            json!({"imported_count": summary.imported_count, "updated_count": summary.updated_count, "failed_count": summary.failed_count, "issues_count": summary.issues.len()}),
        ),
        Err(error) => {
            log.fail("import", t, &error.user_message(), classify(&error.user_message()));
            return finish(backend_label, query, started_at, log, &fixture);
        }
    }

    let primary_source = source_meta
        .first()
        .and_then(|s| s["url"].as_str())
        .unwrap_or("")
        .to_string();
    let secondary_source = source_meta
        .get(1)
        .and_then(|s| s["url"].as_str())
        .unwrap_or("")
        .to_string();
    let t = Instant::now();
    let mut search_attempts = 0usize;
    let mut search_notes: Vec<String> = Vec::new();
    let mut chosen_primary = None;
    let mut search_event = None;
    for attempt in 1..=max_attempts {
        search_attempts = attempt;
        let state = host.search_mut().search(query).clone();
        let (items, failures) = match &state {
            SearchState::Ready(items) => (items.clone(), Vec::new()),
            SearchState::Partial { items, failures } => {
                (items.clone(), failures.iter().map(|f| f.user_message()).collect::<Vec<_>>())
            }
            other => {
                search_notes.push(format!("attempt {attempt}: {other:?}"));
                if attempt < max_attempts {
                    std::thread::sleep(Duration::from_millis(1500));
                }
                continue;
            }
        };
        let primary = items
            .iter()
            .find(|r| {
                r.source_key == primary_source
                    && r.name == query
                    && (!author_pref.is_empty() && r.author == author_pref)
            })
            .or_else(|| {
                items
                    .iter()
                    .find(|r| r.source_key == primary_source && r.name == query)
            })
            .or_else(|| items.iter().find(|r| r.source_key == primary_source))
            .cloned();
        let secondary = items.iter().any(|r| r.source_key == secondary_source);
        let results: Vec<Value> = items
            .iter()
            .map(|r| {
                json!({
                    "source_key": r.source_key, "source_name": r.source_name,
                    "name": r.name, "author": r.author, "detail_key": r.detail_key,
                })
            })
            .collect();
        search_event = Some(json!({
            "ok": true,
            "duration_ms": t.elapsed().as_millis() as u64,
            "results_count": items.len(),
            "results": results,
            "failures": failures,
        }));
        if let Some(sf) = search_notes.last() { let _ = sf; }
        if primary.is_some() && secondary {
            chosen_primary = primary;
            break;
        }
        if let Some(p) = primary.clone() {
            chosen_primary = Some(p);
        }
        let note = format!(
            "attempt {attempt}: primary={} secondary={} failures={:?}",
            chosen_primary.is_some(), secondary, search_notes.last()
        );
        search_notes.push(format!("attempt {attempt} failures: {:?}", failures));
        if attempt < max_attempts {
            std::thread::sleep(Duration::from_millis(1500));
        }
        let _ = note;
    }
    if let Some(mut event) = search_event {
        if let Some(obj) = event.as_object_mut() {
            obj.insert("attempts".into(), json!(search_attempts));
            obj.insert("attempt_notes".into(), json!(search_notes));
        }
        log.steps.push(event);
    } else {
        let msg = format!("search failed after {search_attempts} attempts: {search_notes:?}");
        log.fail("search", t, &msg, "network");
        return finish(backend_label, query, started_at, log, &fixture);
    }
    let Some(primary) = chosen_primary else {
        let msg = format!("primary source returned no result after {search_attempts} attempts: {primary_source}");
        log.fail("search", t, &msg, "rule");
        return finish(backend_label, query, started_at, log, &fixture);
    };

    let t = Instant::now();
    let mut detail = None;
    let mut detail_err = String::new();
    for attempt in 1..=3 {
        match host.detail_mut().load(&primary.detail_key).clone() {
            BookDetailState::Ready(d) => { detail = Some(d); break; }
            other => {
                detail_err = format!("detail state: {other:?}");
                if attempt < 3 { std::thread::sleep(Duration::from_millis(1200)); }
            }
        }
    }
    let Some(detail) = detail else {
        log.fail("detail", t, &detail_err, classify(&detail_err));
        return finish(backend_label, query, started_at, log, &fixture);
    };
    log.record(
        "detail",
        t,
        json!({"name": detail.name, "author": detail.author, "chapter_count": detail.chapters.len()}),
    );
    if std::env::var("R1_PROBE").is_ok() {
        return finish(backend_label, query, started_at, log, &fixture);
    }

    let t = Instant::now();
    let added = match host.detail_mut().add_to_shelf(now_ms()).clone() {
        BookDetailActionState::Added(result) => result,
        other => {
            let msg = format!("add_to_shelf state: {other:?}");
            log.fail("add_to_shelf", t, &msg, "data");
            return finish(backend_label, query, started_at, log, &fixture);
        }
    };
    let book_id = added.book_id.clone();
    log.record(
        "add_to_shelf",
        t,
        json!({"book_id": book_id, "chapter_count": added.chapter_count}),
    );

    let t = Instant::now();
    let updated = match host.detail_mut().update_catalog(&book_id, now_ms()).clone() {
        BookDetailActionState::Updated(result) => result,
        other => {
            let msg = format!("update_catalog state: {other:?}");
            log.fail("update_catalog", t, &msg, "rule");
            return finish(backend_label, query, started_at, log, &fixture);
        }
    };
    log.record(
        "update_catalog",
        t,
        json!({"chapter_count": updated.chapter_count}),
    );

    let t = Instant::now();
    let mut content_ready = false;
    let mut content_msg = String::new();
    for attempt in 1..=3 {
        let status = host.reader_mut().open(&book_id);
        let snapshot = host.reader().snapshot();
        if status == ReaderStatus::Ready && !snapshot.page_text.trim().is_empty() {
            content_ready = true;
            break;
        }
        content_msg = format!("reader open status={status:?} error={:?}", snapshot.error);
        if attempt < 3 { std::thread::sleep(Duration::from_millis(1200)); }
    }
    if !content_ready {
        log.fail("content", t, &content_msg, classify(&content_msg));
        return finish(backend_label, query, started_at, log, &fixture);
    }
    let snapshot = host.reader().snapshot();
    let preview_chars = snapshot.page_text.chars().count();
    log.record(
        "content",
        t,
        json!({"chars": preview_chars, "chapter_index": snapshot.chapter_index, "page_count": snapshot.page_count}),
    );

    let t = Instant::now();
    let mut switch_attempts = 0usize;
    let mut switch_notes: Vec<String> = Vec::new();
    let mut switch_candidate = None;
    let mut candidates_event = None;
    for attempt in 1..=max_attempts {
        switch_attempts = attempt;
        let switch_state = host.shelf_book_switch_candidates(&book_id);
        if let Some(error) = &switch_state.error {
            switch_notes.push(format!("attempt {attempt}: {error}"));
            if attempt < max_attempts {
                std::thread::sleep(Duration::from_millis(1500));
            }
            continue;
        }
        let candidates: Vec<Value> = switch_state
            .candidates
            .iter()
            .map(|c| {
                json!({
                    "source_key": c.source_key, "source_name": c.source_name,
                    "name": c.name, "author": c.author, "chapter_count": c.chapter_count,
                })
            })
            .collect();
        let candidate = switch_state
            .candidates
            .iter()
            .find(|c| c.source_key == secondary_source)
            .or_else(|| switch_state.candidates.iter().find(|c| c.source_key != primary_source))
            .cloned();
        candidates_event = Some(json!({
            "ok": true,
            "duration_ms": t.elapsed().as_millis() as u64,
            "candidates_count": switch_state.candidates.len(),
            "candidates": candidates,
        }));
        if let Some(found) = candidate {
            switch_candidate = Some(found);
            break;
        }
        switch_notes.push(format!("attempt {attempt}: no secondary candidate (count={})", switch_state.candidates.len()));
        if attempt < max_attempts {
            std::thread::sleep(Duration::from_millis(1500));
        }
    }
    if let Some(mut event) = candidates_event {
        if let Some(obj) = event.as_object_mut() {
            obj.insert("attempts".into(), json!(switch_attempts));
            obj.insert("attempt_notes".into(), json!(switch_notes));
        }
        log.steps.push(event);
    }
    let Some(candidate) = switch_candidate else {
        let msg = format!("no switch candidate for second source after {switch_attempts} attempts: {secondary_source}");
        log.fail("switch_candidates", t, &msg, "network");
        return finish(backend_label, query, started_at, log, &fixture);
    };
    let candidate_key = candidate.detail_key.clone();
    let candidate_source = candidate.source_key.clone();

    let t = Instant::now();
    match host.shelf_book_switch_to(&book_id, &candidate_key, now_ms()) {
        Ok(result) => log.record(
            "switch_source",
            t,
            json!({
                "book_id": result.book_id, "source_name": result.source_name,
                "candidate_source": candidate_source, "chapter_count": result.chapter_count,
            }),
        ),
        Err(error) => {
            let msg = error.user_message();
            log.fail("switch_source", t, &msg, classify(&msg));
            return finish(backend_label, query, started_at, log, &fixture);
        }
    }

    let t = Instant::now();
    let mut after_switch_ready = false;
    let mut after_switch_msg = String::new();
    for attempt in 1..=3 {
        let status_after_switch = host.reader_mut().open(&book_id);
        let snapshot_after_switch = host.reader().snapshot();
        if status_after_switch == ReaderStatus::Ready && !snapshot_after_switch.page_text.trim().is_empty() {
            after_switch_ready = true;
            break;
        }
        after_switch_msg = format!(
            "reader after switch status={status_after_switch:?} error={:?}",
            snapshot_after_switch.error
        );
        if attempt < 3 { std::thread::sleep(Duration::from_millis(1200)); }
    }
    if !after_switch_ready {
        log.fail("content_after_switch", t, &after_switch_msg, classify(&after_switch_msg));
        return finish(backend_label, query, started_at, log, &fixture);
    }
    let snapshot_after_switch = host.reader().snapshot();
    log.record(
        "content_after_switch",
        t,
        json!({"chars": snapshot_after_switch.page_text.chars().count(), "chapter_index": snapshot_after_switch.chapter_index}),
    );

    let t = Instant::now();
    let before_cache = host
        .store()
        .list_cache_entries_by_kind("chapter")
        .map(|v| v.len())
        .unwrap_or(0);
    let cleared = host.maintenance_mut().clear_chapter_cache();
    let after_cache = host
        .store()
        .list_cache_entries_by_kind("chapter")
        .map(|v| v.len())
        .unwrap_or(0);
    let books_after = host.store().list_books().map(|v| v.len()).unwrap_or(0);
    match cleared {
        Ok(()) if after_cache == 0 && books_after == 1 => log.record(
            "clear_cache",
            t,
            json!({"before": before_cache, "after": after_cache, "books_after": books_after}),
        ),
        Ok(()) => log.fail(
            "clear_cache",
            t,
            &format!("cache={after_cache} books={books_after}"),
            "data",
        ),
        Err(error) => {
            let msg = error.user_message();
            log.fail("clear_cache", t, &msg, classify(&msg));
        }
    }

    finish(backend_label, query, started_at, log, &fixture)
}

fn finish(
    backend_label: &str,
    query: &str,
    started_at: i64,
    log: StepLog,
    fixture: &EmptyFixture,
) -> Value {
    let passed = log.steps.iter().all(|s| s["ok"].as_bool().unwrap_or(false));
    json!({
        "backend": backend_label,
        "query": query,
        "started_at_unix_ms": started_at,
        "duration_ms": now_ms() - started_at,
        "fixture_fetches": fixture.fetches.load(Ordering::SeqCst),
        "passed": passed,
        "steps": log.steps,
    })
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let sources_path = arg(&args, "--sources").expect("--sources <json>");
    let query = arg(&args, "--query").unwrap_or_else(|| "凡人修仙传".into());
    let author_pref = arg(&args, "--author").unwrap_or_default();
    let max_attempts = arg(&args, "--attempts")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(DEFAULT_SEARCH_ATTEMPTS)
        .max(1);
    let backend = arg(&args, "--backend").unwrap_or_else(|| "native".into());
    let out: Option<PathBuf> = arg(&args, "--out").map(PathBuf::from);
    let sources_json = fs::read_to_string(&sources_path).expect("read sources json");
    let engine = match backend.as_str() {
        "native" => EngineBackend::Native,
        "legacy" => EngineBackend::Legacy,
        other => panic!("unsupported backend: {other}"),
    };
    let result = run(&backend, engine, &sources_json, &query, &author_pref, max_attempts);
    let text = serde_json::to_string_pretty(&result).expect("serialize result");
    println!("{text}");
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(path, format!("{text}\n")).expect("write result");
    }
}
