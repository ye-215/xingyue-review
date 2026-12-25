use xy_reader_core::{Book, Chapter};
use xy_reader_host::{ChapterSourceAdapter, DataError};

/// 桌面验证壳的本地示例正文来源；真实在线书源只需替换该适配器。
pub struct SampleSource;

impl SampleSource {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SampleSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ChapterSourceAdapter for SampleSource {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        let mut lines = Vec::new();
        for paragraph in 0..20 {
            lines.push(if book.source_key == "sample" {
                format!(
                    "第 {} 段：星阅阅读切片用于验证书架打开、目录加载、分页翻页、章节切换与退出重进恢复。进度只保存章节定位和字符偏移，不保存页码。",
                    paragraph + 1
                )
            } else {
                format!(
                    "《{}》· {} 第 {} 段：这是星阅阅读切片生成的示例正文，用于验证新加入书籍可打开并续读。",
                    book.name,
                    chapter.title,
                    paragraph + 1
                )
            });
        }
        Ok(lines.join("\n"))
    }
}
