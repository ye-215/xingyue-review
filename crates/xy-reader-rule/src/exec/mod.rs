//! 规则执行层：DOM / JSONPath / XPath / 正则 / 模板 / 替换 / 步进状态机。

pub mod css;
pub mod dom;
pub mod fastpath;
pub mod json;
pub mod list;
pub mod regex;
pub mod replace;
pub mod step;
pub mod template;
pub mod trace;
pub(crate) mod url_options;
pub mod xpath;

pub use regex::{CompiledRegex, RegexBudget, RegexRuntimeError, RegexTier};
pub use step::{ContentKind, Item, RuleContext, RuleExecutor};
pub use template::{detect_kind, resolve_url, ContentKind as Kind, UrlOptions};
pub use trace::{TraceBuffer, TraceEvent};
