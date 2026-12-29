//! 兼容层：模型与端口已迁移到 `xy-reader-model`，此处重导出并保留用例模块。

pub use xy_reader_model::cache::*;

mod chapter_cache_queue;
mod chapter_cache_service;
mod chapter_cache_worker;
pub mod usecases;

pub use chapter_cache_service::{ChapterCacheOptions, ChapterCacheService};
pub use usecases::*;
