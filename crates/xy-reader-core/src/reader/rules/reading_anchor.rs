use crate::library::{Chapter, ReadingAnchor, ReadingProgress};

/// 优先按 chapter_id，再按 chapter_url，最后按 chapter_index 解析目录定位；
/// 越界索引夹到最近章节，进度偏移夹到非负。
pub fn resolve_reading_anchor(
    progress: Option<&ReadingProgress>,
    chapters: &[Chapter],
) -> Option<(usize, ReadingAnchor)> {
    if chapters.is_empty() {
        return None;
    }
    let Some(progress) = progress else {
        let first = &chapters[0];
        return Some((0, ReadingAnchor::from_chapter(first, 0)));
    };
    let anchor = &progress.anchor;
    let index = anchor
        .chapter_id
        .as_deref()
        .and_then(|id| chapters.iter().position(|chapter| chapter.id == id))
        .or_else(|| {
            chapters
                .iter()
                .position(|chapter| chapter.url == anchor.chapter_url)
        })
        .unwrap_or_else(|| {
            let max_index = chapters.len() - 1;
            anchor.chapter_index.clamp(0, max_index as i64) as usize
        });
    let offset = anchor.chapter_offset.max(0);
    Some((
        index,
        ReadingAnchor {
            chapter_id: Some(chapters[index].id.clone()),
            chapter_url: chapters[index].url.clone(),
            chapter_index: index as i64,
            chapter_offset: offset,
        },
    ))
}

pub fn clamp_offset(requested_offset: i64, char_count: usize) -> i64 {
    requested_offset.clamp(0, char_count as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(index: i64, url: &str) -> Chapter {
        let mut chapter = Chapter::new("book-1", index, url, format!("第 {} 章", index + 1));
        chapter.id = format!("chapter-{index}");
        chapter
    }

    #[test]
    fn first_chapter_when_no_progress() {
        let chapters = vec![chapter(0, "u0"), chapter(1, "u1")];
        let (index, anchor) = resolve_reading_anchor(None, &chapters).unwrap();
        assert_eq!(index, 0);
        assert_eq!(anchor.chapter_offset, 0);
        assert_eq!(anchor.chapter_id.as_deref(), Some("chapter-0"));
    }

    #[test]
    fn prefers_chapter_id_over_index() {
        let chapters = vec![chapter(0, "u0"), chapter(1, "u1")];
        let progress = ReadingProgress {
            book_id: "book-1".into(),
            anchor: ReadingAnchor {
                chapter_id: Some("chapter-1".into()),
                chapter_url: "u0".into(),
                chapter_index: 0,
                chapter_offset: 5,
            },
            chapter_title: "旧标题".into(),
            device_id: "d".into(),
            updated_at: 10,
        };
        let (index, anchor) = resolve_reading_anchor(Some(&progress), &chapters).unwrap();
        assert_eq!(index, 1);
        assert_eq!(anchor.chapter_url, "u1");
        assert_eq!(anchor.chapter_offset, 5);
    }

    #[test]
    fn falls_back_to_url_when_chapter_id_missing() {
        let chapters = vec![chapter(0, "u0"), chapter(1, "u1")];
        let progress = ReadingProgress {
            book_id: "book-1".into(),
            anchor: ReadingAnchor {
                chapter_id: None,
                chapter_url: "u1".into(),
                chapter_index: 0,
                chapter_offset: 3,
            },
            chapter_title: "旧标题".into(),
            device_id: "d".into(),
            updated_at: 10,
        };
        let (index, anchor) = resolve_reading_anchor(Some(&progress), &chapters).unwrap();
        assert_eq!(index, 1);
        assert_eq!(anchor.chapter_id.as_deref(), Some("chapter-1"));
        assert_eq!(anchor.chapter_offset, 3);
    }

    #[test]
    fn clamps_out_of_range_index() {
        let chapters = vec![chapter(0, "u0"), chapter(1, "u1")];
        let progress = ReadingProgress {
            book_id: "book-1".into(),
            anchor: ReadingAnchor {
                chapter_id: Some("gone".into()),
                chapter_url: "gone".into(),
                chapter_index: 99,
                chapter_offset: -4,
            },
            chapter_title: "旧标题".into(),
            device_id: "d".into(),
            updated_at: 10,
        };
        let (index, anchor) = resolve_reading_anchor(Some(&progress), &chapters).unwrap();
        assert_eq!(index, 1);
        assert_eq!(anchor.chapter_offset, 0);
    }

    #[test]
    fn empty_catalog_returns_none() {
        assert!(resolve_reading_anchor(None, &[]).is_none());
    }

    #[test]
    fn clamp_offset_keeps_value_within_range() {
        assert_eq!(clamp_offset(-1, 10), 0);
        assert_eq!(clamp_offset(5, 10), 5);
        assert_eq!(clamp_offset(99, 10), 10);
    }
}
