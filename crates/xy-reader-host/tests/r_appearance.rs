mod common;

use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::{AppearanceSettings, Book, FontScale, ReadingTheme, ShelfDensity, ThemeMode};
use xy_reader_data::{BookStore, ReaderSettingsStore, APPEARANCE_SETTINGS_KEY};
use xy_reader_feature::{AppearanceStatus, BookshelfState};
use xy_reader_host::ReaderSliceHost;

const READER_SETTINGS_KEY: &str = "reader.settings";

#[test]
fn appearance_defaults_and_status_are_ready_at_open() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "r-device").unwrap();
    let state = host.appearance().state();
    assert_eq!(state.settings, AppearanceSettings::default());
    assert_eq!(state.status, AppearanceStatus::Ready);
    assert_eq!(state.error, None);
    // Linux 无系统主题检测 → Unknown，System 模式按浅色处理。
    assert!(!host.appearance().effective_dark());
}

#[test]
fn appearance_persists_across_restart_and_does_not_touch_reader_settings() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());

    {
        let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "r-a").unwrap();
        host.settings_mut().set_font_size(20.0).unwrap();
        host.settings_mut()
            .set_reading_theme(ReadingTheme::Dark)
            .unwrap();
        host.appearance_mut()
            .set_theme_mode(ThemeMode::Dark)
            .unwrap();
        host.appearance_mut()
            .set_font_scale(FontScale::Large)
            .unwrap();
        host.appearance_mut().set_show_covers(false).unwrap();
        host.appearance_mut()
            .set_shelf_density(ShelfDensity::Compact)
            .unwrap();
        assert!(host.appearance().effective_dark());
        let appearance_json = host
            .store()
            .get_setting(APPEARANCE_SETTINGS_KEY)
            .unwrap()
            .unwrap();
        assert!(appearance_json.contains("\"version\":1"));
        assert!(appearance_json.contains("\"theme_mode\":\"dark\""));
        assert!(host
            .store()
            .get_setting(READER_SETTINGS_KEY)
            .unwrap()
            .unwrap()
            .contains("\"font_size_px\":20.0"));
    }

    let host = ReaderSliceHost::open(&db_path, &cache_dir, source, "r-b").unwrap();
    let settings = host.appearance().settings();
    assert_eq!(settings.theme_mode, ThemeMode::Dark);
    assert_eq!(settings.font_scale, FontScale::Large);
    assert!(!settings.show_covers);
    assert_eq!(settings.shelf_density, ShelfDensity::Compact);
    assert_eq!(host.settings().current().font_size_px, 20.0);
    assert_eq!(host.settings().current().reading_theme, ReadingTheme::Dark);
    let appearance_key = host
        .store()
        .get_setting(APPEARANCE_SETTINGS_KEY)
        .unwrap()
        .unwrap();
    let reader_key = host
        .store()
        .get_setting(READER_SETTINGS_KEY)
        .unwrap()
        .unwrap();
    assert!(appearance_key.contains("dark"));
    assert!(reader_key.contains("\"font_size_px\":20.0"));
}

#[test]
fn corrupt_appearance_keeps_store_untouched_and_uses_default_with_error() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    {
        let host = ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "r-a").unwrap();
        host.store()
            .set_setting(APPEARANCE_SETTINGS_KEY, "{broken", 123)
            .unwrap();
    }
    let host = ReaderSliceHost::open(&db_path, &cache_dir, source, "r-b").unwrap();
    let state = host.appearance().state();
    assert_eq!(state.settings, AppearanceSettings::default());
    assert_eq!(state.status, AppearanceStatus::Error);
    assert!(state.error.unwrap().contains("外观设置"));
    assert_eq!(
        host.store()
            .get_setting(APPEARANCE_SETTINGS_KEY)
            .unwrap()
            .as_deref(),
        Some("{broken")
    );
}

#[test]
fn backup_restore_reloads_appearance_and_preserves_reader_settings() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open_in_memory(cache_dir, source, "r-device").unwrap();
    host.settings_mut().set_font_size(21.0).unwrap();
    host.settings_mut()
        .set_reading_theme(ReadingTheme::Paper)
        .unwrap();
    host.appearance_mut()
        .set_theme_mode(ThemeMode::Dark)
        .unwrap();
    host.appearance_mut()
        .set_font_scale(FontScale::Small)
        .unwrap();
    let backup = host
        .maintenance_mut()
        .export_backup(1_000, "0.1.0")
        .unwrap();
    assert!(backup
        .manifest
        .datasets
        .contains(&"reader_settings".to_string()));

    host.appearance_mut()
        .set_theme_mode(ThemeMode::Light)
        .unwrap();
    host.appearance_mut().set_show_covers(false).unwrap();
    host.appearance_mut()
        .set_shelf_density(ShelfDensity::Compact)
        .unwrap();
    host.settings_mut().set_font_size(15.0).unwrap();

    host.maintenance_mut().request_restore().unwrap().unwrap();
    host.maintenance_mut().confirm_restore().unwrap().unwrap();
    assert!(host.refresh_after_restore());

    let restored = host.appearance().settings();
    assert_eq!(restored.theme_mode, ThemeMode::Dark);
    assert_eq!(restored.font_scale, FontScale::Small);
    assert!(restored.show_covers);
    assert_eq!(restored.shelf_density, ShelfDensity::Comfortable);
    assert_eq!(host.settings().current().font_size_px, 21.0);
    assert_eq!(host.settings().current().reading_theme, ReadingTheme::Paper);
}

#[test]
fn book_summary_passes_cover_url_through() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host = ReaderSliceHost::open_in_memory(cache_dir, source, "r-device").unwrap();
    let mut book = Book::new(
        "封面透传",
        "作者",
        "fixture",
        "测试源",
        "book://cover",
        "toc://cover",
        100,
    );
    book.cover_url = Some("https://example.test/cover.jpg".into());
    host.store().upsert_book(&book).unwrap();
    host.bookshelf_mut().load();
    let BookshelfState::Ready(books) = host.bookshelf().state() else {
        panic!("expected ready bookshelf");
    };
    let summary = books
        .iter()
        .find(|item| item.id == book.id)
        .expect("book summary");
    assert_eq!(
        summary.cover_url.as_deref(),
        Some("https://example.test/cover.jpg")
    );
}
