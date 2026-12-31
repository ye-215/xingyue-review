//! `NativeExploreSource` / `CompositeExploreSource`（WIN-005）：发现页真实书源适配器。
//! `fixture://` 走夹具；其余非空 `exploreUrl` 交由新源引擎按 Legado 口径解析
//! （分类 JSON / `名称::url` / `@js:` / `<js>` / http(s) 等）；
//! 真实源失败绝不回落夹具，错误保留结构化 `SourceFailure` 中文文案。

use std::sync::Arc;

use xy_reader_model::{
    BookSource, ExploreBook, ExploreBookPage, ExploreCategory, SourceRequestContext,
};
use xy_reader_source::{ensure_text_source, SourceEngine, SyncSource};
use xy_reader_store::{DataError, ExploreSourcePort, FixtureExploreSource};

pub struct NativeExploreSource {
    engine: Arc<SourceEngine>,
    sync: Arc<SyncSource>,
}

impl NativeExploreSource {
    pub fn new(engine: Arc<SourceEngine>, sync: Arc<SyncSource>) -> Self {
        Self { engine, sync }
    }

    fn validate(source: &BookSource, stage: &str) -> Result<(), DataError> {
        ensure_text_source(source, stage).map_err(DataError::SourceFailure)
    }

    fn source_identity(source: &BookSource) -> String {
        source.source_url.trim().to_string()
    }

    fn category_key(source: &BookSource, index: usize, url: &str) -> String {
        serde_json::to_string(&[
            Self::source_identity(source),
            index.to_string(),
            url.to_string(),
        ])
        .unwrap_or_else(|_| format!("{}:{}", index, url))
    }
}

fn map_failure(failure: xy_reader_model::SourceFailure) -> DataError {
    if failure.kind == xy_reader_model::SourceErrorKind::Cancelled {
        DataError::Source("已取消".into())
    } else {
        DataError::SourceFailure(failure)
    }
}

impl ExploreSourcePort for NativeExploreSource {
    fn fetch_categories(&self, source: &BookSource) -> Result<Vec<ExploreCategory>, DataError> {
        Self::validate(source, "explore")?;
        let entry = self.engine.compiled_for(source);
        let ctx = SourceRequestContext::default();
        let raw = self
            .sync
            .explore_categories(entry, &ctx)
            .map_err(map_failure)?;
        Ok(raw
            .into_iter()
            .enumerate()
            .map(|(index, item)| ExploreCategory {
                source_id: source.id.clone(),
                category_key: Self::category_key(source, index, &item.url),
                title: item.title,
                order: index as i32,
            })
            .collect())
    }

    fn fetch_books(
        &self,
        source: &BookSource,
        category_key: &str,
        page: u32,
        page_size: u32,
    ) -> Result<ExploreBookPage, DataError> {
        Self::validate(source, "explore")?;
        if page == 0 || page_size == 0 {
            return Err(DataError::Invalid("页码与每页数量必须大于 0".into()));
        }
        let parts: Vec<String> = serde_json::from_str(category_key)
            .map_err(|_| DataError::Invalid("发现分类不存在或已失效".into()))?;
        if parts.len() != 3 || parts[0] != Self::source_identity(source) {
            return Err(DataError::Invalid("发现分类不存在或已失效".into()));
        }
        let index: usize = parts[1]
            .parse()
            .map_err(|_| DataError::Invalid("发现分类不存在或已失效".into()))?;
        let entry = self.engine.compiled_for(source);
        let ctx = SourceRequestContext::default();
        let mut items = self
            .sync
            .explore_books(entry, index, page as i64, &ctx)
            .map_err(map_failure)?;
        items.truncate(page_size as usize);
        let has_more = items.len() >= page_size as usize;
        let source_name = if source.name.trim().is_empty() {
            "未知书源".to_string()
        } else {
            source.name.clone()
        };
        let mapped = items
            .into_iter()
            .map(|item| ExploreBook {
                detail_key: item.detail_key,
                source_key: if item.source_key.trim().is_empty() {
                    Self::source_identity(source)
                } else {
                    item.source_key
                },
                name: item.name,
                author: item.author,
                source_name: if item.source_name.trim().is_empty() {
                    source_name.clone()
                } else {
                    item.source_name
                },
                book_type: source.source_type,
                cover_url: item.cover_url,
                intro: item.intro.unwrap_or_default(),
                latest_chapter_title: item.latest_chapter_title,
            })
            .collect();
        Ok(ExploreBookPage {
            items: mapped,
            page,
            page_size,
            has_more,
        })
    }
}

/// 按 `explore_url` 路由：仅夹具地址走夹具，其余非空配置交给源引擎按 Legado 规则解析；
/// 夹具与真实源严格隔离，未配置发现入口时明确报错。
pub struct CompositeExploreSource {
    fixture: FixtureExploreSource,
    native: Arc<NativeExploreSource>,
}

impl CompositeExploreSource {
    pub fn new(fixture: FixtureExploreSource, native: Arc<NativeExploreSource>) -> Self {
        Self { fixture, native }
    }

    fn route(source: &BookSource) -> Result<&'static str, DataError> {
        route_target(&source.explore_url)
    }
}

fn route_target(explore_url: &str) -> Result<&'static str, DataError> {
    let url = explore_url.trim();
    if url.is_empty() {
        return Err(DataError::Source("该源未配置发现入口".into()));
    }
    if url.starts_with("fixture://") {
        Ok("fixture")
    } else {
        // 分类 JSON / `名称::url` / `@js:` / `<js>` / http(s) 均交给源引擎按 Legado 口径解析。
        Ok("native")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_target_accepts_legado_explore_formats_and_isolates_fixture() {
        assert!(matches!(
            route_target("  "),
            Err(DataError::Source(message)) if message == "该源未配置发现入口"
        ));
        assert_eq!(route_target("fixture://explore").unwrap(), "fixture");
        for value in [
            "https://example.test/explore",
            "http://example.test/explore",
            r#"[{"title":"玄幻","url":"/xuanhuan"}]"#,
            "玄幻::/xuanhuan",
            "@js:result",
            "<js>result</js>",
        ] {
            assert_eq!(route_target(value).unwrap(), "native", "value={value}");
        }
    }
}

impl ExploreSourcePort for CompositeExploreSource {
    fn fetch_categories(&self, source: &BookSource) -> Result<Vec<ExploreCategory>, DataError> {
        match Self::route(source)? {
            "fixture" => self.fixture.fetch_categories(source),
            _ => self.native.fetch_categories(source),
        }
    }

    fn fetch_books(
        &self,
        source: &BookSource,
        category_key: &str,
        page: u32,
        page_size: u32,
    ) -> Result<ExploreBookPage, DataError> {
        match Self::route(source)? {
            "fixture" => self
                .fixture
                .fetch_books(source, category_key, page, page_size),
            _ => self
                .native
                .fetch_books(source, category_key, page, page_size),
        }
    }
}

/// 组合根入口：夹具 + 新源引擎 的真实发现路由，供 `bootstrap` 单行注入。
pub fn composite_explore_source(
    engine: Arc<SourceEngine>,
    sync: Arc<SyncSource>,
) -> Arc<CompositeExploreSource> {
    Arc::new(CompositeExploreSource::new(
        FixtureExploreSource::new(),
        Arc::new(NativeExploreSource::new(engine, sync)),
    ))
}
