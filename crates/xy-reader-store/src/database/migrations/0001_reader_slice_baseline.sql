CREATE TABLE book_sources (
    id TEXT PRIMARY KEY,
    source_url TEXT NOT NULL,
    name TEXT NOT NULL DEFAULT '',
    source_type TEXT NOT NULL DEFAULT 'text'
        CHECK (source_type IN ('text', 'audio', 'video', 'image', 'rss', 'other')),
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0, 1)),
    is_explore_enabled INTEGER NOT NULL DEFAULT 0 CHECK (is_explore_enabled IN (0, 1)),
    manual_order INTEGER NOT NULL DEFAULT 0,
    weight INTEGER NOT NULL DEFAULT 0,
    respond_time_ms INTEGER,
    last_update_at INTEGER,
    book_url_pattern TEXT NOT NULL DEFAULT '',
    explore_url TEXT NOT NULL DEFAULT '',
    search_url TEXT NOT NULL DEFAULT '',
    rule_search_json TEXT,
    rule_explore_json TEXT,
    rule_book_info_json TEXT,
    rule_toc_json TEXT,
    rule_content_json TEXT,
    header_json TEXT,
    extra_json TEXT,
    js_lib TEXT NOT NULL DEFAULT '',
    js_lib_enabled INTEGER NOT NULL DEFAULT 0 CHECK (js_lib_enabled IN (0, 1)),
    is_cookie_jar_enabled INTEGER NOT NULL DEFAULT 0 CHECK (is_cookie_jar_enabled IN (0, 1)),
    concurrent_rate INTEGER,
    comment TEXT NOT NULL DEFAULT '',
    variable_comment TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE UNIQUE INDEX uq_book_sources_source_url ON book_sources(source_url);
CREATE INDEX idx_book_sources_enabled_order ON book_sources(is_enabled, manual_order);

CREATE TABLE book_series (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL DEFAULT '',
    author TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT '',
    cover_url TEXT,
    intro TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE books (
    id TEXT PRIMARY KEY,
    source_id TEXT REFERENCES book_sources(id) ON DELETE SET NULL,
    source_key TEXT NOT NULL DEFAULT '',
    source_name TEXT NOT NULL DEFAULT '',
    book_url TEXT NOT NULL,
    toc_url TEXT NOT NULL,
    name TEXT NOT NULL,
    author TEXT NOT NULL DEFAULT '',
    book_type TEXT NOT NULL DEFAULT 'text'
        CHECK (book_type IN ('text', 'audio', 'video', 'image', 'local')),
    cover_url TEXT,
    intro TEXT,
    series_id TEXT REFERENCES book_series(id) ON DELETE SET NULL,
    total_chapter_count INTEGER NOT NULL DEFAULT 0,
    latest_chapter_title TEXT,
    is_private INTEGER NOT NULL DEFAULT 0 CHECK (is_private IN (0, 1)),
    manual_order INTEGER NOT NULL DEFAULT 0,
    source_order INTEGER NOT NULL DEFAULT 0,
    last_refresh_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (source_key, book_url)
);
CREATE INDEX idx_books_updated_at ON books(updated_at DESC);
CREATE INDEX idx_books_source_id ON books(source_id);

CREATE TABLE chapters (
    id TEXT PRIMARY KEY,
    book_id TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter_index INTEGER NOT NULL CHECK (chapter_index >= 0),
    url TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL DEFAULT '',
    is_volume INTEGER NOT NULL DEFAULT 0 CHECK (is_volume IN (0, 1)),
    toc_level INTEGER NOT NULL DEFAULT 0,
    base_url TEXT,
    is_vip INTEGER NOT NULL DEFAULT 0 CHECK (is_vip IN (0, 1)),
    content_hash TEXT,
    word_count INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (book_id, chapter_index)
);
CREATE UNIQUE INDEX uq_chapters_book_url ON chapters(book_id, url) WHERE url <> '';
CREATE INDEX idx_chapters_book_index ON chapters(book_id, chapter_index);

CREATE TABLE read_progress (
    book_id TEXT PRIMARY KEY REFERENCES books(id) ON DELETE CASCADE,
    chapter_id TEXT REFERENCES chapters(id) ON DELETE SET NULL,
    chapter_url TEXT NOT NULL DEFAULT '',
    chapter_index INTEGER NOT NULL DEFAULT 0,
    chapter_offset INTEGER NOT NULL DEFAULT 0 CHECK (chapter_offset >= 0),
    chapter_title TEXT NOT NULL DEFAULT '',
    device_id TEXT NOT NULL DEFAULT '',
    updated_at INTEGER NOT NULL
);

CREATE TABLE content_cache_entries (
    cache_key TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    book_id TEXT,
    chapter_id TEXT,
    source_id TEXT,
    article_id TEXT,
    relative_path TEXT NOT NULL,
    content_hash TEXT,
    etag TEXT,
    byte_size INTEGER NOT NULL DEFAULT 0,
    fetched_at INTEGER NOT NULL,
    last_accessed_at INTEGER NOT NULL,
    expires_at INTEGER
);
CREATE INDEX idx_content_cache_kind ON content_cache_entries(kind);
CREATE INDEX idx_content_cache_book ON content_cache_entries(book_id, chapter_id);
CREATE INDEX idx_content_cache_expires ON content_cache_entries(expires_at);
