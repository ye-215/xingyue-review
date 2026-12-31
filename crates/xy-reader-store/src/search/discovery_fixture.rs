use xy_reader_model::{
    BookDetail, BookDiscoveryPort, BookSearchResult, ChapterDraft, ReadingError, SearchBooksResult,
    SourceRequestContext,
};

/// B 切片的内置发现适配器：用静态目录夹具模拟“搜索 → 详情 → 加书架/更新目录”，
/// 屏蔽在线书源规则解析；真实网络实现只需替换这个端口适配器。
pub struct FixtureBookDiscovery {
    books: Vec<BookDetail>,
}

impl FixtureBookDiscovery {
    pub fn new() -> Self {
        let first = BookDetail {
            detail_key: "fixture-cangqiong".to_string(),
            source_id: None,
            source_key: "xingyue-fixture".to_string(),
            source_name: "星阅示例源".to_string(),
            book_url: "fixture://cangqiong".to_string(),
            toc_url: "fixture://cangqiong/toc".to_string(),
            name: "苍穹剑录".to_string(),
            author: "青衫客".to_string(),
            book_type: "text".to_string(),
            cover_url: None,
            intro: Some("少年执剑行万里，于苍穹之下寻一条自己的道。".to_string()),
            chapters: vec![
                ChapterDraft::new("fixture://cangqiong/0", "第一章 山雨欲来"),
                ChapterDraft::new("fixture://cangqiong/1", "第二章 破庙残剑"),
                ChapterDraft::new("fixture://cangqiong/2", "第三章 长风入城"),
                ChapterDraft::new("fixture://cangqiong/3", "第四章 剑鸣九霄"),
            ],
        };
        let second = BookDetail {
            detail_key: "fixture-yanhai".to_string(),
            source_id: None,
            source_key: "xingyue-fixture".to_string(),
            source_name: "星阅示例源".to_string(),
            book_url: "fixture://yanhai".to_string(),
            toc_url: "fixture://yanhai/toc".to_string(),
            name: "烟海行舟".to_string(),
            author: "墨白".to_string(),
            book_type: "text".to_string(),
            cover_url: None,
            intro: Some("一叶扁舟浮于烟海，往来诸岛之间，记录风浪与人心。".to_string()),
            chapters: vec![
                ChapterDraft::new("fixture://yanhai/0", "第一章 雾起"),
                ChapterDraft::new("fixture://yanhai/1", "第二章 渡口"),
                ChapterDraft::new("fixture://yanhai/2", "第三章 潮声"),
            ],
        };
        let alt_cangqiong = BookDetail {
            detail_key: "fixture-cangqiong-alt".to_string(),
            source_id: None,
            source_key: "xingyue-fixture-alt".to_string(),
            source_name: "星阅备用源".to_string(),
            book_url: "fixture://cangqiong-alt".to_string(),
            toc_url: "fixture://cangqiong-alt/toc".to_string(),
            name: "苍穹剑录".to_string(),
            author: "青衫客".to_string(),
            book_type: "text".to_string(),
            cover_url: None,
            intro: Some("少年执剑行万里，于苍穹之下寻一条自己的道。（备用源）".to_string()),
            chapters: vec![
                ChapterDraft::new("fixture://cangqiong-alt/0", "第一章 山雨欲来"),
                ChapterDraft::new("fixture://cangqiong-alt/1", "第二章 破庙残剑"),
                ChapterDraft::new("fixture://cangqiong-alt/2", "第三章 长风入城"),
                ChapterDraft::new("fixture://cangqiong-alt/3", "第四章 剑鸣九霄"),
                ChapterDraft::new("fixture://cangqiong-alt/4", "第五章 新源补章"),
            ],
        };
        Self {
            books: vec![first, second, alt_cangqiong],
        }
    }

    fn to_search_result(book: &BookDetail) -> BookSearchResult {
        BookSearchResult {
            detail_key: book.detail_key.clone(),
            source_key: book.source_key.clone(),
            name: book.name.clone(),
            author: book.author.clone(),
            source_name: book.source_name.clone(),
            book_type: book.book_type.clone(),
            cover_url: book.cover_url.clone(),
            intro: book.intro.clone(),
            latest_chapter_title: None,
        }
    }
}

impl Default for FixtureBookDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

impl BookDiscoveryPort for FixtureBookDiscovery {
    fn search_books(
        &self,
        query: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<SearchBooksResult, ReadingError> {
        let keyword = query.trim().to_lowercase();
        let items = if keyword.is_empty() {
            self.books.iter().map(Self::to_search_result).collect()
        } else {
            self.books
                .iter()
                .filter(|book| {
                    book.name.to_lowercase().contains(&keyword)
                        || book.author.to_lowercase().contains(&keyword)
                        || book
                            .intro
                            .as_deref()
                            .unwrap_or_default()
                            .to_lowercase()
                            .contains(&keyword)
                })
                .map(Self::to_search_result)
                .collect()
        };
        Ok(SearchBooksResult {
            items,
            failures: Vec::new(),
        })
    }

    fn load_book_detail(
        &self,
        detail_key: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        self.books
            .iter()
            .find(|book| book.detail_key == detail_key)
            .cloned()
            .ok_or_else(|| ReadingError::BookNotFound(detail_key.to_string()))
    }

    fn fetch_chapters(
        &self,
        _source_key: &str,
        book_url: &str,
        _toc_url: Option<&str>,
        _ctx: &SourceRequestContext,
    ) -> Result<Vec<ChapterDraft>, ReadingError> {
        self.books
            .iter()
            .find(|book| book.book_url == book_url)
            .map(|book| book.chapters.clone())
            .ok_or_else(|| ReadingError::ContentUnavailable(book_url.to_string()))
    }

    fn resolve_book_url(
        &self,
        url: &str,
        _ctx: &SourceRequestContext,
    ) -> Result<BookDetail, ReadingError> {
        self.books
            .iter()
            .find(|book| book.book_url == url)
            .cloned()
            .ok_or_else(|| {
                ReadingError::ContentUnavailable(format!(
                    "当前内置示例源未收录该 URL：{url}（可用示例：fixture://yanhai）"
                ))
            })
    }
}
