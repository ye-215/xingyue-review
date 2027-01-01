//! 封面后台解码后的降采样（XY-PLAN-035 P1-2）：不新增图像依赖，按最大边 720 像素做双线性缩放，
//! 降低 UI 线程 Image 构造与内存缓存占用；原始封面文件与落盘缓存不变，详情/发现/书架共用同一份缓存图。

use slint::{Rgba8Pixel, SharedPixelBuffer};

/// 内存封面图最大边（像素）。书架卡片约 312×504、发现网格约 264×352，720 为 2× 以上显示尺寸。
pub(super) const COVER_MAX_EDGE: u32 = 720;

pub(super) type CoverPixels = SharedPixelBuffer<Rgba8Pixel>;

/// 超过最大边时等比缩小，否则原样返回（零拷贝移动）。
pub(super) fn downscale_cover(src: CoverPixels) -> CoverPixels {
    let (width, height) = (src.width(), src.height());
    let max_edge = width.max(height);
    if width == 0 || height == 0 || max_edge <= COVER_MAX_EDGE {
        return src;
    }
    downscale_bilinear(&src, COVER_MAX_EDGE)
}

fn downscale_bilinear(src: &CoverPixels, max_edge: u32) -> CoverPixels {
    let (w, h) = (src.width(), src.height());
    let scale = max_edge as f32 / w.max(h) as f32;
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    let source = src.as_bytes();
    let mut dst = CoverPixels::new(nw, nh);
    let dst_bytes = dst.make_mut_bytes();
    let stride = w as usize * 4;
    for y in 0..nh as usize {
        let sy = ((y as f32 + 0.5) * h as f32 / nh as f32 - 0.5).clamp(0.0, (h - 1) as f32);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(h as usize - 1);
        let fy = sy - y0 as f32;
        for x in 0..nw as usize {
            let sx = ((x as f32 + 0.5) * w as f32 / nw as f32 - 0.5).clamp(0.0, (w - 1) as f32);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(w as usize - 1);
            let fx = sx - x0 as f32;
            let out = &mut dst_bytes[(y * nw as usize + x) * 4..][..4];
            for (channel, slot) in out.iter_mut().enumerate() {
                let p00 = source[y0 * stride + x0 * 4 + channel] as f32;
                let p10 = source[y0 * stride + x1 * 4 + channel] as f32;
                let p01 = source[y1 * stride + x0 * 4 + channel] as f32;
                let p11 = source[y1 * stride + x1 * 4 + channel] as f32;
                let top = p00 + (p10 - p00) * fx;
                let bottom = p01 + (p11 - p01) * fx;
                *slot = (top + (bottom - top) * fy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_cover_keeps_original_size() {
        let src = CoverPixels::new(40, 60);
        let out = downscale_cover(src);
        assert_eq!((out.width(), out.height()), (40, 60));
    }

    #[test]
    fn large_cover_is_downscaled_preserving_aspect_and_color() {
        let mut src = CoverPixels::new(1440, 2880);
        for pixel in src.make_mut_bytes().chunks_exact_mut(4) {
            pixel.copy_from_slice(&[200, 100, 50, 255]);
        }
        let out = downscale_cover(src);
        assert_eq!((out.width(), out.height()), (360, 720));
        for pixel in out.as_bytes().chunks_exact(4) {
            assert_eq!(pixel, [200, 100, 50, 255]);
        }
    }
}
