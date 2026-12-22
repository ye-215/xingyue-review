//! `xy-local` 错误模型。上层（阅读服务/FFI）可映射到 `xy_domain::XyError::Parse` 或 `Platform`。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LocalError {
    /// 文件读取、寻址或元数据访问失败。
    Io(String),
    /// 编码检测/严格解码失败，或流式索引遇到非法 UTF-8。
    Decode(String),
    /// 自定义 TXT 目录规则无效。
    Rule(String),
    /// 文件格式不受支持（如 T15 仅保留接口的 EPUB）。
    Unsupported { format: String, message: String },
    /// 章节下标越界。
    OutOfRange { index: usize, len: usize },
}

impl fmt::Display for LocalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocalError::Io(s) => write!(f, "IO: {s}"),
            LocalError::Decode(s) => write!(f, "DECODE: {s}"),
            LocalError::Rule(s) => write!(f, "RULE: {s}"),
            LocalError::Unsupported { format, message } => {
                write!(f, "UNSUPPORTED({format}): {message}")
            }
            LocalError::OutOfRange { index, len } => {
                write!(f, "OUT_OF_RANGE: index={index}, chapters={len}")
            }
        }
    }
}

impl std::error::Error for LocalError {}
