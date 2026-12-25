//! `xy-reader-rule`：新引擎规则 IR 与执行层（XY-SPEC-005 v0.2；XY-PLAN-014 E2）。
//! 仅依赖 `xy-reader-model`（值模型/错误/端口），不依赖旧 `xy-rule`/`xy-domain`/`xy-js`。

pub mod dictionary;
pub mod exec;
pub mod ir;

pub use dictionary::RealDictionaryExecutor;
pub use exec::step::{ContentKind, Item, RuleContext, RuleExecutor};
pub use exec::trace::{TraceBuffer, TraceEvent};
pub use ir::ast::*;
pub use ir::cache_key::{CacheKey, CacheStats, RuleCache, COMPILER_VERSION, IR_FORMAT_VERSION};
pub use ir::compile::{compile_rule, compile_source, compile_template};
pub use ir::validate::{validate_compiled, validate_json};
