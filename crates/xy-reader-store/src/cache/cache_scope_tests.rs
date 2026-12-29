use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use super::{chapter_cached_by_index, clear_book_source_stale};
use crate::reader::source::{BlobStore, CacheEntry, CacheStore};
use crate::DataError;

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
            .find(|entry| entry.cache_key == cache_key)
            .cloned())
    }
    fn upsert_cache_entry(&self, entry: &CacheEntry) -> Result<(), DataError> {
        self.entries.lock().unwrap().push(entry.clone());
        Ok(())
    }
    fn list_cache_entries_by_kind(&self, kind: &str) -> Result<Vec<CacheEntry>, DataError> {
        Ok(self
            .entries
            .lock()
            .unwrap()
            .iter()
            .filter(|entry| entry.kind == kind)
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
            .retain(|entry| entry.cache_key != cache_key);
        Ok(())
    }
}

struct RecordingBlobs {
    removed: Mutex<HashSet<String>>,
}

impl BlobStore for RecordingBlobs {
    fn read(&self, _relative_path: &str) -> Result<Option<String>, DataError> {
        Ok(None)
    }
    fn write(&self, _relative_path: &str, _content: &str) -> Result<(), DataError> {
        Ok(())
    }
    fn remove(&self, relative_path: &str) -> Result<(), DataError> {
        self.removed
            .lock()
            .unwrap()
            .insert(relative_path.to_string());
        Ok(())
    }
}

fn entry(key: &str, kind: &str, book_id: Option<&str>, path: &str) -> CacheEntry {
    CacheEntry {
        cache_key: key.into(),
        kind: kind.into(),
        book_id: book_id.map(str::to_string),
        chapter_id: Some("old-id".into()),
        relative_path: path.into(),
        content_hash: None,
        etag: None,
        byte_size: 10,
        fetched_at: 1,
        last_accessed_at: 1,
        expires_at: None,
    }
}

fn fixture() -> (Arc<FakeStore>, Arc<RecordingBlobs>) {
    let store = Arc::new(FakeStore {
        entries: Mutex::new(vec![
            entry(
                "chapter:v3:src-a:book-1:0",
                "chapter",
                Some("book-1"),
                "b/keep.txt",
            ),
            entry(
                "chapter:v3:src-a:book-1:1",
                "chapter",
                Some("book-1"),
                "b/stale1.txt",
            ),
            entry(
                "chapter:v3:src-a:book-1:9",
                "chapter",
                Some("book-1"),
                "b/stale9.txt",
            ),
            entry(
                "chapter:v3:src-a:book-1:bad",
                "chapter",
                Some("book-1"),
                "b/bad.txt",
            ),
            entry(
                "chapter:v3:src-b:book-1:1",
                "chapter",
                Some("book-1"),
                "b/other.txt",
            ),
            entry(
                "chapter:v3:src-a:book-2:1",
                "chapter",
                Some("book-2"),
                "b/otherbook.txt",
            ),
            entry(
                "chapter:book-1:legacy",
                "chapter",
                Some("book-1"),
                "b/legacy.txt",
            ),
            entry("image:cover", "image", None, "covers/a.png"),
        ]),
    });
    let blobs = Arc::new(RecordingBlobs {
        removed: Mutex::new(HashSet::new()),
    });
    (store, blobs)
}

#[test]
fn chapter_cached_by_index_is_same_book_and_any_source() {
    let (store, _) = fixture();
    assert!(chapter_cached_by_index(store.as_ref(), "book-1", 0).unwrap());
    assert!(chapter_cached_by_index(store.as_ref(), "book-1", 1).unwrap());
    assert!(chapter_cached_by_index(store.as_ref(), "book-2", 1).unwrap());
    assert!(!chapter_cached_by_index(store.as_ref(), "book-2", 0).unwrap());
    assert!(!chapter_cached_by_index(store.as_ref(), "book-1", 5).unwrap());
}

#[test]
fn stale_clear_only_removes_current_source_entries_outside_keep_indices() {
    let (store, blobs) = fixture();
    let cleared =
        clear_book_source_stale(store.as_ref(), blobs.as_ref(), "book-1", "src-a", &[0]).unwrap();
    assert_eq!(cleared, 3); // index 1、9 与非数字逻辑键
    let keys: Vec<String> = store
        .entries
        .lock()
        .unwrap()
        .iter()
        .map(|entry| entry.cache_key.clone())
        .collect();
    assert!(keys.contains(&"chapter:v3:src-a:book-1:0".to_string()));
    assert!(keys.contains(&"chapter:v3:src-b:book-1:1".to_string()));
    assert!(keys.contains(&"chapter:v3:src-a:book-2:1".to_string()));
    assert!(keys.contains(&"chapter:book-1:legacy".to_string()));
    assert!(keys.contains(&"image:cover".to_string()));
    assert!(!keys.contains(&"chapter:v3:src-a:book-1:1".to_string()));
    assert!(!keys.contains(&"chapter:v3:src-a:book-1:9".to_string()));
    assert!(!keys.contains(&"chapter:v3:src-a:book-1:bad".to_string()));
    let removed = blobs.removed.lock().unwrap().clone();
    assert!(removed.contains("b/stale1.txt"));
    assert!(removed.contains("b/stale9.txt"));
    assert!(removed.contains("b/bad.txt"));
    assert!(!removed.contains("b/keep.txt"));
    assert!(!removed.contains("b/other.txt"));
    assert!(!removed.contains("b/otherbook.txt"));
    assert!(!removed.contains("b/legacy.txt"));
}
