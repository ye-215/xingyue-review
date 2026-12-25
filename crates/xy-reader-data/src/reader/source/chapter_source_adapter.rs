use xy_reader_core::{Book, Chapter};

use crate::DataError;

/// 正文来源适配器：本地书、在线书源或测试夹具都实现此端口。
pub trait ChapterSourceAdapter: Send + Sync {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError>;
}
