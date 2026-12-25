CREATE TABLE reading_sessions (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL DEFAULT '',
    book_id TEXT,
    book_key TEXT NOT NULL,
    book_name TEXT NOT NULL DEFAULT '',
    book_author TEXT NOT NULL DEFAULT '',
    chapter_index INTEGER,
    start_at INTEGER NOT NULL,
    end_at INTEGER NOT NULL,
    word_count INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);
CREATE INDEX idx_reading_sessions_device_start
    ON reading_sessions(device_id, start_at DESC);
CREATE INDEX idx_reading_sessions_book_start
    ON reading_sessions(book_key, start_at DESC);

CREATE TABLE reading_book_totals (
    device_id TEXT NOT NULL,
    book_key TEXT NOT NULL,
    book_id TEXT,
    book_name TEXT NOT NULL DEFAULT '',
    book_author TEXT NOT NULL DEFAULT '',
    total_read_ms INTEGER NOT NULL DEFAULT 0,
    last_read_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (device_id, book_key)
);
CREATE INDEX idx_reading_book_totals_last_read
    ON reading_book_totals(device_id, last_read_at DESC);

CREATE TABLE reading_daily_stats (
    device_id TEXT NOT NULL,
    book_key TEXT NOT NULL,
    stat_date TEXT NOT NULL,
    read_ms INTEGER NOT NULL DEFAULT 0,
    read_words INTEGER NOT NULL DEFAULT 0,
    first_read_at INTEGER NOT NULL DEFAULT 0,
    last_read_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (device_id, book_key, stat_date)
);
