use super::super::source_rule_fields::{active_fields, DETAIL_FIELDS};
use super::*;

#[test]
fn field_edit_preserves_unknown_nested_keys_and_removes_empty() {
    let mut draft = SourceRuleDraft::default();
    draft.rule_search_json = r#"{"bookList":"//a","unknown":{"nested":1}}"#.to_string();
    apply_field_edit(&mut draft, "rule_search.author", "张三").unwrap();
    let value: serde_json::Value = serde_json::from_str(&draft.rule_search_json).unwrap();
    assert_eq!(value["bookList"], "//a");
    assert_eq!(value["author"], "张三");
    assert_eq!(value["unknown"]["nested"], 1);

    apply_field_edit(&mut draft, "rule_search.author", "  ").unwrap();
    let value: serde_json::Value = serde_json::from_str(&draft.rule_search_json).unwrap();
    assert!(value.get("author").is_none());
    assert_eq!(value["unknown"]["nested"], 1);
}

#[test]
fn invalid_rule_json_tab_is_readonly_and_preserved_on_save() {
    let mut draft = SourceRuleDraft::default();
    draft.rule_search_json = "not-json".into();
    let items = active_fields(&draft, 1);
    assert_eq!(items.len(), 2);
    assert!(items[1].readonly);
    assert!(items[1].multiline);
    assert_eq!(items[1].value.as_str(), "not-json");

    let edit = rules_from_draft(&draft, "s1").unwrap();
    assert_eq!(edit.rule_search_json.as_deref(), Some("not-json"));
}

#[test]
fn save_validation_checks_header_and_concurrent_rate() {
    let mut draft = SourceRuleDraft::default();
    draft.header_json = "[]".into();
    assert_eq!(
        rules_from_draft(&draft, "s1").unwrap_err(),
        "请求头必须是 JSON 对象"
    );
    draft.header_json = r#"{"User-Agent":"ok"}"#.into();
    draft.concurrent_rate = "-1".into();
    assert_eq!(
        rules_from_draft(&draft, "s1").unwrap_err(),
        "并发率需为非负整数"
    );
    draft.concurrent_rate = " 3 ".into();
    let edit = rules_from_draft(&draft, "s1").unwrap();
    assert_eq!(edit.concurrent_rate, Some(3));
    assert_eq!(edit.header_json.as_deref(), Some(r#"{"User-Agent":"ok"}"#));
}

#[test]
fn detail_tab_is_editable_and_can_rename_saves_with_unknown_keys() {
    let mut draft = SourceRuleDraft::default();
    let items = active_fields(&draft, 3);
    assert_eq!(items.len(), DETAIL_FIELDS.len());
    assert!(items.iter().all(|item| !item.readonly));
    assert!(items.iter().all(|item| item.value.as_str().is_empty()));
    assert!(items
        .iter()
        .any(|item| item.key.as_str() == "rule_book_info.canReName"));
    assert!(items
        .iter()
        .any(|item| item.key.as_str() == "rule_book_info.downloadUrls"));

    draft.rule_book_info_json = r#"{"name":"//h1","unknown":{"keep":1}}"#.into();
    apply_field_edit(
        &mut draft,
        "rule_book_info.author",
        "//span[@class='author']",
    )
    .unwrap();
    apply_field_edit(&mut draft, "rule_book_info.canReName", "true").unwrap();
    let save = rules_from_draft(&draft, "s1").unwrap();
    let value: serde_json::Value =
        serde_json::from_str(save.rule_book_info_json.as_deref().unwrap()).unwrap();
    assert_eq!(value["name"], "//h1");
    assert_eq!(value["author"], "//span[@class='author']");
    assert_eq!(value["canReName"], true);
    assert_eq!(value["unknown"]["keep"], 1);

    apply_field_edit(&mut draft, "rule_book_info.canReName", "false").unwrap();
    let value: serde_json::Value = serde_json::from_str(&draft.rule_book_info_json).unwrap();
    assert_eq!(value["canReName"], false);

    apply_field_edit(&mut draft, "rule_book_info.author", "").unwrap();
    let value: serde_json::Value = serde_json::from_str(&draft.rule_book_info_json).unwrap();
    assert!(value.get("author").is_none());
}

#[test]
fn rule_tab_field_keys_are_prefixed_for_writeback() {
    let mut draft = SourceRuleDraft::default();
    draft.rule_search_json = r#"{"bookList":"//a"}"#.into();
    let items = active_fields(&draft, 1);
    assert!(items
        .iter()
        .any(|item| item.key.as_str() == "rule_search.bookList"));
    apply_field_edit(&mut draft, "rule_search.author", "张三").unwrap();
    let value: serde_json::Value = serde_json::from_str(&draft.rule_search_json).unwrap();
    assert_eq!(value["author"], "张三");
}
