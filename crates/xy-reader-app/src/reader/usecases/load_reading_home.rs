use std::sync::Arc;

use crate::library::{BookRepository, ReadingProgressRepository};
use crate::reader::{ReadingHomeView, ReadingSessionRepository, RecentReadingItem};
use crate::settings::SettingsRepository;
use crate::shared::Clock;
use crate::time::LocalDateProvider;
use crate::ReadingError;

pub struct LoadReadingHome {
    sessions: Arc<dyn ReadingSessionRepository>,
    books: Arc<dyn BookRepository>,
    progress: Arc<dyn ReadingProgressRepository>,
    clock: Arc<dyn Clock>,
    local_date: Arc<dyn LocalDateProvider>,
    settings: Arc<dyn SettingsRepository>,
}

impl LoadReadingHome {
    pub fn new(
        sessions: Arc<dyn ReadingSessionRepository>,
        books: Arc<dyn BookRepository>,
        progress: Arc<dyn ReadingProgressRepository>,
        clock: Arc<dyn Clock>,
        local_date: Arc<dyn LocalDateProvider>,
        settings: Arc<dyn SettingsRepository>,
    ) -> Self {
        Self {
            sessions,
            books,
            progress,
            clock,
            local_date,
            settings,
        }
    }

    pub fn execute(
        &self,
        device_id: &str,
        recent_limit: i64,
        record_limit: i64,
    ) -> Result<ReadingHomeView, ReadingError> {
        let overview = self.sessions.load_overview(device_id)?;
        let stat_date = self.local_date.local_date(self.clock.now_ms());
        let today = self.sessions.load_daily_totals(device_id, &stat_date)?;
        // GAP-021：目标损坏不阻断统计/最近/记录，降级为无目标并附带错误供 Feature 安全映射。
        let (goal, goal_error) = match self.settings.load_reading_goal() {
            Ok(goal) => (goal.filter(|goal| !goal.is_cleared()), None),
            Err(error) => (None, Some(error)),
        };
        let goal_progress = goal.as_ref().map(|goal| goal.progress(&today));
        // 先过滤已删除/不存在的书，再截断到最近上限，避免被已删书挤占名额。
        let totals = self
            .sessions
            .list_existing_book_totals(device_id, recent_limit)?;
        let mut recent = Vec::new();
        for total in totals {
            let Some(book_id) = total.book_id.clone() else {
                continue;
            };
            let Some(book) = self.books.get_book(&book_id)? else {
                continue;
            };
            let chapter_title = self
                .progress
                .get_progress(&book_id)?
                .map(|progress| progress.chapter_title);
            recent.push(RecentReadingItem {
                book_id,
                book_name: book.name,
                book_author: book.author,
                chapter_title,
                last_read_at: total.last_read_at,
                total_read_ms: total.total_read_ms,
            });
        }
        let records = self
            .sessions
            .list_recent_sessions(device_id, record_limit)?;
        let mut record_book_ids = Vec::with_capacity(records.len());
        for session in &records {
            let linked = match session.book_id.as_deref() {
                Some(book_id) if self.books.get_book(book_id)?.is_some() => {
                    Some(book_id.to_string())
                }
                _ => None,
            };
            record_book_ids.push(linked);
        }
        Ok(ReadingHomeView {
            overview,
            today,
            goal,
            goal_error,
            goal_progress,
            recent,
            records,
            record_book_ids,
        })
    }
}
