use std::sync::Arc;

use xy_reader_model::{
    BookSource, BookSourceType, Clock, ExploreBookPage, ExploreCategory, ExploreEntry,
    ExploreRepository, ReadingError, SOURCE_PIN_BASE,
};

use crate::explore::explore_source_port::ExploreSourcePort;
use crate::explore::{ExploreCacheEntry, ExploreCacheStore, EXPLORE_CACHE_TTL_MS};
use crate::source::SourceStore;
use crate::DataError;

fn map_err(error: DataError) -> ReadingError {
    error.into_reading_error()
}

/// 发现读仓储：读源入口，分类/书单走 `cache_entries` 派生缓存，源能力由端口提供。
pub struct DefaultExploreRepository {
    sources: Arc<dyn SourceStore>,
    source_port: Arc<dyn ExploreSourcePort>,
    cache: Arc<dyn ExploreCacheStore>,
    clock: Arc<dyn Clock>,
}

impl DefaultExploreRepository {
    pub fn new(
        sources: Arc<dyn SourceStore>,
        source_port: Arc<dyn ExploreSourcePort>,
        cache: Arc<dyn ExploreCacheStore>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            sources,
            source_port,
            cache,
            clock,
        }
    }
    fn opportunity_cleanup(&self, now_ms: i64) {
        if let Err(error) = self.cache.purge_expired_explore_cache(now_ms) {
            eprintln!("发现缓存过期清理失败，保留旧条目：{error}");
        }
    }
    fn usable_source(&self, source_id: &str) -> Result<BookSource, ReadingError> {
        let source = self
            .sources
            .get_book_source(source_id)
            .map_err(map_err)?
            .ok_or_else(|| ReadingError::InvalidInput("发现源不存在".into()))?;
        if !source.is_enabled || !source.is_explore_enabled {
            return Err(ReadingError::InvalidInput("发现源不存在或未启用".into()));
        }
        Ok(source)
    }
    fn read_cache<T: serde::de::DeserializeOwned>(
        &self,
        key: &str,
        now_ms: i64,
    ) -> Result<Option<T>, ReadingError> {
        let Some(entry) = self.cache.get_explore_cache(key).map_err(map_err)? else {
            return Ok(None);
        };
        if entry.expires_at > 0 && now_ms >= entry.expires_at {
            return Ok(None);
        }
        match serde_json::from_str::<T>(&entry.value) {
            Ok(value) => {
                self.cache
                    .touch_explore_cache(key, now_ms)
                    .map_err(map_err)?;
                Ok(Some(value))
            }
            // 派生缓存损坏按未命中处理，成功拉取后会覆盖；失败时保留旧条目。
            Err(_) => Ok(None),
        }
    }
    fn write_cache<T: serde::Serialize>(
        &self,
        key: &str,
        value: &T,
        now_ms: i64,
    ) -> Result<(), ReadingError> {
        let json = serde_json::to_string(value)
            .map_err(|error| ReadingError::Storage(format!("发现缓存序列化失败：{error}")))?;
        let entry = ExploreCacheEntry {
            key: key.to_string(),
            value: json,
            expires_at: now_ms.saturating_add(EXPLORE_CACHE_TTL_MS),
            created_at: now_ms,
            last_accessed_at: now_ms,
        };
        self.cache.put_explore_cache(&entry).map_err(map_err)
    }
}

impl ExploreRepository for DefaultExploreRepository {
    fn list_entries(&self) -> Result<Vec<ExploreEntry>, ReadingError> {
        let sources = self.sources.list_book_sources().map_err(map_err)?;
        let mut group_map = self
            .sources
            .list_book_source_group_names_all()
            .map_err(map_err)?;
        let mut entries = Vec::new();
        for source in sources {
            if !source.is_enabled
                || !source.is_explore_enabled
                || source.source_type != BookSourceType::Text
                || source.explore_url.trim().is_empty()
            {
                continue;
            }
            let group_names = group_map.remove(&source.id).unwrap_or_default();
            entries.push(ExploreEntry {
                source_id: source.id,
                name: source.name,
                source_type: source.source_type,
                source_url: source.source_url,
                explore_url: source.explore_url,
                comment: source.comment,
                group_names,
                is_pinned: source.manual_order <= SOURCE_PIN_BASE,
                is_enabled: source.is_enabled,
                is_explore_enabled: source.is_explore_enabled,
            });
        }
        Ok(entries)
    }

    fn load_categories(
        &self,
        source_id: &str,
        force_refresh: bool,
    ) -> Result<Vec<ExploreCategory>, ReadingError> {
        let source = self.usable_source(source_id)?;
        let key = super::cache_key::category_cache_key(&source);
        let now_ms = self.clock.now_ms();
        self.opportunity_cleanup(now_ms);
        if !force_refresh {
            if let Some(cached) = self.read_cache::<Vec<ExploreCategory>>(&key, now_ms)? {
                return Ok(cached);
            }
        }
        let categories = self
            .source_port
            .fetch_categories(&source)
            .map_err(map_err)?;
        self.write_cache(&key, &categories, now_ms)
            .unwrap_or_else(|error| eprintln!("发现分类缓存写入失败，已返回实时结果：{error}"));
        Ok(categories)
    }

    fn load_books(
        &self,
        source_id: &str,
        category_key: &str,
        page: u32,
        page_size: u32,
        force_refresh: bool,
    ) -> Result<ExploreBookPage, ReadingError> {
        let source = self.usable_source(source_id)?;
        let categories = self.load_categories(source_id, false)?;
        if !categories
            .iter()
            .any(|category| category.category_key == category_key)
        {
            return Err(ReadingError::InvalidInput(format!(
                "发现分类不存在：{category_key}"
            )));
        }
        let key = super::cache_key::books_cache_key(&source, &category_key, page, page_size);
        let now_ms = self.clock.now_ms();
        self.opportunity_cleanup(now_ms);
        if !force_refresh {
            if let Some(cached) = self.read_cache::<ExploreBookPage>(&key, now_ms)? {
                return Ok(cached);
            }
        }
        let result = self
            .source_port
            .fetch_books(&source, category_key, page, page_size)
            .map_err(map_err)?;
        self.write_cache(&key, &result, now_ms)
            .unwrap_or_else(|error| eprintln!("发现书单缓存写入失败，已返回实时结果：{error}"));
        Ok(result)
    }
}

#[cfg(test)]
#[path = "repository_tests.rs"]
mod tests;
