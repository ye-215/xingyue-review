use crate::database::connection::db_err;
use crate::DataError;
use xy_reader_model::{MAX_BOOK_GROUP_NAME_CHARS, RESERVED_BOOK_GROUP_NAMES};

pub(super) fn validate_group_name(name: &str) -> Result<String, DataError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(DataError::Invalid("分组名称不能为空".into()));
    }
    if trimmed.chars().count() > MAX_BOOK_GROUP_NAME_CHARS {
        return Err(DataError::Invalid(format!(
            "分组名称不能超过 {MAX_BOOK_GROUP_NAME_CHARS} 个字"
        )));
    }
    if RESERVED_BOOK_GROUP_NAMES.contains(&trimmed) {
        return Err(DataError::Invalid(
            "「全部」「默认」为内置分组名，不能使用".into(),
        ));
    }
    Ok(trimmed.to_string())
}

/// 兼容修复（GAP-067，schema v11 冻结不新增迁移）：旧库遗留的真实内置行
/// 归一为普通自定义分组，保留成员关系并清空 group_code，避免出现只读影子组。
/// 必须由写连接调用（读连接池为 query_only，不可写）。
pub(super) fn normalize_legacy_builtin_groups(
    conn: &rusqlite::Connection,
) -> Result<(), DataError> {
    conn.execute(
        "UPDATE book_groups SET is_builtin = 0, group_code = NULL
         WHERE is_builtin != 0 OR group_code IS NOT NULL",
        [],
    )
    .map_err(db_err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_legacy_builtin_rows_keeps_members_and_name() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE book_groups (id INTEGER PRIMARY KEY, name TEXT, is_builtin INTEGER, group_code TEXT);
             INSERT INTO book_groups (name, is_builtin, group_code) VALUES ('旧内置', 1, 'legacy');",
        )
        .unwrap();
        normalize_legacy_builtin_groups(&conn).unwrap();
        let row: (i64, Option<String>, String) = conn
            .query_row(
                "SELECT is_builtin, group_code, name FROM book_groups WHERE name = '旧内置'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(row.0, 0);
        assert!(row.1.is_none());
        assert_eq!(row.2, "旧内置");
    }
}
