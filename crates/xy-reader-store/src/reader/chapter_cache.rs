//! 章节正文缓存键、摘要与路径辅助（XY-PLAN-025 Phase 2）。

use xy_reader_model::{Chapter, ReadingError};

use crate::DataError;

pub const CHAPTER_CACHE_PREFIX: &str = "chapter:v3:";

/// 旧版缓存键（仅兼容旧测试/旧数据清理，不作为新读路径）。
pub fn chapter_cache_key(chapter: &Chapter) -> String {
    chapter_cache_key_for(&chapter.book_id, &chapter.id)
}

/// 旧版 `chapter:<book_id>:<chapter_id>` 键；新代码使用 [`chapter_cache_key_v3`]。
pub fn chapter_cache_key_for(book_id: &str, chapter_id: &str) -> String {
    format!("chapter:{book_id}:{chapter_id}")
}

/// v3 章节正文缓存键；`logical_chapter_key` 首版为 `chapter_index` 十进制字符串。
pub fn chapter_cache_key_v3(source_key: &str, book_id: &str, logical_chapter_key: &str) -> String {
    format!("{CHAPTER_CACHE_PREFIX}{source_key}:{book_id}:{logical_chapter_key}")
}

pub fn chapter_cache_key_v3_for(source_key: &str, chapter: &Chapter) -> String {
    chapter_cache_key_v3(
        source_key,
        &chapter.book_id,
        &chapter.chapter_index.to_string(),
    )
}

/// 从 v3 键提取 `(source_key, book_id, logical_chapter_key)`。
pub fn parse_chapter_cache_key_v3(key: &str) -> Option<(&str, &str, &str)> {
    let rest = key.strip_prefix(CHAPTER_CACHE_PREFIX)?;
    let (source_and_book, logical) = rest.rsplit_once(':')?;
    let (source_key, book_id) = source_and_book.rsplit_once(':')?;
    if source_key.is_empty() || book_id.is_empty() || logical.is_empty() {
        return None;
    }
    Some((source_key, book_id, logical))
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

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub(super) fn content_hash_hex(bytes: &[u8]) -> String {
    format!("{:016x}", fnv1a64(bytes))
}

pub(super) fn cache_relative_path(cache_key: &str, content_hash: &str) -> String {
    let key_hash = content_hash_hex(cache_key.as_bytes());
    let content_short = &content_hash[..content_hash.len().min(16)];
    format!("chapters/{key_hash}-{content_short}.txt")
}

pub(super) fn storage_error(error: DataError) -> ReadingError {
    match error {
        DataError::Storage(message) | DataError::Blob(message) | DataError::Source(message) => {
            ReadingError::Storage(message)
        }
        DataError::SourceFailure(failure) => ReadingError::Storage(failure.to_string()),
        DataError::Invalid(message) => ReadingError::InvalidInput(message),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChapterCacheCleanupReport {
    pub removed_entries: u64,
    pub removed_orphans: u64,
    pub freed_bytes: u64,
}
