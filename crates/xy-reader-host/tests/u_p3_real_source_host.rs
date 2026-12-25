mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use common::*;
use tempfile::tempdir;
use xy_reader_core::*;
use xy_reader_data::{BookStore, ChapterStore};
use xy_reader_feature::*;
use xy_reader_host::ReaderSliceHost;

/// 本地回环 HTTP 夹具：让 Host 走生产 `with_default_http`（真实 HttpClient + QuickJS），
/// 但响应完全由测试控制，不访问外网。
struct MockSite {
    port: u16,
    fail_b: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl MockSite {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let fail_b = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let fail_b_thread = fail_b.clone();
        let stop_thread = stop.clone();
        let handle = thread::spawn(move || {
            while !stop_thread.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = handle_connection(stream, port, &fail_b_thread);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            fail_b,
            stop,
            handle: Some(handle),
        }
    }

    fn base(&self, prefix: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, prefix)
    }

    fn source_json(&self, name: &str, prefix: &str) -> String {
        let base = self.base(prefix);
        let search_url = format!(
            "http://127.0.0.1:{}/s?q={{{{key}}}}&page={{{{page}}}}&src={}",
            self.port,
            if prefix == "/b" {
                "b"
            } else if prefix == "/c" {
                "fail"
            } else {
                "a"
            }
        );
        // 源 A 的搜索书名带 @js: 后缀，验证 Host 组装使用生产 QuickJS 引擎。
        let search_name = if prefix == "/a" {
            "class.book@tag.h3@text@js:result + 'JS'"
        } else {
            "class.book@tag.h3@text"
        };
        format!(
            r#"[{{
                "bookSourceName": "{name}",
                "bookSourceUrl": "{base}",
                "enabled": true,
                "enabledExplore": false,
                "bookSourceType": 0,
                "searchUrl": "{search_url}",
                "ruleSearch": {{
                    "bookList": "class.book",
                    "name": "{search_name}",
                    "author": "class.author@text",
                    "bookUrl": "tag.a@href"
                }},
                "ruleBookInfo": {{
                    "name": "class.title@text",
                    "author": "class.author@text",
                    "intro": "class.intro@text",
                    "tocUrl": "class.toc@href"
                }},
                "ruleToc": {{
                    "chapterList": "class.chapter",
                    "chapterName": "tag.a@text",
                    "chapterUrl": "tag.a@href"
                }},
                "ruleContent": {{
                    "content": "class.content@html",
                    "title": "class.ctitle@text"
                }}
            }}]"#
        )
    }
}

impl Drop for MockSite {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn handle_connection(mut stream: TcpStream, port: u16, fail_b: &AtomicBool) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut target = String::new();
    {
        let mut reader = BufReader::new(&stream);
        let mut line = String::new();
        if reader.read_line(&mut line)? > 0 {
            target = line.split_whitespace().nth(1).unwrap_or("").to_string();
        }
        loop {
            line.clear();
            if reader.read_line(&mut line)? == 0 || line == "\r\n" || line == "\n" {
                break;
            }
        }
    }
    let (status, body) = route(&target, port, fail_b);
    let reason = if status == 200 {
        "OK"
    } else {
        "Internal Server Error"
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn route(target: &str, port: u16, fail_b: &AtomicBool) -> (u16, String) {
    let path = target.split('?').next().unwrap_or(target);
    if path.starts_with("/b/") && fail_b.load(Ordering::SeqCst) {
        return (
            500,
            "<html><body>SECRET_B_SNIPPET</body></html>".to_string(),
        );
    }
    match path {
        "/s" => {
            if target.contains("src=fail") {
                (500, "<html><body>SECRET_FAIL_SNIPPET</body></html>".to_string())
            } else if target.contains("src=b") {
                (
                    200,
                    r#"<html><body><div class="book"><a href="/b/book/1"><h3>剑来</h3></a><span class="author">乙作者</span></div></body></html>"#.to_string(),
                )
            } else {
                (
                    200,
                    r#"<html><body><div class="book"><a href="/book/1"><h3>剑来</h3></a><span class="author">烽火戏诸侯</span></div></body></html>"#.to_string(),
                )
            }
        }
        "/book/1" => (
            200,
            r#"<html><body><h1 class="title">剑来</h1><span class="author">烽火戏诸侯</span><span class="intro">大千世界，无奇不有。</span><a class="toc" href="/toc/1">目录</a></body></html>"#.to_string(),
        ),
        "/b/book/1" => (
            200,
            r#"<html><body><h1 class="title">剑来·乙源</h1><span class="author">乙作者</span><span class="intro">备用书源详情。</span><a class="toc" href="/b/toc/1">目录</a></body></html>"#.to_string(),
        ),
        "/toc/1" => (
            200,
            r#"<html><body><div class="chapter"><a href="/c/1">第一章 惊蛰</a></div><div class="chapter"><a href="/c/2">第二章 开门</a></div></body></html>"#.to_string(),
        ),
        "/b/toc/1" => (
            200,
            r#"<html><body><div class="chapter"><a href="/b/c/1">第一章 惊蛰</a></div><div class="chapter"><a href="/b/c/2">第二章 开门</a></div></body></html>"#.to_string(),
        ),
        "/c/1" | "/b/c/1" => (
            200,
            format!(
                r#"<html><body><div class="ctitle">第一章 惊蛰</div><div class="content"><p>第一章 惊蛰，天色未亮，少年推开木门，远远望见山道尽头的灯火与长街。</p><p>这一段内容用于验证真实书源正文经过 Host 在线路由、缓存与排版后可以在阅读器中打开，长度足够通过正文校验。</p><p>来源端口：{port}。</p></div></body></html>"#
            ),
        ),
        "/c/2" | "/b/c/2" => (
            200,
            r#"<html><body><div class="ctitle">第二章 开门</div><div class="content"><p>第二章 开门，晨雾散尽，长街上的店铺次第开门，远处传来钟声与叫卖声。</p><p>这一章同样用于验证章节切换时在线路由仍然稳定工作，且正文长度足够满足排版需要。</p></div></body></html>"#.to_string(),
        ),
        _ => (404, "<html><body>not found</body></html>".to_string()),
    }
}

#[test]
fn p3_host_real_source_end_to_end_and_failed_switch_keeps_old_source() {
    let site = MockSite::start();
    let dir = tempdir().unwrap();
    let fixture = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), fixture.clone(), "p3-device")
            .unwrap();

    let source_a = site.source_json("甲源", "/a");
    let summary = host.sources_mut().import_json(&source_a, 1_000).unwrap();
    assert_eq!(summary.imported_count, 1);

    // 真实源：搜索走生产 JS + HttpClient，不混入夹具示例书。
    let results = match host.search_mut().search("剑来") {
        SearchState::Ready(results) => results.clone(),
        other => panic!("expected real search results, got {other:?}"),
    };
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "剑来JS");
    assert_eq!(results[0].source_key, site.base("/a"));
    assert!(results.iter().all(|item| item.name != "苍穹剑录"));
    let detail_key = results[0].detail_key.clone();

    let detail = match host.detail_mut().load(&detail_key) {
        BookDetailState::Ready(detail) => detail.clone(),
        other => panic!("expected detail ready, got {other:?}"),
    };
    assert_eq!(detail.name, "剑来");
    assert_eq!(detail.chapters.len(), 2);
    let added = match host.detail_mut().add_to_shelf(2_000) {
        BookDetailActionState::Added(added) => added.clone(),
        other => panic!("expected added, got {other:?}"),
    };
    let book_id = added.book_id.clone();
    assert_eq!(added.chapter_count, 2);

    // 加入书架后更新目录仍走在线发现。
    let updated = match host.detail_mut().update_catalog(&book_id, 2_500) {
        BookDetailActionState::Updated(updated) => updated.clone(),
        other => panic!("expected updated catalog, got {other:?}"),
    };
    assert_eq!(updated.chapter_count, 2);

    // 阅读正文：Host 在线路由 -> LegacyChapterSource -> 生产 HttpClient/JS。
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    let snapshot = host.reader().snapshot();
    assert!(snapshot.page_text.contains("少年推开木门"), "{snapshot:?}");
    assert_eq!(fixture.fetches(), 0, "真实源不应落到夹具正文源");

    // 加入备用真实源 B，生成换源候选。
    let source_b = site.source_json("乙源", "/b");
    let summary_b = host.sources_mut().import_json(&source_b, 3_000).unwrap();
    assert_eq!(summary_b.imported_count, 1);
    let switch_state = host.shelf_book_switch_candidates(&book_id);
    assert!(
        switch_state.error.is_none(),
        "switch candidates error: {:?}",
        switch_state.error
    );
    assert_eq!(switch_state.candidates.len(), 1, "{switch_state:?}");
    let candidate_key = switch_state.candidates[0].detail_key.clone();
    assert_eq!(switch_state.candidates[0].source_key, site.base("/b"));

    // 让 B 的详情请求返回 500：换源失败必须保留旧源、旧目录与旧正文来源。
    site.fail_b.store(true, Ordering::SeqCst);
    let error = host
        .shelf_book_switch_to(&book_id, &candidate_key, 4_000)
        .unwrap_err();
    let friendly = error.user_message();
    assert!(friendly.contains("网络连接失败"), "{friendly}");
    assert!(!friendly.contains("SECRET_B_SNIPPET"), "{friendly}");
    assert_eq!(
        host.book_switch().snapshot().error.as_deref(),
        Some(friendly.as_str())
    );
    let stored = host.store().get_book(&book_id).unwrap().unwrap();
    assert_eq!(stored.source_key, site.base("/a"));
    assert_eq!(stored.source_name, "甲源");
    assert_eq!(host.store().list_chapters(&book_id).unwrap().len(), 2);
    assert_eq!(
        host.reader().book().map(|book| book.source_key.as_str()),
        Some(site.base("/a").as_str())
    );
}

#[test]
fn p3_partial_and_all_source_failures_are_friendly_and_never_fall_back_to_fixture() {
    let site = MockSite::start();
    let dir = tempdir().unwrap();
    let fixture = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), fixture.clone(), "p3-device")
            .unwrap();

    // 失败源 C：搜索返回 500；此时库内只有真实源，失败后不得回退夹具示例书。
    let source_c = site.source_json("失败源", "/c");
    host.sources_mut().import_json(&source_c, 1_000).unwrap();
    match host.search_mut().search("苍穹") {
        SearchState::Error(message) => {
            assert!(message.contains("全部源失败"), "{message}");
            assert!(message.contains("失败源"), "{message}");
            assert!(message.contains("网络连接失败"), "{message}");
            assert!(!message.contains("SECRET_FAIL_SNIPPET"), "{message}");
        }
        other => panic!("expected all-failed Error, got {other:?}"),
    }

    // 再启用好源 A：部分失败保留成功结果与失败列表。
    let source_a = site.source_json("甲源", "/a");
    host.sources_mut().import_json(&source_a, 2_000).unwrap();
    match host.search_mut().search("剑来") {
        SearchState::Partial { items, failures } => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].name, "剑来JS");
            assert_eq!(failures.len(), 1);
            assert_eq!(failures[0].kind, SourceErrorKind::Network);
            assert_eq!(failures[0].source_name, "失败源");
            let friendly = failures[0].user_message();
            assert!(friendly.contains("网络连接失败"), "{friendly}");
            assert!(!friendly.contains("SECRET_FAIL_SNIPPET"), "{friendly}");
            assert!(items.iter().all(|item| item.name != "苍穹剑录"));
        }
        other => panic!("expected Partial, got {other:?}"),
    }
}
