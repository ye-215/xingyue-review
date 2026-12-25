-- 非权威派生缓存表（XY-SPEC-006 §2.6 / XY-SPEC-007 §4.3）：不进入备份 DATASETS。
CREATE TABLE IF NOT EXISTS cache_entries (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT,
    expires_at INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    last_accessed_at INTEGER NOT NULL
);
