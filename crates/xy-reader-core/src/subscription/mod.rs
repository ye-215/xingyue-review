mod subscription_article;
mod subscription_source;

pub mod ports;
pub mod usecases;

pub use ports::{ArticleContentPort, FeedFetchPort, SubscriptionRepository};
pub use subscription_article::{
    FeedArticleDraft, SaveArticleProgressCommand, SubscriptionArticle, SubscriptionRefreshOutcome,
};
pub use subscription_source::{
    SubscriptionKind, SubscriptionSource, SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};
pub use usecases::{
    AddSubscriptionSource, ArticleReadingView, ListSubscriptionArticles, ListSubscriptionSources,
    LoadSubscriptionArticle, RefreshSubscription, SaveArticleProgress,
};
