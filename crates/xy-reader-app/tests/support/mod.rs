#![allow(dead_code)]

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use xy_reader_app::{Book, Chapter, ReaderSliceHost};
use xy_reader_store::{BookStore, ChapterSourceAdapter, ChapterStore, DataError};

pub struct FixtureSource {
    texts: Mutex<HashMap<String, String>>,
    failures: Mutex<HashSet<String>>,
    fetches: AtomicUsize,
}

impl FixtureSource {
    pub fn new() -> Self {
        Self {
            texts: Mutex::new(HashMap::new()),
            failures: Mutex::new(HashSet::new()),
            fetches: AtomicUsize::new(0),
        }
    }

    pub fn set_text(&self, chapter_id: &str, text: &str) {
        self.texts
            .lock()
            .unwrap()
            .insert(chapter_id.to_string(), text.to_string());
    }

    pub fn fail(&self, chapter_id: &str) {
        self.failures.lock().unwrap().insert(chapter_id.to_string());
    }

    pub fn fetches(&self) -> usize {
        self.fetches.load(Ordering::SeqCst)
    }
}

impl ChapterSourceAdapter for FixtureSource {
    fn fetch_text(&self, _book: &Book, chapter: &Chapter) -> Result<String, DataError> {
        self.fetches.fetch_add(1, Ordering::SeqCst);
        if self.failures.lock().unwrap().contains(&chapter.id) {
            return Err(DataError::Source(format!(
                "simulated failure for chapter {}",
                chapter.id
            )));
        }
        self.texts
            .lock()
            .unwrap()
            .get(&chapter.id)
            .cloned()
            .ok_or_else(|| DataError::Source(format!("no fixture text for {}", chapter.id)))
    }
}

pub fn seed_book(
    host: &ReaderSliceHost,
    source: &FixtureSource,
    name: &str,
    chapter_specs: &[(&str, &str)],
    now_ms: i64,
) -> (Book, Vec<Chapter>) {
    let mut book = Book::new(
        name,
        "测试作者",
        "fixture",
        "测试源",
        format!("book://{name}"),
        format!("toc://{name}"),
        now_ms,
    );
    book.total_chapter_count = chapter_specs.len() as i64;
    let chapters: Vec<Chapter> = chapter_specs
        .iter()
        .enumerate()
        .map(|(index, (url, title))| Chapter::new(book.id.clone(), index as i64, *url, *title))
        .collect();

    host.store().upsert_book(&book).unwrap();
    host.store().replace_chapters(&book.id, &chapters).unwrap();
    for (index, chapter) in chapters.iter().enumerate() {
        source.set_text(
            &chapter.id,
            &format!(
                "这是《{name}》第 {} 章正文，用于验证续读与缓存。ABCDEFG",
                index + 1
            ),
        );
    }
    (book, chapters)
}
