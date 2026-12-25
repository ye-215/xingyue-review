//! E5 Host 切换回归：
//! - 默认 `EngineBackend::Native` 与显式 `Legacy` 均通过同一在线流程（搜索→详情→加书架→更新目录→正文）；
//! - `Legacy` 作为回退演练（改后端重启即可回到旧链路）；
//! - Native 下 Reader 各异步任务入口（XY-IMPL-032：open/open_at/jump/retry/next/previous）回归；
//! - 缓存清理后重新打开仍可经 Native 重新抓取（SourceCache/章节缓存清除路径）。

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

mod common;

use common::*;
use tempfile::tempdir;
use xy_reader_feature::*;
use xy_reader_host::{EngineBackend, ReaderSliceHost};

struct Site {
    port: u16,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Site {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let handle = thread::spawn(move || {
            while !stop_thread.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = serve(stream, port);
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
            stop,
            handle: Some(handle),
        }
    }

    fn base(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn source_json(&self) -> String {
        let base = self.base();
        format!(
            r#"[{{
                "bookSourceName": "E5源",
                "bookSourceUrl": "{base}",
                "enabled": true,
                "enabledExplore": false,
                "bookSourceType": 0,
                "searchUrl": "http://127.0.0.1:{port}/s?q={{{{key}}}}&page={{{{page}}}}",
                "ruleSearch": {{
                    "bookList": "class.book",
                    "name": "tag.h3@text@js:result + 'JS'",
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
            }}]"#,
            port = self.port
        )
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn serve(mut stream: TcpStream, _port: u16) -> std::io::Result<()> {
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
    let path = target.split('?').next().unwrap_or(&target).to_string();
    let body = match path.as_str() {
        "/s" => r#"<html><body><div class="book"><a href="/book/1"><h3>山海夜行</h3></a><span class="author">作者甲</span></div></body></html>"#.to_string(),
        "/book/1" => r#"<html><body><h1 class="title">山海夜行</h1><span class="author">作者甲</span><span class="intro">一段简介。</span><a class="toc" href="/toc/1">目录</a></body></html>"#.to_string(),
        "/toc/1" => r#"<html><body><div class="chapter"><a href="/c/1">第一章 启程</a></div><div class="chapter"><a href="/c/2">第二章 夜航</a></div></body></html>"#.to_string(),
        "/c/1" => format!(r#"<html><body><div class="ctitle">第一章 启程</div><div class="content"><p>第一章 启程，内容足够长以通过源引擎的最小有效字数校验：清晨的渡口薄雾未散，少年背起行囊踏上石阶，远处的钟声穿过长街与屋檐，落在水面上一层一层荡开。</p></div></body></html>"#),
        "/c/2" => format!(r#"<html><body><div class="ctitle">第二章 夜航</div><div class="content"><p>第二章 夜航，内容同样足够长以通过源引擎的最小有效字数校验：夜色里船灯一盏接一盏亮起，船夫解开缆绳，江风把帆吹得鼓鼓作响，岸边灯火渐次退到身后。</p></div></body></html>"#),
        _ => "<html><body>not found</body></html>".to_string(),
    };
    let status = if path == "/missing" { 404 } else { 200 };
    let response = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}",
        len = body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn run_online_flow(backend: EngineBackend, site: &Site) -> (i64, i64, i64) {
    let dir = tempdir().unwrap();
    let fixture = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open_in_memory_with_engine_backend(
        dir.path().join("cache"),
        fixture.clone(),
        format!("e5-device-{}", backend.label()),
        backend,
    )
    .unwrap();
    host.sources_mut()
        .import_json(&site.source_json(), 1_000)
        .unwrap();

    let t0 = Instant::now();
    let results = match host.search_mut().search("山海") {
        SearchState::Ready(results) => results.clone(),
        other => panic!("{backend:?}: expected search Ready, got {other:?}"),
    };
    let search_ms = t0.elapsed().as_millis() as i64;
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "山海夜行JS", "{backend:?}");
    assert_eq!(results[0].source_key, site.base());
    let detail_key = results[0].detail_key.clone();

    let t1 = Instant::now();
    let detail = match host.detail_mut().load(&detail_key) {
        BookDetailState::Ready(detail) => detail.clone(),
        other => panic!("{backend:?}: expected detail Ready, got {other:?}"),
    };
    let detail_ms = t1.elapsed().as_millis() as i64;
    assert_eq!(detail.name, "山海夜行");
    assert_eq!(detail.chapters.len(), 2);

    let added = match host.detail_mut().add_to_shelf(2_000) {
        BookDetailActionState::Added(added) => added.clone(),
        other => panic!("{backend:?}: expected added, got {other:?}"),
    };
    let book_id = added.book_id.clone();
    let updated = match host.detail_mut().update_catalog(&book_id, 2_500) {
        BookDetailActionState::Updated(updated) => updated.clone(),
        other => panic!("{backend:?}: expected updated, got {other:?}"),
    };
    assert_eq!(updated.chapter_count, 2);

    let t2 = Instant::now();
    assert_eq!(
        host.reader_mut().open(&book_id),
        ReaderStatus::Ready,
        "{backend:?}"
    );
    let open_ms = t2.elapsed().as_millis() as i64;
    let snapshot = host.reader().snapshot();
    assert!(
        snapshot.page_text.contains("第一章 启程"),
        "{backend:?}: {snapshot:?}"
    );
    assert_eq!(fixture.fetches(), 0, "{backend:?}: 真实源不应落到夹具");

    // 缓存清理后重新打开：Native 应经 SourceCache/章节缓存清理路径重新抓取。
    let cleared = host.maintenance_mut().clear_cache(None);
    assert!(cleared.is_ok(), "{backend:?}: clear cache should succeed");
    assert_eq!(
        host.reader_mut().open(&book_id),
        ReaderStatus::Ready,
        "{backend:?}"
    );
    assert!(
        host.reader().snapshot().page_text.contains("第一章 启程"),
        "{backend:?}"
    );
    (search_ms, detail_ms, open_ms)
}

#[test]
fn default_native_backend_full_online_flow() {
    let site = Site::start();
    let (search_ms, detail_ms, open_ms) = run_online_flow(EngineBackend::Native, &site);
    // Native/Legacy 主线程耗时记录（毫秒）；不断言绝对阈值，避免 CI 抖动造成假失败。
    eprintln!(
        "E5 host timing native: search={search_ms}ms detail={detail_ms}ms reader_open={open_ms}ms"
    );
}

#[test]
fn legacy_backend_fallback_drill_still_works() {
    let site = Site::start();
    let (search_ms, detail_ms, open_ms) = run_online_flow(EngineBackend::Legacy, &site);
    eprintln!(
        "E5 host timing legacy: search={search_ms}ms detail={detail_ms}ms reader_open={open_ms}ms"
    );
}

#[test]
fn native_reader_async_entrypoints_regression() {
    let site = Site::start();
    let dir = tempdir().unwrap();
    let fixture = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open_in_memory_with_engine_backend(
        dir.path().join("cache"),
        fixture,
        "e5-reader-device",
        EngineBackend::Native,
    )
    .unwrap();
    host.sources_mut()
        .import_json(&site.source_json(), 1_000)
        .unwrap();
    let results = match host.search_mut().search("山海") {
        SearchState::Ready(results) => results.clone(),
        other => panic!("expected Ready, got {other:?}"),
    };
    let detail = match host.detail_mut().load(&results[0].detail_key) {
        BookDetailState::Ready(detail) => detail.clone(),
        other => panic!("expected detail Ready, got {other:?}"),
    };
    let added = match host.detail_mut().add_to_shelf(2_000) {
        BookDetailActionState::Added(added) => added.clone(),
        other => panic!("expected added, got {other:?}"),
    };
    let book_id = added.book_id.clone();

    // begin_open → finish_chapter_load：打开续读章（第 1 章）。
    let open_task = host.reader_mut().begin_open(&book_id);
    assert!(
        matches!(open_task, ReaderOpenAction::Load(_)),
        "open action"
    );
    let ReaderOpenAction::Load(task) = open_task else {
        unreachable!()
    };
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().title, "第一章 启程");

    // begin_next_chapter → finish：切到第 2 章。
    let task = host
        .reader_mut()
        .begin_next_chapter()
        .expect("next chapter task");
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().title, "第二章 夜航");
    assert!(host.reader().snapshot().page_text.contains("第二章 夜航"));

    // begin_previous_chapter → finish：回到第 1 章。
    let task = host
        .reader_mut()
        .begin_previous_chapter()
        .expect("previous chapter task");
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().title, "第一章 启程");

    // begin_jump_in_book → finish：跳到第 2 章偏移 2。
    let task = host
        .reader_mut()
        .begin_jump_in_book(1, 2)
        .expect("jump task");
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().title, "第二章 夜航");
    assert_eq!(host.reader().offset(), 2);

    // begin_retry_current → finish：重试当前章保持位置。
    let task = host.reader_mut().begin_retry_current().expect("retry task");
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().title, "第二章 夜航");

    // begin_open_at → finish：直接从指定章节/偏移打开（书签/目录路径）。
    let ReaderOpenAction::Load(task) = host.reader_mut().begin_open_at(&book_id, 1, 0) else {
        panic!("expected open_at load action");
    };
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().title, "第二章 夜航");
    assert_eq!(detail.chapters.len(), 2);
}
