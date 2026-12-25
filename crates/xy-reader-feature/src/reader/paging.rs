use xy_reader_core::{ChapterContent, ChapterLayout};

/// 从排版页范围与正文字符偏移切片出当前页文本。
pub(super) fn page_text(
    content: Option<&ChapterContent>,
    layout: Option<&ChapterLayout>,
    page: usize,
) -> String {
    let Some(span) = layout.and_then(|layout| layout.page_span(page)) else {
        return String::new();
    };
    let Some(content) = content else {
        return String::new();
    };
    content
        .text
        .chars()
        .skip(span.start_offset.max(0) as usize)
        .take((span.end_offset - span.start_offset).max(0) as usize)
        .collect()
}
