use std::sync::Arc;

use xy_reader_model::{Book, Chapter, ChapterContent, ChapterContentPort, Clock, ReadingError};

use super::chapter_resource_cache::{
    decode_cached_chapter, encode_cached_chapter, normalize_with_resources, StoredChapterContent,
};
use crate::reader::source::{BlobStore, CacheEntry, CacheStore, ChapterSourceAdapter};

/// 章节正文缓存的逻辑键；与目录/正文分离，清缓存不会影响书架和进度。
pub fn chapter_cache_key(chapter: &Chapter) -> String {
    chapter_cache_key_for(&chapter.book_id, &chapter.id)
}

/// 按书目/章节标识构造章节缓存键（GAP-068：不构造完整 `Chapter` 也能精确查询）。
pub fn chapter_cache_key_for(book_id: &str, chapter_id: &str) -> String {
    format!("chapter:{book_id}:{chapter_id}")
}

pub fn normalize_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// 规范化章节正文为“逐行 trim、去空行、去与标题重复的首行”，以 `\n` 连接。
/// 排版适配器使用同一套行模型，确保字符偏移口径一致。
pub fn normalize_chapter_text(title: &str, raw: &str) -> String {
    let normalized = normalize_text(raw);
    let title = title.trim();
    let mut lines = Vec::new();
    let mut first_non_empty_seen = false;
    for raw_line in normalized.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if !first_non_empty_seen {
            first_non_empty_seen = true;
            if !title.is_empty() && line == title {
                continue;
            }
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn safe_path_component(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn cache_relative_path(cache_key: &str) -> String {
    format!("chapters/{}.txt", safe_path_component(cache_key))
}

/// 章节正文服务：先读缓存（元数据 + 文件），未命中再取来源并尽力写缓存。
pub struct ChapterContentService {
    store: Arc<dyn CacheStore>,
    blobs: Arc<dyn BlobStore>,
    source: Arc<dyn ChapterSourceAdapter>,
    clock: Arc<dyn Clock>,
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
        }
    }

    fn read_cached(&self, cache_key: &str) -> Option<StoredChapterContent> {
        let entry = self.store.get_cache_entry(cache_key).ok()??;
        let raw = self.blobs.read(&entry.relative_path).ok()??;
        decode_cached_chapter(&raw)
    }

    /// 缓存写入失败不影响本次正文展示，也不会改写阅读进度。
    fn try_cache(
        &self,
        chapter: &Chapter,
        cache_key: &str,
        text: &str,
        resources: &[xy_reader_model::ChapterImageRef],
        diagnostics: &[String],
    ) {
        let relative_path = cache_relative_path(cache_key);
        let payload = encode_cached_chapter(text, resources, diagnostics);
        if self.blobs.write(&relative_path, &payload).is_err() {
            return;
        }
        let now = self.clock.now_ms();
        let entry = CacheEntry {
            cache_key: cache_key.to_string(),
            kind: "chapter".to_string(),
            book_id: Some(chapter.book_id.clone()),
            chapter_id: Some(chapter.id.clone()),
            relative_path,
            content_hash: None,
            etag: None,
            byte_size: text.len() as i64,
            fetched_at: now,
            last_accessed_at: now,
            expires_at: None,
        };
        if let Err(error) = self.store.upsert_cache_entry(&entry) {
            // 缓存是派生数据，元数据写入失败不阻断正文展示；保留可观测输出。
            eprintln!("章节缓存元数据写入失败：{error}");
        }
    }
}

impl ChapterContentPort for ChapterContentService {
    fn load_content(
        &self,
        _book: &Book,
        chapter: &Chapter,
    ) -> Result<ChapterContent, ReadingError> {
        let cache_key = chapter_cache_key(chapter);

        if let Some(cached) = self.read_cached(&cache_key) {
            return Ok(ChapterContent {
                chapter_id: chapter.id.clone(),
                title: chapter.title.clone(),
                text: cached.text,
                resources: cached.resources,
                resource_diagnostics: cached.resource_diagnostics,
                cached: true,
            });
        }

        let fetched = self
            .source
            .fetch_content(_book, chapter)
            .map_err(|error| match error {
                crate::DataError::SourceFailure(failure) => ReadingError::SourceFailed { failure },
                crate::DataError::Storage(message) => ReadingError::Storage(message),
                other => ReadingError::ContentUnavailable(other.to_string()),
            })?;
        let (text, resources, diagnostics) = normalize_with_resources(&chapter.title, fetched);
        self.try_cache(chapter, &cache_key, &text, &resources, &diagnostics);

        Ok(ChapterContent {
            chapter_id: chapter.id.clone(),
            title: chapter.title.clone(),
            text,
            resources,
            resource_diagnostics: diagnostics,
            cached: false,
        })
    }
}
