mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::ReaderStatus;
use xy_reader_app::{AddBookmarkCommand, ReadingError, BOOK_PIN_BASE};
use xy_reader_store::{BookStore, CacheEntry, CacheStore, ChapterStore, ReadingProgressStore};

fn shelf_ids(host: &mut ReaderSliceHost) -> Vec<String> {
    let state = host.bookshelf_mut().load().clone();
    match state {
        xy_reader_app::BookshelfState::Ready(books) => {
            books.into_iter().map(|book| book.id).collect()
        }
        _ => Vec::new(),
    }
}

#[test]
fn pin_moves_book_to_top_and_unpin_restores_original_order() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "shelf-device")
            .unwrap();
    let (older, _) = seed_book(&host, &source, "旧书", &[("a1", "第一章")], 100);
    let (newer, _) = seed_book(&host, &source, "新书", &[("b1", "第一章")], 200);
    assert_eq!(
        shelf_ids(&mut host),
        vec![newer.id.clone(), older.id.clone()]
    );

    let old_updated_at = host
        .store()
        .get_book(&older.id)
        .unwrap()
        .unwrap()
        .updated_at;
    host.bookshelf_mut()
        .set_pinned(&older.id, true, 300)
        .unwrap();
    assert_eq!(
        shelf_ids(&mut host),
        vec![older.id.clone(), newer.id.clone()]
    );
    let stored = host.store().get_book(&older.id).unwrap().unwrap();
    assert_eq!(stored.manual_order, BOOK_PIN_BASE);
    assert_eq!(stored.updated_at, old_updated_at, "置顶不得更新 updated_at");

    let newer_updated_at = host
        .store()
        .get_book(&newer.id)
        .unwrap()
        .unwrap()
        .updated_at;
    host.bookshelf_mut()
        .set_pinned(&newer.id, true, 400)
        .unwrap();
    assert_eq!(
        shelf_ids(&mut host),
        vec![newer.id.clone(), older.id.clone()]
    );
    assert_eq!(
        host.store()
            .get_book(&newer.id)
            .unwrap()
            .unwrap()
            .manual_order,
        BOOK_PIN_BASE + 1,
        "连续置顶应在 PIN_BASE 之上递增，保证置顶内部顺序"
    );

    host.bookshelf_mut()
        .set_pinned(&newer.id, false, 500)
        .unwrap();
    assert_eq!(
        shelf_ids(&mut host),
        vec![older.id.clone(), newer.id.clone()]
    );
    let unpinned = host.store().get_book(&newer.id).unwrap().unwrap();
    assert_eq!(unpinned.manual_order, 0);
    assert_eq!(
        unpinned.updated_at, newer_updated_at,
        "取消置顶不得更新 updated_at"
    );

    let missing = host.bookshelf_mut().set_pinned("missing-book", true, 600);
    assert!(matches!(missing, Err(ReadingError::BookNotFound(_))));
}

#[test]
fn delete_book_removes_shelf_entry_and_cascades_progress_and_bookmarks() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "shelf-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "待删除", &[("c1", "第一章")], 100);
    let (keeper, _) = seed_book(&host, &source, "保留", &[("d1", "第一章")], 200);

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(8);
    host.reader_mut().save_progress(1_000).unwrap();
    host.bookmarks_mut()
        .toggle(AddBookmarkCommand {
            book_id: book.id.clone(),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_id: Some(chapters[0].id.clone()),
            chapter_index: 0,
            chapter_offset: 8,
            chapter_title: chapters[0].title.clone(),
            excerpt: "摘录@8".into(),
            note: String::new(),
            now_ms: 1_000,
        })
        .unwrap();
    assert!(host.store().get_progress(&book.id).unwrap().is_some());
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 1);

    assert!(host.bookshelf_mut().delete_book(&book.id).unwrap());
    assert!(host.store().get_book(&book.id).unwrap().is_none());
    assert!(host.store().list_chapters(&book.id).unwrap().is_empty());
    assert!(host.store().get_progress(&book.id).unwrap().is_none());
    assert!(host.bookmarks_mut().load_all().bookmarks.is_empty());
    assert_eq!(shelf_ids(&mut host), vec![keeper.id.clone()]);

    // 重复删除返回 false；空 ID 被用例拒绝。
    assert!(!host.bookshelf_mut().delete_book(&book.id).unwrap());
    assert!(matches!(
        host.bookshelf_mut().delete_book("   "),
        Err(ReadingError::InvalidInput(_))
    ));
}

#[test]
fn delete_book_clears_chapter_cache_rows_and_blobs() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "shelf-device").unwrap();
    let (book, chapters) = seed_book(&host, &source, "缓存清理", &[("e1", "第一章")], 100);
    let blob = cache_dir.join("chapters").join("e1.txt");
    fs::create_dir_all(blob.parent().unwrap()).unwrap();
    fs::write(&blob, "cached chapter body").unwrap();
    host.store()
        .upsert_cache_entry(&CacheEntry {
            cache_key: format!("chapter:{}:{}", book.id, chapters[0].id),
            kind: "chapter".into(),
            book_id: Some(book.id.clone()),
            chapter_id: Some(chapters[0].id.clone()),
            relative_path: "chapters/e1.txt".into(),
            content_hash: None,
            etag: None,
            byte_size: 19,
            fetched_at: 100,
            last_accessed_at: 100,
            expires_at: None,
        })
        .unwrap();
    assert_eq!(host.store().list_all_cache_entries().unwrap().len(), 1);
    assert!(host.bookshelf_mut().delete_book(&book.id).unwrap());
    assert!(host.store().list_all_cache_entries().unwrap().is_empty());
    assert!(!blob.exists());
}
