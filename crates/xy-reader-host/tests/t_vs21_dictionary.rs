mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::{DictRuleInput, RuleKind};
use xy_reader_feature::DictionaryStatus;
use xy_reader_host::ReaderSliceHost;

fn dict_input(name: &str, url_rule: &str, sort_order: i64, is_enabled: bool) -> DictRuleInput {
    DictRuleInput {
        id: None,
        name: name.to_string(),
        url_rule: url_rule.to_string(),
        show_rule: "body".to_string(),
        is_enabled,
        sort_order,
    }
}

fn host_with_fixture(dir: &tempfile::TempDir) -> ReaderSliceHost {
    let source = Arc::new(FixtureSource::new());
    ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "dictionary-device").unwrap()
}

#[test]
fn dictionary_lookup_covers_no_rules_hit_nomatch_and_failures() {
    let dir = tempdir().unwrap();
    let mut host = host_with_fixture(&dir);

    // 1) 无启用规则：正常结果态，不是错误。
    let state = host.dictionary_mut().lookup("星阅");
    assert_eq!(state.status, DictionaryStatus::Ready);
    assert!(state.error.is_none());
    let result = state.result.unwrap();
    assert!(result.matched.is_none());
    assert_eq!(result.attempted_rules, 0);

    // 2) 先给一条不支持的协议规则（排序更靠前），再给夹具词典：命中夹具词典时短路，不返回假释义。
    host.rules_mut()
        .save_dict(dict_input("离线占位词典", "bad://dict/{q}", 0, true), 1_000)
        .unwrap();
    host.rules_mut()
        .save_dict(dict_input("夹具词典", "fixture://dict", 1, true), 1_000)
        .unwrap();
    host.rules_mut().load();
    let state = host.dictionary_mut().lookup(" 星阅 ");
    let result = state.result.unwrap();
    assert_eq!(result.query, "星阅");
    assert_eq!(result.attempted_rules, 2);
    let matched = result.matched.unwrap();
    assert_eq!(matched.rule_name, "夹具词典");
    assert_eq!(matched.title, "星阅");
    assert!(matched.definition.contains("星阅"));
    assert_eq!(matched.source, "fixture://dict");

    // 3) 夹具词典未收录 + 占位规则失败：返回结构化 RuleFailed，错误文本含规则名。
    let state = host.dictionary_mut().lookup("道心");
    let error = state.error.unwrap();
    assert!(error.contains("没有规则命中"));
    assert!(error.contains("离线占位词典"));
    assert!(error.contains("仅支持 http(s) 查词地址"));
    assert!(state.result.is_none());
    assert_eq!(host.dictionary_mut().retry().error.is_some(), true);

    // 4) 禁用占位规则后，无命中是正常结果态。
    let state = host.rules_mut().select_kind(RuleKind::Dict);
    let offline_index = state
        .items
        .iter()
        .position(|rule| rule.name() == "离线占位词典")
        .unwrap();
    host.rules_mut().select_kind(RuleKind::Dict);
    host.rules_mut()
        .toggle_enabled(offline_index, 2_000)
        .unwrap();
    let state = host.dictionary_mut().lookup("道心");
    assert!(state.error.is_none());
    let result = state.result.unwrap();
    assert!(result.matched.is_none());
    assert_eq!(result.attempted_rules, 1);

    // 5) 再禁用夹具规则 -> 回到无启用规则态。
    let state = host.rules_mut().select_kind(RuleKind::Dict);
    let fixture_index = state
        .items
        .iter()
        .position(|rule| rule.name() == "夹具词典")
        .unwrap();
    host.rules_mut().select_kind(RuleKind::Dict);
    host.rules_mut()
        .toggle_enabled(fixture_index, 3_000)
        .unwrap();
    let state = host.dictionary_mut().lookup("星阅");
    assert_eq!(state.result.unwrap().attempted_rules, 0);
    assert!(state.error.is_none());

    // 6) 重新启用夹具规则（规则 CRUD 后下次查词生效）。
    let state = host.rules_mut().select_kind(RuleKind::Dict);
    let fixture_index = state
        .items
        .iter()
        .position(|rule| rule.name() == "夹具词典")
        .unwrap();
    host.rules_mut().select_kind(RuleKind::Dict);
    host.rules_mut()
        .toggle_enabled(fixture_index, 4_000)
        .unwrap();
    let state = host.dictionary_mut().lookup("剑");
    assert_eq!(state.result.unwrap().matched.unwrap().title, "剑意");
}

#[test]
fn dictionary_lookup_keeps_reading_progress_and_backup_roundtrips_rules() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open_in_memory(
        dir.path().join("cache"),
        source.clone(),
        "dictionary-device",
    )
    .unwrap();
    let (book, _) = seed_book(
        &host,
        &source,
        "查词不打断阅读",
        &[("c1", "第一章"), ("c2", "第二章")],
        100,
    );
    host.rules_mut()
        .save_dict(dict_input("夹具词典", "fixture://dict", 0, true), 1_000)
        .unwrap();
    host.rules_mut().load();

    assert!(matches!(
        host.reader_mut().open(&book.id),
        xy_reader_feature::ReaderStatus::Ready
    ));
    let before = host.reader().snapshot();
    let bookmarks_before = host.bookmarks().items().len();
    let state = host.dictionary_mut().lookup("星阅");
    assert!(state.result.unwrap().matched.is_some());
    let after = host.reader().snapshot();
    assert_eq!(after.book_title, before.book_title);
    assert_eq!(after.page, before.page);
    assert_eq!(after.offset, before.offset);
    assert_eq!(after.page_text, before.page_text);
    assert_eq!(host.bookmarks().items().len(), bookmarks_before);

    let backup = host
        .maintenance_mut()
        .export_backup(5_000, "0.1.0")
        .unwrap();
    assert!(backup.manifest.datasets.contains(&"dict_rules".to_string()));
    host.rules_mut().select_kind(RuleKind::Dict);
    assert!(host.rules_mut().delete(0, 6_000).unwrap());
    host.dictionary_mut().clear();
    assert_eq!(
        host.dictionary_mut()
            .lookup("星阅")
            .result
            .unwrap()
            .attempted_rules,
        0
    );

    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap().unwrap();
    host.refresh_after_restore();
    assert_eq!(host.rules_mut().select_kind(RuleKind::Dict).items.len(), 1);
    let state = host.dictionary_mut().lookup("星阅");
    assert_eq!(state.result.unwrap().matched.unwrap().rule_name, "夹具词典");
}
