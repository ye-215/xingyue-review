//! CHAIN-05 页图图片层：已解码 PNG 资源按 `PageItem::Image` 矩形等比 contain 合成；
//! 缺失/未加载时保留渲染器绘制的纸墨占位，场景 id 叠加资源哈希隔离页图缓存。

use std::collections::HashMap;

use xy_reader_text::{PageItem, PageScene};

use crate::RgbaImageAsset;

#[derive(Default)]
pub struct ImageSceneLayer {
    assets: HashMap<String, RgbaImageAsset>,
}

impl ImageSceneLayer {
    pub fn set_assets(&mut self, assets: HashMap<String, RgbaImageAsset>) {
        self.assets = assets;
    }

    pub fn clear(&mut self) {
        self.assets.clear();
    }

    pub fn len(&self) -> usize {
        self.assets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }

    /// 复制场景并给每个图片块 id 追加资源哈希（未加载为 `missing`），使页图/瓦片缓存键含资源指纹。
    pub fn decorate_scene(&self, scene: &PageScene) -> PageScene {
        let mut decorated = scene.clone();
        for item in &mut decorated.items {
            if let PageItem::Image(image) = item {
                let suffix = self
                    .assets
                    .get(&image.id)
                    .map(|asset| asset.content_hash.as_str())
                    .unwrap_or("missing");
                image.id = format!("{}@{}", image.id, suffix);
            }
        }
        decorated
    }

    /// 处理后的场景 item id 带 `@hash`，查找资源时按 `@` 前缀回退原始 id。
    fn lookup(&self, decorated_id: &str) -> Option<&RgbaImageAsset> {
        if let Some(asset) = self.assets.get(decorated_id) {
            return Some(asset);
        }
        let base = decorated_id.split('@').next().unwrap_or(decorated_id);
        self.assets.get(base)
    }

    /// 将场景中的已解码图片合成到 RGBA 页图/瓦片（`origin_y_logical` 为场景顶边在输出中的逻辑 y）。
    #[allow(clippy::too_many_arguments)]
    pub fn composite_into(
        &self,
        scene: &PageScene,
        rgba: &mut [u8],
        out_w: u32,
        out_h: u32,
        origin_y_logical: f32,
        dpr: f32,
    ) {
        if self.assets.is_empty() || rgba.len() != (out_w as usize) * (out_h as usize) * 4 {
            return;
        }
        for item in &scene.items {
            let PageItem::Image(image) = item else {
                continue;
            };
            let Some(asset) = self.lookup(&image.id) else {
                continue;
            };
            if asset.width == 0
                || asset.height == 0
                || asset.rgba.len() != (asset.width * asset.height * 4) as usize
            {
                continue;
            }
            let box_x = image.x * dpr;
            let box_y = (origin_y_logical + image.y) * dpr;
            let box_w = image.width * dpr;
            let box_h = image.height * dpr;
            if box_w <= 0.5 || box_h <= 0.5 {
                continue;
            }
            let scale = (box_w / asset.width as f32).min(box_h / asset.height as f32);
            let draw_w = asset.width as f32 * scale;
            let draw_h = asset.height as f32 * scale;
            let dx = box_x + (box_w - draw_w) / 2.0;
            let dy = box_y + (box_h - draw_h) / 2.0;
            let dst_x0 = dx.floor().max(0.0) as i32;
            let dst_y0 = dy.floor().max(0.0) as i32;
            let dst_x1 = (dx + draw_w).ceil().min(out_w as f32) as i32;
            let dst_y1 = (dy + draw_h).ceil().min(out_h as f32) as i32;
            for py in dst_y0..dst_y1 {
                let sy = (((py as f32 + 0.5 - dy) / scale).floor() as i32)
                    .clamp(0, asset.height as i32 - 1) as u32;
                for px in dst_x0..dst_x1 {
                    let sx = (((px as f32 + 0.5 - dx) / scale).floor() as i32)
                        .clamp(0, asset.width as i32 - 1) as u32;
                    let src_idx = ((sy * asset.width + sx) * 4) as usize;
                    let a = u32::from(asset.rgba[src_idx + 3]);
                    if a == 0 {
                        continue;
                    }
                    let dst_idx = ((py as u32 * out_w + px as u32) * 4) as usize;
                    let inv = 255 - a;
                    for channel in 0..3 {
                        let src = u32::from(asset.rgba[src_idx + channel]);
                        let dst = u32::from(rgba[dst_idx + channel]);
                        rgba[dst_idx + channel] = ((src * a + dst * inv + 127) / 255) as u8;
                    }
                    rgba[dst_idx + 3] = 255;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xy_reader_text::ImageBox;

    #[test]
    fn composites_asset_contain_and_keeps_placeholder_when_missing() {
        let scene = PageScene {
            page: 0,
            width: 4.0,
            height: 4.0,
            items: vec![PageItem::Image(ImageBox {
                block_idx: 0,
                id: "img-1".into(),
                x: 1.0,
                y: 1.0,
                width: 2.0,
                height: 2.0,
            })],
        };
        let mut layer = ImageSceneLayer::default();
        layer.set_assets(HashMap::from([(
            "img-1".into(),
            RgbaImageAsset {
                width: 1,
                height: 1,
                rgba: vec![255, 0, 0, 255],
                content_hash: "abc".into(),
            },
        )]));
        let decorated = layer.decorate_scene(&scene);
        assert_eq!(
            match &decorated.items[0] {
                PageItem::Image(im) => im.id.as_str(),
                _ => "",
            },
            "img-1@abc"
        );
        let mut rgba = vec![0u8; 4 * 4 * 4];
        layer.composite_into(&decorated, &mut rgba, 4, 4, 0.0, 1.0);
        let center = ((2 * 4 + 2) * 4) as usize;
        assert_eq!(&rgba[center..center + 4], &[255, 0, 0, 255]);
        let outside = ((0 * 4 + 0) * 4) as usize;
        assert_eq!(&rgba[outside..outside + 4], &[0, 0, 0, 0]);
        layer.clear();
        let mut placeholder = vec![10u8; 4 * 4 * 4];
        layer.composite_into(&scene, &mut placeholder, 4, 4, 0.0, 1.0);
        assert!(placeholder.iter().all(|&v| v == 10));
    }
}
