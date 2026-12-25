//! XY-IR：Legado 规则方言的前端编译产物（XY-SPEC-005 v0.2）。

pub mod ast;
pub mod cache_key;
pub mod compile;
pub mod lexer;
pub mod pretty;
pub mod split;
pub mod template_compile;
pub mod validate;

pub use ast::*;
pub use cache_key::{CacheKey, CacheStats, RuleCache, COMPILER_VERSION, IR_FORMAT_VERSION};
pub use compile::{compile_rule, compile_source};
pub use template_compile::compile_template;
pub use validate::{validate_compiled, validate_json};
