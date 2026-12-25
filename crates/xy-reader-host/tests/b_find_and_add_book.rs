mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::*;
use xy_reader_data::{ChapterStore, ReadingProgressStore};
use xy_reader_feature::*;
use xy_reader_host::ReaderSliceHost;

#[test]
fn b_path_search_detail_add_and_update_catalog_preserve_progress() {
    use xy_reader_core::{ReadingAnchor, ReadingProgress};
    use xy_reader_feature::{BookDetailActionState, BookDetailState, SearchState};

    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    // 搜索结果是派生数据，不写入权威书架。
    let results = match host.search_mut().search("苍穹") {
        SearchState::Ready(results) => results.clone(),
        other => panic!("expected search results, got {other:?}"),
    };
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].name, "苍穹剑录");
    assert!(results.iter().any(|item| item.source_name == "星阅备用源"));
    assert!(matches!(host.bookshelf_mut().load(), BookshelfState::Empty));
    let detail_key = results[0].detail_key.clone();

    // 详情同样不落库；加入书架才通过单一 UseCase 写 books 与 chapters。
    assert!(matches!(
        host.detail_mut().load(&detail_key),
        BookDetailState::Ready(_)
    ));
    assert!(matches!(host.bookshelf_mut().load(), BookshelfState::Empty));

    let added = match host.detail_mut().add_to_shelf(1_000) {
        BookDetailActionState::Added(added) => added.clone(),
        other => panic!("expected add result, got {other:?}"),
    };
    assert!(added.created);
    assert_eq!(added.chapter_count, 4);
    let book_id = added.book_id.clone();

    // 重复加入幂等：不产生第二条书架记录。
    let again = match host.detail_mut().add_to_shelf_in_group("玄幻", 1_100) {
        BookDetailActionState::Added(again) => again.clone(),
        other => panic!("expected second add result, got {other:?}"),
    };
    assert!(!again.created);
    assert_eq!(again.book_id, book_id);
    let groups = host.bookshelf().groups().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].name, "玄幻");
    assert!(matches!(
        host.bookshelf_mut().load_group_with_query(&groups[0].id, ""),
        BookshelfState::Ready(v) if v.len() == 1
    ));
    let shelf = match host.bookshelf_mut().load() {
        BookshelfState::Ready(shelf) => shelf.clone(),
        other => panic!("expected shelf, got {other:?}"),
    };
    assert_eq!(shelf.len(), 1);
    assert!(
        matches!(host.bookshelf_mut().load_with_query("青衫"), BookshelfState::Ready(v) if v.len() == 1)
    );
    assert!(matches!(
        host.bookshelf_mut().load_with_query("不存在"),
        BookshelfState::Empty
    ));

    // 给新增书设置正文并保存阅读进度到第二章。
    let chapters = host.store().list_chapters(&book_id).unwrap();
    assert_eq!(chapters.len(), 4);
    for chapter in &chapters {
        source.set_text(
            &chapter.id,
            &format!(
                "{} 的正文内容，用于验证目录更新后仍能按 URL 续读。",
                chapter.title
            ),
        );
    }
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    // 直接写进度：第二章 + 字符偏移 12。
    let second = chapters[1].clone();
    let saved = host
        .store()
        .save_progress_if_newer(&ReadingProgress {
            book_id: book_id.clone(),
            anchor: ReadingAnchor {
                chapter_id: Some(second.id.clone()),
                chapter_url: second.url.clone(),
                chapter_index: 1,
                chapter_offset: 12,
            },
            chapter_title: second.title.clone(),
            device_id: "test-device".into(),
            updated_at: 2_000,
        })
        .unwrap();
    assert_eq!(saved, SaveProgressOutcome::Saved);

    // 更新目录：章节重新写入，但 read_progress 不被清空，URL/偏移仍可恢复。
    let updated = match host.detail_mut().update_catalog(&book_id, 3_000) {
        BookDetailActionState::Updated(updated) => updated.clone(),
        other => panic!("expected update result, got {other:?}"),
    };
    assert_eq!(updated.chapter_count, 4);
    let progress = host
        .store()
        .get_progress(&book_id)
        .unwrap()
        .expect("progress preserved");
    assert_eq!(progress.anchor.chapter_url, second.url);
    assert_eq!(progress.anchor.chapter_index, 1);
    assert_eq!(progress.anchor.chapter_offset, 12);
    assert_eq!(progress.chapter_title, second.title);

    let new_chapters = host.store().list_chapters(&book_id).unwrap();
    for chapter in &new_chapters {
        source.set_text(
            &chapter.id,
            &format!("{} 更新后的正文内容。", chapter.title),
        );
    }
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    assert_eq!(host.reader().chapter().unwrap().url, second.url);
    assert_eq!(host.reader().offset(), 12);
}
