//! VS-04 找书加书架缺口 GAP-008～011 的回归测试（主机 A 轻量集）。

mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::{
    BookDetailActionState, BookDetailState, BookshelfState, ReaderSliceHost, SearchState,
};
use xy_reader_store::BookStore;

fn open_host() -> (tempfile::TempDir, ReaderSliceHost) {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "vs04-test-device")
            .unwrap();
    (dir, host)
}

fn load_first_detail(host: &mut ReaderSliceHost) -> String {
    let detail_key = match host.search_mut().search("苍穹") {
        SearchState::Ready(results) => results[0].detail_key.clone(),
        other => panic!("expected search results, got {other:?}"),
    };
    assert!(matches!(
        host.detail_mut().load(&detail_key),
        BookDetailState::Ready(_)
    ));
    detail_key
}

#[test]
fn gap008_invalid_group_fails_before_any_shelf_or_group_write() {
    let (_dir, mut host) = open_host();
    load_first_detail(&mut host);
    assert!(host.store().list_books().unwrap().is_empty());
    assert!(host.bookshelf().groups().unwrap().is_empty());

    let too_long = "分组".repeat(7);
    for (bad, expected) in [
        ("全部", "内置分组名"),
        ("默认", "内置分组名"),
        (too_long.as_str(), "不能超过"),
    ] {
        match host.detail_mut().add_to_shelf_in_group(bad, 1_100) {
            BookDetailActionState::Error(message) => {
                assert!(message.contains(expected), "{message}");
                assert!(!message.contains("invalid input"), "{message}");
            }
            other => panic!("expected invalid group error, got {other:?}"),
        }
        // 非法分组必须在写书/目录/分组之前被拒绝，不能留下半写入。
        assert!(host.store().list_books().unwrap().is_empty());
        assert!(host.bookshelf().groups().unwrap().is_empty());
        assert!(matches!(host.bookshelf_mut().load(), BookshelfState::Empty));
    }

    // 合法分组按 trim 后名称写入，且同一详情仍可正常加入书架。
    match host.detail_mut().add_to_shelf_in_group("  玄幻  ", 1_200) {
        BookDetailActionState::Added(result) => assert!(result.created),
        other => panic!("expected add result, got {other:?}"),
    }
    let groups = host.bookshelf().groups().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].name, "玄幻");
    assert_eq!(host.store().list_books().unwrap().len(), 1);
}

#[test]
fn gap009_and_gap011_detail_errors_are_safe_chinese_without_english_prefix() {
    let (_dir, mut host) = open_host();
    match host.detail_mut().load_for_book("missing-book") {
        BookDetailState::Error(message) => {
            assert_eq!(message, "书籍或书源不存在，请刷新后重试");
            assert!(!message.contains("book not found"), "{message}");
        }
        other => panic!("expected detail error, got {other:?}"),
    }
    // 未加载详情时的本地前置提示保持固定中文，不引入英文前缀。
    match host.detail_mut().add_to_shelf_in_group("玄幻", 1_300) {
        BookDetailActionState::Error(message) => assert_eq!(message, "请先加载书籍详情"),
        other => panic!("expected action error, got {other:?}"),
    }
}

#[test]
fn obs008_explore_open_search_trims_and_rejects_blank_query() {
    let (_dir, host) = open_host();
    assert_eq!(host.explore().open_search("   "), None);
    assert_eq!(host.explore().open_search("\t\n"), None);
    assert_eq!(
        host.explore().open_search("  苍穹 "),
        Some("苍穹".to_string())
    );
}
