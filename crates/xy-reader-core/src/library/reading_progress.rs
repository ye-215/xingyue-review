use serde::{Deserialize, Serialize};

use crate::shared::{BookId, ChapterId};

/// 定位点：不保存页码，只保存目录定位与章内字符偏移（XY-ARCH-006）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingAnchor {
    pub chapter_id: Option<ChapterId>,
    pub chapter_url: String,
    pub chapter_index: i64,
    pub chapter_offset: i64,
}

impl ReadingAnchor {
    pub fn from_chapter(chapter: &super::Chapter, chapter_offset: i64) -> Self {
        Self {
            chapter_id: Some(chapter.id.clone()),
            chapter_url: chapter.url.clone(),
            chapter_index: chapter.chapter_index,
            chapter_offset: chapter_offset.max(0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingProgress {
    pub book_id: BookId,
    pub anchor: ReadingAnchor,
    pub chapter_title: String,
    pub device_id: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveProgressCommand {
    pub book_id: BookId,
    pub anchor: ReadingAnchor,
    pub chapter_title: String,
    pub device_id: String,
    pub now_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveProgressOutcome {
    /// 当前时间戳不早于旧值，已写入。
    Saved,
    /// 旧进度时间戳更新，本次写入被忽略，旧值保持不变。
    IgnoredStale,
}
