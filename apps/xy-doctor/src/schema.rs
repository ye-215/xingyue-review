//! `xy-doctor schema` / `migrations`：以只读连接检查数据库 schema 与迁移版本。
//! 数据库不存在时只报告未初始化，绝不创建库或执行迁移。

use std::sync::Arc;

use xy_reader_store::{known_migrations, SqliteReaderStore, LATEST_SCHEMA_VERSION};

use crate::paths::DoctorPaths;

fn uninitialized(paths: &DoctorPaths, command: &str) -> String {
    format!(
        "{command}: uninitialized\n\
         db_path: {}\n\
         db_exists: false\n\
         note: 数据库尚未创建；xy-doctor 只读，不会建库或迁移。",
        paths.db_path().display()
    )
}

fn migration_label(version: i64, name: &str) -> String {
    let prefix = format!("{version:04}_");
    name.strip_prefix(&prefix).unwrap_or(name).to_string()
}

fn open_ro(paths: &DoctorPaths) -> Result<Arc<SqliteReaderStore>, String> {
    SqliteReaderStore::open_read_only(paths.db_path())
        .map(Arc::new)
        .map_err(|error| format!("只读打开数据库失败：{error}"))
}

pub fn render_schema(paths: &DoctorPaths) -> Result<String, String> {
    if !paths.db_path().is_file() {
        return Ok(uninitialized(paths, "schema"));
    }
    let store = open_ro(paths)?;
    let version = store
        .schema_version()
        .map_err(|error| format!("读取 schema 版本失败：{error}"))?;
    let tables = store
        .schema_tables()
        .map_err(|error| format!("读取表清单失败：{error}"))?;
    let applied = store
        .applied_migrations()
        .map_err(|error| format!("读取迁移记录失败：{error}"))?;
    let known = known_migrations();
    let pending = known
        .iter()
        .filter(|(version, _)| {
            !applied
                .iter()
                .any(|(applied_version, _)| applied_version == version)
        })
        .count();
    let mut lines = vec![
        format!("db_path: {}", paths.db_path().display()),
        format!("db_exists: true"),
        format!("schema_version: {version}"),
        format!("latest_expected: {LATEST_SCHEMA_VERSION}"),
        format!(
            "up_to_date: {}",
            version == LATEST_SCHEMA_VERSION && pending == 0
        ),
        format!("applied_migrations: {}", applied.len()),
        format!("pending_migrations: {pending}"),
        format!("tables_count: {}", tables.len()),
    ];
    lines.push(format!("tables: {}", tables.join(", ")));
    Ok(lines.join("\n"))
}

pub fn render_migrations(paths: &DoctorPaths) -> Result<String, String> {
    if !paths.db_path().is_file() {
        return Ok(uninitialized(paths, "migrations"));
    }
    let store = open_ro(paths)?;
    let applied = store
        .applied_migrations()
        .map_err(|error| format!("读取迁移记录失败：{error}"))?;
    let known = known_migrations();
    let mut lines = vec![
        format!("db_path: {}", paths.db_path().display()),
        format!("latest_expected: {LATEST_SCHEMA_VERSION}"),
        format!("applied_count: {}", applied.len()),
        "applied:".to_string(),
    ];
    for (version, name) in &applied {
        lines.push(format!(
            "  {version:04} {}",
            migration_label(*version, name)
        ));
    }
    let pending: Vec<String> = known
        .iter()
        .filter(|(version, _)| {
            !applied
                .iter()
                .any(|(applied_version, _)| applied_version == version)
        })
        .map(|(version, name)| format!("{version:04} {name}"))
        .collect();
    if pending.is_empty() {
        lines.push("pending: none".into());
    } else {
        lines.push("pending:".into());
        for item in pending {
            lines.push(format!("  {item}"));
        }
    }
    Ok(lines.join("\n"))
}
