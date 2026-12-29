//! 滚动模式瓦片到视口的行拷贝（从 reader_render 拆出，保持迁移文件行数棘轮）。

use crate::reader_render::SCROLL_TILE_HEIGHT;

pub(crate) fn blit_tile_into_viewport(
    tile: &xy_reader_render::PageFrame,
    viewport: &mut [u8],
    out_w: usize,
    out_h: usize,
    tile_top: f32,
    scroll_y: f32,
    viewport_height: f32,
    dpr: f32,
) {
    let visible_top = tile_top.max(scroll_y);
    let visible_bottom = (tile_top + SCROLL_TILE_HEIGHT).min(scroll_y + viewport_height);
    if visible_bottom <= visible_top {
        return;
    }
    let src_row_start = ((visible_top - tile_top) * dpr).round().max(0.0) as usize;
    // 目标行按“相对视口的绝对像素边界”取整，保证相邻瓦片在小数 DPR 下也无缝衔接。
    let dst_row_start = ((visible_top - scroll_y) * dpr).round().max(0.0) as usize;
    let dst_row_end = (((visible_bottom - scroll_y) * dpr).round().max(0.0) as usize).min(out_h);
    let rows = dst_row_end
        .saturating_sub(dst_row_start)
        .min((tile.height as usize).saturating_sub(src_row_start));
    let cols = (tile.width as usize).min(out_w);
    let row_bytes = cols * 4;
    for row in 0..rows {
        let src = (src_row_start + row) * tile.width as usize * 4;
        let dst = (dst_row_start + row) * out_w * 4;
        viewport[dst..dst + row_bytes].copy_from_slice(&tile.rgba[src..src + row_bytes]);
    }
}
