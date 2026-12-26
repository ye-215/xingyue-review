//! 星阅页面光栅与阅读画面输出（Phase 1a T17）
//!
//! 输入是 `xy-reader-text` 产出的与设备无关的 [`xy_reader_text::PageScene`]（绝对坐标字形、图片块、
//! 分隔线），本 crate 用 `vello_cpu` 将其光栅化为 RGBA8 页图，并提供：
//!
//! - [`PageRenderer`]：主字体 + 系统默认回退字体的多字体页光栅器；
//! - [`PageCache`]：按字节容量淘汰的 LRU 页面缓存（默认 40 MiB）；
//! - [`CpuReaderSurface`]：实现 `xy-domain` 的 [`ReaderSurface`]，保存最近一帧页图与视口；
//! - [`RenderTheme`]：背景/文字/分隔线/图片占位色（纸张、护眼、深色）。
//!
//! 不依赖 Slint，也不依赖 `spikes/s3-render`。字形按 `PositionedGlyph.font_slot` 选择主字体
//! 或唯一回退字体；页图按 DPR 缩放输出，缓存键覆盖场景/主题/DPR/字体与繁简身份。
//! 图片块按占位框绘制（真实图片解码留待后续任务）。

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::Arc;

use thiserror::Error;
use vello_cpu::kurbo::{Affine, Rect as VelloRect};
use vello_cpu::peniko::{Blob, Color as VelloColor, FontData};
use vello_cpu::{Glyph as VelloGlyph, Pixmap as VelloPixmap, RenderContext, Resources};
use xy_reader_model::ReaderSurface;

mod stream;
pub use stream::{stream_cache_key, StreamCache, StreamCacheKey, DEFAULT_STREAM_CACHE_BYTES};
pub use xy_reader_model::PageFrame;
pub use xy_reader_text::{PageItem, PageScene, PositionedGlyph, TextLine};

/// 默认页缓存容量：40 MiB（约可容纳 4 张 1080×2400 RGBA 页图）。
pub const DEFAULT_PAGE_CACHE_BYTES: usize = 40 * 1024 * 1024;

/// 渲染错误。
#[derive(Debug, Clone, Error, PartialEq)]
pub enum RenderError {
    #[error("font data is empty")]
    EmptyFont,
    #[error("invalid scene dimensions: {width}x{height}")]
    InvalidDimensions { width: f32, height: f32 },
    #[error("invalid device pixel ratio: {0}")]
    InvalidDpr(f32),
    #[error("glyph render failed: {0}")]
    GlyphRun(String),
    #[error("renderer produced an invalid RGBA buffer (expected {expected} bytes, got {actual})")]
    InvalidFrame { expected: usize, actual: usize },
}

/// 页面主题（颜色在光栅阶段直接烘焙，切换主题时重绘可见页）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderTheme {
    pub background: [u8; 3],
    pub ink: [u8; 3],
    pub divider: [u8; 3],
    pub image_fill: [u8; 3],
    pub image_stroke: [u8; 3],
}

impl RenderTheme {
    /// 纸张主题（与 S3 / Phase 0 参考像素一致）。
    pub const fn paper() -> Self {
        Self {
            background: [0xF5, 0xEF, 0xE3],
            ink: [0x2B, 0x2B, 0x2B],
            divider: [0x88, 0x88, 0x88],
            image_fill: [0xC9, 0xD7, 0xE6],
            image_stroke: [0x8A, 0xA4, 0xC0],
        }
    }

    /// 护眼（浅米黄）主题。
    pub const fn sepia() -> Self {
        Self {
            background: [0xF2, 0xE8, 0xD5],
            ink: [0x3B, 0x32, 0x2A],
            divider: [0x9A, 0x8B, 0x78],
            image_fill: [0xD8, 0xD2, 0xC2],
            image_stroke: [0x9C, 0x94, 0x82],
        }
    }

    /// 豆沙（暖粉纸面）主题，对应阅读主题索引 3。
    pub const fn bean() -> Self {
        Self {
            background: [0xF0, 0xE2, 0xDC],
            ink: [0x5B, 0x40, 0x3A],
            divider: [0x9A, 0x80, 0x76],
            image_fill: [0xE7, 0xD2, 0xC8],
            image_stroke: [0xB9, 0x94, 0x86],
        }
    }

    /// 深色主题。
    pub const fn dark() -> Self {
        Self {
            background: [0x12, 0x14, 0x17],
            ink: [0xE6, 0xE1, 0xD8],
            divider: [0x55, 0x5C, 0x66],
            image_fill: [0x2A, 0x35, 0x42],
            image_stroke: [0x6A, 0x7F, 0x99],
        }
    }
}

impl Default for RenderTheme {
    fn default() -> Self {
        Self::paper()
    }
}

/// 多字体页光栅器：`PageScene` → RGBA8 页图（`PageFrame`）。
///
/// 槽位 0 为主字体；槽位 1 为系统默认回退字体（未提供时降级到主字体）；
/// 槽位 2 为异常字体诊断（降级到主字体，不丢字）。
pub struct PageRenderer {
    fonts: Vec<FontData>,
    font_bytes: usize,
    /// 复用渲染上下文、字形资源与像素缓冲，避免每页重复分配大块内存与重建字形缓存。
    ctx: Option<RenderContext>,
    resources: Resources,
    pixmap: Option<VelloPixmap>,
    scratch_dims: Option<(u16, u16)>,
}

impl std::fmt::Debug for PageRenderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageRenderer")
            .field("font_count", &self.fonts.len())
            .field("font_bytes", &self.font_bytes)
            .field("scratch_dims", &self.scratch_dims)
            .finish()
    }
}

impl PageRenderer {
    /// 用单份字体字节创建渲染器（兼容单字体场景；字体槽位均使用主字体）。
    pub fn new(font_data: &[u8]) -> Result<Self, RenderError> {
        Self::new_with_fallback(font_data, None)
    }

    /// 用主字体与唯一允许的系统默认回退字体创建渲染器。
    pub fn new_with_fallback(primary: &[u8], fallback: Option<&[u8]>) -> Result<Self, RenderError> {
        if primary.is_empty() {
            return Err(RenderError::EmptyFont);
        }
        let mut fonts = vec![FontData::new(Blob::new(Arc::new(primary.to_vec())), 0)];
        let mut font_bytes = primary.len();
        if let Some(fallback) = fallback.filter(|bytes| !bytes.is_empty()) {
            fonts.push(FontData::new(Blob::new(Arc::new(fallback.to_vec())), 0));
            font_bytes += fallback.len();
        }
        Ok(Self {
            fonts,
            font_bytes,
            ctx: None,
            resources: Resources::new(),
            pixmap: None,
            scratch_dims: None,
        })
    }

    /// 渲染器使用的字体字节总数（供诊断/内存估算）。
    pub fn font_bytes(&self) -> usize {
        self.font_bytes
    }

    /// 渲染器已注册的字体槽位数（单字体为 1，主字体+回退为 2）。
    pub fn font_count(&self) -> usize {
        self.fonts.len()
    }

    /// 把一页场景按逻辑像素（DPR=1）光栅化为 RGBA8 页图。
    pub fn render_scene(
        &mut self,
        scene: &PageScene,
        theme: &RenderTheme,
    ) -> Result<PageFrame, RenderError> {
        self.render_scene_with_dpr(scene, theme, 1.0)
    }

    /// 按设备像素比渲染一页；画布像素为逻辑尺寸 × DPR，字形坐标同比例缩放。
    pub fn render_scene_with_dpr(
        &mut self,
        scene: &PageScene,
        theme: &RenderTheme,
        dpr: f32,
    ) -> Result<PageFrame, RenderError> {
        if !dpr.is_finite() || dpr <= 0.0 {
            return Err(RenderError::InvalidDpr(dpr));
        }
        let (width, height) = page_dimensions(scene.width * dpr, scene.height * dpr)?;
        let width_f = width as f32 / dpr;
        let height_f = height as f32 / dpr;

        if self.scratch_dims != Some((width, height)) {
            self.ctx = Some(RenderContext::new(width, height));
            self.pixmap = Some(VelloPixmap::new(width, height));
            self.scratch_dims = Some((width, height));
        } else if let Some(ctx) = self.ctx.as_mut() {
            ctx.reset();
        }
        let ctx = self.ctx.as_mut().expect("render context initialized");
        let resources = &mut self.resources;

        ctx.set_transform(Affine::scale(dpr as f64));
        ctx.set_paint(vc_color(theme.background));
        ctx.fill_rect(&vello_rect(0.0, 0.0, width_f, height_f));

        for item in &scene.items {
            match item {
                PageItem::Divider(d) => {
                    ctx.set_paint(vc_color(theme.divider));
                    ctx.fill_rect(&vello_rect(
                        d.x,
                        d.y - d.thickness / 2.0,
                        d.width,
                        d.thickness.max(1.0),
                    ));
                }
                PageItem::Image(im) => {
                    ctx.set_paint(vc_color(theme.image_fill));
                    ctx.fill_rect(&vello_rect(im.x, im.y, im.width, im.height));
                    ctx.set_paint(vc_color(theme.image_stroke));
                    // 细边框用四条填充矩形实现（与 S3 原型一致）
                    let t = 1.5f32;
                    ctx.fill_rect(&vello_rect(im.x, im.y, im.width, t));
                    ctx.fill_rect(&vello_rect(im.x, im.y + im.height - t, im.width, t));
                    ctx.fill_rect(&vello_rect(im.x, im.y, t, im.height));
                    ctx.fill_rect(&vello_rect(im.x + im.width - t, im.y, t, im.height));
                }
                PageItem::Line(line) => {
                    ctx.set_paint(vc_color(theme.ink));
                    // 同一行内回退字形可能切换字体，按槽位分组绘制连续段。
                    let mut index = 0usize;
                    while index < line.glyphs.len() {
                        let slot = line.glyphs[index].font_slot as usize;
                        let mut end = index + 1;
                        while end < line.glyphs.len() && line.glyphs[end].font_slot as usize == slot
                        {
                            end += 1;
                        }
                        let glyphs: Vec<VelloGlyph> = line.glyphs[index..end]
                            .iter()
                            .map(|g| VelloGlyph {
                                id: g.glyph_id,
                                x: g.x,
                                y: g.y,
                            })
                            .collect();
                        let font = self.fonts.get(slot).unwrap_or(&self.fonts[0]);
                        ctx.glyph_run(resources, font)
                            .font_size(line.font_size)
                            .hint(true)
                            .fill_glyphs(glyphs.into_iter())
                            .map_err(|e| RenderError::GlyphRun(format!("{e:?}")))?;
                        index = end;
                    }
                }
            }
        }

        let pixmap = self.pixmap.as_mut().expect("pixmap initialized");
        ctx.flush();
        ctx.render(&mut *pixmap, resources);
        let rgba = pixmap.data_as_u8_slice().to_vec();
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(RenderError::InvalidFrame {
                expected,
                actual: rgba.len(),
            });
        }
        Ok(PageFrame {
            width: width as u32,
            height: height as u32,
            rgba,
        })
    }
}

/// 一次性渲染入口：用字体字节创建临时渲染器并渲染一页。
pub fn render_single_page(
    font_data: &[u8],
    scene: &PageScene,
    theme: &RenderTheme,
) -> Result<PageFrame, RenderError> {
    let mut renderer = PageRenderer::new(font_data)?;
    renderer.render_scene(scene, theme)
}

fn page_dimensions(width: f32, height: f32) -> Result<(u16, u16), RenderError> {
    let invalid = |w: f32, h: f32| RenderError::InvalidDimensions {
        width: w,
        height: h,
    };
    if !width.is_finite() || !height.is_finite() {
        return Err(invalid(width, height));
    }
    let w = width.round();
    let h = height.round();
    if !(1.0..=u16::MAX as f32).contains(&w) || !(1.0..=u16::MAX as f32).contains(&h) {
        return Err(invalid(width, height));
    }
    Ok((w as u16, h as u16))
}

fn vc_color(rgb: [u8; 3]) -> VelloColor {
    VelloColor::from_rgba8(rgb[0], rgb[1], rgb[2], 255)
}

fn vello_rect(x: f32, y: f32, w: f32, h: f32) -> VelloRect {
    let (x, y, w, h) = (x as f64, y as f64, w as f64, h as f64);
    VelloRect::new(x, y, x + w, y + h)
}

// ---------------------------------------------------------------------------
// 页面缓存（LRU）
// ---------------------------------------------------------------------------

/// 页面缓存键：场景视觉指纹 + 主题指纹 + 页码 + DPR/字体/繁简上下文。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PageCacheKey {
    pub scene_hash: u64,
    pub theme_hash: u64,
    pub page: usize,
    pub dpr_bits: u32,
    pub font_hash: u64,
    pub script_hash: u64,
}

/// 页图缓存上下文（XY-PLAN-015 §5.3）：除场景/主题外，DPR、实际字体/回退链与繁简身份
/// 也必须参与缓存隔离，避免换字体或切繁简后读到旧页图。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderContextKey {
    pub dpr_millis: u32,
    pub font_hash: u64,
    pub script_hash: u64,
}

impl Default for RenderContextKey {
    fn default() -> Self {
        Self::new(1.0, 0, 0)
    }
}

impl RenderContextKey {
    pub fn new(dpr: f32, font_hash: u64, script_hash: u64) -> Self {
        let normalized = if dpr.is_finite() && dpr > 0.0 {
            dpr
        } else {
            1.0
        };
        Self {
            dpr_millis: (normalized * 1000.0).round().max(1.0) as u32,
            font_hash,
            script_hash,
        }
    }

    pub fn dpr(&self) -> f32 {
        self.dpr_millis as f32 / 1000.0
    }
}

/// 计算场景/主题的基础缓存键（DPR=1、无字体/繁简上下文）。
pub fn cache_key(scene: &PageScene, theme: &RenderTheme) -> PageCacheKey {
    cache_key_with(scene, theme, RenderContextKey::default())
}

/// 计算包含 DPR、字体与繁简身份的完整缓存键。
pub fn cache_key_with(
    scene: &PageScene,
    theme: &RenderTheme,
    context: RenderContextKey,
) -> PageCacheKey {
    PageCacheKey {
        scene_hash: scene_fingerprint(scene),
        theme_hash: theme_fingerprint(theme),
        page: scene.page,
        dpr_bits: context.dpr_millis,
        font_hash: context.font_hash,
        script_hash: context.script_hash,
    }
}

fn fnv_init() -> u64 {
    0xcbf2_9ce4_8422_2325
}

fn fnv_bytes(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

fn fnv_u32(hash: u64, value: u32) -> u64 {
    fnv_bytes(hash, &value.to_le_bytes())
}

fn fnv_u64(hash: u64, value: u64) -> u64 {
    fnv_bytes(hash, &value.to_le_bytes())
}

fn fnv_f32(hash: u64, value: f32) -> u64 {
    fnv_u32(hash, value.to_bits())
}

fn fnv_usize(hash: u64, value: usize) -> u64 {
    fnv_u64(hash, value as u64)
}

/// 页面场景的稳定视觉指纹（不包含 `PageIndex`，只覆盖影响像素的字段）。
pub fn scene_fingerprint(scene: &PageScene) -> u64 {
    let mut h = fnv_init();
    h = fnv_usize(h, scene.page);
    h = fnv_f32(h, scene.width);
    h = fnv_f32(h, scene.height);
    h = fnv_usize(h, scene.items.len());
    for item in &scene.items {
        match item {
            PageItem::Line(line) => {
                h = fnv_bytes(h, b"L");
                h = fnv_usize(h, line.block_idx);
                h = fnv_usize(h, line.line_idx);
                h = fnv_f32(h, line.x);
                h = fnv_f32(h, line.y);
                h = fnv_f32(h, line.width);
                h = fnv_f32(h, line.height);
                h = fnv_f32(h, line.baseline);
                h = fnv_f32(h, line.font_size);
                h = fnv_usize(h, line.start_char);
                h = fnv_usize(h, line.end_char);
                h = fnv_bytes(h, line.text.as_bytes());
                h = fnv_usize(h, line.glyphs.len());
                for g in &line.glyphs {
                    h = fnv_u32(h, g.glyph_id);
                    h = fnv_f32(h, g.x);
                    h = fnv_f32(h, g.y);
                    h = fnv_f32(h, g.advance);
                    h = fnv_u32(h, g.font_slot as u32);
                }
            }
            PageItem::Image(im) => {
                h = fnv_bytes(h, b"I");
                h = fnv_usize(h, im.block_idx);
                h = fnv_bytes(h, im.id.as_bytes());
                h = fnv_f32(h, im.x);
                h = fnv_f32(h, im.y);
                h = fnv_f32(h, im.width);
                h = fnv_f32(h, im.height);
            }
            PageItem::Divider(d) => {
                h = fnv_bytes(h, b"D");
                h = fnv_usize(h, d.block_idx);
                h = fnv_f32(h, d.x);
                h = fnv_f32(h, d.y);
                h = fnv_f32(h, d.width);
                h = fnv_f32(h, d.thickness);
            }
        }
    }
    h
}

/// 主题的稳定指纹。
pub fn theme_fingerprint(theme: &RenderTheme) -> u64 {
    let mut h = fnv_init();
    for rgb in [
        theme.background,
        theme.ink,
        theme.divider,
        theme.image_fill,
        theme.image_stroke,
    ] {
        h = fnv_bytes(h, &rgb);
    }
    h
}

struct CacheEntry {
    frame: PageFrame,
    last_used: u64,
}

/// 按字节容量淘汰的页面 LRU 缓存。
///
/// 默认容量 [`DEFAULT_PAGE_CACHE_BYTES`]（40 MiB，约 4 张 1080×2400 RGBA 页图）。
/// 单页超过容量时不缓存，但仍可通过 [`PageCache::get_or_render`] 返回本次渲染结果。
pub struct PageCache {
    capacity_bytes: usize,
    used_bytes: usize,
    tick: u64,
    entries: HashMap<PageCacheKey, CacheEntry>,
}

impl Default for PageCache {
    fn default() -> Self {
        Self::new(DEFAULT_PAGE_CACHE_BYTES)
    }
}

impl PageCache {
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

    /// 取一页并把该页标记为最近使用；未命中返回 `None`。
    pub fn get(&mut self, key: PageCacheKey) -> Option<&PageFrame> {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        let entry = self.entries.get_mut(&key)?;
        entry.last_used = tick;
        Some(&entry.frame)
    }

    /// 写入一页；若超出容量先淘汰最久未使用的页。单页大于总容量时返回 `false` 且不缓存。
    pub fn insert(&mut self, key: PageCacheKey, frame: PageFrame) -> bool {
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
            CacheEntry {
                frame,
                last_used: tick,
            },
        );
        self.used_bytes += size;
        true
    }

    /// 命中直接返回缓存；未命中调用 `render` 并按容量缓存（单页过大时返回本次渲染结果）。
    pub fn get_or_render<F>(
        &mut self,
        key: PageCacheKey,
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
            // 单页超过缓存容量（或容量为 0）：不缓存，直接返回本次结果。
            return Ok(CachedFrame::Rendered(frame));
        }
        let inserted = self.insert(key, frame);
        debug_assert!(inserted, "frame fits capacity but insert rejected it");
        let entry = self
            .entries
            .get(&key)
            .expect("inserted frame must be present in the cache");
        Ok(CachedFrame::Cached(&entry.frame))
    }

    pub fn remove(&mut self, key: PageCacheKey) -> Option<PageFrame> {
        let entry = self.entries.remove(&key)?;
        self.used_bytes = self.used_bytes.saturating_sub(entry.frame.rgba.len());
        Some(entry.frame)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
    }
}

/// [`PageCache::get_or_render`] 的返回值：命中时为缓存引用，未缓存时为本次渲染的页图。
#[derive(Debug)]
pub enum CachedFrame<'a> {
    Cached(&'a PageFrame),
    Rendered(PageFrame),
}

impl CachedFrame<'_> {
    pub fn as_frame(&self) -> &PageFrame {
        match self {
            CachedFrame::Cached(frame) => frame,
            CachedFrame::Rendered(frame) => frame,
        }
    }

    pub fn is_cached(&self) -> bool {
        matches!(self, CachedFrame::Cached(_))
    }

    pub fn into_frame(self) -> PageFrame {
        match self {
            CachedFrame::Cached(frame) => frame.clone(),
            CachedFrame::Rendered(frame) => frame,
        }
    }
}

impl Deref for CachedFrame<'_> {
    type Target = PageFrame;

    fn deref(&self) -> &Self::Target {
        self.as_frame()
    }
}

// ---------------------------------------------------------------------------
// ReaderSurface 实现
// ---------------------------------------------------------------------------

/// CPU 阅读画面表面：实现 `xy-domain::ReaderSurface`，保存视口、缩放与最近一帧页图。
#[derive(Debug, Clone)]
pub struct CpuReaderSurface {
    width_px: u32,
    height_px: u32,
    scale: f32,
    last_frame: Option<PageFrame>,
    present_count: u64,
}

impl Default for CpuReaderSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl CpuReaderSurface {
    pub fn new() -> Self {
        Self {
            width_px: 0,
            height_px: 0,
            scale: 1.0,
            last_frame: None,
            present_count: 0,
        }
    }

    pub fn with_viewport(width_px: u32, height_px: u32, scale: f32) -> Self {
        Self {
            width_px,
            height_px,
            scale,
            last_frame: None,
            present_count: 0,
        }
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width_px, self.height_px)
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn last_frame(&self) -> Option<&PageFrame> {
        self.last_frame.as_ref()
    }

    pub fn present_count(&self) -> u64 {
        self.present_count
    }
}

impl ReaderSurface for CpuReaderSurface {
    fn resize(&mut self, width_px: u32, height_px: u32, scale: f32) {
        self.width_px = width_px;
        self.height_px = height_px;
        self.scale = scale;
        // 旧页图尺寸已不属于新视口，避免 UI 展示过期内容。
        self.last_frame = None;
    }

    fn present(&mut self, frame: &PageFrame) {
        self.last_frame = Some(frame.clone());
        self.present_count += 1;
    }

    fn clear(&mut self) {
        self.last_frame = None;
    }
}
