CREATE TABLE subscription_sources (
    id TEXT PRIMARY KEY,
    source_url TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL DEFAULT '',
    icon_url TEXT,
    group_names_json TEXT,
    kind TEXT NOT NULL DEFAULT 'article'
        CHECK (kind IN ('article', 'audio', 'video', 'comic')),
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0, 1)),
    is_single_url INTEGER NOT NULL DEFAULT 0 CHECK (is_single_url IN (0, 1)),
    rule_config_json TEXT,
    web_config_json TEXT,
    header_json TEXT,
    js_lib TEXT NOT NULL DEFAULT '',
    login_url TEXT NOT NULL DEFAULT '',
    login_ui TEXT NOT NULL DEFAULT '',
    login_check_js TEXT NOT NULL DEFAULT '',
    cover_decode_js TEXT NOT NULL DEFAULT '',
    is_cookie_jar_enabled INTEGER NOT NULL DEFAULT 0 CHECK (is_cookie_jar_enabled IN (0, 1)),
    concurrent_rate TEXT,
    article_style INTEGER NOT NULL DEFAULT 0,
    last_update_at INTEGER NOT NULL DEFAULT 0,
    last_update_status TEXT,
    last_update_error TEXT,
    manual_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE subscription_articles (
    id TEXT PRIMARY KEY,
    source_id TEXT NOT NULL REFERENCES subscription_sources(id) ON DELETE CASCADE,
    article_key TEXT NOT NULL,
    link TEXT NOT NULL DEFAULT '',
    sort_key TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL DEFAULT '',
    summary TEXT NOT NULL DEFAULT '',
    content TEXT,
    content_key TEXT,
    content_type TEXT NOT NULL DEFAULT 'article'
        CHECK (content_type IN ('article', 'image', 'audio', 'video', 'comic')),
    cover_url TEXT,
    media_url TEXT,
    pub_date TEXT,
    published_at INTEGER,
    fetched_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    group_name TEXT,
    variable_json TEXT,
    is_read INTEGER NOT NULL DEFAULT 0 CHECK (is_read IN (0, 1)),
    read_progress INTEGER NOT NULL DEFAULT 0,
    UNIQUE (source_id, article_key)
);
CREATE INDEX idx_subscription_articles_source_published
    ON subscription_articles(source_id, published_at DESC);
CREATE INDEX idx_subscription_articles_source_read
    ON subscription_articles(source_id, is_read);
