mod book;
mod book_group;
mod book_group_summary;
mod bookmark;
mod chapter;
mod content_relocation;
mod group_name;
mod local_txt;
mod reading_progress;
mod shelf_book_info;
mod source_switch;

pub mod ports;
pub mod usecases;

pub use book::{Book, BookSummary, BOOK_PIN_BASE};
pub use book_group::BookGroup;
pub use book_group_summary::BookGroupSummary;
pub use bookmark::{AddBookmarkCommand, Bookmark, BookmarkToggleOutcome};
pub use chapter::{Chapter, ChapterContent};
pub use group_name::{
    validate_book_group_name, MAX_BOOK_GROUP_NAME_CHARS, RESERVED_BOOK_GROUP_NAMES,
};
pub use local_txt::{
    local_txt_chapter_url, parse_local_txt_chapter_url, LocalBookFile, LocalTxtChapterDraft,
    ParsedLocalTxt, LOCAL_TXT_BOOK_TYPE, LOCAL_TXT_SOURCE_KEY, LOCAL_TXT_SOURCE_NAME,
};
pub use ports::{
    BookGroupRepository, BookRepository, BookmarkRepository, ChapterRepository,
    LocalBookFileRepository, LocalTxtParserPort, ReadingProgressRepository,
};
pub use reading_progress::{
    ReadingAnchor, ReadingProgress, SaveProgressCommand, SaveProgressOutcome,
};
pub use shelf_book_info::ShelfBookInfo;
pub use source_switch::{SourceSwitchCandidate, SwitchBookSourceResult};
pub use usecases::{
    AddBookResult, AddBookToShelf, BatchDeleteBooks, CreateBookGroup, DeleteBookGroup,
    DeleteShelfBook, FindBookSourceCandidates, FindBookmarkAt, ImportLocalTxtBook,
    ImportLocalTxtResult, ListBookGroupSummaries, ListBookGroups, ListBookmarks,
    LoadBookGroupBooks, LoadBookshelf, LoadShelfBookInfo, MoveBooksToGroup, RemoveBookmark,
    RenameBookGroup, ReorderBookGroups, ReorderShelfBooks, SetBookPinned, SwitchBookSource,
    ToggleBookmark, UpdateCatalog, UpdateCatalogResult,
};
