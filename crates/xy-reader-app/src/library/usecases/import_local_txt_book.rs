use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::library::content_relocation::{relocate_bookmarks, relocate_progress};
use crate::library::{
    local_txt_chapter_url, BookGroupRepository, BookRepository, BookmarkRepository, LocalBookFile,
    LocalTxtParserPort, LocalTxtRuleCandidate, ParsedLocalTxt, ReadingProgressRepository,
    LOCAL_TXT_BOOK_TYPE, LOCAL_TXT_SOURCE_KEY, LOCAL_TXT_SOURCE_NAME,
};
use crate::shared::BookId;
use crate::source::{Rule, RuleKind, RuleRepository};
use crate::ReadingError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportLocalTxtResult {
    pub book_id: BookId,
    pub book_name: String,
    pub created: bool,
    pub chapter_count: usize,
    pub encoding: String,
    pub rule_name: String,
    /// OBS-031：导入时被跳过/未命中的 TXT 目录规则诊断。
    pub skipped_rules: Vec<String>,
}

/// 本地 TXT 导入：按启用的 TXT 目录规则依次尝试分章，全部未命中时回退内置规则，
/// 再未识别到标题则把全文作为单章；书籍与目录写入书架，原始文件只登记路径不复制。
#[derive(Clone)]
pub struct ImportLocalTxtBook {
    parser: Arc<dyn LocalTxtParserPort>,
    rules: Arc<dyn RuleRepository>,
    books: Arc<dyn BookRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
    bookmarks: Arc<dyn BookmarkRepository>,
    groups: Arc<dyn BookGroupRepository>,
}

impl ImportLocalTxtBook {
    pub fn new(
        parser: Arc<dyn LocalTxtParserPort>,
        rules: Arc<dyn RuleRepository>,
        books: Arc<dyn BookRepository>,
        progress: Arc<dyn ReadingProgressRepository>,
        bookmarks: Arc<dyn BookmarkRepository>,
        groups: Arc<dyn BookGroupRepository>,
    ) -> Self {
        Self {
            parser,
            rules,
            books,
            progress,
            bookmarks,
            groups,
        }
    }

    pub fn execute(
        &self,
        file_path: &str,
        now_ms: i64,
    ) -> Result<ImportLocalTxtResult, ReadingError> {
        let raw_path = file_path.trim();
        if raw_path.is_empty() {
            return Err(ReadingError::InvalidInput("TXT 文件路径不能为空".into()));
        }
        if !Path::new(raw_path)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
        {
            return Err(ReadingError::InvalidInput("仅支持导入 .txt 文件".into()));
        }
        let canonical = canonical_txt_path(raw_path)?;
        let path = canonical.as_str();

        let (parsed, rule_name, skipped_rules) = self.parse_with_rules(path)?;
        if parsed.chapters.is_empty() {
            return Err(ReadingError::InvalidInput("未识别到可导入的章节".into()));
        }

        let book_url = format!("{LOCAL_TXT_SOURCE_KEY}://{path}");
        let raw_book_url = format!("{LOCAL_TXT_SOURCE_KEY}://{raw_path}");
        let existing = match self
            .books
            .find_by_source_url(LOCAL_TXT_SOURCE_KEY, &book_url)?
        {
            Some(book) => Some(book),
            None => self
                .books
                .find_by_source_url(LOCAL_TXT_SOURCE_KEY, &raw_book_url)?,
        };
        let created = existing.is_none();
        let mut book = match existing {
            Some(book) => book,
            None => crate::library::Book::new(
                &parsed.title,
                "本地导入",
                LOCAL_TXT_SOURCE_KEY,
                LOCAL_TXT_SOURCE_NAME,
                &book_url,
                &book_url,
                now_ms,
            ),
        };
        book.name = parsed.title.trim().to_string();
        if book.author.trim().is_empty() {
            book.author = "本地导入".into();
        }
        book.source_key = LOCAL_TXT_SOURCE_KEY.into();
        book.source_name = LOCAL_TXT_SOURCE_NAME.into();
        book.toc_url = book_url;
        book.book_type = LOCAL_TXT_BOOK_TYPE.into();
        let readable_count = parsed
            .chapters
            .iter()
            .filter(|chapter| !chapter.is_volume)
            .count();
        let chapter_count = if readable_count > 0 {
            readable_count
        } else {
            parsed.chapters.len()
        };
        book.total_chapter_count = chapter_count as i64;
        book.latest_chapter_title = parsed
            .chapters
            .iter()
            .rev()
            .find(|chapter| !chapter.is_volume)
            .or_else(|| parsed.chapters.last())
            .map(|chapter| chapter.title.clone());
        book.updated_at = now_ms;

        let chapters: Vec<_> = parsed
            .chapters
            .iter()
            .enumerate()
            .map(|(index, draft)| {
                let mut chapter = crate::library::Chapter::new(
                    book.id.clone(),
                    index as i64,
                    local_txt_chapter_url(draft.start, draft.end),
                    draft.title.clone(),
                );
                chapter.is_volume = draft.is_volume;
                chapter
            })
            .collect();
        // 重导同一本书时，按新目录重定位旧进度与书签；首次导入两者均为空。
        let old_progress = if created {
            None
        } else {
            self.progress.get_progress(&book.id)?
        };
        let relocated_progress = old_progress
            .as_ref()
            .map(|old| relocate_progress(old, &chapters, now_ms));
        let old_bookmarks = if created {
            Vec::new()
        } else {
            self.bookmarks.list_bookmarks(Some(&book.id))?
        };
        let relocated_bookmarks = relocate_bookmarks(&old_bookmarks, &chapters, now_ms);
        let local_file = LocalBookFile {
            book_id: book.id.clone(),
            file_path: path.to_string(),
            encoding: parsed.encoding.clone(),
            file_len: parsed.file_len as i64,
        };
        // 书籍、目录、本地文件映射、进度与书签在同一事务内写入，避免半成品书。
        self.books.replace_book_with_chapters(
            &book,
            &chapters,
            relocated_progress.as_ref(),
            &relocated_bookmarks,
            Some(&local_file),
            now_ms,
        )?;
        // GAP-053：首次导入优先归入现有「文学」自定义组；不凭空创建演示组，重导不覆盖用户手移分组。
        if created {
            if let Some(group) = self
                .groups
                .list_groups()?
                .into_iter()
                .find(|group| group.name == "文学")
            {
                self.groups.assign_book(&book.id, &group.id, now_ms)?;
            }
        }

        Ok(ImportLocalTxtResult {
            book_id: book.id,
            book_name: book.name,
            created,
            chapter_count,
            encoding: parsed.encoding,
            rule_name,
            skipped_rules,
        })
    }

    fn parse_with_rules(
        &self,
        path: &str,
    ) -> Result<(ParsedLocalTxt, String, Vec<String>), ReadingError> {
        let mut txt_rules: Vec<_> = self
            .rules
            .list_rules(RuleKind::Txt)?
            .into_iter()
            .filter_map(|rule| match rule {
                Rule::Txt(rule) if rule.is_enabled => Some(rule),
                _ => None,
            })
            .filter(|rule| {
                !rule.chapter_rule.trim().is_empty() || !rule.volume_rule.trim().is_empty()
            })
            .collect();
        txt_rules.sort_by_key(|rule| rule.sort_order);
        let candidates: Vec<LocalTxtRuleCandidate> = txt_rules
            .into_iter()
            .map(|rule| LocalTxtRuleCandidate {
                name: rule.name,
                chapter_rule: (!rule.chapter_rule.trim().is_empty())
                    .then(|| rule.chapter_rule.trim().to_string()),
                volume_rule: (!rule.volume_rule.trim().is_empty())
                    .then(|| rule.volume_rule.trim().to_string()),
            })
            .collect();
        let outcome = self.parser.parse_import(path, &candidates)?;
        if !outcome.skipped_rules.is_empty() {
            // OBS-031：坏规则不再静默跳过，保留诊断并供导入结果提示；不影响回退解析。
            eprintln!("TXT 目录规则跳过：{}", outcome.skipped_rules.join("；"));
        }
        Ok((outcome.parsed, outcome.rule_name, outcome.skipped_rules))
    }
}

/// GAP-051：导入路径规范化，兼容不同相对/绝对路径写法；Windows 规范前缀去掉 `\\?\` 便于显示与幂等。
fn canonical_txt_path(raw_path: &str) -> Result<String, ReadingError> {
    let path = PathBuf::from(raw_path);
    let canonical = std::fs::canonicalize(&path)
        .map_err(|_| ReadingError::InvalidInput("无法读取 TXT 文件，请检查路径是否存在".into()))?;
    if !canonical.is_file() {
        return Err(ReadingError::InvalidInput(
            "路径不是可读取的 TXT 文件".into(),
        ));
    }
    let text = canonical.to_string_lossy();
    Ok(text.strip_prefix(r"\\?\").unwrap_or(&text).to_string())
}
