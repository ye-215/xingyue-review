//! T11/T12 离线 fixture 端到端：本地 HTTP stub → 解码 → 规则/JS → DTO。
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, OnceLock};
use std::thread;

use serde_json::json;
use xy_domain::{BookSource, CancelToken, SourcePhase, XyError};
use xy_source::{SearchVia, SourceEngine};

fn gbk(s: &str) -> Vec<u8> {
    let (cow, _, _) = encoding_rs::GB18030.encode(s);
    cow.into_owned()
}

fn base_url() -> &'static str {
    static BASE: OnceLock<String> = OnceLock::new();
    BASE.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { break };
                let mut buf = [0u8; 8192];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let target = req.lines().next().unwrap_or("").split_whitespace().nth(1).unwrap_or("");
                let path = target.split('?').next().unwrap_or("");

                let (status, ct, body): (u16, &str, Vec<u8>) = match path {
                    "/static/search" => {
                        if target.contains("q=miss") {
                            (200, "text/html; charset=utf-8", "<div class=\"empty\">无结果</div>".as_bytes().to_vec())
                        } else {
                            (200, "text/html; charset=utf-8", static_search_html().into_bytes())
                        }
                    }
                    "/static/explore/1" => (200, "text/html; charset=utf-8", static_explore_html().into_bytes()),
                    "/static/book/1" => (200, "text/html; charset=utf-8", static_detail_html().into_bytes()),
                    "/static/toc/1" => (200, "text/html; charset=utf-8", static_toc_page1().into_bytes()),
                    "/static/toc/1p2" => (200, "text/html; charset=utf-8", static_toc_page2().into_bytes()),
                    "/js/search" => (200, "application/json; charset=utf-8", js_search().to_string().into_bytes()),
                    "/js/explore/1" => (200, "application/json; charset=utf-8", js_search().to_string().into_bytes()),
                    "/js/book/1" => (200, "application/json; charset=utf-8", js_detail().to_string().into_bytes()),
                    "/js/toc/1" => (200, "application/json; charset=utf-8", js_toc().to_string().into_bytes()),
                    "/gbk/search" => {
                        if target.contains("%D6%D0%CE%C4") && target.contains("page=2") {
                            (200, "text/html; charset=gbk", gbk(&gbk_search_html()))
                        } else {
                            (200, "text/html; charset=gbk", gbk("<div class=\"none\">参数未按 GBK 编码</div>"))
                        }
                    }
                    "/gbk/explore/1" => (200, "text/html; charset=gbk", gbk(&gbk_search_html())),
                    "/gbk/book/1" => (200, "text/html; charset=gbk", gbk(&gbk_detail_html())),
                    "/gbk/toc/1" => (200, "text/html; charset=gbk", gbk(&gbk_toc_html())),
                    "/empty/toc" => (200, "text/html; charset=utf-8", "<div class=\"nothing\">空目录页</div>".as_bytes().to_vec()),
                    _ => (404, "text/plain; charset=utf-8", b"not found".to_vec()),
                };
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(&body);
                let _ = s.flush();
            }
        });
        format!("http://{addr}")
    })
}

fn static_search_html() -> String {
    r#"<html><body>
    <div class="book"><h3>剑来</h3><span class="author">烽火戏诸侯</span><span class="kind">武侠</span><span class="last">第100章</span><a href="/static/book/1">详情</a></div>
    <div class="book"><h3>诛仙</h3><span class="author">萧鼎</span><span class="kind">仙侠</span><span class="last">完本</span><a href="/static/book/2">详情</a></div>
    </body></html>"#.to_string()
}
fn static_explore_html() -> String {
    r#"<html><body><div class="book"><h3>发现之书</h3><span class="author">发现者</span><a href="/static/book/1">详情</a></div></body></html>"#.to_string()
}
fn static_detail_html() -> String {
    r#"<html><body><h1 class="title">剑来（详情）</h1><span class="author">烽火戏诸侯</span><span class="kind">武侠</span>
    <div class="intro">大千世界，无奇不有。</div><a class="toc" href="/static/toc/1">目录</a><span class="words">123.4万字</span></body></html>"#.to_string()
}
fn static_toc_page1() -> String {
    r#"<html><body>
    <div class="chapter"><a href="/static/ch/1">第一章 惊蛰</a></div>
    <div class="chapter"><a href="/static/ch/2,{&quot;headers&quot;:{&quot;Referer&quot;:&quot;r&quot;}}">第二章 开门</a></div>
    <a class="next" href="/static/toc/1p2">下一页</a>
    </body></html>"#.to_string()
}
fn static_toc_page2() -> String {
    r#"<html><body><div class="chapter"><a href="/static/ch/3">第三章 日出</a></div></body></html>"#.to_string()
}
fn js_search() -> serde_json::Value {
    json!({"books":[
        {"name":"json甲","author":"作者A","id":7,"kind":"科幻","last":"终章"},
        {"name":"json乙","author":"作者B","id":8}
    ]})
}
fn js_detail() -> serde_json::Value {
    json!({"book":{"name":"json甲","author":"作者A","toc":"/js/toc/1","intro":"JSON 简介","words":"50.5万"}})
}
fn js_toc() -> serde_json::Value {
    json!({"chapters":[{"title":"J章1","url":"/js/ch/1"},{"title":"J章2","url":"/js/ch/2"}]})
}
fn gbk_search_html() -> String {
    r#"<html><body><div class="b"><a href="/gbk/book/1">中文书</a><span class="au">作者甲</span></div></body></html>"#.to_string()
}
fn gbk_detail_html() -> String {
    r#"<html><body><h1 class="t">中文书</h1><span class="a">作者甲</span><a class="c" href="/gbk/toc/1">目录</a></body></html>"#.to_string()
}
fn gbk_toc_html() -> String {
    r#"<html><body><div class="ch"><a href="/gbk/ch/1">中文章节一</a></div><div class="ch"><a href="/gbk/ch/2">中文章节二</a></div></body></html>"#.to_string()
}

fn engine() -> SourceEngine {
    SourceEngine::permissive(Some(Arc::new(xy_js::QuickJsEvaluator::new()))).unwrap()
}

fn static_source() -> BookSource {
    let b = base_url();
    BookSource {
        url: b.to_string(),
        name: "STATIC".into(),
        header_json: r#"{"X-Fixture":"1"}"#.into(),
        search_url: Some(format!("{b}/static/search?q={{{{key}}}}&page={{{{page}}}}")),
        explore_url: Some(format!("{b}/static/explore/{{{{page}}}}")),
        rule_search_json: json!({
            "bookList":"class.book","name":"tag.h3@text","author":"class.author@text",
            "kind":"class.kind@text","lastChapter":"class.last@text","bookUrl":"tag.a@href"
        }).to_string(),
        rule_explore_json: String::new(),
        rule_book_info_json: json!({
            "name":"class.title@text","author":"class.author@text","kind":"class.kind@text",
            "intro":"class.intro@text","tocUrl":"class.toc@href","wordCount":"class.words@text"
        }).to_string(),
        rule_toc_json: json!({
            "chapterList":"class.chapter","chapterName":"tag.a@text","chapterUrl":"tag.a@href",
            "nextTocUrl":"class.next@href"
        }).to_string(),
        rule_content_json: String::new(),
        ..Default::default()
    }
}

fn js_source() -> BookSource {
    let b = base_url();
    BookSource {
        url: b.to_string(),
        name: "JS".into(),
        search_url: Some(format!("{b}/js/search?q={{{{key}}}}&page={{{{page}}}}")),
        explore_url: Some(format!("{b}/js/explore/{{{{page}}}}")),
        rule_search_json: json!({
            "bookList":"@json:$.books[*]",
            "name":"@js:result.name.toUpperCase()",
            "author":"@json:$.author",
            "bookUrl":"@js:'/js/book/' + result.id",
            "kind":"@json:$.kind","lastChapter":"@json:$.last"
        }).to_string(),
        // 仅覆盖 bookList，其余字段应从 ruleSearch 逐字段回退
        rule_explore_json: json!({"bookList":"@json:$.books[*]"}).to_string(),
        rule_book_info_json: json!({
            "name":"@json:$.book.name","author":"@json:$.book.author",
            "intro":"@json:$.book.intro","tocUrl":"@json:$.book.toc","wordCount":"@json:$.book.words"
        }).to_string(),
        rule_toc_json: json!({
            "chapterList":"@json:$.chapters[*]","chapterName":"@json:$.title","chapterUrl":"@json:$.url"
        }).to_string(),
        rule_content_json: String::new(),
        ..Default::default()
    }
}

fn gbk_source() -> BookSource {
    let b = base_url();
    BookSource {
        url: b.to_string(),
        name: "ENCODING".into(),
        // 直接拼接避免 Rust 格式化大括号转义干扰示例可读性
        search_url: Some(format!(r#"{b}/gbk/search?q={{{{key}}}}&page={{{{page}}}},{{"charset":"gbk"}}"#)),
        explore_url: Some(format!("{b}/gbk/explore/{{{{page}}}}")),
        rule_search_json: json!({
            "bookList":"class.b","name":"tag.a@text","author":"class.au@text","bookUrl":"tag.a@href"
        }).to_string(),
        rule_book_info_json: json!({"name":"class.t@text","author":"class.a@text","tocUrl":"class.c@href"}).to_string(),
        rule_toc_json: json!({
            "chapterList":"class.ch","chapterName":"tag.a@text","chapterUrl":"tag.a@href"
        }).to_string(),
        ..Default::default()
    }
}

#[test]
fn three_fixture_sources_search_and_explore() {
    let e = engine();
    // STATIC
    let src = static_source();
    let out = e.search(&src, "剑来", 2, CancelToken::new()).unwrap();
    assert_eq!(out.via, SearchVia::Search);
    assert_eq!(out.used_key.as_deref(), Some("剑来"));
    assert_eq!(out.items.len(), 2);
    assert_eq!(out.items[0].name, "剑来");
    assert_eq!(out.items[0].author, "烽火戏诸侯");
    assert_eq!(out.items[0].book_url, format!("{}/static/book/1", base_url()));
    assert_eq!(out.items[0].kind.as_deref(), Some("武侠"));
    assert_eq!(out.items[0].latest_chapter_title.as_deref(), Some("第100章"));
    let ex = e.explore(&src, 0, 0, CancelToken::new()).unwrap();
    assert_eq!(ex.via, SearchVia::Explore);
    assert_eq!(ex.items.len(), 1);
    assert_eq!(ex.items[0].name, "发现之书");

    // JS + JSON API
    let src = js_source();
    let out = e.search(&src, "json", 1, CancelToken::new()).unwrap();
    assert_eq!(out.items.len(), 2);
    assert_eq!(out.items[0].name, "JSON甲");
    assert_eq!(out.items[0].author, "作者A");
    assert_eq!(out.items[0].book_url, format!("{}/js/book/7", base_url()));
    assert_eq!(out.items[0].kind.as_deref(), Some("科幻"));
    let ex = e.explore(&src, 0, 0, CancelToken::new()).unwrap();
    assert_eq!(ex.items[0].name, "JSON甲", "ruleExplore 缺失字段应回退 ruleSearch");

    // GBK 编码：搜索词按 GBK 百分号编码 + 响应按 GBK 解码
    let src = gbk_source();
    let out = e.search(&src, "中文", 2, CancelToken::new()).unwrap();
    assert_eq!(out.items.len(), 1);
    assert_eq!(out.items[0].name, "中文书");
    assert_eq!(out.items[0].author, "作者甲");
    let ex = e.explore(&src, 0, 0, CancelToken::new()).unwrap();
    assert_eq!(ex.items[0].name, "中文书");
}

#[test]
fn three_fixture_sources_detail_and_toc() {
    let e = engine();
    // STATIC：详情字段 + 目录 nextTocUrl 分页 + 章节 options 透传
    let src = static_source();
    let d = e.detail(&src, &format!("{}/static/book/1", base_url()), CancelToken::new()).unwrap();
    assert_eq!(d.book.name, "剑来（详情）");
    assert_eq!(d.book.author, "烽火戏诸侯");
    assert_eq!(d.book.kind.as_deref(), Some("武侠"));
    assert_eq!(d.book.intro.as_deref(), Some("大千世界，无奇不有。"));
    assert_eq!(d.book.word_count, Some(1_234_000));
    assert_eq!(d.toc_url, format!("{}/static/toc/1", base_url()));
    assert_eq!(d.book.toc_url.as_deref(), Some(d.toc_url.as_str()));

    let t = e.toc(&src, &d.book.book_url, Some(&d.toc_url), CancelToken::new()).unwrap();
    assert_eq!(t.chapters.len(), 3, "两页目录应合并");
    assert_eq!(t.chapters[0].idx, 0);
    assert_eq!(t.chapters[0].title, "第一章 惊蛰");
    assert_eq!(t.chapters[0].url, format!("{}/static/ch/1", base_url()));
    assert_eq!(t.chapters[1].title, "第二章 开门");
    assert_eq!(t.chapters[2].title, "第三章 日出");
    assert_eq!(t.chapters[2].idx, 2);
    assert_eq!(t.chapter_options[0], serde_json::Value::Null);
    assert_eq!(t.chapter_options[1]["headers"]["Referer"], "r");
    assert!(t.chapter_options[2].is_null());

    // JS/JSON fixture
    let src = js_source();
    let d = e.detail(&src, &format!("{}/js/book/1", base_url()), CancelToken::new()).unwrap();
    assert_eq!(d.book.name, "json甲");
    assert_eq!(d.book.intro.as_deref(), Some("JSON 简介"));
    assert_eq!(d.book.word_count, Some(505_000));
    let t = e.toc(&src, &d.book.book_url, Some(&d.toc_url), CancelToken::new()).unwrap();
    assert_eq!(t.chapters.len(), 2);
    assert_eq!(t.chapters[0].title, "J章1");
    assert_eq!(t.chapters[1].url, format!("{}/js/ch/2", base_url()));

    // GBK fixture
    let src = gbk_source();
    let d = e.detail(&src, &format!("{}/gbk/book/1", base_url()), CancelToken::new()).unwrap();
    assert_eq!(d.book.name, "中文书");
    assert_eq!(d.book.author, "作者甲");
    let t = e.toc(&src, &d.book.book_url, Some(&d.toc_url), CancelToken::new()).unwrap();
    assert_eq!(t.chapters.len(), 2);
    assert_eq!(t.chapters[0].title, "中文章节一");
    assert_eq!(t.chapters[1].url, format!("{}/gbk/ch/2", base_url()));
}

#[test]
fn search_keyword_and_explore_fallback() {
    let e = engine();
    let src = static_source();
    let out = e.search_with_fallback(&src, "miss", &["剑来".into()], 1, CancelToken::new()).unwrap();
    assert_eq!(out.used_key.as_deref(), Some("剑来"));
    assert_eq!(out.via, SearchVia::Search);
    assert_eq!(out.items[0].name, "剑来");

    // 搜索 404 → 网络错误不换词，按 exploreUrl 回退并记录 via=explore_fallback
    let b = base_url();
    let mut src2 = src.clone();
    src2.search_url = Some(format!("{b}/missing?q={{{{key}}}}"));
    let out = e.search_with_fallback(&src2, "剑来", &["诛仙".into()], 1, CancelToken::new()).unwrap();
    assert_eq!(out.via, SearchVia::ExploreFallback);
    assert_eq!(out.used_key, None);
    assert_eq!(out.items[0].name, "发现之书");
}

#[test]
fn toc_empty_result_and_stage_errors_are_diagnosable() {
    let e = engine();
    let src = static_source();
    let err = e.toc(&src, &format!("{}/static/book/1", base_url()), Some(&format!("{}/empty/toc", base_url())), CancelToken::new()).unwrap_err();
    match &err {
        XyError::Rule { stage, field, rule, message, response_snippet } => {
            assert_eq!(*stage, SourcePhase::Toc);
            assert_eq!(field, "chapterList");
            assert_eq!(rule, "class.chapter");
            assert!(message.contains("目录为空"));
            assert!(response_snippet.contains("空目录页"));
        }
        other => panic!("unexpected: {other:?}"),
    }
    let v: serde_json::Value = serde_json::from_str(&err.to_diagnostic_json()).unwrap();
    assert_eq!(v["kind"], "rule");
    assert_eq!(v["stage"], "toc");
    assert_eq!(v["field"], "chapterList");
    assert!(v.get("rule").is_some() && v.get("response_snippet").is_some());

    // 搜索 404：Network 错误保留 status/url
    let mut src404 = src.clone();
    src404.search_url = Some(format!("{}/missing?q={{{{key}}}}", base_url()));
    let err = e.search(&src404, "剑来", 1, CancelToken::new()).unwrap_err();
    match &err {
        XyError::Network { status, message, .. } => {
            assert_eq!(*status, Some(404));
            assert_eq!(message, "http_status_404");
        }
        other => panic!("unexpected: {other:?}"),
    }

    // 规则解析不到条目：Rule 错误带阶段/字段/规则/摘要
    let mut bad = static_source();
    bad.search_url = Some(format!("{}/empty/toc?q={{{{key}}}}", base_url()));
    let err = e.search(&bad, "k", 1, CancelToken::new()).unwrap_err();
    match err {
        XyError::Rule { stage, field, rule, response_snippet, .. } => {
            assert_eq!(stage, SourcePhase::Search);
            assert_eq!(field, "bookList");
            assert_eq!(rule, "class.book");
            assert!(response_snippet.contains("空目录页"));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn cancelled_stage_short_circuits() {
    let e = engine();
    let src = static_source();
    let tok = CancelToken::new();
    tok.cancel();
    assert!(matches!(e.search(&src, "k", 1, tok.clone()), Err(XyError::Cancelled)));
    assert!(matches!(e.detail(&src, &format!("{}/static/book/1", base_url()), tok.clone()), Err(XyError::Cancelled)));
    assert!(matches!(e.toc(&src, "book", Some(&format!("{}/static/toc/1", base_url())), tok), Err(XyError::Cancelled)));
}
