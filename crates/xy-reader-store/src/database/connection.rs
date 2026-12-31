use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::DataError;
use rusqlite::{params, Connection, OpenFlags};
use xy_reader_model::LocalDateProvider;

use crate::database::migrations::MIGRATIONS;
use crate::local_date::DefaultLocalDateProvider;

pub(crate) fn db_err(error: rusqlite::Error) -> DataError {
    DataError::Storage(error.to_string())
}

pub(crate) fn unix_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

pub const READ_CONNECTIONS_DESKTOP: usize = 2;
pub const READ_CONNECTIONS_LOW_MEMORY: usize = 1;

/// 读连接档位：桌面 2 / 低配 1（`XINGYUE_LOW_MEMORY=1/true`）；内存库回退写连接。
pub fn default_read_connections() -> usize {
    let low = std::env::var("XINGYUE_LOW_MEMORY")
        .map(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes"))
        .unwrap_or(false);
    if low {
        READ_CONNECTIONS_LOW_MEMORY
    } else {
        READ_CONNECTIONS_DESKTOP
    }
}

pub struct SqliteReaderStore {
    /// 单写连接：所有写事务串行；WAL 下不阻塞只读连接快照。
    conn: Mutex<Connection>,
    /// 只读连接池（文件库桌面 2 / 低配 1；内存库为空时回退写连接）。
    readers: Vec<Mutex<Connection>>,
    next_read: AtomicUsize,
    local_date: Arc<dyn LocalDateProvider>,
}

impl SqliteReaderStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DataError> {
        Self::open_with_local_date_provider(path, Arc::new(DefaultLocalDateProvider::new()))
    }

    /// 以指定本地日期端口打开文件库（测试/平台注入确定性归日实现）。
    pub fn open_with_local_date_provider(
        path: impl AsRef<Path>,
        local_date: Arc<dyn LocalDateProvider>,
    ) -> Result<Self, DataError> {
        let path = path.as_ref();
        let conn = Connection::open(path).map_err(db_err)?;
        let mut store = Self::from_connection(conn, local_date)?;
        store.readers = open_readers(path, default_read_connections())?;
        Ok(store)
    }

    /// 只读打开已存在的数据库文件（M5-6 `xy-doctor`）：不建表、不迁移、不写 WAL/schema。
    /// 文件不存在时返回存储错误，绝不隐式创建新库。
    pub fn open_read_only(path: impl AsRef<Path>) -> Result<Self, DataError> {
        let path = path.as_ref();
        if !path.is_file() {
            return Err(DataError::Storage(format!(
                "数据库文件不存在：{}",
                path.display()
            )));
        }
        let conn =
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(db_err)?;
        conn.busy_timeout(std::time::Duration::from_millis(5000))
            .map_err(db_err)?;
        conn.execute_batch("PRAGMA query_only = ON;")
            .map_err(db_err)?;
        Ok(Self {
            conn: Mutex::new(conn),
            readers: Vec::new(),
            next_read: AtomicUsize::new(0),
            local_date: Arc::new(DefaultLocalDateProvider::new()),
        })
    }

    pub fn open_in_memory() -> Result<Self, DataError> {
        Self::open_in_memory_with_local_date_provider(Arc::new(DefaultLocalDateProvider::new()))
    }

    /// 以指定本地日期端口打开内存库（测试注入固定偏移/可切换偏移）。
    pub fn open_in_memory_with_local_date_provider(
        local_date: Arc<dyn LocalDateProvider>,
    ) -> Result<Self, DataError> {
        let conn = Connection::open_in_memory().map_err(db_err)?;
        Self::from_connection(conn, local_date)
    }

    fn from_connection(
        mut conn: Connection,
        local_date: Arc<dyn LocalDateProvider>,
    ) -> Result<Self, DataError> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
            .map_err(db_err)?;
        let _: String = conn
            .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
            .map_err(db_err)?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at INTEGER NOT NULL
            );",
        )
        .map_err(db_err)?;

        let current: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;

        for &(version, name, sql) in MIGRATIONS {
            if current < version {
                let tx = conn.transaction().map_err(db_err)?;
                tx.execute_batch(sql).map_err(db_err)?;
                tx.execute(
                    "INSERT INTO schema_migrations(version, name, applied_at) VALUES (?1, ?2, ?3)",
                    params![version, name, unix_now_ms()],
                )
                .map_err(db_err)?;
                tx.commit().map_err(db_err)?;
            }
        }

        Ok(Self {
            conn: Mutex::new(conn),
            readers: Vec::new(),
            next_read: AtomicUsize::new(0),
            local_date,
        })
    }

    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Connection>, DataError> {
        self.conn
            .lock()
            .map_err(|_| DataError::Storage("sqlite connection lock poisoned".into()))
    }

    /// 只读查询走只读连接池（轮询），写事务仍走单写连接；两者不共享连接锁。
    pub(crate) fn lock_read(&self) -> Result<MutexGuard<'_, Connection>, DataError> {
        if self.readers.is_empty() {
            return self.lock();
        }
        let index = self.next_read.fetch_add(1, Ordering::Relaxed) % self.readers.len();
        self.readers[index]
            .lock()
            .map_err(|_| DataError::Storage("sqlite read connection lock poisoned".into()))
    }

    pub fn read_pool_size(&self) -> usize {
        self.readers.len()
    }

    pub(crate) fn local_date_provider(&self) -> Arc<dyn LocalDateProvider> {
        self.local_date.clone()
    }

    /// 已应用的迁移（版本号升序）；只读查询。
    pub fn applied_migrations(&self) -> Result<Vec<(i64, String)>, DataError> {
        let conn = self.lock_read()?;
        let mut stmt = conn
            .prepare("SELECT version, name FROM schema_migrations ORDER BY version ASC")
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(db_err)?);
        }
        Ok(out)
    }

    /// 当前库内的用户表清单（sqlite_ 内部表除外）；只读查询。
    pub fn schema_tables(&self) -> Result<Vec<String>, DataError> {
        let conn = self.lock_read()?;
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' \
                 AND name NOT LIKE 'sqlite_%' ORDER BY name ASC",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(db_err)?);
        }
        Ok(out)
    }

    pub fn schema_version(&self) -> Result<i64, DataError> {
        let conn = self.lock_read()?;
        conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)
    }
}

fn open_readers(path: &Path, count: usize) -> Result<Vec<Mutex<Connection>>, DataError> {
    let mut readers = Vec::with_capacity(count);
    for _ in 0..count {
        let conn =
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(db_err)?;
        conn.busy_timeout(std::time::Duration::from_millis(5000))
            .map_err(db_err)?;
        conn.execute_batch("PRAGMA query_only = ON;")
            .map_err(db_err)?;
        readers.push(Mutex::new(conn));
    }
    Ok(readers)
}
