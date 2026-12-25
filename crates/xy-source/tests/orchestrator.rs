//! T14 多源搜索编排：并发上限、单源超时、取消、合并去重、备用词/发现回退。
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;
use xy_domain::{BookSource, CancelToken, XyError};
use xy_source::{SearchBatchOptions, SearchVia, SourceEngine};

type Handler = Arc<dyn Fn(&str) -> (u16, &'static str, String) + Send + Sync>;

fn spawn_server(handler: Handler) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { break };
            let h = handler.clone();
            thread::spawn(move || {
                let mut buf = [0u8; 8192];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let target = req
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/");
                let (status, ct, body) = h(target);
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(body.as_bytes());
                let _ = s.flush();
            });
        }
    });
    format!("http://{addr}")
}

fn book_html(items: &[(&str, &str)]) -> String {
    let mut s = String::from("<html><body>");
    for (name, href) in items {
        s.push_str(&format!(
            r#"<div class="book"><h3 class="name">{name}</h3><a class="link" href="{href}">详情</a></div>"#
        ));
    }
    s.push_str("</body></html>");
    s
}

fn source(base: &str, name: &str, search_path: &str) -> BookSource {
    let sep = if search_path.contains('?') { '&' } else { '?' };
    BookSource {
        url: base.to_string(),
        name: name.to_string(),
        search_url: Some(format!("{base}{search_path}{sep}q={{{{key}}}}")),
        rule_search_json: json!({
            "bookList": "class.book",
            "name": "class.name@text",
            "bookUrl": "class.link@href"
        })
        .to_string(),
        ..Default::default()
    }
}

fn engine() -> SourceEngine {
    SourceEngine::permissive(None).unwrap()
}

#[test]
fn batch_search_merges_dedupes_and_keeps_source_order() {
    let base = spawn_server(Arc::new(|target: &str| {
        if target.starts_with("/s/a") {
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("Shared", "/book/shared"), ("OnlyA", "/book/a")]),
            )
        } else if target.starts_with("/s/b") {
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("Shared", "/book/shared"), ("OnlyB", "/book/b")]),
            )
        } else {
            (404, "text/plain; charset=utf-8", "not found".into())
        }
    }));
    let sources = vec![
        source(&base, "A", "/s/a"),
        source(&base, "ERR", "/s/err"),
        source(&base, "B", "/s/b"),
    ];
    let opts = SearchBatchOptions::default()
        .with_concurrency(3)
        .with_timeout(Duration::from_secs(3))
        .with_explore_fallback(false);
    let out = engine()
        .search_batch(&sources, "剑来", 1, &opts, CancelToken::new())
        .unwrap();
    assert_eq!(
        out.items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Shared", "OnlyA", "OnlyB"]
    );
    assert_eq!(out.deduped_count, 1);
    assert_eq!(
        out.sources
            .iter()
            .map(|s| s.source_name.as_str())
            .collect::<Vec<_>>(),
        vec!["A", "ERR", "B"]
    );
    assert!(out.sources[0].ok && out.sources[2].ok);
    assert!(!out.sources[1].ok);
    assert!(matches!(
        out.sources[1].error,
        Some(XyError::Network {
            status: Some(404),
            ..
        })
    ));
    assert_eq!(out.succeeded_sources, 2);
    assert_eq!(out.failed_sources, 1);
    assert!(out.sources[0].via == Some(SearchVia::Search));
}

#[test]
fn batch_search_respects_concurrency_limit() {
    let active = Arc::new(AtomicUsize::new(0));
    let max_active = Arc::new(AtomicUsize::new(0));
    let active_c = active.clone();
    let max_c = max_active.clone();
    let base = spawn_server(Arc::new(move |target: &str| {
        let now = active_c.fetch_add(1, Ordering::SeqCst) + 1;
        max_c.fetch_max(now, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(120));
        active_c.fetch_sub(1, Ordering::SeqCst);
        let name = target
            .split("src=")
            .nth(1)
            .and_then(|v| v.split('&').next())
            .unwrap_or("x")
            .to_string();
        (
            200,
            "text/html; charset=utf-8",
            book_html(&[(&name, &format!("/book/{name}"))]),
        )
    }));
    let sources: Vec<BookSource> = (0..4)
        .map(|i| source(&base, &format!("S{i}"), &format!("/work?src={i}")))
        .collect();
    let opts = SearchBatchOptions::default()
        .with_concurrency(2)
        .with_timeout(Duration::from_secs(5))
        .with_explore_fallback(false);
    let out = engine()
        .search_batch(&sources, "k", 1, &opts, CancelToken::new())
        .unwrap();
    assert_eq!(out.items.len(), 4);
    assert_eq!(
        max_active.load(Ordering::SeqCst),
        2,
        "在途源数量必须被 max_concurrency 限制"
    );
}

#[test]
fn per_source_timeout_is_reported_without_blocking_batch() {
    let base = spawn_server(Arc::new(|target: &str| {
        if target.starts_with("/slow") {
            thread::sleep(Duration::from_millis(500));
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("Slow", "/book/slow")]),
            )
        } else {
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("Fast", "/book/fast")]),
            )
        }
    }));
    let sources = vec![
        source(&base, "SLOW", "/slow"),
        source(&base, "FAST", "/fast"),
    ];
    let opts = SearchBatchOptions::default()
        .with_concurrency(2)
        .with_timeout(Duration::from_millis(120))
        .with_explore_fallback(false);
    let started = Instant::now();
    let out = engine()
        .search_batch(&sources, "k", 1, &opts, CancelToken::new())
        .unwrap();
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_millis(450),
        "超时源不应阻塞整体返回: {elapsed:?}"
    );
    assert!(out.sources[0].timed_out && !out.sources[0].ok);
    assert!(matches!(
        &out.sources[0].error,
        Some(XyError::Network { message, retryable: true, .. }) if message.contains("source_timeout")
    ));
    assert!(out.sources[1].ok, "其他源应正常返回");
    assert_eq!(
        out.items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Fast"]
    );
}

#[test]
fn cancel_aborts_batch_promptly() {
    let base = spawn_server(Arc::new(|_target: &str| {
        thread::sleep(Duration::from_millis(500));
        (
            200,
            "text/html; charset=utf-8",
            book_html(&[("Slow", "/book/slow")]),
        )
    }));
    let sources = vec![source(&base, "SLOW", "/slow")];
    let opts = SearchBatchOptions::default().with_timeout(Duration::from_secs(5));
    let token = CancelToken::new();
    let token_worker = token.clone();
    let handle = thread::spawn(move || {
        let started = Instant::now();
        let result = engine().search_batch(&sources, "k", 1, &opts, token_worker);
        (result, started.elapsed())
    });
    thread::sleep(Duration::from_millis(100));
    token.cancel();
    let (result, elapsed) = handle.join().unwrap();
    assert!(
        matches!(result, Err(XyError::Cancelled)),
        "父令牌取消应返回 Cancelled"
    );
    assert!(
        elapsed < Duration::from_millis(450),
        "取消应及时生效: {elapsed:?}"
    );

    // 预取消立即返回
    let pre = CancelToken::new();
    pre.cancel();
    let sources = vec![source(&base, "SLOW", "/slow")];
    assert!(matches!(
        engine().search_batch(&sources, "k", 1, &SearchBatchOptions::default(), pre),
        Err(XyError::Cancelled)
    ));
}

#[test]
fn fallback_keys_and_explore_fallback_options() {
    let base = spawn_server(Arc::new(|target: &str| {
        if target.starts_with("/s/fallback") {
            if target.contains("q=hit") {
                (
                    200,
                    "text/html; charset=utf-8",
                    book_html(&[("HitBook", "/book/hit")]),
                )
            } else {
                (
                    200,
                    "text/html; charset=utf-8",
                    "<div class=\"empty\">无结果</div>".into(),
                )
            }
        } else if target.starts_with("/explore") {
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("ExploreBook", "/book/exp")]),
            )
        } else {
            (404, "text/plain; charset=utf-8", "not found".into())
        }
    }));
    let src = source(&base, "FB", "/s/fallback");
    let opts = SearchBatchOptions::default()
        .with_fallback_keys(vec!["miss".into(), "hit".into()])
        .with_explore_fallback(false);
    let out = engine()
        .search_batch(&[src], "miss", 1, &opts, CancelToken::new())
        .unwrap();
    assert!(out.sources[0].ok);
    assert_eq!(out.sources[0].used_key.as_deref(), Some("hit"));
    assert_eq!(out.items[0].name, "HitBook");

    // 搜索 404 且禁用发现回退 → 失败
    let mut err_src = source(&base, "ERR", "/s/err");
    err_src.explore_url = Some(format!("{base}/explore/{{{{page}}}}"));
    err_src.rule_explore_json = json!({"bookList": "class.book"}).to_string();
    let opts = SearchBatchOptions::default().with_explore_fallback(false);
    let out = engine()
        .search_batch(&[err_src.clone()], "miss", 1, &opts, CancelToken::new())
        .unwrap();
    assert!(!out.sources[0].ok);

    // 开启发现回退 → via=ExploreFallback
    let opts = SearchBatchOptions::default().with_explore_fallback(true);
    let out = engine()
        .search_batch(&[err_src], "miss", 1, &opts, CancelToken::new())
        .unwrap();
    assert!(out.sources[0].ok);
    assert_eq!(out.sources[0].via, Some(SearchVia::ExploreFallback));
    assert_eq!(out.items[0].name, "ExploreBook");
}

#[test]
fn late_completion_after_timeout_does_not_overwrite_timeout_report() {
    // max_concurrency=1：A 先超时，B 随后启动；A 的迟到成功结果不得覆盖 A 的超时报告。
    let base = spawn_server(Arc::new(|target: &str| {
        if target.starts_with("/slow-a") {
            thread::sleep(Duration::from_millis(550));
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("LateA", "/book/a")]),
            )
        } else {
            thread::sleep(Duration::from_millis(300));
            (
                200,
                "text/html; charset=utf-8",
                book_html(&[("B", "/book/b")]),
            )
        }
    }));
    let sources = vec![source(&base, "A", "/slow-a"), source(&base, "B", "/fast-b")];
    let opts = SearchBatchOptions::default()
        .with_concurrency(1)
        .with_timeout(Duration::from_millis(400))
        .with_explore_fallback(false);
    let out = engine()
        .search_batch(&sources, "k", 1, &opts, CancelToken::new())
        .unwrap();
    assert!(
        out.sources[0].timed_out && !out.sources[0].ok,
        "迟到结果不得覆盖超时: {:?}",
        out.sources[0]
    );
    assert!(out.sources[1].ok, "B 应正常成功: {:?}", out.sources[1]);
    assert_eq!(
        out.items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        vec!["B"]
    );
}
