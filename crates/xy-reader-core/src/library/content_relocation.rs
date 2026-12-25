use crate::library::{Bookmark, Chapter, ReadingAnchor, ReadingProgress};

/// 换源 / 重新导入后，为旧阅读位置在新目录中寻找落点：
/// 章节标题精确匹配优先；无法匹配时按旧章节序号 clamp 到合法范围。
fn target_chapter<'a>(chapters: &'a [Chapter], old_title: &str, old_index: i64) -> &'a Chapter {
    let title = old_title.trim();
    if !title.is_empty() {
        if let Some(chapter) = chapters
            .iter()
            .find(|chapter| !chapter.is_volume && chapter.title.trim() == title)
        {
            return chapter;
        }
    }
    let last = chapters.len().saturating_sub(1);
    &chapters[old_index.clamp(0, last as i64) as usize]
}

pub(crate) fn relocate_progress(
    old: &ReadingProgress,
    chapters: &[Chapter],
    now_ms: i64,
) -> ReadingProgress {
    let target = target_chapter(chapters, &old.chapter_title, old.anchor.chapter_index);
    ReadingProgress {
        book_id: old.book_id.clone(),
        anchor: ReadingAnchor::from_chapter(target, old.anchor.chapter_offset),
        chapter_title: target.title.clone(),
        device_id: old.device_id.clone(),
        updated_at: now_ms.max(old.updated_at),
    }
}

pub(crate) fn relocate_bookmarks(
    old: &[Bookmark],
    chapters: &[Chapter],
    now_ms: i64,
) -> Vec<Bookmark> {
    old.iter()
        .map(|bookmark| {
            let target = target_chapter(chapters, &bookmark.chapter_title, bookmark.chapter_index);
            let unchanged = bookmark.chapter_id.as_deref() == Some(target.id.as_str())
                && bookmark.chapter_index == target.chapter_index
                && bookmark.chapter_title == target.title;
            if unchanged {
                return bookmark.clone();
            }
            Bookmark {
                chapter_id: Some(target.id.clone()),
                chapter_index: target.chapter_index,
                chapter_title: target.title.clone(),
                updated_at: now_ms.max(bookmark.updated_at),
                ..bookmark.clone()
            }
        })
        .collect()
}
