use rusqlite::{params, Connection, OptionalExtension, Row};
use xy_reader_data::DataError;
use xy_reader_model::{new_entity_id, BookSource, BookSourceType};

use crate::database::connection::db_err;

pub(crate) const BOOK_SOURCE_COLUMNS: &str = "id, source_url, name, source_type, is_enabled, is_explore_enabled, manual_order, weight, respond_time_ms, last_update_at, book_url_pattern, explore_url, search_url, rule_search_json, rule_explore_json, rule_book_info_json, rule_toc_json, rule_content_json, rule_review_json, header_json, extra_json, js_lib, js_lib_enabled, is_cookie_jar_enabled, concurrent_rate, comment, variable_comment, created_at, updated_at";

pub(crate) fn map_book_source(row: &Row<'_>) -> rusqlite::Result<BookSource> {
    let source_type: String = row.get(3)?;
    Ok(BookSource {
        id: row.get(0)?,
        source_url: row.get(1)?,
        name: row.get(2)?,
        source_type: BookSourceType::from_db(&source_type),
        is_enabled: row.get::<_, i64>(4)? != 0,
        is_explore_enabled: row.get::<_, i64>(5)? != 0,
        manual_order: row.get(6)?,
        weight: row.get(7)?,
        respond_time_ms: row.get::<_, Option<i64>>(8)?.unwrap_or(0),
        last_update_at: row.get::<_, Option<i64>>(9)?.unwrap_or(0),
        book_url_pattern: row.get(10)?,
        explore_url: row.get(11)?,
        search_url: row.get(12)?,
        rule_search_json: row.get(13)?,
        rule_explore_json: row.get(14)?,
        rule_book_info_json: row.get(15)?,
        rule_toc_json: row.get(16)?,
        rule_content_json: row.get(17)?,
        rule_review_json: row.get(18)?,
        header_json: row.get(19)?,
        extra_json: row.get(20)?,
        js_lib: row.get(21)?,
        js_lib_enabled: row.get::<_, i64>(22)? != 0,
        is_cookie_jar_enabled: row.get::<_, i64>(23)? != 0,
        concurrent_rate: row.get(24)?,
        comment: row.get(25)?,
        variable_comment: row.get(26)?,
        created_at: row.get(27)?,
        updated_at: row.get(28)?,
    })
}

pub(crate) fn replace_book_source_groups(
    conn: &Connection,
    source_id: &str,
    group_names: &[String],
    now_ms: i64,
) -> Result<(), DataError> {
    conn.execute(
        "DELETE FROM book_source_group_members WHERE source_id = ?1",
        params![source_id],
    )
    .map_err(db_err)?;
    let mut seen = Vec::new();
    for raw in group_names {
        let name = raw.trim();
        if name.is_empty() || seen.iter().any(|existing| existing == name) {
            continue;
        }
        seen.push(name.to_string());
        let existing: Option<String> = conn
            .query_row(
                "SELECT id FROM book_source_groups WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        let group_id = match existing {
            Some(id) => id,
            None => {
                let id = new_entity_id();
                conn.execute(
                    "INSERT INTO book_source_groups(id, name, sort_order, is_enabled, created_at, updated_at)
                     VALUES (?1, ?2, 0, 1, ?3, ?3)",
                    params![id, name, now_ms],
                )
                .map_err(db_err)?;
                id
            }
        };
        conn.execute(
            "INSERT OR IGNORE INTO book_source_group_members(source_id, group_id) VALUES (?1, ?2)",
            params![source_id, group_id],
        )
        .map_err(db_err)?;
    }
    Ok(())
}
