use xy_reader_model::{
    ArticleContentPort, ReadingError, SubscriptionArticle, SubscriptionKind, SubscriptionSource,
};

/// 条目正文/媒体说明夹具：文章类生成多段正文，媒体类生成媒体描述。
pub struct FixtureArticleContent;

impl FixtureArticleContent {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FixtureArticleContent {
    fn default() -> Self {
        Self::new()
    }
}

impl ArticleContentPort for FixtureArticleContent {
    fn load_article_content(
        &self,
        source: &SubscriptionSource,
        article: &SubscriptionArticle,
    ) -> Result<String, ReadingError> {
        if let Some(content) = article
            .content
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            return Ok(content.to_string());
        }
        match article.content_type {
            SubscriptionKind::Article => {
                let mut lines = Vec::new();
                for paragraph in 0..48 {
                    lines.push(format!(
                        "《{}》第 {} 段：来自订阅源「{}」的示例文章正文。这里用于验证文章阅读、分页、字符偏移保存与退出重进恢复；订阅阅读与书架阅读共享排版能力，但条目保持独立的已读与进度。",
                        article.title,
                        paragraph + 1,
                        source.name
                    ));
                }
                Ok(lines.join("\n"))
            }
            SubscriptionKind::Audio => Ok(format!(
                "音频条目：{}\n\n来源：{}\n媒体地址：{}\n\n这是音频条目的文字说明与播放进度占位页；播放进度按 0–100 保存。",
                article.title,
                source.name,
                article.media_url.as_deref().unwrap_or("无")
            )),
            SubscriptionKind::Video => Ok(format!(
                "视频条目：{}\n\n来源：{}\n封面：{}\n媒体地址：{}\n\n这是视频条目的文字说明与播放进度占位页；播放进度按 0–100 保存。",
                article.title,
                source.name,
                article.cover_url.as_deref().unwrap_or("无"),
                article.media_url.as_deref().unwrap_or("无")
            )),
            SubscriptionKind::Comic => Ok(format!(
                "漫画条目：{}\n\n来源：{}\n封面：{}\n图片地址：{}\n\n这是漫画条目的查看占位页；阅读进度按页序号保存。",
                article.title,
                source.name,
                article.cover_url.as_deref().unwrap_or("无"),
                article.media_url.as_deref().unwrap_or("无")
            )),
            SubscriptionKind::Image => Ok(format!(
                "图集条目：{}\n\n来源：{}\n图片地址：{}\n",
                article.title,
                source.name,
                article.media_url.as_deref().unwrap_or("无")
            )),
        }
    }
}
