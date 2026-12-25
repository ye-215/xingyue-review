mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::{AddBookmarkCommand, ReadingError, BOOK_PIN_BASE};
use xy_reader_data::{BookGroupStore, BookStore, ChapterStore, ReadingProgressStore};
use xy_reader_feature::{BookshelfState, ReaderStatus, ShelfGroupFilter};
use xy_reader_host::ReaderSliceHost;

fn shelf_ids(state: &BookshelfState) -> Vec<String> {
    match state {
        BookshelfState::Ready(books) => books.iter().map(|book| book.id.clone()).collect(),
        _ => Vec::new(),
    }
}

fn summary_names(host: &mut ReaderSliceHost) -> Vec<(String, u32, bool)> {
    host.bookshelf_mut()
        .refresh_summaries()
        .unwrap()
        .into_iter()
        .map(|summary| (summary.name, summary.book_count, summary.is_builtin))
        .collect()
}

#[test]
fn groups_builtin_custom_validation_order_and_rename() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "group-device")
            .unwrap();
    assert_eq!(
        summary_names(&mut host),
        vec![("全部".to_string(), 0, true), ("默认".to_string(), 0, true)]
    );

    for bad in [
        "",
        "   ",
        "全部",
        " 默认 ",
        "这是一个超过十二个字符长度限制的分组",
    ] {
        assert!(
            matches!(
                host.bookshelf_mut().create_group(bad, 100),
                Err(ReadingError::InvalidInput(_))
            ),
            "分组名应被拒绝：{bad:?}"
        );
    }
    let first = host.bookshelf_mut().create_group(" 待看 ", 100).unwrap();
    assert_eq!(first.name, "待看");
    assert!(matches!(
        host.bookshelf_mut().create_group("待看", 110),
        Err(ReadingError::InvalidInput(_))
    ));
    let second = host.bookshelf_mut().create_group("已读", 120).unwrap();
    assert_eq!(
        summary_names(&mut host),
        vec![
            ("全部".to_string(), 0, true),
            ("默认".to_string(), 0, true),
            ("待看".to_string(), 0, false),
            ("已读".to_string(), 0, false),
        ]
    );

    // 上移「已读」到「待看」之前；到边界返回 false 且不改数据。
    assert!(host
        .bookshelf_mut()
        .move_group(&second.id, -1, 130)
        .unwrap());
    assert_eq!(
        summary_names(&mut host),
        vec![
            ("全部".to_string(), 0, true),
            ("默认".to_string(), 0, true),
            ("已读".to_string(), 0, false),
            ("待看".to_string(), 0, false),
        ]
    );
    assert!(!host
        .bookshelf_mut()
        .move_group(&second.id, -1, 140)
        .unwrap());
    assert!(!host.bookshelf_mut().move_group(&first.id, 1, 150).unwrap());
    assert!(matches!(
        host.bookshelf_mut().move_group("all", 1, 155),
        Err(ReadingError::InvalidInput(_))
    ));

    // 重命名校验：重名拒绝、内置名拒绝、合法改名生效。
    assert!(matches!(
        host.bookshelf_mut().rename_group(&first.id, "已读", 160),
        Err(ReadingError::InvalidInput(_))
    ));
    assert!(matches!(
        host.bookshelf_mut().rename_group(&first.id, "默认", 170),
        Err(ReadingError::InvalidInput(_))
    ));
    assert!(host
        .bookshelf_mut()
        .rename_group(&first.id, "精品", 180)
        .unwrap());
    let names: Vec<String> = summary_names(&mut host)
        .into_iter()
        .map(|item| item.0)
        .collect();
    assert_eq!(names, vec!["全部", "默认", "已读", "精品"]);

    // 内置分组不可重命名/删除。
    assert!(matches!(
        host.bookshelf_mut().rename_group("all", "x", 190),
        Err(ReadingError::InvalidInput(_))
    ));
    assert!(matches!(
        host.bookshelf_mut().delete_group("default"),
        Err(ReadingError::InvalidInput(_))
    ));
}

#[test]
fn move_selected_delete_group_keeps_books_and_filter_falls_back() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "move-device")
            .unwrap();
    let (a, _) = seed_book(&host, &source, "甲", &[("a1", "第一章")], 100);
    let (b, _) = seed_book(&host, &source, "乙", &[("b1", "第一章")], 200);
    let (c, _) = seed_book(&host, &source, "丙", &[("c1", "第一章")], 300);
    let group = host.bookshelf_mut().create_group("待看", 400).unwrap();

    host.bookshelf_mut().load();
    host.bookshelf_mut().enter_selection();
    host.bookshelf_mut().toggle_select(&a.id);
    host.bookshelf_mut().toggle_select(&c.id);
    assert_eq!(host.bookshelf_mut().selected_count(), 2);

    // 目标分组不存在时失败并回滚：书籍不丢，选择保留供重试。
    assert!(matches!(
        host.bookshelf_mut()
            .move_selected(Some("missing-group"), 500),
        Err(ReadingError::InvalidInput(_)) | Err(ReadingError::BookNotFound(_))
    ));
    assert_eq!(host.bookshelf_mut().selected_count(), 2);
    assert_eq!(shelf_ids(host.bookshelf_mut().load()).len(), 3);
    assert_eq!(
        host.store().list_books_in_group(&group.id).unwrap().len(),
        0
    );

    let moved = host
        .bookshelf_mut()
        .move_selected(Some(&group.id), 600)
        .unwrap();
    assert_eq!(moved, 2);
    assert!(!host.bookshelf_mut().selection_mode());
    assert_eq!(
        summary_names(&mut host),
        vec![
            ("全部".to_string(), 3, true),
            ("默认".to_string(), 1, true),
            ("待看".to_string(), 2, false),
        ]
    );
    assert_eq!(
        shelf_ids(host.bookshelf_mut().load_default_with_query("")),
        vec![b.id.clone()]
    );
    assert_eq!(
        shelf_ids(host.bookshelf_mut().load_group_with_query(&group.id, "")),
        vec![c.id.clone(), a.id.clone()]
    );

    // 从组内搜索「丙」只过滤当前数据，不改变持久化。
    assert_eq!(
        shelf_ids(host.bookshelf_mut().load_group_with_query(&group.id, "丙")),
        vec![c.id.clone()]
    );

    // 当前筛选为自定义组时删除该组：书籍保留在全部/默认原归属，filter 回退 All。
    host.bookshelf_mut().load_group_with_query(&group.id, "");
    assert!(host.bookshelf_mut().delete_group(&group.id).unwrap());
    assert!(!host.bookshelf_mut().delete_group(&group.id).unwrap());
    assert_eq!(host.bookshelf_mut().filter(), &ShelfGroupFilter::All);
    assert_eq!(
        shelf_ids(host.bookshelf_mut().load()),
        vec![c.id, b.id, a.id]
    );
    assert!(host
        .store()
        .list_books_in_group(&group.id)
        .unwrap()
        .is_empty());
    assert_eq!(
        summary_names(&mut host),
        vec![("全部".to_string(), 3, true), ("默认".to_string(), 3, true),]
    );
}

#[test]
fn drag_reorder_only_all_non_selection_and_persists_across_restart() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let (a_id, b_id, c_id) = {
        let mut host =
            ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "drag-device").unwrap();
        let (a, _) = seed_book(&host, &source, "甲", &[("a1", "第一章")], 100);
        let (b, _) = seed_book(&host, &source, "乙", &[("b1", "第一章")], 200);
        let (c, _) = seed_book(&host, &source, "丙", &[("c1", "第一章")], 300);
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![c.id.clone(), b.id.clone(), a.id.clone()]
        );

        host.bookshelf_mut().set_pinned(&b.id, true, 400).unwrap();
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![b.id.clone(), c.id.clone(), a.id.clone()]
        );
        let before: Vec<(String, i64, i64)> = [&a.id, &b.id, &c.id]
            .iter()
            .map(|id| {
                let book = host.store().get_book(id).unwrap().unwrap();
                (book.id.clone(), book.manual_order, book.updated_at)
            })
            .collect();

        // 把底部「甲」拖到「丙」位置：非置顶区 [丙, 甲] -> [甲, 丙]，置顶「乙」保持首位。
        assert!(host.bookshelf_mut().drag_reorder(&a.id, &c.id).unwrap());
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![b.id.clone(), a.id.clone(), c.id.clone()]
        );
        for id in [&a.id, &b.id, &c.id] {
            let after = host.store().get_book(id).unwrap().unwrap();
            let old = before.iter().find(|entry| &entry.0 == id).unwrap();
            assert_eq!(
                after.updated_at, old.2,
                "拖拽只改 manual_order，不改 updated_at"
            );
        }
        assert!(host.store().get_book(&b.id).unwrap().unwrap().manual_order >= BOOK_PIN_BASE);
        assert!(host.store().get_book(&a.id).unwrap().unwrap().manual_order < BOOK_PIN_BASE);
        assert!(host.store().get_book(&c.id).unwrap().unwrap().manual_order < BOOK_PIN_BASE);

        // 向下拖：把「丙」拖到首位「甲」的槽位，应落在目标原位置而不是越过目标。
        assert!(host.bookshelf_mut().drag_reorder(&c.id, &a.id).unwrap());
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![b.id.clone(), c.id.clone(), a.id.clone()]
        );
        assert!(host.bookshelf_mut().drag_reorder(&a.id, &c.id).unwrap());
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![b.id.clone(), a.id.clone(), c.id.clone()]
        );

        // 置顶书不可被拖入普通区；拖拽被拒绝时旧顺序保持不变。
        assert!(host.bookshelf_mut().drag_reorder(&b.id, &a.id).is_err());
        assert!(host.bookshelf_mut().drag_reorder(&a.id, &b.id).is_err());
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![b.id.clone(), a.id.clone(), c.id.clone()]
        );

        // 仅「全部」非选择态可拖拽。
        let group = host.bookshelf_mut().create_group("分组", 500).unwrap();
        host.bookshelf_mut().load_group_with_query(&group.id, "");
        assert!(host.bookshelf_mut().drag_reorder(&a.id, &c.id).is_err());
        host.bookshelf_mut().load();
        host.bookshelf_mut().enter_selection();
        assert!(host.bookshelf_mut().drag_reorder(&a.id, &c.id).is_err());
        host.bookshelf_mut().exit_selection();

        // 单事务排序：含不存在的 id 时失败且原顺序不变。
        assert!(host
            .store()
            .set_books_manual_order(&[c.id.clone(), "missing-book".into()])
            .is_err());
        assert_eq!(
            shelf_ids(host.bookshelf_mut().load()),
            vec![b.id.clone(), a.id.clone(), c.id.clone()]
        );
        (a.id, b.id, c.id)
    };

    // 重启后顺序保持。
    let mut reopened =
        ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "drag-device-2").unwrap();
    assert_eq!(
        shelf_ids(reopened.bookshelf_mut().load()),
        vec![b_id, a_id, c_id]
    );
}

#[test]
fn selection_batch_delete_cascades_and_rejects_empty_or_bad_target() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "batch-device")
            .unwrap();
    let (a, a_chapters) = seed_book(&host, &source, "甲", &[("a1", "第一章")], 100);
    let (b, _) = seed_book(&host, &source, "乙", &[("b1", "第一章")], 200);
    let (c, _) = seed_book(&host, &source, "丙", &[("c1", "第一章")], 300);
    let group = host.bookshelf_mut().create_group("收藏", 350).unwrap();

    assert_eq!(host.reader_mut().open(&a.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(6);
    host.reader_mut().save_progress(400).unwrap();
    host.bookmarks_mut()
        .toggle(AddBookmarkCommand {
            book_id: a.id.clone(),
            book_name: a.name.clone(),
            book_author: a.author.clone(),
            chapter_id: Some(a_chapters[0].id.clone()),
            chapter_index: 0,
            chapter_offset: 6,
            chapter_title: a_chapters[0].title.clone(),
            excerpt: "摘录".into(),
            note: String::new(),
            now_ms: 400,
        })
        .unwrap();
    host.bookshelf_mut().load();
    host.bookshelf_mut().enter_selection();
    host.bookshelf_mut().toggle_select(&a.id);
    host.bookshelf_mut()
        .move_selected(Some(&group.id), 450)
        .unwrap();
    assert_eq!(
        host.store().list_books_in_group(&group.id).unwrap().len(),
        1
    );

    // 退出选择清空选择；空选择批量删除返回错误且不删任何书。
    host.bookshelf_mut().load();
    host.bookshelf_mut().enter_selection();
    host.bookshelf_mut().select_all();
    assert_eq!(host.bookshelf_mut().selected_count(), 3);
    host.bookshelf_mut().exit_selection();
    assert_eq!(host.bookshelf_mut().selected_count(), 0);
    assert!(host.bookshelf_mut().delete_selected().is_err());
    assert_eq!(shelf_ids(host.bookshelf_mut().load()).len(), 3);

    host.bookshelf_mut().enter_selection();
    host.bookshelf_mut().toggle_select(&a.id);
    host.bookshelf_mut().toggle_select(&b.id);
    assert_eq!(host.bookshelf_mut().delete_selected().unwrap(), 2);
    assert!(!host.bookshelf_mut().selection_mode());
    assert!(host.store().get_book(&a.id).unwrap().is_none());
    assert!(host.store().get_book(&b.id).unwrap().is_none());
    assert!(host.store().list_chapters(&a.id).unwrap().is_empty());
    assert!(host.store().get_progress(&a.id).unwrap().is_none());
    assert!(host.bookmarks_mut().load_all().bookmarks.is_empty());
    assert!(host
        .store()
        .list_books_in_group(&group.id)
        .unwrap()
        .is_empty());
    assert_eq!(shelf_ids(host.bookshelf_mut().load()), vec![c.id.clone()]);
    assert_eq!(
        summary_names(&mut host),
        vec![
            ("全部".to_string(), 1, true),
            ("默认".to_string(), 1, true),
            ("收藏".to_string(), 0, false),
        ]
    );
}

#[test]
fn shelf_book_info_and_switch_source_keep_progress_and_bookmarks() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "info-device")
            .unwrap();
    let (book, chapters) = seed_book(
        &host,
        &source,
        "苍穹剑录",
        &[
            ("fixture://cangqiong/0", "第一章 山雨欲来"),
            ("fixture://cangqiong/1", "第二章 破庙残剑"),
        ],
        100,
    );
    let mut stored = host.store().get_book(&book.id).unwrap().unwrap();
    stored.source_key = "xingyue-fixture".into();
    stored.source_name = "星阅示例源".into();
    stored.book_url = "fixture://cangqiong".into();
    stored.toc_url = "fixture://cangqiong/toc".into();
    host.store().upsert_book(&stored).unwrap();
    let (plain, _) = seed_book(&host, &source, "未读", &[("p1", "第一章")], 120);

    // 无进度：信息不得伪造进度字段。
    let plain_info = host
        .bookshelf_mut()
        .load_shelf_book_info(&plain.id)
        .unwrap();
    assert_eq!(plain_info.chapter_count, 1);
    assert_eq!(plain_info.source_name, "测试源");
    assert!(plain_info.progress_chapter_title.is_none());
    assert!(plain_info.progress_percent.is_none());
    assert_eq!(plain_info.added_at, 120);
    assert_eq!(host.bookshelf().shelf_info().unwrap().book_id, plain.id);

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(4);
    host.reader_mut().save_progress(2_000).unwrap();
    host.bookmarks_mut()
        .toggle(AddBookmarkCommand {
            book_id: book.id.clone(),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_id: Some(chapters[0].id.clone()),
            chapter_index: 0,
            chapter_offset: 4,
            chapter_title: chapters[0].title.clone(),
            excerpt: "旧书签".into(),
            note: String::new(),
            now_ms: 2_000,
        })
        .unwrap();
    let info = host.bookshelf_mut().load_shelf_book_info(&book.id).unwrap();
    assert_eq!(info.name, "苍穹剑录");
    assert_eq!(info.chapter_count, 2);
    assert_eq!(
        info.progress_chapter_title.as_deref(),
        Some("第一章 山雨欲来")
    );
    assert_eq!(info.progress_percent, Some(50));

    // 书架入口换源：候选加载 -> 切换成功，进度与书签保留，信息刷新为新源/新章数。
    let state = host.shelf_book_switch_candidates(&book.id);
    assert_eq!(state.candidates.len(), 1);
    assert_eq!(state.candidates[0].source_name, "星阅备用源");
    let detail_key = state.candidates[0].detail_key.clone();
    let switched = host
        .shelf_book_switch_to(&book.id, &detail_key, 3_000)
        .unwrap();
    assert_eq!(switched.source_name, "星阅备用源");
    assert_eq!(switched.chapter_count, 5);
    assert!(host.store().get_progress(&book.id).unwrap().is_some());
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 1);
    let after = host.bookshelf_mut().load_shelf_book_info(&book.id).unwrap();
    assert_eq!(after.source_name, "星阅备用源");
    assert_eq!(after.chapter_count, 5);
    assert!(after.progress_chapter_title.is_some());
    assert!(after.progress_percent.is_some());
    assert_eq!(
        host.store()
            .get_book(&book.id)
            .unwrap()
            .unwrap()
            .source_name,
        "星阅备用源"
    );
    assert!(host
        .shelf_book_switch_to(&book.id, "missing-key", 4_000)
        .is_err());
}
