//! 兼容层：模型与端口已迁移到 `xy-reader-model`，此处重导出并保留用例模块。

pub use xy_reader_model::reader::*;

pub mod usecases;

pub use usecases::*;
pub mod rules;

pub use rules::{clamp_offset, resolve_reading_anchor};
