//! 测试/过渡组合根（仅 `test-support` feature）：用 data/platform/新引擎实现装配 `ReaderSliceHost`。
//! 生产壳层的组合根在 `apps/reader-desktop`，不依赖本模块。

pub mod article_content;
pub mod bootstrap;
pub mod dictionary_router;
pub mod engine_adapters;
pub mod native_source;
