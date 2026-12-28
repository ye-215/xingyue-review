mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::{ReaderSliceHost, ReaderStatus, ReplaceRuleInput, RuleKind};
use xy_reader_store::RuleStore;

fn input(
    name: &str,
    pattern: &str,
    replacement: &str,
    is_regex: bool,
    title: bool,
    content: bool,
    order: i64,
) -> ReplaceRuleInput {
    ReplaceRuleInput {
        id: None,
        name: name.to_string(),
        group_name: String::new(),
        pattern: pattern.to_string(),
        replacement: replacement.to_string(),
        is_regex,
        scope_title: title,
        scope_content: content,
        scope: String::new(),
        exclude_scope: String::new(),
        timeout_ms: 3000,
        is_enabled: true,
        sort_order: order,
    }
}

fn content_text(host: &ReaderSliceHost) -> String {
    host.reader().content().unwrap().text.clone()
}

#[test]
fn retry_and_manual_purify_use_catalog_title_and_apply_new_rules() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "重试作用域", &[("u1", "第一章 保留")], 100);
    source.set_text(&chapters[0].id, "X");
    host.rules_mut()
        .save_replace(
            input("标题章号", "^第一章", "第1章", true, true, false, 1),
            1_000,
        )
        .unwrap();
    let mut scoped = input("范围正文", "X", "Z", false, false, true, 2);
    scoped.scope = "第一章".into();
    host.rules_mut().save_replace(scoped, 1_000).unwrap();

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(
        host.reader().snapshot().chapter_title.as_deref(),
        Some("第1章 保留")
    );
    assert_eq!(content_text(&host), "Z");
    assert_eq!(host.reader().replace_rule_count(), 2);

    // GAP-030：刷新/重试必须用目录原始标题判断作用域，输出不漂移。
    assert!(host.reader_mut().retry_current());
    assert_eq!(content_text(&host), "Z");

    // GAP-034：规则页新增规则后，已加载章节可手动重新净化并得到真实计数。
    host.rules_mut()
        .save_replace(input("二次净化", "Z", "W", false, false, true, 3), 2_000)
        .unwrap();
    assert_eq!(host.reader().replace_rule_count(), 3);
    assert_eq!(content_text(&host), "Z");
    assert!(host.reader_mut().reapply_replace_filter());
    assert_eq!(content_text(&host), "W");
    assert!(host.reader_mut().retry_current());
    assert_eq!(content_text(&host), "W");
}

#[test]
fn same_sort_order_toggle_and_edit_keep_stable_execution_order() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "稳定顺序", &[("u1", "第一章")], 100);
    source.set_text(&chapters[0].id, "甲乙");
    host.store()
        .save_replace_rule(&input("甲变乙", "甲", "乙", false, false, true, 0), 1_000)
        .unwrap();
    host.store()
        .save_replace_rule(&input("乙变丙", "乙", "丙", false, false, true, 0), 2_000)
        .unwrap();

    let names = |host: &ReaderSliceHost| -> Vec<String> {
        host.store()
            .list_rules(RuleKind::Replace)
            .unwrap()
            .into_iter()
            .map(|rule| rule.name().to_string())
            .collect()
    };
    assert_eq!(names(&host), vec!["甲变乙", "乙变丙"]);
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(content_text(&host), "丙丙");

    let rules = host.store().list_rules(RuleKind::Replace).unwrap();
    let first_id = rules[0].id().to_string();
    host.store()
        .set_rule_enabled(RuleKind::Replace, &first_id, false, 5_000)
        .unwrap();
    host.store()
        .set_rule_enabled(RuleKind::Replace, &first_id, true, 6_000)
        .unwrap();
    assert_eq!(names(&host), vec!["甲变乙", "乙变丙"]);
    let second_id = rules[1].id().to_string();
    let mut edited = input("乙变丙", "乙", "丙", false, false, true, 0);
    edited.id = Some(second_id);
    host.store().save_replace_rule(&edited, 7_000).unwrap();
    assert_eq!(names(&host), vec!["甲变乙", "乙变丙"]);
    assert!(host.reader_mut().reapply_replace_filter());
    assert_eq!(content_text(&host), "丙丙");
}

#[test]
fn empty_pattern_from_store_is_skipped_without_text_expansion() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "空模式", &[("u1", "第一章")], 100);
    source.set_text(&chapters[0].id, "甲乙");
    host.store()
        .save_replace_rule(&input("空字面量", "", "X", false, false, true, 1), 1_000)
        .unwrap();
    host.store()
        .save_replace_rule(&input("空正则", "", "Y", true, false, true, 2), 1_000)
        .unwrap();

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(content_text(&host), "甲乙");
    let warning = host.reader().snapshot().filter_warning.unwrap_or_default();
    assert!(warning.contains("无效") || warning.contains("跳过"));
}
