//! 章节正文唯一持久化服务（XY-PLAN-025 Phase 2）。
//!
//! - v3 缓存键：`chapter:v3:<source_key>:<book_id>:<logical_chapter_key>`，首版逻辑键为章节序号；
//! - 写入顺序：原子写 Blob → upsert 元数据 → 清理旧路径；元数据失败回滚新 Blob；
//! - 读取校验 `byte_size` / `content_hash`，失败自愈并回源；
//! - 支持同 `book_id` + 逻辑章节键的旧 `source_key` 只读回退（标明来源）；
//! - 配额 80% 水位 LRU 淘汰（保护当前书/当前章），并支持旧键清理与对账。

use std::sync::Arc;

use xy_reader_model::{
    Book, CacheSettings, Chapter, ChapterContent, ChapterContentPort, ChapterImageRef, Clock,
    ReadingError, SettingsRepository,
};

use super::chapter_cache::{cache_relative_path, content_hash_hex, storage_error};
pub use super::chapter_cache::{
    chapter_cache_key, chapter_cache_key_for, chapter_cache_key_v3, chapter_cache_key_v3_for,
    normalize_chapter_text, normalize_text, parse_chapter_cache_key_v3, ChapterCacheCleanupReport,
    CHAPTER_CACHE_PREFIX,
};
use super::chapter_resource_cache::{
    decode_cached_chapter, encode_cached_chapter, normalize_with_resources, StoredChapterContent,
};
use crate::reader::source::{BlobStore, CacheEntry, CacheStore, ChapterSourceAdapter};
use crate::DataError;

/// 章节正文服务：先读缓存（元数据 + 文件校验），未命中再取来源并尽力写缓存。
pub struct ChapterContentService {
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
    source: Arc<dyn ChapterSourceAdapter>,
    clock: Arc<dyn Clock>,
    settings: Option<Arc<dyn SettingsRepository>>,
}

impl ChapterContentService {
    pub fn new(
        store: Arc<dyn CacheStore>,
        blobs: Arc<dyn BlobStore>,
        source: Arc<dyn ChapterSourceAdapter>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            blobs,
            source,
            clock,
            settings: None,
        }
    }

    /// 注入设置仓储以读取 `cache.settings` 配额；未注入时使用默认 512 MiB。
    pub fn with_settings(mut self, settings: Arc<dyn SettingsRepository>) -> Self {
        self.settings = Some(settings);
        self
    }

    fn quota_bytes(&self) -> u64 {
        self.settings
            .as_ref()
            .and_then(|repo| repo.load_cache_settings().ok())
            .unwrap_or_else(CacheSettings::default)
            .quota_bytes()
    }

    fn invalidate_entry(&self, entry: &CacheEntry) {
        let _ = self.blobs.remove(&entry.relative_path);
        let _ = self.store.delete_cache_entry(&entry.cache_key);
    }

    fn read_entry_valid(&self, entry: &CacheEntry, touch: bool) -> Option<StoredChapterContent> {
        let raw = match self.blobs.read(&entry.relative_path) {
            Ok(Some(raw)) => raw,
            Ok(None) => {
                self.invalidate_entry(entry);
                return None;
            }
            Err(error) => {
                eprintln!("章节缓存读取失败，按未命中处理：{error}");
                return None;
            }
        };
        let actual_hash = content_hash_hex(raw.as_bytes());
        let size_ok = entry.byte_size.max(0) as usize == raw.len();
        let hash_ok = entry.content_hash.as_deref() == Some(actual_hash.as_str());
        let decoded = decode_cached_chapter(&raw);
        if !size_ok || !hash_ok || decoded.is_none() {
            self.invalidate_entry(entry);
            return None;
        }
        if touch {
            let _ = self
                .store
                .touch_cache_entry(&entry.cache_key, self.clock.now_ms());
        }
        decoded
    }

    fn read_cached(&self, cache_key: &str) -> Option<(StoredChapterContent, String)> {
        let entry = self.store.get_cache_entry(cache_key).ok()??;
        let (source_key, _, _) = parse_chapter_cache_key_v3(&entry.cache_key)?;
        let source_key = source_key.to_string();
        let decoded = self.read_entry_valid(&entry, true)?;
        Some((decoded, source_key))
    }

    /// 同 `book_id` + 逻辑章节键的旧 `source_key` 只读回退；不跨书。
    fn read_fallback(
        &self,
        primary_key: &str,
        chapter: &Chapter,
    ) -> Option<(StoredChapterContent, String)> {
        let logical = chapter.chapter_index.to_string();
        let mut candidates: Vec<CacheEntry> = self
            .store
            .list_cache_entries_by_book(&chapter.book_id)
            .ok()?
            .into_iter()
            .filter(|entry| {
                if entry.cache_key == primary_key || entry.kind != "chapter" {
                    return false;
                }
                matches!(
                    parse_chapter_cache_key_v3(&entry.cache_key),
                    Some((_, book_id, index)) if book_id == chapter.book_id && index == logical
                )
            })
            .collect();
        candidates.sort_by(|a, b| {
            b.last_accessed_at
                .cmp(&a.last_accessed_at)
                .then_with(|| b.fetched_at.cmp(&a.fetched_at))
        });
        for entry in candidates {
            let Some((source_key, _, _)) = parse_chapter_cache_key_v3(&entry.cache_key) else {
                continue;
            };
            let source_key = source_key.to_string();
            if let Some(decoded) = self.read_entry_valid(&entry, true) {
                return Some((decoded, source_key));
            }
        }
        None
    }

    /// 缓存写入失败不影响本次正文展示，也不会改写阅读进度。
    fn try_cache(
        &self,
        book: &Book,
        chapter: &Chapter,
        cache_key: &str,
        text: &str,
        resources: &[ChapterImageRef],
        diagnostics: &[String],
    ) {
        let payload = encode_cached_chapter(text, resources, diagnostics);
        let content_hash = content_hash_hex(payload.as_bytes());
        let relative_path = cache_relative_path(cache_key, &content_hash);
        let old_entry = self.store.get_cache_entry(cache_key).ok().flatten();
        if let Err(error) = self.blobs.write(&relative_path, &payload) {
            eprintln!("章节缓存文件写入失败：{error}");
            return;
        }
        let now = self.clock.now_ms();
        let entry = CacheEntry {
            cache_key: cache_key.to_string(),
            kind: "chapter".to_string(),
            book_id: Some(book.id.clone()),
            chapter_id: Some(chapter.id.clone()),
            relative_path: relative_path.clone(),
            content_hash: Some(content_hash),
            etag: None,
            byte_size: payload.len() as i64,
            fetched_at: now,
            last_accessed_at: now,
            expires_at: None,
        };
        if let Err(error) = self.store.upsert_cache_entry(&entry) {
            // 元数据写入失败：仅回滚新路径；同内容同路径时旧行仍指向该 Blob，不能误删。
            let shared_with_old = old_entry
                .as_ref()
                .is_some_and(|old| old.relative_path == relative_path);
            if !shared_with_old {
                let _ = self.blobs.remove(&relative_path);
            }
            eprintln!("章节缓存元数据写入失败：{error}");
            return;
        }
        if let Some(old) = old_entry {
            if old.relative_path != relative_path {
                let _ = self.blobs.remove(&old.relative_path);
            }
        }
        let _ = self.enforce_quota(Some(&book.id), Some(cache_key));
    }

    fn load(
        &self,
        book: &Book,
        chapter: &Chapter,
        force_refresh: bool,
    ) -> Result<ChapterContent, ReadingError> {
        let cache_key = chapter_cache_key_v3_for(&book.source_key, chapter);
        if !force_refresh {
            if let Some((cached, source_key)) = self.read_cached(&cache_key) {
                return Ok(ChapterContent {
                    chapter_id: chapter.id.clone(),
                    title: chapter.title.clone(),
                    text: cached.text,
                    resources: cached.resources,
                    resource_diagnostics: cached.resource_diagnostics,
                    cached: true,
                    cache_source_key: Some(source_key),
                });
            }
            if let Some((cached, source_key)) = self.read_fallback(&cache_key, chapter) {
                return Ok(ChapterContent {
                    chapter_id: chapter.id.clone(),
                    title: chapter.title.clone(),
                    text: cached.text,
                    resources: cached.resources,
                    resource_diagnostics: cached.resource_diagnostics,
                    cached: true,
                    cache_source_key: Some(source_key),
                });
            }
        }

        let fetched = self
            .source
            .fetch_content(book, chapter)
            .map_err(|error| match error {
                DataError::SourceFailure(failure) => ReadingError::SourceFailed { failure },
                DataError::Storage(message) => ReadingError::Storage(message),
                other => ReadingError::ContentUnavailable(other.to_string()),
            })?;
        let (text, resources, diagnostics) = normalize_with_resources(&chapter.title, fetched);
        self.try_cache(book, chapter, &cache_key, &text, &resources, &diagnostics);

        Ok(ChapterContent {
            chapter_id: chapter.id.clone(),
            title: chapter.title.clone(),
            text,
            resources,
            resource_diagnostics: diagnostics,
            cached: false,
            cache_source_key: None,
        })
    }

    /// 只读查询当前源或同书旧源是否已有可用缓存；不发起网络请求。
    pub fn has_cached_content(&self, book: &Book, chapter: &Chapter) -> Result<bool, ReadingError> {
        let primary = chapter_cache_key_v3_for(&book.source_key, chapter);
        if let Some(entry) = self
            .store
            .get_cache_entry(&primary)
            .map_err(storage_error)?
        {
            if self.read_entry_valid(&entry, false).is_some() {
                return Ok(true);
            }
        }
        let logical = chapter.chapter_index.to_string();
        let entries = self
            .store
            .list_cache_entries_by_book(&chapter.book_id)
            .map_err(storage_error)?;
        for entry in entries {
            if entry.cache_key == primary || entry.kind != "chapter" {
                continue;
            }
            let matches = matches!(
                parse_chapter_cache_key_v3(&entry.cache_key),
                Some((_, book_id, index)) if book_id == chapter.book_id && index == logical
            );
            if matches && self.read_entry_valid(&entry, false).is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 配额保护：当正文缓存总量超过配额 80% 时，按 LRU 淘汰 v3 章节缓存（保护当前书/当前章）。
    pub fn enforce_quota(
        &self,
        protect_book_id: Option<&str>,
        protect_key: Option<&str>,
    ) -> Result<ChapterCacheCleanupReport, ReadingError> {
        self.enforce_quota_for(self.quota_bytes(), protect_book_id, protect_key)
    }

    pub(crate) fn enforce_quota_for(
        &self,
        quota: u64,
        protect_book_id: Option<&str>,
        protect_key: Option<&str>,
    ) -> Result<ChapterCacheCleanupReport, ReadingError> {
        let target = quota.saturating_mul(80) / 100;
        let entries = self
            .store
            .list_cache_entries_by_kind("chapter")
            .map_err(storage_error)?;
        let mut total: u64 = 0;
        let mut candidates: Vec<CacheEntry> = Vec::new();
        for entry in entries {
            if !entry.cache_key.starts_with(CHAPTER_CACHE_PREFIX) {
                continue;
            }
            let bytes = entry.byte_size.max(0) as u64;
            total = total.saturating_add(bytes);
            let protected_key = protect_key == Some(entry.cache_key.as_str());
            let protected_book = protect_book_id == Some(entry.book_id.as_deref().unwrap_or(""));
            if !protected_key && !protected_book {
                candidates.push(entry);
            }
        }
        let mut report = ChapterCacheCleanupReport::default();
        if total <= target {
            return Ok(report);
        }
        candidates.sort_by(|a, b| {
            a.last_accessed_at
                .cmp(&b.last_accessed_at)
                .then_with(|| a.fetched_at.cmp(&b.fetched_at))
        });
        for entry in candidates {
            if total <= target {
                break;
            }
            let bytes = entry.byte_size.max(0) as u64;
            if self.blobs.remove(&entry.relative_path).is_err() {
                continue;
            }
            if self.store.delete_cache_entry(&entry.cache_key).is_err() {
                continue;
            }
            total = total.saturating_sub(bytes);
            report.removed_entries += 1;
            report.freed_bytes = report.freed_bytes.saturating_add(bytes);
        }
        Ok(report)
    }
}

#[path = "chapter_content_maintenance.rs"]
mod maintenance;

impl ChapterContentPort for ChapterContentService {
    fn load_content(&self, book: &Book, chapter: &Chapter) -> Result<ChapterContent, ReadingError> {
        self.load(book, chapter, false)
    }

    fn load_content_force(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<ChapterContent, ReadingError> {
        self.load(book, chapter, true)
    }

    fn is_cached(&self, book: &Book, chapter: &Chapter) -> Result<bool, ReadingError> {
        self.has_cached_content(book, chapter)
    }
}

#[cfg(test)]
#[path = "chapter_content_tests.rs"]
mod chapter_content_tests;
