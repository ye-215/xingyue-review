use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::reader::source::CacheEntry;
use xy_reader_model::{Book, Chapter, Clock, FetchedChapterContent};

struct FixedClock;
impl Clock for FixedClock {
    fn now_ms(&self) -> i64 {
        1_000
    }
}

#[derive(Default)]
struct FakeStore {
    entries: Mutex<Vec<CacheEntry>>,
}
impl CacheStore for FakeStore {
    fn get_cache_entry(&self, cache_key: &str) -> Result<Option<CacheEntry>, DataError> {
        Ok(self
            .entries
            .lock()
            .unwrap()
            .iter()
            .find(|e| e.cache_key == cache_key)
            .cloned())
    }
    fn upsert_cache_entry(&self, entry: &CacheEntry) -> Result<(), DataError> {
        let mut entries = self.entries.lock().unwrap();
        entries.retain(|e| e.cache_key != entry.cache_key);
        entries.push(entry.clone());
        Ok(())
    }
    fn list_cache_entries_by_kind(&self, kind: &str) -> Result<Vec<CacheEntry>, DataError> {
        Ok(self
            .entries
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.kind == kind)
            .cloned()
            .collect())
    }
    fn list_all_cache_entries(&self) -> Result<Vec<CacheEntry>, DataError> {
        Ok(self.entries.lock().unwrap().clone())
    }
    fn delete_cache_entry(&self, cache_key: &str) -> Result<(), DataError> {
        self.entries
            .lock()
            .unwrap()
            .retain(|e| e.cache_key != cache_key);
        Ok(())
    }
    fn touch_cache_entry(&self, cache_key: &str, now_ms: i64) -> Result<(), DataError> {
        if let Some(e) = self
            .entries
            .lock()
            .unwrap()
            .iter_mut()
            .find(|e| e.cache_key == cache_key)
        {
            e.last_accessed_at = now_ms;
        }
        Ok(())
    }
}

#[derive(Default)]
struct FakeBlobs {
    files: Mutex<HashMap<String, String>>,
}
impl BlobStore for FakeBlobs {
    fn read(&self, relative_path: &str) -> Result<Option<String>, DataError> {
        Ok(self.files.lock().unwrap().get(relative_path).cloned())
    }
    fn write(&self, relative_path: &str, content: &str) -> Result<(), DataError> {
        self.files
            .lock()
            .unwrap()
            .insert(relative_path.to_string(), content.to_string());
        Ok(())
    }
    fn remove(&self, relative_path: &str) -> Result<(), DataError> {
        self.files.lock().unwrap().remove(relative_path);
        Ok(())
    }
    fn list_paths(&self) -> Result<Vec<String>, DataError> {
        Ok(self.files.lock().unwrap().keys().cloned().collect())
    }
}

struct FakeSource {
    fetches: Mutex<usize>,
    text: Mutex<String>,
    fail: Mutex<bool>,
}
impl FakeSource {
    fn new(text: &str) -> Self {
        Self {
            fetches: Mutex::new(0),
            text: Mutex::new(text.to_string()),
            fail: Mutex::new(false),
        }
    }
    fn set(&self, text: &str) {
        *self.text.lock().unwrap() = text.to_string();
    }
    fn set_fail(&self, fail: bool) {
        *self.fail.lock().unwrap() = fail;
    }
    fn fetches(&self) -> usize {
        *self.fetches.lock().unwrap()
    }
}
impl ChapterSourceAdapter for FakeSource {
    fn fetch_text(&self, _book: &Book, _chapter: &Chapter) -> Result<String, DataError> {
        *self.fetches.lock().unwrap() += 1;
        if *self.fail.lock().unwrap() {
            return Err(DataError::Source("网络失败".into()));
        }
        Ok(self.text.lock().unwrap().clone())
    }
    fn fetch_content(
        &self,
        book: &Book,
        chapter: &Chapter,
    ) -> Result<FetchedChapterContent, DataError> {
        Ok(FetchedChapterContent {
            text: self.fetch_text(book, chapter)?,
            ..Default::default()
        })
    }
}

fn book(id: &str, source_key: &str) -> Book {
    let mut book = Book::new(
        "测试书",
        "作者",
        source_key,
        "测试源",
        "https://example.test/book",
        "https://example.test/toc",
        1,
    );
    book.id = id.to_string();
    book
}

fn chapter(book_id: &str, index: i64) -> Chapter {
    let mut chapter = Chapter::new(
        book_id,
        index,
        "https://example.test/ch",
        format!("第{}章", index + 1),
    );
    chapter.id = format!("{book_id}-ch-{index}");
    chapter
}

fn service(source: Arc<FakeSource>) -> (ChapterContentService, Arc<FakeStore>, Arc<FakeBlobs>) {
    let store = Arc::new(FakeStore::default());
    let blobs = Arc::new(FakeBlobs::default());
    let service =
        ChapterContentService::new(store.clone(), blobs.clone(), source, Arc::new(FixedClock));
    (service, store, blobs)
}

#[test]
fn v3_key_roundtrip_and_legacy_key_stays_compatible_for_cleanup() {
    let key = chapter_cache_key_v3("src:abc", "book-1", "12");
    assert_eq!(key, "chapter:v3:src:abc:book-1:12");
    assert_eq!(
        parse_chapter_cache_key_v3(&key),
        Some(("src:abc", "book-1", "12"))
    );
    assert_eq!(
        chapter_cache_key_for("book-1", "ch-1"),
        "chapter:book-1:ch-1"
    );
    assert_eq!(parse_chapter_cache_key_v3("chapter:book-1:ch-1"), None);
}

#[test]
fn hits_v3_cache_with_integrity_and_touch_then_self_heals_corruption() {
    let source = Arc::new(FakeSource::new("第1章\n正文一\n正文二"));
    let (svc, store, blobs) = service(source.clone());
    let book = book("book-1", "src-a");
    let chapter = chapter("book-1", 0);

    let fresh = svc.load_content(&book, &chapter).unwrap();
    assert!(!fresh.cached);
    assert_eq!(fresh.text, "正文一\n正文二");
    assert_eq!(source.fetches(), 1);
    let key = chapter_cache_key_v3("src-a", "book-1", "0");
    let entry = store.get_cache_entry(&key).unwrap().unwrap();
    assert!(entry.content_hash.is_some());
    assert_eq!(
        entry.byte_size as usize,
        blobs.files.lock().unwrap()[&entry.relative_path].len()
    );

    let cached = svc.load_content(&book, &chapter).unwrap();
    assert!(cached.cached);
    assert_eq!(cached.cache_source_key.as_deref(), Some("src-a"));
    assert_eq!(source.fetches(), 1);

    // 篡改文件后读取失败自愈：重新回源并覆盖坏条目。
    blobs
        .files
        .lock()
        .unwrap()
        .insert(entry.relative_path.clone(), "bad".into());
    let healed = svc.load_content(&book, &chapter).unwrap();
    assert!(!healed.cached);
    assert_eq!(source.fetches(), 2);
    assert_eq!(healed.text, "正文一\n正文二");
    assert!(svc.load_content(&book, &chapter).unwrap().cached);
}

#[test]
fn force_refresh_bypasses_cache_overwrites_and_keeps_old_on_failure() {
    let source = Arc::new(FakeSource::new("旧正文"));
    let (svc, _store, _blobs) = service(source.clone());
    let book = book("book-1", "src-a");
    let chapter = chapter("book-1", 0);
    assert_eq!(svc.load_content(&book, &chapter).unwrap().text, "旧正文");

    source.set("新正文");
    let forced = svc.load_content_force(&book, &chapter).unwrap();
    assert!(!forced.cached);
    assert_eq!(forced.text, "新正文");
    assert_eq!(svc.load_content(&book, &chapter).unwrap().text, "新正文");

    source.set_fail(true);
    assert!(svc.load_content_force(&book, &chapter).is_err());
    let retained = svc.load_content(&book, &chapter).unwrap();
    assert!(retained.cached);
    assert_eq!(retained.text, "新正文");
}

#[test]
fn old_source_fallback_is_limited_to_same_book_and_logical_chapter() {
    let source = Arc::new(FakeSource::new("备用新源"));
    let (svc, store, blobs) = service(source.clone());
    let target_book = book("book-1", "src-new");
    let target_chapter = chapter("book-1", 0);

    // 写入同书同章节序号的旧源缓存；另一本书同序号不得被回退读取。
    let payload = encode_cached_chapter("旧源正文", &[], &[]);
    let hash = content_hash_hex(payload.as_bytes());
    let path = cache_relative_path("chapter:v3:src-old:book-1:0", &hash);
    blobs.write(&path, &payload).unwrap();
    store
        .upsert_cache_entry(&CacheEntry {
            cache_key: "chapter:v3:src-old:book-1:0".into(),
            kind: "chapter".into(),
            book_id: Some("book-1".into()),
            chapter_id: Some("old-id".into()),
            relative_path: path.clone(),
            content_hash: Some(hash.clone()),
            etag: None,
            byte_size: payload.len() as i64,
            fetched_at: 10,
            last_accessed_at: 10,
            expires_at: None,
        })
        .unwrap();
    let other_path = cache_relative_path("chapter:v3:src-old:book-2:0", &hash);
    blobs.write(&other_path, &payload).unwrap();
    store
        .upsert_cache_entry(&CacheEntry {
            cache_key: "chapter:v3:src-old:book-2:0".into(),
            kind: "chapter".into(),
            book_id: Some("book-2".into()),
            chapter_id: Some("other-id".into()),
            relative_path: other_path,
            content_hash: Some(hash),
            etag: None,
            byte_size: payload.len() as i64,
            fetched_at: 10,
            last_accessed_at: 10,
            expires_at: None,
        })
        .unwrap();

    let fallback = svc.load_content(&target_book, &target_chapter).unwrap();
    assert!(fallback.cached);
    assert_eq!(fallback.text, "旧源正文");
    assert_eq!(fallback.cache_source_key.as_deref(), Some("src-old"));
    assert_eq!(source.fetches(), 0);

    let other_book = book("book-2", "src-new");
    let other_ch = chapter("book-2", 1);
    let fresh = svc.load_content(&other_book, &other_ch).unwrap();
    assert!(!fresh.cached);
    assert_eq!(source.fetches(), 1);
}

#[test]
fn quota_lru_evicts_oldest_and_protects_current_book_and_key() {
    let source = Arc::new(FakeSource::new("x"));
    let (svc, store, blobs) = service(source);
    for (i, key) in [
        "chapter:v3:src:book-a:0",
        "chapter:v3:src:book-b:0",
        "chapter:v3:src:book-c:0",
    ]
    .iter()
    .enumerate()
    {
        let payload = "x".repeat(40);
        let hash = content_hash_hex(payload.as_bytes());
        let path = cache_relative_path(key, &hash);
        blobs.write(&path, &payload).unwrap();
        store
            .upsert_cache_entry(&CacheEntry {
                cache_key: (*key).into(),
                kind: "chapter".into(),
                book_id: Some(format!("book-{}", ['a', 'b', 'c'][i])),
                chapter_id: Some(format!("ch-{i}")),
                relative_path: path,
                content_hash: Some(hash),
                etag: None,
                byte_size: 40,
                fetched_at: i as i64,
                last_accessed_at: i as i64,
                expires_at: None,
            })
            .unwrap();
    }
    // quota=100 => target=80；总量 120，需淘汰最旧一条（40），但不能淘汰受保护的当前书 book-a。
    let report = svc
        .enforce_quota_for(100, Some("book-a"), Some("chapter:v3:src:book-a:0"))
        .unwrap();
    assert_eq!(report.removed_entries, 1);
    assert_eq!(report.freed_bytes, 40);
    assert!(store
        .get_cache_entry("chapter:v3:src:book-b:0")
        .unwrap()
        .is_none());
    assert!(store
        .get_cache_entry("chapter:v3:src:book-a:0")
        .unwrap()
        .is_some());
    assert!(store
        .get_cache_entry("chapter:v3:src:book-c:0")
        .unwrap()
        .is_some());
}

#[test]
fn cleanup_legacy_and_reconcile_remove_old_rows_orphans_and_temps() {
    let source = Arc::new(FakeSource::new("x"));
    let (svc, store, blobs) = service(source);
    blobs.write("chapters/old.txt", "legacy").unwrap();
    blobs.write("source_raw/old.txt", "legacy").unwrap();
    blobs.write("chapters/orphan.txt", "orphan").unwrap();
    blobs.write("chapters/.x.tmp-1-1", "temp").unwrap();
    for key in ["chapter:book-1:ch-1", "source_content:abc"] {
        store
            .upsert_cache_entry(&CacheEntry {
                cache_key: key.into(),
                kind: "chapter".into(),
                book_id: None,
                chapter_id: None,
                relative_path: if key.starts_with("source_content") {
                    "source_raw/old.txt".into()
                } else {
                    "chapters/old.txt".into()
                },
                content_hash: None,
                etag: None,
                byte_size: 6,
                fetched_at: 1,
                last_accessed_at: 1,
                expires_at: None,
            })
            .unwrap();
    }
    let report = svc.reconcile().unwrap();
    assert_eq!(report.removed_entries, 2);
    assert!(report.removed_orphans >= 2);
    assert!(store.list_all_cache_entries().unwrap().is_empty());
    assert!(blobs.files.lock().unwrap().is_empty());
}
