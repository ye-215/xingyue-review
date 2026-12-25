mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_data::ChapterStore;
use xy_reader_feature::{
    BookDetailActionState, BookDetailState, BookshelfState, HomeSourceOption, ReaderStatus,
};
use xy_reader_host::ReaderSliceHost;

fn read_once(host: &mut ReaderSliceHost, book_id: &str, offset: i64, start: i64, end: i64) {
    assert_eq!(host.reader_mut().open(book_id), ReaderStatus::Ready);
    host.reader_mut().begin_session(start);
    host.reader_mut().set_offset(offset);
    host.reader_mut().save_progress(start + 1).unwrap();
    host.reader_mut().finish_session(end).unwrap();
}

#[test]
fn home_loads_recommendations_and_cycles_recommendation_sources() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();

    let state = host.home_mut().load();
    assert_eq!(state.error, None);
    assert_eq!(state.recommendations.len(), 3);
    assert_eq!(
        state.sources,
        vec![
            HomeSourceOption {
                source_key: "xingyue-fixture".into(),
                source_name: "星阅示例源".into(),
            },
            HomeSourceOption {
                source_key: "xingyue-fixture-alt".into(),
                source_name: "星阅备用源".into(),
            },
        ]
    );
    assert_eq!(state.active_source_key, None);

    let first = host.home_mut().cycle_source();
    assert_eq!(first.active_source_key.as_deref(), Some("xingyue-fixture"));
    assert_eq!(first.recommendations.len(), 2);
    assert!(first
        .recommendations
        .iter()
        .all(|item| item.source_name == "星阅示例源"));

    let second = host.home_mut().cycle_source();
    assert_eq!(
        second.active_source_key.as_deref(),
        Some("xingyue-fixture-alt")
    );
    assert_eq!(second.recommendations.len(), 1);
    assert_eq!(second.recommendations[0].name, "苍穹剑录");

    let back = host.home_mut().cycle_source();
    assert_eq!(back.active_source_key, None);
    assert_eq!(back.recommendations.len(), 3);
}

#[test]
fn home_refresh_reloads_stats_and_shelf_detail_comes_from_authoritative_data() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let (book, chapters) = seed_book(
        &host,
        &source,
        "首页详情",
        &[("a1", "第一章 起"), ("a2", "第二章 承")],
        100,
    );

    read_once(&mut host, &book.id, 4, 1_000, 3_000);
    let before = host.home_mut().load();
    assert_eq!(before.overview.total_read_ms, 2_000);
    assert_eq!(before.recent.len(), 1);

    read_once(&mut host, &book.id, 8, 4_000, 7_000);
    let after = host.home_mut().refresh();
    assert_eq!(after.overview.total_read_ms, 5_000);
    assert_eq!(after.records.len(), 2);

    let detail_state = host.detail_mut().load_for_book(&book.id).clone();
    let BookDetailState::Ready(detail) = detail_state else {
        panic!("expected shelf detail ready, got {detail_state:?}");
    };
    assert_eq!(detail.detail_key, format!("shelf:{}", book.id));
    assert_eq!(detail.name, "首页详情");
    assert_eq!(detail.chapters.len(), 2);
    assert_eq!(detail.chapters[1].title, "第二章 承");
    assert_eq!(detail.chapters[1].url, chapters[1].url);
}

#[test]
fn home_recommendation_opens_detail_and_adds_to_shelf() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "home-device")
            .unwrap();
    let state = host.home_mut().load();
    let detail_key = state.recommendations[0].detail_key.clone();

    let detail_state = host.detail_mut().load(&detail_key).clone();
    assert!(matches!(detail_state, BookDetailState::Ready(_)));
    let action = host.detail_mut().add_to_shelf(2_000).clone();
    let BookDetailActionState::Added(result) = action else {
        panic!("expected added, got {action:?}");
    };
    assert!(result.created);
    assert_eq!(result.chapter_count, 4);
    let BookshelfState::Ready(books) = host.bookshelf_mut().load().clone() else {
        panic!("bookshelf should be ready");
    };
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].name, "苍穹剑录");
    let chapters = host.store().list_chapters(&result.book_id).unwrap();
    assert_eq!(chapters.len(), 4);
    // 夹具发现源只提供目录，正文仍需由在线书源或正文夹具补足；加入书架与详情入口已闭环。
    assert_eq!(chapters[0].title, "第一章 山雨欲来");

    let missing = host.detail_mut().load_for_book("missing-book").clone();
    assert!(matches!(missing, BookDetailState::Error(_)));
}
