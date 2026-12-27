//! `xy-doctor` 冒烟测试：环境、数据库 schema、迁移版本、缓存、书源、诊断与只读保护。

use std::sync::Arc;

use tempfile::TempDir;
use xy_doctor::{render, DoctorPaths};
use xy_reader_model::{BookSourceDraft, BookSourceType};
use xy_reader_store::{CacheEntry, CacheStore, SourceStore, SqliteReaderStore};

fn seed_fixture() -> (TempDir, DoctorPaths) {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = DoctorPaths::new(dir.path());
    let store = Arc::new(SqliteReaderStore::open(paths.db_path()).expect("open db"));
    let now = 1_700_000_000_000_i64;
    let draft = BookSourceDraft {
        source_url: "https://example.invalid/book-source".into(),
        name: "测试书源".into(),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: true,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: now,
        book_url_pattern: String::new(),
        explore_url: String::new(),
        search_url: String::new(),
        rule_search_json: None,
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: None,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: String::new(),
        variable_comment: String::new(),
        group_names: vec!["测试分组".into()],
    };
    store
        .upsert_book_source_draft(&draft, now)
        .expect("seed source");
    store
        .upsert_cache_entry(&CacheEntry {
            cache_key: "chapter:test".into(),
            kind: "chapter".into(),
            book_id: Some("book-1".into()),
            chapter_id: Some("chapter-1".into()),
            relative_path: "ab/cd/blob.bin".into(),
            content_hash: None,
            etag: None,
            byte_size: 123,
            fetched_at: now,
            last_accessed_at: now,
            expires_at: None,
        })
        .expect("seed cache");
    drop(store);
    (dir, paths)
}

#[test]
fn env_smoke_reports_environment_and_missing_db() {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = DoctorPaths::new(dir.path());
    let text = render("env", &paths).expect("env");
    assert!(text.contains("doctor_version:"));
    assert!(text.contains("db_exists: false"));
    assert!(text.contains("os:"));
    assert!(!paths.db_path().exists());
}

#[test]
fn schema_smoke_reports_v11_and_tables() {
    let (_dir, paths) = seed_fixture();
    let text = render("schema", &paths).expect("schema");
    assert!(text.contains("schema_version: 11"), "{text}");
    assert!(text.contains("latest_expected: 11"), "{text}");
    assert!(text.contains("up_to_date: true"), "{text}");
    assert!(text.contains("books"), "{text}");
    assert!(text.contains("book_sources"), "{text}");
}

#[test]
fn migrations_smoke_reports_eleven_applied() {
    let (_dir, paths) = seed_fixture();
    let text = render("migrations", &paths).expect("migrations");
    assert!(text.contains("applied_count: 11"), "{text}");
    assert!(text.contains("0001 reader_slice_baseline"), "{text}");
    assert!(text.contains("0011 normalize_book_groups"), "{text}");
    assert!(text.contains("pending: none"), "{text}");
}

#[test]
fn cache_smoke_reports_entries_and_read_only() {
    let (_dir, paths) = seed_fixture();
    let text = render("cache", &paths).expect("cache");
    assert!(text.contains("total_entries: 1"), "{text}");
    assert!(text.contains("total_bytes: 123"), "{text}");
    assert!(text.contains("章节: entries=1 bytes=123"), "{text}");
    assert!(text.contains("read_only: true"), "{text}");
}

#[test]
fn sources_smoke_reports_source_without_url() {
    let (_dir, paths) = seed_fixture();
    let text = render("sources", &paths).expect("sources");
    assert!(text.contains("total: 1"), "{text}");
    assert!(text.contains("enabled: 1"), "{text}");
    assert!(text.contains("name=测试书源"), "{text}");
    assert!(text.contains("type=text"), "{text}");
    assert!(
        !text.contains("example.invalid"),
        "不得输出书源 URL：{text}"
    );
}

#[test]
fn diagnostics_smoke_reports_snapshot_and_cache() {
    let (_dir, paths) = seed_fixture();
    let text = render("diagnostics", &paths).expect("diagnostics");
    assert!(text.contains("status: ok"), "{text}");
    assert!(text.contains("schema_version: 11"), "{text}");
    assert!(text.contains("migrations_applied: 11"), "{text}");
    assert!(text.contains("book_sources: 1"), "{text}");
    assert!(text.contains("cache_entries: 1"), "{text}");
    assert!(text.contains("read_only: true"), "{text}");
}

#[test]
fn read_only_commands_do_not_modify_database() {
    let (_dir, paths) = seed_fixture();
    let before = std::fs::read(paths.db_path()).expect("read db before");
    for command in ["schema", "migrations", "cache", "sources", "diagnostics"] {
        render(command, &paths).expect(command);
    }
    let after = std::fs::read(paths.db_path()).expect("read db after");
    assert_eq!(before, after, "只读命令不得修改业务数据库文件");
    assert!(SqliteReaderStore::open_read_only(paths.data_dir().join("missing.db")).is_err());
    assert!(!paths.data_dir().join("missing.db").exists());
}
