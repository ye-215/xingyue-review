mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use common::*;
use tempfile::tempdir;
use xy_reader_core::{DictRuleInput, LayoutSpec, SubscriptionKind, SubscriptionSourceDraft};
use xy_reader_data::SubscriptionStore;
use xy_reader_feature::{
    DictionaryStatus, SubscriptionArticlesState, SubscriptionReaderState, SubscriptionSourcesState,
};
use xy_reader_host::ReaderSliceHost;

struct MockSite {
    port: u16,
    fail_dict: Arc<AtomicBool>,
    rss_mode: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl MockSite {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let fail_dict = Arc::new(AtomicBool::new(false));
        let rss_mode = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let fail_thread = fail_dict.clone();
        let rss_thread = rss_mode.clone();
        let requests_thread = requests.clone();
        let stop_thread = stop.clone();
        let handle = thread::spawn(move || {
            while !stop_thread.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = handle_connection(
                            stream,
                            port,
                            &fail_thread,
                            &rss_thread,
                            &requests_thread,
                        );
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
            fail_dict,
            rss_mode,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path)
    }

    fn requests_snapshot(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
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

fn handle_connection(
    mut stream: TcpStream,
    port: u16,
    fail_dict: &AtomicBool,
    rss_mode: &AtomicUsize,
    requests: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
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
    requests.lock().unwrap().push(target.clone());
    let (status, content_type, body) = route(&target, port, fail_dict, rss_mode);
    let reason = match status {
        200 => "OK",
        500 => "Internal Server Error",
        _ => "Error",
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn route(
    target: &str,
    port: u16,
    fail_dict: &AtomicBool,
    rss_mode: &AtomicUsize,
) -> (u16, &'static str, String) {
    let path = target.split('?').next().unwrap_or(target);
    match path {
        "/dict" => {
            if fail_dict.load(Ordering::SeqCst) {
                return (
                    500,
                    "text/html; charset=utf-8",
                    "<html><body>SECRET_DICT_SNIPPET</body></html>".to_string(),
                );
            }
            if target.contains("%E6%9C%AA%E6%94%B6%E5%BD%95") {
                return (
                    200,
                    "text/html; charset=utf-8",
                    "<html><body><div class=\"other\">没有匹配释义</div></body></html>".to_string(),
                );
            }
            (
                200,
                "text/html; charset=utf-8",
                "<html><body><div class=\"meaning\">道心：修道者所守之本心。</div></body></html>"
                    .to_string(),
            )
        }
        "/rss" => match rss_mode.load(Ordering::SeqCst) {
            1 => (
                500,
                "text/plain; charset=utf-8",
                "SECRET_FEED_SNIPPET".to_string(),
            ),
            2 => (
                200,
                "application/xml; charset=utf-8",
                "<rss><channel><item><title>broken".to_string(),
            ),
            3 => (200, "application/rss+xml; charset=utf-8", rss_feed(port, 3)),
            _ => (200, "application/rss+xml; charset=utf-8", rss_feed(port, 2)),
        },
        "/atom" => (200, "application/atom+xml; charset=utf-8", atom_feed(port)),
        _ => (404, "text/plain; charset=utf-8", "not found".to_string()),
    }
}

fn rss_feed(port: u16, count: usize) -> String {
    let mut items = String::new();
    for index in 1..=count {
        let encoded = if index == 1 {
            let mut paragraphs = String::new();
            for paragraph in 1..=60 {
                paragraphs.push_str(&format!(
                    "<p>这是真实 RSS 正文第 {paragraph} 段，来自本地回环站点，包含足够长度用于验证正文清洗、阅读分页以及阅读进度持久化不会在刷新时丢失。</p>"
                ));
            }
            format!("<content:encoded><![CDATA[{paragraphs}]]></content:encoded>")
        } else {
            String::new()
        };
        let hour = 10 - index;
        items.push_str(&format!(
            "<item><title>真实条目 {index}</title><link>/articles/{index}</link><guid>rss-{index}</guid><pubDate>Thu, 25 Dec 2025 {hour:02}:00:00 +0800</pubDate><description>摘要 {index}</description>{encoded}</item>"
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>本地 RSS</title><link>http://127.0.0.1:{port}/</link><description>P4 回环订阅</description>{items}</channel></rss>"#
    )
}

fn atom_feed(port: u16) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><feed xmlns="http://www.w3.org/2005/Atom"><title>本地 Atom</title><id>urn:p4:atom</id><entry><id>atom-1</id><title>Atom 条目</title><link rel="alternate" href="http://127.0.0.1:{port}/atom/1"/><updated>2025-12-25T09:00:00+08:00</updated><summary>Atom 摘要</summary><content type="html">&lt;p&gt;这是 Atom 正文内容，来自本地回环站点。&lt;/p&gt;</content></entry></feed>"#
    )
}

fn dict_input(name: &str, url_rule: &str, show_rule: &str, sort_order: i64) -> DictRuleInput {
    DictRuleInput {
        id: None,
        name: name.to_string(),
        url_rule: url_rule.to_string(),
        show_rule: show_rule.to_string(),
        is_enabled: true,
        sort_order,
    }
}

fn host_with_fixture(dir: &tempfile::TempDir) -> ReaderSliceHost {
    let source = Arc::new(FixtureSource::new());
    ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "p4-device").unwrap()
}

fn source_id_by_url(host: &ReaderSliceHost, url: &str) -> String {
    match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items
            .iter()
            .find(|item| item.source_url == url)
            .unwrap()
            .id
            .clone(),
        other => panic!("expected subscription sources, got {other:?}"),
    }
}

#[test]
fn p4_real_dictionary_rule_js_fixture_and_failures() {
    let site = MockSite::start();
    let dir = tempdir().unwrap();
    let mut host = host_with_fixture(&dir);

    // 夹具规则排序更靠前：固定词命中且不触网；其他词自动落到真实规则。
    host.rules_mut()
        .save_dict(dict_input("夹具词典", "fixture://dict", "", 0), 1_000)
        .unwrap();
    host.rules_mut()
        .save_dict(
            dict_input(
                "回环词典",
                &format!("{}?q={{q}}", site.url("/dict")),
                "class.meaning@text@js:result ? result + '（JS）' : ''",
                1,
            ),
            1_000,
        )
        .unwrap();
    host.rules_mut().load();

    // 1) 真实词典：URL 模板编码查询词 + CSS 显示规则 + QuickJS 脚本求值。
    let state = host.dictionary_mut().lookup("道心");
    assert_eq!(state.status, DictionaryStatus::Ready);
    assert!(state.error.is_none());
    let result = state.result.unwrap();
    assert_eq!(result.attempted_rules, 2);
    let matched = result.matched.unwrap();
    assert_eq!(matched.rule_name, "回环词典");
    assert_eq!(matched.title, "道心");
    assert_eq!(matched.definition, "道心：修道者所守之本心。（JS）");
    assert!(matched.source.starts_with(&site.url("/dict")));
    assert!(site
        .requests_snapshot()
        .iter()
        .any(|target| target.contains("%E9%81%93%E5%BF%83")));

    // 2) 真实规则正常未命中：不伪造释义。
    let state = host.dictionary_mut().lookup("未收录");
    let result = state.result.unwrap();
    assert!(state.error.is_none());
    assert!(result.matched.is_none());
    assert_eq!(result.attempted_rules, 2);

    // 3) 夹具命中短路：新增请求数为 0（无网络降级路径保持可用）。
    let before = site.requests_snapshot().len();
    let state = host.dictionary_mut().lookup("星阅");
    let matched = state.result.unwrap().matched.unwrap();
    assert_eq!(matched.source, "fixture://dict");
    assert_eq!(matched.rule_name, "夹具词典");
    assert_eq!(site.requests_snapshot().len(), before);

    // 4) 真实规则 HTTP 500：失败原因可读且不泄露响应摘要，不回落夹具。
    site.fail_dict.store(true, Ordering::SeqCst);
    let state = host.dictionary_mut().lookup("道心");
    let error = state.error.unwrap();
    assert!(state.result.is_none());
    assert!(error.contains("回环词典"));
    assert!(error.contains("网络连接失败"));
    assert!(!error.contains("SECRET_DICT_SNIPPET"));
    assert!(!error.contains("HTTP 500"));
}

#[test]
fn p4_real_rss_atom_refresh_and_failure_keeps_previous_articles() {
    let site = MockSite::start();
    let dir = tempdir().unwrap();
    let mut host = host_with_fixture(&dir);
    let rss_url = site.url("/rss");
    let draft = SubscriptionSourceDraft {
        source_url: rss_url.clone(),
        name: "真实 RSS".into(),
        kind: SubscriptionKind::Article,
        group_names: vec!["资讯".into()],
    };
    host.subscription_mut().add_source(&draft, 1_000).unwrap();
    let rss_id = source_id_by_url(&host, &rss_url);

    // 1) 真实 RSS 首次刷新：解析标题、相对链接、发布时间与 content:encoded 正文。
    let outcome = host
        .subscription_mut()
        .refresh_source(&rss_id, 2_000)
        .unwrap();
    assert_eq!(outcome.fetched_count, 2);
    assert_eq!(outcome.inserted_count, 2);
    let articles = match host.subscription_mut().load_articles(&rss_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    assert_eq!(articles.len(), 2);
    assert_eq!(articles[0].title, "真实条目 1");
    assert_eq!(articles[0].link, site.url("/articles/1"));
    assert_eq!(articles[1].link, site.url("/articles/2"));
    assert!(!articles.iter().any(|item| item.title.contains("星阅周刊")));

    let first = articles[0].clone();
    let view = match host
        .subscription_mut()
        .open_article(&first.id, &LayoutSpec::default())
    {
        SubscriptionReaderState::ArticleReady(view) => view.clone(),
        other => panic!("expected article ready, got {other:?}"),
    };
    assert!(view.content_text.contains("这是真实 RSS 正文第 1 段"));
    assert!(!view.content_text.contains("示例文章正文"));

    // 2) 小写/大写 HTTP 500：刷新失败，旧条目与已读进度保留，状态记录友好错误。
    host.subscription_mut()
        .open_article(&first.id, &LayoutSpec::default());
    let mut pages_moved = 0usize;
    while host
        .subscription_mut()
        .next_article_page(2_100 + pages_moved as i64)
    {
        pages_moved += 1;
    }
    assert!(pages_moved >= 1);
    site.rss_mode.store(1, Ordering::SeqCst);
    let error = host
        .subscription_mut()
        .refresh_source(&rss_id, 3_000)
        .unwrap_err();
    assert!(error.contains("真实 RSS：网络连接失败"), "error={error}");
    assert!(!error.contains("SECRET_FEED_SNIPPET"));
    let kept = match host.subscription_mut().load_articles(&rss_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].title, "真实条目 1");
    assert!(!kept.iter().any(|item| item.title.contains("星阅周刊")));
    let failed = host
        .store()
        .get_subscription_source(&rss_id)
        .unwrap()
        .unwrap();
    assert_eq!(failed.last_update_status.as_deref(), Some("error"));
    assert_eq!(
        failed.last_update_error.as_deref(),
        Some("真实 RSS：网络连接失败")
    );

    // 3) 坏 XML：解析失败同样保留旧条目，不伪造/不回落夹具。
    site.rss_mode.store(2, Ordering::SeqCst);
    let error = host
        .subscription_mut()
        .refresh_source(&rss_id, 3_100)
        .unwrap_err();
    assert!(error.contains("页面解析失败"), "error={error}");
    let kept = match host.subscription_mut().load_articles(&rss_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    assert_eq!(kept.len(), 2);

    // 4) 恢复后刷新：新增 1 条，已有条目保留已读/进度。
    site.rss_mode.store(3, Ordering::SeqCst);
    let recovered = host
        .subscription_mut()
        .refresh_source(&rss_id, 4_000)
        .unwrap();
    assert_eq!(recovered.fetched_count, 3);
    assert_eq!(recovered.inserted_count, 1);
    assert_eq!(recovered.updated_count, 2);
    let articles = match host.subscription_mut().load_articles(&rss_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected articles, got {other:?}"),
    };
    assert_eq!(articles.len(), 3);
    let first_after = articles.iter().find(|item| item.id == first.id).unwrap();
    assert!(first_after.is_read);
    assert!(first_after.read_progress > 0);

    // 5) 真实 Atom 1.0：link alternate、summary/content 映射为条目。
    let atom_url = site.url("/atom");
    let atom_draft = SubscriptionSourceDraft {
        source_url: atom_url.clone(),
        name: "真实 Atom".into(),
        kind: SubscriptionKind::Article,
        group_names: vec![],
    };
    host.subscription_mut()
        .add_source(&atom_draft, 5_000)
        .unwrap();
    let atom_id = source_id_by_url(&host, &atom_url);
    let atom_outcome = host
        .subscription_mut()
        .refresh_source(&atom_id, 5_100)
        .unwrap();
    assert_eq!(atom_outcome.fetched_count, 1);
    assert_eq!(atom_outcome.inserted_count, 1);
    let atom_articles = match host.subscription_mut().load_articles(&atom_id) {
        SubscriptionArticlesState::Ready { articles, .. } => articles.clone(),
        other => panic!("expected atom articles, got {other:?}"),
    };
    assert_eq!(atom_articles[0].title, "Atom 条目");
    assert_eq!(atom_articles[0].link, site.url("/atom/1"));
    let atom_view = match host
        .subscription_mut()
        .open_article(&atom_articles[0].id, &LayoutSpec::default())
    {
        SubscriptionReaderState::ArticleReady(view) => view.clone(),
        other => panic!("expected atom article ready, got {other:?}"),
    };
    assert!(atom_view.content_text.contains("这是 Atom 正文内容"));
}
