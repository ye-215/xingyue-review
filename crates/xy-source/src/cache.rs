//! 章节正文缓存抽象（T13）：`xy-source` 只依赖 trait，具体持久化可由上层接 `xy-storage`。

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use xy_domain::XyError;

/// 正文缓存键：同一本书同一章节 URL 共用一条缓存。
pub fn content_cache_key(book_url: &str, chapter_url: &str) -> String {
    format!("{}\n{}", book_url.trim(), chapter_url.trim())
}

/// 正文缓存接口。实现必须线程安全（`SourceEngine` 可跨线程共享）。
pub trait ContentCache: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, XyError>;
    fn put(&self, key: &str, content: &str) -> Result<(), XyError>;
}

/// 进程内正文缓存（测试/CLI 冒烟与无数据库场景使用）。
#[derive(Default)]
pub struct MemoryContentCache {
    inner: Mutex<HashMap<String, String>>,
    hits: AtomicUsize,
    misses: AtomicUsize,
    puts: AtomicUsize,
}

impl MemoryContentCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.inner.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn remove(&self, key: &str) -> bool {
        self.inner
            .lock()
            .map(|mut g| g.remove(key).is_some())
            .unwrap_or(false)
    }

    pub fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    pub fn misses(&self) -> usize {
        self.misses.load(Ordering::SeqCst)
    }

    pub fn puts(&self) -> usize {
        self.puts.load(Ordering::SeqCst)
    }
}

impl ContentCache for MemoryContentCache {
    fn get(&self, key: &str) -> Result<Option<String>, XyError> {
        let hit = self
            .inner
            .lock()
            .map_err(|_| XyError::storage("content cache lock poisoned"))?
            .get(key)
            .cloned();
        if hit.is_some() {
            self.hits.fetch_add(1, Ordering::SeqCst);
        } else {
            self.misses.fetch_add(1, Ordering::SeqCst);
        }
        Ok(hit)
    }

    fn put(&self, key: &str, content: &str) -> Result<(), XyError> {
        self.inner
            .lock()
            .map_err(|_| XyError::storage("content cache lock poisoned"))?
            .insert(key.to_string(), content.to_string());
        self.puts.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

/// 便捷构造共享缓存引用。
pub fn shared_memory_cache() -> Arc<dyn ContentCache> {
    Arc::new(MemoryContentCache::new())
}
