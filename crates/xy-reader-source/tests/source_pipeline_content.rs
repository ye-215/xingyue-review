//! E5 源引擎页面与正文：explore、目录分页/选项、正文清洗替换链、同步桥与 CPU 池。

mod harness;

use serde_json::json;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::{SourceCancel, SourceErrorKind, SourceRequestContext};
use xy_reader_source::*;

use harness::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn explore_categories_and_books_and_static_line_format() {
    let cats = parse_categories("[{\"title\":\"玄幻\",\"url\":\"/list/{{page}}.html\"},{\"title\":\"都市\",\"url\":\"/city\"}]");
    assert_eq!(cats.len(), 2);
    assert_eq!(cats[0].title, "玄幻");
    let line_cats = parse_categories("玄幻::/x\n都市::/y\n/plain");
    assert_eq!(line_cats.len(), 3);
    assert_eq!(line_cats[2].url, "/plain");

    let mock = MockFetcher::new(|req| {
        if req.url.contains("/list/1.html") {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/8"><h3 class="name">发现书</h3></a><span class="author">发现作者</span></div></body></html>"#,
            ))
        } else {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/9"><h3 class="name">分类书</h3></a></div></body></html>"#,
            ))
        }
    });
    let js = JsPool::new(JsPoolConfig::default(), EnginePorts::none().into_ports());
    let engine = engine_with(mock.clone(), EngineConfig::default(), Some(js));
    let mut s = source("发现源", "http://mock.local");
    s.explore_url = r#"[{"title":"玄幻","url":"/list/{{page}}.html"}]"#.to_string();
    s.rule_explore_json = Some(
        json!({
            "bookList": "class.book",
            "name": "class.name@text",
            "author": "class.author@text",
            "bookUrl": "tag.a@href"
        })
        .to_string(),
    );
    let entry = engine.compiled_for(&s);
    let categories = engine
        .explore_categories(entry.clone(), 1, &SourceCancel::new(), 5_000)
        .await
        .unwrap();
    assert_eq!(categories.len(), 1);
    let books = engine
        .explore_books(entry, 0, 1, &SourceCancel::new(), 5_000)
        .await
        .unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].name, "发现书");
    assert_eq!(books[0].author, "发现作者");
    assert!(mock.last_request().unwrap().url.contains("/list/1.html"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toc_pages_and_chapter_options_reach_request_headers() {
    let mock = MockFetcher::new(|req| {
        let url = req.url.as_str();
        if url.ends_with("/toc/1") {
            Ok(response(
                r#"<html><body><div class="chapter"><a href="/c/1,{&quot;headers&quot;:{&quot;X-Source-Opt&quot;:&quot;yes&quot;}}">第一章</a></div><a class="next" href="/toc/2">下一页</a></body></html>"#,
            ))
        } else if url.ends_with("/toc/2") {
            Ok(response(
                r#"<html><body><div class="chapter"><a href="/c/2">第二章</a></div></body></html>"#,
            ))
        } else if url.starts_with("http://mock.local/c/1") {
            assert!(
                req.headers
                    .iter()
                    .any(|(k, v)| k == "X-Source-Opt" && v == "yes"),
                "headers={:?}",
                req.headers
            );
            Ok(response(&format!(
                r#"<html><body><div class="ctitle">第一章</div><div class="content"><p>{}</p></div></body></html>"#,
                long_para("第一章")
            )))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let engine = engine_with(mock, EngineConfig::default(), None);
    let mut s = source("目录源", "http://mock.local");
    s.rule_toc_json = Some(
        json!({
            "chapterList": "class.chapter",
            "chapterName": "tag.a@text",
            "chapterUrl": "tag.a@href",
            "nextTocUrl": "class.next@href"
        })
        .to_string(),
    );
    let entry = engine.compiled_for(&s);
    let chapters = engine
        .fetch_chapters(
            entry.clone(),
            "http://mock.local/book/1",
            Some("http://mock.local/toc/1"),
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].title, "第一章");
    assert!(
        chapters[0].url.contains(",{"),
        "chapter options kept: {}",
        chapters[0].url
    );
    assert_eq!(chapters[1].url, "http://mock.local/c/2");
    let content = engine
        .load_content(
            entry,
            "http://mock.local/book/1",
            "第一章",
            &chapters[0].url,
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert!(content.content.contains("第一章"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn content_pagination_replace_chain_and_short_failure() {
    let mock = MockFetcher::new(|req| {
        let url = req.url.as_str();
        if url.ends_with("/c/10") {
            Ok(response(&format!(
                r#"<html><body><div class="content"><p>第一页广告词，{}</p><a class="nxt" href="/c/11">下一页</a></div></body></html>"#,
                long_para("第一页")
            )))
        } else if url.ends_with("/c/11") {
            Ok(response(&format!(
                r#"<html><body><div class="content"><p>第二页删掉重复，{}</p></div></body></html>"#,
                long_para("第二页")
            )))
        } else {
            Ok(response(
                r#"<html><body><div class="content"><p>太短了。</p></div></body></html>"#,
            ))
        }
    });
    let engine = engine_with(mock, EngineConfig::default(), None);
    let mut s = source("正文源", "http://mock.local");
    s.rule_content_json = Some(
        json!({
            "content": "class.content@html",
            "nextContentUrl": "class.nxt@href",
            "replaceRegex": "##广告词##替换词##重复##"
        })
        .to_string(),
    );
    let entry = engine.compiled_for(&s);
    let out = engine
        .load_content(
            entry.clone(),
            "http://mock.local/book/1",
            "测试章",
            "http://mock.local/c/10",
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert_eq!(out.pages, 2);
    assert!(out.content.contains("替换词"));
    assert!(!out.content.contains("第一页广告词"));
    assert!(!out.content.contains("重复"));
    assert!(out.content.contains("第一页") && out.content.contains("第二页"));

    let short = engine
        .load_content(
            entry,
            "http://mock.local/book/1",
            "短章",
            "http://mock.local/c/short",
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap_err();
    assert_eq!(short.kind, SourceErrorKind::Parse);
    assert!(short.message.contains("正文过短"));
}

#[test]
fn sync_source_bridges_async_engine_from_sync_thread() {
    let mock = roundtrip_mock();
    let engine = engine_with(mock, EngineConfig::default(), None);
    let sync = SyncSource::new(engine).unwrap();
    let s = source("同步源", "http://mock.local");
    let ctx = SourceRequestContext::default();
    let out = sync
        .search_batch(&[s], "剑来", SearchBatchOptions::default(), &ctx)
        .unwrap();
    assert_eq!(out.items.len(), 1);
    assert_eq!(out.items[0].name, "剑来");
    let entry = sync
        .engine()
        .compiled_for(&source("同步源", "http://mock.local"));
    let detail = sync
        .load_detail(entry.clone(), "http://mock.local/book/1", &ctx)
        .unwrap();
    assert_eq!(detail.chapters.len(), 2);
    let content = sync
        .load_content(
            entry,
            &detail.book_url,
            &detail.chapters[0].title,
            &detail.chapters[0].url,
            &ctx,
        )
        .unwrap();
    assert!(content.content.contains("少年推开木门"));
}

#[test]
fn cpu_pool_runs_jobs_and_reports_worker_count() {
    let pool = CpuPool::new(2);
    assert_eq!(pool.worker_count(), 2);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let values: Vec<usize> = rt.block_on(async {
        let mut handles = Vec::new();
        for i in 0..4 {
            let p = pool.clone();
            handles.push(tokio::spawn(async move { p.run(move || i * i).await }));
        }
        let mut out = Vec::new();
        for h in handles {
            out.push(h.await.unwrap().unwrap());
        }
        out
    });
    assert_eq!(values, vec![0, 1, 4, 9]);
}
