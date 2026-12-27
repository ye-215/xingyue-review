//! 兼容层：模型与端口已迁移到 `xy-reader-model`，此处重导出并保留用例模块。

mod error_text;
mod script;
pub use error_text::safe_error_text;
pub use script::{
    convert_text, ConvertedText, OffsetMap, OffsetSegment, ScriptConversion, ScriptConversionCache,
    OPENCC_VERSION, SCRIPT_CACHE_MAX_DISPLAY_CHARS, SCRIPT_CACHE_MAX_ENTRIES,
};

pub use xy_reader_model::shared::*;
