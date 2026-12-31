use xy_reader_model::{BookSource, BookSourceType, ExploreBook, ExploreBookPage, ExploreCategory};

use crate::explore::ExploreSourcePort;
use crate::DataError;

/// 开发/测试夹具发现源：只接受 `fixture://` 的 `explore_url`，不触网、不伪造未接入适配器。
#[derive(Debug, Clone, Default)]
pub struct FixtureExploreSource;

impl FixtureExploreSource {
    pub fn new() -> Self {
        Self
    }

    fn ensure_fixture(source: &BookSource) -> Result<(), DataError> {
        let url = source.explore_url.trim();
        if url.is_empty() {
            return Err(DataError::Source("该源未配置发现入口".into()));
        }
        if !url.starts_with("fixture://") {
            return Err(DataError::Source("发现源适配器尚未接入".into()));
        }
        Ok(())
    }

    fn categories(source: &BookSource) -> Vec<ExploreCategory> {
        vec![
            ExploreCategory {
                source_id: source.id.clone(),
                category_key: "hot".into(),
                title: "热门推荐".into(),
                order: 0,
            },
            ExploreCategory {
                source_id: source.id.clone(),
                category_key: "new".into(),
                title: "最新上架".into(),
                order: 1,
            },
            ExploreCategory {
                source_id: source.id.clone(),
                category_key: "finished".into(),
                title: "完结精选".into(),
                order: 2,
            },
        ]
    }

    fn all_books(_source: &BookSource, category_key: &str) -> Vec<ExploreBook> {
        let books = vec![
            (
                "fixture-cangqiong",
                "xingyue-fixture",
                "苍穹剑录",
                "青衫客",
                "星阅示例源",
                "少年执剑行万里，于苍穹之下寻一条自己的道。",
            ),
            (
                "fixture-yanhai",
                "xingyue-fixture",
                "烟海行舟",
                "墨白",
                "星阅示例源",
                "一叶扁舟浮于烟海，往来诸岛之间，记录风浪与人心。",
            ),
            (
                "fixture-cangqiong-alt",
                "xingyue-fixture-alt",
                "苍穹剑录（备用源）",
                "青衫客",
                "星阅备用源",
                "少年执剑行万里，于苍穹之下寻一条自己的道。（备用源）",
            ),
        ];
        let mut offset = match category_key {
            "hot" => 0,
            "new" => 1,
            "finished" => 2,
            _ => return Vec::new(),
        };
        offset %= books.len();
        let rotated = books
            .iter()
            .cycle()
            .skip(offset)
            .take(books.len())
            .map(
                |(detail_key, source_key, name, author, source_name, intro)| ExploreBook {
                    detail_key: detail_key.to_string(),
                    source_key: source_key.to_string(),
                    name: name.to_string(),
                    author: author.to_string(),
                    source_name: source_name.to_string(),
                    book_type: BookSourceType::Text,
                    cover_url: None,
                    intro: intro.to_string(),
                    latest_chapter_title: None,
                },
            )
            .collect();
        rotated
    }
}

impl ExploreSourcePort for FixtureExploreSource {
    fn fetch_categories(&self, source: &BookSource) -> Result<Vec<ExploreCategory>, DataError> {
        Self::ensure_fixture(source)?;
        Ok(Self::categories(source))
    }

    fn fetch_books(
        &self,
        source: &BookSource,
        category_key: &str,
        page: u32,
        page_size: u32,
    ) -> Result<ExploreBookPage, DataError> {
        Self::ensure_fixture(source)?;
        if page == 0 || page_size == 0 {
            return Err(DataError::Invalid("页码与每页数量必须大于 0".into()));
        }
        let categories = Self::categories(source);
        if !categories
            .iter()
            .any(|category| category.category_key == category_key)
        {
            return Err(DataError::Invalid(format!(
                "发现分类不存在：{category_key}"
            )));
        }
        let books = Self::all_books(source, category_key);
        let start = (page as usize - 1).saturating_mul(page_size as usize);
        let items = books
            .iter()
            .skip(start)
            .take(page_size as usize)
            .cloned()
            .collect::<Vec<_>>();
        let has_more = start.saturating_add(items.len()) < books.len();
        Ok(ExploreBookPage {
            items,
            page,
            page_size,
            has_more,
        })
    }
}
