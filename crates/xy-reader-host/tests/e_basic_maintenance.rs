mod common;

use std::fs;
use std::sync::Arc;

use common::*;
use tempfile::tempdir;
use xy_reader_core::*;
use xy_reader_data::{BookStore, CacheStore, ReadingProgressStore};
use xy_reader_feature::{SubscriptionArticlesState, SubscriptionSourcesState};
use xy_reader_host::ReaderSliceHost;

#[test]
fn cache_clear_only_clears_chapter_cache_and_keeps_user_data() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "e2-device")
            .unwrap();
    let (book, _chapters) = seed_book(
        &host,
        &source,
        "缓存隔离",
        &[("u1", "第一章"), ("u2", "第二章")],
        100,
    );
    host.reader_mut().open(&book.id);
    host.reader_mut().set_offset(2);
    host.reader_mut().save_progress(200).unwrap();
    host.settings_mut().set_font_size(21.0).unwrap();

    assert_eq!(
        host.store()
            .list_cache_entries_by_kind("chapter")
            .unwrap()
            .len(),
        1
    );
    host.maintenance_mut().clear_chapter_cache().unwrap();
    assert!(host
        .store()
        .list_cache_entries_by_kind("chapter")
        .unwrap()
        .is_empty());

    // 清理章节缓存不得触碰书架、进度与设置。
    assert_eq!(host.store().list_books().unwrap().len(), 1);
    assert_eq!(
        host.store()
            .get_progress(&book.id)
            .unwrap()
            .unwrap()
            .anchor
            .chapter_offset,
        2
    );
    assert_eq!(host.settings().current().font_size_px, 21.0);
    assert!(host
        .maintenance()
        .snapshot()
        .cache_message
        .unwrap()
        .contains("未受影响"));
}

#[test]
fn backup_restore_roundtrip_is_idempotent_and_excludes_cache() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "e2-device")
            .unwrap();
    let (book, _chapters) = seed_book(&host, &source, "备份往返", &[("u1", "第一章")], 100);
    host.reader_mut().open(&book.id);
    host.reader_mut().set_offset(1);
    host.reader_mut().save_progress(150).unwrap();
    host.settings_mut().set_font_size(20.0).unwrap();
    let source_json = r#"[{"bookSourceName":"备份源","bookSourceUrl":"https://backup.test","ruleSearch":{"bookList":"//a"}}]"#;
    host.sources_mut().import_json(source_json, 160).unwrap();
    let draft = SubscriptionSourceDraft {
        source_url: "fixture://feed/backup.xml".into(),
        name: "备份订阅".into(),
        kind: SubscriptionKind::Article,
        group_names: vec!["资讯".into()],
    };
    host.subscription_mut().add_source(&draft, 170).unwrap();
    let sub_source_id = match host.subscription().sources_state() {
        SubscriptionSourcesState::Ready(items) => items[0].id.clone(),
        other => panic!("expected subscription sources, got {other:?}"),
    };
    host.subscription_mut()
        .refresh_source(&sub_source_id, 180)
        .unwrap();

    let backup = host
        .maintenance_mut()
        .export_backup(1_000, "0.1.0")
        .unwrap();
    assert_eq!(backup.manifest.format_version, BACKUP_FORMAT_VERSION);
    assert_eq!(backup.manifest.schema_version, 11);
    assert!(backup
        .manifest
        .datasets
        .contains(&"reader_settings".to_string()));
    assert!(!backup
        .manifest
        .datasets
        .iter()
        .any(|dataset| dataset.contains("cache")));

    // 修改用户数据：新增书、改设置、清进度，再恢复。
    seed_book(&host, &source, "待撤销", &[("u2", "新书")], 200);
    host.settings_mut().set_font_size(14.0).unwrap();
    host.reader_mut().open(&book.id);
    host.reader_mut().set_offset(5);
    host.reader_mut().save_progress(300).unwrap();
    assert_eq!(host.store().list_books().unwrap().len(), 2);

    let info = host.maintenance_mut().request_restore().unwrap().unwrap();
    assert_eq!(info.backup_id, backup.backup_id);
    assert!(host
        .maintenance()
        .snapshot()
        .backup_message
        .unwrap()
        .contains("再次点击确认恢复"));

    let outcome = host.maintenance_mut().confirm_restore().unwrap().unwrap();
    assert_eq!(outcome.dataset_count, backup.manifest.datasets.len());
    host.refresh_after_restore();
    assert_eq!(host.store().list_books().unwrap().len(), 1);
    assert_eq!(host.store().list_books().unwrap()[0].name, "备份往返");
    assert_eq!(host.settings().current().font_size_px, 20.0);
    assert_eq!(
        host.store()
            .get_progress(&book.id)
            .unwrap()
            .unwrap()
            .anchor
            .chapter_offset,
        1
    );
    assert_eq!(host.sources_mut().load().items.len(), 1);
    assert!(matches!(
        host.subscription_mut().load_articles(&sub_source_id),
        SubscriptionArticlesState::Ready { articles, .. } if articles.len() == 3
    ));
    // 备份文件本身不含缓存/正文数据集；恢复后缓存只可能属于恢复后的书。
    let backup_file = dir
        .path()
        .join("cache")
        .join("backups")
        .join(format!("{}.json", backup.backup_id));
    let raw = fs::read_to_string(backup_file).unwrap();
    assert!(!raw.contains("content_cache_entries"));
    assert!(!raw.contains("chapter:"));
    assert!(!raw.contains("\"content\":"));
    assert!(!raw.contains("\"content_key\":"));
    for entry in host.store().list_cache_entries_by_kind("chapter").unwrap() {
        assert_eq!(entry.book_id.as_deref(), Some(book.id.as_str()));
    }

    // 同一备份恢复两次结果一致（幂等）。
    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap();
    assert_eq!(host.store().list_books().unwrap().len(), 1);
    assert_eq!(host.sources_mut().load().items.len(), 1);
}

#[test]
fn backup_rejects_incompatible_version_and_keeps_data() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "e2-device")
            .unwrap();
    seed_book(&host, &source, "保留数据", &[("u1", "第一章")], 100);
    let backup = host
        .maintenance_mut()
        .export_backup(1_000, "0.1.0")
        .unwrap();

    let backup_path = dir
        .path()
        .join("cache")
        .join("backups")
        .join(format!("{}.json", backup.backup_id));
    let content = fs::read_to_string(&backup_path).unwrap();
    let incompatible = content.replace("\"format_version\": 1", "\"format_version\": 99");
    assert_ne!(content, incompatible);
    // 写入时间戳更晚的文件，使其成为最新备份。
    fs::write(
        dir.path()
            .join("cache")
            .join("backups")
            .join("backup-9000000000000.json"),
        incompatible,
    )
    .unwrap();

    host.maintenance_mut().request_restore().unwrap();
    let error = host.maintenance_mut().confirm_restore().unwrap_err();
    assert!(error.to_string().contains("不兼容"));
    assert_eq!(host.store().list_books().unwrap().len(), 1);
    assert_eq!(host.store().list_books().unwrap()[0].name, "保留数据");
}

#[test]
fn settings_and_backup_persist_across_restart_and_entries_are_honest() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("reader.db");
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());

    let backup_id = {
        let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "e2-a").unwrap();
        host.settings_mut().set_font_size(23.0).unwrap();
        seed_book(&host, &source, "跨重启备份", &[("u1", "第一章")], 100);
        let backup = host
            .maintenance_mut()
            .export_backup(2_000, "0.1.0")
            .unwrap();
        backup.backup_id
    };

    let mut host = ReaderSliceHost::open(&db_path, &cache_dir, source.clone(), "e2-b").unwrap();
    assert_eq!(host.settings().current().font_size_px, 23.0);
    let latest = host.maintenance_mut().load();
    assert!(latest.latest_backup_text.unwrap().contains(&backup_id));

    for index in [0, 2, 3, 4] {
        let notice = host.maintenance_mut().open_entry(index).unwrap();
        assert!(notice.contains("入口已保留"));
        assert!(host
            .maintenance()
            .snapshot()
            .entry_notice
            .unwrap()
            .contains("入口已保留"));
    }
    let history_notice = host.maintenance_mut().open_entry(1).unwrap();
    assert!(history_notice.contains("首页"));
    assert!(host.maintenance_mut().open_entry(99).is_none());
}

#[test]
fn latest_backup_uses_manifest_exported_at_and_skips_corrupt_files() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "e2-device")
            .unwrap();
    seed_book(&host, &source, "最新备份判定", &[("u1", "第一章")], 100);
    let backup = host
        .maintenance_mut()
        .export_backup(1_000, "0.1.0")
        .unwrap();
    let backup_dir = dir.path().join("cache").join("backups");
    let original =
        fs::read_to_string(backup_dir.join(format!("{}.json", backup.backup_id))).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&original).unwrap();
    // 文件名字典序更小（backup-0 < backup-1000），但 manifest.exported_at 更新。
    value["manifest"]["exported_at"] = serde_json::json!(5_000);
    fs::write(
        backup_dir.join("backup-0.json"),
        serde_json::to_string_pretty(&value).unwrap(),
    )
    .unwrap();
    // 字典序最大但内容损坏的文件不应阻断选出可用备份。
    fs::write(backup_dir.join("backup-9999999999999.json"), "{ not json").unwrap();

    let state = host.maintenance_mut().load();
    let text = state.latest_backup_text.unwrap();
    assert!(
        text.contains("backup-0"),
        "unexpected latest backup: {text}"
    );
    let requested = host.maintenance_mut().request_restore().unwrap().unwrap();
    assert_eq!(requested.backup_id, "backup-0");
    let outcome = host.maintenance_mut().confirm_restore().unwrap().unwrap();
    assert_eq!(outcome.backup_id, "backup-0");
    assert_eq!(host.store().list_books().unwrap().len(), 1);
}

#[test]
fn restore_rejects_unknown_or_excluded_columns_and_keeps_data() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "e2-device")
            .unwrap();
    seed_book(&host, &source, "待保护数据", &[("u1", "第一章")], 100);
    let backup = host
        .maintenance_mut()
        .export_backup(1_000, "0.1.0")
        .unwrap();
    let path = dir
        .path()
        .join("cache")
        .join("backups")
        .join(format!("{}.json", backup.backup_id));
    let original = fs::read_to_string(&path).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&original).unwrap();
    value["payload"]["books"][0]["not_a_column"] = serde_json::json!("x");
    value["payload"]["books"][0]["id) VALUES ('x'); --"] = serde_json::json!("x");
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    host.maintenance_mut().request_restore().unwrap();
    let error = host.maintenance_mut().confirm_restore().unwrap_err();
    assert!(
        error.to_string().contains("未知或禁止恢复的列"),
        "unexpected error: {error}"
    );
    let books = host.store().list_books().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].name, "待保护数据");
}

#[test]
fn restore_succeeds_with_warning_when_cache_clear_fails() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source.clone(), "e2-device").unwrap();
    let (book, _chapters) = seed_book(&host, &source, "恢复降级", &[("u1", "第一章")], 100);
    host.reader_mut().open(&book.id);
    host.reader_mut().set_offset(1);
    host.reader_mut().save_progress(150).unwrap();
    let entries = host.store().list_cache_entries_by_kind("chapter").unwrap();
    assert_eq!(entries.len(), 1);
    let blob_dir = cache_dir
        .join(&entries[0].relative_path)
        .parent()
        .unwrap()
        .to_path_buf();
    host.maintenance_mut().export_backup(200, "0.1.0").unwrap();
    host.maintenance_mut().request_restore().unwrap().unwrap();

    // 让缓存文件所在目录不可写，验证恢复本身成功但降级提示不被吞掉。
    let original = fs::metadata(&blob_dir).unwrap().permissions();
    let mut readonly = original.clone();
    readonly.set_mode(0o555);
    fs::set_permissions(&blob_dir, readonly).unwrap();

    let result = host.maintenance_mut().confirm_restore();
    let mut writable = original;
    writable.set_mode(0o755);
    fs::set_permissions(&blob_dir, writable).unwrap();

    let outcome = result.expect("恢复不应因缓存清理失败而回滚").unwrap();
    assert!(outcome.dataset_count > 0);
    let snapshot = host.maintenance().snapshot();
    assert!(
        snapshot
            .backup_message
            .as_deref()
            .unwrap_or("")
            .contains("缓存清理失败"),
        "snapshot={snapshot:?}"
    );
    assert!(snapshot
        .error
        .as_deref()
        .unwrap_or("")
        .contains("缓存清理失败"));
}
