//! 星阅新引擎 JS 层（`XY-PLAN-014` E3 / `XY-ADR-0013`）：
//! - 每线程一个 `rquickjs::Runtime`、每个 job 新建 `Context`（`JsPool`）；
//! - Legado `java.*`/`Parser.*` 宿主 API（`host`）与 Jsoup 文本辅助（`html`）；
//! - 仅依赖 `xy-reader-model` 端口（`JsEvaluator`/`HttpFetcher`/`CookieStore`/`RuleBridge`），
//!   不依赖旧 `xy-rule`/`xy-domain`/`xy-net`/`xy-js`。

pub mod host;
pub mod html;
pub mod job;
pub mod pool;
pub mod prelude;
pub mod runtime_eval;
pub mod t2s;
pub mod t2s_data;
pub mod worker;

pub use pool::{EnginePorts, JsPool, JsPoolConfig, JsPoolMetrics};
