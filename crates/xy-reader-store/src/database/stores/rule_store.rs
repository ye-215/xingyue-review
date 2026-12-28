use crate::{DataError, RuleStore};
use rusqlite::{params, Row};
use xy_reader_model::{
    new_entity_id, DictRule, DictRuleInput, ReplaceRule, ReplaceRuleInput, Rule, RuleKind,
    TxtTocRule, TxtTocRuleInput,
};

use crate::database::connection::db_err;
use crate::database::SqliteReaderStore;

const REPLACE_COLUMNS: &str = "id, name, group_name, pattern, replacement, is_regex, \
    scope_title, scope_content, scope, exclude_scope, timeout_ms, is_enabled, sort_order, \
    created_at, updated_at";
const TXT_COLUMNS: &str = "id, name, chapter_rule, volume_rule, example, sort_order, is_enabled, \
    created_at, updated_at";
const DICT_COLUMNS: &str = "id, name, url_rule, show_rule, is_enabled, sort_order";

fn map_replace(row: &Row<'_>) -> rusqlite::Result<ReplaceRule> {
    Ok(ReplaceRule {
        id: row.get(0)?,
        name: row.get(1)?,
        group_name: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
        pattern: row.get(3)?,
        replacement: row.get(4)?,
        is_regex: row.get::<_, i64>(5)? != 0,
        scope_title: row.get::<_, i64>(6)? != 0,
        scope_content: row.get::<_, i64>(7)? != 0,
        scope: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
        exclude_scope: row.get::<_, Option<String>>(9)?.unwrap_or_default(),
        timeout_ms: row.get(10)?,
        is_enabled: row.get::<_, i64>(11)? != 0,
        sort_order: row.get(12)?,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
    })
}

fn map_txt(row: &Row<'_>) -> rusqlite::Result<TxtTocRule> {
    Ok(TxtTocRule {
        id: row.get(0)?,
        name: row.get(1)?,
        chapter_rule: row.get(2)?,
        volume_rule: row.get(3)?,
        example: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        sort_order: row.get(5)?,
        is_enabled: row.get::<_, i64>(6)? != 0,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

fn map_dict(row: &Row<'_>) -> rusqlite::Result<DictRule> {
    Ok(DictRule {
        id: row.get(0)?,
        name: row.get(1)?,
        url_rule: row.get(2)?,
        show_rule: row.get(3)?,
        is_enabled: row.get::<_, i64>(4)? != 0,
        sort_order: row.get(5)?,
    })
}

fn select_replace(conn: &rusqlite::Connection, id: &str) -> Result<ReplaceRule, DataError> {
    let sql = format!("SELECT {REPLACE_COLUMNS} FROM replace_rules WHERE id = ?1");
    conn.query_row(&sql, params![id], map_replace)
        .map_err(db_err)
}

fn select_txt(conn: &rusqlite::Connection, id: &str) -> Result<TxtTocRule, DataError> {
    let sql = format!("SELECT {TXT_COLUMNS} FROM txt_toc_rules WHERE id = ?1");
    conn.query_row(&sql, params![id], map_txt).map_err(db_err)
}

fn select_dict(conn: &rusqlite::Connection, id: &str) -> Result<DictRule, DataError> {
    let sql = format!("SELECT {DICT_COLUMNS} FROM dict_rules WHERE id = ?1");
    conn.query_row(&sql, params![id], map_dict).map_err(db_err)
}

impl RuleStore for SqliteReaderStore {
    fn list_rules(&self, kind: RuleKind) -> Result<Vec<Rule>, DataError> {
        let conn = self.lock()?;
        match kind {
            RuleKind::Replace => {
                let sql = format!(
                    "SELECT {REPLACE_COLUMNS} FROM replace_rules
                     ORDER BY sort_order ASC, updated_at DESC, name ASC"
                );
                let mut stmt = conn.prepare(&sql).map_err(db_err)?;
                let rows = stmt.query_map([], map_replace).map_err(db_err)?;
                rows.map(|row| row.map(Rule::Replace).map_err(db_err))
                    .collect()
            }
            RuleKind::Txt => {
                let sql = format!(
                    "SELECT {TXT_COLUMNS} FROM txt_toc_rules
                     ORDER BY sort_order ASC, updated_at DESC, name ASC"
                );
                let mut stmt = conn.prepare(&sql).map_err(db_err)?;
                let rows = stmt.query_map([], map_txt).map_err(db_err)?;
                rows.map(|row| row.map(Rule::Txt).map_err(db_err)).collect()
            }
            RuleKind::Dict => {
                let sql = format!(
                    "SELECT {DICT_COLUMNS} FROM dict_rules
                     ORDER BY sort_order ASC, name ASC"
                );
                let mut stmt = conn.prepare(&sql).map_err(db_err)?;
                let rows = stmt.query_map([], map_dict).map_err(db_err)?;
                rows.map(|row| row.map(Rule::Dict).map_err(db_err))
                    .collect()
            }
        }
    }

    fn save_replace_rule(
        &self,
        input: &ReplaceRuleInput,
        now_ms: i64,
    ) -> Result<ReplaceRule, DataError> {
        let conn = self.lock()?;
        let id = if let Some(id) = &input.id {
            let changed = conn
                .execute(
                    "UPDATE replace_rules SET
                        name = ?2, group_name = ?3, pattern = ?4, replacement = ?5,
                        is_regex = ?6, scope_title = ?7, scope_content = ?8, scope = ?9,
                        exclude_scope = ?10, timeout_ms = ?11, is_enabled = ?12,
                        sort_order = ?13, updated_at = ?14
                     WHERE id = ?1",
                    params![
                        id,
                        input.name,
                        input.group_name,
                        input.pattern,
                        input.replacement,
                        input.is_regex as i64,
                        input.scope_title as i64,
                        input.scope_content as i64,
                        input.scope,
                        input.exclude_scope,
                        input.timeout_ms,
                        input.is_enabled as i64,
                        input.sort_order,
                        now_ms,
                    ],
                )
                .map_err(db_err)?;
            if changed == 0 {
                return Err(DataError::Invalid(format!("replace rule not found: {id}")));
            }
            id.clone()
        } else {
            let id = new_entity_id();
            conn.execute(
                "INSERT INTO replace_rules (
                    id, name, group_name, pattern, replacement, is_regex, scope_title,
                    scope_content, scope, exclude_scope, timeout_ms, is_enabled, sort_order,
                    created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    id,
                    input.name,
                    input.group_name,
                    input.pattern,
                    input.replacement,
                    input.is_regex as i64,
                    input.scope_title as i64,
                    input.scope_content as i64,
                    input.scope,
                    input.exclude_scope,
                    input.timeout_ms,
                    input.is_enabled as i64,
                    input.sort_order,
                    now_ms,
                    now_ms,
                ],
            )
            .map_err(db_err)?;
            id
        };
        select_replace(&conn, &id)
    }

    fn save_txt_toc_rule(
        &self,
        input: &TxtTocRuleInput,
        now_ms: i64,
    ) -> Result<TxtTocRule, DataError> {
        let conn = self.lock()?;
        let id = if let Some(id) = &input.id {
            let changed = conn
                .execute(
                    "UPDATE txt_toc_rules SET
                        name = ?2, chapter_rule = ?3, volume_rule = ?4, example = ?5,
                        sort_order = ?6, is_enabled = ?7, updated_at = ?8
                     WHERE id = ?1",
                    params![
                        id,
                        input.name,
                        input.chapter_rule,
                        input.volume_rule,
                        input.example,
                        input.sort_order,
                        input.is_enabled as i64,
                        now_ms,
                    ],
                )
                .map_err(db_err)?;
            if changed == 0 {
                return Err(DataError::Invalid(format!("txt toc rule not found: {id}")));
            }
            id.clone()
        } else {
            let id = new_entity_id();
            conn.execute(
                "INSERT INTO txt_toc_rules (
                    id, name, chapter_rule, volume_rule, example, sort_order, is_enabled,
                    created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    input.name,
                    input.chapter_rule,
                    input.volume_rule,
                    input.example,
                    input.sort_order,
                    input.is_enabled as i64,
                    now_ms,
                    now_ms,
                ],
            )
            .map_err(db_err)?;
            id
        };
        select_txt(&conn, &id)
    }

    fn save_dict_rule(&self, input: &DictRuleInput, _now_ms: i64) -> Result<DictRule, DataError> {
        let conn = self.lock()?;
        let id = if let Some(id) = &input.id {
            let changed = conn
                .execute(
                    "UPDATE dict_rules SET
                        name = ?2, url_rule = ?3, show_rule = ?4, is_enabled = ?5,
                        sort_order = ?6
                     WHERE id = ?1",
                    params![
                        id,
                        input.name,
                        input.url_rule,
                        input.show_rule,
                        input.is_enabled as i64,
                        input.sort_order,
                    ],
                )
                .map_err(|error| map_dict_rule_err(error, &input.name))?;
            if changed == 0 {
                return Err(DataError::Invalid(format!("dict rule not found: {id}")));
            }
            id.clone()
        } else {
            let id = new_entity_id();
            conn.execute(
                "INSERT INTO dict_rules (
                    id, name, url_rule, show_rule, is_enabled, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    id,
                    input.name,
                    input.url_rule,
                    input.show_rule,
                    input.is_enabled as i64,
                    input.sort_order,
                ],
            )
            .map_err(|error| map_dict_rule_err(error, &input.name))?;
            id
        };
        select_dict(&conn, &id)
    }

    fn delete_rule(&self, kind: RuleKind, rule_id: &str) -> Result<bool, DataError> {
        let conn = self.lock()?;
        let table = match kind {
            RuleKind::Replace => "replace_rules",
            RuleKind::Txt => "txt_toc_rules",
            RuleKind::Dict => "dict_rules",
        };
        let affected = conn
            .execute(
                &format!("DELETE FROM {table} WHERE id = ?1"),
                params![rule_id],
            )
            .map_err(db_err)?;
        Ok(affected > 0)
    }

    fn set_rule_enabled(
        &self,
        kind: RuleKind,
        rule_id: &str,
        is_enabled: bool,
        now_ms: i64,
    ) -> Result<bool, DataError> {
        let conn = self.lock()?;
        let affected = match kind {
            RuleKind::Replace => conn
                .execute(
                    "UPDATE replace_rules SET is_enabled = ?2, updated_at = ?3 WHERE id = ?1",
                    params![rule_id, is_enabled as i64, now_ms],
                )
                .map_err(db_err)?,
            RuleKind::Txt => conn
                .execute(
                    "UPDATE txt_toc_rules SET is_enabled = ?2, updated_at = ?3 WHERE id = ?1",
                    params![rule_id, is_enabled as i64, now_ms],
                )
                .map_err(db_err)?,
            RuleKind::Dict => conn
                .execute(
                    "UPDATE dict_rules SET is_enabled = ?2 WHERE id = ?1",
                    params![rule_id, is_enabled as i64],
                )
                .map_err(db_err)?,
        };
        Ok(affected > 0)
    }
}

fn map_dict_rule_err(error: rusqlite::Error, name: &str) -> DataError {
    let message = error.to_string();
    if message.contains("UNIQUE") {
        eprintln!("[xy-reader-store] 词典规则重名：{name} ({message})");
        DataError::Invalid("词典规则名称已存在，请换一个名称".into())
    } else {
        db_err(error)
    }
}
