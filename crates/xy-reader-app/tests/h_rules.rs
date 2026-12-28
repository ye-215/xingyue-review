mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::ReaderStatus;
use xy_reader_app::{DictRuleInput, ReplaceRuleInput, Rule, RuleKind, TxtTocRuleInput};

fn replace_input(name: &str, pattern: &str, order: i64) -> ReplaceRuleInput {
    ReplaceRuleInput {
        id: None,
        name: name.to_string(),
        group_name: "测试分组".to_string(),
        pattern: pattern.to_string(),
        replacement: "替换".to_string(),
        is_regex: true,
        scope_title: false,
        scope_content: true,
        scope: String::new(),
        exclude_scope: String::new(),
        timeout_ms: 3000,
        is_enabled: true,
        sort_order: order,
    }
}

fn txt_input(name: &str, chapter: &str, order: i64) -> TxtTocRuleInput {
    TxtTocRuleInput {
        id: None,
        name: name.to_string(),
        chapter_rule: chapter.to_string(),
        volume_rule: String::new(),
        example: "第一章 示例".to_string(),
        is_enabled: true,
        sort_order: order,
    }
}

fn dict_input(name: &str, url: &str, order: i64) -> DictRuleInput {
    DictRuleInput {
        id: None,
        name: name.to_string(),
        url_rule: url.to_string(),
        show_rule: "body".to_string(),
        is_enabled: true,
        sort_order: order,
    }
}

#[test]
fn three_rule_kinds_support_crud_order_and_enable() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "rule-device").unwrap();

    // 替换净化：新增、排序、编辑、启停、删除。
    host.rules_mut()
        .save_replace(replace_input("后规则", "广告", 20), 1_000)
        .unwrap();
    host.rules_mut()
        .save_replace(replace_input("前规则", "水印", 10), 1_000)
        .unwrap();
    let state = host.rules_mut().select_kind(RuleKind::Replace);
    assert_eq!(state.items.len(), 2);
    assert_eq!(state.items[0].name(), "前规则");
    assert_eq!(state.items[1].name(), "后规则");
    assert_eq!(state.error, None);

    let first_id = state.items[0].id().to_string();
    let mut edited = replace_input("前规则（改）", "新水印", 5);
    edited.id = Some(first_id);
    edited.scope_title = true;
    edited.scope_content = false;
    host.rules_mut().save_replace(edited, 2_000).unwrap();
    host.rules_mut().toggle_enabled(0, 3_000).unwrap();
    let state = host.rules_mut().snapshot();
    match &state.items[0] {
        Rule::Replace(rule) => {
            assert_eq!(rule.name, "前规则（改）");
            assert_eq!(rule.pattern, "新水印");
            assert_eq!(rule.sort_order, 5);
            assert!(rule.scope_title);
            assert!(!rule.scope_content);
            assert!(!rule.is_enabled);
        }
        other => panic!("expected replace rule, got {other:?}"),
    }
    assert!(host.rules_mut().delete(0, 4_000).unwrap());
    let state = host.rules_mut().snapshot();
    assert_eq!(state.items.len(), 1);
    assert_eq!(state.items[0].name(), "后规则");

    // TXT 目录规则。
    host.rules_mut()
        .save_txt(txt_input("卷中章", "第.*章", 2), 1_000)
        .unwrap();
    host.rules_mut()
        .save_txt(txt_input("纯数字", "\\d+", 1), 1_000)
        .unwrap();
    let state = host.rules_mut().select_kind(RuleKind::Txt);
    assert_eq!(state.items.len(), 2);
    assert_eq!(state.items[0].name(), "纯数字");
    host.rules_mut().toggle_enabled(0, 2_000).unwrap();
    assert!(!host.rules_mut().snapshot().items[0].is_enabled());
    assert!(host.rules_mut().delete(1, 3_000).unwrap());
    assert_eq!(host.rules_mut().snapshot().items.len(), 1);

    // 词典规则。
    host.rules_mut()
        .save_dict(
            dict_input("维基", "https://zh.wikipedia.org/wiki/{q}", 2),
            1_000,
        )
        .unwrap();
    host.rules_mut()
        .save_dict(dict_input("词典", "https://dict.example.com/{q}", 1), 1_000)
        .unwrap();
    let state = host.rules_mut().select_kind(RuleKind::Dict);
    assert_eq!(state.items.len(), 2);
    assert_eq!(state.items[0].name(), "词典");
    let first_id = state.items[0].id().to_string();
    let mut edited = dict_input("词典（改）", "https://dict.example.com/new/{q}", 1);
    edited.id = Some(first_id);
    host.rules_mut().save_dict(edited, 2_000).unwrap();
    assert_eq!(host.rules_mut().snapshot().items[0].name(), "词典（改）");
    assert!(host.rules_mut().delete(0, 3_000).unwrap());
    assert_eq!(host.rules_mut().snapshot().items.len(), 1);
}

#[test]
fn invalid_rules_are_rejected_without_persisting() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "rule-device").unwrap();

    let mut no_name = replace_input("", "x", 0);
    no_name.scope_title = false;
    assert!(host.rules_mut().save_replace(no_name, 1_000).is_err());
    let mut no_pattern = replace_input("空模式", "  ", 0);
    no_pattern.scope_title = false;
    assert!(host.rules_mut().save_replace(no_pattern, 1_000).is_err());
    let mut no_scope = replace_input("无范围", "x", 0);
    no_scope.scope_title = false;
    no_scope.scope_content = false;
    assert!(host.rules_mut().save_replace(no_scope, 1_000).is_err());
    let mut bad_timeout = replace_input("超时", "x", 0);
    bad_timeout.scope_title = false;
    bad_timeout.timeout_ms = 0;
    assert!(host.rules_mut().save_replace(bad_timeout, 1_000).is_err());
    let mut bad_regex = replace_input("坏正则", "(", 0);
    bad_regex.scope_title = false;
    assert!(host.rules_mut().save_replace(bad_regex, 1_000).is_err());
    let mut bad_scope = replace_input("坏范围", "x", 0);
    bad_scope.scope_title = false;
    bad_scope.scope = "(".into();
    assert!(host.rules_mut().save_replace(bad_scope, 1_000).is_err());

    let txt = txt_input("空规则", "   ", 0);
    assert!(host.rules_mut().save_txt(txt, 1_000).is_err());
    let dict = dict_input("空 URL", "  ", 0);
    assert!(host.rules_mut().save_dict(dict, 1_000).is_err());

    for kind in [RuleKind::Replace, RuleKind::Txt, RuleKind::Dict] {
        let state = host.rules_mut().select_kind(kind);
        assert!(state.items.is_empty(), "kind {kind:?} should stay empty");
    }
    // 更新不存在的规则应失败。
    let mut missing = replace_input("无效更新", "x", 0);
    missing.id = Some("missing-id".into());
    assert!(host.rules_mut().save_replace(missing, 1_000).is_err());
}

#[test]
fn cache_clear_keeps_rules_backup_roundtrips_and_reading_is_unaffected() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, _) = seed_book(&host, &source, "规则不影响阅读", &[("r1", "第一章")], 100);

    host.rules_mut()
        .save_replace(replace_input("去广告", "广告", 0), 1_000)
        .unwrap();
    host.rules_mut()
        .save_txt(txt_input("默认目录", "第.*章", 0), 1_000)
        .unwrap();
    host.rules_mut()
        .save_dict(dict_input("百科", "https://example.com/{q}", 0), 1_000)
        .unwrap();

    // 清理章节缓存不影响规则。
    host.maintenance_mut().clear_chapter_cache().unwrap();
    assert_eq!(
        host.rules_mut().select_kind(RuleKind::Replace).items.len(),
        1
    );
    assert_eq!(host.rules_mut().select_kind(RuleKind::Txt).items.len(), 1);
    assert_eq!(host.rules_mut().select_kind(RuleKind::Dict).items.len(), 1);

    // 规则存在时阅读主路径仍可打开正文（VS-09 不执行规则）。
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert!(host.reader().snapshot().page_text.contains("章正文"));

    let backup = host
        .maintenance_mut()
        .export_backup(5_000, "0.1.0")
        .unwrap();
    assert!(backup
        .manifest
        .datasets
        .contains(&"replace_rules".to_string()));
    assert!(backup
        .manifest
        .datasets
        .contains(&"txt_toc_rules".to_string()));
    assert!(backup.manifest.datasets.contains(&"dict_rules".to_string()));

    for kind in [RuleKind::Replace, RuleKind::Txt, RuleKind::Dict] {
        host.rules_mut().select_kind(kind);
        assert!(host.rules_mut().delete(0, 6_000).unwrap());
        assert!(host.rules_mut().snapshot().items.is_empty());
    }

    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap().unwrap();
    host.refresh_after_restore();
    assert_eq!(
        host.rules_mut().select_kind(RuleKind::Replace).items.len(),
        1
    );
    assert_eq!(host.rules_mut().select_kind(RuleKind::Txt).items.len(), 1);
    assert_eq!(host.rules_mut().select_kind(RuleKind::Dict).items.len(), 1);
}

#[test]
fn invalid_txt_pattern_is_rejected_on_save() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "rule-bad-txt").unwrap();
    let error = host
        .rules_mut()
        .save_txt(txt_input("坏正则", "(", 1), 1_000)
        .unwrap_err();
    assert!(error.to_string().contains("无法编译"), "{error}");
    let state = host.rules_mut().snapshot();
    assert!(state
        .error
        .as_deref()
        .unwrap_or_default()
        .contains("无法编译"));
    let state = host.rules_mut().select_kind(RuleKind::Txt);
    assert!(state.items.is_empty());
}
