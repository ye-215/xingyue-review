//! 章节正文缓存的旧键清理、启动对账与后台维护（XY-PLAN-025 Phase 2）。

use super::*;

impl ChapterContentService {
    /// 幂等清理旧格式缓存（旧 `chapter:<book_id>:<chapter_id>`、`source_content:*` 等）。
    pub fn cleanup_legacy_entries(&self) -> Result<ChapterCacheCleanupReport, ReadingError> {
        let entries = self
            .store
            .list_cache_entries_by_kind("chapter")
            .map_err(storage_error)?;
        let mut report = ChapterCacheCleanupReport::default();
        for entry in entries {
            if entry.cache_key.starts_with(CHAPTER_CACHE_PREFIX) {
                continue;
            }
            let bytes = entry.byte_size.max(0) as u64;
            if self.blobs.remove(&entry.relative_path).is_err() {
                continue;
            }
            if self.store.delete_cache_entry(&entry.cache_key).is_err() {
                continue;
            }
            report.removed_entries += 1;
            report.freed_bytes = report.freed_bytes.saturating_add(bytes);
        }
        Ok(report)
    }

    /// 启动后台维护：先轻量对账，再按当前配额清理到 80% 水位；应在线程中调用。
    pub fn maintain_background(&self) -> Result<ChapterCacheCleanupReport, ReadingError> {
        let mut report = self.reconcile()?;
        let quota_report = self.enforce_quota(None, None)?;
        report.removed_entries += quota_report.removed_entries;
        report.freed_bytes = report.freed_bytes.saturating_add(quota_report.freed_bytes);
        Ok(report)
    }

    /// 启动后台轻量对账：清旧键、无 Blob/坏哈希行、未引用章节/源原文文件与临时文件。
    pub fn reconcile(&self) -> Result<ChapterCacheCleanupReport, ReadingError> {
        let mut report = self.cleanup_legacy_entries()?;
        let entries = self
            .store
            .list_cache_entries_by_kind("chapter")
            .map_err(storage_error)?;
        let mut referenced = std::collections::HashSet::new();
        for entry in &entries {
            let valid = self.read_entry_valid(entry, false).is_some();
            if !valid {
                // read_entry_valid 已在失败时清理；若仍残留则统一清一次。
                if self
                    .store
                    .get_cache_entry(&entry.cache_key)
                    .ok()
                    .flatten()
                    .is_some()
                {
                    self.invalidate_entry(entry);
                }
                report.removed_entries += 1;
                report.freed_bytes = report
                    .freed_bytes
                    .saturating_add(entry.byte_size.max(0) as u64);
            } else {
                referenced.insert(entry.relative_path.clone());
            }
        }
        // 其它 kind（图片等）路径也需保护，避免孤儿清理误删。
        if let Ok(all) = self.store.list_all_cache_entries() {
            for entry in all {
                referenced.insert(entry.relative_path);
            }
        }
        let paths = self.blobs.list_paths().map_err(storage_error)?;
        for path in paths {
            let is_temp = path.contains(".tmp-");
            let in_scope = path.starts_with("chapters/") || path.starts_with("source_raw/");
            if in_scope && (is_temp || !referenced.contains(&path)) {
                if self.blobs.remove(&path).is_ok() {
                    report.removed_orphans += 1;
                }
            }
        }
        Ok(report)
    }
}
