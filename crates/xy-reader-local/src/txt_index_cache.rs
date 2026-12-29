//! 本地 TXT 区间索引进程内 LRU 缓存（XY-PLAN-025 §7.4）。
//!
//! 最多保留 4 本已打开的 [`TxtBook`]（UTF-8 大文件为流式区间索引，仅存章节目录；小文件/
//! 非 UTF-8 为解码文本）。键包含路径、目录规则、文件长度与修改时间；文件变化自动重开；
//! 仅驻留内存，不落盘，清缓存调用 [`TxtIndexCache::clear`]。

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use crate::error::LocalError;
use crate::txt::TxtBook;

/// 默认最多缓存的 TXT 本数。
pub const DEFAULT_TXT_INDEX_CACHE_ENTRIES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified_nanos: u128,
}

struct CacheEntry {
    key: String,
    path: PathBuf,
    book: Arc<TxtBook>,
}

/// 线程安全的 TXT 区间索引 LRU 缓存（最多 4 本）。
pub struct TxtIndexCache {
    max_entries: usize,
    entries: Mutex<VecDeque<CacheEntry>>,
}

impl Default for TxtIndexCache {
    fn default() -> Self {
        Self::new(DEFAULT_TXT_INDEX_CACHE_ENTRIES)
    }
}

impl TxtIndexCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            entries: Mutex::new(VecDeque::new()),
        }
    }

    pub fn max_entries(&self) -> usize {
        self.max_entries
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    pub fn clear(&self) {
        self.lock().clear();
    }

    /// 打开或复用缓存中的 TXT；命中时提升为最近使用，文件元数据变化或规则不同视为未命中。
    pub fn open(
        &self,
        path: &Path,
        custom_toc_rule: Option<&str>,
    ) -> Result<Arc<TxtBook>, LocalError> {
        let stamp = file_stamp(path)?;
        let key = cache_key(path, custom_toc_rule, stamp);
        {
            let mut entries = self.lock();
            if let Some(pos) = entries.iter().position(|entry| entry.key == key) {
                if let Some(entry) = entries.remove(pos) {
                    let book = entry.book.clone();
                    entries.push_front(entry);
                    return Ok(book);
                }
            }
        }
        let book = Arc::new(TxtBook::open(path, custom_toc_rule)?);
        let mut entries = self.lock();
        if let Some(pos) = entries.iter().position(|entry| entry.key == key) {
            if let Some(entry) = entries.remove(pos) {
                let existing = entry.book.clone();
                entries.push_front(entry);
                return Ok(existing);
            }
        }
        entries.push_front(CacheEntry {
            key,
            path: path.to_path_buf(),
            book: book.clone(),
        });
        while entries.len() > self.max_entries {
            entries.pop_back();
        }
        Ok(book)
    }

    /// 查询某路径/规则是否在缓存中（不改变 LRU 顺序，供诊断与测试）。
    pub fn contains(&self, path: &Path, custom_toc_rule: Option<&str>) -> bool {
        let Ok(stamp) = file_stamp(path) else {
            return false;
        };
        let key = cache_key(path, custom_toc_rule, stamp);
        self.lock().iter().any(|entry| entry.key == key)
    }

    pub fn cached_paths(&self) -> Vec<PathBuf> {
        self.lock().iter().map(|entry| entry.path.clone()).collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<CacheEntry>> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn file_stamp(path: &Path) -> Result<FileStamp, LocalError> {
    let meta = std::fs::metadata(path).map_err(|error| LocalError::Io(error.to_string()))?;
    if !meta.is_file() {
        return Err(LocalError::Io(format!("不是普通文件: {}", path.display())));
    }
    let modified_nanos = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    Ok(FileStamp {
        len: meta.len(),
        modified_nanos,
    })
}

fn cache_key(path: &Path, custom_toc_rule: Option<&str>, stamp: FileStamp) -> String {
    let normalized = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let rule = custom_toc_rule.unwrap_or("");
    format!(
        "{}\u{1f}{}\u{1f}{}\u{1f}{}",
        normalized.display(),
        rule,
        stamp.len,
        stamp.modified_nanos
    )
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{TxtIndexCache, DEFAULT_TXT_INDEX_CACHE_ENTRIES};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    fn temp_txt(content: &str) -> std::path::PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("xy-txt-cache-{}-{id}.txt", std::process::id()));
        std::fs::write(&path, content).expect("write temp txt");
        path
    }

    #[test]
    fn lru_keeps_at_most_four_books_and_evicts_oldest() {
        let cache = TxtIndexCache::new(DEFAULT_TXT_INDEX_CACHE_ENTRIES);
        let paths: Vec<_> = (0..5)
            .map(|index| temp_txt(&format!("第一章 开始\n内容 {index}\n第二章 继续\n内容")))
            .collect();
        for path in &paths {
            cache.open(path, None).expect("open");
        }
        assert_eq!(cache.len(), 4);
        assert!(!cache.contains(&paths[0], None));
        assert!(cache.contains(&paths[4], None));
        cache.open(&paths[0], None).expect("reopen");
        assert_eq!(cache.len(), 4);
        assert!(!cache.contains(&paths[1], None), "最久未用被淘汰");
        for path in &paths {
            let _ = std::fs::remove_file(path);
        }
    }

    #[test]
    fn hit_reuses_book_and_metadata_or_rule_change_reopens() {
        let cache = TxtIndexCache::default();
        let path = temp_txt("第一章 开始\n旧内容\n");
        let first = cache.open(&path, None).expect("first");
        let second = cache.open(&path, None).expect("second");
        assert!(Arc::ptr_eq(&first, &second));
        let custom = cache.open(&path, Some(r"^第.+章")).expect("rule");
        assert!(!Arc::ptr_eq(&first, &custom), "规则不同不复用");
        std::fs::write(&path, "第一章 开始\n新内容更长一些\n").expect("rewrite");
        let changed = cache.open(&path, None).expect("changed");
        assert!(!Arc::ptr_eq(&first, &changed), "文件变化重开");
        cache.clear();
        assert!(cache.is_empty());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn second_open_returns_shared_arc() {
        let cache = TxtIndexCache::default();
        let path = temp_txt("第一章 开始\n内容");
        let a = cache.open(&path, None).expect("a");
        let b = cache.open(&path, None).expect("b");
        assert!(Arc::ptr_eq(&a, &b));
        let _ = std::fs::remove_file(path);
    }

    use std::sync::Arc;
}
