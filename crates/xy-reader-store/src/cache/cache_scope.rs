//! 缓存按书/书源边界查询与目录刷新清理（XY-PLAN-025 Phase 4）。

use std::collections::HashSet;

use xy_reader_model::ReadingError;

use crate::reader::parse_chapter_cache_key_v3;
use crate::reader::source::{BlobStore, CacheStore};
use crate::DataError;

fn scope_error(stage: &str, cache_key: &str, error: DataError) -> ReadingError {
    let reason = match error {
        DataError::Storage(message) | DataError::Blob(message) | DataError::Source(message) => {
            message
        }
        DataError::SourceFailure(failure) => failure.to_string(),
        DataError::Invalid(message) => message,
    };
    ReadingError::Storage(format!(
        "目录刷新清理缓存失败（{stage}，key={cache_key}）：{reason}"
    ))
}

fn read_error(error: DataError) -> ReadingError {
    ReadingError::Storage(format!("读取章节缓存状态失败：{error}"))
}

pub(super) fn chapter_cached_by_index(
    store: &dyn CacheStore,
    book_id: &str,
    chapter_index: i64,
) -> Result<bool, ReadingError> {
    let logical = chapter_index.to_string();
    let entries = store
        .list_cache_entries_by_book(book_id)
        .map_err(read_error)?;
    Ok(entries.iter().any(|entry| {
        entry.kind == "chapter"
            && matches!(
                parse_chapter_cache_key_v3(&entry.cache_key),
                Some((_, cached_book, cached_logical))
                    if cached_book == book_id && cached_logical == logical
            )
    }))
}

pub(super) fn clear_book_source_stale(
    store: &dyn CacheStore,
    blobs: &dyn BlobStore,
    book_id: &str,
    source_key: &str,
    keep_chapter_indices: &[i64],
) -> Result<u64, ReadingError> {
    let keep: HashSet<i64> = keep_chapter_indices.iter().copied().collect();
    let entries = store
        .list_cache_entries_by_book(book_id)
        .map_err(read_error)?;
    let mut cleared = 0u64;
    for entry in entries {
        if entry.kind != "chapter" {
            continue;
        }
        let Some((cached_source, cached_book, logical)) =
            parse_chapter_cache_key_v3(&entry.cache_key)
        else {
            continue;
        };
        if cached_source != source_key || cached_book != book_id {
            continue;
        }
        let keep_entry = logical
            .parse::<i64>()
            .map(|index| keep.contains(&index))
            .unwrap_or(false);
        if keep_entry {
            continue;
        }
        blobs
            .remove(&entry.relative_path)
            .map_err(|error| scope_error("删除章节缓存文件阶段", &entry.cache_key, error))?;
        store
            .delete_cache_entry(&entry.cache_key)
            .map_err(|error| scope_error("删除章节缓存记录阶段", &entry.cache_key, error))?;
        cleared += 1;
    }
    Ok(cleared)
}

#[cfg(test)]
#[path = "cache_scope_tests.rs"]
mod tests;
