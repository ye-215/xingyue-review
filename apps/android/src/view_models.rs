//! 核心 ViewModel 到 Slint 模型类型的纯转换层，供桌面端与 Android 共用。

use crate::*;
use std::collections::HashSet;

pub(crate) fn page_frame_to_slint(frame: &PageFrame) -> slint::Image {
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(frame.width, frame.height);
    let dst = buffer.make_mut_bytes();
    if dst.len() == frame.rgba.len() {
        dst.copy_from_slice(&frame.rgba);
    }
    slint::Image::from_rgba8(buffer)
}

pub(crate) fn first_char(s: &str) -> String {
    s.chars()
        .find(|c| !c.is_whitespace())
        .map(|c| c.to_string())
        .unwrap_or_else(|| "书".to_string())
}

pub(crate) fn author_from_subtitle(subtitle: &str) -> String {
    subtitle
        .rsplit(" · ")
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

pub(crate) fn empty_book_item() -> BookItem {
    BookItem {
        id: 0,
        title: "".into(),
        author: "".into(),
        subtitle: "".into(),
        progress: "".into(),
        cover: "".into(),
        unread: 0,
        selected: false,
    }
}

pub(crate) fn to_book_items(books: Vec<ShelfBook>, selected: &HashSet<i64>) -> Vec<BookItem> {
    books
        .into_iter()
        .map(|b| BookItem {
            id: b.id as i32,
            title: b.title.clone().into(),
            author: author_from_subtitle(&b.subtitle).into(),
            subtitle: b.subtitle.into(),
            progress: b.progress.into(),
            cover: first_char(&b.title).into(),
            unread: b.unread,
            selected: selected.contains(&b.id),
        })
        .collect()
}

pub(crate) fn to_shelf_rows(books: &[BookItem], columns: i32) -> Vec<ShelfRow> {
    let cols = columns.clamp(2, 4) as usize;
    books
        .chunks(cols)
        .map(|chunk| {
            let mut it = chunk.iter().cloned();
            ShelfRow {
                count: chunk.len() as i32,
                c0: it.next().unwrap_or_else(empty_book_item),
                c1: it.next().unwrap_or_else(empty_book_item),
                c2: it.next().unwrap_or_else(empty_book_item),
                c3: it.next().unwrap_or_else(empty_book_item),
            }
        })
        .collect()
}

pub(crate) fn to_source_items(sources: Vec<SourceItemView>) -> Vec<SourceItem> {
    sources
        .into_iter()
        .map(|s| SourceItem {
            url: s.url.into(),
            name: s.name.into(),
            subtitle: s.subtitle.into(),
            enabled: s.enabled,
        })
        .collect()
}

pub(crate) fn to_search_items(report: &SearchReport) -> Vec<SearchItem> {
    report
        .items
        .iter()
        .map(|item| SearchItem {
            title: item.title.clone().into(),
            subtitle: item.subtitle.clone().into(),
            book_url: item.book_url.clone().into(),
            source_url: item.source_url.clone().into(),
            intro: item.intro.clone().into(),
        })
        .collect()
}

pub(crate) fn to_search_item_views(items: &[SearchItemView]) -> Vec<SearchItem> {
    items
        .iter()
        .map(|item| SearchItem {
            title: item.title.clone().into(),
            subtitle: item.subtitle.clone().into(),
            book_url: item.book_url.clone().into(),
            source_url: item.source_url.clone().into(),
            intro: item.intro.clone().into(),
        })
        .collect()
}

pub(crate) fn to_explore_models(
    sources: Vec<(ExploreSourceView, bool)>,
) -> (Vec<ExploreSourceItem>, Vec<ExploreCategoryItem>) {
    let mut cats = Vec::new();
    let items = sources
        .into_iter()
        .map(|(s, expanded)| {
            let count = s.categories.len() as i32;
            let rows = ((s.categories.len() as i32) + 2) / 3;
            if expanded {
                for (i, c) in s.categories.iter().enumerate() {
                    cats.push(ExploreCategoryItem {
                        source_url: s.url.clone().into(),
                        idx: c.idx as i32,
                        title: c.title.clone().into(),
                        row: (i / 3) as i32,
                        col: (i % 3) as i32,
                    });
                }
            }
            ExploreSourceItem {
                url: s.url.into(),
                name: s.name.into(),
                subtitle: s.subtitle.into(),
                badges: s.badges.into(),
                expanded,
                failed: s.failed,
                category_count: count,
                category_rows: rows,
            }
        })
        .collect();
    (items, cats)
}

pub(crate) fn to_subscribe_items(subs: Vec<xy_storage::SubscriptionView>) -> Vec<SubscribeItem> {
    subs.into_iter()
        .enumerate()
        .map(|(i, s)| {
            let failed = s.enabled && !s.last_status.is_empty() && s.last_status != "ok";
            let subtitle = if !s.enabled {
                "已停用".to_string()
            } else if failed {
                let detail = if s.last_error.trim().is_empty() { &s.last_status } else { &s.last_error };
                format!("刷新失败：{}", detail.chars().take(28).collect::<String>())
            } else if s.last_status.is_empty() {
                format!("{} 篇 · {} 未读", s.article_count, s.unread_count)
            } else {
                format!("{} 篇 · {} 未读", s.article_count, s.unread_count)
            };
            SubscribeItem {
                feed_id: s.feed_id as i32,
                title: if s.title.trim().is_empty() { s.url.clone() } else { s.title.clone() }.into(),
                subtitle: subtitle.into(),
                group: s.group_name.clone().into(),
                unread: s.unread_count as i32,
                total: s.article_count as i32,
                starred: s.starred,
                failed,
                row: (i / 2) as i32,
                col: (i % 2) as i32,
            }
        })
        .collect()
}

pub(crate) fn to_scope_items(scopes: &[(String, String)]) -> Vec<ScopeItem> {
    scopes
        .iter()
        .map(|(url, name)| ScopeItem {
            key: url.clone().into(),
            name: name.clone().into(),
        })
        .collect()
}

pub(crate) fn to_hit_items(hits: &[BookSearchHit]) -> Vec<HitItem> {
    hits.iter()
        .map(|hit| HitItem {
            chapter: hit.chapter_idx as i32,
            offset: hit.char_offset as i32,
            title: format!("第 {} 章 · {}", hit.chapter_idx + 1, hit.chapter_title).into(),
            snippet: hit.snippet.clone().into(),
        })
        .collect()
}

