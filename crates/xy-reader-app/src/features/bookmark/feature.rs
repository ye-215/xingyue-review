use crate::{
    AddBookmarkCommand, Bookmark, BookmarkToggleOutcome, FindBookmarkAt, ListBookmarks,
    ReadingError, RemoveBookmark, ToggleBookmark,
};

use super::state::BookmarkState;

/// 书签状态机：阅读页当前锚点切换与全局书签列表共用，不直接接触存储。
pub struct BookmarkFeature {
    toggle: ToggleBookmark,
    remove: RemoveBookmark,
    list: ListBookmarks,
    find: FindBookmarkAt,
    bookmarks: Vec<Bookmark>,
    current_bookmarked: bool,
    message: Option<String>,
    last_error: Option<String>,
}

impl BookmarkFeature {
    pub fn new(
        toggle: ToggleBookmark,
        remove: RemoveBookmark,
        list: ListBookmarks,
        find: FindBookmarkAt,
    ) -> Self {
        Self {
            toggle,
            remove,
            list,
            find,
            bookmarks: Vec::new(),
            current_bookmarked: false,
            message: None,
            last_error: None,
        }
    }

    pub fn items(&self) -> &[Bookmark] {
        &self.bookmarks
    }

    pub fn load_for_book(&mut self, book_id: &str) -> BookmarkState {
        match self.list.execute(Some(book_id)) {
            Ok(bookmarks) => {
                self.bookmarks = bookmarks;
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(crate::safe_error_text(&error, "加载书签失败，请稍后重试"));
            }
        }
        self.snapshot()
    }

    pub fn load_all(&mut self) -> BookmarkState {
        match self.list.execute(None) {
            Ok(bookmarks) => {
                self.bookmarks = bookmarks;
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(crate::safe_error_text(&error, "加载书签失败，请稍后重试"));
            }
        }
        self.snapshot()
    }

    pub fn refresh_current(
        &mut self,
        book_id: &str,
        chapter_index: i64,
        chapter_offset: i64,
    ) -> bool {
        match self.find.execute(book_id, chapter_index, chapter_offset) {
            Ok(bookmark) => {
                self.current_bookmarked = bookmark.is_some();
                self.last_error = None;
                self.current_bookmarked
            }
            Err(error) => {
                self.current_bookmarked = false;
                self.last_error = Some(crate::safe_error_text(
                    &error,
                    "读取当前书签状态失败，请稍后重试",
                ));
                false
            }
        }
    }

    pub fn toggle(
        &mut self,
        command: AddBookmarkCommand,
    ) -> Result<BookmarkToggleOutcome, ReadingError> {
        match self.toggle.execute(command) {
            Ok(outcome) => {
                self.current_bookmarked = matches!(outcome, BookmarkToggleOutcome::Added(_));
                self.message = Some(outcome.message());
                self.last_error = None;
                Ok(outcome)
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(&error, "更新书签失败，请稍后重试"));
                Err(error)
            }
        }
    }

    pub fn remove(&mut self, bookmark_id: &str) -> Result<bool, ReadingError> {
        match self.remove.execute(bookmark_id) {
            Ok(removed) => {
                self.message = Some(if removed {
                    "已删除书签".into()
                } else {
                    "书签不存在或已删除".into()
                });
                self.last_error = None;
                Ok(removed)
            }
            Err(error) => {
                self.message = None;
                self.last_error = Some(crate::safe_error_text(&error, "删除书签失败，请稍后重试"));
                Err(error)
            }
        }
    }

    /// OBS-020：进入独立书签页时清掉 Feature 内旧的阅读页成功提示，避免刷新后重现。
    pub fn clear_message(&mut self) {
        self.message = None;
    }

    pub fn snapshot(&self) -> BookmarkState {
        BookmarkState {
            loaded: true,
            bookmarks: self.bookmarks.clone(),
            current_bookmarked: self.current_bookmarked,
            message: self.message.clone(),
            error: self.last_error.clone(),
        }
    }
}
