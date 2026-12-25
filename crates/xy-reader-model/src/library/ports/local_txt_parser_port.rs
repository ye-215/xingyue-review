use crate::library::ParsedLocalTxt;
use crate::ReadingError;

/// 本地 TXT 解析端口：读取文件、检测编码，并按目录规则切分章节区间。
pub trait LocalTxtParserPort: Send + Sync {
    /// 解析文件；`chapter_rule` / `volume_rule` 为空时使用内置目录规则。
    fn parse(
        &self,
        file_path: &str,
        chapter_rule: Option<&str>,
        volume_rule: Option<&str>,
    ) -> Result<ParsedLocalTxt, ReadingError>;

    /// 未识别到任何标题行时的保底：把全文作为一个章节返回。
    fn parse_whole(&self, file_path: &str) -> Result<ParsedLocalTxt, ReadingError>;
}
