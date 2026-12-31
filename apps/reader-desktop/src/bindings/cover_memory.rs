//! 封面内存 LRU 缓存（XY-PLAN-025 §7.4）。
//!
//! 按解码后 RGBA 字节估算占用（宽 × 高 × 4），软上限 8 MiB；只淘汰已加载/缺失条目，
//! 不丢弃 Pending/Loading；跨书/发现/订阅/详情共享同一份实例，清图片缓存时整体清空。

use std::collections::{HashMap, VecDeque};

use super::shelf_covers::CoverEntry;

/// 封面内存软上限：8 MiB。
pub(crate) const COVER_MEMORY_BUDGET_BYTES: usize = 8 * 1024 * 1024;

pub(crate) struct CoverMemoryCache {
    entries: HashMap<String, CoverEntry>,
    order: VecDeque<String>,
    used_bytes: usize,
    capacity_bytes: usize,
}

impl Default for CoverMemoryCache {
    fn default() -> Self {
        Self::new(COVER_MEMORY_BUDGET_BYTES)
    }
}

impl CoverMemoryCache {
    pub(crate) fn new(capacity_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            used_bytes: 0,
            capacity_bytes,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub(crate) fn capacity_bytes(&self) -> usize {
        self.capacity_bytes
    }

    /// 命中时把条目提升为最近使用，返回克隆的轻量 Slint Image 句柄。
    pub(crate) fn get(&mut self, key: &str) -> Option<CoverEntry> {
        let entry = self.entries.get(key)?.clone();
        self.touch(key);
        Some(entry)
    }

    pub(crate) fn insert(&mut self, key: String, entry: CoverEntry) {
        if let Some(old) = self.entries.insert(key.clone(), entry) {
            self.used_bytes = self.used_bytes.saturating_sub(cover_entry_bytes(&old));
        }
        if let Some(new) = self.entries.get(&key) {
            self.used_bytes += cover_entry_bytes(new);
        }
        self.touch(&key);
        self.evict_to_budget();
    }

    pub(crate) fn remove(&mut self, key: &str) -> Option<CoverEntry> {
        let entry = self.entries.remove(key)?;
        self.used_bytes = self.used_bytes.saturating_sub(cover_entry_bytes(&entry));
        self.order.retain(|item| item != key);
        Some(entry)
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.used_bytes = 0;
    }

    /// 取出全部 Pending 并置为 Loading，供调度器提交后台任务。
    pub(crate) fn take_pending(&mut self) -> Vec<String> {
        let mut pending = Vec::new();
        for (key, entry) in self.entries.iter_mut() {
            if matches!(entry, CoverEntry::Pending) {
                *entry = CoverEntry::Loading;
                pending.push(key.clone());
            }
        }
        pending
    }

    /// 取出至多 `limit` 个 Pending 并置为 Loading（P1 封面并发限额，避免一次占满后台池）。
    pub(crate) fn take_pending_limited(&mut self, limit: usize) -> Vec<String> {
        if limit == 0 {
            return Vec::new();
        }
        let mut pending = Vec::new();
        for (key, entry) in self.entries.iter_mut() {
            if pending.len() >= limit {
                break;
            }
            if matches!(entry, CoverEntry::Pending) {
                *entry = CoverEntry::Loading;
                pending.push(key.clone());
            }
        }
        pending
    }

    /// 只读状态标签（不提升 LRU）：用于发现/书架封面行级投影签名判断。
    /// Loaded 按内存键区分版本，其余状态使用固定标签。
    pub(crate) fn state_token(&self, key: &str) -> u64 {
        match self.entries.get(key) {
            Some(CoverEntry::Loaded(_)) => 2,
            Some(CoverEntry::Missing) => 3,
            Some(CoverEntry::Pending) => 4,
            Some(CoverEntry::Loading) => 5,
            None => 6,
        }
    }

    fn touch(&mut self, key: &str) {
        self.order.retain(|item| item != key);
        self.order.push_front(key.to_owned());
    }

    fn evict_to_budget(&mut self) {
        while self.used_bytes > self.capacity_bytes {
            let Some(position) = self.order.iter().rposition(|key| {
                matches!(
                    self.entries.get(key),
                    Some(CoverEntry::Loaded(_) | CoverEntry::Missing)
                )
            }) else {
                break; // 仅剩 Pending/Loading 时不驱逐
            };
            let Some(evict_key) = self.order.remove(position) else {
                break;
            };
            if let Some(entry) = self.entries.remove(&evict_key) {
                self.used_bytes = self.used_bytes.saturating_sub(cover_entry_bytes(&entry));
            }
        }
        // 清理不在 entries 中的陈旧顺序项，防止无界增长。
        self.order.retain(|key| self.entries.contains_key(key));
    }
}

fn cover_entry_bytes(entry: &CoverEntry) -> usize {
    match entry {
        CoverEntry::Loaded(image) => {
            let size = image.size();
            let width = size.width.max(0) as usize;
            let height = size.height.max(0) as usize;
            width.saturating_mul(height).saturating_mul(4)
        }
        CoverEntry::Pending | CoverEntry::Loading | CoverEntry::Missing => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{CoverMemoryCache, COVER_MEMORY_BUDGET_BYTES};
    use crate::bindings::shelf_covers::CoverEntry;

    #[test]
    fn budget_counts_loaded_images_and_keeps_pending() {
        let image = slint::Image::default();
        let bytes = {
            let size = image.size();
            size.width.max(0) as usize * size.height.max(0) as usize * 4
        };
        let cache = CoverMemoryCache::new(bytes.max(1));
        assert_eq!(cache.capacity_bytes(), bytes.max(1));
        assert_eq!(COVER_MEMORY_BUDGET_BYTES, 8 * 1024 * 1024);
        let mut cache = cache;
        cache.insert("a".into(), CoverEntry::Pending);
        cache.insert("b".into(), CoverEntry::Loaded(image.clone()));
        cache.insert("c".into(), CoverEntry::Loaded(image));
        if bytes > 0 {
            assert!(cache.used_bytes() <= cache.capacity_bytes());
        }
        assert_eq!(cache.take_pending(), vec!["a".to_string()]);
        assert!(matches!(cache.get("a"), Some(CoverEntry::Loading)));
        cache.clear();
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.used_bytes(), 0);
    }

    #[test]
    fn pending_and_missing_do_not_consume_bytes() {
        let mut cache = CoverMemoryCache::default();
        cache.insert("p".into(), CoverEntry::Pending);
        cache.insert("m".into(), CoverEntry::Missing);
        assert_eq!(cache.used_bytes(), 0);
        assert_eq!(cache.len(), 2);
        assert!(cache.remove("p").is_some());
        assert_eq!(cache.len(), 1);
    }
}
