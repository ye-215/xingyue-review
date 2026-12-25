CREATE TABLE local_book_files (
    book_id TEXT PRIMARY KEY NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    file_path TEXT NOT NULL,
    encoding TEXT NOT NULL DEFAULT 'UTF-8',
    file_len INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
