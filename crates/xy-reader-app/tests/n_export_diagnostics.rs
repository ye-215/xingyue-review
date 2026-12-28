mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;

#[test]
fn diagnostics_report_exports_empty_database_with_schema_and_version() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "diag-device").unwrap();

    let report = host
        .maintenance_mut()
        .export_diagnostics(10_000, "0.1.0")
        .unwrap();
    assert!(report.file_path.contains("diagnostics"));
    assert!(report.file_path.ends_with("xingyue-diagnostic-10000.txt"));
    let written = fs::read_to_string(&report.file_path).unwrap();
    assert_eq!(written, report.content);
    assert!(written.contains("应用版本: 0.1.0"));
    assert!(written.contains("数据库 schema 版本: 11"));
    assert!(written.contains("书籍: 0"));
    assert!(written.contains("最近备份: 无"));
    assert!(written.contains("本地 TXT 书: 0"));
    assert!(written.contains("[数据量 22 表]"));
    assert!(written.contains("[平台能力矩阵摘要"));
    assert!(written.contains("[最近错误摘要]"));
    assert!(written.contains("暂无持久化错误记录"));
    let message = host.maintenance().snapshot().diagnostics_message.unwrap();
    assert!(message.contains("诊断报告已导出"));
}

#[test]
fn diagnostics_report_counts_user_data_and_recent_backup() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "diag-device")
            .unwrap();
    let (_book, _chapters) = seed_book(
        &host,
        &source,
        "诊断样本",
        &[("u1", "第一章"), ("u2", "第二章")],
        100,
    );
    let backup = host.maintenance_mut().export_backup(200, "0.1.0").unwrap();
    let report = host
        .maintenance_mut()
        .export_diagnostics(20_000, "0.1.0")
        .unwrap();
    assert!(report.content.contains("书籍: 1"));
    assert!(report.content.contains("章节: 2"));
    assert!(report
        .content
        .contains(&format!("最近备份: {}", backup.backup_id)));
    assert!(report.content.contains("schema v11"));
    // 诊断报告不得泄露正文内容。
    assert!(!report.content.contains("第一章"));
}

#[test]
fn app_version_is_injected_before_backup_and_diagnostics() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "version-device")
            .unwrap()
            .with_app_version("0.1.0");
    assert_eq!(host.app_version(), "0.1.0");
    let version = host.app_version().to_string();
    let backup = host
        .maintenance_mut()
        .export_backup(30_000, &version)
        .unwrap();
    assert_eq!(backup.manifest.app_version, "0.1.0");
    let report = host
        .maintenance_mut()
        .export_diagnostics(30_000, &version)
        .unwrap();
    assert!(report.content.contains("应用版本: 0.1.0"));
    assert!(!report.content.contains("应用版本: 0.0.1"));
}

#[test]
fn diagnostics_report_and_snapshot_include_recent_network_failures() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(dir.path().join("cache"), source, "net-diag").unwrap();
    host.maintenance_mut()
        .record_network_failure_line("12:00:01 订阅刷新 示例源 connect_timeout 1500ms".into());
    let snapshot = host.maintenance().snapshot();
    assert!(snapshot.network_failures_text.contains("最近网络失败"));
    assert!(snapshot.network_failures_text.contains("connect_timeout"));
    let report = host
        .maintenance_mut()
        .export_diagnostics(40_000, "0.1.0")
        .unwrap();
    assert!(report.content.contains("[最近网络失败摘要]"));
    assert!(report
        .content
        .contains("订阅刷新 示例源 connect_timeout 1500ms"));
}
