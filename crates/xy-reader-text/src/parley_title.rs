//! 章首标题来源决议与标题几何辅助（XY-PLAN-015 Phase 4）。
//!
//! 规则：目录标题优先（空标题兜底“未命名章节”）；正文首行与目录标题规范化后
//! 相同则把该行视为标题块（不占额外锚点/不再合成）；文档首块已是 Heading 时直接
//! 复用为章首标题；否则生成不占正文锚点的合成标题。

use crate::{Block, ChapterDoc, LayoutOptions};

const FALLBACK_TITLE: &str = "未命名章节";

pub(crate) struct TitlePlan {
    /// 文档第 0 块是否被当作章首标题块（正文首行去重或已有 Heading）。
    pub first_block_is_title: bool,
    /// 需要合成的不占锚点标题文本；`None` 表示不合成。
    pub synthetic: Option<String>,
}

pub(crate) fn plan_chapter_title(doc: &ChapterDoc, chapter_title: Option<&str>) -> TitlePlan {
    let requested = chapter_title.map(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            FALLBACK_TITLE.to_string()
        } else {
            trimmed.to_string()
        }
    });
    let first_is_heading = matches!(doc.blocks.first(), Some(Block::Heading { .. }));
    let first_is_dedup = requested.as_ref().is_some_and(|title| {
        matches!(doc.blocks.first(), Some(Block::Paragraph(rich))
            if normalize_title(&rich.text()) == normalize_title(title))
    });
    let first_block_is_title = first_is_heading || first_is_dedup;
    let synthetic = if first_block_is_title {
        None
    } else {
        requested
    };
    TitlePlan {
        first_block_is_title,
        synthetic,
    }
}

fn normalize_title(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(crate) fn heading_font_size(level: u8, opts: &LayoutOptions) -> f32 {
    let scale = opts.heading_scale * (1.5 - 0.12 * level.saturating_sub(1) as f32).max(1.0);
    opts.font_size_px * scale
}

/// P2 标题不落页尾的“下一块最小高度”：段落/标题取首行行高，图片取高，分隔线 24px。
pub(crate) fn next_block_min_height(doc: &ChapterDoc, idx: usize, opts: &LayoutOptions) -> f32 {
    match doc.blocks.get(idx) {
        Some(Block::Paragraph(_)) => opts.font_size_px * opts.line_height,
        Some(Block::Heading { level, .. }) => heading_font_size(*level, opts) * opts.line_height,
        Some(Block::Image {
            width_ratio,
            height_over_width,
            ..
        }) => {
            let (_, _, w, h) = opts.content_rect();
            crate::parley_pages::fit_image_size(w, h, *width_ratio, *height_over_width).1
        }
        Some(Block::Divider) => 24.0,
        None => 0.0,
    }
}
