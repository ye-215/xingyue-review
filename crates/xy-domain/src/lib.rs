//! 星阅核心域：实体、错误、trait 与命令/事件协议。
//! 契约见 `docs/spec/XY-SPEC-001` 与 `docs/spec/XY-SPEC-003`（v0.5，Android 优先）。
//! 本 crate 不依赖 UI、网络、数据库或平台实现。

pub mod command;
pub mod error;
pub mod model;
pub mod traits;

pub use command::*;
pub use error::*;
pub use model::*;
pub use traits::*;
