mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::*;

#[test]
fn record_image_cache_registers_image_kind_and_clears_file() {
    let dir = tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let source = Arc::new(FixtureSource::new());
    let mut host =
        ReaderSliceHost::open_in_memory(cache_dir.clone(), source, "cover-cache").unwrap();
    let relative = "covers/abc.img";
    let file = cache_dir.join(relative);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, [0xFF, 0xD8, 0xFF, 0x00, 0x01]).unwrap();
    host.record_image_cache("cover:covers/abc.img", relative, 5)
        .unwrap();
    let state = host.maintenance_mut().load();
    let overview = state.cache_overview.expect("overview loaded");
    let image = overview
        .by_kind
        .iter()
        .find(|row| row.kind == CacheKind::Image)
        .unwrap();
    assert_eq!(image.entry_count, 1);
    assert_eq!(image.byte_size, 5);

    host.maintenance_mut()
        .clear_cache(Some(CacheKind::Image))
        .unwrap();
    assert!(!file.exists(), "清理 Image 缓存应删除封面文件");
    let state = host.maintenance_mut().load();
    let overview = state.cache_overview.expect("overview loaded");
    let image = overview
        .by_kind
        .iter()
        .find(|row| row.kind == CacheKind::Image)
        .unwrap();
    assert_eq!(image.entry_count, 0);
}
