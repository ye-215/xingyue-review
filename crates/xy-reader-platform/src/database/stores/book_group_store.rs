use std::collections::BTreeSet;

use rusqlite::{params, OptionalExtension};
use xy_reader_data::{BookGroupStore, DataError};
use xy_reader_model::*;

use crate::database::connection::{db_err, SqliteReaderStore};
use crate::database::mappers::*;

fn validate_group_name(name: &str) -> Result<String, DataError> {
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

impl BookGroupStore for SqliteReaderStore {
    fn list_book_groups(&self) -> Result<Vec<BookGroup>, DataError> {
        let conn = self.lock()?;
        let sql = format!(
            "SELECT {BOOK_GROUP_COLUMNS} FROM book_groups ORDER BY sort_order ASC, created_at ASC, id ASC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement.query_map([], map_book_group).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn list_group_summaries(&self) -> Result<Vec<BookGroupSummary>, DataError> {
        let conn = self.lock()?;
        let all_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM books", [], |row| row.get(0))
            .map_err(db_err)?;
        let default_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM books b
                 WHERE NOT EXISTS (
                    SELECT 1 FROM book_group_members m WHERE m.book_id = b.id
                 )",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let mut summaries = vec![
            BookGroupSummary {
                id: None,
                group_code: Some(BookGroupSummary::ALL_CODE.to_string()),
                name: "全部".to_string(),
                is_builtin: true,
                sort_order: -2,
                book_count: all_count.max(0) as u32,
            },
            BookGroupSummary {
                id: None,
                group_code: Some(BookGroupSummary::DEFAULT_CODE.to_string()),
                name: "默认".to_string(),
                is_builtin: true,
                sort_order: -1,
                book_count: default_count.max(0) as u32,
            },
        ];
        let sql = "SELECT g.id, g.group_code, g.name, g.is_builtin, g.sort_order, COUNT(m.book_id)
                   FROM book_groups g
                   LEFT JOIN book_group_members m ON m.group_id = g.id
                   GROUP BY g.id, g.group_code, g.name, g.is_builtin, g.sort_order, g.created_at
                   ORDER BY g.sort_order ASC, g.created_at ASC, g.id ASC";
        let mut statement = conn.prepare(sql).map_err(db_err)?;
        let rows = statement
            .query_map([], |row| {
                let count: i64 = row.get(5)?;
                Ok(BookGroupSummary {
                    id: Some(row.get(0)?),
                    group_code: row.get(1)?,
                    name: row.get(2)?,
                    is_builtin: row.get::<_, i64>(3)? != 0,
                    sort_order: row.get(4)?,
                    book_count: count.max(0) as u32,
                })
            })
            .map_err(db_err)?;
        for row in rows {
            summaries.push(row.map_err(db_err)?);
        }
        Ok(summaries)
    }

    fn ensure_book_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, DataError> {
        let trimmed = validate_group_name(name)?;
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let existing = tx
            .query_row(
                &format!("SELECT {BOOK_GROUP_COLUMNS} FROM book_groups WHERE name = ?1"),
                params![trimmed],
                map_book_group,
            )
            .optional()
            .map_err(db_err)?;
        if let Some(group) = existing {
            tx.commit().map_err(db_err)?;
            return Ok(group);
        }
        let next_order: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM book_groups",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let group = BookGroup {
            id: new_entity_id(),
            group_code: None,
            name: trimmed,
            cover_key: None,
            sort_order: next_order,
            is_visible: true,
            is_builtin: false,
            is_private: false,
            created_at: now_ms,
            updated_at: now_ms,
        };
        tx.execute(
            "INSERT INTO book_groups (
                id, group_code, name, cover_key, sort_order, is_visible, is_builtin,
                is_private, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                group.id,
                group.group_code,
                group.name,
                group.cover_key,
                group.sort_order,
                i64::from(group.is_visible),
                i64::from(group.is_builtin),
                i64::from(group.is_private),
                group.created_at,
                group.updated_at,
            ],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(group)
    }

    fn create_book_group(&self, name: &str, now_ms: i64) -> Result<BookGroup, DataError> {
        let trimmed = validate_group_name(name)?;
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let duplicate: Option<String> = tx
            .query_row(
                "SELECT id FROM book_groups WHERE name = ?1",
                params![trimmed],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        if duplicate.is_some() {
            return Err(DataError::Invalid(format!("分组「{trimmed}」已存在")));
        }
        let next_order: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM book_groups",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let group = BookGroup {
            id: new_entity_id(),
            group_code: None,
            name: trimmed,
            cover_key: None,
            sort_order: next_order,
            is_visible: true,
            is_builtin: false,
            is_private: false,
            created_at: now_ms,
            updated_at: now_ms,
        };
        tx.execute(
            "INSERT INTO book_groups (
                id, group_code, name, cover_key, sort_order, is_visible, is_builtin,
                is_private, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                group.id,
                group.group_code,
                group.name,
                group.cover_key,
                group.sort_order,
                i64::from(group.is_visible),
                i64::from(group.is_builtin),
                i64::from(group.is_private),
                group.created_at,
                group.updated_at,
            ],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(group)
    }

    fn rename_book_group(
        &self,
        group_id: &str,
        name: &str,
        now_ms: i64,
    ) -> Result<bool, DataError> {
        if matches!(group_id, "all" | "default") {
            return Err(DataError::Invalid("内置分组不可改名".into()));
        }
        let trimmed = validate_group_name(name)?;
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let existing: Option<i64> = tx
            .query_row(
                "SELECT is_builtin FROM book_groups WHERE id = ?1",
                params![group_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        let Some(is_builtin) = existing else {
            tx.commit().map_err(db_err)?;
            return Ok(false);
        };
        if is_builtin != 0 {
            return Err(DataError::Invalid("内置分组不可改名".into()));
        }
        let duplicate: Option<String> = tx
            .query_row(
                "SELECT id FROM book_groups WHERE name = ?1 AND id <> ?2",
                params![trimmed, group_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        if duplicate.is_some() {
            return Err(DataError::Invalid(format!("分组「{trimmed}」已存在")));
        }
        tx.execute(
            "UPDATE book_groups SET name = ?2, updated_at = ?3 WHERE id = ?1",
            params![group_id, trimmed, now_ms],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(true)
    }

    fn reorder_book_groups(
        &self,
        ordered_group_ids: &[String],
        now_ms: i64,
    ) -> Result<bool, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let current: BTreeSet<String> = {
            let mut statement = tx
                .prepare("SELECT id FROM book_groups WHERE is_builtin = 0")
                .map_err(db_err)?;
            let rows = statement
                .query_map([], |row| row.get::<_, String>(0))
                .map_err(db_err)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
                .map_err(db_err)?
                .into_iter()
                .collect()
        };
        let provided: BTreeSet<String> = ordered_group_ids.iter().cloned().collect();
        if current != provided || provided.len() != ordered_group_ids.len() {
            return Err(DataError::Invalid(
                "分组顺序必须恰好包含全部自定义分组且不能重复".into(),
            ));
        }
        for (index, group_id) in ordered_group_ids.iter().enumerate() {
            let changed = tx
                .execute(
                    "UPDATE book_groups SET sort_order = ?2, updated_at = ?3 WHERE id = ?1",
                    params![group_id, index as i64, now_ms],
                )
                .map_err(db_err)?;
            if changed == 0 {
                return Err(DataError::Invalid(format!("分组不存在：{group_id}")));
            }
        }
        tx.commit().map_err(db_err)?;
        Ok(true)
    }

    fn delete_book_group(&self, group_id: &str) -> Result<bool, DataError> {
        if matches!(group_id, "all" | "default") {
            return Err(DataError::Invalid("内置分组不可删除".into()));
        }
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let existing: Option<i64> = tx
            .query_row(
                "SELECT is_builtin FROM book_groups WHERE id = ?1",
                params![group_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        let Some(is_builtin) = existing else {
            tx.commit().map_err(db_err)?;
            return Ok(false);
        };
        if is_builtin != 0 {
            return Err(DataError::Invalid("内置分组不可删除".into()));
        }
        let changed = tx
            .execute("DELETE FROM book_groups WHERE id = ?1", params![group_id])
            .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(changed > 0)
    }

    fn move_books_to_group(
        &self,
        book_ids: &[String],
        target_group_id: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        if let Some(group_id) = target_group_id {
            let existing: Option<i64> = tx
                .query_row(
                    "SELECT is_builtin FROM book_groups WHERE id = ?1",
                    params![group_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_err)?;
            match existing {
                None => return Err(DataError::Invalid("目标分组不存在".into())),
                Some(1) => return Err(DataError::Invalid("不能移动到内置分组".into())),
                Some(_) => {}
            }
        }
        for book_id in book_ids {
            let exists: Option<String> = tx
                .query_row(
                    "SELECT id FROM books WHERE id = ?1",
                    params![book_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_err)?;
            if exists.is_none() {
                return Err(DataError::Invalid(format!("书籍不存在：{book_id}")));
            }
        }
        for book_id in book_ids {
            tx.execute(
                "DELETE FROM book_group_members WHERE book_id = ?1",
                params![book_id],
            )
            .map_err(db_err)?;
            if let Some(group_id) = target_group_id {
                tx.execute(
                    "INSERT INTO book_group_members(book_id, group_id, sort_order)
                     VALUES (?1, ?2, 0)",
                    params![book_id, group_id],
                )
                .map_err(db_err)?;
            }
        }
        if let Some(group_id) = target_group_id {
            tx.execute(
                "UPDATE book_groups SET updated_at = ?2 WHERE id = ?1",
                params![group_id, now_ms],
            )
            .map_err(db_err)?;
        }
        tx.commit().map_err(db_err)?;
        Ok(book_ids.len())
    }

    fn assign_book_to_group(
        &self,
        book_id: &str,
        group_id: &str,
        now_ms: i64,
    ) -> Result<(), DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute(
            "INSERT OR IGNORE INTO book_group_members(book_id, group_id, sort_order)
             VALUES (?1, ?2, 0)",
            params![book_id, group_id],
        )
        .map_err(db_err)?;
        tx.execute(
            "UPDATE book_groups SET updated_at = ?2 WHERE id = ?1",
            params![group_id, now_ms],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn list_books_in_group(&self, group_id: &str) -> Result<Vec<Book>, DataError> {
        let conn = self.lock()?;
        let sql = "SELECT b.id, b.source_id, b.source_key, b.source_name, b.book_url, b.toc_url,
                    b.name, b.author, b.book_type, b.cover_url, b.intro,
                    b.total_chapter_count, b.latest_chapter_title, b.manual_order,
                    b.created_at, b.updated_at
             FROM books b
             INNER JOIN book_group_members m ON m.book_id = b.id
             WHERE m.group_id = ?1
             ORDER BY b.manual_order DESC, b.updated_at DESC, b.name ASC, b.id ASC";
        let mut statement = conn.prepare(sql).map_err(db_err)?;
        let rows = statement
            .query_map(params![group_id], map_book)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn list_default_group_books(&self) -> Result<Vec<Book>, DataError> {
        let conn = self.lock()?;
        let sql = "SELECT b.id, b.source_id, b.source_key, b.source_name, b.book_url, b.toc_url,
                    b.name, b.author, b.book_type, b.cover_url, b.intro,
                    b.total_chapter_count, b.latest_chapter_title, b.manual_order,
                    b.created_at, b.updated_at
             FROM books b
             WHERE NOT EXISTS (
                SELECT 1 FROM book_group_members m WHERE m.book_id = b.id
             )
             ORDER BY b.manual_order DESC, b.updated_at DESC, b.name ASC, b.id ASC";
        let mut statement = conn.prepare(sql).map_err(db_err)?;
        let rows = statement.query_map([], map_book).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }
}
