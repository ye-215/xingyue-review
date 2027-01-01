//! 封面文件路径/指纹与缓存键辅助测试（从 shelf_covers.rs 拆出，守住单文件 400 行门禁）。

use super::*;
use crate::composition::cover_jobs::{looks_like_image, remote_cover_relative_path};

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
