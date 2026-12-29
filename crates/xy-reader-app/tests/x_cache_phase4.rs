mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::{
    BookDetailActionState, ReaderSliceHost, ReaderStatus, SearchState, SwitchBookSourceResult,
    SWITCH_OPTION_DELETE_CACHE,
};
use xy_reader_store::{BookStore, CacheEntry, CacheStore, ChapterStore};

fn seed_fixture_book(host: &mut ReaderSliceHost, source: &FixtureSource) -> (String, Vec<String>) {
    let (book, chapters) = seed_book(
        host,
        source,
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
    (book.id, chapters.into_iter().map(|c| c.id).collect())
}

fn switch_to_alt(host: &mut ReaderSliceHost, book_id: &str, options: Option<i32>) -> String {
    let state = host.book_switch_mut().load_candidates(book_id);
    let detail_key = state.candidates[0].detail_key.clone();
    let result = match options {
        Some(options) => host
            .book_switch_mut()
            .switch_to_with_options(&detail_key, options, 3_000)
            .unwrap(),
        None => host
            .book_switch_mut()
            .switch_to(&detail_key, 3_000)
            .unwrap(),
    };
    assert!(matches!(result, SwitchBookSourceResult { .. }));
    detail_key
}

fn write_cache_entry(
    host: &ReaderSliceHost,
    cache_dir: &std::path::Path,
    key: &str,
    book_id: &str,
    path: &str,
    body: &str,
) {
    let blob = cache_dir.join(path);
    fs::create_dir_all(blob.parent().unwrap()).unwrap();
    fs::write(&blob, body).unwrap();
    host.store()
        .upsert_cache_entry(&CacheEntry {
            cache_key: key.into(),
            kind: "chapter".into(),
            book_id: Some(book_id.into()),
            chapter_id: Some("old-chapter-id".into()),
            relative_path: path.into(),
            content_hash: None,
            etag: None,
            byte_size: body.len() as i64,
            fetched_at: 100,
            last_accessed_at: 100,
            expires_at: None,
        })
        .unwrap();
}

#[test]
fn switch_keeps_cache_falls_back_with_source_mark_and_manual_refresh_overwrites() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "p4-device")
            .unwrap();
    let (book_id, old_chapter_ids) = seed_fixture_book(&mut host, &source);

    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    let old_text = host.reader().content().unwrap().text.clone();
    assert!(old_text.contains("这是《苍穹剑录》第 1 章正文"));

    switch_to_alt(&mut host, &book_id, None);
    let new_chapters = host.store().list_chapters(&book_id).unwrap();
    assert!(new_chapters
        .iter()
        .all(|chapter| !old_chapter_ids.contains(&chapter.id)));

    // 新源章节优先按当前 source_key 未命中，再按同书逻辑序号只读回退旧源缓存并标明旧源。
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    let fallback = host.reader().content().unwrap().clone();
    assert!(fallback.cached);
    assert_eq!(
        fallback.cache_source_key.as_deref(),
        Some("xingyue-fixture")
    );
    assert_eq!(fallback.text, old_text);
    assert!(host.chapter_cached(&book_id, &new_chapters[0].id).unwrap());

    // 手动刷新当前章绕过缓存、覆盖当前源 v3 缓存；成功后重新打开命中新源缓存。
    source.set_text(&new_chapters[0].id, "这是新源的刷新后正文");
    assert!(host.reader_mut().retry_current());
    let refreshed = host.reader().content().unwrap();
    assert!(!refreshed.cached);
    assert!(refreshed.text.contains("这是新源的刷新后正文"));

    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    let primary = host.reader().content().unwrap();
    assert!(primary.cached);
    assert_eq!(
        primary.cache_source_key.as_deref(),
        Some("xingyue-fixture-alt")
    );
    assert!(primary.text.contains("这是新源的刷新后正文"));
}

#[test]
fn switch_with_delete_cache_option_clears_v3_cache_and_blobs() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "p4-device").unwrap();
    let (book_id, _) = seed_fixture_book(&mut host, &source);
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    assert!(!host.store().list_all_cache_entries().unwrap().is_empty());
    switch_to_alt(&mut host, &book_id, Some(SWITCH_OPTION_DELETE_CACHE));
    assert!(host.store().list_all_cache_entries().unwrap().is_empty());
    let new_chapters = host.store().list_chapters(&book_id).unwrap();
    source.set_text(&new_chapters[0].id, "清理缓存后的新源正文");
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    let fetched = host.reader().content().unwrap();
    assert!(!fetched.cached);
    assert!(fetched.cache_source_key.is_none());
    assert!(fetched.text.contains("清理缓存后的新源正文"));
}

#[test]
fn catalog_refresh_clears_only_stale_current_source_cache() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "p4-device").unwrap();
    let (book_id, _) = seed_fixture_book(&mut host, &source);
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);

    write_cache_entry(
        &host,
        &cache_dir,
        &format!("chapter:v3:xingyue-fixture:{book_id}:9"),
        &book_id,
        "chapters/stale9.txt",
        "stale",
    );
    write_cache_entry(
        &host,
        &cache_dir,
        &format!("chapter:v3:other-source:{book_id}:0"),
        &book_id,
        "chapters/other0.txt",
        "other",
    );
    let stale_blob = cache_dir.join("chapters/stale9.txt");
    let other_blob = cache_dir.join("chapters/other0.txt");
    assert!(stale_blob.exists() && other_blob.exists());

    let updated = match host.detail_mut().update_catalog(&book_id, 4_000) {
        BookDetailActionState::Updated(updated) => updated,
        other => panic!("expected updated catalog, got {other:?}"),
    };
    assert_eq!(updated.chapter_count, 4);
    let entries = host.store().list_all_cache_entries().unwrap();
    let keys: Vec<&str> = entries
        .iter()
        .map(|entry| entry.cache_key.as_str())
        .collect();
    assert!(!keys.iter().any(|key| key.ends_with(":9")));
    assert!(keys
        .iter()
        .any(|key| key.contains(&format!(":other-source:{book_id}:0"))));
    assert!(keys
        .iter()
        .any(|key| key.contains(&format!(":xingyue-fixture:{book_id}:0"))));
    assert!(!stale_blob.exists());
    assert!(other_blob.exists());
}

#[test]
fn delete_book_removes_v3_cache_but_keeps_image_cache_metadata() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "p4-device").unwrap();
    let (book_id, _) = seed_fixture_book(&mut host, &source);
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    host.record_image_cache("image:cover", "covers/cover.png", 12)
        .unwrap();
    assert!(host.bookshelf_mut().delete_book(&book_id).unwrap());
    let entries = host.store().list_all_cache_entries().unwrap();
    assert!(entries.iter().all(|entry| entry.kind != "chapter"));
    assert!(entries.iter().any(|entry| entry.cache_key == "image:cover"));
}

#[test]
fn same_name_books_from_different_sources_coexist_on_shelf() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "p4-device")
            .unwrap();
    let results = match host.search_mut().search("苍穹") {
        SearchState::Ready(results) => results,
        other => panic!("expected search results, got {other:?}"),
    };
    let targets: Vec<_> = results
        .iter()
        .filter(|item| item.name == "苍穹剑录")
        .cloned()
        .collect();
    assert_eq!(targets.len(), 2);
    let mut ids = Vec::new();
    for target in targets {
        assert!(matches!(
            host.detail_mut().load(&target.detail_key),
            xy_reader_app::BookDetailState::Ready(_)
        ));
        let added = match host.detail_mut().add_to_shelf(1_000) {
            BookDetailActionState::Added(added) => added,
            other => panic!("expected added, got {other:?}"),
        };
        ids.push(added.book_id.clone());
    }
    assert_ne!(ids[0], ids[1]);
    assert_eq!(host.store().list_books().unwrap().len(), 2);
}
