mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::*;
use xy_reader_store::{
    BookStore, CacheStore, ChapterStore, ReaderSettingsStore, ReadingProgressStore,
};

#[test]
fn bookshelf_and_first_open_work() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    assert_eq!(*host.bookshelf_mut().load(), BookshelfState::Empty);

    let (book, chapters) = seed_book(
        &host,
        &source,
        "续读测试",
        &[("u1", "第一章 开端"), ("u2", "第二章 继续")],
        100,
    );
    assert!(matches!(host.bookshelf_mut().load(), BookshelfState::Ready(v) if v.len() == 1));

    let status = host.reader_mut().open(&book.id);
    assert_eq!(status, ReaderStatus::Ready);
    assert_eq!(host.reader().chapter().unwrap().id, chapters[0].id);
    assert_eq!(host.reader().offset(), 0);
    assert_eq!(host.reader().content().unwrap().cached, false);
    assert!(host.reader().content().unwrap().text.contains("第 1 章"));

    // 同一次运行内再次打开，正文应命中缓存且仍从第一页/第一章开始。
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().content().unwrap().cached, true);
    assert_eq!(host.reader().offset(), 0);
}

#[test]
fn save_and_resume_across_restart() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());

    let (book, chapters) = {
        let mut host =
            ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "device-a").unwrap();
        let (book, chapters) = seed_book(
            &host,
            &source,
            "重启续读",
            &[("u1", "第一章"), ("u2", "第二章")],
            100,
        );
        assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
        host.reader_mut().set_offset(3);
        assert_eq!(
            host.reader_mut().save_progress(1_000).unwrap(),
            SaveProgressOutcome::Saved
        );
        assert_eq!(host.store().schema_version().unwrap(), 11);
        (book, chapters)
    };

    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "device-b").unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().chapter().unwrap().id, chapters[0].id);
    assert_eq!(host.reader().offset(), 3);
    assert_eq!(host.reader().content().unwrap().cached, true);
    assert_eq!(host.store().schema_version().unwrap(), 11);
}

#[test]
fn reordered_catalog_resumes_by_chapter_url() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, _chapters) = seed_book(
        &host,
        &source,
        "目录重排",
        &[("u1", "第一章"), ("u2", "第二章")],
        100,
    );
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert!(host.reader_mut().next_chapter());
    assert_eq!(host.reader().chapter().unwrap().url, "u2");
    host.reader_mut().set_offset(4);
    assert_eq!(
        host.reader_mut().save_progress(2_000).unwrap(),
        SaveProgressOutcome::Saved
    );

    // 模拟新目录：章节 id 全变、顺序改变，但旧章节 url 仍可对应。
    let intro = Chapter::new(book.id.clone(), 0, "intro", "新增楔子");
    let new_u1 = Chapter::new(book.id.clone(), 1, "u1", "第一章（新）");
    let new_u2 = Chapter::new(book.id.clone(), 2, "u2", "第二章（新）");
    source.set_text(&intro.id, "楔子正文");
    source.set_text(&new_u1.id, "第一章新正文");
    source.set_text(&new_u2.id, "第二章新正文，偏移四应落在这里。");
    host.store()
        .replace_chapters(&book.id, &[intro, new_u1.clone(), new_u2.clone()])
        .unwrap();

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().chapter().unwrap().id, new_u2.id);
    assert_eq!(host.reader().chapter().unwrap().chapter_index, 2);
    assert_eq!(host.reader().offset(), 4);
    assert_eq!(host.reader().content().unwrap().cached, false);
}

#[test]
fn clear_cache_keeps_progress_and_reloads_content() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, chapters) = seed_book(&host, &source, "清缓存", &[("u1", "第一章")], 100);
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(2);
    host.reader_mut().save_progress(3_000).unwrap();
    let fetches_before = source.fetches();

    host.reader_mut().clear_chapter_cache().unwrap();

    let entries = host.store().list_cache_entries_by_kind("chapter").unwrap();
    assert!(entries.is_empty());
    let progress = host.store().get_progress(&book.id).unwrap().unwrap();
    assert_eq!(progress.anchor.chapter_offset, 2);
    assert_eq!(
        progress.anchor.chapter_id.as_deref(),
        Some(chapters[0].id.as_str())
    );

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().offset(), 2);
    assert_eq!(host.reader().content().unwrap().cached, false);
    assert!(source.fetches() > fetches_before);
}

#[test]
fn local_reflow_and_in_book_jump_use_split_boundaries() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, _chapters) = seed_book(
        &host,
        &source,
        "本地重排",
        &[("u1", "第一章"), ("u2", "第二章")],
        100,
    );
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(2);
    host.reader_mut().clear_chapter_cache().unwrap();
    let fetches_before = source.fetches();

    // 清缓存后改设置/视口只重排内存正文，不重新触网。
    assert!(host.sync_reader_settings());
    assert_eq!(source.fetches(), fetches_before);
    assert_eq!(host.reader().offset(), 2);
    assert!(host.reader().page_count() > 0);

    // 同书跳转：提交前保留旧章，交由后台任务完成后一次性替换。
    let task = host
        .reader_mut()
        .begin_jump_in_book(1, 3)
        .expect("目标章应存在");
    assert_eq!(host.reader().chapter().unwrap().url, "u1");
    let outcome = task.run();
    assert!(host.reader_mut().finish_chapter_load(outcome));
    assert_eq!(host.reader().chapter().unwrap().url, "u2");
    assert_eq!(host.reader().offset(), 3);
}

#[test]
fn stale_progress_is_ignored() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, _) = seed_book(&host, &source, "旧进度保护", &[("u1", "第一章")], 100);
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(5);
    assert_eq!(
        host.reader_mut().save_progress(2_000).unwrap(),
        SaveProgressOutcome::Saved
    );

    host.reader_mut().set_offset(1);
    assert_eq!(
        host.reader_mut().save_progress(1_000).unwrap(),
        SaveProgressOutcome::IgnoredStale
    );
    assert_eq!(
        host.reader().last_save(),
        Some(SaveProgressOutcome::IgnoredStale)
    );

    let persisted = host.store().get_progress(&book.id).unwrap().unwrap();
    assert_eq!(persisted.updated_at, 2_000);
    assert_eq!(persisted.anchor.chapter_offset, 5);
}

#[test]
fn chapter_load_failure_keeps_old_chapter_and_progress() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, chapters) = seed_book(
        &host,
        &source,
        "失败保护",
        &[("u1", "第一章"), ("u2", "第二章")],
        100,
    );
    source.fail(&chapters[1].id);

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().set_offset(4);
    assert_eq!(
        host.reader_mut().save_progress(4_000).unwrap(),
        SaveProgressOutcome::Saved
    );

    assert!(!host.reader_mut().next_chapter());
    assert_eq!(host.reader().chapter().unwrap().id, chapters[0].id);
    assert_eq!(host.reader().offset(), 4);
    assert!(host.reader().last_error().is_some());

    let persisted = host.store().get_progress(&book.id).unwrap().unwrap();
    assert_eq!(
        persisted.anchor.chapter_id.as_deref(),
        Some(chapters[0].id.as_str())
    );
    assert_eq!(persisted.anchor.chapter_offset, 4);
    assert_eq!(persisted.updated_at, 4_000);
}

#[test]
fn initial_load_failure_does_not_write_progress() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, chapters) = seed_book(&host, &source, "首开失败", &[("u1", "第一章")], 100);
    source.fail(&chapters[0].id);

    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Error);
    assert!(host.reader().last_error().is_some());
    assert!(host.store().get_progress(&book.id).unwrap().is_none());
    assert!(matches!(
        host.reader_mut().save_progress(5_000),
        Err(ReadingError::ContentUnavailable(_))
    ));
}

#[test]
fn empty_catalog_is_empty_state_without_progress() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, _) = seed_book(&host, &source, "空目录", &[], 100);
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Empty);
    assert!(host.store().get_progress(&book.id).unwrap().is_none());
    assert!(matches!(
        host.reader_mut().save_progress(6_000),
        Err(ReadingError::EmptyBook(_))
    ));
}

#[test]
fn deleting_book_cascades_without_cache_side_effects_errors() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "test-device")
            .unwrap();

    let (book, _) = seed_book(&host, &source, "删书级联", &[("u1", "第一章")], 100);
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    host.reader_mut().save_progress(7_000).unwrap();

    assert!(host.store().delete_book(&book.id).unwrap());
    assert!(host.store().get_book(&book.id).unwrap().is_none());
    assert!(host.store().list_chapters(&book.id).unwrap().is_empty());
    assert!(host.store().get_progress(&book.id).unwrap().is_none());
    assert_eq!(new_entity_id().len() > 10, true);
}

#[test]
fn page_navigation_maps_to_offset_and_resumes_after_restart() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader-pages.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());

    let long_text = (0..80)
        .map(|index| format!("第 {index} 段，这是用于验证分页、字符偏移与重启恢复的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");

    let (book, chapters, saved_page, saved_offset) = {
        let options = xy_reader_store::LayoutOptions::default().with_viewport(420.0, 760.0);
        let mut host = ReaderSliceHost::open_with_layout_options(
            &db_path,
            &cache_dir,
            source.clone(),
            "device-a",
            options.clone(),
        )
        .unwrap();
        let (book, chapters) = seed_book(&host, &source, "分页续读", &[("u1", "第一章")], 100);
        source.set_text(&chapters[0].id, &long_text);
        assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
        assert!(host.reader().page_count() > 1);
        assert_eq!(host.reader().page(), 0);
        assert_eq!(host.reader().offset(), 0);

        let first_page = host.reader().snapshot();
        assert!(!first_page.page_text.is_empty());
        assert!(first_page.can_next_page);
        assert!(!first_page.can_previous_page);

        assert!(host.reader_mut().next_page());
        assert_eq!(host.reader().page(), 1);
        let second_page = host.reader().snapshot();
        assert_ne!(second_page.page_text, first_page.page_text);
        assert!(second_page.can_previous_page);
        let second_start = host
            .reader()
            .layout()
            .unwrap()
            .page_span(1)
            .unwrap()
            .start_offset;
        assert_eq!(host.reader().offset(), second_start);
        assert!(host.reader_mut().previous_page());
        assert_eq!(host.reader().page(), 0);
        assert_eq!(host.reader().offset(), 0);

        assert!(host.reader_mut().next_page());
        assert!(host.reader_mut().next_page());
        let saved_page = host.reader().page();
        let saved_offset = host.reader().offset();
        assert_eq!(
            host.reader_mut().save_progress(2_000).unwrap(),
            SaveProgressOutcome::Saved
        );
        assert_eq!(saved_page, 2);
        (book, chapters, saved_page, saved_offset)
    };

    let options = xy_reader_store::LayoutOptions::default().with_viewport(420.0, 760.0);
    let mut host = ReaderSliceHost::open_with_layout_options(
        &db_path,
        &cache_dir,
        source.clone(),
        "device-b",
        options,
    )
    .unwrap();
    assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
    assert_eq!(host.reader().chapter().unwrap().id, chapters[0].id);
    assert_eq!(host.reader().page(), saved_page);
    assert_eq!(host.reader().offset(), saved_offset);
    assert!(!host.reader().snapshot().page_text.is_empty());

    // 翻到最后一页后继续下一页应保持原位；上一页可正常回退。
    while host.reader_mut().next_page() {}
    let last_page = host.reader().page();
    assert_eq!(last_page, host.reader().page_count() - 1);
    let last_offset = host.reader().offset();
    assert!(!host.reader_mut().next_page());
    assert_eq!(host.reader().offset(), last_offset);
    assert!(host.reader_mut().previous_page());
    assert_eq!(host.reader().page(), last_page - 1);
}

#[test]
fn reading_settings_apply_immediately_and_persist_across_restart() {
    use xy_reader_app::{PageTurnMode, ReadingTheme, ScriptMode, FONT_FAMILY_SOURCE_HAN_SERIF_CN};

    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let options = xy_reader_store::LayoutOptions::default().with_viewport(420.0, 760.0);
    let long_text = (0..80)
        .map(|index| format!("第 {index} 段，这是用于验证阅读设置即时生效的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");

    let (book_id, base_pages, changed_pages, changed_offset) = {
        let mut host = ReaderSliceHost::open_with_layout_options(
            &db_path,
            &cache_dir,
            source.clone(),
            "settings-device",
            options.clone(),
        )
        .unwrap();
        let (book, chapters) = seed_book(&host, &source, "设置测试", &[("u1", "第一章")], 100);
        source.set_text(&chapters[0].id, &long_text);
        assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
        let base_pages = host.reader().page_count();
        host.reader_mut().set_offset(120);
        let offset_before = host.reader().offset();

        host.settings_mut().increase_font_size().unwrap();
        host.settings_mut().toggle_font_family().unwrap();
        host.settings_mut().set_line_height(2.0).unwrap();
        host.settings_mut().set_paragraph_spacing_em(1.2).unwrap();
        host.settings_mut().set_first_line_indent_em(0.0).unwrap();
        host.settings_mut().set_letter_spacing_em(0.15).unwrap();
        host.settings_mut().step_letter_spacing().unwrap();
        host.settings_mut()
            .set_script_mode(ScriptMode::Traditional)
            .unwrap();
        host.settings_mut().set_script_convert(true).unwrap();
        host.settings_mut()
            .set_page_turn_mode(PageTurnMode::Slide)
            .unwrap();
        host.settings_mut()
            .set_reading_theme(ReadingTheme::Dark)
            .unwrap();
        assert!(host.sync_reader_settings());

        let current = host.settings().current();
        assert_eq!(current.font_size_px, 18.0);
        assert_eq!(current.font_family, FONT_FAMILY_SOURCE_HAN_SERIF_CN);
        assert_eq!(current.line_height, 2.0);
        assert_eq!(current.letter_spacing_em, 0.25);
        assert_eq!(current.script_mode, ScriptMode::Traditional);
        assert!(current.script_convert);
        assert_eq!(current.reading_theme, ReadingTheme::Dark);
        assert_eq!(current.page_turn_mode, PageTurnMode::Slide);
        assert_eq!(host.reader().offset(), offset_before);
        let changed_pages = host.reader().page_count();
        assert!(changed_pages > base_pages);
        assert_eq!(host.reader().settings().font_size_px, 18.0);
        assert_eq!(
            host.reader_mut().save_progress(500).unwrap(),
            SaveProgressOutcome::Saved
        );

        // 数据库内确实写入命名空间配置。
        assert!(host
            .store()
            .get_setting("reader.settings")
            .unwrap()
            .is_some());
        (book.id, base_pages, changed_pages, offset_before)
    };
    assert!(changed_pages > base_pages);

    let mut host = ReaderSliceHost::open_with_layout_options(
        &db_path,
        &cache_dir,
        source.clone(),
        "settings-device",
        options,
    )
    .unwrap();
    let current = host.settings().current().clone();
    assert_eq!(current.font_size_px, 18.0);
    assert_eq!(current.font_family, FONT_FAMILY_SOURCE_HAN_SERIF_CN);
    assert_eq!(current.line_height, 2.0);
    assert_eq!(current.paragraph_spacing_em, 1.2);
    assert_eq!(current.first_line_indent_em, 0.0);
    assert_eq!(current.letter_spacing_em, 0.25);
    assert_eq!(current.script_mode, ScriptMode::Traditional);
    assert!(current.script_convert);
    assert_eq!(current.reading_theme, ReadingTheme::Dark);
    assert_eq!(current.page_turn_mode, PageTurnMode::Slide);
    assert_eq!(host.reader().settings().font_size_px, 18.0);

    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    assert_eq!(host.reader().page_count(), changed_pages);
    // 续读恢复仍按字符偏移，不因设置重排丢失原位置。
    assert_eq!(host.reader().offset(), changed_offset);
}
