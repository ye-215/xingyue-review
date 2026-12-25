//! T11/T12 离线 fixture 端到端：本地 HTTP stub → 解码 → 规则/JS → DTO。
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread;

use serde_json::json;
use xy_domain::{BookSource, CancelToken, ReplaceRule, ReplaceScope, SourcePhase, XyError};
use xy_source::{MemoryContentCache, SearchVia, SourceEngine};

static STATIC_CACHE_HITS: AtomicUsize = AtomicUsize::new(0);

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
                    "/static/ch/1" => (200, "text/html; charset=utf-8", static_ch1_html().into_bytes()),
                    "/static/ch/2" => (200, "text/html; charset=utf-8", static_ch2_html().into_bytes()),
                    "/static/ch/short" => (200, "text/html; charset=utf-8", "<div class=\"content\">太短了</div>".as_bytes().to_vec()),
                    "/static/ch/cache" => {
                        STATIC_CACHE_HITS.fetch_add(1, Ordering::SeqCst);
                        (200, "text/html; charset=utf-8", static_cache_html().into_bytes())
                    }
                    "/static/ch/opt" => {
                        if req.to_ascii_lowercase().contains("referer: r") {
                            (200, "text/html; charset=utf-8", static_opt_html().into_bytes())
                        } else {
                            (403, "text/plain; charset=utf-8", b"missing referer".to_vec())
                        }
                    }
                    "/js/ch/1" => (200, "application/json; charset=utf-8", js_chapter().to_string().into_bytes()),
                    "/gbk/ch/1" => (200, "text/html; charset=gbk", gbk(&gbk_content_html())),
                    "/empty/toc" => (200, "text/html; charset=utf-8", "<div class=\"nothing\">空目录页</div>".as_bytes().to_vec()),
                    "/empty/toc-empty" => (200, "application/json; charset=utf-8", Vec::new()),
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
    r#"<html><body><div class="chapter"><a href="/static/ch/3">第三章 日出</a></div></body></html>"#
        .to_string()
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
fn static_ch1_html() -> String {
    r#"<html><body><h1 class="ctitle">第一章 标题</h1>
    <div class="content"><p>山雨欲来风满楼，少年提剑出江南。长街灯火照归人，一夜春风吹又生。</p>
    <p>第一行<br/>第二行 R&amp;D 实体解码测试，正文内容需要足够长以通过五十字阈值校验。</p>
    <script>alert("x")</script><style>.x{color:red}</style><!-- comment -->
    </div><a class="next" href="/static/ch/2">下一页</a></body></html>"#
        .to_string()
}
fn static_ch2_html() -> String {
    r#"<html><body><div class="content"><p>第二页内容在此继续展开，风吹过山岗与河流，故事仍未结束。</p>
    <p>补充后续段落，确保多页正文拼接后的清洗结果自然连贯且不含标签。</p></div></body></html>"#.to_string()
}
fn static_cache_html() -> String {
    r#"<html><body><div class="content"><p>缓存章节正文内容，用于验证第二次请求直接命中缓存而不再访问网络。</p>
    <p>这里还有第二段文字，保证有效字数超过五十个字符的阈值要求。</p></div></body></html>"#.to_string()
}
fn static_opt_html() -> String {
    r#"<html><body><div class="content"><p>请求头透传测试正文，章节 options 中的 Referer 应当随请求发出。</p>
    <p>如果没有携带正确的请求头，本地桩服务器会返回四零三错误。</p></div></body></html>"#.to_string()
}
fn js_chapter() -> serde_json::Value {
    json!({"chapter":{"title":"J章1 标题","content":"<p>JSON接口返回的第一段正文内容，测试正文链路清洗与实体解码R&amp;D。</p><p>第二段内容继续补充字数，确保有效正文超过五十个字符的阈值要求。</p>"}})
}
fn gbk_content_html() -> String {
    r#"<html><body><h1 class="ct">中文章节一</h1><div class="content"><p>这是GBK编码的正文第一段内容，用来验证章节正文链路的编码解码与清洗。</p><p>第二段正文继续补充字数，确保清洗之后的有效正文超过五十个字符。</p></div></body></html>"#.to_string()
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
        rule_content_json: json!({
            "content":"class.content@html","title":"class.ctitle@text","nextContentUrl":"class.next@href"
        }).to_string(),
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
        rule_content_json: json!({
            "content":"@json:$.chapter.content","title":"@json:$.chapter.title"
        }).to_string(),
        ..Default::default()
    }
}

fn gbk_source() -> BookSource {
    let b = base_url();
    BookSource {
        url: b.to_string(),
        name: "ENCODING".into(),
        // 直接拼接避免 Rust 格式化大括号转义干扰示例可读性
        search_url: Some(format!(
            r#"{b}/gbk/search?q={{{{key}}}}&page={{{{page}}}},{{"charset":"gbk"}}"#
        )),
        explore_url: Some(format!("{b}/gbk/explore/{{{{page}}}}")),
        rule_search_json: json!({
            "bookList":"class.b","name":"tag.a@text","author":"class.au@text","bookUrl":"tag.a@href"
        })
        .to_string(),
        rule_book_info_json:
            json!({"name":"class.t@text","author":"class.a@text","tocUrl":"class.c@href"})
                .to_string(),
        rule_toc_json: json!({
            "chapterList":"class.ch","chapterName":"tag.a@text","chapterUrl":"tag.a@href"
        })
        .to_string(),
        rule_content_json: json!({
            "content":"class.content@html","title":"class.ct@text"
        })
        .to_string(),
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
    assert_eq!(
        out.items[0].book_url,
        format!("{}/static/book/1", base_url())
    );
    assert_eq!(out.items[0].kind.as_deref(), Some("武侠"));
    assert_eq!(
        out.items[0].latest_chapter_title.as_deref(),
        Some("第100章")
    );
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
    assert_eq!(
        ex.items[0].name, "JSON甲",
        "ruleExplore 缺失字段应回退 ruleSearch"
    );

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
    let d = e
        .detail(
            &src,
            &format!("{}/static/book/1", base_url()),
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(d.book.name, "剑来（详情）");
    assert_eq!(d.book.author, "烽火戏诸侯");
    assert_eq!(d.book.kind.as_deref(), Some("武侠"));
    assert_eq!(d.book.intro.as_deref(), Some("大千世界，无奇不有。"));
    assert_eq!(d.book.word_count, Some(1_234_000));
    assert_eq!(d.toc_url, format!("{}/static/toc/1", base_url()));
    assert_eq!(d.book.toc_url.as_deref(), Some(d.toc_url.as_str()));

    let t = e
        .toc(&src, &d.book.book_url, Some(&d.toc_url), CancelToken::new())
        .unwrap();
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
    let d = e
        .detail(
            &src,
            &format!("{}/js/book/1", base_url()),
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(d.book.name, "json甲");
    assert_eq!(d.book.intro.as_deref(), Some("JSON 简介"));
    assert_eq!(d.book.word_count, Some(505_000));
    let t = e
        .toc(&src, &d.book.book_url, Some(&d.toc_url), CancelToken::new())
        .unwrap();
    assert_eq!(t.chapters.len(), 2);
    assert_eq!(t.chapters[0].title, "J章1");
    assert_eq!(t.chapters[1].url, format!("{}/js/ch/2", base_url()));

    // GBK fixture
    let src = gbk_source();
    let d = e
        .detail(
            &src,
            &format!("{}/gbk/book/1", base_url()),
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(d.book.name, "中文书");
    assert_eq!(d.book.author, "作者甲");
    let t = e
        .toc(&src, &d.book.book_url, Some(&d.toc_url), CancelToken::new())
        .unwrap();
    assert_eq!(t.chapters.len(), 2);
    assert_eq!(t.chapters[0].title, "中文章节一");
    assert_eq!(t.chapters[1].url, format!("{}/gbk/ch/2", base_url()));
}

#[test]
fn search_keyword_and_explore_fallback() {
    let e = engine();
    let src = static_source();
    let out = e
        .search_with_fallback(&src, "miss", &["剑来".into()], 1, CancelToken::new())
        .unwrap();
    assert_eq!(out.used_key.as_deref(), Some("剑来"));
    assert_eq!(out.via, SearchVia::Search);
    assert_eq!(out.items[0].name, "剑来");

    // 搜索 404 → 网络错误不换词，按 exploreUrl 回退并记录 via=explore_fallback
    let b = base_url();
    let mut src2 = src.clone();
    src2.search_url = Some(format!("{b}/missing?q={{{{key}}}}"));
    let out = e
        .search_with_fallback(&src2, "剑来", &["诛仙".into()], 1, CancelToken::new())
        .unwrap();
    assert_eq!(out.via, SearchVia::ExploreFallback);
    assert_eq!(out.used_key, None);
    assert_eq!(out.items[0].name, "发现之书");
}

#[test]
fn toc_empty_result_and_stage_errors_are_diagnosable() {
    let e = engine();
    let src = static_source();
    let err = e
        .toc(
            &src,
            &format!("{}/static/book/1", base_url()),
            Some(&format!("{}/empty/toc", base_url())),
            CancelToken::new(),
        )
        .unwrap_err();
    match &err {
        XyError::Rule {
            stage,
            field,
            rule,
            message,
            response_snippet,
        } => {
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
    let err = e
        .search(&src404, "剑来", 1, CancelToken::new())
        .unwrap_err();
    match &err {
        XyError::Network {
            status, message, ..
        } => {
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
        XyError::Rule {
            stage,
            field,
            rule,
            response_snippet,
            ..
        } => {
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
    assert!(matches!(
        e.search(&src, "k", 1, tok.clone()),
        Err(XyError::Cancelled)
    ));
    assert!(matches!(
        e.detail(&src, &format!("{}/static/book/1", base_url()), tok.clone()),
        Err(XyError::Cancelled)
    ));
    assert!(matches!(
        e.toc(
            &src,
            "book",
            Some(&format!("{}/static/toc/1", base_url())),
            tok.clone()
        ),
        Err(XyError::Cancelled)
    ));
    assert!(matches!(
        e.content(
            &src,
            &format!("{}/static/book/1", base_url()),
            &format!("{}/static/ch/1", base_url()),
            "第一章",
            None,
            tok
        ),
        Err(XyError::Cancelled)
    ));
}

#[test]
fn three_fixture_sources_content_and_pagination() {
    let e = engine();
    let b = base_url();

    let src = static_source();
    let out = e
        .content(
            &src,
            &format!("{b}/static/book/1"),
            &format!("{b}/static/ch/1"),
            "第一章 惊蛰",
            None,
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(out.title, "第一章 标题");
    assert_eq!(out.pages, 2, "nextContentUrl 应拼接连载第二页");
    assert!(!out.from_cache);
    assert!(out.content.contains("山雨欲来风满楼"));
    assert!(out.content.contains("第二页内容"));
    assert!(out.content.contains("R&D"), "HTML 实体应解码");
    assert!(out.content.contains('\n'), "块级标签应保留段落换行");
    assert!(!out.content.contains("alert"), "script 应被移除");
    assert!(!out.content.contains("color:red"), "style 应被移除");
    assert!(!out.content.contains("<p>"), "标签应被去除");

    let src = js_source();
    let out = e
        .content(
            &src,
            &format!("{b}/js/book/1"),
            &format!("{b}/js/ch/1"),
            "回退标题",
            None,
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(out.title, "J章1 标题");
    assert_eq!(out.pages, 1);
    assert!(out.content.contains("JSON接口返回"));
    assert!(out.content.contains("R&D"));
    assert!(!out.content.contains("<p>"));

    let src = gbk_source();
    let out = e
        .content(
            &src,
            &format!("{b}/gbk/book/1"),
            &format!("{b}/gbk/ch/1"),
            "第一章",
            None,
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(out.title, "中文章节一");
    assert_eq!(out.pages, 1);
    assert!(out.content.contains("GBK编码的正文"));
    assert!(out.content.contains("超过五十个字符"));
}

#[test]
fn content_cache_hit_avoids_second_request() {
    STATIC_CACHE_HITS.store(0, Ordering::SeqCst);
    let cache = Arc::new(MemoryContentCache::new());
    let e = SourceEngine::permissive(Some(Arc::new(xy_js::QuickJsEvaluator::new())))
        .unwrap()
        .with_cache(cache.clone());
    let src = static_source();
    let b = base_url();
    let book = format!("{b}/static/book/1");
    let ch = format!("{b}/static/ch/cache");

    let first = e
        .content(&src, &book, &ch, "缓存章节", None, CancelToken::new())
        .unwrap();
    assert!(!first.from_cache);
    assert_eq!(first.pages, 1);
    assert_eq!(first.title, "缓存章节", "无 title 规则命中时回退章节标题");
    assert!(first.content.contains("缓存章节正文"));

    let second = e
        .content(&src, &book, &ch, "缓存章节", None, CancelToken::new())
        .unwrap();
    assert!(second.from_cache);
    assert_eq!(second.pages, 0);
    assert_eq!(second.content, first.content);
    assert_eq!(
        STATIC_CACHE_HITS.load(Ordering::SeqCst),
        1,
        "缓存命中不得重复请求"
    );
    assert_eq!(cache.hits(), 1);
    assert_eq!(cache.misses(), 1);
    assert_eq!(cache.puts(), 1);
    assert_eq!(cache.len(), 1);
}

#[test]
fn content_passes_chapter_options_headers() {
    let e = engine();
    let src = static_source();
    let b = base_url();
    let opts = json!({"headers":{"Referer":"r"}});
    let out = e
        .content(
            &src,
            &format!("{b}/static/book/1"),
            &format!("{b}/static/ch/opt"),
            "带选项章节",
            Some(&opts),
            CancelToken::new(),
        )
        .expect("chapter options 中的 Referer 应随正文请求发送");
    assert!(out.content.contains("请求头透传测试正文"));
}

#[test]
fn content_short_or_missing_rule_is_diagnosable() {
    let e = engine();
    let src = static_source();
    let b = base_url();
    let err = e
        .content(
            &src,
            &format!("{b}/static/book/1"),
            &format!("{b}/static/ch/short"),
            "短章",
            None,
            CancelToken::new(),
        )
        .unwrap_err();
    match &err {
        XyError::Rule {
            stage,
            field,
            rule,
            message,
            response_snippet,
        } => {
            assert_eq!(*stage, SourcePhase::Content);
            assert_eq!(field, "content");
            assert_eq!(rule, "clean_content");
            assert!(message.contains("有效正文过短"));
            assert!(response_snippet.contains("太短了"));
        }
        other => panic!("unexpected: {other:?}"),
    }

    let mut no_rule = src.clone();
    no_rule.rule_content_json = String::new();
    let err = e
        .content(
            &no_rule,
            &format!("{b}/static/book/1"),
            &format!("{b}/static/ch/1"),
            "第一章",
            None,
            CancelToken::new(),
        )
        .unwrap_err();
    match err {
        XyError::Rule {
            stage,
            field,
            message,
            ..
        } => {
            assert_eq!(stage, SourcePhase::Content);
            assert_eq!(field, "content");
            assert!(message.contains("未配置 content"));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

fn replace_rule(
    name: &str,
    pattern: &str,
    replacement: &str,
    is_regex: bool,
    scope: ReplaceScope,
    sort_order: i64,
    enabled: bool,
) -> ReplaceRule {
    ReplaceRule {
        id: None,
        name: name.into(),
        group_name: None,
        pattern: pattern.into(),
        replacement: replacement.into(),
        is_regex,
        scope,
        enabled,
        sort_order,
        raw_json: "{}".into(),
    }
}

#[test]
fn content_applies_source_replace_regex_and_global_rules() {
    let b = base_url();
    let mut src = static_source();
    src.rule_content_json = json!({
        "content": "class.content@html",
        "title": "class.ctitle@text",
        "nextContentUrl": "class.next@href",
        "replaceRegex": r"##山雨欲来风满楼##晴空万里##R&D##研发"
    })
    .to_string();
    let rules = vec![
        replace_rule("标题", "标题", "终章", false, ReplaceScope::Title, 0, true),
        replace_rule(
            "正文",
            "晴空",
            "长空",
            false,
            ReplaceScope::Content,
            1,
            true,
        ),
        replace_rule("全部", "研发", "研究", false, ReplaceScope::All, 2, true),
        replace_rule(
            "停用",
            "长空",
            "不应生效",
            false,
            ReplaceScope::Content,
            3,
            false,
        ),
    ];
    let e = engine().with_replace_rules(rules);
    let out = e
        .content(
            &src,
            &format!("{b}/static/book/1"),
            &format!("{b}/static/ch/1"),
            "第一章 惊蛰",
            None,
            CancelToken::new(),
        )
        .unwrap();
    assert_eq!(out.title, "第一章 终章");
    assert!(
        !out.content.contains("山雨欲来风满楼"),
        "被 replaceRegex 命中的原文应删除"
    );
    assert!(
        !out.content.contains("晴空万里"),
        "source replaceRegex 产物应继续被全局正文规则替换"
    );
    assert!(
        out.content.contains("长空万里"),
        "source replaceRegex + 全局正文替换应生效"
    );
    assert!(
        !out.content.contains("R&D") && !out.content.contains("研发"),
        "source replaceRegex 与全局 All 规则应替换 R&D"
    );
    assert!(out.content.contains("研究"), "全局 All 替换应对正文生效");
    assert!(!out.content.contains("不应生效"), "禁用规则不得生效");
    assert!(out.content.contains("第二页内容"), "多页拼接仍应正常");

    // @js: 形式的 source replaceRegex
    let mut jsrep = static_source();
    jsrep.rule_content_json = json!({
        "content": "class.content@html",
        "title": "class.ctitle@text",
        "nextContentUrl": "class.next@href",
        "replaceRegex": "@js:result.replace(/山雨欲来/g,'脚本净化')"
    })
    .to_string();
    let out = engine()
        .content(
            &jsrep,
            &format!("{b}/static/book/1"),
            &format!("{b}/static/ch/1"),
            "第一章",
            None,
            CancelToken::new(),
        )
        .unwrap();
    assert!(out.content.contains("脚本净化风满楼"));
    assert!(!out.content.contains("山雨欲来"));
}

// ── T24 引擎缺口离线回归 ──────────────────────────────────────────────

#[test]
fn t24_explore_js_push_result_and_js_literal_entries() {
    let e = engine();
    let b = base_url();
    let mut src = static_source();
    // 以 result.push 收尾（求值结果是数组长度），且返回带单引号、裸键的 JS 字面量风格会被 JSON.stringify 规范化
    src.explore_url = Some("@js:result=[];result.push({'title':'全部','url':'/static/explore/{{page}}',style:{layout_flexGrow:1}});result.push({title:\"单引号\",url:'/static/explore/{{page}}'});result.push({title:'第二项',url:'/static/explore/2'});".into());
    let out = e.explore(&src, 1, 0, CancelToken::new()).unwrap();
    assert_eq!(out.via, SearchVia::Explore);
    assert!(
        !out.items.is_empty(),
        "result.push 收尾的发现脚本应返回分类列表"
    );
    assert_eq!(out.items[0].name, "发现之书");

    // 直接求值出 JS 数组（尾表达式），url 模板使用 page
    let mut src2 = static_source();
    src2.url = b.to_string();
    src2.explore_url = Some("@js:[{title:'A',url:'/static/explore/'+page}]".into());
    let out2 = e.explore(&src2, 1, 0, CancelToken::new()).unwrap();
    assert!(!out2.items.is_empty());
}

#[test]
fn t24_parser_global_and_jsoup_unescape_entities() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let env = Rc::new(RefCell::new(xy_rule::Env::new(
        &json!({"bookSourceUrl":"https://e.invalid","bookSourceName":"t"}),
    )));
    let v = xy_js::eval_js(
        &env,
        "var d = Parser.parseHtml('<div class=\"a\"><span>Hello</span></div>'); var s = d.select('.a span').text(); Packages.org.jsoup.parser.Parser.unescapeEntities('a &amp; b ' + s, true);",
        serde_json::Value::Null,
        3000,
    ).unwrap();
    assert_eq!(v, "a & b Hello");
    let v2 = xy_js::eval_js(
        &env,
        "typeof Parser.parseJson + ':' + Parser.parseJson('{\"n\":2}').n",
        serde_json::Value::Null,
        3000,
    )
    .unwrap();
    assert_eq!(v2, "function:2");
}

#[test]
fn t24_numeric_zero_rule_does_not_break_detail() {
    let e = engine();
    let mut src = static_source();
    let rule = json!({
        "name":"class.title@text","author":"class.author@text","tocUrl":"class.toc@href","wordCount":"0"
    }).to_string();
    src.rule_book_info_json = rule;
    let out = e
        .detail(&src, "/static/book/1", CancelToken::new())
        .unwrap();
    assert_eq!(out.book.name, "剑来（详情）");
}

#[test]
fn t24_empty_json_input_js_degrades_to_phase_error_with_snippet() {
    let e = engine();
    let b = base_url();
    let src = BookSource {
        url: b.to_string(),
        name: "EMPTY".into(),
        rule_toc_json: json!({"chapterList":"<js>JSON.parse(result).data.total</js>"}).to_string(),
        ..Default::default()
    };
    let err = e
        .toc(
            &src,
            &format!("{b}/empty/toc-empty"),
            None,
            CancelToken::new(),
        )
        .unwrap_err();
    match err {
        XyError::Rule {
            field,
            message,
            response_snippet,
            ..
        } => {
            assert_eq!(field, "chapterList");
            assert!(
                message.contains("目录为空"),
                "应降级为目录为空而不是 js_exception: {message}"
            );
            assert_eq!(response_snippet, "");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}
