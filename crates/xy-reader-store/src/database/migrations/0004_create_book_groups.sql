CREATE TABLE book_groups (
    id TEXT PRIMARY KEY,
    group_code TEXT,
    name TEXT NOT NULL,
    cover_key TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_visible INTEGER NOT NULL DEFAULT 1 CHECK (is_visible IN (0, 1)),
    is_builtin INTEGER NOT NULL DEFAULT 0 CHECK (is_builtin IN (0, 1)),
    is_private INTEGER NOT NULL DEFAULT 0 CHECK (is_private IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE UNIQUE INDEX uq_book_groups_group_code ON book_groups(group_code) WHERE group_code IS NOT NULL;
CREATE UNIQUE INDEX uq_book_groups_name ON book_groups(name);
CREATE TABLE book_group_members (
    book_id TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    group_id TEXT NOT NULL REFERENCES book_groups(id) ON DELETE CASCADE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (book_id, group_id)
);
CREATE INDEX idx_book_group_members_group ON book_group_members(group_id, sort_order);
