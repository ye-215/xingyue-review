//! 书架封面后台探测/下载与 UI 线程缓存（GAP-075 / CHAIN-02）。
//!
//! Slint `Image` 只能在 UI 线程构造；文件探测、远程下载、落盘都在 AsyncTasks 完成，
//! UI 线程只做小图解码回填。加载中/失败统一返回现有纸墨占位，不阻塞列表，不伪造封面。
//! 关闭「显示封面」时不读取/下载封面；远程缓存登记为 `CacheKind::Image` 纳入统计与清理。

use std::path::{Path, PathBuf};

use xy_reader_model::SourceRequestContext;
use xy_reader_net::{NetHttpFetcher, NetRequest, RetryPolicy};

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

const COVER_TIMEOUT_MS: u64 = 15_000;
const COVER_MAX_BYTES: usize = 2 * 1024 * 1024;
const COVER_ACCEPT: &str = "image/avif,image/webp,image/apng,image/*,*/*;q=0.8";

pub(crate) enum CoverEntry {
    Pending,
    Loading,
    Missing,
    Loaded(slint::Image),
}

struct CoverJobResult {
    key: String,
    abs_path: Option<PathBuf>,
    relative_path: Option<String>,
    ok: bool,
    category: &'static str,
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

fn valid_cover_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.len() > 0 && meta.len() <= COVER_MAX_BYTES as u64)
        .unwrap_or(false)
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
    let key = if is_remote_url(url) {
        url.trim().to_string()
    } else if let Some(path) = local_cover_path(url) {
        path
    } else {
        return slint::Image::default();
    };
    match state.cover_cache.get(&key) {
        Some(CoverEntry::Loaded(image)) => image.clone(),
        Some(CoverEntry::Pending | CoverEntry::Loading | CoverEntry::Missing) => {
            slint::Image::default()
        }
        None => {
            state.cover_cache.insert(key, CoverEntry::Pending);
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

fn remove_cover_file(path: &Path) {
    if let Err(error) = std::fs::remove_file(path) {
        if error.kind() != std::io::ErrorKind::NotFound {
            eprintln!("[cover] remove cache file failed: {error}");
        }
    }
}

fn prepare_cover_job(http: &NetHttpFetcher, cache_dir: &Path, key: &str) -> CoverJobResult {
    if is_remote_url(key) {
        let relative = remote_cover_relative_path(key);
        let abs = cache_dir.join(&relative);
        if valid_cover_file(&abs) {
            return CoverJobResult {
                key: key.to_string(),
                abs_path: Some(abs),
                relative_path: Some(relative),
                ok: true,
                category: "",
            };
        }
        match fetch_remote_cover(http, key).and_then(|bytes| {
            write_cover_atomic(&abs, &bytes)?;
            Ok(())
        }) {
            Ok(()) => CoverJobResult {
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
            },
        }
    } else {
        let abs = PathBuf::from(key);
        let ok = valid_cover_file(&abs);
        CoverJobResult {
            key: key.to_string(),
            abs_path: if ok { Some(abs) } else { None },
            relative_path: None,
            ok,
            category: if ok { "" } else { "local_missing" },
        }
    }
}

/// 把 Pending 封面提交到后台探测/下载；失败回填 Missing，避免永久占位与重复请求。
pub(crate) fn schedule_pending_covers(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (keys, http, cache_dir) = {
        let mut borrowed = state.borrow_mut();
        if !borrowed.host.appearance().show_covers() {
            return;
        }
        RequestGenerations::next(&mut borrowed.generations.cover);
        let mut pending = Vec::new();
        for (key, entry) in borrowed.cover_cache.iter_mut() {
            if matches!(entry, CoverEntry::Pending) {
                *entry = CoverEntry::Loading;
                pending.push(key.clone());
            }
        }
        (
            pending,
            borrowed.cover_http.clone(),
            borrowed.cover_cache_dir.clone(),
        )
    };
    for key in keys {
        let job_key = key.clone();
        let job_http = http.clone();
        let job_dir = cache_dir.clone();
        let spawned = state.borrow().tasks.spawn(
            move || prepare_cover_job(&job_http, &job_dir, &job_key),
            |result, state, window| finish_cover_probe(result, state, window),
        );
        if !spawned {
            finish_cover_probe(
                CoverJobResult {
                    key,
                    abs_path: None,
                    relative_path: None,
                    ok: false,
                    category: "task_unavailable",
                },
                state,
                window,
            );
        }
    }
}

fn finish_cover_probe(
    result: CoverJobResult,
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    // 关闭显示封面后不保留结果，下次开启重新探测；不产生无意义解码。
    let show_covers = state.borrow().host.appearance().show_covers();
    if !show_covers {
        state.borrow_mut().cover_cache.remove(&result.key);
        return;
    }
    let entry = if result.ok {
        match result.abs_path.as_deref().map(slint::Image::load_from_path) {
            Some(Ok(image)) => {
                if let Some(relative) = result.relative_path.as_deref() {
                    let size = result
                        .abs_path
                        .as_deref()
                        .and_then(|path| std::fs::metadata(path).ok())
                        .map(|meta| meta.len())
                        .unwrap_or(0);
                    let cache_key = format!("cover:{}", relative);
                    let borrowed = state.borrow();
                    // 元数据登记失败不阻塞封面显示；清理阶段仍会兜底删除缓存文件。
                    if let Err(error) = borrowed.host.record_image_cache(&cache_key, relative, size)
                    {
                        eprintln!("[cover] record cache metadata failed: {error}");
                    }
                }
                CoverEntry::Loaded(image)
            }
            _ => {
                if let Some(path) = result.abs_path.as_deref() {
                    remove_cover_file(path);
                }
                CoverEntry::Missing
            }
        }
    } else {
        if result.category.starts_with("network")
            || matches!(
                result.category,
                "timeout" | "connect_timeout" | "dns" | "tls" | "challenge" | "http_status"
            )
        {
            let mut state_ref = state.borrow_mut();
            state_ref.record_network_failure(
                "封面下载",
                result.key.split('/').nth(2).unwrap_or("远程封面"),
                result.category,
                0,
            );
        }
        CoverEntry::Missing
    };
    state.borrow_mut().cover_cache.insert(result.key, entry);
    if state.borrow().routes.current() != Route::Shelf {
        return;
    }
    let query = window.get_shelf_query().to_string();
    let items = {
        let mut borrowed = state.borrow_mut();
        shelf_items_with_query(&mut borrowed, &query).unwrap_or_default()
    };
    window.set_books(slint::ModelRc::new(slint::VecModel::from(items)));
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
}
