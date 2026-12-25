use xy_reader_core::Bookmark;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BookmarkState {
    pub loaded: bool,
    pub bookmarks: Vec<Bookmark>,
    pub current_bookmarked: bool,
    pub message: Option<String>,
    pub error: Option<String>,
}
