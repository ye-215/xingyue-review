use rusqlite::Row;
use xy_reader_model::{SubscriptionArticle, SubscriptionKind, SubscriptionSource};

pub(crate) const SUBSCRIPTION_SOURCE_COLUMNS: &str = "id, source_url, name, icon_url, group_names_json, kind, is_enabled, last_update_at, last_update_status, last_update_error, created_at, updated_at";

pub(crate) fn map_subscription_source(row: &Row<'_>) -> rusqlite::Result<SubscriptionSource> {
    let group_names_json: Option<String> = row.get(4)?;
    let group_names = group_names_json
        .as_deref()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(raw).ok())
        .unwrap_or_default();
    let kind: String = row.get(5)?;
    Ok(SubscriptionSource {
        id: row.get(0)?,
        source_url: row.get(1)?,
        name: row.get(2)?,
        icon_url: row.get(3)?,
        group_names,
        kind: SubscriptionKind::from_db(&kind),
        is_enabled: row.get::<_, i64>(6)? != 0,
        last_update_at: row.get(7)?,
        last_update_status: row.get(8)?,
        last_update_error: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

pub(crate) const SUBSCRIPTION_ARTICLE_COLUMNS: &str = "id, source_id, article_key, link, sort_key, title, summary, content, content_key, content_type, cover_url, media_url, pub_date, published_at, fetched_at, updated_at, group_name, is_read, read_progress";

pub(crate) fn map_subscription_article(row: &Row<'_>) -> rusqlite::Result<SubscriptionArticle> {
    let content_type: String = row.get(9)?;
    Ok(SubscriptionArticle {
        id: row.get(0)?,
        source_id: row.get(1)?,
        article_key: row.get(2)?,
        link: row.get(3)?,
        sort_key: row.get(4)?,
        title: row.get(5)?,
        summary: row.get(6)?,
        content: row.get(7)?,
        content_key: row.get(8)?,
        content_type: SubscriptionKind::from_db(&content_type),
        cover_url: row.get(10)?,
        media_url: row.get(11)?,
        pub_date: row.get(12)?,
        published_at: row.get(13)?,
        fetched_at: row.get(14)?,
        updated_at: row.get(15)?,
        group_name: row.get(16)?,
        is_read: row.get::<_, i64>(17)? != 0,
        read_progress: row.get(18)?,
    })
}
