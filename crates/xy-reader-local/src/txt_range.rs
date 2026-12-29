//! TXT 区间读取（XY-PLAN-025 §7.4）：按 `TxtBook` 的偏移语义返回解码文本切片。
//!
//! - 非流式（小文件/非 UTF-8）：偏移是解码后 UTF-8 文本字节偏移，直接切片；
//! - UTF-8 流式：索引偏移是原始文件字节偏移；但导入解析使用解码文本偏移（UTF-8 BOM 已剥离），
//!   因此读取时若检测到文件起始 UTF-8 BOM，将解码偏移整体加 3 再按区间 seek 读取，避免整本载入。

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::LocalError;
use crate::txt::{read_txt_range, TxtBook, UTF8_BOM};

/// 读取已打开 TXT 的 `start..end` 正文片段（保留原始换行，不做统一换行）。
pub fn read_txt_book_range(book: &TxtBook, start: u64, end: u64) -> Result<String, LocalError> {
    if end < start {
        return Err(LocalError::Io(format!("非法区间: {start}..{end}")));
    }
    if !book.is_streaming() {
        let text = book
            .decoded_text()
            .ok_or_else(|| LocalError::Io("非流式 TXT 缺少解码文本".into()))?;
        let start = usize::try_from(start).map_err(|_| LocalError::Io("区间起点越界".into()))?;
        let end = usize::try_from(end).map_err(|_| LocalError::Io("区间终点越界".into()))?;
        if end > text.len() {
            return Err(LocalError::Io(format!(
                "区间越界: {start}..{end} > 文本长度 {}",
                text.len()
            )));
        }
        if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
            return Err(LocalError::Decode("区间落在多字节字符中间".into()));
        }
        return Ok(text[start..end].to_owned());
    }
    if book.encoding() != "UTF-8" {
        return Err(LocalError::Decode(format!(
            "流式区间读取仅支持 UTF-8，当前编码 {}",
            book.encoding()
        )));
    }
    let path = book
        .path()
        .ok_or_else(|| LocalError::Io("流式 TXT 缺少文件路径".into()))?;
    let shift = if has_utf8_bom(path)? { 3 } else { 0 };
    let raw_start = start
        .checked_add(shift)
        .ok_or_else(|| LocalError::Io("区间起点溢出".into()))?;
    let raw_end = end
        .checked_add(shift)
        .ok_or_else(|| LocalError::Io("区间终点溢出".into()))?;
    read_txt_range(path, raw_start, raw_end)
}

fn has_utf8_bom(path: &Path) -> Result<bool, LocalError> {
    let mut file = File::open(path).map_err(|error| LocalError::Io(error.to_string()))?;
    let mut head = [0u8; 3];
    let read = file
        .read(&mut head)
        .map_err(|error| LocalError::Io(error.to_string()))?;
    Ok(read == 3 && head == UTF8_BOM)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::read_txt_book_range;
    use crate::txt::{TxtBook, DEFAULT_STREAM_THRESHOLD, UTF8_BOM};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    fn temp_file(bytes: &[u8]) -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("xy-txt-range-{}-{id}.txt", std::process::id()));
        std::fs::write(&path, bytes).expect("write temp txt");
        path
    }

    fn large_text(bom: bool) -> Vec<u8> {
        let mut text = String::from("第一章 开端\n正文第一段。\n第二章 继续\n");
        let filler = "填充正文内容用于超过流式索引阈值。\n";
        while text.len() as u64 <= DEFAULT_STREAM_THRESHOLD + 4096 {
            text.push_str(filler);
        }
        let mut bytes = Vec::new();
        if bom {
            bytes.extend_from_slice(UTF8_BOM);
        }
        bytes.extend_from_slice(text.as_bytes());
        bytes
    }

    #[test]
    fn non_streaming_range_uses_decoded_text_offsets_and_rejects_split_chars() {
        let bytes = [UTF8_BOM, "第一章\n你好\n".as_bytes()].concat();
        let book = TxtBook::from_bytes(&bytes, None).unwrap();
        assert!(!book.is_streaming());
        let text = "第一章\n你好\n";
        let end = "第一章\n".len() as u64;
        assert_eq!(read_txt_book_range(&book, 0, end).unwrap(), "第一章\n");
        assert!(
            read_txt_book_range(&book, 1, end).is_err(),
            "多字节字符中间应报错"
        );
        assert!(read_txt_book_range(&book, 0, text.len() as u64 + 1).is_err());
    }

    #[test]
    fn streaming_range_reads_only_requested_bytes_with_and_without_bom() {
        for bom in [true, false] {
            let bytes = large_text(bom);
            let path = temp_file(&bytes);
            let book = TxtBook::open(&path, None).unwrap();
            assert!(book.is_streaming(), "大文件应走流式索引");
            let decoded = "第一章 开端\n正文第一段。\n";
            let range = read_txt_book_range(&book, 0, decoded.len() as u64).unwrap();
            assert_eq!(range, decoded, "BOM={bom} 解码偏移应映射到正确原始区间");
            let second = "第二章 继续\n";
            let start = decoded.len() as u64;
            let range = read_txt_book_range(&book, start, start + second.len() as u64).unwrap();
            assert_eq!(range, second);
            let _ = std::fs::remove_file(path);
        }
    }
}
