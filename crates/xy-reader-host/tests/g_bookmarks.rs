mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::{AddBookmarkCommand, BookmarkToggleOutcome};
use xy_reader_data::BookStore;
use xy_reader_feature::ReaderStatus;
use xy_reader_host::ReaderSliceHost;

fn command(
    book_id: &str,
    book_name: &str,
    chapter_id: &str,
    chapter_index: i64,
    offset: i64,
    title: &str,
) -> AddBookmarkCommand {
    AddBookmarkCommand {
        book_id: book_id.to_string(),
        book_name: book_name.to_string(),
        book_author: "测试作者".to_string(),
        chapter_id: Some(chapter_id.to_string()),
        chapter_index,
        chapter_offset: offset,
        chapter_title: title.to_string(),
        excerpt: format!("摘录@{offset}"),
        note: String::new(),
        now_ms: 1_000 + offset,
    }
}

#[test]
fn bookmark_toggle_is_idempotent_and_navigates_by_anchor() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "bm-device")
            .unwrap();
    let (book, chapters) = seed_book(
        &host,
        &source,
        "书签之书",
        &[("c1", "第一章 起点"), ("c2", "第二章 远方")],
        100,
    );

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(12);

    let first = host
        .bookmarks_mut()
        .toggle(command(
            &book.id,
            &book.name,
            &chapters[0].id,
            0,
            12,
            &chapters[0].title,
        ))
        .unwrap();
    assert!(matches!(first, BookmarkToggleOutcome::Added(_)));
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 1);
    assert!(host.bookmarks_mut().refresh_current(&book.id, 0, 12));

    let second = host
        .bookmarks_mut()
        .toggle(command(
            &book.id,
            &book.name,
            &chapters[0].id,
            0,
            12,
            &chapters[0].title,
        ))
        .unwrap();
    assert!(matches!(second, BookmarkToggleOutcome::Removed { .. }));
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 0);

    // 再建一枚，切到别的章节后用 open_at 跳回锚点。
    host.bookmarks_mut()
        .toggle(command(
            &book.id,
            &book.name,
            &chapters[0].id,
            0,
            8,
            &chapters[0].title,
        ))
        .unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(
        host.reader_mut().open_at(&book.id, 1, 5),
        ReaderStatus::Ready
    );
    assert_eq!(host.reader_mut().chapter().unwrap().chapter_index, 1);
    assert_eq!(host.reader_mut().offset(), 5);

    let saved = host.bookmarks_mut().load_all().bookmarks[0].clone();
    assert_eq!(
        host.reader_mut()
            .open_at(&book.id, saved.chapter_index, saved.chapter_offset),
        ReaderStatus::Ready
    );
    assert_eq!(host.reader_mut().chapter().unwrap().chapter_index, 0);
    assert_eq!(host.reader_mut().offset(), 8);
}

#[test]
fn cache_clear_keeps_bookmarks_and_backup_roundtrips_them() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "bm-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "缓存与书签", &[("c1", "第一章")], 100);
    host.reader_mut().open(&book.id);
    host.bookmarks_mut()
        .toggle(command(
            &book.id,
            &book.name,
            &chapters[0].id,
            0,
            6,
            &chapters[0].title,
        ))
        .unwrap();
    host.reader_mut().begin_session(1_000);
    host.reader_mut().save_progress(2_000).unwrap();

    host.maintenance_mut().clear_chapter_cache().unwrap();
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 1);

    let backup = host
        .maintenance_mut()
        .export_backup(3_000, "0.1.0")
        .unwrap();
    assert!(backup.manifest.datasets.contains(&"bookmarks".to_string()));

    let bookmark_id = host.bookmarks_mut().load_all().bookmarks[0].id.clone();
    assert!(host.bookmarks_mut().remove(&bookmark_id).unwrap());
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 0);

    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap().unwrap();
    host.refresh_after_restore();
    let restored = host.bookmarks_mut().load_all();
    assert_eq!(restored.bookmarks.len(), 1);
    assert_eq!(restored.bookmarks[0].chapter_offset, 6);
    assert_eq!(restored.bookmarks[0].book_name, "缓存与书签");
}

#[test]
fn deleting_book_cascades_its_bookmarks() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "bm-device")
            .unwrap();
    let (book, chapters) = seed_book(&host, &source, "将删除的书", &[("c1", "第一章")], 100);
    host.bookmarks_mut()
        .toggle(command(
            &book.id,
            &book.name,
            &chapters[0].id,
            0,
            3,
            &chapters[0].title,
        ))
        .unwrap();
    assert_eq!(host.bookmarks_mut().load_all().bookmarks.len(), 1);

    host.store().delete_book(&book.id).unwrap();
    let state = host.bookmarks_mut().load_all();
    assert_eq!(state.error, None);
    assert!(state.bookmarks.is_empty());
}
