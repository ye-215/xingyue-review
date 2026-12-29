use std::sync::Arc;

use super::{PagedBitmapCache, SharedPageFrame};
use crate::PageCacheKey;

fn key(page: usize) -> PageCacheKey {
    PageCacheKey {
        scene_hash: page as u64 + 1,
        theme_hash: 1,
        page,
        dpr_bits: 1000,
        font_hash: 0,
        script_hash: 0,
    }
}

fn frame(width: u32, height: u32, fill: u8) -> SharedPageFrame {
    SharedPageFrame {
        width,
        height,
        rgba: Arc::new(vec![fill; width as usize * height as usize * 4]),
    }
}

#[test]
fn window_keeps_full_and_adjacent_half_thumbnails_only() {
    let mut cache = PagedBitmapCache::new(1024 * 1024);
    let g0 = cache.set_window(key(0));
    assert!(cache.insert_full(key(0), g0, frame(8, 8, 200)));
    assert!(cache.full(key(0)).is_some());
    let g1 = cache.set_window(key(1));
    assert_ne!(g0, g1);
    assert!(cache.full(key(0)).is_none(), "旧原图翻页后释放");
    let thumb = cache.thumbnail(key(0)).expect("旧页缩略图");
    assert_eq!((thumb.width, thumb.height), (4, 4));
    assert_eq!(thumb.byte_len(), 64);
    assert!(
        !cache.insert_full(key(0), g0, frame(8, 8, 1)),
        "过期 generation 丢弃"
    );
    assert!(cache.insert_full(key(1), g1, frame(8, 8, 210)));
    let g2 = cache.set_window(key(2));
    assert!(cache.thumbnail(key(0)).is_none(), "窗口外缩略图立即淘汰");
    assert!(cache.thumbnail(key(1)).is_some());
    assert!(cache.insert_full(key(2), g2, frame(8, 8, 220)));
    assert_eq!(cache.len(), 2, "当前页 + 上一页缩略图");
}

#[test]
fn navigation_back_uses_thumbnail_as_placeholder_until_full_insert() {
    let mut cache = PagedBitmapCache::new(1024 * 1024);
    let g0 = cache.set_window(key(0));
    assert!(cache.insert_full(key(0), g0, frame(8, 8, 1)));
    let g1 = cache.set_window(key(1));
    assert!(cache.insert_full(key(1), g1, frame(8, 8, 2)));
    let g0_again = cache.set_window(key(0));
    assert!(
        cache.thumbnail(key(0)).is_some(),
        "返回旧页时可先显示缩略图占位"
    );
    assert!(cache.thumbnail(key(1)).is_some());
    assert!(cache.insert_full(key(0), g0_again, frame(8, 8, 3)));
    assert!(
        cache.thumbnail(key(0)).is_none(),
        "原图补齐后移除同页缩略图"
    );
    assert!(cache.full(key(0)).is_some());
}

#[test]
fn budget_evicts_thumbnails_but_not_current_full_and_oversize_rejected() {
    let mut cache = PagedBitmapCache::new(256);
    let g0 = cache.set_window(key(0));
    assert!(cache.insert_full(key(0), g0, frame(8, 8, 1))); // 256 bytes
    assert!(
        !cache.insert_full(key(1), g0, frame(8, 8, 1)),
        "key/generation 不符"
    );
    let g1 = cache.set_window(key(1));
    assert!(cache.insert_full(key(1), g1, frame(8, 8, 2))); // 原图 256 + 缩略图 64 超限
    assert!(cache.thumbnail(key(0)).is_none(), "超限先淘汰缩略图");
    assert_eq!(cache.used_bytes(), 256);
    let mut tiny = PagedBitmapCache::new(16);
    let g = tiny.set_window(key(3));
    assert!(
        !tiny.insert_full(key(3), g, frame(8, 8, 1)),
        "单页超容量不缓存"
    );
}

#[test]
fn clear_invalidates_inflight_generation() {
    let mut cache = PagedBitmapCache::new(1024 * 1024);
    let g = cache.set_window(key(0));
    cache.clear();
    assert!(cache.is_empty());
    assert!(!cache.insert_full(key(0), g, frame(4, 4, 1)));
}

#[test]
fn pair_window_keeps_two_current_originals_and_adjacent_thumbnails() {
    let mut cache = PagedBitmapCache::new(1024 * 1024);
    let g0 = cache.set_window_pair(key(0), Some(key(1)));
    assert!(cache.insert_full(key(0), g0, frame(8, 8, 1)));
    assert!(cache.insert_full(key(1), g0, frame(8, 8, 2)));
    assert_eq!(cache.window_keys(), (Some(key(0)), Some(key(1))));
    assert!(cache.full(key(0)).is_some() && cache.full(key(1)).is_some());
    assert_eq!(cache.len(), 2);
    // 翻到下一跨页 2+3：旧右页 1 与新左页 2 相邻保留缩略占位，旧左页 0 淘汰。
    let g1 = cache.set_window_pair(key(2), Some(key(3)));
    assert_ne!(g0, g1);
    assert!(cache.full(key(0)).is_none() && cache.full(key(1)).is_none());
    assert!(cache.thumbnail(key(0)).is_none());
    assert!(cache.thumbnail(key(1)).is_some());
    assert!(cache.thumbnail(key(2)).is_none());
    // 同一跨页重复设置不递增 generation。
    let g1_again = cache.set_window_pair(key(2), Some(key(3)));
    assert_eq!(g1, g1_again);
    assert!(cache.insert_full(key(2), g1, frame(8, 8, 3)));
    assert!(cache.insert_full(key(3), g1, frame(8, 8, 4)));
    assert_eq!(cache.len(), 3, "两页原图 + 上一跨页相邻缩略");
    // 切回单页窗口释放第二原图并保留相邻缩略。
    let g2 = cache.set_window(key(3));
    assert_ne!(g1, g2);
    assert_eq!(cache.window_keys(), (Some(key(3)), None));
    assert!(cache.full(key(2)).is_none());
    assert!(cache.full(key(3)).is_some());
    assert!(cache.thumbnail(key(2)).is_some());
}
