use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Mutex;

use xy_reader_model::{
    BookSourceDraft, BookSourceEdit, BookSourceType, BookSourceWriteOutcome, ExploreBook,
    ExploreBookPage, ReadingError,
};

use super::*;
use crate::explore::FixtureExploreSource;

#[derive(Default)]
struct TestSourceStore {
    sources: Mutex<Vec<BookSource>>,
}

impl TestSourceStore {
    fn with(sources: Vec<BookSource>) -> Self {
        Self {
            sources: Mutex::new(sources),
        }
    }
}

impl SourceStore for TestSourceStore {
    fn list_book_sources(&self) -> Result<Vec<BookSource>, DataError> {
        Ok(self.sources.lock().unwrap().clone())
    }

    fn get_book_source(&self, source_id: &str) -> Result<Option<BookSource>, DataError> {
        Ok(self
            .sources
            .lock()
            .unwrap()
            .iter()
            .find(|source| source.id == source_id)
            .cloned())
    }

    fn upsert_book_source_draft(
        &self,
        _draft: &BookSourceDraft,
        _now_ms: i64,
    ) -> Result<BookSourceWriteOutcome, DataError> {
        unimplemented!()
    }

    fn update_book_source(&self, _edit: &BookSourceEdit, _now_ms: i64) -> Result<(), DataError> {
        unimplemented!()
    }

    fn list_book_source_group_names(&self, _source_id: &str) -> Result<Vec<String>, DataError> {
        Ok(vec!["测试".into()])
    }

    fn set_manual_order(&self, _source_id: &str, _manual_order: i64) -> Result<(), DataError> {
        unimplemented!()
    }

    fn set_source_pinned(&self, _source_id: &str, _pinned: bool) -> Result<i64, DataError> {
        unimplemented!()
    }
}

struct TestClock(AtomicI64);

impl Clock for TestClock {
    fn now_ms(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
struct TestCache {
    entries: Mutex<HashMap<String, ExploreCacheEntry>>,
    touches: Mutex<HashMap<String, i64>>,
}

impl ExploreCacheStore for TestCache {
    fn get_explore_cache(&self, key: &str) -> Result<Option<ExploreCacheEntry>, DataError> {
        Ok(self.entries.lock().unwrap().get(key).cloned())
    }

    fn put_explore_cache(&self, entry: &ExploreCacheEntry) -> Result<(), DataError> {
        self.entries
            .lock()
            .unwrap()
            .insert(entry.key.clone(), entry.clone());
        Ok(())
    }

    fn touch_explore_cache(&self, key: &str, now_ms: i64) -> Result<(), DataError> {
        self.touches.lock().unwrap().insert(key.to_string(), now_ms);
        Ok(())
    }

    fn delete_explore_cache(&self, key: &str) -> Result<(), DataError> {
        self.entries.lock().unwrap().remove(key);
        Ok(())
    }

    fn purge_expired_explore_cache(&self, now_ms: i64) -> Result<u64, DataError> {
        let mut entries = self.entries.lock().unwrap();
        let before = entries.len();
        entries.retain(|_, entry| !(entry.expires_at > 0 && now_ms >= entry.expires_at));
        Ok((before - entries.len()) as u64)
    }
}

struct TestPort {
    category_calls: AtomicUsize,
    book_calls: AtomicUsize,
    fail: Mutex<Option<String>>,
}

impl TestPort {
    fn new() -> Self {
        Self {
            category_calls: AtomicUsize::new(0),
            book_calls: AtomicUsize::new(0),
            fail: Mutex::new(None),
        }
    }

    fn set_fail(&self, message: Option<&str>) {
        *self.fail.lock().unwrap() = message.map(str::to_string);
    }
}

impl ExploreSourcePort for TestPort {
    fn fetch_categories(&self, source: &BookSource) -> Result<Vec<ExploreCategory>, DataError> {
        self.category_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(message) = self.fail.lock().unwrap().clone() {
            return Err(DataError::Source(message));
        }
        Ok(vec![ExploreCategory {
            source_id: source.id.clone(),
            category_key: "hot".into(),
            title: "热门".into(),
            order: 0,
        }])
    }

    fn fetch_books(
        &self,
        source: &BookSource,
        category_key: &str,
        page: u32,
        page_size: u32,
    ) -> Result<ExploreBookPage, DataError> {
        self.book_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(message) = self.fail.lock().unwrap().clone() {
            return Err(DataError::Source(message));
        }
        Ok(ExploreBookPage {
            items: vec![ExploreBook {
                detail_key: format!("k-{category_key}-{page}"),
                source_key: "s".into(),
                name: "书".into(),
                author: "作者".into(),
                source_name: source.name.clone(),
                book_type: BookSourceType::Text,
                cover_url: None,
                intro: String::new(),
                latest_chapter_title: None,
            }],
            page,
            page_size,
            has_more: page == 1,
        })
    }
}

fn source(id: &str, url: &str) -> BookSource {
    BookSource {
        id: id.into(),
        source_url: format!("https://{id}.test"),
        name: format!("源{id}"),
        source_type: BookSourceType::Text,
        is_enabled: true,
        is_explore_enabled: true,
        manual_order: 0,
        weight: 0,
        respond_time_ms: 0,
        last_update_at: 0,
        book_url_pattern: String::new(),
        explore_url: url.into(),
        search_url: String::new(),
        rule_search_json: None,
        rule_explore_json: None,
        rule_book_info_json: None,
        rule_toc_json: None,
        rule_content_json: None,
        rule_review_json: None,
        header_json: None,
        extra_json: None,
        js_lib: String::new(),
        js_lib_enabled: false,
        is_cookie_jar_enabled: false,
        concurrent_rate: None,
        comment: String::new(),
        variable_comment: String::new(),
        created_at: 0,
        updated_at: 10,
    }
}

fn build(
    sources: Vec<BookSource>,
    port: Arc<TestPort>,
    cache: Arc<TestCache>,
    clock: Arc<TestClock>,
) -> DefaultExploreRepository {
    DefaultExploreRepository::new(Arc::new(TestSourceStore::with(sources)), port, cache, clock)
}

#[test]
fn categories_cache_hit_touch_expire_and_force_refresh() {
    let port = Arc::new(TestPort::new());
    let cache = Arc::new(TestCache::default());
    let clock = Arc::new(TestClock(AtomicI64::new(1_000)));
    let repo = build(
        vec![source("s1", "fixture://s1")],
        port.clone(),
        cache.clone(),
        clock.clone(),
    );

    let first = repo.load_categories("s1", false).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(port.category_calls.load(Ordering::SeqCst), 1);
    let key = "explore:categories:s1:10:12";
    let entry = cache.entries.lock().unwrap().get(key).cloned().unwrap();
    assert_eq!(entry.expires_at, 1_000 + EXPLORE_CACHE_TTL_MS);
    assert_eq!(entry.created_at, 1_000);

    clock.0.store(1_100, Ordering::SeqCst);
    repo.load_categories("s1", false).unwrap();
    assert_eq!(port.category_calls.load(Ordering::SeqCst), 1);
    assert_eq!(cache.touches.lock().unwrap().get(key), Some(&1_100));

    clock
        .0
        .store(1_000 + EXPLORE_CACHE_TTL_MS, Ordering::SeqCst);
    repo.load_categories("s1", false).unwrap();
    assert_eq!(port.category_calls.load(Ordering::SeqCst), 2);

    repo.load_categories("s1", true).unwrap();
    assert_eq!(port.category_calls.load(Ordering::SeqCst), 3);
}

#[test]
fn refresh_failure_keeps_old_cache_and_reports_error() {
    let port = Arc::new(TestPort::new());
    let cache = Arc::new(TestCache::default());
    let clock = Arc::new(TestClock(AtomicI64::new(2_000)));
    let repo = build(
        vec![source("s1", "fixture://s1")],
        port.clone(),
        cache.clone(),
        clock.clone(),
    );

    repo.load_categories("s1", false).unwrap();
    port.set_fail(Some("模拟发现源超时"));
    let error = repo.load_categories("s1", true).unwrap_err();
    assert!(matches!(error, ReadingError::ContentUnavailable(message) if message.contains("超时")));
    assert!(cache
        .entries
        .lock()
        .unwrap()
        .contains_key("explore:categories:s1:10:12"));

    // 失败后旧缓存仍可在有效期内命中。
    port.set_fail(None);
    repo.load_categories("s1", false).unwrap();
    assert_eq!(port.category_calls.load(Ordering::SeqCst), 2);

    repo.load_books("s1", "hot", 1, 2, false).unwrap();
    port.set_fail(Some("模拟书单超时"));
    assert!(repo.load_books("s1", "hot", 1, 2, true).is_err());
    let old = repo.load_books("s1", "hot", 1, 2, false).unwrap();
    assert_eq!(old.items.len(), 1);
    assert_eq!(old.items[0].detail_key, "k-hot-1");
}

#[test]
fn fixture_paging_and_errors_and_unknown_category() {
    let port = Arc::new(TestPort::new());
    let cache = Arc::new(TestCache::default());
    let clock = Arc::new(TestClock(AtomicI64::new(3_000)));
    let repo = DefaultExploreRepository::new(
        Arc::new(TestSourceStore::with(vec![
            source("fixture", "fixture://xingyue"),
            source("http", "https://example.test/explore"),
            source("empty", ""),
        ])),
        Arc::new(FixtureExploreSource::new()),
        cache,
        clock,
    );

    let page1 = repo.load_books("fixture", "hot", 1, 2, false).unwrap();
    assert_eq!(page1.items.len(), 2);
    assert!(page1.has_more);
    assert_eq!(page1.items[0].detail_key, "fixture-cangqiong");
    let page2 = repo.load_books("fixture", "hot", 2, 2, false).unwrap();
    assert_eq!(page2.items.len(), 1);
    assert!(!page2.has_more);

    let unknown = repo
        .load_books("fixture", "missing", 1, 2, false)
        .unwrap_err();
    assert!(
        matches!(unknown, ReadingError::InvalidInput(message) if message.contains("分类不存在"))
    );

    let http = repo.load_categories("http", false).unwrap_err();
    assert!(
        matches!(http, ReadingError::ContentUnavailable(message) if message.contains("尚未接入"))
    );
    let empty = repo.load_categories("empty", false).unwrap_err();
    assert!(
        matches!(empty, ReadingError::ContentUnavailable(message) if message.contains("未配置发现入口"))
    );
    let missing = repo.load_books("nope", "hot", 1, 2, false).unwrap_err();
    assert!(matches!(missing, ReadingError::InvalidInput(_)));

    assert_eq!(port.category_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn opportunity_cleanup_removes_only_expired_cache_entries() {
    let port = Arc::new(TestPort::new());
    let cache = Arc::new(TestCache::default());
    let clock = Arc::new(TestClock(AtomicI64::new(5_000)));
    {
        let mut entries = cache.entries.lock().unwrap();
        for (key, expires_at) in [
            ("expired-key", 4_000),
            ("never-expire-key", 0),
            ("future-key", 9_000),
        ] {
            entries.insert(
                key.into(),
                ExploreCacheEntry {
                    key: key.into(),
                    value: "{}".into(),
                    expires_at,
                    created_at: 1,
                    last_accessed_at: 1,
                },
            );
        }
    }
    let repo = build(
        vec![source("s1", "fixture://s1")],
        port,
        cache.clone(),
        clock,
    );
    repo.load_categories("s1", false).unwrap();
    let entries = cache.entries.lock().unwrap();
    assert!(!entries.contains_key("expired-key"));
    assert!(entries.contains_key("never-expire-key"));
    assert!(entries.contains_key("future-key"));
}
