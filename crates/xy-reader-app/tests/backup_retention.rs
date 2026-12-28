mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;

#[test]
fn backup_archive_keeps_latest_ten_files() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "e2-retention").unwrap();
    for offset in 0..12 {
        host.maintenance_mut()
            .export_backup(1_000 + offset, "0.1.0")
            .unwrap();
    }
    let backup_dir = dir.path().join("cache").join("backups");
    let mut names: Vec<String> = fs::read_dir(&backup_dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".json"))
        .collect();
    names.sort();
    assert_eq!(names.len(), 10);
    assert!(names.contains(&"backup-1011.json".to_string()), "{names:?}");
    assert!(
        !names.contains(&"backup-1000.json".to_string()),
        "{names:?}"
    );
    assert!(host
        .maintenance()
        .snapshot()
        .latest_backup_text
        .as_deref()
        .unwrap_or_default()
        .contains("backup-1011"));
}
