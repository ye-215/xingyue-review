use xy_reader_model::{
    FeedArticleDraft, FeedFetchPort, FetchedFeed, ReadingError, SubscriptionKind,
    SubscriptionSource,
};

/// D 切片的订阅抓取夹具：不访问网络，按源地址与类型生成稳定的条目集合。
/// 第一次刷新返回 N 条，之后多返回一条，用于验证刷新 upsert 与用户状态保留。
pub struct FixtureFeedFetch;

impl FixtureFeedFetch {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FixtureFeedFetch {
    fn default() -> Self {
        Self::new()
    }
}

impl FeedFetchPort for FixtureFeedFetch {
    fn fetch_articles(
        &self,
        source: &SubscriptionSource,
    ) -> Result<Vec<FeedArticleDraft>, ReadingError> {
        if source.source_url.contains("fail") {
            return Err(ReadingError::ContentUnavailable(format!(
                "模拟订阅抓取失败: {}",
                source.source_url
            )));
        }
        let kind = match source.kind {
            SubscriptionKind::Image => SubscriptionKind::Article,
            other => other,
        };
        let base_count = match kind {
            SubscriptionKind::Article => 3,
            _ => 2,
        };
        let count = if source.last_update_at > 0 {
            base_count + 1
        } else {
            base_count
        };
        let label = kind.label();
        let mut articles = Vec::new();
        for index in 0..count {
            let number = index + 1;
            let title = match kind {
                SubscriptionKind::Article => format!("星阅周刊 · 第 {number} 篇"),
                SubscriptionKind::Audio => format!("夜谈音频 · 第 {number} 期"),
                SubscriptionKind::Video => format!("影像手记 · 第 {number} 集"),
                SubscriptionKind::Comic => format!("纸上行旅 · 第 {number} 话"),
                SubscriptionKind::Image => format!("图集 · 第 {number} 组"),
            };
            let content_type = kind;
            let (cover_url, media_url) = match content_type {
                SubscriptionKind::Audio => {
                    (None, Some(format!("fixture://media/audio/{number}.mp3")))
                }
                SubscriptionKind::Video => (
                    Some(format!("fixture://media/video/{number}.jpg")),
                    Some(format!("fixture://media/video/{number}.mp4")),
                ),
                SubscriptionKind::Comic => (
                    Some(format!("fixture://media/comic/{number}-cover.jpg")),
                    Some(format!("fixture://media/comic/{number}.jpg")),
                ),
                SubscriptionKind::Image => (
                    Some(format!("fixture://media/image/{number}.jpg")),
                    Some(format!("fixture://media/image/{number}.jpg")),
                ),
                SubscriptionKind::Article => (None, None),
            };
            articles.push(FeedArticleDraft {
                article_key: format!("{}#item-{number}", source.source_url),
                link: format!("fixture://feed/{}/{number}", kind.as_str()),
                sort_key: format!("{number:04}"),
                title,
                summary: format!(
                    "这是{label}订阅源的示例条目 {number}，用于验证刷新、打开、已读与阅读进度保存。"
                ),
                content: None,
                content_key: None,
                content_type,
                cover_url,
                media_url,
                pub_date: Some("2026-12-24".to_string()),
                published_at: Some(1_800_000_000_000 + index as i64),
                group_name: Some("示例".to_string()),
            });
        }
        Ok(articles)
    }

    fn fetch_feed(&self, source: &SubscriptionSource) -> Result<FetchedFeed, ReadingError> {
        Ok(FetchedFeed {
            title: "星阅夹具订阅".to_string(),
            articles: self.fetch_articles(source)?,
        })
    }
}
