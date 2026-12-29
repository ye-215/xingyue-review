use std::sync::Arc;

use xy_reader_model::{
    CacheClearResult, CacheKind, CacheKindSummary, CacheOverview, CacheRepository, ReadingError,
};

use crate::reader::source::{BlobStore, CacheEntry, CacheStore};
use crate::DataError;

/// 内容缓存统计/清理实现：聚合 `CacheStore` 元数据与 `BlobStore` 文件。
pub struct DefaultCacheRepository {
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
}

impl DefaultCacheRepository {
    pub fn new(store: Arc<dyn CacheStore>, blobs: Arc<dyn BlobStore>) -> Self {
        Self { store, blobs }
    }
}

fn overview_error(error: DataError) -> ReadingError {
    match error {
        DataError::Storage(message) | DataError::Blob(message) | DataError::Source(message) => {
            ReadingError::Storage(format!("读取缓存概览失败：{message}"))
        }
        DataError::SourceFailure(failure) => {
            ReadingError::Storage(format!("读取缓存概览失败：{failure}"))
        }
        DataError::Invalid(message) => {
            ReadingError::InvalidInput(format!("读取缓存概览失败：{message}"))
        }
    }
}

fn clear_error(stage: &str, cache_key: &str, error: DataError) -> ReadingError {
    let reason = match error {
        DataError::Storage(message) | DataError::Blob(message) | DataError::Source(message) => {
            message
        }
        DataError::SourceFailure(failure) => failure.to_string(),
        DataError::Invalid(message) => message,
    };
    ReadingError::Storage(format!(
        "清理缓存失败（{stage}，key={cache_key}）：{reason}"
    ))
}

impl CacheRepository for DefaultCacheRepository {
    fn overview(&self) -> Result<CacheOverview, ReadingError> {
        let entries = self
            .store
            .list_all_cache_entries()
            .map_err(overview_error)?;

        let mut by_kind: Vec<CacheKindSummary> = CacheKind::ALL
            .iter()
            .map(|kind| CacheKindSummary {
                kind: *kind,
                entry_count: 0,
                byte_size: 0,
                last_accessed_at: None,
            })
            .collect();

        for entry in &entries {
            let kind = CacheKind::from_stored(&entry.kind);
            let index = CacheKind::ALL
                .iter()
                .position(|candidate| *candidate == kind)
                .unwrap_or(CacheKind::ALL.len() - 1);
            let row = &mut by_kind[index];
            row.entry_count += 1;
            row.byte_size = row.byte_size.saturating_add(entry.byte_size.max(0) as u64);
            row.last_accessed_at = Some(match row.last_accessed_at {
                Some(existing) => existing.max(entry.last_accessed_at),
                None => entry.last_accessed_at,
            });
        }

        let total_entries = entries.len() as u64;
        let total_bytes = by_kind
            .iter()
            .fold(0u64, |sum, row| sum.saturating_add(row.byte_size));
        let latest_accessed_at = by_kind.iter().filter_map(|row| row.last_accessed_at).max();

        Ok(CacheOverview {
            total_entries,
            total_bytes,
            by_kind,
            latest_accessed_at,
        })
    }

    fn clear(&self, kind: Option<CacheKind>) -> Result<CacheClearResult, ReadingError> {
        let entries = match kind {
            Some(kind) => {
                let stored = kind.as_str().ok_or_else(|| {
                    ReadingError::InvalidInput("未知缓存类型仅展示，不能单独清理".into())
                })?;
                self.store
                    .list_cache_entries_by_kind(stored)
                    .map_err(overview_error)?
            }
            None => self
                .store
                .list_all_cache_entries()
                .map_err(overview_error)?,
        };

        let mut cleared_entries = 0u64;
        let mut freed_bytes = 0u64;
        let mut failed_entries = 0u64;
        let mut first_error: Option<ReadingError> = None;
        for entry in entries {
            // OBS-042：先删 Blob（NotFound 视为成功），成功后才删 DB 行；单条失败保留该行并继续清理其余条目，
            // 汇总已清理条数与失败条数，避免 UI 误以为什么都没清。
            let result = (|| -> Result<(), ReadingError> {
                self.blobs
                    .remove(&entry.relative_path)
                    .map_err(|error| clear_error("删除缓存文件阶段", &entry.cache_key, error))?;
                self.store
                    .delete_cache_entry(&entry.cache_key)
                    .map_err(|error| clear_error("删除缓存记录阶段", &entry.cache_key, error))?;
                Ok(())
            })();
            match result {
                Ok(()) => {
                    cleared_entries += 1;
                    freed_bytes = freed_bytes.saturating_add(entry.byte_size.max(0) as u64);
                }
                Err(error) => {
                    failed_entries += 1;
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
            }
        }
        if cleared_entries == 0 && failed_entries > 0 {
            if let Some(error) = first_error {
                return Err(error);
            }
        }
        Ok(CacheClearResult {
            cleared_entries,
            freed_bytes,
            failed_entries,
        })
    }

    fn chapter_cached(&self, book_id: &str, chapter_id: &str) -> Result<bool, ReadingError> {
        // v3 键按 source_key + chapter_index 组织，不依赖 chapter_id；按行字段查询同书同章的 v3 缓存。
        self.store
            .list_cache_entries_by_book(book_id)
            .map(|entries| {
                entries.iter().any(|entry| {
                    entry.kind == "chapter"
                        && entry.chapter_id.as_deref() == Some(chapter_id)
                        && entry
                            .cache_key
                            .starts_with(crate::reader::CHAPTER_CACHE_PREFIX)
                })
            })
            .map_err(|error| ReadingError::Storage(format!("读取章节缓存状态失败：{error}")))
    }

    fn record_image_cache(
        &self,
        cache_key: &str,
        relative_path: &str,
        byte_size: u64,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        let entry = CacheEntry {
            cache_key: cache_key.to_string(),
            kind: CacheKind::Image.as_str().unwrap_or("image").to_string(),
            book_id: None,
            chapter_id: None,
            relative_path: relative_path.to_string(),
            content_hash: None,
            etag: None,
            byte_size: i64::try_from(byte_size).unwrap_or(i64::MAX),
            fetched_at: now_ms,
            last_accessed_at: now_ms,
            expires_at: None,
        };
        self.store
            .upsert_cache_entry(&entry)
            .map_err(|error| ReadingError::Storage(format!("登记图片缓存失败：{error}")))
    }

    fn clear_book(&self, book_id: &str) -> Result<u64, ReadingError> {
        let entries = self
            .store
            .list_all_cache_entries()
            .map_err(overview_error)?;
        let mut cleared = 0u64;
        for entry in entries
            .into_iter()
            .filter(|entry| entry.book_id.as_deref() == Some(book_id))
        {
            self.blobs
                .remove(&entry.relative_path)
                .map_err(|error| clear_error("删除书籍缓存文件阶段", &entry.cache_key, error))?;
            self.store
                .delete_cache_entry(&entry.cache_key)
                .map_err(|error| clear_error("删除书籍缓存记录阶段", &entry.cache_key, error))?;
            cleared += 1;
        }
        Ok(cleared)
    }

    fn chapter_cached_by_index(
        &self,
        book_id: &str,
        chapter_index: i64,
    ) -> Result<bool, ReadingError> {
        super::cache_scope::chapter_cached_by_index(self.store.as_ref(), book_id, chapter_index)
    }

    fn clear_book_source_stale(
        &self,
        book_id: &str,
        source_key: &str,
        keep_chapter_indices: &[i64],
    ) -> Result<u64, ReadingError> {
        super::cache_scope::clear_book_source_stale(
            self.store.as_ref(),
            self.blobs.as_ref(),
            book_id,
            source_key,
            keep_chapter_indices,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::reader::source::CacheEntry;

    struct FakeStore {
        entries: Mutex<Vec<CacheEntry>>,
    }

    impl CacheStore for FakeStore {
        fn get_cache_entry(&self, cache_key: &str) -> Result<Option<CacheEntry>, DataError> {
            Ok(self
                .entries
                .lock()
                .unwrap()
                .iter()
                .find(|entry| entry.cache_key == cache_key)
                .cloned())
        }

        fn upsert_cache_entry(&self, entry: &CacheEntry) -> Result<(), DataError> {
            self.entries.lock().unwrap().push(entry.clone());
            Ok(())
        }

        fn list_cache_entries_by_kind(&self, kind: &str) -> Result<Vec<CacheEntry>, DataError> {
            Ok(self
                .entries
                .lock()
                .unwrap()
                .iter()
                .filter(|entry| entry.kind == kind)
                .cloned()
                .collect())
        }

        fn list_all_cache_entries(&self) -> Result<Vec<CacheEntry>, DataError> {
            Ok(self.entries.lock().unwrap().clone())
        }

        fn delete_cache_entry(&self, cache_key: &str) -> Result<(), DataError> {
            self.entries
                .lock()
                .unwrap()
                .retain(|entry| entry.cache_key != cache_key);
            Ok(())
        }
    }

    struct FailingBlobs;

    impl BlobStore for FailingBlobs {
        fn read(&self, _relative_path: &str) -> Result<Option<String>, DataError> {
            Ok(None)
        }

        fn write(&self, _relative_path: &str, _content: &str) -> Result<(), DataError> {
            Ok(())
        }

        fn remove(&self, relative_path: &str) -> Result<(), DataError> {
            Err(DataError::Blob(format!(
                "simulated remove failure: {relative_path}"
            )))
        }
    }

    fn entry(key: &str, kind: &str, byte_size: i64, last_accessed_at: i64) -> CacheEntry {
        CacheEntry {
            cache_key: key.into(),
            kind: kind.into(),
            book_id: None,
            chapter_id: None,
            relative_path: format!("blobs/{key}.bin"),
            content_hash: None,
            etag: None,
            byte_size,
            fetched_at: 1,
            last_accessed_at,
            expires_at: None,
        }
    }

    #[test]
    fn overview_aggregates_negative_sizes_to_zero_and_unknown_to_other() {
        let store = Arc::new(FakeStore {
            entries: Mutex::new(vec![
                entry("c1", "chapter", 100, 10),
                entry("c2", "chapter", -5, 20),
                entry("a1", "article", 7, 30),
                entry("u1", "unknown-kind", 3, 40),
            ]),
        });
        let repo = DefaultCacheRepository::new(store, Arc::new(FailingBlobs));
        let overview = repo.overview().unwrap();
        assert_eq!(overview.total_entries, 4);
        assert_eq!(overview.total_bytes, 110);
        assert_eq!(overview.latest_accessed_at, Some(40));
        let chapter = &overview.by_kind[0];
        assert_eq!(chapter.kind, CacheKind::Chapter);
        assert_eq!(chapter.entry_count, 2);
        assert_eq!(chapter.byte_size, 100);
        assert_eq!(chapter.last_accessed_at, Some(20));
        let other = overview.by_kind.last().unwrap();
        assert_eq!(other.kind, CacheKind::Other);
        assert_eq!(other.entry_count, 1);
        assert_eq!(other.byte_size, 3);
    }

    #[test]
    fn chapter_cached_queries_book_and_chapter_key_and_survives_failed_clear() {
        let mut first = entry("chapter:v3:src:book-1:0", "chapter", 10, 10);
        first.book_id = Some("book-1".into());
        first.chapter_id = Some("ch-1".into());
        let mut second = entry("chapter:v3:src:book-1:1", "chapter", 10, 10);
        second.book_id = Some("book-1".into());
        second.chapter_id = Some("ch-2".into());
        let store = Arc::new(FakeStore {
            entries: Mutex::new(vec![first, second]),
        });
        let repo = DefaultCacheRepository::new(store.clone(), Arc::new(FailingBlobs));
        assert!(repo.chapter_cached("book-1", "ch-1").unwrap());
        assert!(repo.chapter_cached("book-1", "ch-2").unwrap());
        assert!(!repo.chapter_cached("book-1", "missing").unwrap());
        assert!(repo.clear(None).is_err());
        assert!(repo.chapter_cached("book-1", "ch-1").unwrap());
        assert_eq!(store.list_all_cache_entries().unwrap().len(), 2);
    }

    #[test]
    fn clear_maps_blob_failure_to_storage_and_keeps_row() {
        let store = Arc::new(FakeStore {
            entries: Mutex::new(vec![entry("c1", "chapter", 10, 10)]),
        });
        let repo = DefaultCacheRepository::new(store.clone(), Arc::new(FailingBlobs));
        let error = repo.clear(Some(CacheKind::Chapter)).unwrap_err();
        assert!(matches!(error, ReadingError::Storage(_)), "{error:?}");
        assert!(error.to_string().contains("c1"));
        assert_eq!(store.list_all_cache_entries().unwrap().len(), 1);
        assert!(matches!(
            repo.clear(Some(CacheKind::Other)).unwrap_err(),
            ReadingError::InvalidInput(_)
        ));
    }
}
