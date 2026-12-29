//! CHAIN-05：把章节图片引用按字符锚点注入 `ChapterDoc`（不改变原文偏移口径）。

use xy_reader_model::ChapterImageRef;

use crate::{Block, ChapterDoc, ImageBox, RichText};

/// 未知宽高比时的固定占位比例（宽:高 = 1:0.6）；排版不产生 0 高度图片。
pub const DEFAULT_IMAGE_RATIO: f32 = 0.6;

fn image_block(image: &ChapterImageRef) -> Block {
    let width_ratio = if image.width_ratio.is_finite() {
        image.width_ratio.clamp(0.05, 1.0)
    } else {
        1.0
    };
    let height_ratio = if image.height_over_width.is_finite() && image.height_over_width > 0.05 {
        image.height_over_width.clamp(0.05, 10.0)
    } else {
        DEFAULT_IMAGE_RATIO
    };
    Block::Image {
        id: image.id.clone(),
        width_ratio,
        height_over_width: height_ratio,
    }
}

/// 构建带图片块的文档与逐块起点表：
/// - 锚点小于当前行末且等于行首 → 插入该行之前；
/// - 锚点等于行末（含行内图片固定口径） → 插入该行之后；
/// - 余下锚点（含章末） → 追加在章末。
/// 图片块本身不占正文字符，`line_starts` 对图片块记录其锚点偏移。
pub fn build_doc_with_images(text: &str, images: &[ChapterImageRef]) -> (ChapterDoc, Vec<usize>) {
    let mut ordered: Vec<&ChapterImageRef> = images.iter().collect();
    ordered.sort_by_key(|image| image.anchor_char);
    let mut blocks = Vec::new();
    let mut line_starts = Vec::new();
    let mut cursor = 0usize;
    let mut line_start = 0usize;
    let mut image_idx = 0usize;
    for line in text.lines() {
        let line_end = line_start + line.chars().count();
        while image_idx < ordered.len() && ordered[image_idx].anchor_char <= line_start {
            let image = ordered[image_idx];
            blocks.push(image_block(image));
            line_starts.push(image.anchor_char);
            image_idx += 1;
        }
        blocks.push(Block::Paragraph(RichText::plain(line)));
        line_starts.push(line_start);
        cursor = line_end;
        while image_idx < ordered.len() && ordered[image_idx].anchor_char <= line_end {
            let image = ordered[image_idx];
            blocks.push(image_block(image));
            line_starts.push(image.anchor_char);
            image_idx += 1;
        }
        line_start = line_end + 1;
    }
    while image_idx < ordered.len() {
        let image = ordered[image_idx];
        blocks.push(image_block(image));
        line_starts.push(image.anchor_char.min(cursor));
        image_idx += 1;
    }
    (ChapterDoc { blocks }, line_starts)
}

#[allow(dead_code)]
fn _keep_image_box_reference(_: ImageBox) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(id: &str, anchor: usize) -> ChapterImageRef {
        ChapterImageRef {
            id: id.into(),
            anchor_char: anchor,
            url: format!("https://example.com/{id}.png"),
            alt: String::new(),
            width_ratio: 0.8,
            height_over_width: 0.5,
            referer: String::new(),
            headers: Vec::new(),
            decode_kind: String::new(),
        }
    }

    fn labels(doc: &ChapterDoc) -> Vec<String> {
        doc.blocks
            .iter()
            .filter_map(|block| match block {
                Block::Paragraph(text) => Some(format!("p:{}", text.text())),
                Block::Image { id, .. } => Some(format!("i:{id}")),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn anchors_place_images_before_after_lines_and_at_end() {
        let text = "第一行\n第二行";
        let images = vec![
            image("after-line1", 3),
            image("end", 99),
            image("before-line2", 4),
            image("start", 0),
        ];
        let (doc, starts) = build_doc_with_images(text, &images);
        assert_eq!(
            labels(&doc),
            vec![
                "i:start",
                "p:第一行",
                "i:after-line1",
                "i:before-line2",
                "p:第二行",
                "i:end"
            ]
        );
        assert_eq!(starts, vec![0, 0, 3, 4, 4, 7]);
        match &doc.blocks[0] {
            Block::Image {
                width_ratio,
                height_over_width,
                ..
            } => {
                assert!((width_ratio - 0.8).abs() < 1e-6);
                assert!((height_over_width - 0.5).abs() < 1e-6);
            }
            other => panic!("expected image block, got {other:?}"),
        }
    }

    #[test]
    fn invalid_dimensions_fall_back_to_default_ratio() {
        let mut ref_image = image("x", 0);
        ref_image.width_ratio = f32::NAN;
        ref_image.height_over_width = 0.0;
        let (doc, _) = build_doc_with_images("正文", &[ref_image]);
        match &doc.blocks[0] {
            Block::Image {
                width_ratio,
                height_over_width,
                ..
            } => {
                assert_eq!(*width_ratio, 1.0);
                assert_eq!(*height_over_width, DEFAULT_IMAGE_RATIO);
            }
            other => panic!("expected image block, got {other:?}"),
        }
    }
}
