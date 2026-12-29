mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::ReaderStatus;
use xy_reader_app::{AddBookmarkCommand, SwitchBookSourceResult};
use xy_reader_store::{BookStore, CacheEntry, CacheStore, ChapterStore, ReadingProgressStore};

fn seed_fixture_book(host: &mut ReaderSliceHost, source: &FixtureSource) -> (String, String) {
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
    // 让书架里的书使用与发现夹具一致的 source_key / book_url，才能被换源候选过滤识别。
    let mut stored = host.store().get_book(&book.id).unwrap().unwrap();
    stored.source_key = "xingyue-fixture".into();
    stored.source_name = "星阅示例源".into();
    stored.book_url = "fixture://cangqiong".into();
    stored.toc_url = "fixture://cangqiong/toc".into();
    host.store().upsert_book(&stored).unwrap();
    (book.id, chapters[0].id.clone())
}

#[test]
fn switch_source_keeps_book_id_and_progress_and_reloads_new_catalog() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "switch-device")
            .unwrap();
    let (book_id, old_chapter_id) = seed_fixture_book(&mut host, &source);

    // 记录旧书源下的阅读进度。
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    host.reader_mut().set_offset(4);
    host.reader_mut().save_progress(2_000).unwrap();
    let old_progress = host.store().get_progress(&book_id).unwrap().unwrap();
    assert_eq!(old_progress.anchor.chapter_index, 0);
    assert_eq!(old_progress.anchor.chapter_offset, 4);
    host.bookmarks_mut()
        .toggle(AddBookmarkCommand {
            book_id: book_id.clone(),
            book_name: "苍穹剑录".into(),
            book_author: String::new(),
            chapter_id: Some(old_chapter_id.clone()),
            chapter_index: 0,
            chapter_offset: 4,
            chapter_title: "第一章 山雨欲来".into(),
            excerpt: "旧书签".into(),
            note: String::new(),
            now_ms: 2_000,
        })
        .unwrap();

    // 候选列表只包含其他书源。
    let state = host.book_switch_mut().load_candidates(&book_id);
    assert_eq!(state.candidates.len(), 1);
    assert_eq!(state.candidates[0].source_name, "星阅备用源");
    assert_eq!(state.candidates[0].chapter_count, 5);
    let detail_key = state.candidates[0].detail_key.clone();

    // 本用例验证显式“删除已下载章节”后的新源正文加载；默认保留缓存见 x_cache_phase4。
    let result = host
        .book_switch_mut()
        .switch_to_with_options(
            &detail_key,
            xy_reader_app::DEFAULT_SWITCH_OPTIONS | xy_reader_app::SWITCH_OPTION_DELETE_CACHE,
            3_000,
        )
        .unwrap();
    assert!(matches!(result, SwitchBookSourceResult { .. }));
    assert_eq!(result.book_id, book_id);
    assert_eq!(result.source_name, "星阅备用源");
    assert_eq!(result.chapter_count, 5);

    // 同一 book_id 的来源与目录已更新，旧章节被替换。
    let book = host.store().get_book(&book_id).unwrap().unwrap();
    assert_eq!(book.source_key, "xingyue-fixture-alt");
    assert_eq!(book.book_url, "fixture://cangqiong-alt");
    assert_eq!(book.source_name, "星阅备用源");
    assert_eq!(book.total_chapter_count, 5);
    let chapters = host.store().list_chapters(&book_id).unwrap();
    assert_eq!(chapters.len(), 5);
    assert!(chapters.iter().all(|chapter| chapter.id != old_chapter_id));
    assert_eq!(chapters[4].title, "第五章 新源补章");

    // 进度保留章节与偏移，并重定位到新目录的章节 ID。
    let progress = host.store().get_progress(&book_id).unwrap().unwrap();
    assert_eq!(progress.anchor.chapter_index, 0);
    assert_eq!(progress.anchor.chapter_offset, 4);
    assert_eq!(progress.chapter_title, "第一章 山雨欲来");
    assert_eq!(
        progress.anchor.chapter_id.as_deref(),
        Some(chapters[0].id.as_str())
    );

    // 书签随目录替换在同一事务内重定位到新章节 ID，而不是只剩旧序号。
    let bookmarks = host.bookmarks_mut().load_all();
    assert_eq!(bookmarks.bookmarks.len(), 1);
    let bookmark = &bookmarks.bookmarks[0];
    assert_eq!(
        bookmark.chapter_id.as_deref(),
        Some(chapters[0].id.as_str())
    );
    assert_eq!(bookmark.chapter_index, 0);
    assert_eq!(bookmark.chapter_title, "第一章 山雨欲来");
    assert_eq!(bookmark.chapter_offset, 4);

    // 新书源章节可读，且从保留的偏移继续。
    source.set_text(&chapters[0].id, "换源后的新正文内容");
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    let reader = host.reader().snapshot();
    assert_eq!(reader.chapter_title.as_deref(), Some("第一章 山雨欲来"));
    assert_eq!(reader.offset, 4);
    assert!(reader.page_text.contains("换源后的新正文"));
}

#[test]
fn invalid_switch_target_keeps_old_source_catalog_and_progress() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "switch-device")
            .unwrap();
    let (book_id, _) = seed_fixture_book(&mut host, &source);
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    host.reader_mut().set_offset(2);
    host.reader_mut().save_progress(1_000).unwrap();

    host.book_switch_mut().load_candidates(&book_id);
    // 同源目标被拒绝。
    let same = host.book_switch_mut().switch_to("fixture-cangqiong", 2_000);
    assert!(same.is_err());
    // 不存在的目标被拒绝。
    let missing = host.book_switch_mut().switch_to("missing-source", 2_000);
    assert!(missing.is_err());

    let book = host.store().get_book(&book_id).unwrap().unwrap();
    assert_eq!(book.source_key, "xingyue-fixture");
    assert_eq!(book.book_url, "fixture://cangqiong");
    let chapters = host.store().list_chapters(&book_id).unwrap();
    assert_eq!(chapters.len(), 2);
    let progress = host.store().get_progress(&book_id).unwrap().unwrap();
    assert_eq!(progress.anchor.chapter_index, 0);
    assert_eq!(progress.anchor.chapter_offset, 2);
    let snapshot = host.book_switch().snapshot();
    assert!(snapshot.error.is_some());
}

#[test]
fn switch_options_clear_cache_reset_progress_and_real_verify() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "switch-device")
            .unwrap();
    let (book_id, old_chapter_id) = seed_fixture_book(&mut host, &source);
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    host.reader_mut().set_offset(4);
    host.reader_mut().save_progress(2_000).unwrap();
    let blob = cache_dir.join("chapters").join("old.txt");
    fs::create_dir_all(blob.parent().unwrap()).unwrap();
    fs::write(&blob, "old cache").unwrap();
    host.store()
        .upsert_cache_entry(&CacheEntry {
            cache_key: format!("chapter:{}:{}", book_id, old_chapter_id),
            kind: "chapter".into(),
            book_id: Some(book_id.clone()),
            chapter_id: Some(old_chapter_id.clone()),
            relative_path: "chapters/old.txt".into(),
            content_hash: None,
            etag: None,
            byte_size: 9,
            fetched_at: 100,
            last_accessed_at: 100,
            expires_at: None,
        })
        .unwrap();

    let state = host.book_switch_mut().load_candidates(&book_id);
    let detail_key = state.candidates[0].detail_key.clone();
    let verified = host
        .book_switch()
        .prepare_verify_candidate(&detail_key)
        .run()
        .unwrap();
    assert!(verified.chapter_count > 0);
    assert!(host
        .book_switch()
        .prepare_verify_candidate("missing-source")
        .run()
        .is_err());

    // 关闭阅读进度位（bit0），仍启用分组排序/作者/删除缓存。
    let result = host
        .book_switch_mut()
        .switch_to_with_options(&detail_key, 2 | 32 | 128, 3_000)
        .unwrap();
    assert_eq!(result.book_id, book_id);
    assert!(host.store().list_all_cache_entries().unwrap().is_empty());
    assert!(!blob.exists());
    let progress = host.store().get_progress(&book_id).unwrap().unwrap();
    assert_eq!(progress.anchor.chapter_index, 0);
    assert_eq!(progress.anchor.chapter_offset, 0);
}
