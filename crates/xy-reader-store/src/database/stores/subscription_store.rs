use crate::{DataError, SubscriptionStore};
use rusqlite::{params, OptionalExtension};
use xy_reader_model::*;

use crate::database::connection::{db_err, SqliteReaderStore};
use crate::database::mappers::*;

impl SubscriptionStore for SqliteReaderStore {
    fn list_subscription_sources(&self) -> Result<Vec<SubscriptionSource>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {SUBSCRIPTION_SOURCE_COLUMNS} FROM subscription_sources
             ORDER BY manual_order ASC, created_at ASC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement
            .query_map([], map_subscription_source)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn get_subscription_source(
        &self,
        source_id: &str,
    ) -> Result<Option<SubscriptionSource>, DataError> {
        let conn = self.lock_read()?;
        let sql =
            format!("SELECT {SUBSCRIPTION_SOURCE_COLUMNS} FROM subscription_sources WHERE id = ?1");
        conn.query_row(&sql, params![source_id], map_subscription_source)
            .optional()
            .map_err(db_err)
    }

    fn find_subscription_source_by_url(
        &self,
        source_url: &str,
    ) -> Result<Option<SubscriptionSource>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {SUBSCRIPTION_SOURCE_COLUMNS} FROM subscription_sources WHERE source_url = ?1"
        );
        conn.query_row(&sql, params![source_url], map_subscription_source)
            .optional()
            .map_err(db_err)
    }

    fn upsert_subscription_source(
        &self,
        draft: &SubscriptionSourceDraft,
        now_ms: i64,
    ) -> Result<SubscriptionSourceWriteOutcome, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let groups_json = serde_json::to_string(&draft.group_names)
            .map_err(|error| DataError::Invalid(error.to_string()))?;
        let existing_id: Option<String> = tx
            .query_row(
                "SELECT id FROM subscription_sources WHERE source_url = ?1",
                params![draft.source_url],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        if let Some(id) = existing_id {
            tx.execute(
                "UPDATE subscription_sources
                 SET name = ?2, group_names_json = ?3, kind = ?4, updated_at = ?5
                 WHERE id = ?1",
                params![
                    id,
                    draft.name,
                    groups_json,
                    draft.kind.source_db_value(),
                    now_ms
                ],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            return Ok(SubscriptionSourceWriteOutcome::Updated);
        }
        let id = new_entity_id();
        tx.execute(
            "INSERT INTO subscription_sources (
                id, source_url, name, group_names_json, kind, is_enabled,
                last_update_at, last_update_status, last_update_error,
                created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, 1, 0, NULL, NULL, ?6, ?6)",
            params![
                id,
                draft.source_url,
                draft.name,
                groups_json,
                draft.kind.source_db_value(),
                now_ms
            ],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(SubscriptionSourceWriteOutcome::Created)
    }

    fn list_subscription_articles(
        &self,
        source_id: &str,
    ) -> Result<Vec<SubscriptionArticle>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {SUBSCRIPTION_ARTICLE_COLUMNS} FROM subscription_articles
             WHERE source_id = ?1
             ORDER BY COALESCE(published_at, 0) DESC, sort_key ASC, article_key ASC"
        );
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let rows = statement
            .query_map(params![source_id], map_subscription_article)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    fn get_subscription_article(
        &self,
        article_id: &str,
    ) -> Result<Option<SubscriptionArticle>, DataError> {
        let conn = self.lock_read()?;
        let sql = format!(
            "SELECT {SUBSCRIPTION_ARTICLE_COLUMNS} FROM subscription_articles WHERE id = ?1"
        );
        conn.query_row(&sql, params![article_id], map_subscription_article)
            .optional()
            .map_err(db_err)
    }

    fn apply_subscription_refresh(
        &self,
        source_id: &str,
        drafts: &[FeedArticleDraft],
        now_ms: i64,
    ) -> Result<SubscriptionRefreshOutcome, DataError> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM subscription_sources WHERE id = ?1)",
                params![source_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(db_err)?
            != 0;
        if !exists {
            return Err(DataError::Invalid(format!(
                "subscription source not found: {source_id}"
            )));
        }
        let mut inserted_count = 0usize;
        let mut updated_count = 0usize;
        for draft in drafts {
            let existing_id: Option<String> = tx
                .query_row(
                    "SELECT id FROM subscription_articles
                     WHERE source_id = ?1 AND article_key = ?2",
                    params![source_id, draft.article_key],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_err)?;
            if let Some(id) = existing_id {
                tx.execute(
                    "UPDATE subscription_articles SET
                        link = ?2, sort_key = ?3, title = ?4, summary = ?5,
                        content = COALESCE(?6, content),
                        content_key = COALESCE(?7, content_key),
                        content_type = ?8, cover_url = ?9, media_url = ?10,
                        pub_date = ?11, published_at = ?12, fetched_at = ?13,
                        updated_at = ?13, group_name = ?14
                     WHERE id = ?1",
                    params![
                        id,
                        draft.link,
                        draft.sort_key,
                        draft.title,
                        draft.summary,
                        draft.content,
                        draft.content_key,
                        draft.content_type.as_str(),
                        draft.cover_url,
                        draft.media_url,
                        draft.pub_date,
                        draft.published_at,
                        now_ms,
                        draft.group_name,
                    ],
                )
                .map_err(db_err)?;
                updated_count += 1;
            } else {
                let id = new_entity_id();
                tx.execute(
                    "INSERT INTO subscription_articles (
                        id, source_id, article_key, link, sort_key, title, summary,
                        content, content_key, content_type, cover_url, media_url,
                        pub_date, published_at, fetched_at, updated_at, group_name,
                        is_read, read_progress
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
                               ?13, ?14, ?15, ?15, ?16, 0, 0)",
                    params![
                        id,
                        source_id,
                        draft.article_key,
                        draft.link,
                        draft.sort_key,
                        draft.title,
                        draft.summary,
                        draft.content,
                        draft.content_key,
                        draft.content_type.as_str(),
                        draft.cover_url,
                        draft.media_url,
                        draft.pub_date,
                        draft.published_at,
                        now_ms,
                        draft.group_name,
                    ],
                )
                .map_err(db_err)?;
                inserted_count += 1;
            }
        }
        tx.execute(
            "UPDATE subscription_sources
             SET last_update_at = ?2, last_update_status = 'ok',
                 last_update_error = NULL, updated_at = ?2
             WHERE id = ?1",
            params![source_id, now_ms],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(SubscriptionRefreshOutcome {
            source_id: source_id.to_string(),
            fetched_count: drafts.len(),
            inserted_count,
            updated_count,
        })
    }

    fn backfill_subscription_source_name_if_default(
        &self,
        source_id: &str,
        name: &str,
        now_ms: i64,
    ) -> Result<bool, DataError> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(false);
        }
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE subscription_sources
                 SET name = ?2, updated_at = ?3
                 WHERE id = ?1
                   AND (TRIM(name) = '' OR TRIM(name) = TRIM(source_url))",
                params![source_id, name, now_ms],
            )
            .map_err(db_err)?;
        Ok(changed > 0)
    }

    fn record_subscription_refresh_failure(
        &self,
        source_id: &str,
        error: &str,
        now_ms: i64,
    ) -> Result<(), DataError> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE subscription_sources
                 SET last_update_at = ?2, last_update_status = 'error',
                     last_update_error = ?3, updated_at = ?2
                 WHERE id = ?1",
                params![source_id, now_ms, error],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err(DataError::Invalid(format!(
                "subscription source not found: {source_id}"
            )));
        }
        Ok(())
    }

    fn save_subscription_article_progress(
        &self,
        article_id: &str,
        progress: i64,
        is_read: bool,
        now_ms: i64,
    ) -> Result<(), DataError> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE subscription_articles
                 SET read_progress = CASE
                         WHEN is_read = 1 THEN MAX(read_progress, ?2)
                         ELSE ?2
                     END,
                     is_read = CASE WHEN is_read = 1 THEN 1 ELSE ?3 END,
                     updated_at = ?4
                 WHERE id = ?1",
                params![article_id, progress, i64::from(is_read), now_ms],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err(DataError::Invalid(format!(
                "subscription article not found: {article_id}"
            )));
        }
        Ok(())
    }
}
