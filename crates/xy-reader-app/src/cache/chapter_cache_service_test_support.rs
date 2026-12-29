use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use xy_reader_model::{
    CacheConnectivityPort, CacheSettings, Chapter, ChapterContent, ChapterContentPort,
    ChapterRepository, Clock, ReadingError, SettingsRepository, SourceErrorKind, SourceFailure,
};

use super::{ChapterCacheOptions, ChapterCacheService};

struct FixedClock;
impl Clock for FixedClock {
    fn now_ms(&self) -> i64 {
        1_000
    }
}

#[derive(Clone)]
struct FakeBook {
    book: xy_reader_model::Book,
    chapters: Vec<Chapter>,
}

struct FakeBooks {
    books: Mutex<HashMap<String, FakeBook>>,
}
impl FakeBooks {
    fn new(book: FakeBook) -> Self {
        let mut map = HashMap::new();
        map.insert(book.book.id.clone(), book);
        Self {
            books: Mutex::new(map),
        }
    }
}
impl xy_reader_model::BookRepository for FakeBooks {
    fn list_bookshelf(&self) -> Result<Vec<xy_reader_model::BookSummary>, ReadingError> {
        Ok(Vec::new())
    }
    fn get_book(&self, book_id: &str) -> Result<Option<xy_reader_model::Book>, ReadingError> {
        Ok(self
            .books
            .lock()
            .unwrap()
            .get(book_id)
            .map(|entry| entry.book.clone()))
    }
    fn find_by_source_url(
        &self,
        _source_key: &str,
        _book_url: &str,
    ) -> Result<Option<xy_reader_model::Book>, ReadingError> {
        Ok(None)
    }
    fn upsert_book(&self, _book: &xy_reader_model::Book) -> Result<(), ReadingError> {
        Ok(())
    }
    fn replace_book_with_chapters(
        &self,
        _book: &xy_reader_model::Book,
        _chapters: &[Chapter],
        _progress: Option<&xy_reader_model::ReadingProgress>,
        _bookmarks: &[xy_reader_model::Bookmark],
        _local_file: Option<&xy_reader_model::LocalBookFile>,
        _now_ms: i64,
    ) -> Result<(), ReadingError> {
        Ok(())
    }
    fn set_book_manual_order(
        &self,
        _book_id: &str,
        _manual_order: i64,
        _now_ms: i64,
    ) -> Result<bool, ReadingError> {
        Ok(false)
    }
    fn set_book_pinned(&self, _book_id: &str, _pinned: bool) -> Result<bool, ReadingError> {
        Ok(false)
    }
    fn set_books_manual_order(&self, _ordered_book_ids: &[String]) -> Result<bool, ReadingError> {
        Ok(false)
    }
    fn delete_book(&self, _book_id: &str) -> Result<bool, ReadingError> {
        Ok(false)
    }
    fn delete_books(&self, _book_ids: &[String]) -> Result<usize, ReadingError> {
        Ok(0)
    }
}

struct FakeChapters {
    books: Arc<FakeBooks>,
}
impl ChapterRepository for FakeChapters {
    fn list_chapters(&self, book_id: &str) -> Result<Vec<Chapter>, ReadingError> {
        Ok(self
            .books
            .books
            .lock()
            .unwrap()
            .get(book_id)
            .map(|entry| entry.chapters.clone())
            .unwrap_or_default())
    }
    fn get_chapter(&self, _chapter_id: &str) -> Result<Option<Chapter>, ReadingError> {
        Ok(None)
    }
    fn replace_chapters(&self, _book_id: &str, _chapters: &[Chapter]) -> Result<(), ReadingError> {
        Ok(())
    }
}

struct FakeSettings {
    settings: Mutex<CacheSettings>,
}
impl FakeSettings {
    fn new(settings: CacheSettings) -> Self {
        Self {
            settings: Mutex::new(settings),
        }
    }
}
impl SettingsRepository for FakeSettings {
    fn load_appearance(&self) -> Result<xy_reader_model::AppearanceSettings, ReadingError> {
        Ok(Default::default())
    }
    fn save_appearance(
        &self,
        _settings: &xy_reader_model::AppearanceSettings,
    ) -> Result<(), ReadingError> {
        Ok(())
    }
    fn load_reading_goal(&self) -> Result<Option<xy_reader_model::ReadingGoal>, ReadingError> {
        Ok(None)
    }
    fn save_reading_goal(
        &self,
        _goal: Option<&xy_reader_model::ReadingGoal>,
    ) -> Result<(), ReadingError> {
        Ok(())
    }
    fn load_cache_settings(&self) -> Result<CacheSettings, ReadingError> {
        Ok(self.settings.lock().unwrap().clone())
    }
    fn save_cache_settings(&self, settings: &CacheSettings) -> Result<(), ReadingError> {
        *self.settings.lock().unwrap() = settings.clone();
        Ok(())
    }
    fn load_stats_local_date_offset_min(&self) -> Result<Option<i32>, ReadingError> {
        Ok(None)
    }
    fn save_stats_local_date_offset_min(&self, _offset_minutes: i32) -> Result<(), ReadingError> {
        Ok(())
    }
}

struct FakeConnectivity(Option<bool>);
impl CacheConnectivityPort for FakeConnectivity {
    fn is_wifi(&self) -> Option<bool> {
        self.0
    }
}

pub(super) struct Gate {
    started: (Mutex<bool>, Condvar),
    open: (Mutex<bool>, Condvar),
}
impl Gate {
    pub(super) fn new() -> Arc<Self> {
        Arc::new(Self {
            started: (Mutex::new(false), Condvar::new()),
            open: (Mutex::new(false), Condvar::new()),
        })
    }
    pub(super) fn wait_started(&self, timeout: Duration) -> bool {
        let guard = self.started.0.lock().unwrap();
        let (guard, _) = self.started.1.wait_timeout(guard, timeout).unwrap();
        *guard
    }
    pub(super) fn release(&self) {
        *self.open.0.lock().unwrap() = true;
        self.open.1.notify_all();
    }
    pub(super) fn wait_open(&self) {
        let mut guard = self.open.0.lock().unwrap();
        while !*guard {
            guard = self.open.1.wait(guard).unwrap();
        }
    }
}

#[derive(Default)]
struct FakeState {
    calls: Vec<i64>,
    cached: HashSet<i64>,
    fail_until: HashMap<i64, usize>,
    gate: Option<Arc<Gate>>,
}

pub(super) struct FakeContent {
    state: Mutex<FakeState>,
}

impl FakeContent {
    fn new(fail_until: HashMap<i64, usize>) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(FakeState {
                fail_until,
                ..Default::default()
            }),
        })
    }
    pub(super) fn calls(&self) -> Vec<i64> {
        self.state.lock().unwrap().calls.clone()
    }
    pub(super) fn clear_failures(&self) {
        self.state.lock().unwrap().fail_until.clear();
    }
    pub(super) fn block_next_call(&self, gate: Arc<Gate>) {
        self.state.lock().unwrap().gate = Some(gate);
    }
}

impl ChapterContentPort for FakeContent {
    fn load_content(
        &self,
        _book: &xy_reader_model::Book,
        chapter: &Chapter,
    ) -> Result<ChapterContent, ReadingError> {
        let gate = {
            let mut state = self.state.lock().unwrap();
            state.calls.push(chapter.chapter_index);
            let gate = state.gate.take();
            if let Some(gate) = &gate {
                *gate.started.0.lock().unwrap() = true;
                gate.started.1.notify_all();
            }
            gate
        };
        if let Some(gate) = gate {
            gate.wait_open();
        }
        let mut state = self.state.lock().unwrap();
        if let Some(remaining) = state.fail_until.get_mut(&chapter.chapter_index) {
            if *remaining > 0 {
                *remaining -= 1;
                let failure = SourceFailure::new(
                    SourceErrorKind::Network,
                    "content",
                    "src",
                    "测试源",
                    "临时网络失败",
                );
                return Err(ReadingError::SourceFailed { failure });
            }
        }
        state.cached.insert(chapter.chapter_index);
        Ok(ChapterContent {
            chapter_id: chapter.id.clone(),
            title: chapter.title.clone(),
            text: format!("正文{}", chapter.chapter_index),
            resources: Vec::new(),
            resource_diagnostics: Vec::new(),
            cached: false,
            cache_source_key: None,
        })
    }
    fn is_cached(
        &self,
        _book: &xy_reader_model::Book,
        chapter: &Chapter,
    ) -> Result<bool, ReadingError> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .cached
            .contains(&chapter.chapter_index))
    }
}

pub(super) fn fixture(
    settings: CacheSettings,
    connectivity: Option<bool>,
    workers: usize,
) -> (
    Arc<ChapterCacheService>,
    Arc<FakeContent>,
    xy_reader_model::Book,
    Vec<Chapter>,
) {
    let mut book = xy_reader_model::Book::new(
        "测试书",
        "作者",
        "src",
        "测试源",
        "https://example.test/book",
        "https://example.test/toc",
        1,
    );
    book.id = "book-1".into();
    let mut chapters = Vec::new();
    for index in 0..5 {
        let mut c = Chapter::new("book-1", index, format!("u{index}"), format!("第{index}章"));
        c.id = format!("ch-{index}");
        if index == 1 {
            c.is_volume = true;
        }
        chapters.push(c);
    }
    let books = Arc::new(FakeBooks::new(FakeBook {
        book: book.clone(),
        chapters: chapters.clone(),
    }));
    let content = FakeContent::new(HashMap::new());
    let service = Arc::new(ChapterCacheService::with_options(
        content.clone(),
        books.clone(),
        Arc::new(FakeChapters { books }),
        Arc::new(FakeSettings::new(settings)),
        Arc::new(FixedClock),
        Arc::new(FakeConnectivity(connectivity)),
        ChapterCacheOptions {
            worker_count: workers,
            retry_backoff_ms: 0,
        },
    ));
    (service, content, book, chapters)
}

pub(super) fn wait_for(mut predicate: impl FnMut() -> bool, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if predicate() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    predicate()
}

pub(super) fn fixture_failing(
    fail_until: HashMap<i64, usize>,
) -> (Arc<ChapterCacheService>, Arc<FakeContent>) {
    let mut book = xy_reader_model::Book::new(
        "测试书",
        "作者",
        "src",
        "测试源",
        "https://example.test/book",
        "https://example.test/toc",
        1,
    );
    book.id = "book-1".into();
    let chapters: Vec<Chapter> = (0..3)
        .map(|index| {
            let mut c = Chapter::new("book-1", index, format!("u{index}"), format!("第{index}章"));
            c.id = format!("ch-{index}");
            c
        })
        .collect();
    let books = Arc::new(FakeBooks::new(FakeBook { book, chapters }));
    let content = FakeContent::new(fail_until);
    let service = Arc::new(ChapterCacheService::with_options(
        content.clone(),
        books.clone(),
        Arc::new(FakeChapters { books }),
        Arc::new(FakeSettings::new(CacheSettings::default())),
        Arc::new(FixedClock),
        Arc::new(FakeConnectivity(Some(true))),
        ChapterCacheOptions {
            worker_count: 1,
            retry_backoff_ms: 0,
        },
    ));
    (service, content)
}
