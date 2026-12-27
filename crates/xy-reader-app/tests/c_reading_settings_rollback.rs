mod support;

use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::{ReaderSettings, ReaderSliceHost, ReaderStatus};
use xy_reader_store::ReaderSettingsStore;

#[test]
fn failed_reflow_rolls_back_settings_current_database_and_reader_layout() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let options = xy_reader_text::LayoutOptions::default().with_viewport(420.0, 760.0);
    let long_text = (0..80)
        .map(|index| format!("第 {index} 段，这是用于验证设置失败回滚的正文内容。"))
        .collect::<Vec<_>>()
        .join("\n");

    let (book_id, baseline_font, pages_before, page_before, offset_before) = {
        let mut host = ReaderSliceHost::open_with_layout_options(
            &db_path,
            &cache_dir,
            source.clone(),
            "rollback-device",
            options.clone(),
        )
        .unwrap();
        let (book, chapters) = seed_book(&host, &source, "回滚测试", &[("u1", "第一章")], 100);
        source.set_text(&chapters[0].id, &long_text);
        assert_eq!(host.reader_mut().open(&book.id), ReaderStatus::Ready);
        assert!(host.reader_mut().next_page());
        let baseline_font = host.settings().current().font_size_px;
        let pages_before = host.reader().page_count();
        let page_before = host.reader().page();
        let offset_before = host.reader().offset();
        assert!(page_before > 0);

        // 真实重排失败触发：把视口压到 1x1，使下一次按新设置重排因内容区无效而失败；
        // 该步自身保持旧布局，随后验证「设置保存成功但重排失败」的完整回滚链路。
        assert!(!host.update_reader_viewport(0.0, 0.0));

        let saved = host.settings_mut().increase_font_size().unwrap();
        assert_eq!(saved.font_size_px, baseline_font + 1.0);
        let raw_before: ReaderSettings = serde_json::from_str(
            &host
                .store()
                .get_setting("reader.settings")
                .unwrap()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(raw_before.font_size_px, baseline_font + 1.0);

        assert!(!host.sync_reader_settings());
        assert_eq!(host.settings().current().font_size_px, baseline_font);
        assert_eq!(host.reader().settings().font_size_px, baseline_font);
        assert_eq!(host.reader().page_count(), pages_before);
        assert_eq!(host.reader().page(), page_before);
        assert_eq!(host.reader().offset(), offset_before);
        assert!(host.reader().last_error().is_some());
        assert!(host.settings().last_error().is_none());
        let raw_after: ReaderSettings = serde_json::from_str(
            &host
                .store()
                .get_setting("reader.settings")
                .unwrap()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(raw_after.font_size_px, baseline_font);

        assert_eq!(
            host.reader_mut().save_progress(500).unwrap(),
            xy_reader_app::SaveProgressOutcome::Saved
        );
        (
            book.id,
            baseline_font,
            pages_before,
            page_before,
            offset_before,
        )
    };

    // 重启后仍加载旧设置，说明失败回滚已写回持久化权威数据而非只改内存。
    let mut host = ReaderSliceHost::open_with_layout_options(
        &db_path,
        &cache_dir,
        source.clone(),
        "rollback-device-restart",
        options,
    )
    .unwrap();
    assert_eq!(host.settings().current().font_size_px, baseline_font);
    let raw_restart: ReaderSettings = serde_json::from_str(
        &host
            .store()
            .get_setting("reader.settings")
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(raw_restart.font_size_px, baseline_font);
    assert_eq!(host.reader_mut().open(&book_id), ReaderStatus::Ready);
    assert_eq!(host.reader().page_count(), pages_before);
    assert_eq!(host.reader().page(), page_before);
    assert_eq!(host.reader().offset(), offset_before);

    // 恢复可用视口后，同一设置修改可正常成功并持久化，成功路径不回归。
    assert!(host.update_reader_viewport(420.0, 760.0));
    let next = host.settings_mut().increase_font_size().unwrap();
    assert_eq!(next.font_size_px, baseline_font + 1.0);
    assert!(host.sync_reader_settings());
    assert_eq!(host.settings().current().font_size_px, baseline_font + 1.0);
    assert_eq!(host.reader().settings().font_size_px, baseline_font + 1.0);
    assert!(host.reader().last_error().is_none());
    assert!(host.reader().page_count() > 0);
    let raw_success: ReaderSettings = serde_json::from_str(
        &host
            .store()
            .get_setting("reader.settings")
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(raw_success.font_size_px, baseline_font + 1.0);
}
