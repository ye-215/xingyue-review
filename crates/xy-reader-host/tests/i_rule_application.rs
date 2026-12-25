mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::{ReplaceRuleInput, RuleKind};
use xy_reader_data::RuleStore;
use xy_reader_feature::ReaderStatus;
use xy_reader_host::ReaderSliceHost;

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
fn literal_regex_delete_and_title_rules_apply_when_reading() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "规则应用", &[("u1", "第一章 水印")], 100);
    source.set_text(&chapters[0].id, "广告第一行。\nAB12 水印34\nabc a.b axb");

    host.rules_mut()
        .save_replace(input("删广告", "广告", "", false, false, true, 1), 1_000)
        .unwrap();
    host.rules_mut()
        .save_replace(
            input("清理水印", "水印\\d+", "[已清理]", true, false, true, 2),
            1_000,
        )
        .unwrap();
    host.rules_mut()
        .save_replace(
            input("标题章号", "^第(一)章", "第1章", true, true, false, 3),
            1_000,
        )
        .unwrap();
    host.rules_mut()
        .save_replace(
            input("字面量点号", "a.b", "X", false, false, true, 4),
            1_000,
        )
        .unwrap();

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    let state = host.reader().snapshot();
    assert_eq!(state.chapter_title.as_deref(), Some("第1章 水印"));
    let text = content_text(&host);
    assert!(!text.contains("广告"));
    assert!(!text.contains("水印34"));
    assert!(text.contains("[已清理]"));
    assert!(
        text.contains("X axb"),
        "literal rule should not treat dot as regex: {text}"
    );
    assert!(text.contains("AB12"));
}

#[test]
fn rules_run_in_order_and_changes_apply_to_cached_chapter() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "顺序缓存", &[("u1", "第一章")], 100);
    source.set_text(&chapters[0].id, "甲乙");

    // 无规则时先加载一次，把原始正文写入缓存。
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(content_text(&host), "甲乙");

    host.rules_mut()
        .save_replace(input("甲变乙", "甲", "乙", false, false, true, 1), 1_000)
        .unwrap();
    host.rules_mut()
        .save_replace(input("乙变丙", "乙", "丙", false, false, true, 2), 1_000)
        .unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(content_text(&host), "丙丙");

    // 停用第一条规则后重新打开：缓存中仍是原文，按当前规则即时重算。
    let state = host.rules_mut().select_kind(RuleKind::Replace);
    assert_eq!(state.items[0].name(), "甲变乙");
    host.rules_mut().toggle_enabled(0, 2_000).unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(content_text(&host), "甲丙");

    // 删除全部规则后回到原文，证明缓存未被替换结果污染。
    host.rules_mut().delete(0, 3_000).unwrap();
    host.rules_mut().delete(0, 4_000).unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(content_text(&host), "甲乙");
}

#[test]
fn invalid_regex_is_skipped_without_breaking_reading() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "坏正则", &[("u1", "第一章")], 100);
    source.set_text(&chapters[0].id, "保留广告内容");

    // 绕过仓储校验直接写入历史/外部来源的坏正则，验证读取时跳过而不阻断阅读。
    host.store()
        .save_replace_rule(&input("坏正则", "(", "X", true, false, true, 1), 1_000)
        .unwrap();
    host.rules_mut()
        .save_replace(input("好规则", "广告", "", false, false, true, 2), 1_000)
        .unwrap();

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().snapshot().error, None);
    assert_eq!(content_text(&host), "保留内容");
}

#[test]
fn scope_and_exclude_scope_match_chapter_title_and_disabled_rules_are_ignored() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "rule-device")
            .unwrap();
    let (book, chapters) = seed_book(
        &host,
        &source,
        "范围规则",
        &[
            ("u1", "第一章 保留"),
            ("u2", "第二章 保留 排除"),
            ("u3", "第三章 普通"),
        ],
        100,
    );
    source.set_text(&chapters[0].id, "X Y");
    source.set_text(&chapters[1].id, "X Y");
    source.set_text(&chapters[2].id, "X Y");

    let mut scoped = input("范围", "X", "Z", false, false, true, 1);
    scoped.scope = "保留".into();
    host.rules_mut().save_replace(scoped, 1_000).unwrap();
    let mut excluded = input("排除", "Y", "W", false, false, true, 2);
    excluded.exclude_scope = "排除".into();
    host.rules_mut().save_replace(excluded, 1_000).unwrap();
    let mut disabled = input("停用", "Z", "Q", false, false, true, 3);
    disabled.is_enabled = false;
    host.rules_mut().save_replace(disabled, 1_000).unwrap();

    // 第一章：包含范围命中，排除范围未命中，停用规则不生效。
    assert_eq!(
        host.reader_mut().open_at(&book.id, 0, 0),
        ReaderStatus::Ready
    );
    assert_eq!(content_text(&host), "Z W");
    // 第二章：包含范围命中，但排除范围命中，所以 Y 不被替换；X->Z 仍生效。
    assert_eq!(
        host.reader_mut().open_at(&book.id, 1, 0),
        ReaderStatus::Ready
    );
    assert_eq!(content_text(&host), "Z Y");
    // 第三章：包含范围未命中跳过 X->Z，排除范围未命中使 Y->W 生效。
    assert_eq!(
        host.reader_mut().open_at(&book.id, 2, 0),
        ReaderStatus::Ready
    );
    assert_eq!(content_text(&host), "X W");
}
