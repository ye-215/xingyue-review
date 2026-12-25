use std::collections::BTreeMap;

use rusqlite::types::Value as SqlValue;
use rusqlite::{params_from_iter, Transaction};
use serde_json::{Map, Value};
use xy_reader_data::{BackupSnapshot, BackupStore, DataError};

use crate::database::connection::db_err;
use crate::database::stores::reading_session_store::rebuild_all_summaries_tx;
use crate::database::SqliteReaderStore;

/// (逻辑数据集名, 物理表, 导出时排除的列)
/// 只包含用户权威数据；缓存表不在此清单内。
const DATASETS: &[(&str, &str, &[&str])] = &[
    ("sources", "book_sources", &[]),
    ("source_groups", "book_source_groups", &[]),
    ("book_series", "book_series", &[]),
    ("books", "books", &[]),
    ("local_book_files", "local_book_files", &[]),
    ("chapters", "chapters", &[]),
    ("reading_progress", "read_progress", &[]),
    ("bookmarks", "bookmarks", &[]),
    ("source_group_members", "book_source_group_members", &[]),
    ("book_groups", "book_groups", &[]),
    ("book_group_members", "book_group_members", &[]),
    ("reader_settings", "app_settings", &[]),
    ("subscription_sources", "subscription_sources", &[]),
    // 正文缓存字段不进入备份，只保留订阅条目元数据与用户字段（已读/进度）。
    (
        "subscription_articles",
        "subscription_articles",
        &["content", "content_key"],
    ),
    ("reading_sessions", "reading_sessions", &[]),
    ("replace_rules", "replace_rules", &[]),
    ("txt_toc_rules", "txt_toc_rules", &[]),
    ("dict_rules", "dict_rules", &[]),
];

fn json_to_sql(value: &Value) -> Result<SqlValue, DataError> {
    match value {
        Value::Null => Ok(SqlValue::Null),
        Value::Bool(flag) => Ok(SqlValue::Integer(i64::from(*flag))),
        Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                Ok(SqlValue::Integer(integer))
            } else if let Some(real) = number.as_f64() {
                Ok(SqlValue::Real(real))
            } else {
                Err(DataError::Invalid("不支持的数值类型".into()))
            }
        }
        Value::String(text) => Ok(SqlValue::Text(text.clone())),
        _ => Err(DataError::Invalid("行字段只能是标量值".into())),
    }
}

fn sql_to_json(value: rusqlite::types::ValueRef<'_>) -> Result<Value, DataError> {
    use rusqlite::types::ValueRef;
    match value {
        ValueRef::Null => Ok(Value::Null),
        ValueRef::Integer(integer) => Ok(Value::from(integer)),
        ValueRef::Real(real) => Ok(Value::from(real)),
        ValueRef::Text(bytes) => String::from_utf8(bytes.to_vec())
            .map(Value::String)
            .map_err(|error| DataError::Invalid(format!("文本不是 UTF-8: {error}"))),
        ValueRef::Blob(_) => Err(DataError::Invalid("备份不支持 BLOB 字段".into())),
    }
}

fn export_table(
    conn: &rusqlite::Connection,
    table: &str,
    excluded: &[&str],
) -> Result<Vec<Value>, DataError> {
    let sql = format!("SELECT * FROM {table}");
    let mut statement = conn.prepare(&sql).map_err(db_err)?;
    let columns: Vec<String> = statement
        .column_names()
        .into_iter()
        .map(str::to_string)
        .collect();
    let included: Vec<usize> = columns
        .iter()
        .enumerate()
        .filter(|(_, name)| !excluded.contains(&name.as_str()))
        .map(|(index, _)| index)
        .collect();
    let mut rows = statement.query([]).map_err(db_err)?;
    let mut records = Vec::new();
    while let Some(row) = rows.next().map_err(db_err)? {
        let mut record = Map::new();
        for &index in &included {
            let value = row.get_ref(index).map_err(db_err)?;
            record.insert(columns[index].clone(), sql_to_json(value)?);
        }
        records.push(Value::Object(record));
    }
    Ok(records)
}

fn allowed_columns(
    tx: &Transaction<'_>,
    table: &str,
    excluded: &[&str],
) -> Result<Vec<String>, DataError> {
    let mut statement = tx
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(db_err)?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_err)?;
    let mut columns = Vec::new();
    for row in rows {
        let name = row.map_err(db_err)?;
        if !excluded.contains(&name.as_str()) {
            columns.push(name);
        }
    }
    Ok(columns)
}

fn insert_rows(
    tx: &Transaction<'_>,
    table: &str,
    excluded: &[&str],
    rows: &[Value],
) -> Result<(), DataError> {
    let allowed = allowed_columns(tx, table, excluded)?;
    if allowed.is_empty() {
        return Err(DataError::Invalid(format!("表 {table} 没有可恢复的列")));
    }
    for row in rows {
        let object = row
            .as_object()
            .ok_or_else(|| DataError::Invalid(format!("数据集 {table} 的行不是对象")))?;
        if object.is_empty() {
            return Err(DataError::Invalid(format!("数据集 {table} 存在空行")));
        }
        for key in object.keys() {
            if !allowed.iter().any(|column| column == key) {
                return Err(DataError::Invalid(format!(
                    "数据集 {table} 包含未知或禁止恢复的列: {key}"
                )));
            }
        }
        // 只按真实表结构中的列名与顺序生成 SQL，列名来自 PRAGMA 白名单并加引号。
        let columns: Vec<&str> = allowed
            .iter()
            .map(String::as_str)
            .filter(|column| object.contains_key(*column))
            .collect();
        if columns.is_empty() {
            return Err(DataError::Invalid(format!("数据集 {table} 的行缺少有效列")));
        }
        let quoted: Vec<String> = columns
            .iter()
            .map(|column| format!("\"{column}\""))
            .collect();
        let placeholders: Vec<String> = (1..=columns.len()).map(|i| format!("?{i}")).collect();
        let sql = format!(
            "INSERT INTO {table} ({}) VALUES ({})",
            quoted.join(", "),
            placeholders.join(", ")
        );
        let values: Vec<SqlValue> = columns
            .iter()
            .map(|column| json_to_sql(&object[*column]))
            .collect::<Result<_, _>>()?;
        tx.execute(&sql, params_from_iter(values)).map_err(db_err)?;
    }
    Ok(())
}

impl BackupStore for SqliteReaderStore {
    fn current_schema_version(&self) -> Result<i64, DataError> {
        self.schema_version()
    }

    fn export_snapshot(&self) -> Result<BackupSnapshot, DataError> {
        let conn = self.lock()?;
        let schema_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let mut datasets = Map::new();
        for &(dataset, table, excluded) in DATASETS {
            let rows = export_table(&conn, table, excluded)?;
            datasets.insert(dataset.to_string(), Value::Array(rows));
        }
        Ok(BackupSnapshot {
            schema_version,
            datasets,
        })
    }

    fn restore_snapshot(&self, payload: &Map<String, Value>) -> Result<(), DataError> {
        let expected: BTreeMap<&str, &str> = DATASETS
            .iter()
            .map(|&(dataset, table, _)| (dataset, table))
            .collect();
        for dataset in payload.keys() {
            if !expected.contains_key(dataset.as_str()) {
                return Err(DataError::Invalid(format!("备份包含未知数据集: {dataset}")));
            }
        }
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        // 先删子表再删父表；全部在一个事务中，失败自动回滚。
        for &(_, table, _) in DATASETS.iter().rev() {
            tx.execute(&format!("DELETE FROM {table}"), [])
                .map_err(db_err)?;
        }
        for &(dataset, table, excluded) in DATASETS {
            let rows = payload
                .get(dataset)
                .and_then(Value::as_array)
                .ok_or_else(|| DataError::Invalid(format!("备份缺少数据集: {dataset}")))?;
            insert_rows(&tx, table, excluded, rows)?;
        }
        // 汇总表是派生数据：恢复权威会话后按当前本地日期端口全量重建。
        let local_date = self.local_date_provider();
        rebuild_all_summaries_tx(&tx, local_date.as_ref())?;
        let fk_violations: i64 = tx
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })
            .map_err(db_err)?;
        if fk_violations > 0 {
            return Err(DataError::Invalid(format!(
                "恢复后外键校验失败: {fk_violations} 行"
            )));
        }
        tx.commit().map_err(db_err)?;
        Ok(())
    }
}
