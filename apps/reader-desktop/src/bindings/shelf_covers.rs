//! 书架封面后台探测/下载与 UI 线程缓存（GAP-075 / CHAIN-02）。
//!
//! Slint `Image` 只能在 UI 线程构造；文件探测、远程下载、落盘都在 AsyncTasks 完成，
//! UI 线程只做小图解码回填。加载中/失败统一返回现有纸墨占位，不阻塞列表，不伪造封面。
//! 关闭「显示封面」时不读取/下载封面；远程缓存登记为 `CacheKind::Image` 纳入统计与清理。

use std::path::{Path, PathBuf};

use xy_reader_model::SourceRequestContext;
use xy_reader_net::{NetHttpFetcher, NetRequest, RetryPolicy};

use crate::*;

pub(crate) use super::cover_surface::{invalidate_cover_memory, schedule_pending_covers};

const COVER_TIMEOUT_MS: u64 = 15_000;
const COVER_MAX_BYTES: usize = 2 * 1024 * 1024;
const COVER_ACCEPT: &str = "image/avif,image/webp,image/apng,image/*,*/*;q=0.8";

#[derive(Clone)]
pub(crate) enum CoverEntry {
    Pending,
    Loading,
    Missing,
    Loaded(slint::Image),
}

/// 封面文件指纹（文件长度 + 修改时间纳秒）；参与内存缓存键，避免文件替换后命中旧图。
pub(super) type CoverFingerprint = (u64, u128);

pub(super) struct CoverJobResult {
    pub(super) key: String,
    pub(super) abs_path: Option<PathBuf>,
    pub(super) relative_path: Option<String>,
    pub(super) ok: bool,
    pub(super) category: &'static str,
    pub(super) fingerprint: Option<CoverFingerprint>,
}

/// 为封面基键附加文件元数据版本，形成实际内存缓存键（仍以基键调度后台任务）。
pub(super) fn cover_version_key(base: &str, fingerprint: CoverFingerprint) -> String {
    format!("{base}#cover:{}:{}", fingerprint.0, fingerprint.1)
}

fn is_remote_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("http://") || trimmed.starts_with("https://")
}

fn local_cover_path(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || is_remote_url(trimmed) {
        return None;
    }
    let raw = trimmed.strip_prefix("file://").unwrap_or(trimmed);
    if raw.is_empty() {
        return None;
    }
    // 只解析出路径，不在 UI 线程做 is_file()/读盘（真实探测交给后台任务）。
    Some(raw.to_string())
}

/// 远程封面缓存相对路径（相对 cache_dir；与 FileBlobStore 同根，便于 CacheKind::Image 清理）。
fn remote_cover_relative_path(url: &str) -> String {
    let hash = xy_reader_text::font_sha256(url.trim().as_bytes());
    format!("covers/{hash}.img")
}

fn valid_cover_file(path: &Path) -> Option<CoverFingerprint> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > COVER_MAX_BYTES as u64 {
        return None;
    }
    let mtime = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    Some((meta.len(), mtime))
}

/// 快速魔数校验：只接受常见图片容器，过滤把 HTML/错误页保存成封面的情况。
fn looks_like_image(bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return true;
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return true;
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return true;
    }
    if &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return true;
    }
    if bytes.starts_with(b"BM") {
        return true;
    }
    if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return true;
    }
    false
}

/// 从缓存取封面：未缓存时只登记 Pending 并返回占位，不在这里读盘/解码/下载。
pub(crate) fn cover_image(state: &mut AppState, url: &str, show_covers: bool) -> slint::Image {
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
    let versioned = state.cover_versions.get(&base).cloned();
    let lookup = versioned.as_deref().unwrap_or(base.as_str());
    match state.cover_cache.get(lookup) {
        Some(CoverEntry::Loaded(image)) => image,
        Some(CoverEntry::Pending | CoverEntry::Loading | CoverEntry::Missing) => {
            slint::Image::default()
        }
        None => {
            // 版本键条目已被 LRU 淘汰或不一致：退回基键重新探测，避免把版本键误当 URL/路径。
            if let Some(versioned_key) = versioned {
                state.cover_versions.remove(&base);
                state.cover_cache.remove(&versioned_key);
            }
            // 内存缓存按解码字节 ≤8 MiB 淘汰已结束条目，不丢 Pending/Loading。
            state.cover_cache.insert(base, CoverEntry::Pending);
            slint::Image::default()
        }
    }
}

fn fetch_remote_cover(http: &NetHttpFetcher, url: &str) -> Result<Vec<u8>, &'static str> {
    let mut request = NetRequest::get(url.to_string()).with_header("Accept", COVER_ACCEPT);
    request.timeout_ms = COVER_TIMEOUT_MS;
    request.max_bytes = COVER_MAX_BYTES;
    request.enabled_cookie_jar = false;
    request.options.retry = Some(RetryPolicy {
        max_attempts: 1,
        base_delay_ms: 0,
        max_delay_ms: 0,
    });
    let cancel = SourceRequestContext::default().cancel;
    let response = http
        .fetch_net(&request, &cancel)
        .map_err(|error| match error.kind.name() {
            "timeout" => "timeout",
            "connect_timeout" => "connect_timeout",
            "dns" => "dns",
            "tls" => "tls",
            "challenge" => "challenge",
            "unsupported" => "unsupported",
            _ => "network",
        })?;
    if !(200..300).contains(&response.status) {
        return Err("http_status");
    }
    if response.truncated {
        return Err("too_large");
    }
    let lower_ct = response.content_type.to_ascii_lowercase();
    if lower_ct.starts_with("text/") || lower_ct.contains("html") {
        return Err("not_image");
    }
    if response.raw_bytes.is_empty() || !looks_like_image(&response.raw_bytes) {
        return Err("not_image");
    }
    Ok(response.raw_bytes)
}

fn write_cover_atomic(abs: &Path, bytes: &[u8]) -> Result<(), &'static str> {
    if let Some(parent) = abs.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "cache_write")?;
    }
    let tmp = abs.with_extension("img.part");
    std::fs::write(&tmp, bytes).map_err(|_| "cache_write")?;
    std::fs::rename(&tmp, abs).map_err(|_error| {
        remove_cover_file(&tmp);
        "cache_write"
    })
}

pub(super) fn remove_cover_file(path: &Path) {
    if let Err(error) = std::fs::remove_file(path) {
        if error.kind() != std::io::ErrorKind::NotFound {
            crate::log_warn!("[cover] remove cache file failed: {error}");
        }
    }
}

pub(super) fn prepare_cover_job(
    http: &NetHttpFetcher,
    cache_dir: &Path,
    key: &str,
) -> CoverJobResult {
    if is_remote_url(key) {
        let relative = remote_cover_relative_path(key);
        let abs = cache_dir.join(&relative);
        if let Some(fingerprint) = valid_cover_file(&abs) {
            return CoverJobResult {
                key: key.to_string(),
                abs_path: Some(abs),
                relative_path: Some(relative),
                ok: true,
                category: "",
                fingerprint: Some(fingerprint),
            };
        }
        match fetch_remote_cover(http, key).and_then(|bytes| {
            write_cover_atomic(&abs, &bytes)?;
            Ok(())
        }) {
            Ok(()) => CoverJobResult {
                fingerprint: valid_cover_file(&abs),
                key: key.to_string(),
                abs_path: Some(abs),
                relative_path: Some(relative),
                ok: true,
                category: "",
            },
            Err(category) => CoverJobResult {
                key: key.to_string(),
                abs_path: None,
                relative_path: None,
                ok: false,
                category,
                fingerprint: None,
            },
        }
    } else {
        let abs = PathBuf::from(key);
        let fingerprint = valid_cover_file(&abs);
        let ok = fingerprint.is_some();
        CoverJobResult {
            key: key.to_string(),
            abs_path: if ok { Some(abs) } else { None },
            relative_path: None,
            ok,
            category: if ok { "" } else { "local_missing" },
            fingerprint,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_and_empty_urls_have_no_local_cover_path() {
        assert!(local_cover_path("https://example.test/cover.jpg").is_none());
        assert!(local_cover_path("http://example.test/cover.jpg").is_none());
        assert!(local_cover_path("  ").is_none());
        assert_eq!(
            local_cover_path("file:///tmp/book.png").as_deref(),
            Some("/tmp/book.png")
        );
    }

    #[test]
    fn remote_cache_path_is_stable_and_image_magic_is_checked() {
        let a = remote_cover_relative_path("https://example.test/cover.jpg");
        let b = remote_cover_relative_path("https://example.test/cover.jpg");
        assert_eq!(a, b);
        assert!(a.starts_with("covers/") && a.ends_with(".img"));
        assert!(looks_like_image(&[
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0
        ]));
        assert!(looks_like_image(&[
            0xFF, 0xD8, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0
        ]));
        assert!(!looks_like_image(b"<html><body>not image</body></html>"));
        assert!(!looks_like_image(b"short"));
    }

    #[test]
    fn version_key_includes_path_size_and_mtime() {
        let a = cover_version_key("https://example.test/cover.jpg", (120, 1000));
        let b = cover_version_key("https://example.test/cover.jpg", (120, 1001));
        let c = cover_version_key("/tmp/book.png", (120, 1000));
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert!(a.starts_with("https://example.test/cover.jpg#cover:"));
        assert!(a.contains(":120:1000"));
    }
}
