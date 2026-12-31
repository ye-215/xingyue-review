use crate::*;
use std::collections::BTreeSet;
use xy_reader_app::{BookSummary, BOOK_PIN_BASE};

/// 把一本书架书籍投影为三行卡片/多列列表所需的展示字段。
pub(crate) fn project_shelf_book(
    state: &mut AppState,
    book: &BookSummary,
    index: usize,
    show_covers: bool,
    selected: &BTreeSet<String>,
) -> ShelfBookItem {
    let info = state
        .host
        .bookshelf()
        .preview_shelf_book_info(&book.id)
        .ok();
    let current_chapter = info
        .as_ref()
        .and_then(|item| item.progress_chapter_title.clone())
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(
            || match info.as_ref().and_then(|item| item.current_chapter_index) {
                Some(chapter_index) => format!("第{}章", chapter_index.max(0) + 1),
                None => "未开始".to_string(),
            },
        );
    let latest_chapter = book
        .latest_chapter_title
        .clone()
        .filter(|title| !title.trim().is_empty())
        .or_else(|| {
            info.as_ref()
                .and_then(|item| item.latest_chapter_title.clone())
        })
        .unwrap_or_else(|| {
            if book.total_chapter_count > 0 {
                format!("第{}章", book.total_chapter_count)
            } else {
                "暂无章节".to_string()
            }
        });
    let update_count = match (
        info.as_ref().and_then(|item| item.current_chapter_index),
        book.total_chapter_count,
    ) {
        (Some(chapter_index), total) if total > 0 => {
            (total - 1 - chapter_index).clamp(0, 9999) as i32
        }
        _ => 0,
    };
    let cover_image =
        shelf_covers::cover_image(state, book.cover_url.as_deref().unwrap_or(""), show_covers);
    ShelfBookItem {
        index: index as i32,
        title: book.name.clone().into(),
        author: book.author.clone().into(),
        cover_url: book.cover_url.clone().unwrap_or_default().into(),
        cover_image,
        subtitle: format!(
            "{}{} 章 · {}",
            if !show_covers && book.manual_order >= BOOK_PIN_BASE {
                "已置顶 · "
            } else {
                ""
            },
            book.total_chapter_count,
            book.source_name
        )
        .into(),
        current_chapter: current_chapter.into(),
        latest_chapter: latest_chapter.into(),
        update_count,
        pinned: book.manual_order >= BOOK_PIN_BASE,
        selected: selected.contains(&book.id),
    }
}
