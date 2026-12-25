use crate::shared::{new_entity_id, BookId, ChapterId};

/// 书签（导航用，不产生视觉标记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub id: String,
    pub book_id: Option<BookId>,
    pub book_name: String,
    pub book_author: String,
    pub chapter_id: Option<ChapterId>,
    pub chapter_index: i64,
    pub chapter_offset: i64,
    pub chapter_title: String,
    pub excerpt: String,
    pub note: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddBookmarkCommand {
    pub book_id: BookId,
    pub book_name: String,
    pub book_author: String,
    pub chapter_id: Option<ChapterId>,
    pub chapter_index: i64,
    pub chapter_offset: i64,
    pub chapter_title: String,
    pub excerpt: String,
    pub note: String,
    pub now_ms: i64,
}

impl AddBookmarkCommand {
    pub fn into_bookmark(self) -> Bookmark {
        Bookmark {
            id: new_entity_id(),
            book_id: Some(self.book_id),
            book_name: self.book_name,
            book_author: self.book_author,
            chapter_id: self.chapter_id,
            chapter_index: self.chapter_index.max(0),
            chapter_offset: self.chapter_offset.max(0),
            chapter_title: self.chapter_title,
            excerpt: self.excerpt,
            note: self.note,
            created_at: self.now_ms,
            updated_at: self.now_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookmarkToggleOutcome {
    Added(Bookmark),
    Removed(Bookmark),
}

impl BookmarkToggleOutcome {
    pub fn bookmark(&self) -> &Bookmark {
        match self {
            Self::Added(bookmark) | Self::Removed(bookmark) => bookmark,
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::Added(_) => "已加入书签".into(),
            Self::Removed(_) => "已移除书签".into(),
        }
    }
}
