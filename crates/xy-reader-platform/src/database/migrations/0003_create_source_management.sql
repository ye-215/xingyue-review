CREATE TABLE book_source_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE book_source_group_members (
    source_id TEXT NOT NULL REFERENCES book_sources(id) ON DELETE CASCADE,
    group_id TEXT NOT NULL REFERENCES book_source_groups(id) ON DELETE CASCADE,
    PRIMARY KEY (source_id, group_id)
);
CREATE INDEX idx_book_source_group_members_group ON book_source_group_members(group_id);
ALTER TABLE book_sources ADD COLUMN rule_review_json TEXT;
ALTER TABLE book_sources ADD COLUMN login_url TEXT NOT NULL DEFAULT '';
ALTER TABLE book_sources ADD COLUMN login_ui TEXT NOT NULL DEFAULT '';
ALTER TABLE book_sources ADD COLUMN login_check_js TEXT NOT NULL DEFAULT '';
ALTER TABLE book_sources ADD COLUMN cover_decode_js TEXT NOT NULL DEFAULT '';
