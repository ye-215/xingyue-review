use crate::{DataError, SourceStore};
use rusqlite::{params, OptionalExtension};
use xy_reader_model::*;

use crate::database::connection::{db_err, SqliteReaderStore};
use crate::database::mappers::*;

impl SourceStore for SqliteReaderStore {
    fn list_book_sources(&self) -> Result<Vec<BookSource>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {BOOK_SOURCE_COLUMNS} FROM book_sources
             ORDER BY manual_order ASC, updated_at DESC, name ASC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement.query_map([], map_book_source).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn get_book_source(&self, source_id: &str) -> Result<Option<BookSource>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!("SELECT {BOOK_SOURCE_COLUMNS} FROM book_sources WHERE id = ?1");
        conn.query_row(&sql, params![source_id], map_book_source)
            .optional()
            .map_err(db_err)
    }

    fn upsert_book_source_draft(
        &self,
        draft: &BookSourceDraft,
        now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let existing_id: Option<String> = tx
            .query_row(
                "SELECT id FROM book_sources WHERE source_url = ?1",
                params![draft.source_url],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;

        if let Some(id) = existing_id {
            // 导入更新规则荷载，但保留用户侧启停、探索开关、排序与分组关系。
            tx.execute(
                "UPDATE book_sources SET
                    name = ?2,
                    source_type = ?3,
                    weight = ?4,
                    respond_time_ms = ?5,
                    last_update_at = ?6,
                    book_url_pattern = ?7,
                    explore_url = ?8,
                    search_url = ?9,
                    rule_search_json = ?10,
                    rule_explore_json = ?11,
                    rule_book_info_json = ?12,
                    rule_toc_json = ?13,
                    rule_content_json = ?14,
                    rule_review_json = ?15,
                    header_json = ?16,
                    extra_json = ?17,
                    js_lib = ?18,
                    js_lib_enabled = ?19,
                    is_cookie_jar_enabled = ?20,
                    concurrent_rate = ?21,
                    comment = ?22,
                    variable_comment = ?23,
                    updated_at = ?24
                 WHERE id = ?1",
                params![
                    id,
                    draft.name,
                    draft.source_type.as_str(),
                    draft.weight,
                    draft.respond_time_ms,
                    draft.last_update_at,
                    draft.book_url_pattern,
                    draft.explore_url,
                    draft.search_url,
                    draft.rule_search_json,
                    draft.rule_explore_json,
                    draft.rule_book_info_json,
                    draft.rule_toc_json,
                    draft.rule_content_json,
                    draft.rule_review_json,
                    draft.header_json,
                    draft.extra_json,
                    draft.js_lib,
                    draft.js_lib_enabled as i64,
                    draft.is_cookie_jar_enabled as i64,
                    draft.concurrent_rate,
                    draft.comment,
                    draft.variable_comment,
                    now_ms,
                ],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            return Ok(BookSourceWriteOutcome::Updated);
        }

        let id = new_entity_id();
        tx.execute(
            "INSERT INTO book_sources (
                id, source_url, name, source_type, is_enabled, is_explore_enabled,
                manual_order, weight, respond_time_ms, last_update_at, book_url_pattern,
                explore_url, search_url, rule_search_json, rule_explore_json,
                rule_book_info_json, rule_toc_json, rule_content_json, rule_review_json,
                header_json, extra_json, js_lib, js_lib_enabled, is_cookie_jar_enabled,
                concurrent_rate, comment, variable_comment, created_at, updated_at
             ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29
             )",
            params![
                id,
                draft.source_url,
                draft.name,
                draft.source_type.as_str(),
                draft.is_enabled as i64,
                draft.is_explore_enabled as i64,
                draft.manual_order,
                draft.weight,
                draft.respond_time_ms,
                draft.last_update_at,
                draft.book_url_pattern,
                draft.explore_url,
                draft.search_url,
                draft.rule_search_json,
                draft.rule_explore_json,
                draft.rule_book_info_json,
                draft.rule_toc_json,
                draft.rule_content_json,
                draft.rule_review_json,
                draft.header_json,
                draft.extra_json,
                draft.js_lib,
                draft.js_lib_enabled as i64,
                draft.is_cookie_jar_enabled as i64,
                draft.concurrent_rate,
                draft.comment,
                draft.variable_comment,
                now_ms,
                now_ms,
            ],
        )
        .map_err(db_err)?;
        replace_book_source_groups(&tx, &id, &draft.group_names, now_ms)?;
        tx.commit().map_err(db_err)?;
        Ok(BookSourceWriteOutcome::Imported)
    }

    fn update_book_source(&self, edit: &BookSourceEdit, now_ms: i64) -> Result<(), DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let changed = tx
            .execute(
                "UPDATE book_sources SET
                    name = ?2,
                    source_url = ?3,
                    comment = ?4,
                    is_enabled = ?5,
                    is_explore_enabled = ?6,
                    updated_at = ?7
                 WHERE id = ?1",
                params![
                    edit.source_id,
                    edit.name.trim(),
                    edit.source_url.trim(),
                    edit.comment.trim(),
                    edit.is_enabled as i64,
                    edit.is_explore_enabled as i64,
                    now_ms,
                ],
            )
            // 唯一键冲突在存储边界翻译为领域可读原因，避免把 SQLite 表列/英文细节带到 UI。
            .map_err(map_source_update_error)?;
        if changed == 0 {
            eprintln!(
                "book source update skipped: source_id={} not found",
                edit.source_id
            );
            return Err(DataError::Invalid(
                "书源不存在或已被删除，请刷新后重试".into(),
            ));
        }
        replace_book_source_groups(&tx, &edit.source_id, &edit.group_names, now_ms)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn update_book_source_with_rules(
        &self,
        edit: &BookSourceEdit,
        rules: &BookSourceRuleEdit,
        now_ms: i64,
    ) -> Result<(), DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let changed = tx
            .execute(
                "UPDATE book_sources SET
                    name = ?2,
                    source_url = ?3,
                    comment = ?4,
                    is_enabled = ?5,
                    is_explore_enabled = ?6,
                    book_url_pattern = ?7,
                    explore_url = ?8,
                    search_url = ?9,
                    rule_search_json = ?10,
                    rule_explore_json = ?11,
                    rule_book_info_json = ?12,
                    rule_toc_json = ?13,
                    rule_content_json = ?14,
                    header_json = ?15,
                    variable_comment = ?16,
                    concurrent_rate = ?17,
                    js_lib = ?18,
                    updated_at = ?19
                 WHERE id = ?1",
                params![
                    edit.source_id,
                    edit.name.trim(),
                    edit.source_url.trim(),
                    edit.comment.trim(),
                    edit.is_enabled as i64,
                    edit.is_explore_enabled as i64,
                    rules.book_url_pattern.trim(),
                    rules.explore_url.trim(),
                    rules.search_url.trim(),
                    rules.rule_search_json,
                    rules.rule_explore_json,
                    rules.rule_book_info_json,
                    rules.rule_toc_json,
                    rules.rule_content_json,
                    rules.header_json,
                    rules.variable_comment.trim(),
                    rules.concurrent_rate,
                    rules.js_lib,
                    now_ms,
                ],
            )
            .map_err(map_source_update_error)?;
        if changed == 0 {
            eprintln!(
                "book source rule update skipped: source_id={} not found",
                edit.source_id
            );
            return Err(DataError::Invalid(
                "书源不存在或已被删除，请刷新后重试".into(),
            ));
        }
        replace_book_source_groups(&tx, &edit.source_id, &edit.group_names, now_ms)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn list_book_source_group_names(&self, source_id: &str) -> Result<Vec<String>, DataError> {
        let conn = self.lock_read()?;
        let mut statement = conn
            .prepare(
                "SELECT g.name FROM book_source_groups g
                 JOIN book_source_group_members m ON m.group_id = g.id
                 WHERE m.source_id = ?1
                 ORDER BY g.sort_order ASC, g.name ASC",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![source_id], |row| row.get(0))
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<String>>>()
            .map_err(db_err)
    }

    /// OBS-036：一次查询读取全部书源分组名称，按 source_id 聚合，避免列表页 N+1。
    fn list_book_source_group_names_all(
        &self,
    ) -> Result<std::collections::HashMap<String, Vec<String>>, DataError> {
        let conn = self.lock_read()?;
        let mut statement = conn
            .prepare(
                "SELECT m.source_id, g.name FROM book_source_groups g
                 JOIN book_source_group_members m ON m.group_id = g.id
                 ORDER BY m.source_id ASC, g.sort_order ASC, g.name ASC",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db_err)?;
        let mut map: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for row in rows {
            let (source_id, group_name) = row.map_err(db_err)?;
            map.entry(source_id).or_default().push(group_name);
        }
        Ok(map)
    }

    fn set_manual_order(&self, source_id: &str, manual_order: i64) -> Result<(), DataError> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE book_sources SET manual_order = ?2 WHERE id = ?1",
                params![source_id, manual_order],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err(DataError::Invalid(format!(
                "book source not found: {source_id}"
            )));
        }
        Ok(())
    }

    fn set_source_pinned(&self, source_id: &str, pinned: bool) -> Result<i64, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let exists: Option<String> = tx
            .query_row(
                "SELECT id FROM book_sources WHERE id = ?1",
                params![source_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        if exists.is_none() {
            return Err(DataError::Invalid(format!(
                "book source not found: {source_id}"
            )));
        }
        let next_order = if pinned {
            let current_min: i64 = tx
                .query_row(
                    "SELECT COALESCE(MIN(manual_order), 0) FROM book_sources",
                    [],
                    |row| row.get(0),
                )
                .map_err(db_err)?;
            current_min.min(SOURCE_PIN_BASE) - 1
        } else {
            0
        };
        tx.execute(
            "UPDATE book_sources SET manual_order = ?2 WHERE id = ?1",
            params![source_id, next_order],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(next_order)
    }
}

/// 仅把书源地址唯一键冲突映射为用户可读原因，其余 SQLite 错误仍保留技术细节供日志记录。
fn map_source_update_error(error: rusqlite::Error) -> DataError {
    if let rusqlite::Error::SqliteFailure(db_error, _) = &error {
        if db_error.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE {
            return DataError::Invalid("书源地址已存在，请更换后重试".into());
        }
    }
    db_err(error)
}
