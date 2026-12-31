//! 星阅新引擎模型层（XY-PLAN-014 E2）：从 `xy-reader-core` 拆出的纯模型、错误、端口。
//! 零 I/O、零平台判断、不依赖任何实现 crate。

pub mod cache;
pub mod dictionary;
pub mod error;
pub mod explore;
pub mod failure;
pub mod library;
pub mod ports;
pub mod reader;
pub mod scope;
pub mod search;
pub mod settings;
pub mod shared;
pub mod source;
pub mod subscription;
pub mod time;

pub use cache::*;
pub use dictionary::*;
pub use error::{DataError, ReadingError};
pub use explore::*;
pub use failure::*;
pub use library::*;
pub use ports::*;
pub use reader::*;
pub use scope::{derive_cancel, AppScope, ScopedCancel};
pub use search::*;
pub use settings::*;
pub use shared::*;
pub use source::*;
pub use subscription::*;
pub use time::*;
