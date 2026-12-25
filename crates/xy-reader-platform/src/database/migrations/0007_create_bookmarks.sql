CREATE TABLE bookmarks (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT REFERENCES books(id) ON DELETE CASCADE,
    book_name TEXT NOT NULL DEFAULT '',
    book_author TEXT NOT NULL DEFAULT '',
    chapter_id TEXT REFERENCES chapters(id) ON DELETE SET NULL,
    chapter_index INTEGER NOT NULL DEFAULT 0,
    chapter_offset INTEGER NOT NULL DEFAULT 0,
    chapter_title TEXT NOT NULL DEFAULT '',
    excerpt TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX idx_bookmarks_book_chapter ON bookmarks (book_id, chapter_index);
CREATE INDEX idx_bookmarks_name_author ON bookmarks (book_name, book_author);
