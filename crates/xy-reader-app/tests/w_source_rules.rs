mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::*;

fn edit_from(source_id: &str, source_url: &str) -> BookSourceEdit {
    BookSourceEdit {
        source_id: source_id.into(),
        name: "源一改".into(),
        source_url: source_url.into(),
        comment: "备注".into(),
        is_enabled: true,
        is_explore_enabled: true,
        group_names: vec!["规则组".into()],
    }
}

fn rule_edit_from(source: &BookSource) -> BookSourceRuleEdit {
    let mut rules = BookSourceRuleEdit::from_source(source);
    rules.book_url_pattern = r"/book/\d+".into();
    rules.search_url = "https://a.test/search?q={{key}}".into();
    rules.explore_url = "https://a.test/explore".into();
    rules.rule_search_json = Some(r#"{"bookList":"//a","author":"//b","unknown":{"k":1}}"#.into());
    rules.rule_explore_json = Some(r#"{"bookList":"//x","relatedBooks":"//rel"}"#.into());
    rules.rule_book_info_json =
        Some(r#"{"name":"//h1","canReName":true,"unknown":{"keep":1}}"#.into());
    rules.rule_toc_json = Some(r#"{"chapterList":"//li","nextTocUrl":"//next"}"#.into());
    rules.rule_content_json = Some(r#"{"content":"//p","callBackJs":"run()"}"#.into());
    rules.header_json = Some(r#"{"User-Agent":"xingyue"}"#.into());
    rules.variable_comment = "变量说明".into();
    rules.concurrent_rate = Some(4);
    rules.js_lib = "function f(){}".into();
    rules
}

#[test]
fn source_rules_save_roundtrip_preserves_unknown_and_detail() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "rules-save").unwrap();
    let json = r#"[{
        "bookSourceName":"源一","bookSourceUrl":"https://a.test",
        "ruleSearch":{"bookList":"//old"},
        "ruleBookInfo":{"name":"//h1"}
    }]"#;
    host.sources_mut().import_json(json, 100).unwrap();
    let original = host.sources().items()[0].clone();
    let source_id = original.source.id.clone();
    let detail_before = original.source.rule_book_info_json.clone();

    host.sources_mut()
        .update_source_with_rules(
            &edit_from(&source_id, "https://a.test"),
            &rule_edit_from(&original.source),
            200,
        )
        .unwrap();

    let saved = host
        .sources()
        .items()
        .into_iter()
        .find(|item| item.source.id == source_id)
        .unwrap();
    let s = &saved.source;
    assert_eq!(s.name, "源一改");
    assert_eq!(s.book_url_pattern, r"/book/\d+");
    assert_eq!(s.search_url, "https://a.test/search?q={{key}}");
    assert_eq!(s.explore_url, "https://a.test/explore");
    assert_eq!(s.variable_comment, "变量说明");
    assert_eq!(s.concurrent_rate, Some(4));
    assert_eq!(s.js_lib, "function f(){}");
    assert_ne!(s.rule_book_info_json, detail_before);
    let detail: serde_json::Value =
        serde_json::from_str(s.rule_book_info_json.as_deref().unwrap()).unwrap();
    assert_eq!(detail["name"], "//h1");
    assert_eq!(detail["canReName"], true);
    assert_eq!(detail["unknown"]["keep"], 1);
    let search: serde_json::Value =
        serde_json::from_str(s.rule_search_json.as_deref().unwrap()).unwrap();
    assert_eq!(search["author"], "//b");
    assert_eq!(search["unknown"]["k"], 1);
    let content: serde_json::Value =
        serde_json::from_str(s.rule_content_json.as_deref().unwrap()).unwrap();
    assert_eq!(content["callBackJs"], "run()");
}

#[test]
fn source_rules_save_rejects_invalid_header_negative_rate_and_mismatch() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "rules-valid").unwrap();
    let json = r#"[{"bookSourceName":"源一","bookSourceUrl":"https://a.test","ruleContent":{"content":"//p"}}]"#;
    host.sources_mut().import_json(json, 100).unwrap();
    let original = host.sources().items()[0].clone();
    let source_id = original.source.id.clone();
    let edit = edit_from(&source_id, "https://a.test");

    let mut bad_header = rule_edit_from(&original.source);
    bad_header.header_json = Some("oops".into());
    assert_eq!(
        host.sources_mut()
            .update_source_with_rules(&edit, &bad_header, 200)
            .unwrap_err(),
        ReadingError::InvalidInput("请求头不是合法 JSON".into())
    );

    let mut bad_rate = rule_edit_from(&original.source);
    bad_rate.concurrent_rate = Some(-1);
    assert_eq!(
        host.sources_mut()
            .update_source_with_rules(&edit, &bad_rate, 200)
            .unwrap_err(),
        ReadingError::InvalidInput("并发率需为非负整数".into())
    );

    let mut mismatch = rule_edit_from(&original.source);
    mismatch.source_id = "other".into();
    assert_eq!(
        host.sources_mut()
            .update_source_with_rules(&edit, &mismatch, 200)
            .unwrap_err(),
        ReadingError::InvalidInput("书源标识不一致".into())
    );
}
