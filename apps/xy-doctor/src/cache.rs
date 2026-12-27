//! `xy-doctor cache`：只读缓存概览（数据库元数据 + 缓存目录文件统计，不创建目录、不清理）。
//! 复用 `xy-reader-store` 的 `CacheStore` 读取能力与桌面壳相同的缓存目录约定。

use std::sync::Arc;

use xy_reader_model::CacheKind;
use xy_reader_store::{CacheStore, SqliteReaderStore};

use crate::paths::{directory_usage, DoctorPaths};

fn uninitialized(paths: &DoctorPaths) -> String {
    format!(
        "cache: uninitialized\n\
         db_path: {}\n\
         db_exists: false\n\
         note: 数据库尚未创建；xy-doctor 只读，不会创建缓存目录或数据库。",
        paths.db_path().display()
    )
}

pub fn render(paths: &DoctorPaths) -> Result<String, String> {
    if !paths.db_path().is_file() {
        return Ok(uninitialized(paths));
    }
    let store: Arc<dyn CacheStore> = Arc::new(
        SqliteReaderStore::open_read_only(paths.db_path())
            .map_err(|error| format!("只读打开数据库失败：{error}"))?,
    );
    let entries = store
        .list_all_cache_entries()
        .map_err(|error| format!("读取缓存元数据失败：{error}"))?;
    let mut rows: Vec<(CacheKind, u64, u64)> = CacheKind::ALL
        .iter()
        .map(|kind| (*kind, 0u64, 0u64))
        .collect();
    for entry in &entries {
        let kind = CacheKind::from_stored(&entry.kind);
        let index = rows
            .iter()
            .position(|(candidate, _, _)| *candidate == kind)
            .unwrap_or(rows.len() - 1);
        rows[index].1 += 1;
        rows[index].2 = rows[index].2.saturating_add(entry.byte_size.max(0) as u64);
    }
    let total_bytes: u64 = rows.iter().map(|(_, _, bytes)| *bytes).sum();
    let cache_dir = paths.cache_dir();
    let (blob_files, blob_bytes) = directory_usage(&cache_dir);
    let mut lines = vec![
        format!("db_path: {}", paths.db_path().display()),
        format!("db_exists: true"),
        format!("cache_dir: {}", cache_dir.display()),
        format!("cache_dir_exists: {}", cache_dir.is_dir()),
        format!("total_entries: {}", entries.len()),
        format!("total_bytes: {total_bytes}"),
        "by_kind:".to_string(),
    ];
    for (kind, count, bytes) in rows {
        lines.push(format!("  {}: entries={count} bytes={bytes}", kind.label()));
    }
    lines.push(format!("blob_files_on_disk: {blob_files}"));
    lines.push(format!("blob_bytes_on_disk: {blob_bytes}"));
    lines.push("read_only: true（未清理、未写入任何缓存或数据库）".into());
    Ok(lines.join("\n"))
}
