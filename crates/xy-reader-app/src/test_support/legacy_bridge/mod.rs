//! M5-3 过渡：原 `xy-reader-platform::source_bridge` 的 Legacy 源适配（旧 `xy-source` 引擎），
//! 仅保留在 `test-support` 中用于回退对照演练；生产组合根已只装配 Native。
//! M5-5 删除旧引擎/`EngineBackend::Legacy` 时一并移除本模块。

mod chapter;
mod discovery;
mod errors;
mod mapping;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use xy_domain::JsEvaluator;
use xy_js::QuickJsEvaluator;
use xy_net::HttpClient;
use xy_source::SourceEngine;

pub use chapter::LegacyChapterSource;
pub use discovery::LegacySourceDiscovery;

/// 测试路径统一旧引擎：HTTP + JS 规则执行（只在测试/回退演练装配使用）。
pub(crate) fn production_engine(http: HttpClient) -> SourceEngine {
    xy_js::install_js_hook();
    let js: Arc<dyn JsEvaluator> = Arc::new(QuickJsEvaluator::new());
    SourceEngine::new(http, Some(js))
}
