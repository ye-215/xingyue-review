//! SQLite 存储层（XY-SPEC-001 v0.5）。
//! 约定：WAL、foreign_keys=ON、busy_timeout=5s；写操作可经上层命令通道串行化。

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;

use xy_domain::{
    Anchor, Book, BookOrigin, BookSource, Bookmark, Chapter, Progress, ReplaceRule, ReplaceScope,
    XyError,
};

pub type Result<T> = std::result::Result<T, XyError>;

const MIGRATION_0001: &str = r#"
CREATE TABLE IF NOT EXISTS book_sources (
    url TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    group_name TEXT,
    type INTEGER NOT NULL DEFAULT 0,
    enabled INTEGER NOT NULL DEFAULT 1,
    enabled_explore INTEGER NOT NULL DEFAULT 0,
    enabled_cookie_jar INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    header_json TEXT NOT NULL DEFAULT '',
    login_url TEXT,
    login_ui TEXT,
    login_check_js TEXT,
    cover_decode_js TEXT,
    book_url_pattern TEXT,
    search_url TEXT,
    explore_url TEXT,
    rule_search_json TEXT NOT NULL DEFAULT '',
    rule_explore_json TEXT NOT NULL DEFAULT '',
    rule_book_info_json TEXT NOT NULL DEFAULT '',
    rule_toc_json TEXT NOT NULL DEFAULT '',
    rule_content_json TEXT NOT NULL DEFAULT '',
    js_lib TEXT NOT NULL DEFAULT '',
    comment TEXT,
    respond_time INTEGER,
    weight REAL NOT NULL DEFAULT 0,
    last_update_time INTEGER NOT NULL DEFAULT 0,
    raw_json TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX IF NOT EXISTS idx_book_sources_enabled ON book_sources(enabled, sort_order);

CREATE TABLE IF NOT EXISTS books (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_url TEXT NOT NULL,
    book_url TEXT NOT NULL,
    name TEXT NOT NULL DEFAULT '',
    author TEXT NOT NULL DEFAULT '',
    kind TEXT,
    intro TEXT,
    cover_path TEXT,
    toc_url TEXT,
    latest_chapter_title TEXT,
    word_count INTEGER,
    origin TEXT NOT NULL DEFAULT 'online' CHECK(origin IN ('online','local')),
    local_path TEXT,
    local_format TEXT,
    group_id INTEGER,
    total_chapters INTEGER NOT NULL DEFAULT 0,
    last_refresh INTEGER NOT NULL DEFAULT 0,
    UNIQUE(source_url, book_url)
);

CREATE TABLE IF NOT EXISTS chapters (
    book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    idx INTEGER NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    url TEXT NOT NULL DEFAULT '',
    base_url TEXT,
    is_volume INTEGER NOT NULL DEFAULT 0,
    is_vip INTEGER NOT NULL DEFAULT 0,
    cached INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(book_id, idx)
);

CREATE TABLE IF NOT EXISTS chapter_cache (
    book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    idx INTEGER NOT NULL,
    content TEXT NOT NULL,
    images_json TEXT NOT NULL DEFAULT '[]',
    updated_at INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(book_id, idx)
);
CREATE INDEX IF NOT EXISTS idx_chapter_cache_updated ON chapter_cache(updated_at);

CREATE TABLE IF NOT EXISTS read_progress (
    book_id INTEGER PRIMARY KEY REFERENCES books(id) ON DELETE CASCADE,
    chapter_idx INTEGER NOT NULL DEFAULT 0,
    chapter_char_offset INTEGER NOT NULL DEFAULT 0,
    chapter_title TEXT,
    percent REAL NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0,
    device_id TEXT
);

CREATE TABLE IF NOT EXISTS bookmarks (
    id TEXT PRIMARY KEY,
    book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter_idx INTEGER NOT NULL,
    chapter_char_offset INTEGER NOT NULL DEFAULT 0,
    excerpt TEXT NOT NULL DEFAULT '',
    note TEXT,
    color INTEGER,
    created_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS highlights (
    id TEXT PRIMARY KEY,
    book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter_idx INTEGER NOT NULL,
    start_offset INTEGER NOT NULL,
    end_offset INTEGER NOT NULL,
    color INTEGER,
    note TEXT,
    excerpt TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS replace_rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL DEFAULT '',
    group_name TEXT,
    pattern TEXT NOT NULL DEFAULT '',
    replacement TEXT NOT NULL DEFAULT '',
    is_regex INTEGER NOT NULL DEFAULT 0,
    scope TEXT NOT NULL DEFAULT 'all' CHECK(scope IN ('title','content','all')),
    enabled INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    raw_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS txt_toc_rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL DEFAULT '',
    rule TEXT NOT NULL DEFAULT '',
    group_name TEXT,
    enabled INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS http_tts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL DEFAULT '',
    url_template TEXT NOT NULL DEFAULT '',
    header_json TEXT NOT NULL DEFAULT '{}',
    enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS themes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL DEFAULT '',
    config_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS search_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    keyword TEXT NOT NULL,
    source_url TEXT,
    created_at INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS source_variables (
    source_url TEXT NOT NULL,
    key TEXT NOT NULL,
    value TEXT NOT NULL,
    PRIMARY KEY(source_url, key)
);

CREATE TABLE IF NOT EXISTS sync_state (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL DEFAULT 0
);
"#;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportSummary {
    pub added: usize,
    pub updated: usize,
    pub failed: usize,
    /// 第一条解析失败条目的原因（全部成功时为 None），用于 UI 给出可操作提示。
    pub first_error: Option<String>,
    /// 失败条目明细（最多 50 条，形如「第 3 条：缺少 bookSourceUrl」）。
    pub failures: Vec<String>,
}

const MIGRATION_0002: &str = r#"
CREATE TABLE IF NOT EXISTS feeds (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    url TEXT NOT NULL UNIQUE,
    title TEXT DEFAULT '',
    site_url TEXT DEFAULT '',
    description TEXT DEFAULT '',
    icon_path TEXT DEFAULT '',
    etag TEXT DEFAULT '',
    last_modified TEXT DEFAULT '',
    last_fetch_at INTEGER NOT NULL DEFAULT 0,
    last_status TEXT DEFAULT '',
    last_error TEXT DEFAULT '',
    enabled INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS subscriptions (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    group_name TEXT NOT NULL DEFAULT '',
    starred INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS feed_articles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    guid TEXT NOT NULL,
    url TEXT DEFAULT '',
    title TEXT NOT NULL,
    author TEXT DEFAULT '',
    published_at INTEGER NOT NULL DEFAULT 0,
    summary TEXT DEFAULT '',
    content_html TEXT DEFAULT '',
    content_text TEXT DEFAULT '',
    read INTEGER NOT NULL DEFAULT 0,
    starred INTEGER NOT NULL DEFAULT 0,
    read_at INTEGER NOT NULL DEFAULT 0,
    fetched_at INTEGER NOT NULL DEFAULT 0,
    UNIQUE(feed_id, guid)
);
CREATE INDEX IF NOT EXISTS idx_feed_articles_feed_pub ON feed_articles(feed_id, published_at DESC);
CREATE INDEX IF NOT EXISTS idx_feed_articles_read_starred ON feed_articles(read, starred);
"#;

pub struct Storage {
    conn: Connection,
    fts5: bool,
}

impl Storage {
    /// 打开磁盘数据库并执行迁移。
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let conn = Connection::open(path).map_err(|e| XyError::storage(format!("open db: {e}")))?;
        Self::init(conn)
    }

    /// 测试用内存数据库。
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| XyError::storage(format!("open memory db: {e}")))?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;",
        )
        .map_err(|e| XyError::storage(format!("pragma: {e}")))?;
        let mut st = Storage { conn, fts5: false };
        st.migrate()?;
        st.fts5 = st.try_create_fts();
        Ok(st)
    }

    fn migrate(&self) -> Result<()> {
        self.conn
            .execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);")
            .map_err(|e| XyError::storage(format!("migrations table: {e}")))?;
        let applied: Option<i64> = self
            .conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| XyError::storage(format!("read migrations: {e}")))?
            .flatten();
        if applied.unwrap_or(0) < 1 {
            let tx = self
                .conn
                .unchecked_transaction()
                .map_err(|e| XyError::storage(format!("tx: {e}")))?;
            tx.execute_batch(MIGRATION_0001)
                .map_err(|e| XyError::storage(format!("0001_init: {e}")))?;
            tx.execute(
                "INSERT OR IGNORE INTO schema_migrations(version, applied_at) VALUES (1, strftime('%s','now')*1000)",
                [],
            )
            .map_err(|e| XyError::storage(format!("record migration: {e}")))?;
            tx.commit()
                .map_err(|e| XyError::storage(format!("commit migration: {e}")))?;
        }
        let applied: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version),0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .map_err(|e| XyError::storage(format!("read migrations: {e}")))?;
        if applied < 2 {
            let tx = self
                .conn
                .unchecked_transaction()
                .map_err(|e| XyError::storage(format!("tx: {e}")))?;
            tx.execute_batch(MIGRATION_0002)
                .map_err(|e| XyError::storage(format!("0002_subscription_stats: {e}")))?;
            tx.execute(
                "INSERT OR IGNORE INTO schema_migrations(version, applied_at) VALUES (2, strftime('%s','now')*1000)",
                [],
            )
            .map_err(|e| XyError::storage(format!("record migration: {e}")))?;
            tx.commit()
                .map_err(|e| XyError::storage(format!("commit migration: {e}")))?;
        }
        Ok(())
    }

    /// FTS5 可用则建虚表；不可用仅降级（不阻塞启动），返回是否可用。
    fn try_create_fts(&self) -> bool {
        let ok = self
            .conn
            .execute_batch(
                "CREATE VIRTUAL TABLE IF NOT EXISTS chapter_fts USING fts5(content, book_id UNINDEXED, idx UNINDEXED, tokenize='unicode61');",
            )
            .is_ok();
        ok
    }

    pub fn schema_version(&self) -> Result<i64> {
        self.conn
            .query_row(
                "SELECT COALESCE(MAX(version),0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .map_err(|e| XyError::storage(format!("schema_version: {e}")))
    }

    pub fn fts5_available(&self) -> bool {
        self.fts5
    }

    // ── 书源 ─────────────────────────────────────────────────────────────

    pub fn upsert_book_source(&self, src: &BookSource) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO book_sources (url,name,group_name,type,enabled,enabled_explore,enabled_cookie_jar,sort_order,header_json,login_url,login_ui,login_check_js,cover_decode_js,book_url_pattern,search_url,explore_url,rule_search_json,rule_explore_json,rule_book_info_json,rule_toc_json,rule_content_json,js_lib,comment,respond_time,weight,last_update_time,raw_json)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27)
                 ON CONFLICT(url) DO UPDATE SET
                   name=excluded.name, group_name=excluded.group_name, type=excluded.type,
                   enabled=excluded.enabled, enabled_explore=excluded.enabled_explore,
                   enabled_cookie_jar=excluded.enabled_cookie_jar, sort_order=excluded.sort_order,
                   header_json=excluded.header_json, login_url=excluded.login_url, login_ui=excluded.login_ui,
                   login_check_js=excluded.login_check_js, cover_decode_js=excluded.cover_decode_js,
                   book_url_pattern=excluded.book_url_pattern, search_url=excluded.search_url,
                   explore_url=excluded.explore_url, rule_search_json=excluded.rule_search_json,
                   rule_explore_json=excluded.rule_explore_json, rule_book_info_json=excluded.rule_book_info_json,
                   rule_toc_json=excluded.rule_toc_json, rule_content_json=excluded.rule_content_json,
                   js_lib=excluded.js_lib, comment=excluded.comment, respond_time=excluded.respond_time,
                   weight=excluded.weight, last_update_time=excluded.last_update_time, raw_json=excluded.raw_json",
                params![
                    src.url, src.name, src.group_name, src.source_type, src.enabled as i64,
                    src.enabled_explore as i64, src.enabled_cookie_jar as i64, src.sort_order,
                    src.header_json, src.login_url, src.login_ui, src.login_check_js, src.cover_decode_js,
                    src.book_url_pattern, src.search_url, src.explore_url, src.rule_search_json,
                    src.rule_explore_json, src.rule_book_info_json, src.rule_toc_json, src.rule_content_json,
                    src.js_lib, src.comment, src.respond_time, src.weight, src.last_update_time, src.raw_json
                ],
            )
            .map_err(|e| XyError::storage(format!("upsert_book_source: {e}")))?;
        Ok(())
    }

    pub fn get_book_source(&self, url: &str) -> Result<Option<BookSource>> {
        self.conn
            .query_row(
                "SELECT url,name,group_name,type,enabled,enabled_explore,enabled_cookie_jar,sort_order,header_json,login_url,login_ui,login_check_js,cover_decode_js,book_url_pattern,search_url,explore_url,rule_search_json,rule_explore_json,rule_book_info_json,rule_toc_json,rule_content_json,js_lib,comment,respond_time,weight,last_update_time,raw_json FROM book_sources WHERE url=?1",
                params![url],
                row_to_book_source,
            )
            .optional()
            .map_err(|e| XyError::storage(format!("get_book_source: {e}")))
    }

    pub fn list_book_sources(&self, only_enabled: bool) -> Result<Vec<BookSource>> {
        let sql = if only_enabled {
            "SELECT url,name,group_name,type,enabled,enabled_explore,enabled_cookie_jar,sort_order,header_json,login_url,login_ui,login_check_js,cover_decode_js,book_url_pattern,search_url,explore_url,rule_search_json,rule_explore_json,rule_book_info_json,rule_toc_json,rule_content_json,js_lib,comment,respond_time,weight,last_update_time,raw_json FROM book_sources WHERE enabled=1 ORDER BY sort_order, name"
        } else {
            "SELECT url,name,group_name,type,enabled,enabled_explore,enabled_cookie_jar,sort_order,header_json,login_url,login_ui,login_check_js,cover_decode_js,book_url_pattern,search_url,explore_url,rule_search_json,rule_explore_json,rule_book_info_json,rule_toc_json,rule_content_json,js_lib,comment,respond_time,weight,last_update_time,raw_json FROM book_sources ORDER BY sort_order, name"
        };
        let mut stmt = self
            .conn
            .prepare(sql)
            .map_err(|e| XyError::storage(format!("list_book_sources: {e}")))?;
        let rows = stmt
            .query_map([], row_to_book_source)
            .map_err(|e| XyError::storage(format!("list_book_sources query: {e}")))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| XyError::storage(format!("list_book_sources row: {e}")))?);
        }
        Ok(out)
    }

    /// 导入 Legado 书源 JSON：支持数组、单条书源对象、`{"bookSource":[...]}`（含单条对象）。
    /// 保留未知字段在 `raw_json`；单条导入是 Legado 分享/复制单源时的常见格式。
    pub fn import_book_sources_json(&self, json: &str) -> Result<ImportSummary> {
        let json = json.trim().trim_start_matches('\u{feff}');
        let v: Value = serde_json::from_str(json)
            .map_err(|e| XyError::parse(format!("书源 JSON 无效: {e}")))?;
        let items = match &v {
            Value::Array(a) => a.clone(),
            Value::Object(o) => match o.get("bookSource") {
                Some(Value::Array(a)) => a.clone(),
                Some(Value::Object(inner)) => vec![Value::Object(inner.clone())],
                Some(_) => return Err(XyError::parse("bookSource 字段需为数组或单条书源对象")),
                None => {
                    // 单条书源对象（以 bookSourceUrl / bookSourceName 识别）
                    if o.contains_key("bookSourceUrl") || o.contains_key("bookSourceName") {
                        vec![Value::Object(o.clone())]
                    } else {
                        return Err(XyError::parse(
                            "书源 JSON 需为数组、单条书源对象，或包含 bookSource 数组/对象",
                        ));
                    }
                }
            },
            _ => return Err(XyError::parse("书源 JSON 需为数组或对象")),
        };
        let mut sum = ImportSummary::default();
        for (idx, item) in items.iter().enumerate() {
            match parse_legado_source(item) {
                Ok(src) => {
                    let exists = self.get_book_source(&src.url)?.is_some();
                    self.upsert_book_source(&src)?;
                    if exists {
                        sum.updated += 1
                    } else {
                        sum.added += 1
                    }
                }
                Err(e) => {
                    sum.failed += 1;
                    let detail = format!("第 {} 条：{}", idx + 1, e);
                    if sum.first_error.is_none() {
                        sum.first_error = Some(e.to_string());
                    }
                    if sum.failures.len() < 50 {
                        sum.failures.push(detail);
                    }
                }
            }
        }
        Ok(sum)
    }

    /// 启用/停用书源，返回受影响行数。
    pub fn set_book_source_enabled(&self, url: &str, enabled: bool) -> Result<usize> {
        self.conn
            .execute(
                "UPDATE book_sources SET enabled=?1 WHERE url=?2",
                params![enabled as i64, url],
            )
            .map_err(|e| XyError::storage(format!("set_book_source_enabled: {e}")))
    }

    /// 删除指定 URL 的书源，返回受影响行数。
    pub fn delete_book_source(&self, url: &str) -> Result<usize> {
        self.conn
            .execute("DELETE FROM book_sources WHERE url=?1", params![url])
            .map_err(|e| XyError::storage(format!("delete_book_source: {e}")))
    }

    /// 导出为 Legado 兼容数组：优先 `raw_json` 原文，保证未知字段往返。
    pub fn export_book_sources_json(&self) -> Result<String> {
        let sources = self.list_book_sources(false)?;
        let mut arr = Vec::with_capacity(sources.len());
        for s in sources {
            match serde_json::from_str::<Value>(&s.raw_json) {
                Ok(v) if v.is_object() => arr.push(v),
                _ => arr.push(export_source_fields(&s)),
            }
        }
        serde_json::to_string(&arr).map_err(|e| XyError::storage(format!("export: {e}")))
    }

    // ── 书架 / 目录 / 进度 ───────────────────────────────────────────────

    pub fn upsert_book(&self, b: &Book) -> Result<i64> {
        let origin = match b.origin {
            BookOrigin::Online => "online",
            BookOrigin::Local => "local",
        };
        self.conn
            .execute(
                "INSERT INTO books (source_url,book_url,name,author,kind,intro,cover_path,toc_url,latest_chapter_title,word_count,origin,local_path,local_format,group_id,total_chapters,last_refresh)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)
                 ON CONFLICT(source_url, book_url) DO UPDATE SET
                   name=excluded.name, author=excluded.author, kind=excluded.kind, intro=excluded.intro,
                   cover_path=excluded.cover_path, toc_url=excluded.toc_url, latest_chapter_title=excluded.latest_chapter_title,
                   word_count=excluded.word_count, origin=excluded.origin, local_path=excluded.local_path,
                   local_format=excluded.local_format, group_id=excluded.group_id, total_chapters=excluded.total_chapters,
                   last_refresh=excluded.last_refresh",
                params![
                    b.source_url, b.book_url, b.name, b.author, b.kind, b.intro, b.cover_path, b.toc_url,
                    b.latest_chapter_title, b.word_count, origin, b.local_path, b.local_format, b.group_id,
                    b.total_chapters, b.last_refresh
                ],
            )
            .map_err(|e| XyError::storage(format!("upsert_book: {e}")))?;
        self.conn
            .query_row(
                "SELECT id FROM books WHERE source_url=?1 AND book_url=?2",
                params![b.source_url, b.book_url],
                |r| r.get(0),
            )
            .map_err(|e| XyError::storage(format!("book id: {e}")))
    }

    pub fn get_book(&self, id: i64) -> Result<Option<Book>> {
        self.conn
            .query_row(
                "SELECT id,source_url,book_url,name,author,kind,intro,cover_path,toc_url,latest_chapter_title,word_count,origin,local_path,local_format,group_id,total_chapters,last_refresh FROM books WHERE id=?1",
                params![id], row_to_book,
            )
            .optional()
            .map_err(|e| XyError::storage(format!("get_book: {e}")))
    }

    pub fn list_books(&self) -> Result<Vec<Book>> {
        let mut stmt = self.conn.prepare("SELECT id,source_url,book_url,name,author,kind,intro,cover_path,toc_url,latest_chapter_title,word_count,origin,local_path,local_format,group_id,total_chapters,last_refresh FROM books ORDER BY last_refresh DESC, id DESC").map_err(|e| XyError::storage(format!("list_books: {e}")))?;
        let rows = stmt
            .query_map([], row_to_book)
            .map_err(|e| XyError::storage(format!("list_books query: {e}")))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| XyError::storage(format!("list_books row: {e}")))?);
        }
        Ok(out)
    }

    pub fn replace_chapters(&self, book_id: i64, chapters: &[Chapter]) -> Result<()> {
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|e| XyError::storage(format!("tx: {e}")))?;
        tx.execute("DELETE FROM chapters WHERE book_id=?1", params![book_id])
            .map_err(|e| XyError::storage(format!("clear chapters: {e}")))?;
        for c in chapters {
            tx.execute(
                "INSERT INTO chapters (book_id,idx,title,url,base_url,is_volume,is_vip,cached) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![book_id, c.idx as i64, c.title, c.url, c.base_url, c.is_volume as i64, c.is_vip as i64, c.cached as i64],
            ).map_err(|e| XyError::storage(format!("insert chapter: {e}")))?;
        }
        tx.execute(
            "UPDATE books SET total_chapters=?1 WHERE id=?2",
            params![chapters.len() as i64, book_id],
        )
        .map_err(|e| XyError::storage(format!("update total: {e}")))?;
        tx.commit()
            .map_err(|e| XyError::storage(format!("commit chapters: {e}")))
    }

    pub fn list_chapters(&self, book_id: i64) -> Result<Vec<Chapter>> {
        let mut stmt = self.conn.prepare("SELECT book_id,idx,title,url,base_url,is_volume,is_vip,cached FROM chapters WHERE book_id=?1 ORDER BY idx").map_err(|e| XyError::storage(format!("list_chapters: {e}")))?;
        let rows = stmt
            .query_map(params![book_id], |r| {
                Ok(Chapter {
                    book_id: r.get(0)?,
                    idx: r.get::<_, i64>(1)? as usize,
                    title: r.get(2)?,
                    url: r.get(3)?,
                    base_url: r.get(4)?,
                    is_volume: r.get::<_, i64>(5)? != 0,
                    is_vip: r.get::<_, i64>(6)? != 0,
                    cached: r.get::<_, i64>(7)? != 0,
                })
            })
            .map_err(|e| XyError::storage(format!("list_chapters query: {e}")))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| XyError::storage(format!("list_chapters row: {e}")))?);
        }
        Ok(out)
    }

    pub fn cache_chapter_content(
        &self,
        book_id: i64,
        idx: usize,
        content: &str,
        updated_at: i64,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO chapter_cache (book_id,idx,content,updated_at) VALUES (?1,?2,?3,?4) ON CONFLICT(book_id,idx) DO UPDATE SET content=excluded.content, updated_at=excluded.updated_at",
            params![book_id, idx as i64, content, updated_at],
        ).map_err(|e| XyError::storage(format!("cache content: {e}")))?;
        self.conn
            .execute(
                "UPDATE chapters SET cached=1 WHERE book_id=?1 AND idx=?2",
                params![book_id, idx as i64],
            )
            .map_err(|e| XyError::storage(format!("mark cached: {e}")))?;
        Ok(())
    }

    pub fn get_cached_content(&self, book_id: i64, idx: usize) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT content FROM chapter_cache WHERE book_id=?1 AND idx=?2",
                params![book_id, idx as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| XyError::storage(format!("get cached: {e}")))
    }

    pub fn save_progress(&self, p: &Progress) -> Result<()> {
        self.conn.execute(
            "INSERT INTO read_progress (book_id,chapter_idx,chapter_char_offset,chapter_title,percent,updated_at,device_id) VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(book_id) DO UPDATE SET chapter_idx=excluded.chapter_idx, chapter_char_offset=excluded.chapter_char_offset, chapter_title=excluded.chapter_title, percent=excluded.percent, updated_at=excluded.updated_at, device_id=excluded.device_id
             WHERE excluded.updated_at >= read_progress.updated_at",
            params![p.book_id, p.anchor.chapter_idx as i64, p.anchor.char_offset as i64, p.chapter_title, p.percent, p.updated_at, p.device_id],
        ).map_err(|e| XyError::storage(format!("save_progress: {e}")))?;
        Ok(())
    }

    pub fn get_progress(&self, book_id: i64) -> Result<Option<Progress>> {
        self.conn.query_row(
            "SELECT book_id,chapter_idx,chapter_char_offset,chapter_title,percent,updated_at,device_id FROM read_progress WHERE book_id=?1",
            params![book_id],
            |r| Ok(Progress { book_id: r.get(0)?, anchor: Anchor::new(r.get::<_, i64>(1)? as usize, r.get::<_, i64>(2)? as usize), chapter_title: r.get(3)?, percent: r.get(4)?, updated_at: r.get(5)?, device_id: r.get(6)? }),
        ).optional().map_err(|e| XyError::storage(format!("get_progress: {e}")))
    }

    /// 从书架移除书籍及其章节/缓存/进度/书签（不可恢复）。
    pub fn delete_book(&self, book_id: i64) -> Result<()> {
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|e| XyError::storage(format!("tx: {e}")))?;
        for table in [
            "chapter_cache",
            "chapters",
            "read_progress",
            "bookmarks",
            "highlights",
        ] {
            tx.execute(
                &format!("DELETE FROM {table} WHERE book_id=?1"),
                params![book_id],
            )
            .map_err(|e| XyError::storage(format!("clear {table}: {e}")))?;
        }
        tx.execute("DELETE FROM books WHERE id=?1", params![book_id])
            .map_err(|e| XyError::storage(format!("delete book: {e}")))?;
        tx.commit()
            .map_err(|e| XyError::storage(format!("commit delete book: {e}")))
    }

    pub fn list_bookmarks(&self, book_id: i64) -> Result<Vec<Bookmark>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,book_id,chapter_idx,chapter_char_offset,excerpt,note,color,created_at,updated_at FROM bookmarks WHERE book_id=?1 ORDER BY chapter_idx, chapter_char_offset, created_at"
        ).map_err(|e| XyError::storage(format!("list_bookmarks: {e}")))?;
        let rows = stmt
            .query_map(params![book_id], |r| {
                Ok(Bookmark {
                    id: r.get(0)?,
                    book_id: r.get(1)?,
                    chapter_idx: r.get::<_, i64>(2)? as usize,
                    char_offset: r.get::<_, i64>(3)? as usize,
                    excerpt: r.get(4)?,
                    note: r.get(5)?,
                    color: r.get(6)?,
                    created_at: r.get(7)?,
                    updated_at: r.get(8)?,
                })
            })
            .map_err(|e| XyError::storage(format!("list_bookmarks query: {e}")))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| XyError::storage(format!("list_bookmarks row: {e}")))?);
        }
        Ok(out)
    }

    pub fn save_bookmark(&self, b: &Bookmark) -> Result<()> {
        self.conn.execute(
            "INSERT INTO bookmarks (id,book_id,chapter_idx,chapter_char_offset,excerpt,note,color,created_at,updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)
             ON CONFLICT(id) DO UPDATE SET chapter_idx=excluded.chapter_idx, chapter_char_offset=excluded.chapter_char_offset,
               excerpt=excluded.excerpt, note=excluded.note, color=excluded.color, updated_at=excluded.updated_at",
            params![b.id, b.book_id, b.chapter_idx as i64, b.char_offset as i64, b.excerpt, b.note, b.color, b.created_at, b.updated_at],
        ).map_err(|e| XyError::storage(format!("save_bookmark: {e}")))?;
        Ok(())
    }

    pub fn delete_bookmark(&self, bookmark_id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM bookmarks WHERE id=?1", params![bookmark_id])
            .map_err(|e| XyError::storage(format!("delete_bookmark: {e}")))?;
        Ok(())
    }

    // ── 替换规则 / 设置 ─────────────────────────────────────────────────

    pub fn upsert_replace_rule(&self, r: &ReplaceRule) -> Result<i64> {
        let scope = match r.scope {
            ReplaceScope::Title => "title",
            ReplaceScope::Content => "content",
            ReplaceScope::All => "all",
        };
        match r.id {
            Some(id) => {
                self.conn.execute("UPDATE replace_rules SET name=?1,group_name=?2,pattern=?3,replacement=?4,is_regex=?5,scope=?6,enabled=?7,sort_order=?8,raw_json=?9 WHERE id=?10",
                    params![r.name, r.group_name, r.pattern, r.replacement, r.is_regex as i64, scope, r.enabled as i64, r.sort_order, r.raw_json, id]).map_err(|e| XyError::storage(format!("update replace: {e}")))?;
                Ok(id)
            }
            None => {
                self.conn.execute("INSERT INTO replace_rules (name,group_name,pattern,replacement,is_regex,scope,enabled,sort_order,raw_json) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                    params![r.name, r.group_name, r.pattern, r.replacement, r.is_regex as i64, scope, r.enabled as i64, r.sort_order, r.raw_json]).map_err(|e| XyError::storage(format!("insert replace: {e}")))?;
                Ok(self.conn.last_insert_rowid())
            }
        }
    }

    pub fn list_replace_rules(&self, only_enabled: bool) -> Result<Vec<ReplaceRule>> {
        let sql = if only_enabled {
            "SELECT id,name,group_name,pattern,replacement,is_regex,scope,enabled,sort_order,raw_json FROM replace_rules WHERE enabled=1 ORDER BY sort_order,id"
        } else {
            "SELECT id,name,group_name,pattern,replacement,is_regex,scope,enabled,sort_order,raw_json FROM replace_rules ORDER BY sort_order,id"
        };
        let mut stmt = self
            .conn
            .prepare(sql)
            .map_err(|e| XyError::storage(format!("list_replace: {e}")))?;
        let rows = stmt
            .query_map([], |r| {
                let scope: String = r.get(6)?;
                Ok(ReplaceRule {
                    id: Some(r.get(0)?),
                    name: r.get(1)?,
                    group_name: r.get(2)?,
                    pattern: r.get(3)?,
                    replacement: r.get(4)?,
                    is_regex: r.get::<_, i64>(5)? != 0,
                    scope: match scope.as_str() {
                        "title" => ReplaceScope::Title,
                        "content" => ReplaceScope::Content,
                        _ => ReplaceScope::All,
                    },
                    enabled: r.get::<_, i64>(7)? != 0,
                    sort_order: r.get(8)?,
                    raw_json: r.get(9)?,
                })
            })
            .map_err(|e| XyError::storage(format!("list_replace query: {e}")))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| XyError::storage(format!("list_replace row: {e}")))?);
        }
        Ok(out)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute("INSERT INTO app_settings (key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key, value]).map_err(|e| XyError::storage(format!("set_setting: {e}")))?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM app_settings WHERE key=?1",
                params![key],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| XyError::storage(format!("get_setting: {e}")))
    }
}

fn row_to_book_source(r: &rusqlite::Row<'_>) -> rusqlite::Result<BookSource> {
    Ok(BookSource {
        url: r.get(0)?,
        name: r.get(1)?,
        group_name: r.get(2)?,
        source_type: r.get(3)?,
        enabled: r.get::<_, i64>(4)? != 0,
        enabled_explore: r.get::<_, i64>(5)? != 0,
        enabled_cookie_jar: r.get::<_, i64>(6)? != 0,
        sort_order: r.get(7)?,
        header_json: r.get(8)?,
        login_url: r.get(9)?,
        login_ui: r.get(10)?,
        login_check_js: r.get(11)?,
        cover_decode_js: r.get(12)?,
        book_url_pattern: r.get(13)?,
        search_url: r.get(14)?,
        explore_url: r.get(15)?,
        rule_search_json: r.get(16)?,
        rule_explore_json: r.get(17)?,
        rule_book_info_json: r.get(18)?,
        rule_toc_json: r.get(19)?,
        rule_content_json: r.get(20)?,
        js_lib: r.get(21)?,
        comment: r.get(22)?,
        respond_time: r.get(23)?,
        weight: r.get(24)?,
        last_update_time: r.get(25)?,
        raw_json: r.get(26)?,
    })
}

fn row_to_book(r: &rusqlite::Row<'_>) -> rusqlite::Result<Book> {
    let origin: String = r.get(11)?;
    Ok(Book {
        id: Some(r.get(0)?),
        source_url: r.get(1)?,
        book_url: r.get(2)?,
        name: r.get(3)?,
        author: r.get(4)?,
        kind: r.get(5)?,
        intro: r.get(6)?,
        cover_path: r.get(7)?,
        toc_url: r.get(8)?,
        latest_chapter_title: r.get(9)?,
        word_count: r.get(10)?,
        origin: if origin == "local" {
            BookOrigin::Local
        } else {
            BookOrigin::Online
        },
        local_path: r.get(12)?,
        local_format: r.get(13)?,
        group_id: r.get(14)?,
        total_chapters: r.get(15)?,
        last_refresh: r.get(16)?,
    })
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string())
}
fn i64v(v: &Value, k: &str) -> Option<i64> {
    v.get(k).and_then(|x| x.as_i64())
}
fn jstr(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}
fn b(v: &Value, k: &str, default: bool) -> bool {
    v.get(k).and_then(|x| x.as_bool()).unwrap_or(default)
}

/// 解析 Legado 书源对象（字段名对齐 bookSourceUrl/bookSourceName/ruleSearch...）。
pub fn parse_legado_source(v: &Value) -> Result<BookSource> {
    if !v.is_object() {
        return Err(XyError::parse("书源条目不是对象"));
    }
    let url = s(v, "bookSourceUrl").ok_or_else(|| XyError::parse("缺少 bookSourceUrl"))?;
    let name = s(v, "bookSourceName").ok_or_else(|| XyError::parse("缺少 bookSourceName"))?;
    if url.trim().is_empty() || name.trim().is_empty() {
        return Err(XyError::parse("bookSourceUrl/bookSourceName 不能为空"));
    }
    Ok(BookSource {
        url,
        name,
        group_name: s(v, "bookSourceGroup"),
        source_type: i64v(v, "bookSourceType").unwrap_or(0) as i32,
        enabled: b(v, "enabled", true),
        enabled_explore: b(v, "enabledExplore", false),
        enabled_cookie_jar: b(v, "enabledCookieJar", false),
        sort_order: i64v(v, "customOrder").unwrap_or(0),
        header_json: jstr(v, "header"),
        login_url: s(v, "loginUrl"),
        login_ui: s(v, "loginUi"),
        login_check_js: s(v, "loginCheckJs"),
        cover_decode_js: s(v, "coverDecodeJs"),
        book_url_pattern: s(v, "bookUrlPattern"),
        search_url: s(v, "searchUrl"),
        explore_url: s(v, "exploreUrl"),
        rule_search_json: jstr(v, "ruleSearch"),
        rule_explore_json: jstr(v, "ruleExplore"),
        rule_book_info_json: jstr(v, "ruleBookInfo"),
        rule_toc_json: jstr(v, "ruleToc"),
        rule_content_json: jstr(v, "ruleContent"),
        js_lib: jstr(v, "jsLib"),
        comment: s(v, "comment"),
        respond_time: i64v(v, "respondTime"),
        weight: v.get("weight").and_then(|x| x.as_f64()).unwrap_or(0.0),
        last_update_time: i64v(v, "lastUpdateTime").unwrap_or(0),
        raw_json: serde_json::to_string(v).map_err(|e| XyError::parse(format!("raw_json: {e}")))?,
    })
}

/// 手工 UPSERT 且未保留 raw_json 时的导出重建：按 Legado 字段名回填全部已知字段。
fn export_source_fields(s: &BookSource) -> Value {
    fn put_json_str(obj: &mut serde_json::Map<String, Value>, key: &str, raw: &str) {
        if raw.trim().is_empty() {
            return;
        }
        match serde_json::from_str::<Value>(raw) {
            Ok(v) => {
                obj.insert(key.to_string(), v);
            }
            Err(_) => {
                obj.insert(key.to_string(), Value::String(raw.to_string()));
            }
        }
    }
    let mut o = serde_json::Map::new();
    o.insert("bookSourceUrl".into(), Value::String(s.url.clone()));
    o.insert("bookSourceName".into(), Value::String(s.name.clone()));
    if let Some(v) = &s.group_name {
        o.insert("bookSourceGroup".into(), Value::String(v.clone()));
    }
    o.insert("bookSourceType".into(), serde_json::json!(s.source_type));
    o.insert("enabled".into(), Value::Bool(s.enabled));
    o.insert("enabledExplore".into(), Value::Bool(s.enabled_explore));
    o.insert("enabledCookieJar".into(), Value::Bool(s.enabled_cookie_jar));
    o.insert("customOrder".into(), serde_json::json!(s.sort_order));
    put_json_str(&mut o, "header", &s.header_json);
    for (key, v) in [
        ("loginUrl", &s.login_url),
        ("loginUi", &s.login_ui),
        ("loginCheckJs", &s.login_check_js),
        ("coverDecodeJs", &s.cover_decode_js),
        ("bookUrlPattern", &s.book_url_pattern),
        ("searchUrl", &s.search_url),
        ("exploreUrl", &s.explore_url),
        ("comment", &s.comment),
    ] {
        if let Some(v) = v {
            o.insert(key.into(), Value::String(v.clone()));
        }
    }
    if !s.js_lib.trim().is_empty() {
        o.insert("jsLib".into(), Value::String(s.js_lib.clone()));
    }
    put_json_str(&mut o, "ruleSearch", &s.rule_search_json);
    put_json_str(&mut o, "ruleExplore", &s.rule_explore_json);
    put_json_str(&mut o, "ruleBookInfo", &s.rule_book_info_json);
    put_json_str(&mut o, "ruleToc", &s.rule_toc_json);
    put_json_str(&mut o, "ruleContent", &s.rule_content_json);
    if let Some(v) = s.respond_time {
        o.insert("respondTime".into(), serde_json::json!(v));
    }
    if s.weight != 0.0 {
        o.insert("weight".into(), serde_json::json!(s.weight));
    }
    if s.last_update_time != 0 {
        o.insert(
            "lastUpdateTime".into(),
            serde_json::json!(s.last_update_time),
        );
    }
    Value::Object(o)
}

// ── 订阅（T32）────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubscriptionView {
    pub feed_id: i64,
    pub url: String,
    pub title: String,
    pub site_url: String,
    pub description: String,
    pub group_name: String,
    pub starred: bool,
    pub enabled: bool,
    pub unread_count: i64,
    pub article_count: i64,
    pub last_fetch_at: i64,
    pub last_status: String,
    pub last_error: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedArticle {
    pub id: i64,
    pub feed_id: i64,
    pub guid: String,
    pub url: String,
    pub title: String,
    pub author: String,
    pub published_at: i64,
    pub summary: String,
    pub content_html: String,
    pub content_text: String,
    pub read: bool,
    pub starred: bool,
    pub read_at: i64,
    pub fetched_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFeedArticle {
    pub guid: String,
    pub url: String,
    pub title: String,
    pub author: String,
    pub published_at: i64,
    pub summary: String,
    pub content_html: String,
    pub content_text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedFetchMeta {
    pub feed_id: i64,
    pub etag: String,
    pub last_modified: String,
    pub last_fetch_at: i64,
    pub last_status: String,
    pub last_error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeedUpsertResult {
    pub feed_id: i64,
    pub added: usize,
    pub updated: usize,
}

impl Storage {
    /// 将抓取到的订阅写入数据库；同一 (feed_id, guid) 只更新内容，保留已读/收藏。
    pub fn upsert_feed(
        &self,
        url: &str,
        title: &str,
        site_url: &str,
        description: &str,
        group_name: &str,
        articles: &[NewFeedArticle],
        fetched_at: i64,
        etag: Option<&str>,
        last_modified: Option<&str>,
        keep_existing_group: bool,
    ) -> Result<FeedUpsertResult> {
        let url = url.trim();
        if url.is_empty() {
            return Err(XyError::parse("订阅地址不能为空"));
        }
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|e| XyError::storage(format!("tx: {e}")))?;
        let final_title = if title.trim().is_empty() {
            url
        } else {
            title.trim()
        };
        tx.execute(
            "INSERT INTO feeds(url,title,site_url,description,last_fetch_at,last_status,last_error,etag,last_modified)
             VALUES (?1,?2,?3,?4,?5,'ok','',COALESCE(?6,''),COALESCE(?7,''))
             ON CONFLICT(url) DO UPDATE SET
               title=CASE WHEN excluded.title<>'' THEN excluded.title ELSE feeds.title END,
               site_url=CASE WHEN excluded.site_url<>'' THEN excluded.site_url ELSE feeds.site_url END,
               description=CASE WHEN excluded.description<>'' THEN excluded.description ELSE feeds.description END,
               last_fetch_at=excluded.last_fetch_at,
               last_status='ok',
               last_error='',
               etag=COALESCE(?6, feeds.etag),
               last_modified=COALESCE(?7, feeds.last_modified)",
            rusqlite::params![url, final_title, site_url.trim(), description.trim(), fetched_at, etag, last_modified],
        ).map_err(|e| XyError::storage(format!("upsert feed: {e}")))?;
        let feed_id: i64 = tx
            .query_row("SELECT id FROM feeds WHERE url=?1", [url], |r| r.get(0))
            .map_err(|e| XyError::storage(format!("feed id: {e}")))?;
        if keep_existing_group {
            tx.execute(
                "INSERT OR IGNORE INTO subscriptions(feed_id, group_name, created_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![feed_id, group_name.trim(), fetched_at],
            ).map_err(|e| XyError::storage(format!("insert subscription: {e}")))?;
        } else {
            tx.execute(
                "INSERT INTO subscriptions(feed_id, group_name, created_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(feed_id) DO UPDATE SET group_name=CASE WHEN ?2<>'' THEN ?2 ELSE subscriptions.group_name END",
                rusqlite::params![feed_id, group_name.trim(), fetched_at],
            ).map_err(|e| XyError::storage(format!("upsert subscription: {e}")))?;
        }
        let mut added = 0usize;
        let mut updated = 0usize;
        for a in articles {
            let guid = a.guid.trim();
            if guid.is_empty() {
                continue;
            }
            let exists: bool = tx
                .query_row(
                    "SELECT 1 FROM feed_articles WHERE feed_id=?1 AND guid=?2",
                    rusqlite::params![feed_id, guid],
                    |_| Ok(()),
                )
                .optional()
                .map_err(|e| XyError::storage(format!("article exists: {e}")))?
                .is_some();
            tx.execute(
                "INSERT INTO feed_articles(feed_id,guid,url,title,author,published_at,summary,content_html,content_text,fetched_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
                 ON CONFLICT(feed_id,guid) DO UPDATE SET
                   url=CASE WHEN excluded.url<>'' THEN excluded.url ELSE feed_articles.url END,
                   title=excluded.title,
                   author=CASE WHEN excluded.author<>'' THEN excluded.author ELSE feed_articles.author END,
                   published_at=CASE WHEN excluded.published_at>0 THEN excluded.published_at ELSE feed_articles.published_at END,
                   summary=CASE WHEN excluded.summary<>'' THEN excluded.summary ELSE feed_articles.summary END,
                   content_html=CASE WHEN excluded.content_html<>'' THEN excluded.content_html ELSE feed_articles.content_html END,
                   content_text=CASE WHEN excluded.content_text<>'' THEN excluded.content_text ELSE feed_articles.content_text END,
                   fetched_at=excluded.fetched_at",
                rusqlite::params![feed_id, guid, a.url.trim(), a.title.trim(), a.author.trim(), a.published_at, a.summary, a.content_html, a.content_text, fetched_at],
            ).map_err(|e| XyError::storage(format!("upsert article: {e}")))?;
            if exists {
                updated += 1;
            } else {
                added += 1;
            }
        }
        tx.commit()
            .map_err(|e| XyError::storage(format!("commit feed: {e}")))?;
        Ok(FeedUpsertResult {
            feed_id,
            added,
            updated,
        })
    }

    pub fn record_feed_failure(
        &self,
        feed_id: i64,
        status: &str,
        error: &str,
        at: i64,
    ) -> Result<()> {
        self.conn
            .execute(
                "UPDATE feeds SET last_fetch_at=?2, last_status=?3, last_error=?4 WHERE id=?1",
                rusqlite::params![feed_id, at, status, error],
            )
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("record feed failure: {e}")))
    }

    pub fn feed_fetch_meta(&self, feed_id: i64) -> Result<Option<FeedFetchMeta>> {
        self.conn
            .query_row(
                "SELECT id, COALESCE(etag,''), COALESCE(last_modified,''), last_fetch_at, COALESCE(last_status,''), COALESCE(last_error,'') FROM feeds WHERE id=?1",
                [feed_id],
                |r| Ok(FeedFetchMeta { feed_id: r.get(0)?, etag: r.get(1)?, last_modified: r.get(2)?, last_fetch_at: r.get(3)?, last_status: r.get(4)?, last_error: r.get(5)? }),
            )
            .optional()
            .map_err(|e| XyError::storage(format!("feed meta: {e}")))
    }

    pub fn list_subscriptions(&self) -> Result<Vec<SubscriptionView>> {
        let mut stmt = self.conn.prepare(
            "SELECT f.id, f.url, COALESCE(f.title,''), COALESCE(f.site_url,''), COALESCE(f.description,''),
                    COALESCE(s.group_name,''), COALESCE(s.starred,0), f.enabled,
                    (SELECT COUNT(*) FROM feed_articles a WHERE a.feed_id=f.id AND a.read=0),
                    (SELECT COUNT(*) FROM feed_articles a WHERE a.feed_id=f.id),
                    f.last_fetch_at, COALESCE(f.last_status,''), COALESCE(f.last_error,'')
             FROM feeds f JOIN subscriptions s ON s.feed_id=f.id
             ORDER BY f.sort_order ASC, COALESCE(s.created_at,0) ASC, f.id ASC",
        ).map_err(|e| XyError::storage(format!("list subscriptions: {e}")))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(SubscriptionView {
                    feed_id: r.get(0)?,
                    url: r.get(1)?,
                    title: r.get(2)?,
                    site_url: r.get(3)?,
                    description: r.get(4)?,
                    group_name: r.get(5)?,
                    starred: r.get::<_, i64>(6)? != 0,
                    enabled: r.get::<_, i64>(7)? != 0,
                    unread_count: r.get(8)?,
                    article_count: r.get(9)?,
                    last_fetch_at: r.get(10)?,
                    last_status: r.get(11)?,
                    last_error: r.get(12)?,
                })
            })
            .map_err(|e| XyError::storage(format!("list subscriptions: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| XyError::storage(format!("row subscriptions: {e}")))?);
        }
        Ok(out)
    }

    pub fn delete_subscription(&self, feed_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM feeds WHERE id=?1", [feed_id])
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("delete subscription: {e}")))
    }

    pub fn set_subscription_group(&self, feed_id: i64, group: &str) -> Result<()> {
        self.conn
            .execute(
                "UPDATE subscriptions SET group_name=?2 WHERE feed_id=?1",
                rusqlite::params![feed_id, group.trim()],
            )
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("set subscription group: {e}")))
    }

    pub fn set_subscription_starred(&self, feed_id: i64, starred: bool) -> Result<()> {
        self.conn
            .execute(
                "UPDATE subscriptions SET starred=?2 WHERE feed_id=?1",
                rusqlite::params![feed_id, starred as i64],
            )
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("set subscription starred: {e}")))
    }

    pub fn set_feed_enabled(&self, feed_id: i64, enabled: bool) -> Result<()> {
        self.conn
            .execute(
                "UPDATE feeds SET enabled=?2 WHERE id=?1",
                rusqlite::params![feed_id, enabled as i64],
            )
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("set feed enabled: {e}")))
    }

    /// filter: all / unread / starred
    pub fn list_feed_articles(&self, feed_id: i64, filter: &str) -> Result<Vec<FeedArticle>> {
        let cond = match filter {
            "unread" => " AND a.read=0",
            "starred" => " AND a.starred=1",
            _ => "",
        };
        let sql = format!(
            "SELECT a.id,a.feed_id,a.guid,COALESCE(a.url,''),a.title,COALESCE(a.author,''),a.published_at,COALESCE(a.summary,''),COALESCE(a.content_html,''),COALESCE(a.content_text,''),a.read,a.starred,a.read_at,a.fetched_at
             FROM feed_articles a WHERE a.feed_id=?1{cond} ORDER BY a.published_at DESC, a.id DESC"
        );
        let mut stmt = self
            .conn
            .prepare(&sql)
            .map_err(|e| XyError::storage(format!("list articles: {e}")))?;
        let rows = stmt
            .query_map([feed_id], Self::row_to_article)
            .map_err(|e| XyError::storage(format!("list articles: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| XyError::storage(format!("row article: {e}")))?);
        }
        Ok(out)
    }

    fn row_to_article(r: &rusqlite::Row<'_>) -> rusqlite::Result<FeedArticle> {
        Ok(FeedArticle {
            id: r.get(0)?,
            feed_id: r.get(1)?,
            guid: r.get(2)?,
            url: r.get(3)?,
            title: r.get(4)?,
            author: r.get(5)?,
            published_at: r.get(6)?,
            summary: r.get(7)?,
            content_html: r.get(8)?,
            content_text: r.get(9)?,
            read: r.get::<_, i64>(10)? != 0,
            starred: r.get::<_, i64>(11)? != 0,
            read_at: r.get(12)?,
            fetched_at: r.get(13)?,
        })
    }

    pub fn get_feed_article(&self, article_id: i64) -> Result<Option<FeedArticle>> {
        self.conn
            .query_row(
                "SELECT id,feed_id,guid,COALESCE(url,''),title,COALESCE(author,''),published_at,COALESCE(summary,''),COALESCE(content_html,''),COALESCE(content_text,''),read,starred,read_at,fetched_at FROM feed_articles WHERE id=?1",
                [article_id],
                Self::row_to_article,
            )
            .optional()
            .map_err(|e| XyError::storage(format!("get article: {e}")))
    }

    pub fn set_article_read(&self, article_id: i64, read: bool, at: i64) -> Result<()> {
        self.conn
            .execute(
                "UPDATE feed_articles SET read=?2, read_at=CASE WHEN ?2=1 THEN ?3 ELSE 0 END WHERE id=?1",
                rusqlite::params![article_id, read as i64, at],
            )
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("set article read: {e}")))
    }

    pub fn set_article_starred(&self, article_id: i64, starred: bool) -> Result<()> {
        self.conn
            .execute(
                "UPDATE feed_articles SET starred=?2 WHERE id=?1",
                rusqlite::params![article_id, starred as i64],
            )
            .map(|_| ())
            .map_err(|e| XyError::storage(format!("set article starred: {e}")))
    }

    pub fn mark_feed_read(&self, feed_id: i64, at: i64) -> Result<usize> {
        let n = self
            .conn
            .execute(
                "UPDATE feed_articles SET read=1, read_at=?2 WHERE feed_id=?1 AND read=0",
                rusqlite::params![feed_id, at],
            )
            .map_err(|e| XyError::storage(format!("mark feed read: {e}")))?;
        Ok(n)
    }
}
