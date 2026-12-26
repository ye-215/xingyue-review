//! 连续滚动视口瓦片缓存（XY-PLAN-015 Phase 7）。
//!
//! 滚动模式不会把整章生成单张页图：整章由 `xy-reader-text` 连续布局输出后，按固定
//! 瓦片高度切片送入 `PageRenderer`，本模块按字节容量做 LRU 缓存。缓存键显式覆盖
//! 布局指纹、栏宽、块范围、瓦片范围、主题、DPR、字体与繁简身份，任意一项变化
//! 都会与旧瓦片隔离（设置/窗口宽度/主题切换后自动失效）。

use std::collections::HashMap;

use xy_reader_model::PageFrame;

use crate::{
    scene_fingerprint, theme_fingerprint, CachedFrame, PageScene, RenderContextKey, RenderError,
    RenderTheme,
};

/// 默认滚动瓦片缓存容量：48 MiB（约可容纳 30 张 768×512 RGBA 瓦片）。
pub const DEFAULT_STREAM_CACHE_BYTES: usize = 48 * 1024 * 1024;

/// 滚动视口瓦片缓存键。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StreamCacheKey {
    /// 整章连续布局指纹（行盒/字形/总高度）。
    pub layout_hash: u64,
    /// 当前瓦片场景视觉指纹。
    pub scene_hash: u64,
    /// 栏宽 / 视口逻辑宽度（f32 bit 表示）。
    pub column_width_bits: u32,
    /// 瓦片覆盖的首、末块索引（含端点；无块时为 0）。
    pub block_first: usize,
    pub block_last: usize,
    /// 瓦片序号与瓦片逻辑高度。
    pub tile_index: usize,
    pub tile_height_bits: u32,
    pub theme_hash: u64,
    pub dpr_millis: u32,
    pub font_hash: u64,
    pub script_hash: u64,
}

/// 依据瓦片场景、布局指纹与上下文生成滚动缓存键。
#[allow(clippy::too_many_arguments)]
pub fn stream_cache_key(
    scene: &PageScene,
    layout_hash: u64,
    column_width: f32,
    block_first: usize,
    block_last: usize,
    tile_index: usize,
    tile_height: f32,
    theme: &RenderTheme,
    context: RenderContextKey,
) -> StreamCacheKey {
    StreamCacheKey {
        layout_hash,
        scene_hash: scene_fingerprint(scene),
        column_width_bits: column_width.to_bits(),
        block_first,
        block_last,
        tile_index,
        tile_height_bits: tile_height.to_bits(),
        theme_hash: theme_fingerprint(theme),
        dpr_millis: context.dpr_millis,
        font_hash: context.font_hash,
        script_hash: context.script_hash,
    }
}

struct TileCacheEntry {
    frame: PageFrame,
    last_used: u64,
}

/// 与 [`crate::PageCache`] 同语义的按字节 LRU 瓦片缓存。
pub struct StreamCache {
    capacity_bytes: usize,
    used_bytes: usize,
    tick: u64,
    entries: HashMap<StreamCacheKey, TileCacheEntry>,
}

impl Default for StreamCache {
    fn default() -> Self {
        Self::new(DEFAULT_STREAM_CACHE_BYTES)
    }
}

impl StreamCache {
    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            capacity_bytes,
            used_bytes: 0,
            tick: 0,
            entries: HashMap::new(),
        }
    }

    pub fn capacity_bytes(&self) -> usize {
        self.capacity_bytes
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&mut self, key: StreamCacheKey) -> Option<&PageFrame> {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        let entry = self.entries.get_mut(&key)?;
        entry.last_used = tick;
        Some(&entry.frame)
    }

    pub fn insert(&mut self, key: StreamCacheKey, frame: PageFrame) -> bool {
        let size = frame.rgba.len();
        if let Some(old) = self.entries.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(old.frame.rgba.len());
        }
        if size > self.capacity_bytes {
            return false;
        }
        while self.used_bytes + size > self.capacity_bytes {
            let Some(lru_key) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(key, _)| *key)
            else {
                break;
            };
            if let Some(old) = self.entries.remove(&lru_key) {
                self.used_bytes = self.used_bytes.saturating_sub(old.frame.rgba.len());
            }
        }
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        self.entries.insert(
            key,
            TileCacheEntry {
                frame,
                last_used: tick,
            },
        );
        self.used_bytes += size;
        true
    }

    /// 命中直接返回缓存；未命中调用 `render` 并按容量缓存（单瓦片过大时只返回本次结果）。
    pub fn get_or_render<F>(
        &mut self,
        key: StreamCacheKey,
        render: F,
    ) -> Result<CachedFrame<'_>, RenderError>
    where
        F: FnOnce() -> Result<PageFrame, RenderError>,
    {
        if self.entries.contains_key(&key) {
            let frame = self.get(key).expect("key checked above");
            return Ok(CachedFrame::Cached(frame));
        }
        let frame = render()?;
        let size = frame.rgba.len();
        if size > self.capacity_bytes {
            return Ok(CachedFrame::Rendered(frame));
        }
        let inserted = self.insert(key, frame);
        debug_assert!(inserted, "tile fits capacity but insert rejected it");
        let entry = self
            .entries
            .get(&key)
            .expect("inserted tile must be present in the cache");
        Ok(CachedFrame::Cached(&entry.frame))
    }

    pub fn remove(&mut self, key: StreamCacheKey) -> Option<PageFrame> {
        let entry = self.entries.remove(&key)?;
        self.used_bytes = self.used_bytes.saturating_sub(entry.frame.rgba.len());
        Some(entry.frame)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::RenderContextKey;

    fn scene(page: usize) -> PageScene {
        PageScene {
            page,
            width: 320.0,
            height: 512.0,
            items: Vec::new(),
        }
    }

    fn key(page: usize, layout_hash: u64, context: RenderContextKey) -> StreamCacheKey {
        stream_cache_key(
            &scene(page),
            layout_hash,
            320.0,
            0,
            0,
            page,
            512.0,
            &RenderTheme::paper(),
            context,
        )
    }

    fn frame(bytes: usize, tag: u8) -> PageFrame {
        PageFrame {
            width: bytes as u32,
            height: 1,
            rgba: vec![tag; bytes],
        }
    }

    #[test]
    fn cache_key_isolates_layout_theme_dpr_font_and_script() {
        let base_ctx = RenderContextKey::new(1.0, 7, 9);
        let base = key(0, 100, base_ctx);
        // 相同输入必须稳定相等（Hash/Eq 可用于 HashMap）。
        assert_eq!(base, key(0, 100, base_ctx));
        assert_ne!(base, key(1, 100, base_ctx), "瓦片序号不同");
        assert_ne!(base, key(0, 101, base_ctx), "整章布局指纹不同");
        assert_ne!(
            base,
            key(0, 100, RenderContextKey::new(1.5, 7, 9)),
            "DPR 不同"
        );
        assert_ne!(
            base,
            key(0, 100, RenderContextKey::new(1.0, 8, 9)),
            "字体指纹不同"
        );
        assert_ne!(
            base,
            key(0, 100, RenderContextKey::new(1.0, 7, 10)),
            "繁简指纹不同"
        );
        let other_theme = stream_cache_key(
            &scene(0),
            100,
            320.0,
            0,
            0,
            0,
            512.0,
            &RenderTheme::dark(),
            base_ctx,
        );
        assert_ne!(base, other_theme, "主题不同");
        let other_width = stream_cache_key(
            &scene(0),
            100,
            360.0,
            0,
            0,
            0,
            512.0,
            &RenderTheme::paper(),
            base_ctx,
        );
        assert_ne!(base, other_width, "栏宽不同");
    }

    #[test]
    fn hit_skips_render_and_miss_renders_once() {
        let mut cache = StreamCache::new(1024);
        let ctx = RenderContextKey::new(1.0, 7, 9);
        let k = key(0, 100, ctx);
        let mut calls = 0usize;
        {
            let rendered = cache
                .get_or_render(k, || {
                    calls += 1;
                    Ok(frame(8, 1))
                })
                .unwrap();
            assert_eq!(rendered.as_frame().rgba, vec![1u8; 8]);
        }
        assert_eq!(calls, 1);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.used_bytes(), 8);
        {
            let cached = cache
                .get_or_render(k, || {
                    calls += 1;
                    Ok(frame(8, 2))
                })
                .unwrap();
            assert_eq!(cached.as_frame().rgba, vec![1u8; 8], "命中应返回旧帧");
        }
        assert_eq!(calls, 1, "命中不得重新渲染");
        // 渲染错误不得污染缓存，也不得吞掉错误。
        let missing = key(1, 100, ctx);
        let err = cache
            .get_or_render(missing, || Err(RenderError::EmptyFont))
            .unwrap_err();
        assert_eq!(err, RenderError::EmptyFont);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.used_bytes(), 8);
    }

    #[test]
    fn lru_evicts_oldest_until_capacity_and_supports_clear() {
        let mut cache = StreamCache::new(16);
        let ctx = RenderContextKey::new(1.0, 7, 9);
        let a = key(0, 1, ctx);
        let b = key(1, 1, ctx);
        let c = key(2, 1, ctx);
        assert!(cache.insert(a, frame(8, 1)));
        assert!(cache.insert(b, frame(8, 2)));
        assert_eq!(cache.used_bytes(), 16);
        // 访问 a 使其成为最近使用，随后插入 c 应淘汰 b。
        assert!(cache.get(a).is_some());
        assert!(cache.insert(c, frame(8, 3)));
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.used_bytes(), 16);
        assert!(cache.get(a).is_some());
        assert!(cache.get(c).is_some());
        assert!(cache.get(b).is_none(), "最久未使用的瓦片应被回收");

        // 同键覆盖先扣旧字节再计入新字节。
        assert!(cache.insert(a, frame(8, 9)));
        assert_eq!(cache.used_bytes(), 16);
        assert_eq!(cache.get(a).unwrap().rgba, vec![9u8; 8]);

        // 超过总容量的单帧不进入缓存，但 get_or_render 仍返回本次结果。
        let huge = key(3, 1, ctx);
        let rendered = cache.get_or_render(huge, || Ok(frame(32, 4))).unwrap();
        assert_eq!(rendered.as_frame().rgba, vec![4u8; 32]);
        assert_eq!(cache.len(), 2, "超大瓦片不应挤入缓存");
        assert_eq!(cache.used_bytes(), 16);

        // 移除与清空释放字节计数。
        assert!(cache.remove(a).is_some());
        assert_eq!(cache.used_bytes(), 8);
        cache.clear();
        assert!(cache.is_empty());
        assert_eq!(cache.used_bytes(), 0);
    }
}
