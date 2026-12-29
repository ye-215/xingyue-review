//! 星阅本地书层（原 `xy-local`，XY-PLAN-014 M5-4）。
//!
//! - [`txt`]：TXT 编码检测（BOM/UTF-8/GB18030/Big5）、目录规则分章、流式索引与按需读取；
//! - [`epub`]：EPUB 解析器接口占位（仅接口，不实现）；
//! - [`local_txt`]：仅依赖 `xy-reader-model` 端口的本地 TXT 章节源/解析器适配；
//! - [`LocalParser`] / [`open_local`]：按扩展名分发的统一入口，供后续阅读服务与 UI 调用。
//!
//! 迁入口径来自 Phase 0 `spikes/s4-local-books`，黄金样本见 `assets/testdata/manifest.json`。

pub mod epub;
pub mod error;
pub mod local_txt;
pub mod txt;
pub mod txt_index_cache;
pub mod txt_range;

use std::path::Path;

pub use epub::EpubParser;
pub use error::LocalError;
pub use local_txt::{LocalTxtFileSource, LocalTxtParser};
pub use txt::{
    decode_text, index_chapters_str, index_txt_streaming, normalize_newlines, read_txt_range,
    TxtBook, TxtChapter, TxtIndex, COMMON_CHARS, DEFAULT_STREAM_THRESHOLD, MAX_READ_RANGE_BYTES,
    STREAM_BUF_BYTES, UTF8_BOM,
};
pub use txt_index_cache::{TxtIndexCache, DEFAULT_TXT_INDEX_CACHE_ENTRIES};
pub use txt_range::read_txt_book_range;

/// 支持的本地书格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LocalFormat {
    Txt,
    Epub,
}

impl LocalFormat {
    /// 按路径扩展名识别格式（大小写不敏感）。
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "txt" => Some(LocalFormat::Txt),
            "epub" => Some(LocalFormat::Epub),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LocalFormat::Txt => "txt",
            LocalFormat::Epub => "epub",
        }
    }
}

/// 本地书打开选项（TXT 自定义目录规则；EPUB 预留）。
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LocalOpenOptions {
    #[serde(default)]
    pub custom_toc_rule: Option<String>,
}

/// 已打开的本地书文档。当前仅 TXT；EPUB 实现后扩展此枚举。
#[derive(Debug, Clone)]
pub enum LocalDocument {
    Txt(TxtBook),
}

impl LocalDocument {
    pub fn format(&self) -> LocalFormat {
        match self {
            LocalDocument::Txt(_) => LocalFormat::Txt,
        }
    }

    /// 可序列化索引（统一 DTO，供书架建档与章节落库）。
    pub fn index(&self) -> LocalBookIndex {
        match self {
            LocalDocument::Txt(book) => {
                let idx = book.index();
                LocalBookIndex {
                    format: LocalFormat::Txt,
                    encoding: idx.encoding,
                    file_len: idx.file_len,
                    streaming: idx.streaming,
                    chapters: idx.chapters,
                }
            }
        }
    }

    pub fn chapters(&self) -> &[TxtChapter] {
        match self {
            LocalDocument::Txt(book) => book.chapters(),
        }
    }

    pub fn chapter_text(&self, index: usize) -> Result<String, LocalError> {
        match self {
            LocalDocument::Txt(book) => book.chapter_text(index),
        }
    }
}

/// 统一本地书索引 DTO（与 [`LocalDocument::index`] 对应）。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LocalBookIndex {
    pub format: LocalFormat,
    pub encoding: String,
    pub file_len: u64,
    pub streaming: bool,
    pub chapters: Vec<TxtChapter>,
}

/// 本地书解析器接口：TXT 已实现，EPUB 占位待实现。
pub trait LocalParser: Send + Sync {
    fn format(&self) -> LocalFormat;
    fn open(&self, path: &Path, options: &LocalOpenOptions) -> Result<LocalDocument, LocalError>;
}

/// TXT 解析器。
#[derive(Debug, Clone, Copy, Default)]
pub struct TxtParser;

impl LocalParser for TxtParser {
    fn format(&self) -> LocalFormat {
        LocalFormat::Txt
    }

    fn open(&self, path: &Path, options: &LocalOpenOptions) -> Result<LocalDocument, LocalError> {
        TxtBook::open(path, options.custom_toc_rule.as_deref()).map(LocalDocument::Txt)
    }
}

/// 返回指定格式的解析器；EPUB 当前返回占位实现（打开时返回 `Unsupported`）。
pub fn parser_for(format: LocalFormat) -> Box<dyn LocalParser> {
    match format {
        LocalFormat::Txt => Box::new(TxtParser),
        LocalFormat::Epub => Box::new(EpubParser),
    }
}

/// 统一入口：按扩展名分发到 TXT / EPUB 解析器。
pub fn open_local(path: &Path, options: &LocalOpenOptions) -> Result<LocalDocument, LocalError> {
    let format = LocalFormat::from_path(path).ok_or_else(|| LocalError::Unsupported {
        format: path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("unknown")
            .to_string(),
        message: "仅支持 .txt（EPUB 接口已保留、暂未实现）".to_string(),
    })?;
    parser_for(format).open(path, options)
}
