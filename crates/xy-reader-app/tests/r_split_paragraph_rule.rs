mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::{ReaderSliceHost, ReaderStatus, ReplaceRuleInput};

const ADAPTED_SPLIT_RULE: &str = include_str!("fixtures/rule20_split_paragraph.txt");

fn split_rule() -> ReplaceRuleInput {
    ReplaceRuleInput {
        id: None,
        name: "拆分段落".to_string(),
        group_name: String::new(),
        pattern: ADAPTED_SPLIT_RULE.trim().to_string(),
        replacement: "$0\n".to_string(),
        is_regex: true,
        scope_title: false,
        scope_content: true,
        scope: String::new(),
        exclude_scope: String::new(),
        timeout_ms: 3000,
        is_enabled: true,
        sort_order: 1,
    }
}

#[test]
fn fancy_split_paragraph_rule_saves_and_applies_same_as_original() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "分段", &[("u1", "第一章")], 100);
    let raw = "系统提示如下：宿主需要完成三个任务；完成后可获得奖励。\n第一段内容测试文字内容测试文字内容测试文字内容测试文字。第二段内容测试文字内容测试文字内容测试文字内容测试文字。\n他缓缓说道：“我明白了，这件事还要再想想，等明日再说。”说完便转身离去。";
    let expected = "系统提示如下：\n宿主需要完成三个任务；完成后可获得奖励。\n第一段内容测试文字内容测试文字内容测试文字内容测试文字。\n第二段内容测试文字内容测试文字内容测试文字内容测试文字。\n他缓缓说道：“我明白了，这件事还要再想想，等明日再说。”说完便转身离去。";
    source.set_text(&chapters[0].id, raw);

    host.rules_mut().save_replace(split_rule(), 1_000).unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().content().unwrap().text, expected);
}

#[test]
fn variable_lookbehind_rule_still_rejected_without_expansion() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "rule-device").unwrap();
    let mut rule = split_rule();
    rule.pattern = "(?<![：；][^\\n：；]{0,9})[；]".to_string();
    assert!(host.rules_mut().save_replace(rule, 1_000).is_err());
}
