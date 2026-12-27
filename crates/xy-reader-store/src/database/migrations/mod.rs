//! 迁移脚本注册表：按版本号升序执行，脚本独立存放便于审计。

/// 当前最新 schema 版本（M5-6：仍为 v11，不新增 0012+ 迁移）。
pub const LATEST_SCHEMA_VERSION: i64 = 11;

/// 已知迁移目录（版本号 + 名称），供只读诊断比对已应用迁移。
pub fn known_migrations() -> Vec<(i64, &'static str)> {
    MIGRATIONS
        .iter()
        .map(|&(version, name, _)| (version, name))
        .collect()
}

pub(crate) const MIGRATIONS: &[(i64, &str, &str)] = &[
    (
        1,
        "0001_reader_slice_baseline",
        include_str!("0001_reader_slice_baseline.sql"),
    ),
    (
        2,
        "0002_create_app_settings",
        include_str!("0002_create_app_settings.sql"),
    ),
    (
        3,
        "0003_create_source_management",
        include_str!("0003_create_source_management.sql"),
    ),
    (
        4,
        "0004_create_book_groups",
        include_str!("0004_create_book_groups.sql"),
    ),
    (
        5,
        "0005_create_subscriptions",
        include_str!("0005_create_subscriptions.sql"),
    ),
    (
        6,
        "0006_create_reading_stats",
        include_str!("0006_create_reading_stats.sql"),
    ),
    (
        7,
        "0007_create_bookmarks",
        include_str!("0007_create_bookmarks.sql"),
    ),
    (
        8,
        "0008_create_rules",
        include_str!("0008_create_rules.sql"),
    ),
    (
        9,
        "0009_create_local_books",
        include_str!("0009_create_local_books.sql"),
    ),
    (
        10,
        "0010_create_cache_entries",
        include_str!("0010_create_cache_entries.sql"),
    ),
    (
        11,
        "0011_normalize_book_groups",
        include_str!("0011_normalize_book_groups.sql"),
    ),
];
