use std::sync::Arc;

use crate::library::{
    ReadingProgress, ReadingProgressRepository, SaveProgressCommand, SaveProgressOutcome,
};
use crate::ReadingError;

pub struct SaveReadingProgress {
    progress: Arc<dyn ReadingProgressRepository>,
}

impl SaveReadingProgress {
    pub fn new(progress: Arc<dyn ReadingProgressRepository>) -> Self {
        Self { progress }
    }

    pub fn execute(
        &self,
        command: SaveProgressCommand,
    ) -> Result<SaveProgressOutcome, ReadingError> {
        let progress = build_progress(command)?;
        self.progress.save_progress(&progress)
    }
}

fn build_progress(command: SaveProgressCommand) -> Result<ReadingProgress, ReadingError> {
    if command.book_id.trim().is_empty() {
        return Err(ReadingError::InvalidInput(
            "book_id must not be empty".into(),
        ));
    }
    if command.anchor.chapter_index < 0 {
        return Err(ReadingError::InvalidInput(
            "chapter_index must be non-negative".into(),
        ));
    }
    if command.anchor.chapter_offset < 0 {
        return Err(ReadingError::InvalidInput(
            "chapter_offset must be non-negative".into(),
        ));
    }

    let anchor = command.anchor;
    Ok(ReadingProgress {
        book_id: command.book_id,
        anchor,
        chapter_title: command.chapter_title,
        device_id: command.device_id,
        updated_at: command.now_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{
        Book, BookSummary, Bookmark, Chapter, LocalBookFile, ReadingAnchor,
        ReadingProgressRepository,
    };
    use crate::library::{BookRepository, ChapterRepository};
    use crate::reader::usecases::resume_reading::ResumeReading;
    use std::sync::Mutex;

    struct EmptyBooks;
    impl BookRepository for EmptyBooks {
        fn list_bookshelf(&self) -> Result<Vec<BookSummary>, ReadingError> {
            Ok(Vec::new())
        }
        fn get_book(&self, _book_id: &str) -> Result<Option<Book>, ReadingError> {
            Ok(None)
        }
        fn find_by_source_url(
            &self,
            _source_key: &str,
            _book_url: &str,
        ) -> Result<Option<Book>, ReadingError> {
            Ok(None)
        }
        fn upsert_book(&self, _book: &Book) -> Result<(), ReadingError> {
            Ok(())
        }
        fn replace_book_with_chapters(
            &self,
            _book: &Book,
            _chapters: &[Chapter],
            _progress: Option<&ReadingProgress>,
            _bookmarks: &[Bookmark],
            _local_file: Option<&LocalBookFile>,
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

        fn delete_book(&self, _book_id: &str) -> Result<bool, ReadingError> {
            Ok(false)
        }
        fn set_book_pinned(&self, _book_id: &str, _pinned: bool) -> Result<bool, ReadingError> {
            Ok(false)
        }
        fn set_books_manual_order(
            &self,
            _ordered_book_ids: &[String],
        ) -> Result<bool, ReadingError> {
            Ok(false)
        }
        fn delete_books(&self, _book_ids: &[String]) -> Result<usize, ReadingError> {
            Ok(0)
        }
    }

    struct NoChapters;
    impl ChapterRepository for NoChapters {
        fn list_chapters(&self, _book_id: &str) -> Result<Vec<Chapter>, ReadingError> {
            Ok(Vec::new())
        }
        fn get_chapter(&self, _chapter_id: &str) -> Result<Option<Chapter>, ReadingError> {
            Ok(None)
        }
        fn replace_chapters(
            &self,
            _book_id: &str,
            _chapters: &[Chapter],
        ) -> Result<(), ReadingError> {
            Ok(())
        }
    }

    struct MemoryProgress {
        value: Mutex<Option<ReadingProgress>>,
    }
    impl ReadingProgressRepository for MemoryProgress {
        fn get_progress(&self, _book_id: &str) -> Result<Option<ReadingProgress>, ReadingError> {
            Ok(self.value.lock().unwrap().clone())
        }
        fn save_progress(
            &self,
            progress: &ReadingProgress,
        ) -> Result<SaveProgressOutcome, ReadingError> {
            *self.value.lock().unwrap() = Some(progress.clone());
            Ok(SaveProgressOutcome::Saved)
        }
    }

    #[test]
    fn save_progress_rejects_negative_offset() {
        let repo = Arc::new(MemoryProgress {
            value: Mutex::new(None),
        });
        let usecase = SaveReadingProgress::new(repo);
        let err = usecase
            .execute(SaveProgressCommand {
                book_id: "b1".into(),
                anchor: ReadingAnchor {
                    chapter_id: Some("c1".into()),
                    chapter_url: "u1".into(),
                    chapter_index: 0,
                    chapter_offset: -1,
                },
                chapter_title: "第一章".into(),
                device_id: "d1".into(),
                now_ms: 10,
            })
            .unwrap_err();
        assert_eq!(
            err,
            ReadingError::InvalidInput("chapter_offset must be non-negative".into())
        );
    }

    #[test]
    fn missing_book_is_not_found() {
        let resume = ResumeReading::new(
            Arc::new(EmptyBooks),
            Arc::new(NoChapters),
            Arc::new(MemoryProgress {
                value: Mutex::new(None),
            }),
        );
        assert_eq!(
            resume.execute("missing").unwrap_err(),
            ReadingError::BookNotFound("missing".into())
        );
    }
}
