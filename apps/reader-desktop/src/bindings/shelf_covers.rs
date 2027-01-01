//! 书架封面内存缓存与 Slint 投影（GAP-075 / CHAIN-02）。
//!
//! Slint `Image` 只能在 UI 线程构造；后台探测/下载/落盘/解码在 `composition::cover_jobs` 完成。
//! 加载中/失败统一返回现有纸墨占位，不阻塞列表，不伪造封面。

use crate::composition::cover_jobs::{is_remote_url, local_cover_path, CoverFingerprint};
use crate::AppState;

pub(crate) use super::cover_surface::{invalidate_cover_memory, schedule_pending_covers};

#[derive(Clone)]
pub(crate) enum CoverEntry {
    Pending,
    Loading,
    /// 失败负缓存记录失败时刻；超过 `COVER_MISSING_TTL` 后允许重新排队（XY-PLAN-035 P1）。
    Missing(std::time::Instant),
    Loaded(slint::Image),
}

/// 为封面基键附加文件元数据版本，形成实际内存缓存键（仍以基键调度后台任务）。
pub(super) fn cover_version_key(base: &str, fingerprint: CoverFingerprint) -> String {
    format!("{base}#cover:{}:{}", fingerprint.0, fingerprint.1)
}

/// 从缓存取封面：未缓存时只登记 Pending 并返回占位，不在这里读盘/解码/下载。
pub(crate) fn cover_image(state: &mut AppState, url: &str, show_covers: bool) -> slint::Image {
    cover_image_parts(
        &mut state.cover_cache,
        &mut state.cover_versions,
        url,
        show_covers,
    )
}

/// 封面投影的分字段入口：发现页投影持有 `host` 只读借用的同时只可变借用封面缓存字段。
pub(crate) fn cover_image_parts(
    cache: &mut crate::bindings::cover_memory::CoverMemoryCache,
    versions: &mut std::collections::HashMap<String, String>,
    url: &str,
    show_covers: bool,
) -> slint::Image {
    if !show_covers {
        return slint::Image::default();
    }
    let base = if is_remote_url(url) {
        url.trim().to_string()
    } else if let Some(path) = local_cover_path(url) {
        path
    } else {
        return slint::Image::default();
    };
    let versioned = versions.get(&base).cloned();
    let lookup = versioned.as_deref().unwrap_or(base.as_str());
    match cache.get(lookup) {
        Some(CoverEntry::Loaded(image)) => image,
        Some(CoverEntry::Missing(at)) => {
            if at.elapsed() >= crate::bindings::cover_memory::COVER_MISSING_TTL {
                // 负缓存过期：清除版本键并重新排队，失败封面可在 5 分钟后自动重试。
                if let Some(versioned_key) = versioned {
                    versions.remove(&base);
                    cache.remove(&versioned_key);
                } else {
                    cache.remove(&base);
                }
                cache.insert(base, CoverEntry::Pending);
            }
            slint::Image::default()
        }
        Some(CoverEntry::Pending | CoverEntry::Loading) => slint::Image::default(),
        None => {
            // 版本键条目已被 LRU 淘汰或不一致：退回基键重新探测，避免把版本键误当 URL/路径。
            if let Some(versioned_key) = versioned {
                versions.remove(&base);
                cache.remove(&versioned_key);
            }
            // 内存缓存按解码字节 ≤8 MiB 淘汰已结束条目，不丢 Pending/Loading。
            cache.insert(base, CoverEntry::Pending);
            slint::Image::default()
        }
    }
}

/// 封面当前缓存状态签名（只读）：供发现书单行级投影判断某行封面是否变化。
pub(crate) fn cover_token_parts(
    cache: &crate::bindings::cover_memory::CoverMemoryCache,
    versions: &std::collections::HashMap<String, String>,
    url: &str,
    show_covers: bool,
) -> u64 {
    use std::hash::{Hash, Hasher};
    if !show_covers {
        return 0;
    }
    let base = if is_remote_url(url) {
        url.trim().to_string()
    } else if let Some(path) = local_cover_path(url) {
        path
    } else {
        return 1;
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    base.hash(&mut hasher);
    if let Some(versioned) = versions.get(&base) {
        versioned.hash(&mut hasher);
        cache.state_token(versioned).hash(&mut hasher);
    } else {
        cache.state_token(&base).hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
#[path = "shelf_covers_tests.rs"]
mod tests;
