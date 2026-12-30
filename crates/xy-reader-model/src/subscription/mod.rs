mod subscription_article;
mod subscription_source;

pub mod ports;

pub use ports::{ArticleContentPort, FeedFetchPort, FetchedFeed, SubscriptionRepository};
pub use subscription_article::{
    FeedArticleDraft, SaveArticleProgressCommand, SubscriptionArticle, SubscriptionRefreshOutcome,
};
pub use subscription_source::{
    SubscriptionKind, SubscriptionSource, SubscriptionSourceDraft, SubscriptionSourceWriteOutcome,
};
