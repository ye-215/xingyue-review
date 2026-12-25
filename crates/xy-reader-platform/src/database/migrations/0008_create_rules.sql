CREATE TABLE replace_rules (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL DEFAULT '',
    group_name TEXT,
    pattern TEXT NOT NULL DEFAULT '',
    replacement TEXT NOT NULL DEFAULT '',
    is_regex INTEGER NOT NULL DEFAULT 1 CHECK(is_regex IN (0, 1)),
    scope_title INTEGER NOT NULL DEFAULT 0 CHECK(scope_title IN (0, 1)),
    scope_content INTEGER NOT NULL DEFAULT 1 CHECK(scope_content IN (0, 1)),
    scope TEXT,
    exclude_scope TEXT,
    timeout_ms INTEGER NOT NULL DEFAULT 3000,
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK(is_enabled IN (0, 1)),
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX idx_replace_rules_enabled_order ON replace_rules (is_enabled, sort_order);

CREATE TABLE txt_toc_rules (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    chapter_rule TEXT NOT NULL DEFAULT '',
    volume_rule TEXT NOT NULL DEFAULT '',
    example TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK(is_enabled IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE dict_rules (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    url_rule TEXT NOT NULL,
    show_rule TEXT NOT NULL DEFAULT '',
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK(is_enabled IN (0, 1)),
    sort_order INTEGER NOT NULL DEFAULT 0
);
