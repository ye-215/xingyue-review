use std::path::Path;
use std::sync::{Arc, OnceLock};

use crate::decode_text;
use crate::txt_index_cache::TxtIndexCache;
use regex::Regex;
use xy_reader_model::LocalTxtImportParse;
use xy_reader_model::{
    parse_local_txt_chapter_url, Book, Chapter, ChapterSourceAdapter, DataError, LocalBookStore,
    LocalTxtChapterDraft, LocalTxtParserPort, LocalTxtRuleCandidate, ParsedLocalTxt, ReadingError,
};

fn builtin_heading_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^[ \t\u{3000}]{0,4}(?:第[0-9０-９零一二三四五六七八九十百千万两]+[章回节卷部集篇][^\r\n]{0,40}|(?:序章|楔子|引子|前言|尾声|后记|番外)[^\r\n]{0,40}|Chapter[ \t]+\d+[^\r\n]{0,60})[ \t\u{3000}]*$",
        )
        .expect("builtin heading regex")
    })
}

fn compile_rule(rule: &str, label: &str) -> Result<Regex, ReadingError> {
    Regex::new(rule)
        .map_err(|error| ReadingError::InvalidInput(format!("TXT {label}正则无效：{error}")))
}

fn file_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("本地 TXT")
        .to_string()
}

fn decode_file(path: &Path) -> Result<(String, String, u64), ReadingError> {
    let meta = std::fs::metadata(path)
        .map_err(|error| ReadingError::InvalidInput(format!("无法读取 TXT 文件：{error}")))?;
    if !meta.is_file() {
        return Err(ReadingError::InvalidInput("所选路径不是普通文件".into()));
    }
    let bytes = std::fs::read(path)
        .map_err(|error| ReadingError::InvalidInput(format!("无法读取 TXT 文件：{error}")))?;
    let file_len = bytes.len() as u64;
    let (text, encoding) = decode_text(&bytes)
        .map_err(|error| ReadingError::InvalidInput(format!("TXT 编码识别失败：{error}")))?;
    Ok((text, encoding.to_string(), file_len))
}

/// 本地 TXT 解析器：编码检测复用 xy-reader-local，按规则扫描标题行并输出解码文本字节区间。
pub struct LocalTxtParser;

impl LocalTxtParser {
    fn parse_text(
        path: &Path,
        text: &str,
        encoding: String,
        file_len: u64,
        chapter_rule: Option<&str>,
        volume_rule: Option<&str>,
    ) -> Result<ParsedLocalTxt, ReadingError> {
        if text.trim().is_empty() {
            return Err(ReadingError::InvalidInput("TXT 文件内容为空".into()));
        }
        let chapter_re = match chapter_rule.filter(|rule| !rule.trim().is_empty()) {
            Some(rule) => compile_rule(rule, "章节")?,
            None => builtin_heading_re().clone(),
        };
        let volume_re = match volume_rule.filter(|rule| !rule.trim().is_empty()) {
            Some(rule) => Some(compile_rule(rule, "卷名")?),
            None => None,
        };
        let mut heads: Vec<(String, u64, bool)> = Vec::new();
        let mut offset: u64 = 0;
        for line in text.split_inclusive('\n') {
            let trimmed = line.trim();
            if !trimmed.is_empty() && trimmed.chars().count() <= 80 {
                let is_volume = volume_re
                    .as_ref()
                    .is_some_and(|regex| regex.is_match(trimmed));
                if is_volume || chapter_re.is_match(trimmed) {
                    heads.push((trimmed.to_string(), offset, is_volume));
                }
            }
            offset += line.len() as u64;
        }
        let total = text.len() as u64;
        let mut chapters = Vec::with_capacity(heads.len());
        for index in 0..heads.len() {
            let end = if index + 1 < heads.len() {
                heads[index + 1].1
            } else {
                total
            };
            let (title, start, is_volume) = &heads[index];
            chapters.push(LocalTxtChapterDraft {
                title: title.clone(),
                is_volume: *is_volume,
                start: *start,
                end,
            });
        }
        Ok(ParsedLocalTxt {
            title: file_title(path),
            encoding,
            file_len,
            chapters,
        })
    }

    fn whole_from_text(
        path: &Path,
        text: &str,
        encoding: String,
        file_len: u64,
    ) -> Result<ParsedLocalTxt, ReadingError> {
        if text.trim().is_empty() {
            return Err(ReadingError::InvalidInput("TXT 文件内容为空".into()));
        }
        Ok(ParsedLocalTxt {
            title: file_title(path),
            encoding,
            file_len,
            chapters: vec![LocalTxtChapterDraft {
                title: "正文".into(),
                is_volume: false,
                start: 0,
                end: text.len() as u64,
            }],
        })
    }
}

impl LocalTxtParserPort for LocalTxtParser {
    fn parse(
        &self,
        file_path: &str,
        chapter_rule: Option<&str>,
        volume_rule: Option<&str>,
    ) -> Result<ParsedLocalTxt, ReadingError> {
        let path = Path::new(file_path);
        let (text, encoding, file_len) = decode_file(path)?;
        Self::parse_text(path, &text, encoding, file_len, chapter_rule, volume_rule)
    }

    fn parse_whole(&self, file_path: &str) -> Result<ParsedLocalTxt, ReadingError> {
        let path = Path::new(file_path);
        let (text, encoding, file_len) = decode_file(path)?;
        Self::whole_from_text(path, &text, encoding, file_len)
    }

    /// OBS-031：整本文件只读取并解码一次，依次尝试 TXT 目录规则，失败规则记录诊断，
    /// 全部未命中再复用同一正文走内置规则与全文单章。
    fn parse_import(
        &self,
        file_path: &str,
        rules: &[LocalTxtRuleCandidate],
    ) -> Result<LocalTxtImportParse, ReadingError> {
        let path = Path::new(file_path);
        let (text, encoding, file_len) = decode_file(path)?;
        if text.trim().is_empty() {
            return Err(ReadingError::InvalidInput("TXT 文件内容为空".into()));
        }
        let mut skipped_rules = Vec::new();
        for rule in rules {
            match Self::parse_text(
                path,
                &text,
                encoding.clone(),
                file_len,
                rule.chapter_rule.as_deref(),
                rule.volume_rule.as_deref(),
            ) {
                Ok(parsed) if !parsed.chapters.is_empty() => {
                    return Ok(LocalTxtImportParse {
                        parsed,
                        rule_name: rule.name.clone(),
                        skipped_rules,
                    });
                }
                Ok(_) => skipped_rules.push(format!("{}（未匹配标题）", rule.name)),
                Err(error) => {
                    skipped_rules.push(format!("{}（{}）", rule.name, error));
                }
            }
        }
        let builtin = Self::parse_text(path, &text, encoding.clone(), file_len, None, None)?;
        if !builtin.chapters.is_empty() {
            return Ok(LocalTxtImportParse {
                parsed: builtin,
                rule_name: "内置目录规则".into(),
                skipped_rules,
            });
        }
        let whole = Self::whole_from_text(path, &text, encoding, file_len)?;
        Ok(LocalTxtImportParse {
            parsed: whole,
            rule_name: "全文单章".into(),
            skipped_rules,
        })
    }
}

/// 本地 TXT 正文适配器：按章节 URL 中的字节区间读取并解码原文件。
///
/// 小文件/非 UTF-8 文本优先走进程内 [`TxtIndexCache`]（LRU 最多 4 本）复用已解码文本；
/// UTF-8 大文件的流式索引只存章节目录，读取正文仍按原路径整文件解码后切片，行为保持不变。
pub struct LocalTxtFileSource {
    store: Arc<dyn LocalBookStore>,
    txt_cache: Arc<TxtIndexCache>,
}

impl LocalTxtFileSource {
    pub fn new(store: Arc<dyn LocalBookStore>) -> Self {
        Self {
            store,
            txt_cache: Arc::new(TxtIndexCache::default()),
        }
    }

    pub fn with_txt_cache(store: Arc<dyn LocalBookStore>, txt_cache: Arc<TxtIndexCache>) -> Self {
        Self { store, txt_cache }
    }

    pub fn txt_cache(&self) -> &Arc<TxtIndexCache> {
        &self.txt_cache
    }
}

impl ChapterSourceAdapter for LocalTxtFileSource {
    fn fetch_text(&self, book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        let record = self
            .store
            .get_local_book_file(&book.id)
            .map_err(|error| DataError::Source(error.to_string()))?
            .ok_or_else(|| DataError::Source("本地书文件记录不存在".into()))?;
        let (start, end) = parse_local_txt_chapter_url(&chapter.url)
            .ok_or_else(|| DataError::Source("本地章节区间无效".into()))?;
        let text = self
            .txt_cache
            .open(Path::new(&record.file_path), None)
            .ok()
            .and_then(|book| book.decoded_text().map(str::to_owned));
        if let Some(text) = text {
            let start = start as usize;
            let end = (end as usize).min(text.len());
            if start >= end || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
                return Err(DataError::Source("本地章节区间越界".into()));
            }
            return Ok(text[start..end].to_string());
        }
        let bytes = std::fs::read(&record.file_path)
            .map_err(|error| DataError::Source(format!("无法读取本地 TXT 文件：{error}")))?;
        let (text, _) = decode_text(&bytes)
            .map_err(|error| DataError::Source(format!("TXT 解码失败：{error}")))?;
        let start = start as usize;
        let end = (end as usize).min(text.len());
        if start >= end || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
            return Err(DataError::Source("本地章节区间越界".into()));
        }
        Ok(text[start..end].to_string())
    }
}
