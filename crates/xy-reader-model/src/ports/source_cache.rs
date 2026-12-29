//! 源响应原文缓存端口（XY-PLAN-014 E5）：实现由 Host 复用现有 `CacheStore`/`BlobStore`，
//! 模型与 source 引擎不直接触碰 SQLite/文件系统，也不新增表或迁移。

/// 章节/列表响应原文缓存；键由调用方生成，读写失败应按“未命中/尽力写”处理。
pub trait SourceCache: Send + Sync {
    fn get(&self, cache_key: &str) -> Option<String>;
    fn put(&self, cache_key: &str, raw: &str);
}

/// 进程内缓存（测试与无缓存端口时使用）；有界、不落盘。
/// 默认上限 16 MiB / 64 条（`XY-PLAN-025 §4.2`），按访问顺序淘汰最旧条目。
#[derive(Debug)]
pub struct MemorySourceCache {
    state: std::sync::Mutex<MemoryCacheState>,
    max_bytes: usize,
    max_entries: usize,
}

#[derive(Debug, Default)]
struct MemoryCacheState {
    map: std::collections::HashMap<String, String>,
    order: std::collections::VecDeque<String>,
    bytes: usize,
}

impl Default for MemorySourceCache {
    fn default() -> Self {
        Self::new()
    }
}

impl MemorySourceCache {
    pub const DEFAULT_MAX_BYTES: usize = 16 * 1024 * 1024;
    pub const DEFAULT_MAX_ENTRIES: usize = 64;

    pub fn new() -> Self {
        Self::with_limits(Self::DEFAULT_MAX_BYTES, Self::DEFAULT_MAX_ENTRIES)
    }

    pub fn with_limits(max_bytes: usize, max_entries: usize) -> Self {
        Self {
            state: std::sync::Mutex::new(MemoryCacheState::default()),
            max_bytes,
            max_entries: max_entries.max(1),
        }
    }

    pub fn len(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .map
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn bytes(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).bytes
    }

    pub fn clear(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.map.clear();
        state.order.clear();
        state.bytes = 0;
    }

    fn touch(order: &mut std::collections::VecDeque<String>, key: &str) {
        if let Some(pos) = order.iter().position(|item| item == key) {
            order.remove(pos);
        }
        order.push_back(key.to_string());
    }

    fn evict(&self, state: &mut MemoryCacheState) {
        while state.map.len() > self.max_entries || state.bytes > self.max_bytes {
            let Some(oldest) = state.order.pop_front() else {
                break;
            };
            if let Some(value) = state.map.remove(&oldest) {
                state.bytes = state.bytes.saturating_sub(value.len());
            }
        }
    }
}

impl SourceCache for MemorySourceCache {
    fn get(&self, cache_key: &str) -> Option<String> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let value = state.map.get(cache_key).cloned()?;
        Self::touch(&mut state.order, cache_key);
        Some(value)
    }

    fn put(&self, cache_key: &str, raw: &str) {
        if raw.trim().is_empty() {
            return;
        }
        let bytes = raw.len();
        if bytes > self.max_bytes {
            return;
        }
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = state.map.remove(cache_key) {
            state.bytes = state.bytes.saturating_sub(old.len());
            if let Some(pos) = state.order.iter().position(|item| item == cache_key) {
                state.order.remove(pos);
            }
        }
        state.bytes = state.bytes.saturating_add(bytes);
        state.map.insert(cache_key.to_string(), raw.to_string());
        state.order.push_back(cache_key.to_string());
        self.evict(&mut state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_by_entries_bytes_and_skips_oversized() {
        let cache = MemorySourceCache::with_limits(10, 2);
        cache.put("a", "12345");
        cache.put("b", "67890");
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("a").as_deref(), Some("12345"));
        // 访问 a 后 b 最旧；写入 c 淘汰 b。
        cache.put("c", "abc");
        assert_eq!(cache.get("b"), None);
        assert!(cache.get("a").is_some());
        assert!(cache.get("c").is_some());
        assert_eq!(cache.bytes(), 8);
        cache.put("too-big", "01234567890");
        assert_eq!(cache.get("too-big"), None);
        cache.put("empty", "   ");
        assert_eq!(cache.get("empty"), None);
        cache.put("a", "xyz");
        assert_eq!(cache.bytes(), 6);
        cache.clear();
        assert!(cache.is_empty());
    }
}
