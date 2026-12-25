use serde_json::{json, Value};
use xy_domain::{BookSource, CancelToken, SourcePhase, XyError};
use xy_rule::state::ContentKind;
use xy_source::{
    analyze_explore_url, analyze_search_url, clean_content, effective_char_count,
    ensure_min_content, eval_arith, java_url_encode, parse_explore_entries, source_json,
    split_url_and_options, StageContext, MIN_CONTENT_CHARS,
};

fn source(search: Option<&str>, explore: Option<&str>) -> BookSource {
    BookSource {
        url: "https://example.invalid".into(),
        name: "fixture".into(),
        search_url: search.map(|s| s.to_string()),
        explore_url: explore.map(|s| s.to_string()),
        ..Default::default()
    }
}

#[test]
fn search_url_utf8_and_page_default() {
    let src = source(
        Some("https://example.invalid/search?q={{key}}&page={{page}}"),
        None,
    );
    let r = analyze_search_url(&src, "剑 来", 2, None, None).unwrap();
    assert_eq!(r.method, "GET");
    assert_eq!(
        r.url,
        "https://example.invalid/search?q=%E5%89%91+%E6%9D%A5&page=2"
    );
    assert_eq!(r.charset, "utf-8");
    assert!(r.body.is_none());

    // page<=0 归一到 1，searchKey 与 key 等价
    let r = analyze_search_url(&src, "a", 0, None, None).unwrap();
    assert_eq!(r.url, "https://example.invalid/search?q=a&page=1");
    assert_eq!(java_url_encode("a b-_.~", "utf-8"), "a+b-_.%7E");
}

#[test]
fn search_url_gbk_post_body_and_headers() {
    let mut src = source(
        Some(
            r#"https://example.invalid/s?q={{key}},{"charset":"gbk","method":"POST","body":"kw={{key}}&p={{page}}","headers":{"X-Test":"1","X-Both":"opt"}}"#,
        ),
        None,
    );
    src.header_json = r#"{"User-Agent":"XY-Test","X-Both":"src"}"#.to_string();
    let r = analyze_search_url(&src, "中文", 1, None, None).unwrap();
    assert_eq!(r.url, "https://example.invalid/s?q=%D6%D0%CE%C4");
    assert_eq!(r.charset, "gbk");
    assert_eq!(r.method, "POST");
    assert_eq!(r.body.as_deref(), Some(b"kw=%D6%D0%CE%C4&p=1".as_slice()));
    assert_eq!(
        r.headers.iter().find(|(k, _)| k == "User-Agent").unwrap().1,
        "XY-Test"
    );
    // options 覆盖 source 同名 header
    assert_eq!(
        r.headers.iter().find(|(k, _)| k == "X-Both").unwrap().1,
        "opt"
    );
    assert_eq!(
        r.headers.iter().find(|(k, _)| k == "X-Test").unwrap().1,
        "1"
    );
}

#[test]
fn template_arithmetic_and_js_expression() {
    assert_eq!(eval_arith("(page-1)*10", 3), Some(20));
    assert_eq!(eval_arith("page * 2 + 3", 4), Some(11));
    assert_eq!(eval_arith("page / 0", 4), None);
    assert_eq!(eval_arith("foo + 1", 4), None);

    let src = source(
        Some("https://example.invalid/list/{{(page-1)*10}}/{{page*2+3}}"),
        None,
    );
    let r = analyze_search_url(&src, "k", 3, None, None).unwrap();
    assert_eq!(r.url, "https://example.invalid/list/20/9");

    let js = xy_js::QuickJsEvaluator::new();
    let src = source(
        Some("https://example.invalid/list/{{page*10 + (key == '剑' ? 1 : 0)}}"),
        None,
    );
    let r = analyze_search_url(&src, "剑", 2, Some(&js), None).unwrap();
    assert_eq!(r.url, "https://example.invalid/list/21");

    // 无 JS 求值器时，复杂表达式给完整 Rule 诊断字段而不是 panic
    let err = analyze_search_url(&src, "剑", 2, None, None).unwrap_err();
    match &err {
        XyError::Rule {
            stage,
            field,
            rule,
            message,
            response_snippet,
        } => {
            assert_eq!(*stage, SourcePhase::Search);
            assert_eq!(field, "searchUrl");
            assert!(rule.contains("{{page*10"));
            assert!(message.contains("JS 求值"));
            assert!(response_snippet.is_empty());
        }
        other => panic!("unexpected: {other:?}"),
    }
    let diag = err.to_diagnostic_json();
    let v: Value = serde_json::from_str(&diag).unwrap();
    assert_eq!(v["kind"], "rule");
    assert_eq!(v["stage"], "search");
    assert_eq!(v["field"], "searchUrl");
    assert!(v["rule"].is_string());
    assert!(v["response_snippet"].is_string());
}

#[test]
fn relative_search_url_and_js_url_template() {
    // 相对路径按书源根地址补全；无尾斜杠与带子路径的基址都按 URL 语义解析。
    let mut src = source(Some("/s.php?q={{key}}"), None);
    src.url = "http://www.qunxs.com".into();
    let r = analyze_search_url(&src, "剑来", 1, None, None).unwrap();
    assert_eq!(r.url, "http://www.qunxs.com/s.php?q=%E5%89%91%E6%9D%A5");

    src.url = "https://example.invalid/api/".into();
    src.search_url = Some("s.php?q={{key}}".into());
    let r = analyze_search_url(&src, "a", 1, None, None).unwrap();
    assert_eq!(r.url, "https://example.invalid/api/s.php?q=a");

    // `@js:` 返回「URL,{options}」：key/page/source.getKey() 可用，随后继续解析 POST 与相对地址。
    let js = xy_js::QuickJsEvaluator::new();
    let mut src = source(
        Some(
            r#"@js:

"/search," + JSON.stringify({ body: "keyword=" + key + "&p=" + page, method: "POST", charset: "utf-8" })"#,
        ),
        None,
    );
    src.url = "https://example.invalid/".into();
    let r = analyze_search_url(&src, "剑 来", 2, Some(&js), None).unwrap();
    assert_eq!(r.url, "https://example.invalid/search");
    assert_eq!(r.method, "POST");
    assert_eq!(r.body.as_deref(), Some("keyword=剑 来&p=2".as_bytes()));

    // `@js:` 返回对象形式（含 url）也兼容；source.getKey() 作为基址。
    let mut src = source(
        Some(r#"@js:({ url: source.getKey() + "/search?q=" + key, method: "GET" })"#),
        None,
    );
    src.url = "https://example.invalid".into();
    let r = analyze_search_url(&src, "a", 1, Some(&js), None).unwrap();
    assert_eq!(r.url, "https://example.invalid/search?q=a");

    // 无 JS 求值器时给出可定位的 Rule 错误。
    let src = source(Some("@js:'/search'"), None);
    let err = analyze_search_url(&src, "a", 1, None, None).unwrap_err();
    assert!(matches!(err, XyError::Rule { field, .. } if field == "searchUrl"));
}

#[test]
fn relative_content_and_toc_url_follow_page_base() {
    let mut src = source(None, None);
    src.url = "https://example.invalid".into();
    let r = xy_source::analyze_url(
        "/chapter/1.html",
        &src,
        SourcePhase::Content,
        &xy_source::UrlVars {
            key: String::new(),
            search_key: String::new(),
            page: 1,
            base_url: "https://example.invalid/book/9/".into(),
        },
        None,
        None,
    )
    .unwrap();
    assert_eq!(r.url, "https://example.invalid/chapter/1.html");
    let r = xy_source::analyze_url(
        "chapter/2.html",
        &src,
        SourcePhase::Content,
        &xy_source::UrlVars {
            key: String::new(),
            search_key: String::new(),
            page: 1,
            base_url: "https://example.invalid/book/9/index.html".into(),
        },
        None,
        None,
    )
    .unwrap();
    assert_eq!(r.url, "https://example.invalid/book/9/chapter/2.html");
}

#[test]
fn analyze_url_options_split_and_explore_defaults() {
    let (u, o) = split_url_and_options(r#"https://x.invalid/a,b?c=1,{"page":"{{page}}"}"#);
    assert_eq!(u, "https://x.invalid/a,b?c=1");
    assert_eq!(o.unwrap()["page"], "{{page}}");
    let (u2, o2) = split_url_and_options("https://x.invalid/a,b?c=1");
    assert_eq!(u2, "https://x.invalid/a,b?c=1");
    assert!(o2.is_none());

    let src = source(None, Some("最新::https://example.invalid/new/{{page}}"));
    let entries = parse_explore_entries(src.explore_url.as_deref().unwrap());
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].title, "最新");
    assert_eq!(entries[0].url, "https://example.invalid/new/{{page}}");
    let r = analyze_explore_url(&src, Some(&entries[0].url), 0, None, None).unwrap();
    assert_eq!(r.url, "https://example.invalid/new/1");

    let json_explore =
        r#"[{"title":"分类","url":"https://e.invalid/{{page}}","style":{"layout_flexGrow":1}}]"#;
    let entries = parse_explore_entries(json_explore);
    assert_eq!(entries[0].title, "分类");
    assert_eq!(entries[0].style["layout_flexGrow"], 1);
}

#[test]
fn stage_context_injects_defaults_and_bindings() {
    let src = source(None, None);
    let tok = CancelToken::new();
    let s = StageContext::for_search(&src, "剑来", 0, tok.clone());
    assert_eq!(s.phase, SourcePhase::Search);
    {
        let g = s.env.borrow();
        assert_eq!(g.page, 1);
        assert_eq!(g.search_key, "剑来");
        assert_eq!(g.vars.get("key").map(String::as_str), Some("剑来"));
        assert_eq!(g.source_url, "https://example.invalid");
    }
    let b = s.bindings();
    assert_eq!(b["page"], 1);
    assert_eq!(b["search_key"], "剑来");
    assert_eq!(b["source"]["bookSourceUrl"], "https://example.invalid");

    let e = StageContext::for_explore(&src, 0, tok.clone());
    assert_eq!(e.env.borrow().page, 1);

    let d = StageContext::for_detail(&src, "https://example.invalid/book/1", tok.clone());
    assert_eq!(d.env.borrow().base_url, "https://example.invalid/book/1");
    assert_eq!(
        d.env.borrow().book["bookUrl"],
        "https://example.invalid/book/1"
    );

    let t = StageContext::for_toc(
        &src,
        "https://example.invalid/book/1",
        "\n  https://example.invalid/toc/1  \nignored",
        tok.clone(),
    );
    assert_eq!(
        t.env.borrow().book["tocUrl"],
        "https://example.invalid/toc/1"
    );

    let c = StageContext::for_content(
        &src,
        "https://example.invalid/ch/1",
        "第一章",
        json!({"name":"书"}),
        json!({"url":"https://example.invalid/ch/1"}),
        tok,
    );
    {
        let g = c.env.borrow();
        assert_eq!(g.base_url, "https://example.invalid/ch/1");
        assert_eq!(g.chapter["title"], "第一章");
        assert_eq!(g.vars.get("title").map(String::as_str), Some("第一章"));
    }
    c.set_content("<p>正文</p>", None);
    assert_eq!(c.env.borrow().content_kind, ContentKind::Html);
    assert_eq!(c.env.borrow().content, "<p>正文</p>");
}

#[test]
fn source_json_prefers_raw_and_rebuilds_known_fields() {
    let mut src = source(Some("https://a.invalid/s?q={{key}}"), None);
    src.header_json = r#"{"X-A":"b"}"#.into();
    src.rule_search_json = r#"{"bookList":"li"}"#.into();
    src.raw_json = String::new();
    let v = source_json(&src);
    assert_eq!(v["bookSourceUrl"], "https://example.invalid");
    assert_eq!(v["searchUrl"], "https://a.invalid/s?q={{key}}");
    assert_eq!(v["header"]["X-A"], "b");
    assert_eq!(v["ruleSearch"]["bookList"], "li");
    src.raw_json = r#"{"bookSourceUrl":"https://example.invalid","customField":123}"#.into();
    assert_eq!(source_json(&src)["customField"], 123);
}

#[test]
fn content_cleaning_and_threshold() {
    let html = r#"<html><head><style>.x{color:red}</style><script>alert(1)</script></head><body>
      <!-- comment --><h1>标题</h1><p>第一段&amp;内容</p><div>第二段<br>换行&nbsp;&#20013;&#x6587;</div>
      <script type="text/javascript">var a = "</p>";</script></body></html>"#;
    let clean = clean_content(html);
    assert_eq!(clean, "标题\n第一段&内容\n第二段\n换行 中文");
    assert_eq!(clean_content(&clean), clean, "clean_content 应幂等");
    assert_eq!(effective_char_count(" 中 文\nA "), 3);

    let short = clean_content("<p>太短</p>");
    let err = ensure_min_content(&short, "<p>太短</p>", MIN_CONTENT_CHARS).unwrap_err();
    match &err {
        XyError::Rule {
            stage,
            field,
            rule,
            response_snippet,
            ..
        } => {
            assert_eq!(*stage, SourcePhase::Content);
            assert_eq!(field, "content");
            assert_eq!(rule, "clean_content");
            assert_eq!(response_snippet, "<p>太短</p>");
        }
        other => panic!("unexpected: {other:?}"),
    }
    let v: Value = serde_json::from_str(&err.to_diagnostic_json()).unwrap();
    assert_eq!(v["kind"], "rule");
    assert_eq!(v["stage"], "content");
    assert!(
        v.get("field").is_some() && v.get("rule").is_some() && v.get("response_snippet").is_some()
    );

    let long = "中".repeat(MIN_CONTENT_CHARS);
    assert!(ensure_min_content(&long, &long, MIN_CONTENT_CHARS).is_ok());
}

#[test]
fn cancelled_url_analysis_returns_cancelled() {
    let tok = CancelToken::new();
    tok.cancel();
    let src = source(Some("https://example.invalid/s?q={{key}}"), None);
    let err = analyze_search_url(&src, "k", 1, None, Some(&tok)).unwrap_err();
    assert!(matches!(err, XyError::Cancelled));
}

#[test]
fn missing_search_url_is_diagnosable() {
    let src = source(None, None);
    let err = analyze_search_url(&src, "k", 1, None, None).unwrap_err();
    let v: Value = serde_json::from_str(&err.to_diagnostic_json()).unwrap();
    assert_eq!(v["stage"], "search");
    assert_eq!(v["field"], "searchUrl");
    assert_eq!(v["rule"], "");
    assert_eq!(v["response_snippet"], "");
}
