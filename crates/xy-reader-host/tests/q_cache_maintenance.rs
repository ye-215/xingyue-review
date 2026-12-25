mod common;

use std::fs;
use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::*;
use xy_reader_data::{
    BookStore, BookmarkStore, CacheEntry, CacheStore, ExploreCacheEntry, ExploreCacheStore,
    ReadingProgressStore, ReadingSessionStore, RuleStore,
};
use xy_reader_host::ReaderSliceHost;

fn write_blob(cache_dir: &std::path::Path, relative_path: &str, content: &str) {
    let path = cache_dir.join(relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

fn seed_cache_entry(
    host: &ReaderSliceHost,
    cache_dir: &std::path::Path,
    cache_key: &str,
    kind: &str,
    relative_path: &str,
    content: &str,
    fetched_at: i64,
    last_accessed_at: i64,
) {
    write_blob(cache_dir, relative_path, content);
    host.store()
        .upsert_cache_entry(&CacheEntry {
            cache_key: cache_key.into(),
            kind: kind.into(),
            book_id: None,
            chapter_id: None,
            relative_path: relative_path.into(),
            content_hash: None,
            etag: None,
            byte_size: content.len() as i64,
            fetched_at,
            last_accessed_at,
            expires_at: None,
        })
        .unwrap();
}

#[test]
fn cache_overview_and_category_clear_only_touch_target() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "q-device").unwrap();
    let (book, _chapters) = seed_book(&host, &source, "缓存统计", &[("u1", "第一章")], 100);
    host.reader_mut().open(&book.id);
    host.reader_mut().set_offset(2);
    host.reader_mut().save_progress(200).unwrap();

    seed_cache_entry(
        &host,
        &cache_dir,
        "article:a1",
        "article",
        "articles/a1.txt",
        "article-body-123",
        2_000,
        9_000_000_000_000,
    );
    seed_cache_entry(
        &host,
        &cache_dir,
        "image:i1",
        "image",
        "images/i1.bin",
        "img",
        2_100,
        8_000_000_000_000,
    );
    seed_cache_entry(
        &host,
        &cache_dir,
        "mystery:m1",
        "mystery",
        "misc/m1.txt",
        "xyz",
        2_200,
        8_500_000_000_000,
    );

    let state = host.maintenance_mut().load();
    let overview = state.cache_overview.clone().expect("overview loaded");
    let all_rows = host.store().list_all_cache_entries().unwrap();
    let expected_total_bytes: u64 = all_rows
        .iter()
        .map(|entry| entry.byte_size.max(0) as u64)
        .sum();
    assert_eq!(overview.total_entries, all_rows.len() as u64);
    assert_eq!(overview.total_bytes, expected_total_bytes);
    assert_eq!(
        overview
            .by_kind
            .iter()
            .map(|row| row.kind)
            .collect::<Vec<_>>(),
        CacheKind::ALL.to_vec()
    );

    let article = overview
        .by_kind
        .iter()
        .find(|row| row.kind == CacheKind::Article)
        .unwrap();
    assert_eq!(article.entry_count, 1);
    assert_eq!(article.byte_size, 16);
    assert_eq!(article.last_accessed_at, Some(9_000_000_000_000));
    let other = overview
        .by_kind
        .iter()
        .find(|row| row.kind == CacheKind::Other)
        .unwrap();
    assert_eq!(other.entry_count, 1);
    assert_eq!(other.byte_size, 3);
    assert_eq!(other.last_accessed_at, Some(8_500_000_000_000));
    assert_eq!(overview.latest_accessed_at, Some(9_000_000_000_000));
    assert_eq!(state.cache_status, xy_reader_feature::CacheStatus::Ready);

    // 按 image 清理：只影响 image 的 Blob 与记录。
    let result = host
        .maintenance_mut()
        .clear_cache(Some(CacheKind::Image))
        .unwrap();
    assert_eq!(result.cleared_entries, 1);
    assert_eq!(result.freed_bytes, 3);
    assert!(!cache_dir.join("images/i1.bin").exists());
    assert!(host
        .store()
        .list_cache_entries_by_kind("image")
        .unwrap()
        .is_empty());
    assert_eq!(
        host.store()
            .list_cache_entries_by_kind("article")
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        host.store()
            .list_cache_entries_by_kind("chapter")
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        host.store()
            .list_cache_entries_by_kind("mystery")
            .unwrap()
            .len(),
        1
    );
    assert!(cache_dir.join("articles/a1.txt").exists());
    let snapshot = host.maintenance().snapshot();
    assert!(snapshot
        .cache_message
        .as_deref()
        .unwrap_or("")
        .contains("未受影响"));
    assert_eq!(
        snapshot
            .cache_overview
            .as_ref()
            .unwrap()
            .by_kind
            .iter()
            .find(|row| row.kind == CacheKind::Image)
            .unwrap()
            .entry_count,
        0
    );
}

#[test]
fn clear_all_cache_keeps_user_tables_and_explore_cache() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "q-device").unwrap();
    let (book, chapters) = seed_book(&host, &source, "用户数据隔离", &[("u1", "第一章")], 100);
    host.reader_mut().open(&book.id);
    host.reader_mut().set_offset(3);
    host.reader_mut().save_progress(200).unwrap();
    host.bookmarks_mut()
        .toggle(AddBookmarkCommand {
            book_id: book.id.clone(),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_id: Some(chapters[0].id.clone()),
            chapter_index: 0,
            chapter_offset: 3,
            chapter_title: chapters[0].title.clone(),
            excerpt: "摘录".into(),
            note: String::new(),
            now_ms: 210,
        })
        .unwrap();
    host.rules_mut()
        .save_replace(
            ReplaceRuleInput {
                id: None,
                name: "广告".into(),
                group_name: "默认".into(),
                pattern: "广告".into(),
                replacement: String::new(),
                is_regex: false,
                scope_title: false,
                scope_content: true,
                scope: String::new(),
                exclude_scope: String::new(),
                timeout_ms: 1_000,
                is_enabled: true,
                sort_order: 0,
            },
            220,
        )
        .unwrap();
    host.store()
        .insert_session(&ReadingSession {
            id: "session-q1".into(),
            device_id: "q-device".into(),
            book_id: Some(book.id.clone()),
            book_key: book.id.clone(),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_index: Some(0),
            start_at: 1_000,
            end_at: 2_000,
            word_count: 100,
            created_at: 2_000,
        })
        .unwrap();
    host.store()
        .put_explore_cache(&ExploreCacheEntry {
            key: "explore:categories:source-1".into(),
            value: r#"{"items":[]}"#.into(),
            expires_at: 0,
            created_at: 1_000,
            last_accessed_at: 1_000,
        })
        .unwrap();
    seed_cache_entry(
        &host,
        &cache_dir,
        "article:a1",
        "article",
        "articles/a1.txt",
        "article-body",
        2_000,
        3_000,
    );
    seed_cache_entry(
        &host,
        &cache_dir,
        "mystery:m1",
        "mystery",
        "misc/m1.txt",
        "xyz",
        2_100,
        3_100,
    );

    let books_before = host.store().list_books().unwrap();
    let progress_before = host.store().get_progress(&book.id).unwrap();
    let bookmarks_before = host.store().list_bookmarks(None).unwrap();
    let rules_before = host.store().list_rules(RuleKind::Replace).unwrap();
    let stats_before = host.store().load_stats_overview("q-device").unwrap();
    let explore_before = host
        .store()
        .get_explore_cache("explore:categories:source-1")
        .unwrap();
    let all_entries_before = host.store().list_all_cache_entries().unwrap();
    let expected_freed: u64 = all_entries_before
        .iter()
        .map(|entry| entry.byte_size.max(0) as u64)
        .sum();

    assert!(host
        .maintenance_mut()
        .clear_cache(Some(CacheKind::Other))
        .is_err());
    assert_eq!(host.store().list_all_cache_entries().unwrap().len(), 3);
    assert_eq!(all_entries_before.len(), 3);

    let result = host.maintenance_mut().clear_cache(None).unwrap();
    assert_eq!(result.cleared_entries, all_entries_before.len() as u64);
    assert_eq!(result.freed_bytes, expected_freed);
    assert!(host.store().list_all_cache_entries().unwrap().is_empty());
    assert!(!cache_dir.join("articles/a1.txt").exists());
    assert!(!cache_dir.join("misc/m1.txt").exists());

    let snapshot = host.maintenance().snapshot();
    assert_eq!(snapshot.cache_status, xy_reader_feature::CacheStatus::Empty);
    let overview = snapshot.cache_overview.unwrap();
    assert_eq!(overview.total_entries, 0);
    assert_eq!(overview.total_bytes, 0);
    assert_eq!(overview.latest_accessed_at, None);

    // 用户表与 cache_entries 全部保持不变。
    assert_eq!(host.store().list_books().unwrap(), books_before);
    assert_eq!(
        host.store().get_progress(&book.id).unwrap(),
        progress_before
    );
    assert_eq!(host.store().list_bookmarks(None).unwrap(), bookmarks_before);
    assert_eq!(
        host.store().list_rules(RuleKind::Replace).unwrap(),
        rules_before
    );
    assert_eq!(
        host.store().load_stats_overview("q-device").unwrap(),
        stats_before
    );
    assert_eq!(
        host.store()
            .get_explore_cache("explore:categories:source-1")
            .unwrap(),
        explore_before
    );
    assert!(host
        .maintenance()
        .snapshot()
        .cache_message
        .unwrap()
        .contains("未受影响"));

    // 空缓存再次全量清理成功且计数为 0。
    let empty = host.maintenance_mut().clear_cache(None).unwrap();
    assert_eq!(empty.cleared_entries, 0);
    assert_eq!(empty.freed_bytes, 0);
}

#[test]
fn clear_cache_failure_keeps_row_and_reports_readable_stage() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open_in_memory(cache_dir.clone(), source, "q-device").unwrap();

    // a-ok 先删；b-blocked 的 relative_path 指向目录，FileBlobStore::remove 返回错误。
    seed_cache_entry(
        &host,
        &cache_dir,
        "chapter:a-ok",
        "chapter",
        "chapters/a.txt",
        "ok",
        2_000,
        2_000,
    );
    fs::create_dir_all(cache_dir.join("blocked")).unwrap();
    host.store()
        .upsert_cache_entry(&CacheEntry {
            cache_key: "chapter:b-blocked".into(),
            kind: "chapter".into(),
            book_id: None,
            chapter_id: None,
            relative_path: "blocked".into(),
            content_hash: None,
            etag: None,
            byte_size: 10,
            fetched_at: 1_000,
            last_accessed_at: 1_500,
            expires_at: None,
        })
        .unwrap();
    host.maintenance_mut().refresh_cache_overview();

    let error = host
        .maintenance_mut()
        .clear_cache(Some(CacheKind::Chapter))
        .unwrap_err();
    assert!(matches!(error, ReadingError::Storage(_)));
    let message = error.to_string();
    assert!(message.contains("chapter:b-blocked"), "{message}");
    assert!(message.contains("删除缓存文件阶段"), "{message}");

    // 先删成功的 a-ok 不回滚；失败的 b-blocked 行保留且文件仍未被当成功删除。
    let remaining = host.store().list_all_cache_entries().unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].cache_key, "chapter:b-blocked");
    assert!(!cache_dir.join("chapters/a.txt").exists());
    assert!(cache_dir.join("blocked").exists());

    let snapshot = host.maintenance().snapshot();
    assert!(snapshot.cache_message.is_none());
    let cache_error = snapshot.cache_error.unwrap();
    assert!(cache_error.contains("清理章节缓存失败"), "{cache_error}");
    assert!(cache_error.contains("chapter:b-blocked"), "{cache_error}");
    let overview = snapshot.cache_overview.unwrap();
    assert_eq!(overview.total_entries, 1);
    assert_eq!(overview.total_bytes, 10);
}
