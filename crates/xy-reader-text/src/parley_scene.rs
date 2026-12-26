//! Parley 页对象与页场景收尾（XY-PLAN-015 Phase 4）。

use crate::fonts::FontFingerprint;
use crate::{Anchor, LayoutOptions, LayoutResult, PageIndex, PageItem, PageScene};

pub(crate) struct Page {
    pub(crate) index: PageIndex,
    pub(crate) items: Vec<PageItem>,
}

impl Page {
    pub(crate) fn new(y_start: f32) -> Self {
        Self {
            index: PageIndex {
                page: 0,
                first: Anchor::new(0, 0),
                last: Anchor::new(0, 0),
                line_count: 0,
                y_start,
                y_end: y_start,
            },
            items: Vec::new(),
        }
    }
}

pub(crate) fn finish_into_layout_result(
    pages: Vec<Page>,
    opts: &LayoutOptions,
    resolved_fonts: Vec<FontFingerprint>,
    fallback_chain: Vec<FontFingerprint>,
    missing_glyphs: usize,
) -> LayoutResult {
    let mut page_indices = Vec::with_capacity(pages.len());
    let mut scenes = Vec::with_capacity(pages.len());
    for (i, page) in pages.into_iter().enumerate() {
        let mut index = page.index;
        index.page = i;
        page_indices.push(index);
        scenes.push(PageScene {
            page: i,
            width: opts.viewport.0,
            height: opts.viewport.1,
            items: page.items,
        });
    }
    LayoutResult {
        pages: page_indices,
        scenes,
        resolved_fonts,
        fallback_chain,
        missing_glyphs,
    }
}
