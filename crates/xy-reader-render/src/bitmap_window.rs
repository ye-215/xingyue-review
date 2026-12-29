//! 分页位图窗口（XY-PLAN-025 §7.2）。
//!
//! 只保留当前页原图 + 上一页/下一页各 1 张 0.5× 线性尺寸缩略图；翻页时旧原图降采样为
//! 缩略图后释放，新页可用缩略图占位再升级原图；快速翻页以 generation 丢弃过期渲染结果。
//! 不落盘、不跨会话保留，分页与滚动切换由壳层调用 [`PagedBitmapCache::clear`] 互斥清理。

use std::collections::HashMap;
use std::sync::Arc;

use crate::{PageCacheKey, PageFrame, DEFAULT_PAGE_CACHE_BYTES};

/// 以 `Arc` 共享像素缓冲的页图；缓存、壳层投影共享同一份 RGBA 字节，不重复复制。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedPageFrame {
    pub width: u32,
    pub height: u32,
    /// 共享像素缓冲；从 `PageFrame` 转移时 `Arc::new(vec)` 不复制像素。
    pub rgba: Arc<Vec<u8>>,
}

impl SharedPageFrame {
    pub fn from_page_frame(frame: PageFrame) -> Self {
        Self {
            width: frame.width,
            height: frame.height,
            rgba: Arc::new(frame.rgba),
        }
    }

    pub fn byte_len(&self) -> usize {
        self.rgba.len()
    }

    /// 0.5× 线性尺寸低 DPR 缩略页（宽高各减半、最小 1×1），2×2 盒式平均降采样。
    pub fn downsample_half(&self) -> Self {
        let width = (self.width / 2).max(1);
        let height = (self.height / 2).max(1);
        let mut rgba = vec![0u8; width as usize * height as usize * 4];
        if self.width == 0 || self.height == 0 || self.rgba.len() < 4 {
            return Self {
                width,
                height,
                rgba: Arc::new(rgba),
            };
        }
        let src_w = self.width as usize;
        let src_h = self.height as usize;
        for y in 0..height as usize {
            let y0 = (y * 2).min(src_h.saturating_sub(1));
            let y1 = (y * 2 + 1).min(src_h.saturating_sub(1));
            for x in 0..width as usize {
                let x0 = (x * 2).min(src_w.saturating_sub(1));
                let x1 = (x * 2 + 1).min(src_w.saturating_sub(1));
                let dst = (y * width as usize + x) * 4;
                for channel in 0..4 {
                    let mut sum = 0u32;
                    for (sy, sx) in [(y0, x0), (y0, x1), (y1, x0), (y1, x1)] {
                        let idx = (sy * src_w + sx) * 4 + channel;
                        sum += u32::from(self.rgba.get(idx).copied().unwrap_or(255));
                    }
                    rgba[dst + channel] = (sum / 4) as u8;
                }
            }
        }
        Self {
            width,
            height,
            rgba: Arc::new(rgba),
        }
    }
}

/// 分页位图窗口缓存：当前页原图 + 前后各一张缩略页，按字节软上限回收缩略页。
pub struct PagedBitmapCache {
    capacity_bytes: usize,
    used_bytes: usize,
    generation: u64,
    current_key: Option<PageCacheKey>,
    current: Option<SharedPageFrame>,
    /// 双页视图的第二张当前原图（右页）；单页窗口恒为 None。
    secondary_key: Option<PageCacheKey>,
    secondary: Option<SharedPageFrame>,
    thumbnails: HashMap<PageCacheKey, SharedPageFrame>,
}

impl Default for PagedBitmapCache {
    fn default() -> Self {
        Self::new(DEFAULT_PAGE_CACHE_BYTES)
    }
}

impl PagedBitmapCache {
    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            capacity_bytes,
            used_bytes: 0,
            generation: 0,
            current_key: None,
            current: None,
            secondary_key: None,
            secondary: None,
            thumbnails: HashMap::new(),
        }
    }

    pub fn capacity_bytes(&self) -> usize {
        self.capacity_bytes
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn len(&self) -> usize {
        usize::from(self.current.is_some())
            + usize::from(self.secondary.is_some())
            + self.thumbnails.len()
    }

    pub fn is_empty(&self) -> bool {
        self.current.is_none() && self.secondary.is_none() && self.thumbnails.is_empty()
    }

    /// 双页窗口当前保留的页键（左页, 可选右页）。
    pub fn window_keys(&self) -> (Option<PageCacheKey>, Option<PageCacheKey>) {
        (self.current_key, self.secondary_key)
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn current_key(&self) -> Option<PageCacheKey> {
        self.current_key
    }

    /// 切换到当前页：窗口滑动立即淘汰非相邻缩略页；旧原图在相邻时降采样为缩略页后释放。
    /// 返回新的 generation；快速翻页的旧渲染结果因 generation 不一致会被 [`Self::insert_full`] 丢弃。
    pub fn set_window(&mut self, key: PageCacheKey) -> u64 {
        self.set_window_pair(key, None)
    }

    /// 双页视图设置当前跨页窗口：左页 + 可选右页两张原图；generation 在跨页变化时递增。
    ///
    /// 旧原图任一与新窗口页距 ≤1 时降采样为缩略页（相邻跨页占位），其余立即释放；
    /// 预算沿用既有上限，超预算先淘汰最远缩略页。
    pub fn set_window_pair(&mut self, left: PageCacheKey, right: Option<PageCacheKey>) -> u64 {
        if self.current_key == Some(left) && self.secondary_key == right {
            return self.generation;
        }
        self.generation = self.generation.wrapping_add(1);
        let new_pages: Vec<isize> = std::iter::once(left.page as isize)
            .chain(right.map(|key| key.page as isize))
            .collect();
        let mut old = Vec::new();
        if let (Some(key), Some(frame)) = (self.current_key.take(), self.current.take()) {
            self.used_bytes = self.used_bytes.saturating_sub(frame.byte_len());
            old.push((key, frame));
        }
        if let (Some(key), Some(frame)) = (self.secondary_key.take(), self.secondary.take()) {
            self.used_bytes = self.used_bytes.saturating_sub(frame.byte_len());
            old.push((key, frame));
        }
        let mut carry_left: Option<SharedPageFrame> = None;
        let mut carry_right: Option<SharedPageFrame> = None;
        for (key, frame) in old {
            if key == left {
                carry_left = Some(frame);
            } else if right == Some(key) {
                carry_right = Some(frame);
            } else if new_pages
                .iter()
                .any(|page| key.page.abs_diff(*page as usize) == 1)
            {
                self.store_thumbnail(key, frame.downsample_half());
            }
        }
        let stale: Vec<PageCacheKey> = self
            .thumbnails
            .keys()
            .copied()
            .filter(|thumb| {
                new_pages
                    .iter()
                    .all(|page| thumb.page.abs_diff(*page as usize) > 1)
            })
            .collect();
        for thumb_key in stale {
            if let Some(frame) = self.thumbnails.remove(&thumb_key) {
                self.used_bytes = self.used_bytes.saturating_sub(frame.byte_len());
            }
        }
        self.current_key = Some(left);
        self.secondary_key = right;
        if let Some(frame) = carry_left {
            self.used_bytes += frame.byte_len();
            self.current = Some(frame);
        }
        if let Some(frame) = carry_right {
            self.used_bytes += frame.byte_len();
            self.secondary = Some(frame);
        }
        self.evict_thumbnails_to_budget();
        self.generation
    }

    /// 查询当前页原图（共享 Arc，不复制像素）。
    pub fn full(&self, key: PageCacheKey) -> Option<SharedPageFrame> {
        if self.current_key == Some(key) {
            self.current.clone()
        } else if self.secondary_key == Some(key) {
            self.secondary.clone()
        } else {
            None
        }
    }

    /// 查询缩略页（可作为新页原图渲染完成前的占位）。
    pub fn thumbnail(&self, key: PageCacheKey) -> Option<SharedPageFrame> {
        self.thumbnails.get(&key).cloned()
    }

    /// 写入当前页原图；generation 过期、key 非当前页或单页超容量时丢弃并返回 `false`。
    pub fn insert_full(
        &mut self,
        key: PageCacheKey,
        generation: u64,
        frame: SharedPageFrame,
    ) -> bool {
        if generation != self.generation {
            return false;
        }
        let size = frame.byte_len();
        if size > self.capacity_bytes {
            return false;
        }
        if self.current_key == Some(key) {
            if let Some(old) = self.current.replace(frame) {
                self.used_bytes = self.used_bytes.saturating_sub(old.byte_len());
            }
        } else if self.secondary_key == Some(key) {
            if let Some(old) = self.secondary.replace(frame) {
                self.used_bytes = self.used_bytes.saturating_sub(old.byte_len());
            }
        } else {
            return false;
        }
        if let Some(old_thumb) = self.thumbnails.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(old_thumb.byte_len());
        }
        self.used_bytes += size;
        self.evict_thumbnails_to_budget();
        true
    }

    /// 清空全部位图并递增 generation，使在途渲染结果全部失效（切章/切书/退出/清缓存/切模式）。
    pub fn clear(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.current_key = None;
        self.current = None;
        self.secondary_key = None;
        self.secondary = None;
        self.thumbnails.clear();
        self.used_bytes = 0;
    }

    fn store_thumbnail(&mut self, key: PageCacheKey, frame: SharedPageFrame) {
        if let Some(old) = self.thumbnails.insert(key, frame) {
            self.used_bytes = self.used_bytes.saturating_sub(old.byte_len());
        }
        if let Some(new) = self.thumbnails.get(&key) {
            self.used_bytes += new.byte_len();
        }
    }

    fn evict_thumbnails_to_budget(&mut self) {
        while self.used_bytes > self.capacity_bytes {
            let window_pages: Vec<isize> = [self.current_key, self.secondary_key]
                .into_iter()
                .flatten()
                .map(|key| key.page as isize)
                .collect();
            let Some(evict_key) = self.thumbnails.keys().copied().max_by_key(|key| {
                window_pages
                    .iter()
                    .map(|page| (key.page as isize - *page).unsigned_abs())
                    .min()
                    .unwrap_or(0)
            }) else {
                break;
            };
            if let Some(frame) = self.thumbnails.remove(&evict_key) {
                self.used_bytes = self.used_bytes.saturating_sub(frame.byte_len());
            }
        }
    }
}

#[cfg(test)]
#[path = "bitmap_window_tests.rs"]
mod tests;
