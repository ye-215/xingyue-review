mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::*;
use xy_reader_host::ReaderSliceHost;

#[test]
fn book_source_import_update_and_preserve_user_state() {
    use xy_reader_core::BookSourceEdit;

    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "source-device")
            .unwrap();

    let json = r#"[
        {
            "bookSourceName": "源一",
            "bookSourceUrl": "https://a.test",
            "bookSourceGroup": "玄幻, 精品",
            "enabled": true,
            "enabledExplore": false,
            "bookSourceType": 0,
            "bookSourceComment": "初始备注",
            "ruleSearch": {"bookList": "//a"},
            "ruleContent": "//div"
        },
        {
            "bookSourceName": "源二",
            "bookSourceUrl": "https://b.test",
            "bookSourceGroup": "有声",
            "bookSourceType": 1,
            "ruleToc": "//li"
        }
    ]"#;
    let summary = host.sources_mut().import_json(json, 100).unwrap();
    assert_eq!(summary.imported_count, 2);
    assert_eq!(summary.updated_count, 0);
    assert_eq!(summary.failed_count, 0);
    assert_eq!(host.sources().items().len(), 2);

    let first = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.source_url == "https://a.test")
        .unwrap()
        .clone();
    assert_eq!(first.group_names, vec!["玄幻", "精品"]);
    assert!(first.source.is_enabled);
    assert!(!first.source.is_explore_enabled);
    assert_eq!(
        first.source.source_type,
        xy_reader_core::BookSourceType::Text
    );

    let edit = BookSourceEdit {
        source_id: first.source.id.clone(),
        name: "源一改".into(),
        source_url: first.source.source_url.clone(),
        comment: "用户备注".into(),
        is_enabled: false,
        is_explore_enabled: true,
        group_names: vec!["自定义".into()],
    };
    host.sources_mut().update_source(&edit, 200).unwrap();
    let edited = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.id == first.source.id)
        .unwrap()
        .clone();
    assert_eq!(edited.source.name, "源一改");
    assert!(!edited.source.is_enabled);
    assert!(edited.source.is_explore_enabled);
    assert_eq!(edited.group_names, vec!["自定义"]);
    assert!(edited
        .source
        .rule_search_json
        .as_deref()
        .unwrap_or("")
        .contains("bookList"));

    // 同一 URL 再次导入：更新规则名称，但保留用户启停、探索开关与分组关系。
    let json2 = json.replace("\"源一\"", "\"源一导入新\"");
    let summary2 = host.sources_mut().import_json(&json2, 300).unwrap();
    assert_eq!(summary2.imported_count, 0);
    assert_eq!(summary2.updated_count, 2);
    let after = host
        .sources()
        .items()
        .iter()
        .find(|item| item.source.id == first.source.id)
        .unwrap()
        .clone();
    assert_eq!(after.source.name, "源一导入新");
    assert!(!after.source.is_enabled);
    assert_eq!(after.group_names, vec!["自定义"]);
    assert_eq!(host.sources().items().len(), 2);

    // 非法 JSON / 无有效规则：失败且不写脏数据。
    assert!(host.sources_mut().import_json("not-json", 400).is_err());
    assert_eq!(host.sources().items().len(), 2);
    let invalid = r#"[{"bookSourceName":"坏源","bookSourceUrl":"https://bad.test"}]"#;
    assert!(host.sources_mut().import_json(invalid, 500).is_err());
    assert_eq!(host.sources().items().len(), 2);

    // 批量混合：合法条目写入，非法条目返回失败，不产生半条记录。
    let mixed = r#"[
        {"bookSourceName":"合法源","bookSourceUrl":"https://ok.test","ruleContent":"//p"},
        {"bookSourceName":"缺地址","bookSourceUrl":"","ruleContent":"//p"}
    ]"#;
    let mixed_summary = host.sources_mut().import_json(mixed, 600).unwrap();
    assert_eq!(mixed_summary.imported_count, 1);
    assert_eq!(mixed_summary.failed_count, 1);
    assert_eq!(host.sources().items().len(), 3);
}
