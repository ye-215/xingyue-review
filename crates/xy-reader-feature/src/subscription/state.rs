use xy_reader_core::{ArticleReadingView, SubscriptionArticle, SubscriptionSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionSourcesState {
    Idle,
    Loading,
    Ready(Vec<SubscriptionSource>),
    Empty,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionArticlesState {
    Idle,
    Loading,
    Ready {
        source_id: String,
        articles: Vec<SubscriptionArticle>,
    },
    Empty {
        source_id: String,
    },
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionReaderState {
    Idle,
    Loading,
    ArticleReady(ArticleReadingView),
    MediaReady {
        source_name: String,
        article: SubscriptionArticle,
        content_text: String,
        progress: i64,
        is_read: bool,
    },
    Error(String),
}
