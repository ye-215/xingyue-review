//! 源响应原文缓存端口（XY-PLAN-014 E5）：实现由 Host 复用现有 `CacheStore`/`BlobStore`，
//! 模型与 source 引擎不直接触碰 SQLite/文件系统，也不新增表或迁移。

/// 章节/列表响应原文缓存；键由调用方生成，读写失败应按“未命中/尽力写”处理。
pub trait SourceCache: Send + Sync {
    fn get(&self, cache_key: &str) -> Option<String>;
    fn put(&self, cache_key: &str, raw: &str);
}

/// 进程内缓存（测试与无缓存端口时使用）；有界、不落盘。
#[derive(Debug, Default)]
pub struct MemorySourceCache {
    entries: std::sync::Mutex<std::collections::HashMap<String, String>>,
}

impl MemorySourceCache {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn clear(&self) {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
}

impl SourceCache for MemorySourceCache {
    fn get(&self, cache_key: &str) -> Option<String> {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(cache_key)
            .cloned()
    }

    fn put(&self, cache_key: &str, raw: &str) {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(cache_key.to_string(), raw.to_string());
    }
}
