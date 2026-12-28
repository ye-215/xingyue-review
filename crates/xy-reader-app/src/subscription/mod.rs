//! 兼容层：模型与端口已迁移到 `xy-reader-model`，此处重导出并保留用例模块。

pub use xy_reader_model::subscription::*;

mod article_router;

pub mod usecases;

pub use article_router::CompositeArticleContent;

pub use usecases::*;
