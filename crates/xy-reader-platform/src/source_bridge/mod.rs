//! 真实源适配桥：把旧 `xy-source` 引擎包装为 Core `BookDiscoveryPort` 与 Data
//! `ChapterSourceAdapter`。P2b 起生产路径注入 `QuickJsEvaluator`（每次调用独立 QuickJS 运行时，
//! 默认 3s / 64MB，超时/异常/取消映射为结构化 `SourceFailure`）。旧类型只允许在本模块内部出现。

mod chapter;
mod dict;
mod discovery;
mod errors;
mod feed;
mod mapping;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use xy_domain::JsEvaluator;
use xy_js::QuickJsEvaluator;
use xy_net::HttpClient;
use xy_source::SourceEngine;

pub use chapter::LegacyChapterSource;
pub use dict::RealDictionaryExecutor;
pub use discovery::LegacySourceDiscovery;
pub use feed::RealFeedFetch;

/// 生产路径统一引擎：HTTP + JS 规则执行。`QuickJsEvaluator` 构造时安装 `xy-rule` 钩子（幂等），
/// 每个任务新建隔离 QuickJS Runtime；JS 仅在调用方提供的受控工作线程中执行。
pub(crate) fn production_engine(http: HttpClient) -> SourceEngine {
    xy_js::install_js_hook();
    let js: Arc<dyn JsEvaluator> = Arc::new(QuickJsEvaluator::new());
    SourceEngine::new(http, Some(js))
}
