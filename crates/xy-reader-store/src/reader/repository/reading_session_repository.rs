use std::sync::Arc;

use xy_reader_model::reader::{
    DailyReadingTotals, ReadingBookTotal, ReadingSession, ReadingSessionRepository,
    ReadingStatsOverview,
};
use xy_reader_model::ReadingError;

use crate::reader::source::ReadingSessionStore;
use crate::DataError;

pub struct DefaultReadingSessionRepository {
    store: Arc<dyn ReadingSessionStore>,
}

impl DefaultReadingSessionRepository {
    pub fn new(store: Arc<dyn ReadingSessionStore>) -> Self {
        Self { store }
    }
}

impl ReadingSessionRepository for DefaultReadingSessionRepository {
    fn insert_session(&self, session: &ReadingSession) -> Result<(), ReadingError> {
        self.store
            .insert_session(session)
            .map_err(DataError::into_reading_error)
    }

    fn rebuild_summaries(&self, device_id: &str) -> Result<(), ReadingError> {
        self.store
            .rebuild_summaries(device_id)
            .map_err(DataError::into_reading_error)
    }

    fn load_overview(&self, device_id: &str) -> Result<ReadingStatsOverview, ReadingError> {
        self.store
            .load_stats_overview(device_id)
            .map_err(DataError::into_reading_error)
    }

    fn list_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, ReadingError> {
        self.store
            .list_book_totals(device_id, limit)
            .map_err(DataError::into_reading_error)
    }

    fn list_recent_sessions(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingSession>, ReadingError> {
        self.store
            .list_recent_sessions(device_id, limit)
            .map_err(DataError::into_reading_error)
    }

    fn load_daily_totals(
        &self,
        device_id: &str,
        stat_date: &str,
    ) -> Result<DailyReadingTotals, ReadingError> {
        self.store
            .load_daily_totals(device_id, stat_date)
            .map_err(DataError::into_reading_error)
    }

    fn list_existing_book_totals(
        &self,
        device_id: &str,
        limit: i64,
    ) -> Result<Vec<ReadingBookTotal>, ReadingError> {
        self.store
            .list_existing_book_totals(device_id, limit)
            .map_err(DataError::into_reading_error)
    }
}
