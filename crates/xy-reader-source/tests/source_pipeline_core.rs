//! E5 源引擎核心链路：排序、编译缓存、五段往返、JS 搜索与 `java.ajax` 同门死锁回归。

mod harness;

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use xy_reader_js::{EnginePorts, JsPool, JsPoolConfig};
use xy_reader_model::ports::MemorySourceCache;
use xy_reader_model::SourceCancel;
use xy_reader_source::*;

use harness::*;

#[test]
fn priority_order_respects_stage_manual_weight_respond() {
    let mut a = source("A", "http://a.local");
    let mut b = source("B", "http://b.local");
    let mut c = source("C", "http://c.local");
    let mut d = source("D", "http://d.local");
    a.manual_order = 2;
    b.manual_order = 1;
    c.manual_order = 1;
    c.weight = 5;
    d.manual_order = 1;
    d.weight = 5;
    d.respond_time_ms = 80;
    c.respond_time_ms = 20;
    b.respond_time_ms = 0;
    let order = priority_order(&[a, b, c, d], JobKind::Search);
    assert_eq!(order, vec![2, 3, 1, 0]);
}

#[test]
fn compiled_cache_reuses_until_source_changes_and_invalidates() {
    let mock = MockFetcher::new(|_| Ok(response("<html></html>")));
    let config = EngineConfig::default().with_batch(20, 4);
    let engine = engine_with(mock, config, None);
    let s = source("甲", "http://a.local");
    let first = engine.compiled_for(&s);
    let second = engine.compiled_for(&s);
    assert_eq!(first.slot, second.slot);
    assert_eq!(first.key, second.key);
    let stats = engine.compilation_stats();
    assert_eq!(stats.misses, 1);
    assert_eq!(stats.compilations, 1);
    assert_eq!(stats.hits, 1);
    assert_eq!(first.key.ir_format_version, 1);
    assert_eq!(first.key.compiler_version, 1);

    let mut changed = s.clone();
    changed.rule_search_json =
        Some(json!({"bookList":"class.other","name":"tag@text","bookUrl":"tag@href"}).to_string());
    let third = engine.compiled_for(&changed);
    assert_ne!(third.slot, first.slot);
    assert_eq!(engine.compilation_stats().compilations, 2);
    engine.invalidate_compilation();
    let fourth = engine.compiled_for(&s);
    assert_eq!(fourth.slot, first.slot);
    assert_eq!(engine.compilation_stats().compilations, 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_detail_toc_content_roundtrip_and_cache() {
    let mock = roundtrip_mock();
    let engine = engine_with(mock.clone(), EngineConfig::default(), None);
    let s = source("甲源", "http://mock.local");
    let entry = engine.compiled_for(&s);

    let outcome = engine
        .search_batch(
            &[s.clone()],
            "剑来",
            SearchBatchOptions::default(),
            &SourceCancel::new(),
        )
        .await
        .unwrap();
    assert!(
        outcome.failures.is_empty(),
        "failures={:?}",
        outcome.failures
    );
    assert_eq!(outcome.items.len(), 1);
    assert_eq!(outcome.items[0].name, "剑来");
    assert_eq!(outcome.items[0].author, "烽火戏诸侯");
    assert_eq!(outcome.items[0].source_key, "http://mock.local");
    let key = outcome.items[0].detail_key.clone();
    let (_, book_url) = decode_detail_key(&key).unwrap();
    assert_eq!(book_url, "http://mock.local/book/1");

    let detail = engine
        .load_detail(entry.clone(), &book_url, &SourceCancel::new(), 5_000)
        .await
        .unwrap();
    assert_eq!(detail.name, "剑来");
    assert_eq!(detail.author, "烽火戏诸侯");
    assert_eq!(detail.intro.as_deref(), Some("大千世界，无奇不有。"));
    assert_eq!(detail.toc_url, "http://mock.local/toc/1");
    assert_eq!(detail.chapters.len(), 2);
    assert_eq!(detail.chapters[0].title, "第一章 惊蛰");
    assert_eq!(detail.chapters[0].url, "http://mock.local/c/1");

    // 目录不带 options 时无需二次请求 toc；正文首次抓取并写 SourceCache。
    let before_content = mock.request_count();
    let first = engine
        .load_content(
            entry.clone(),
            &detail.book_url,
            &detail.chapters[0].title,
            &detail.chapters[0].url,
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert!(!first.from_cache);
    assert!(first.content.contains("少年推开木门"));
    assert!(first.content.contains("广告位"));
    assert!(first.content.len() >= 50);
    let after_first = mock.request_count();
    assert_eq!(after_first, before_content + 1);
    let second = engine
        .load_content(
            entry.clone(),
            &detail.book_url,
            &detail.chapters[0].title,
            &detail.chapters[0].url,
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert!(second.from_cache);
    assert_eq!(second.content, first.content);
    assert_eq!(mock.request_count(), after_first);

    // 未配置 replaceRegex 时保留全部正文节点文本。
    let mut with_replace = s.clone();
    with_replace.rule_content_json = Some(
        json!({
            "title": "class.ctitle@text",
            "content": "class.content@html",
            "replaceRegex": "##广告位##"
        })
        .to_string(),
    );
    engine.invalidate_compilation();
    let entry2 = engine.compiled_for(&with_replace);
    let cleaned = engine
        .load_content(
            entry2,
            "http://mock.local/book/2",
            "第一章 惊蛰",
            "http://mock.local/c/1",
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert!(!cleaned.content.contains("广告位"));
    assert!(cleaned.content.contains("少年推开木门"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_rule_with_js_pool_evaluates() {
    let mock = MockFetcher::new(|req| {
        if req.url.contains("/s?") {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/1"><h3>剑来</h3></a><span class="author">作者</span></div></body></html>"#,
            ))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let js = JsPool::new(JsPoolConfig::default(), EnginePorts::none().into_ports());
    let engine = engine_with(mock.clone(), EngineConfig::default(), Some(js));
    let mut s = source("甲", "http://mock.local");
    s.rule_search_json = Some(
        json!({
            "bookList": "class.book",
            "name": "tag.h3@text@js:result + 'JS'",
            "author": "class.author@text",
            "bookUrl": "tag.a@href"
        })
        .to_string(),
    );
    let outcome = engine
        .search_batch(
            &[s],
            "剑来",
            SearchBatchOptions {
                page: 2,
                ..Default::default()
            },
            &SourceCancel::new(),
        )
        .await
        .unwrap();
    assert!(
        outcome.failures.is_empty(),
        "failures={:?}",
        outcome.failures
    );
    assert_eq!(outcome.items.len(), 1);
    assert_eq!(outcome.items[0].name, "剑来JS");
    let url = mock.last_request().unwrap().url;
    assert!(url.contains("q=剑来"), "url={url}");
    assert!(url.contains("page=2"), "url={url}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn java_ajax_with_limit_one_does_not_deadlock_and_uses_same_host_gate() {
    let mock = MockFetcher::new(|req| {
        if req.url.contains("/s?") {
            Ok(response(
                r#"<html><body><div class="book"><a href="/book/1"><h3>剑来</h3></a><span class="author">作者</span></div></body></html>"#,
            ))
        } else if req.url.contains("/ajax") {
            Ok(response("ajax-name"))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let config = EngineConfig::default()
        .with_limits(1, 1)
        .with_max_inflight(1);
    let scheduler = SourceScheduler::new(SchedulerConfig::from_engine(&config));
    let gated = scheduler.scheduled_fetcher(mock.clone());
    let js = JsPool::new(
        JsPoolConfig {
            workers: 1,
            ..JsPoolConfig::default()
        },
        EnginePorts {
            check_http: None,
            http: Some(gated.clone()),
            cookies: None,
            rule: None,
            web_page: None,
        }
        .into_ports(),
    );
    let engine = SourceEngine::with_parts_and_raw_http(
        config,
        scheduler,
        gated,
        mock.clone(),
        Some(js),
        Some(Arc::new(MemorySourceCache::new())),
        Arc::new(AppScope::new()),
    );
    let mut s = source("甲", "http://mock.local");
    s.rule_search_json = Some(
        json!({
            "bookList": "class.book",
            "name": "@js:java.ajax('http://mock.local/ajax')",
            "author": "class.author@text",
            "bookUrl": "tag.a@href"
        })
        .to_string(),
    );
    let started = Instant::now();
    let outcome = tokio::time::timeout(
        Duration::from_secs(5),
        engine.search_batch(
            &[s],
            "剑来",
            SearchBatchOptions::default(),
            &SourceCancel::new(),
        ),
    )
    .await
    .expect("limit=1 with java.ajax must not deadlock")
    .unwrap();
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(
        outcome.failures.is_empty(),
        "failures={:?}",
        outcome.failures
    );
    assert_eq!(outcome.items.len(), 1);
    assert!(
        outcome.items[0].name.contains("ajax-name"),
        "name={}",
        outcome.items[0].name
    );
    assert!(
        mock.request_count() >= 2,
        "search + java.ajax should both hit HTTP"
    );
    assert!(engine.scheduler().request_count("mock.local") >= 2);
    assert!(!engine.health_all().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn detail_init_put_vars_persist_to_following_fields() {
    // 回归：墨坛文学 `ruleBookInfo.init` 用 @put 写变量，name/author 用 @get 读取；
    // init 的 vars 必须回填到详情阶段环境，不能被每个字段独立的 RuleContext 丢掉。
    let mock = MockFetcher::new(|req| {
        let url = req.url.as_str();
        if url.ends_with("/book/9") {
            Ok(response(
                r#"<html><body><h1 class="title">变量测试书</h1><span class="author">变量作者</span><a class="toc" href="/toc/9">目录</a></body></html>"#,
            ))
        } else if url.ends_with("/toc/9") {
            Ok(response(
                r#"<html><body><div class="chapter"><a href="/c/9/1">第一章</a></div></body></html>"#,
            ))
        } else {
            Ok(response("<html></html>"))
        }
    });
    let engine = engine_with(mock, EngineConfig::default(), None);
    let mut s = source("变量源", "http://mock.local");
    s.rule_book_info_json = Some(
        json!({
            "init": "@put:{n:\"class.title@text\", a:\"class.author@text\"}",
            "name": "@get:{n}",
            "author": "@get:{a}",
            "tocUrl": "class.toc@href"
        })
        .to_string(),
    );
    s.rule_toc_json = Some(
        json!({
            "chapterList": "class.chapter",
            "chapterName": "tag.a@text",
            "chapterUrl": "tag.a@href"
        })
        .to_string(),
    );
    let entry = engine.compiled_for(&s);
    let detail = engine
        .load_detail(
            entry,
            "http://mock.local/book/9",
            &SourceCancel::new(),
            5_000,
        )
        .await
        .unwrap();
    assert_eq!(detail.name, "变量测试书");
    assert_eq!(detail.author, "变量作者");
    assert_eq!(detail.chapters.len(), 1);
}
