use rusqlite::Row;
use xy_reader_model::{Book, BookGroup, Chapter, ReadingAnchor, ReadingProgress};

pub(crate) const BOOK_COLUMNS: &str =
    "id, source_id, source_key, source_name, book_url, toc_url, name, author, \
    book_type, cover_url, intro, total_chapter_count, latest_chapter_title, manual_order, \
    created_at, updated_at";

pub(crate) fn map_book(row: &Row<'_>) -> rusqlite::Result<Book> {
    Ok(Book {
        id: row.get(0)?,
        source_id: row.get(1)?,
        source_key: row.get(2)?,
        source_name: row.get(3)?,
        book_url: row.get(4)?,
        toc_url: row.get(5)?,
        name: row.get(6)?,
        author: row.get(7)?,
        book_type: row.get(8)?,
        cover_url: row.get(9)?,
        intro: row.get(10)?,
        total_chapter_count: row.get(11)?,
        latest_chapter_title: row.get(12)?,
        manual_order: row.get(13)?,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

pub(crate) const CHAPTER_COLUMNS: &str =
    "id, book_id, chapter_index, url, title, is_volume, base_url";

pub(crate) fn map_chapter(row: &Row<'_>) -> rusqlite::Result<Chapter> {
    let is_volume: i64 = row.get(5)?;
    Ok(Chapter {
        id: row.get(0)?,
        book_id: row.get(1)?,
        chapter_index: row.get(2)?,
        url: row.get(3)?,
        title: row.get(4)?,
        is_volume: is_volume != 0,
        base_url: row.get(6)?,
    })
}

pub(crate) const BOOK_GROUP_COLUMNS: &str = "id, group_code, name, cover_key, sort_order, is_visible, is_builtin, is_private, created_at, updated_at";

pub(crate) fn map_book_group(row: &Row<'_>) -> rusqlite::Result<BookGroup> {
    Ok(BookGroup {
        id: row.get(0)?,
        group_code: row.get(1)?,
        name: row.get(2)?,
        cover_key: row.get(3)?,
        sort_order: row.get(4)?,
        is_visible: row.get::<_, i64>(5)? != 0,
        is_builtin: row.get::<_, i64>(6)? != 0,
        is_private: row.get::<_, i64>(7)? != 0,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

pub(crate) const PROGRESS_COLUMNS: &str =
    "book_id, chapter_id, chapter_url, chapter_index, chapter_offset, chapter_title, device_id, updated_at";

pub(crate) fn map_progress(row: &Row<'_>) -> rusqlite::Result<ReadingProgress> {
    Ok(ReadingProgress {
        book_id: row.get(0)?,
        anchor: ReadingAnchor {
            chapter_id: row.get(1)?,
            chapter_url: row.get(2)?,
            chapter_index: row.get(3)?,
            chapter_offset: row.get(4)?,
        },
        chapter_title: row.get(5)?,
        device_id: row.get(6)?,
        updated_at: row.get(7)?,
    })
}
